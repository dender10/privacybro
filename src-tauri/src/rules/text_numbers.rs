//! Shared numerical context for pasted text and OCR. Scores change
//! selection priority without moving text boundaries or pixel boxes.
use super::{contacts::Contact, text_roles, Field};
use regex::Regex;
use std::sync::LazyLock;

// Only score labels next to this number. A previous value, column or sentence
// cannot silently turn a contact later in the paragraph into a tracking code.
static REFERENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"(?x)\b(?:
      (?:transaction|parcel|shipment|voyage|seal|build|acquisition|registration|asset|tracking|serial|student|inventory|support|client|service|escrow|device|visitor\s+badge)
         \s+(?:id|number|no|serial|reference|request|code|file|carries)
      | (?:transfer|payment|transaction)\s+ref
      | (?:серійний|трек)\s+номер(?:\s+(?:лічильника|пристрою))?
      | (?:номер|код)\s+(?:черги|візиту|запиту|талона|посилки|відправлення)
      | isbn(?:\s+1[03])?|barcode|штрихкод|відправлення|партія
    )$").unwrap()
});

static WEAK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:ref|reference|case|trace|ticket|запит|справа|заявка|код|ідентифікатор|id)$")
        .unwrap()
});

static CONTACT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
    r"\b(?:call|ring|sms|text|mobile|fax|phone|telephone|voicemail|телефон|телефонуйте|наберіть|подзвоніть)(?:\s+(?:me|at|is|on|за|на|номером)){0,3}$"
).unwrap()
});

// A group of digits is only a shape. Decide whether the surrounding
// clause gives it a plausible contact/payment role before auto-selecting.
// Stop at values and field boundaries so labels don't leak across a row.
static REACH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x)\b(?:
        call|dial|reach|text|ring|try|contact|callback|whatsapp|signal|viber|landline
        |phone|telephone|mobile|cell|tel|sms|fax|voicemail|line
        |(?:my|her|his|our|your|their|new|old)\s+number
        |тел\w*|дзвон\w*|подзвон\w*|набер\w*|набр\w*|передзвон\w*|моб\w*|вайбер\w*|контакт\w*
        |зв[’ʼ']?яз\w*|(?:мій|її|його|за|новий|попередній)\s+номер\w*
    )\b",
    )
    .unwrap()
});

static PAYMENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x)\b(?:
        card|pan|visa|mastercard|amex|paid|pay|payment|refund|balance|deposit|instal+ment
        |credit|debit|charged|block|wallet|authorisation|authorization
        |карт\w*|оплат\w*|сплат\w*|списал\w*|завдат\w*|поверн\w*|виплат\w*
    )\b",
    )
    .unwrap()
});

static OPERATIONAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?x)\b(?:
        id|ref|reference|code|ticket|claim|job|receipt|invoice|label|tracking|shipment
        |order|batch|parcel|seal|lot|serial|inventory|stamp|part|sku|trace|quote
        |barcode|merchant|terminal|reservation|booking|build|version|release|byte\w*
        |size|timestamps?|index|record|file|key|machine|validator|catalog\w*|tape|reel
        |код\w*|номер\s+\p{L}+|ідентифікатор\w*|артикул\w*|серійн\w*|накладн\w*
        |бронюван\w*|заяв\w*|звернен\w*|відправлен\w*|парті\w*|етикет\w*|наліп\w*
        |лічильник\w*|пломб\w*|фіскальн\w*|штрихкод\w*|переказ\w*|версі\w*
    )\b",
    )
    .unwrap()
});

// Standalone OCR captions have no inline value to anchor their role.
// A contact verb or payment field can override a generic reference cue.
pub(super) fn reference_heading(label: &str) -> bool {
    let normalized = label.to_lowercase().replace(['_', '-', '‑'], " ");
    let operational = OPERATIONAL.is_match(&normalized)
        || WEAK.is_match(&normalized)
        || normalized.split_whitespace().any(|w| {
            matches!(
                w,
                "sequence"
                    | "timestamp"
                    | "tracking"
                    | "мітка"
                    | "індекс"
                    | "пломба"
                    | "партії"
                    | "байтах"
            )
        });
    operational && !REACH.is_match(&normalized) && !PAYMENT.is_match(&normalized)
}

#[derive(Clone, Copy)]
enum Source {
    Text,
    Screenshot,
}

fn uncertain(
    prefix: &str,
    raw: &str,
    value: &str,
    following: &str,
    kind: &str,
    source: Source,
) -> bool {
    let clause = prefix
        .rsplit([',', ';', '|', '\t', '.', '!', '?', '{', '}'])
        .next()
        .unwrap_or("");
    // Keep the shared label in "between X and Y". Otherwise the preceding
    // numeric value ends the local field, even on an unpunctuated line.
    let range = matches!(
        clause.split_whitespace().next_back(),
        Some("and" | "or" | "to" | "through" | "та" | "і" | "або" | "до")
    );
    let local = if range {
        clause
    } else {
        clause
            .rsplit(|c: char| c.is_ascii_digit())
            .next()
            .unwrap_or("")
    };
    let local = local.trim();
    let cue = if kind == "card" { &*PAYMENT } else { &*REACH };
    let positive = cue.find_iter(local).last();
    let negative = OPERATIONAL.find_iter(local).last();
    // When both labels occur, prefer the closer one. A generic ID/code
    // by itself is insufficient to overrule a specific contact field.
    if let Some(n) = negative {
        if positive.is_none_or(|p| {
            p.start() < n.start() && !matches!(n.as_str(), "id" | "code" | "номер для")
        }) {
            return true;
        }
    }
    if positive.is_some() || raw.trim_end().ends_with(['☎', '📞', '💳']) {
        return false;
    }
    // A postposed label must refer to this value, not the next field.
    let after = following
        .trim_start()
        .split(['.', ',', ';', '|'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    if let Some(label) = after
        .strip_prefix("is ")
        .or_else(|| after.strip_prefix("це "))
    {
        if !label.chars().any(|c| c.is_ascii_digit()) && OPERATIONAL.is_match(label) {
            return true;
        }
    }
    if raw.contains('№')
        || (value.matches('.').count() >= 2
            && value.split('.').next().is_some_and(|s| s.len() == 4))
    {
        return true;
    }
    // An OCR row may contain a broken signature, icon or leftover text
    // from another column. Demand actual conflicting evidence above before
    // demoting it. Plain text can additionally use the surrounding prose.
    if matches!(source, Source::Screenshot) {
        return false;
    }
    if kind == "card" {
        // A valid checksum also occurs in operational references. A short
        // continuation ("and ...", "first ...") can still be a second card.
        return !PAYMENT.is_match(&after)
            && !local.is_empty()
            && !matches!(
                local.split_whitespace().last(),
                Some("and" | "or" | "used" | "номер" | "перша" | "друга")
            );
    }
    // A free-standing number or contact list entry has no competing
    // subject. A number inside prose needs stronger evidence to be checked.
    if local.is_empty()
        || raw.ends_with('\t')
        || raw.trim_end().ends_with(['|', '→', '☎', '📞'])
        || value.contains('(')
    {
        return false;
    }
    // A direct role-to-number entry is a common contact list format.
    if raw.trim_end().ends_with(':')
        && local.split_whitespace().count() <= 2
        && value.starts_with('0')
        && value.split_whitespace().count() >= 3
    {
        return false;
    }
    !matches!(
        local.split_whitespace().last(),
        Some("then" | "on" | "at" | "or" | "and" | "або" | "та")
    )
}

// OCR may drop punctuation or split the label into another block. A weak
// reference stays reviewable even when plain text would discard it. Never
// elevate an already uncertain OCR reading solely on its number format.
pub(super) fn review_ocr(line: &str, hit: &mut Contact, field: Field) {
    let optional = hit.tier == "low";
    if !classify(line, hit, field, Source::Screenshot) || (optional && hit.kind == "phone") {
        hit.tier = "low";
    }
}

pub(super) fn keep(line: &str, hit: &mut Contact, field: Field) -> bool {
    classify(line, hit, field, Source::Text) && !operational_value(line, hit, field)
}

// Only reconsider unchecked text candidates. A local reference can look
// exactly like a real phone or pass a payment card checksum.
fn operational_value(line: &str, hit: &Contact, field: Field) -> bool {
    if hit.tier != "low"
        || !matches!(hit.kind, "phone" | "card")
        || matches!(
            field,
            Field::Phone | Field::Tax | Field::Identity | Field::Card | Field::Passport
        )
    {
        return false;
    }
    let value = &line[hit.span.clone()];
    if value.starts_with('+') {
        return false;
    }
    let prefix = &line[..hit.span.start];
    let start = prefix.char_indices().rev().nth(96).map_or(0, |(i, _)| i);
    let local = prefix[start..]
        .rsplit(|c: char| c.is_ascii_digit() || ",;|.?!\t{}".contains(c))
        .next()
        .unwrap_or("")
        .trim_end_matches(|c: char| !c.is_alphabetic())
        .to_lowercase()
        .replace(['_', '-', '‑'], " ");
    let suffix = &line[hit.span.end..];
    let end = suffix
        .char_indices()
        .nth(64)
        .map_or(suffix.len(), |(i, _)| i);
    let after = suffix[..end]
        .split([',', ';', '|', '.', '!', '?', '\t'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    let descriptor = local.split_whitespace().next_back().unwrap_or("");
    if matches!(
        descriptor,
        "mm" | "milliseconds" | "timestamp" | "epoch" | "payload" | "reel"
    ) || local.ends_with("unix time")
        || local.ends_with("production run")
        || local.contains("код перенесення")
        || local.trim() == "додаток"
        || after
            .split_whitespace()
            .next()
            .is_some_and(|unit| matches!(unit, "mm" | "cm" | "km" | "мм" | "см" | "км"))
    {
        return true;
    }
    let personal = if hit.kind == "phone" {
        &*REACH
    } else {
        &*PAYMENT
    };
    // A neighbouring contact cue wins even if the clause also mentions
    // a machine. Do not cross the separator into a different value.
    if personal.is_match(&local)
        || (!after.contains([':', '='])
            && !after.chars().any(char::is_numeric)
            && personal.is_match(&after))
    {
        return false;
    }
    // Keep weak single labels ("Case", "Trace") reviewable. For ambiguous
    // identifiers look for a subject in the same clause, not another field.
    static SUBJECT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?x)\b(?:
            queue|badge|audit|allocation|rack|slot|sequence|buffer|keypad|codeword
            |freight|shipment|inbound|outbound|order|manifest|flight|registry|inventory|tracking
            |container|carrier|baggage|luggage|locker|identifier|scan|appointment|claim
            |appeal|consignment|accounting|document|incident|docket|folder|catalogue
            |reprint|shelf|batch|pouch|pack|shipping|pallet|request|register
            |membership|registration|casework|accession|envelope|certificate|cabinet|crate|carton
            |bin|warranty|spool|branch|routing|gateway|catalog|package|tariff|folio|deployment
            |permit|delivery|box|transaction|equipment|asset|device|session|tracker|contract|log
            |error|epoch|sensor|counter|meter|checksum|voucher|dispatch|stock|warehouse|product
            |token|cursor|postcode|route|slip|authorisation|authorization|consent|handling
            |cargo|waybill|dock
            |station|recording|duration|length|size|count|quantity|volume
            |(?:форм[іу]|скан|наклейк|номерн|упаков|піддон|транзакц|валідатор|відстеж|штрих)\w*
            |(?:маркув|штамп|зразк|відбит|розмір|довжин|сорт|посилк|інвентар|мітк|лічильн|талон|подан
            |пакунк|парті|кодом|перон|посадк|лот|замовл|рахунк|накладн|термінал|переказ|квитанц
            |операці|поштомат|відправл|заяв|запит|звернен|рейс|справ|вагон|бланк|реєстр|документ
            |пакет|платеж|пломб|серійн|штрихкод|ідентифікатор|маркуван|перепуст|лічильник|договор
            |етикет|наліп|запис|артикул|квитк|верстат|протокол|журнал|бронюван|склад|доставк|рядк
            |збірк|елемент|тираж|фіскальн|версі|кадр|печатк|чек|шаблон|друк|замов|доступ|пересад
            |сесі|маршрут|багаж|спис|парт|ярлик|контейнер|доручен|підтвердж|заявк|платіж|наклад
            |кошторис|брон|реєстрац|пакуван|короб|вантаж|електронн|черг|друкар|підписк|відео
            |платформ|файл|поштов|вхідн|фонд)\w*)\b").unwrap()
    });
    // A generic trace or merchant field alone is still ambiguous.
    let label = local.trim_matches(|c: char| !c.is_alphanumeric());
    let structured = prefix.trim_end_matches([' ', '"']).ends_with([':', '=']);
    if matches!(label, "trace" | "case") {
        return false;
    }
    if label == "merchant" && !structured {
        return false;
    }
    let subject = SUBJECT.is_match(label);
    // A value described immediately afterwards as a reference can be
    // distinguished from the next field, which has its own delimiter.
    let noun = after
        .trim_start_matches([' ', '—', '–', '-', '(', ')'])
        .split_whitespace()
        .next()
        .unwrap_or("");
    if matches!(
        noun,
        "ticket"
            | "ref"
            | "reference"
            | "identifier"
            | "serial"
            | "barcode"
            | "code"
            | "record"
            | "артикул"
            | "ідентифікатор"
            | "штрихкод"
    ) && !after.contains([':', '='])
        && !after.chars().any(char::is_numeric)
    {
        return true;
    }
    // The header of an inventory column still applies to a bare value.
    if field == Field::Reference {
        return true;
    }
    // A decimal coordinate pair is not a dotted phone. Limit the
    // magnitude of both components and require fractional precision.
    static COORDINATES: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?:^|[^0-9.])[-+]?(?:[0-8]?[0-9]|90)\.\d{4,}\s*,\s*[-+]?(?:1[0-7][0-9]|180|[0-9]{1,2})\.\d{4,}(?:[^0-9]|$)").unwrap()
    });
    if value.contains('.')
        && COORDINATES
            .find_iter(&line[start..hit.span.end + end])
            .any(|m| m.start() + start <= hit.span.start && m.end() + start >= hit.span.end)
    {
        return true;
    }
    // A quoted key, a label separator or a qualifying noun can
    // disambiguate short keys. A bare "ID" remains reviewable.
    let descriptor = label.split_whitespace().next_back().unwrap_or("");
    let key = matches!(
        descriptor,
        "id" | "key"
            | "code"
            | "trace"
            | "case"
            | "record"
            | "file"
            | "entry"
            | "tag"
            | "index"
            | "код"
            | "ключ"
            | "ярлик"
            | "мітка"
            | "шифр"
    ) && (structured || label.split_whitespace().nth(1).is_some());
    let quoted_key = structured
        && prefix[start..]
            .trim_end_matches([' ', '"'])
            .trim_end_matches([':', '='])
            .trim_end()
            .ends_with('"')
        && matches!(
            descriptor,
            "run"
                | "source"
                | "row"
                | "object"
                | "uid"
                | "external"
                | "internal"
                | "task"
                | "issue"
                | "event"
                | "revision"
                | "timestamp"
        );
    let qualified = OPERATIONAL.find_iter(label).any(|m| {
        !matches!(
            m.as_str(),
            "trace"
                | "id"
                | "code"
                | "код"
                | "номер"
                | "file"
                | "part"
                | "record"
                | "key"
                | "індекс"
        )
    });
    let following = after.trim_start_matches([' ', '—', '–', '-', '(', ')']);
    let described = !following.contains([':', '='])
        && !following.chars().any(char::is_numeric)
        && (following.starts_with("is ")
            || following.starts_with("це ")
            || following.starts_with("was "))
        && super::context::measurement(following);
    if key || quoted_key || described {
        return true;
    }
    let unit = after.split_whitespace().next().unwrap_or("");
    let units = matches!(
        unit,
        "bytes"
            | "kb"
            | "mb"
            | "ms"
            | "seconds"
            | "frames"
            | "samples"
            | "байтів"
            | "секунд"
            | "кадрів"
    );
    units
        || field == Field::BarcodeList
        || subject
        || qualified
        || (value.matches('.').count() >= 2
            && value.split('.').next().is_some_and(|s| s.len() == 4))
}

fn classify(line: &str, hit: &mut Contact, field: Field, source: Source) -> bool {
    if !matches!(hit.kind, "phone" | "card") {
        return true;
    }
    let value = &line[hit.span.clone()];
    let before = &line[..hit.span.start];
    let start = before.char_indices().rev().nth(95).map_or(0, |(i, _)| i);
    let raw = &before[start..];
    let prefix = raw
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
        .replace(['_', '-', '‑'], " ");

    // Explicit personal labels take priority over weaker number patterns.
    if matches!(
        field,
        Field::Card | Field::Phone | Field::Identity | Field::Tax
    ) || value.starts_with('+')
    {
        return true;
    }
    let digits = value.bytes().filter(u8::is_ascii_digit).count();
    let suffix = &line[hit.span.end..];
    let end = suffix
        .char_indices()
        .nth(80)
        .map_or(suffix.len(), |(i, _)| i);
    let following = &suffix[..end];
    let trailing = text_roles::trailing(following);
    if hit.kind == "phone" {
        match (digits, trailing) {
            (9, Field::Identity) => {
                hit.kind = "identity";
                hit.tier = "high";
                return true;
            }
            (10, Field::Tax) => {
                hit.kind = "tax";
                hit.tier = "high";
                return true;
            }
            (_, Field::Phone) => return true,
            _ => {}
        }
        if digits == 9
            && following.starts_with(" under ")
            && text_roles::role(following.split(['”', '"']).next().unwrap_or("")) == Field::Identity
        {
            hit.kind = "identity";
            hit.tier = "high";
            return true;
        }
        let suffix = &line[hit.span.end..];
        let end = suffix
            .char_indices()
            .nth(40)
            .map_or(suffix.len(), |(i, _)| i);
        let after = suffix[..end]
            .trim_start_matches([' ', '(', ';', '"', '«'])
            .to_lowercase();
        if digits == 9
            && (after.starts_with("номер id-картки") || after.starts_with("national id)"))
        {
            hit.kind = "identity";
            hit.tier = "high";
            return true;
        }
        if digits == 10
            && (after.starts_with("рнокпп")
                || after.starts_with("іпн ")
                || after.starts_with("tax id)"))
        {
            hit.kind = "tax";
            hit.tier = "high";
            return true;
        }
        if CONTACT.is_match(&prefix) {
            if hit.tier == "low" {
                hit.tier = "medium";
            }
            return true;
        }
    }

    // Share concrete units and machine identifiers with the screenshot
    // detector. Keep uncertain prose and explicit contact/payment cues.
    if (super::context::measurement(&prefix)
        || matches!(source, Source::Text)
            && (REFERENCE.is_match(&prefix)
                || field == Field::Reference && OPERATIONAL.is_match(&prefix)))
        && !REACH.is_match(&prefix)
        && !PAYMENT.is_match(&prefix)
        && !matches!(trailing, Field::Phone | Field::Card)
    {
        return false;
    }
    // A structured inventory cell is stronger evidence than a bare "ID".
    // Grouping, parentheses and a leading zero counter weak negative cues.
    let metadata = (matches!(source, Source::Screenshot) && field == Field::Product)
        || trailing == Field::Reference
        || matches!(field, Field::Reference | Field::BarcodeList)
        || REFERENCE.is_match(&prefix)
        || (raw.trim_start().starts_with("UID:") && !raw.contains(' '))
        || (prefix.ends_with("код дк 021") && value.contains('—'));
    let ambiguous = WEAK.is_match(&prefix)
        || prefix
            .split_whitespace()
            .rev()
            .take(4)
            .any(|w| w == "reference");
    if !metadata && !ambiguous {
        if uncertain(&prefix, raw, value, following, hit.kind, source) {
            hit.tier = "low";
        }
        return true;
    }
    let mut score = if metadata { -6 } else { -3 };
    if value.starts_with('0') && digits == 10 {
        score += 1;
    }
    if value.contains(['(', ')']) {
        score += 4;
    }
    if value.contains([' ', '.', '‑']) {
        score += 2;
    }
    if hit.kind == "card" && hit.tier == "high" {
        score += 2;
    }
    if score <= -4 {
        return false;
    }
    // A checksum can justify review, but cannot overrule a competing label.
    hit.tier = "low";
    true
}

#[cfg(test)]
mod tests {
    use crate::rules::text::detect;

    #[test]
    fn context_filters_only_local_optional_numbers() {
        let input = "Sensor token: 2025550188; call 2025550188.\n\
                   Квитанція: 067 555 31 02; телефон: 067 555 31 02.\n\
                   Inventory serial: 4111 1111 1111 1111; Card: 4111 1111 1111 1111";
        let hits = detect(input);
        assert_eq!(hits.iter().filter(|m| m.kind == "phone").count(), 2);
        assert_eq!(hits.iter().filter(|m| m.kind == "card").count(), 1);
        assert!(hits.iter().all(|m| m.tier != "low"));
        assert!(detect("Map: 48.1234567, 18.1234567")
            .iter()
            .all(|m| m.kind != "phone"));
        assert!(detect("Trace: 3125550155").iter().any(|m| m.tier == "low"));
    }

    #[test]
    fn mixed_roles_do_not_share_confidence() {
        let input = "Trace: 415-555-0182; text me at 415-555-0182.\n\
                     Merchant 4242 4242 4242 4242; paid with 4242 4242 4242 4242\n\
                     2065550138 is the shipment label. Call 2065550138.";
        let hits = detect(input);
        let actual: Vec<_> = hits.iter().map(|h| (h.kind, h.tier == "low")).collect();
        assert_eq!(
            actual,
            [
                ("phone", true),
                ("phone", false),
                ("card", true),
                ("card", false),
                ("phone", true),
                ("phone", false)
            ]
        );
    }

    #[test]
    fn preserve_credentials_with_modifiers_and_table_separators() {
        let input = "National ID (as printed on the form) is 258 048 361.\n\
                     Taxpayer identification number 4098 5312 10\n\
                     Passport | Phone\r\nLP102948 | 3125550145\r\n\
                     ID-картка / Телефон\n001384527 / 0505550092";
        let hits = detect(input);
        assert_eq!(
            hits.iter().map(|h| h.kind).collect::<Vec<_>>(),
            ["identity", "tax", "passport", "phone", "identity", "phone"]
        );
        assert!(hits.iter().all(|h| h.tier != "low"));
    }

    #[test]
    fn unknown_prose_and_clear_contacts_have_different_defaults() {
        let input = "Format revision 6465550100. Reach us at 6465550100.\n\
                     Індекс форми 0505550174. Передзвоніть мені 0505550174.";
        let hits = detect(input);
        assert_eq!(
            hits.iter().map(|h| h.tier == "low").collect::<Vec<_>>(),
            [true, false, true, false]
        );
    }
}
