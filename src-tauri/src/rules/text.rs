//! Plain text stays in the original string. The desktop receives positions
//! and categories only. No OCR corrections or image coordinates are involved.
use super::{
    banking,
    contacts::{self, Contact, Emails},
    names, text_fields, text_numbers, Field,
};
use regex::Regex;
use serde::Serialize;
use std::{collections::HashSet, ops::Range, sync::LazyLock};

/// JavaScript selections count UTF-16 code units. The end is exclusive.
#[derive(Serialize)]
pub(crate) struct TextMatch {
    pub start: usize,
    pub end: usize,
    pub kind: &'static str,
    pub tier: &'static str,
}

pub(crate) fn detect(text: &str) -> Vec<TextMatch> {
    detect_with(text, true)
}

pub(crate) fn detect_with(text: &str, general: bool) -> Vec<TextMatch> {
    let mut hits = Vec::new();
    let mut offset = 0;
    // Never join two different fields across a newline. Count the original
    // separators too, including both code units of Windows CRLF.
    const BREAKS: [char; 4] = ['\r', '\n', '\u{2028}', '\u{2029}'];
    let mut table: Option<text_fields::Table> = None;
    let mut previous = Field::Unknown;
    let mut non_person_cells = Vec::new();
    for part in text.split_inclusive(BREAKS) {
        let line = part.trim_end_matches(BREAKS);
        let base = offset;
        offset += part.len();
        // split_inclusive yields CR and LF separately on Windows.
        if part == "\n" && text[..base].ends_with('\r') {
            continue;
        }
        let inherited = previous;
        previous = Field::Unknown;
        if let Some(header) = text_fields::Table::header(line) {
            table = Some(header);
            continue;
        }
        if let Some(cells) = table.as_ref().and_then(|t| t.row(line)) {
            for (span, field) in cells {
                let cell = &line[span.clone()];
                if general && field == Field::Person && is_name_cell(cell) {
                    hits.push(Contact {
                        span: base + span.start..base + span.end,
                        kind: "name",
                        tier: "high",
                    });
                } else {
                    if field == Field::Product {
                        non_person_cells.push(base + span.start..base + span.end);
                    }
                    add_fields(&mut hits, cell, base + span.start, field);
                }
            }
        } else {
            table = None;
            add_fields(&mut hits, line, base, inherited);
            previous = if inherited == Field::BarcodeList
                && !line.trim().is_empty()
                && line.trim().bytes().all(|b| b.is_ascii_digit())
                && line.trim().len() >= 9
            {
                Field::BarcodeList
            } else {
                text_fields::heading(line)
            };
        }
    }
    // A reprinted passport may omit the space between series and digits.
    // Only propagate a confirmed alphanumeric passport with a matching series.
    static PASSPORT: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b\p{L}{1,2}[ -]?[0-9]{6,8}\b").unwrap());
    let passports: HashSet<_> = hits
        .iter()
        .filter(|h| h.kind == "passport")
        .map(|h| banking::document_key(&text[h.span.clone()]))
        .collect();
    if !passports.is_empty() {
        hits.sort_by_key(|h| h.span.start);
        let mut repeats = Vec::new();
        for m in PASSPORT.find_iter(text) {
            if passports.contains(&banking::document_key(m.as_str())) {
                let pre = &text[..m.start()];
                let i = pre.char_indices().rev().nth(64).map_or(0, |(i, _)| i);
                let next = hits.partition_point(|h| h.span.start < m.end());
                if text_fields::classify(&pre[i..]) == Field::Unknown
                    && (next == 0 || hits[next - 1].span.end <= m.start())
                {
                    repeats.push(Contact {
                        kind: "passport",
                        tier: "medium",
                        span: m.range(),
                    });
                }
            }
        }
        hits.extend(repeats);
    }
    if !general {
        hits.retain(|h| h.kind != "name");
        return positions(text, hits);
    }
    // Structured names whose punctuation would otherwise split the match.
    static SPECIAL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r#"(?x)
        "(?:first|last|first_name|last_name|surname)"\s*:\s*"(?P<json>\p{Lu}[\p{L}’ʼ'-]+)"
        |\b(?P<initial>\p{Lu}\.\x20+\p{Lu}\p{Ll}+\x20+\p{Lu}[\p{L}’'-]+
        |\p{Lu}\p{Ll}+\x20+(?:\p{Lu}|St)\.\x20+\p{Lu}[\p{L}’'-]+)\b
        |\b(?P<reverse>(?:van\x20|de\x20)?\p{Lu}[\p{L}’'-]+,\x20+\p{Lu}\p{Ll}+)\x20+\((?:host|guest|speaker)\)
        |(?i:\bthis\x20is)\x20+(?P<intro>\p{Ll}{2,}\x20+\p{Ll}{2,})\x20+calling\b
        |\b(?P<inverted>\p{Lu}[\p{Lu}’ʼ'-]{2,}(?:\x20+\p{Lu}[\p{Lu}’ʼ'-]{1,})?,\x20+\p{Lu}[\p{Ll}’ʼ'-]+(?:\x20+\p{Lu}[\p{Ll}’ʼ'-]+)?)\b
        |(?i:\b(?:surname,\x20given\x20names|from|last,\x20first)):\x20*["“]?(?P<list>\p{Lu}[\p{L}’ʼ'-]+,\x20+\p{Lu}\p{Ll}+(?:\x20+\p{Lu}\p{Ll}+)?)\b
        |(?i:\b(?:first_name|last_name|по\x20батькові)):\x20*(?P<single>\p{Lu}[\p{L}’ʼ'-]+)\b
        |\b(?P<suffix>\p{Lu}\p{Ll}+\x20+\p{Lu}[\p{Ll}’ʼ'-]+\x20+(?:Jr|Sr)\.)
        |(?i:\b(?:signed|name|звати|підпис|написано))[:\x20«“]+(?P<lower>\p{Ll}{2,}\x20+\p{Ll}{2,})(?:[»”]|\r|\n|$)
        |(?i:\bwith)\x20+(?P<question>\p{Ll}{2,}\x20+\p{Ll}{2,})\?
        "#).unwrap()
    });
    let mut bylines = Vec::new();
    for caps in SPECIAL.captures_iter(text) {
        let m = caps.iter().skip(1).flatten().next().unwrap();
        if text[..m.start()].ends_with(['/', '-', '#']) {
            continue;
        }
        // Lowercase pairs are too ambiguous for automatic masking unless
        // a separate local model also recognizes the same complete span.
        let uncertain = caps.name("lower").is_some() || caps.name("question").is_some();
        bylines.push(Contact {
            span: m.range(),
            kind: "name",
            tier: if uncertain { "low" } else { "medium" },
        });
    }
    // Multiple dotted initials can form a single byline with a surname.
    static INITIALS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?x)\b(?:\p{Lu}\.\x20*){2,3}
            (?:(?:van|von|de|da|del|di)\x20+(?:(?:der|den|la|le)\x20+)?)?
            \p{Lu}[\p{L}\p{M}]*(?:[’ʼ'-][\p{L}\p{M}]+)*\b",
        )
        .unwrap()
    });
    // Keep a byline from consuming the local part of a following email.
    hits.sort_by_key(|hit| hit.span.start);

    for m in INITIALS.find_iter(text) {
        // A postscript marker introduces prose rather than a byline.
        let family = m.as_str().split('.').next_back().unwrap().trim();
        if m.as_str().starts_with("P.S.")
            || family.chars().count() < 2
            || names::heading(&names::key(family))
        {
            continue;
        }
        bylines.push(Contact {
            span: m.range(),
            kind: "name",
            tier: "medium",
        });
    }
    bylines.sort_by_key(|h| h.span.start);
    bylines.retain(|b| {
        let next = hits.partition_point(|h| h.span.start < b.span.end);
        next == 0 || hits[next - 1].span.end <= b.span.start
    });
    hits.extend(bylines);
    hits.sort_by_key(|hit| hit.span.start);
    let people = person_names(text, &hits);
    hits.extend(people);
    hits.retain(|hit| {
        if hit.kind != "name" {
            return true;
        }
        if object_slot(
            &text[..hit.span.start],
            &text[hit.span.end..],
            &text[hit.span.clone()],
        ) {
            return false;
        }
        let i = non_person_cells.partition_point(|s| s.end <= hit.span.start);
        !non_person_cells
            .get(i)
            .is_some_and(|s| s.start <= hit.span.start && hit.span.end <= s.end)
    });
    positions(text, hits)
}

fn positions(text: &str, mut hits: Vec<Contact>) -> Vec<TextMatch> {
    hits.sort_by_key(|hit| hit.span.start);

    // One forward pass, even when a very long input has many matches.
    let mut result = Vec::with_capacity(hits.len());
    let (mut byte, mut units) = (0, 0);
    for hit in hits {
        if hit.span.start < byte {
            continue;
        }
        let start = units + text[byte..hit.span.start].encode_utf16().count();
        units = start + text[hit.span.clone()].encode_utf16().count();
        byte = hit.span.end;
        result.push(TextMatch {
            start,
            end: units,
            kind: hit.kind,
            tier: hit.tier,
        });
    }
    result
}

fn is_name_cell(cell: &str) -> bool {
    let parts = cell.split_whitespace().count();
    (2..=5).contains(&parts)
        && cell.chars().any(char::is_uppercase)
        && cell
            .chars()
            .all(|c| c.is_alphabetic() || " -’'ʼ,.".contains(c))
}

fn add_fields(hits: &mut Vec<Contact>, line: &str, offset: usize, inherited: Field) {
    if line.contains('@') || line.contains(|c: char| c.is_ascii_digit()) {
        for mut hit in structured(line, inherited) {
            hit.span = hit.span.start + offset..hit.span.end + offset;
            hits.push(hit);
        }
    }
}

fn structured(line: &str, inherited: Field) -> Vec<Contact> {
    // A sentence boundary before or after an address must not consume a
    // neighbouring word. Keep byte lengths identical to the original.
    let email_input = line.replace(". ", "# ").replace(".\t", "#\t");
    let emails = Emails::find(&email_input);
    let mut hits: Vec<_> = emails.matches().collect();
    let field_at = |start: usize| {
        // A short local prefix is enough for inline labels, even in long logs.
        let prefix = &line[..start];
        let begin = prefix.char_indices().rev().nth(127).map_or(0, |(i, _)| i);
        if inherited != Field::Unknown && !prefix.chars().any(char::is_alphanumeric) {
            return inherited;
        }
        let nearby = &prefix[begin..];
        let local = text_fields::classify(nearby);
        // A number directly following a full name on a roster line
        // can lack a phone heading. Require a conventional grouped number.
        let mut parts = prefix.split_whitespace();
        if local == Field::Unknown
            && matches!((parts.next(),parts.next(),parts.next()),
            (Some(a),Some(b),None) if [a,b].iter().all(|s|s.starts_with(char::is_uppercase)
                && s.chars().skip(1).all(char::is_lowercase) && !names::heading(&names::key(s))))
            && line[start..].split_whitespace().next().is_some_and(|s| {
                s.split('-').map(str::len).eq([3, 3, 4])
                    && s.chars().all(|c| c == '-' || c.is_ascii_digit())
            })
        {
            return Field::Phone;
        }
        if matches!(local, Field::Unknown | Field::Reference) {
            let clause = nearby
                .rsplit(['.', ';', '|'])
                .next()
                .unwrap_or("")
                .trim_end_matches([' ', ':'])
                .to_lowercase();
            if matches!(
                clause.trim(),
                "replacement" | "new" | "old" | "новий" | "старий" | "попередній"
            ) && (nearby.to_lowercase().contains("mobile")
                || nearby.contains("номер")
                || nearby.to_lowercase().contains("phone"))
            {
                return Field::Phone;
            }
        }
        // Question on one line, speaker and answer on the next.
        if local == Field::Unknown
            && matches!(inherited, Field::Identity | Field::Passport | Field::Tax)
            && matches!(
                prefix.trim().to_lowercase().as_str(),
                "a:" | "visitor:"
                    | "applicant:"
                    | "client:"
                    | "answer:"
                    | "відповідь:"
                    | "заявник:"
            )
        {
            return inherited;
        }
        if local == Field::Unknown {
            let nearby = &prefix[begin..];
            let lower = nearby.to_lowercase();
            let tail = lower.trim_end_matches(|c: char| !c.is_alphanumeric());
            // A correction or the two sides of a document may refer to
            // a field named in the preceding sentence.
            if [
                "front",
                "reverse",
                "back",
                "correct value",
                "correct number",
                "виправлено",
                "у заяві",
                "у довідці",
            ]
            .iter()
            .any(|x| tail.ends_with(x))
            {
                for prior in tail.rsplit(['.', '?', '!']).skip(1).take(2) {
                    let role = super::text_roles::role(prior);
                    if matches!(role, Field::Identity | Field::Tax | Field::Passport) {
                        return role;
                    }
                    // Look through one preceding front/back value only.
                    if !prior.trim().starts_with("front:") {
                        break;
                    }
                }
            }
        }
        local
    };
    // Preserve byte offsets for the original value and the text after it.
    let mut search = line
        .replace('\u{a0}', "  ")
        .replace(['\u{202f}', '\u{2009}'], "   ");
    contacts::exclude_ipv4(&mut search);
    for bank in banking::find(line, &emails, field_at) {
        search.replace_range(bank.span.clone(), &"#".repeat(bank.span.len()));
        if field_at(bank.span.start) != Field::Order {
            hits.push(Contact {
                span: bank.span,
                kind: bank.kind,
                tier: bank.tier,
            });
        }
    }
    // Do not greedily treat two complete numbers as one formatted phone.
    static LONG_NUMBER: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\b[0-9]{9,19}\b").unwrap());
    for number in LONG_NUMBER.find_iter(line) {
        let end = number.end();
        if search[end..].starts_with([' ', ')', '/']) {
            search.replace_range(end..end + 1, "#");
        }
    }
    for mut hit in contacts::phones(line, &search, &emails, field_at) {
        if field_at(hit.span.start) == Field::Order {
            continue;
        }
        // Parentheses outside a whole number belong to the sentence.
        let value = &line[hit.span.clone()];
        if value.starts_with('(') && !value.contains(')') && line[hit.span.end..].starts_with(')') {
            hit.span.start += 1;
        }
        hits.push(hit);
    }
    hits.retain_mut(|hit| text_numbers::keep(line, hit, field_at(hit.span.start)));
    hits
}

struct Token {
    span: Range<usize>,
    key: String,
    capital: bool,
}

fn form_label(key: &str) -> bool {
    matches!(
        key,
        "candidate"
            | "applicant"
            | "referee"
            | "cardholder"
            | "кандидат"
            | "заявник"
            | "замовник"
            | "замовниця"
            | "майстер"
            | "координаторка"
            | "оператор"
            | "вступниця"
            | "водій"
            | "claimant"
            | "auntie"
            | "escort"
            | "curator"
            | "підрядник"
            | "контакт"
            | "учасник"
            | "beneficiary"
            | "payee"
            | "holder"
            | "owner"
            | "отримувачка"
            | "одержувачка"
            | "заявниця"
            | "перекладачка"
            | "касирка"
            | "касир"
            | "забере"
            | "скажіть"
            | "фото"
    )
}

// A chat role can introduce a whole sentence. Don't learn its first word
// as a person's name and then hide every repetition throughout the thread.
fn speaker(key: &str) -> bool {
    matches!(
        key,
        "customer" | "client" | "user" | "оператор" | "клієнт" | "клієнтка" | "користувач"
    )
}

fn name_evidence(group: &[Token]) -> bool {
    group.iter().any(|w| {
        names::given(&w.key)
            || names::surname(&w.key)
            || matches!(w.key.as_str(), "hanna" | "hannah" | "ганна" | "ґанна")
    }) || group.iter().skip(1).any(|w| {
        // The tokenizer normalizes straight and curly apostrophes.
        w.key
            .strip_prefix("o'")
            .or_else(|| w.key.strip_prefix("d'"))
            .is_some_and(|tail| tail.chars().count() >= 3)
    })
}

// Restrict these exclusions to unlabelled title-case phrases. A person
// explicitly identified as "Name: River Street" still needs a match.
fn non_person_phrase(text: &str, group: &[Token], evidence: bool) -> bool {
    let first = &group[0];
    let last = group.last().unwrap();
    let before = text[..first.span.start].trim_end_matches([' ', '\t']);
    let after = &text[last.span.end..];
    let numbered_street = before.ends_with(|c: char| c.is_ascii_digit())
        && matches!(
            last.key.as_str(),
            "street" | "road" | "lane" | "avenue" | "boulevard" | "drive"
        );
    let case_code = matches!(first.key.as_str(), "case" | "request" | "issue" | "object")
        && after
            .trim_start_matches(['-', '#', ' '])
            .starts_with(|c: char| c.is_ascii_digit());
    if numbered_street || case_code {
        return true;
    }
    if evidence {
        return false;
    }
    let prior = before
        .trim_end_matches(['«', '“', '"', ' ', ':'])
        .split_whitespace()
        .next_back()
        .unwrap_or("")
        .to_lowercase();
    let following = after
        .trim_start_matches(' ')
        .split(char::is_whitespace)
        .next()
        .unwrap_or("")
        .trim_end_matches(['.', ',', ':'])
        .to_lowercase();
    let clock = before
        .strip_suffix(['—', '–'])
        .unwrap_or("")
        .trim_end()
        .split_whitespace()
        .next_back()
        .unwrap_or("");
    let showtime = clock.split_once(':').is_some_and(|(h, m)| {
        (1..=2).contains(&h.len())
            && m.len() == 2
            && h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit())
    });
    showtime
        || matches!(
            prior.as_str(),
            "summary" | "title" | "зупинка" | "зупинкою" | "зупинки"
        )
        || (after.starts_with(' ')
            && matches!(
                following.as_str(),
                "studio" | "monitor" | "feature" | "theatre" | "festival"
            ))
        || matches!(
            last.key.as_str(),
            "maintenance"
                | "transfer"
                | "mode"
                | "update"
                | "notice"
                | "schedule"
                | "report"
                | "check"
                | "gateway"
        )
}

// Extra evidence for otherwise unfamiliar pairs, limited to their own line.
fn name_context(text: &str, first: &Token, last: &Token) -> bool {
    let prefix = &text[..first.span.start];
    let after = &text[last.span.end..];
    let left = prefix.trim_end_matches(' ');
    let right = after.trim_start_matches(' ');
    if (left.ends_with('|') && right.starts_with('|'))
        || (prefix.ends_with("  ")
            && after.starts_with("  ")
            && left.ends_with(|c: char| c.is_ascii_digit()))
        || right.starts_with("](mailto:")
        || right.trim_start_matches(['»', '"', ' ']).starts_with('<')
        || (prefix.ends_with('\t') && after.starts_with('\t'))
    {
        return true;
    }
    let before = prefix.trim_end_matches([' ', '\t']);
    if after.starts_with(':') && (before.is_empty() || before.ends_with(['\n', '\r'])) {
        return true;
    }
    let at = before.char_indices().rev().nth(64).map_or(0, |(i, _)| i);
    let local = before[at..]
        .rsplit(['\r', '\n'])
        .next()
        .unwrap_or("")
        .to_lowercase();
    let leading = local.trim_end_matches([' ', '—', '–', ':', '«', '“', '"', ',', '→']);
    let role = leading.split_whitespace().next_back().unwrap_or("");
    // In a roster the name may follow a label, timestamp, or numbered role.
    let speaker_time = local.split_whitespace().next_back().is_some_and(|s| {
        s.split_once(':').is_some_and(|(h, m)| {
            (1..=2).contains(&h.len())
                && m.len() == 2
                && h.bytes().chain(m.bytes()).all(|c| c.is_ascii_digit())
        })
    });
    let next = right
        .split_whitespace()
        .next()
        .unwrap_or("")
        .trim_end_matches([',', '.', '?', '!']);
    if (matches!(role, "can" | "could" | "will" | "would" | "did" | "does")
        && matches!(
            next,
            "meet"
                | "help"
                | "call"
                | "confirm"
                | "attend"
                | "send"
                | "join"
                | "check"
                | "come"
                | "bring"
        ))
        || (introduction(role)
            && !matches!(role, "can" | "could" | "will" | "would" | "did" | "does"))
        || matches!(
            role,
            "вестиме"
                | "виступить"
                | "виступає"
                | "говорить"
                | "підпише"
                | "записав"
                | "записала"
        )
        || leading.ends_with("measurements for")
        || leading.ends_with("suggestion of")
        || matches!(role, "badge" | "signature" | "byline" | "перепустка")
            && local.ends_with(['→', ':'])
    {
        return true;
    }
    if matches!(
        role,
        "i’m"
            | "i'm"
            | "it's"
            | "it’s"
            | "це"
            | "забере"
            | "фото"
            | "скажіть"
            | "замість"
            | "holder"
            | "заявника"
            | "заявниці"
            | "автора"
            | "авторки"
            | "interpreter"
            | "translator"
    ) || (speaker_time && after.starts_with(':'))
        || leading.ends_with("should read")
        || leading.ends_with("за паспортом")
        || (role == "for"
            && right.starts_with(',')
            && right
                .chars()
                .take(48)
                .collect::<String>()
                .to_lowercase()
                .contains("passport"))
        || (right.starts_with('·')
            && before.ends_with(['\n', '\r'])
            && (accented_latin(&first.key) || last.key.contains('-')))
        || after.starts_with(" ↔")
        || local.ends_with('↔')
        || local.ends_with("підпис")
        || local.ends_with("імені")
        || local.ends_with("замість")
        || local.ends_with("by /s/")
        || local.ends_with("cn=")
        || local.ends_with("reviewed by")
        || local.ends_with("signed by")
        || local.ends_with("напишіть")
    {
        return true;
    }
    // Document lists often put the holder after the document number.
    local.ends_with(['—', '–'])
        && (local.contains("passport") || local.contains("паспорт") || local.contains("id-картк"))
}

// Latin extended letters are weak evidence alone. A run of several
// differently accented words can disambiguate multilingual bylines.
fn accented_latin(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c,'\u{00c0}'..='\u{024f}'|'\u{1e00}'..='\u{1eff}'))
}

// A repeated spelling can have different roles. Require explicit
// object syntax to override even a known name or a repeated match.
fn object_slot(prefix: &str, suffix: &str, value: &str) -> bool {
    let start = prefix.char_indices().rev().nth(64).map_or(0, |(i, _)| i);
    let left = prefix[start..]
        .rsplit(['\n', '\r', ';', '.'])
        .next()
        .unwrap_or("")
        .trim_end()
        .to_lowercase();
    let end = suffix
        .char_indices()
        .nth(64)
        .map_or(suffix.len(), |(i, _)| i);
    let right = suffix[..end].trim_start().to_lowercase();
    let label = left.trim_end_matches(['«', '“', '"', ' ', ':', '—', '→', '=']);
    let key = label.split_whitespace().next_back().unwrap_or("");
    let quoted = left.ends_with(['«', '“', '"']) && right.starts_with(['»', '”', '"']);
    let kind = value
        .split_whitespace()
        .next_back()
        .unwrap_or("")
        .to_lowercase();
    (quoted
        && matches!(
            key,
            "book"
                | "album"
                | "film"
                | "novel"
                | "кабінет"
                | "роман"
                | "експозиції"
                | "тема"
                | "секції"
                | "подія"
        ))
        || matches!(
            kind.as_str(),
            "lane" | "street" | "road" | "avenue" | "drive"
        ) && right.starts_with("itself")
        || matches!(kind.as_str(), "pier" | "station" | "airport" | "terminal")
            && (label.ends_with("speaking from") || label.ends_with("live from"))
        || left.is_empty()
            && right.strip_prefix(',').is_some_and(|s| {
                s.trim_start()
                    .split_once(',')
                    .is_some_and(|(year, credit)| {
                        year.len() == 4
                            && year.bytes().all(|c| c.is_ascii_digit())
                            && credit.trim_start().starts_with("gift of ")
                    })
            })
}

// Only an unconfirmed, two-word title-case suggestion can be a caption.
// Walk sorted UTF-16 offsets once. Keep fallback results if inference fails.
pub(crate) fn review_names(text: &str, matches: &mut Vec<TextMatch>) {
    let mut chars = text.chars();
    let mut units = 0;
    let mut advance = |target| {
        while units < target {
            units += chars.next().expect("internal text range").len_utf16();
        }
        text.len() - chars.as_str().len()
    };
    matches.retain(|m| {
        if m.kind != "name" || m.tier != "low" {
            return true;
        }
        let start = advance(m.start);
        let end = advance(m.end);
        let mut parts = text[start..end].split_whitespace();
        let (Some(first), Some(last), None) = (parts.next(), parts.next(), parts.next()) else {
            return true;
        };
        if !first.starts_with(char::is_uppercase) || !last.starts_with(char::is_uppercase) {
            return true;
        }
        !descriptive_phrase(
            &text[..start],
            &text[end..],
            &names::key(first),
            &names::key(last),
        )
    });
}

// Capitalization is common in interfaces, addresses, schedules and titles.
// Only use non-person cues on an unlabelled, otherwise unsupported phrase.
fn descriptive_phrase(prefix: &str, suffix: &str, first: &str, last: &str) -> bool {
    let start = prefix.char_indices().rev().nth(85).map_or(0, |(i, _)| i);
    let before = prefix[start..]
        .rsplit(['\r', '\n', ';', '!', '?'])
        .next()
        .unwrap_or("")
        .trim_end();

    let end = suffix
        .char_indices()
        .nth(85)
        .map_or(suffix.len(), |(i, _)| i);
    let after = suffix[..end]
        .split(['\r', '\n', ';', '!', '?'])
        .next()
        .unwrap_or("")
        .trim_start();
    let left = before
        .trim_end_matches(['«', '“', '"', ' ', ':', '=', '—'])
        .to_lowercase();
    let prior = left.split_whitespace().next_back().unwrap_or("");
    let right = after
        .trim_start_matches(['»', '”', '"', ' '])
        .to_lowercase();
    // A heading introducing a count, price, score or code.
    let payload = right.trim_start_matches([':', '—', '–', '-', ' ', '#', '№', '=']);
    // A contact beside a name can be the only evidence in a roster.
    if payload.starts_with('+')
        || payload
            .split_whitespace()
            .next()
            .is_some_and(|v| v.contains('@'))
        || payload
            .chars()
            .take_while(|c| c.is_ascii_digit() || " ()-.".contains(*c))
            .filter(char::is_ascii_digit)
            .count()
            >= 7
    {
        return false;
    }
    if payload.starts_with(char::is_numeric)
        && (before.is_empty() || before.ends_with(char::is_numeric))
    {
        return true;
    }
    static FIELD: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?x)^(?:
            number|code|type|status|date|address|reference|id|identifier|amount|total|account
            |format|details|information|bank|banking|card|phone|mobile|passport|tax|error|version
            |settings|options|menu|tools|data|system|service|request|receipt|payment|invoice|order
            |delivery|summary|report|schedule|notice|warning|access|control|support|tracking
            |transfer|номер|рахунок|переказ|квитанція|реєстр|відділ|заява|виплата|повернення
            |платіж|статус|код|дата|сума|форма|доставка|операція
        )$",
        )
        .unwrap()
    });
    if FIELD.is_match(last)
        || FIELD.is_match(first) && (before.is_empty() || right.starts_with([':', '=']))
    {
        return true;
    }
    static OBJECT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?x)\b(?:
            title|titlecard|headings?|posters?|catalog|monument|landmark|signage|junction
            |directions|district|concert|performance|installation|gate|marker|premiere|lighting
            |preview|printer|toner|diagnostics|guide|trail|route|labels?|software|upgrade|buttons?
            |tabs?|menus?|sports?|season|goal|trophy|club|schedule|ticket|compartment|platform
            |league|feed|scoreboard|station|railway|rain|forecast|weather|forest|reserve|trees?
            |habitat|wildlife|birds?|species|plaza|trains?|exhibition|halls?|paint|road|stores?
            |prices?|books?|films?|paintings?|art|sculpture|display|track|invitation|pattern
            |fabric|tile|playlist|section|tab|page|sign|entrance|exit|rail|train|bus|cabin
            |building|garden|island|hills?|valley|towers?|court|county|harbor|hotels?|harbour
            |center|centre|theater|square|studio|factory|rovers|tournament|game|round|scored|beat
            |won|tool|heading|volume|series|dish|coffee|tea|bread|soup|salad|recipe|lunch|music
            |sound|audio|video|logo|colour|shade|channel|magazine|newspaper|edition|headline
            |release|album|song|exhibit|artwork|gallery|brand|product|company|shop|model|mode
            |select|click|choose|folder|file|map|stop|street|avenue|city|team|score|versus|vs
            |match|room|venue|school|restaurant|color|font|package|warehouse|depot|plant|terminal
            |version|network|project|collection|catalogue|programme|program|stage|screen|device
            |camera|library|museum|theatre|festival|patterns?|specials|projection
            |(?:експозиці|зал[иаі]|секці|тема|режим|сорт|постанов|фестиваль|трансляц|випуск|кліп|ролик|відео|страв|печив|чай|стенд|товар
            |покажчик|напис|зупин|столиц|станц|метео|погод|област|вітер|театр|марка|сукн|тканин
            |детал|пункт|каса|касі|поштомат|наклейк|технічн|режим|назв|хор|гурт|плакат|стрічк
            |виставк|афіш|марку|рецепт|суп|видання|журнал|збірк|текст|магазин|кав’ярн|вивіск
            |відділен|карті|інсталяц|ілюстрац|шахов|футбол|поїзд|потяг|зупинц|збірн|вокзал|сектор
            |район|вулиц|мост|порт|книг|книж|альбом|пісн|фільм|вистав|картин|твор|колекц|галере
            |бренд|кнопк|меню|оберіть|виберіть|натисн|папк|файл|етикет|маршрут|платформ|площ|парк
            |місто|клуб|команд|рахунок|матч|турнір|кімнат|готел|кольор|колір|шрифт|склад|будин
            |термінал|мереж|проєкт|сері|видан|каталог|канал|програм|пристр|екран|музей|школ|кафе)\w*)\b").unwrap()
    });
    // Stop at sentence boundaries. In prose, require the governing
    // noun next to the phrase, not an unrelated word later in the line.
    let left = left.rsplit(['.', ',']).next().unwrap_or("");
    let right = right.split(['.', ',']).next().unwrap_or("");

    let contextual = OBJECT.is_match(left) || OBJECT.is_match(right);
    let quoted = before.ends_with(['«', '“', '"']) && after.starts_with(['»', '”', '"']);
    let heading = before.is_empty() && after.starts_with(['—', '–', '-', ':', '=', '|', '·']);

    let place_type = matches!(
        last,
        "square"
            | "street"
            | "lane"
            | "drive"
            | "road"
            | "bridge"
            | "station"
            | "avenue"
            | "city"
            | "gallery"
            | "hotel"
            | "school"
            | "museum"
            | "club"
            | "centre"
            | "center"
            | "hall"
            | "studio"
            | "market"
            | "store"
            | "festival"
            | "airport"
            | "harbour"
            | "парк"
            | "вокзал"
            | "площа"
    );
    let noun = OBJECT.is_match(first) || OBJECT.is_match(last);
    let coordinate =
        before.ends_with(char::is_numeric) && (after.is_empty() || after.starts_with([',', ';']));
    let competition = matches!(prior, "vs" | "versus")
        || right.starts_with("vs ")
        || right.starts_with("versus ");
    // "To" and "from" commonly introduce recipients. A place-like
    // surname or one preposition is insufficient in ordinary prose.
    let spatial = matches!(
        prior,
        "at" | "near"
            | "in"
            | "via"
            | "towards"
            | "between"
            | "through"
            | "біля"
            | "на"
            | "між"
            | "через"
    );
    let address = place_type && (spatial || coordinate || quoted || heading);
    let attached_code = after
        .strip_prefix('-')
        .is_some_and(|s| s.starts_with(char::is_numeric))
        && suffix.starts_with('-');
    let markup = before.ends_with("##")
        || (before.ends_with('→') && before.split_whitespace().count() >= 3 && after.is_empty())
        || heading && after.starts_with('·') && after.chars().any(char::is_numeric);
    let entry = after
        .strip_prefix(',')
        .is_some_and(|s| s.starts_with(char::is_numeric) && s.contains(','));
    let score = before.ends_with(char::is_numeric) && before.contains('—');
    let street = before.ends_with(char::is_numeric)
        && right.split_whitespace().next().is_some_and(|s| {
            matches!(
                s,
                "st" | "street"
                    | "avenue"
                    | "lane"
                    | "road"
                    | "drive"
                    | "way"
                    | "court"
                    | "boulevard"
                    | "place"
                    | "parkway"
                    | "square"
            )
        });
    if attached_code || markup || entry || score || street {
        return true;
    }
    // Treat an object category and a syntactic cue as independent evidence.
    let title = quoted && contextual;
    // A field's own label has more weight than a noun elsewhere in prose.
    static LABEL: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?x)\b(?:subject|topic|zone|track|studio|film|fabric|material|venue|location|destination|projection|title|bank|album|colour|color|lot\s+\d+|місце|банк|режим|станція|тема|секція|подія)$"
    ).unwrap()
    });
    let label = left.trim_end_matches([' ', '→', '–', '—', ':', '=']);
    if LABEL.is_match(label)
        && (before.ends_with(['→', '–', '—', ':', '='])
            || matches!(prior, "studio" | "destination" | "projection")
            || quoted)
    {
        return true;
    }
    // Preserve list context across commas but never across sentences.
    let sentence = before.rsplit('.').next().unwrap_or("").to_lowercase();
    static LIST: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?x)\b(?:specials|patterns|flavours|flavors|colours|colors|stops|stations|routes|зупинках|станціях|маршрути|кольори|сорти)\b"
    ).unwrap()
    });
    let listing = LIST.is_match(&sentence)
        && (sentence.ends_with(':')
            || LIST.is_match(prior)
            || matches!(prior, "and" | "or" | "та" | "і" | "або")
            || sentence.ends_with(','));
    static EVENT: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
        r"(?x)^(?:[—–-]\s*(?:doors|admission|entry|last\s+entry|opening|closing|вхід|відкриття)\b|(?:advance|win|qualify)\s+on\s+(?:points|penalties|aggregate)\b)"
    ).unwrap()
    });
    let legend = matches!(prior, "means" | "означає") && label.split_whitespace().count() == 2
        || before.ends_with(['—', '–']);
    let color = matches!(
        label.split_whitespace().next_back().unwrap_or(""),
        "жовтий" | "зелений" | "червоний" | "синій" | "red" | "green" | "blue" | "yellow"
    );
    let location = matches!(last, "pier" | "balcony" | "terminal" | "зала" | "браму")
        && (spatial || prior == "the" || heading || before.is_empty())
        || spatial
            && (left.contains("lift ") || left.contains("station ") || left.contains("bus "))
        || matches!(
            first,
            "destination" | "projection" | "location" | "origin" | "venue"
        ) && (left.trim().is_empty() || before.is_empty())
        || matches!(last, "school" | "college" | "university")
            && left.trim_start().starts_with("at ")
        || left.ends_with("photo of")
        || left.ends_with("tickets say")
        || spatial && (right.starts_with("school") || right.starts_with("station"));
    if listing
        || location
        || EVENT.is_match(right)
        || legend && (color || matches!(prior, "means" | "означає"))
    {
        return true;
    }
    let recipient = matches!(prior, "to" | "from" | "до" | "for" | "від" | "для");
    let prose = !recipient && after.starts_with(char::is_lowercase) && (contextual || noun);

    let caption = before.is_empty()
        && (right.starts_with("contains ")
            || after.starts_with(',')
                && after.contains(',')
                && after
                    .split(',')
                    .nth(2)
                    .is_some_and(|part| part.trim().starts_with(char::is_numeric)));
    address
        || competition
        || title
        || caption
        || prose
        || contextual && (heading || spatial || before.is_empty())
        || noun && (coordinate || heading || before.is_empty() || quoted || spatial)
}

// A sentence opener or a job title can share the casing of a person's
// name. Consume it as context only when a complete pair follows.
fn introduction(word: &str) -> bool {
    matches!(
        word,
        "can"
            | "could"
            | "will"
            | "would"
            | "did"
            | "does"
            | "ask"
            | "send"
            | "tell"
            | "meet"
            | "replace"
            | "notify"
            | "contact"
            | "invite"
            | "email"
            | "message"
            | "thank"
            | "зателефонуй"
            | "зателефонуйте"
            | "напиши"
            | "передай"
            | "запросіть"
            | "повідомте"
            | "викладач"
            | "викладачка"
            | "бухгалтер"
            | "бухгалтерка"
            | "учасниця"
            | "координатор"
            | "організаторка"
            | "доповідач"
            | "доповідачка"
            | "редактор"
            | "редакторка"
    )
}

fn family_particle(key: &str) -> bool {
    names::particle(key)
        || matches!(
            key,
            "ель"
                | "аль"
                | "ван"
                | "фон"
                | "де"
                | "дель"
                | "да"
                | "ді"
                | "el"
                | "della"
                | "das"
                | "do"
        )
}

fn person_names(text: &str, structured: &[Contact]) -> Vec<Contact> {
    static WORD: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b\p{L}[\p{L}\p{M}]*(?:['’ʼ-][\p{L}\p{M}]+)*\b").unwrap());
    let mut words = Vec::new();
    let mut fields = structured.iter().peekable();
    for m in WORD.find_iter(text) {
        while fields.peek().is_some_and(|hit| hit.span.end <= m.start()) {
            fields.next();
        }
        if fields.peek().is_some_and(|hit| hit.span.start < m.end()) {
            continue;
        }
        words.push(Token {
            span: m.range(),
            key: names::key(m.as_str()),
            capital: m.as_str().starts_with(char::is_uppercase),
        });
    }

    // Include particles inside a name. Spaces belong to the match,
    // but commas, tabs, sentence breaks and surrounding quotes do not.
    let joins = |a: &Token, b: &Token| {
        text[a.span.end..b.span.start]
            .chars()
            .all(|c| matches!(c, ' ' | '\u{a0}'))
    };
    let plausible = |w: &Token| {
        w.capital
            && (2..=36).contains(&w.key.chars().count())
            && !names::heading(&w.key)
            && !form_label(&w.key)
            && !matches!(
                w.key.as_str(),
                "device" | "order" | "замовлення" | "пристрій"
            )
    };
    let phrase = |group: &[Token]| {
        group
            .iter()
            .map(|w| w.key.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut known = HashSet::new();
    let mut found = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let first = &words[i];
        if introduction(&first.key)
            && !(i > 0 && (names::label(&words[i - 1].key) || form_label(&words[i - 1].key)))
            && words.get(i + 1).is_some_and(|a| {
                plausible(a)
                    && joins(first, a)
                    && words
                        .get(i + 2)
                        .is_some_and(|b| joins(a, b) && (plausible(b) || family_particle(&b.key)))
            })
        {
            i += 1;
            continue;
        }
        // Exclude introductions only at the start. "Call" can be a surname.
        if !plausible(first)
            || matches!(
                first.key.as_str(),
                "the" | "call" | "i'm" | "it's" | "це" | "for" | "put" | "та"
            )
        {
            i += 1;
            continue;
        }
        let labelled = i > 0 && {
            let prev = &words[i - 1];
            (names::label(&prev.key)
                || form_label(&prev.key)
                || matches!(prev.key.as_str(), "звати" | "call"))
                && text[prev.span.end..first.span.start].chars().all(|c| {
                    matches!(
                        c,
                        ' ' | '\t' | ':' | '=' | ',' | '"' | '«' | '“' | '—' | '–'
                    )
                })
        };
        let mut end = i + 1;
        while end < words.len() && end < i + 3 {
            let next = &words[end];
            if !next.capital && family_particle(&next.key) {
                let mut surname = end + 1;
                if words.get(surname).is_some_and(|w| {
                    matches!(
                        w.key.as_str(),
                        "der" | "den" | "la" | "le" | "las" | "los" | "ден" | "дер"
                    )
                }) {
                    surname += 1;
                }
                if words.get(surname).is_some_and(|w| {
                    plausible(w) || (surname > end + 1 && w.capital && w.key.chars().count() == 1)
                }) && words[i..=surname]
                    .windows(2)
                    .all(|pair| joins(&pair[0], &pair[1]))
                {
                    end = surname + 1;
                    // A compound family name may itself contain two words.
                    if words.get(end).is_some_and(&plausible)
                        && joins(&words[surname], &words[end])
                        && !matches!(words[end].key.as_str(), "the" | "for")
                    {
                        end += 1;
                    }
                }
                break;
            }
            if !plausible(next) || !joins(&words[end - 1], next) {
                break;
            }
            // Keep the introductory verb in "Meet Alice Morgan".
            if !labelled && names::given(&next.key) && !names::surname(&first.key) {
                break;
            }
            if end == i + 2
                && !(labelled
                    || names::surname(&next.key)
                    || names::surname(&words[end - 1].key)
                    || name_context(text, first, next)
                    || matches!(
                        words[end - 1].key.as_str(),
                        "el" | "al" | "le" | "la" | "ní" | "ben"
                    )
                    || words[i..=end]
                        .iter()
                        .filter(|w| accented_latin(&w.key))
                        .count()
                        >= 2)
            {
                break;
            }
            end += 1;
        }
        let group = &words[i..end];
        let prior = &text[..first.span.start];
        let local =
            prior[prior.char_indices().rev().nth(48).map_or(0, |(p, _)| p)..].to_lowercase();
        if [
            "місце збору",
            "зупинка",
            "мережа",
            "network name",
            "company name",
            "business name",
            "trade name",
            "under the same name",
        ]
        .iter()
        .any(|label| {
            local
                .trim_end_matches(['—', ',', ':', ' '])
                .ends_with(label)
        }) {
            i = end;
            continue;
        }
        // A field ending in an acronym, an explicit title and a location
        // after a preposition are common sources of spurious people.
        let last_key = words[end - 1].key.as_str();
        if (last_key == "pan" && text[words[end - 1].span.end..].starts_with(':'))
            || (matches!(
                last_key,
                "square" | "sound" | "bay" | "station" | "bridge" | "harbour" | "airport"
            ) && matches!(
                local.split_whitespace().next_back(),
                Some("from" | "at" | "near" | "to")
            ))
            || [
                "scene called",
                "song called",
                "book called",
                "show called",
                "film called",
            ]
            .iter()
            .any(|x| local.trim_end_matches([' ', '“', '"']).ends_with(x))
        {
            i = end;
            continue;
        }
        let evidence = name_evidence(group)
            || (group.len() > 1
                && (group.iter().any(|w| !w.capital)
                    || (group.len() == 3
                        && matches!(
                            group[1].key.as_str(),
                            "el" | "al" | "le" | "la" | "ní" | "ben"
                        ))
                    || group.iter().filter(|w| accented_latin(&w.key)).count() >= 2
                    || name_context(text, first, &words[end - 1])));
        let chat = labelled && speaker(&words[i - 1].key);
        let continues = text[group.last().unwrap().span.end..]
            .trim_start_matches([' ', '\t'])
            .starts_with(char::is_lowercase);
        if (chat && group.len() == 1 && !evidence && continues)
            || ((!labelled || chat) && group.len() > 1 && non_person_phrase(text, group, evidence))
        {
            i = end;
            continue;
        }
        let tier = if labelled {
            "high"
        } else if group.len() > 1 && evidence {
            "medium"
        } else if group.len() > 1 || names::given(&first.key) {
            "low"
        } else {
            i += 1;
            continue;
        };
        if tier != "low" {
            known.insert(phrase(group));
        }
        found.push(Contact {
            span: first.span.start..words[end - 1].span.end,
            kind: "name",
            tier,
        });
        i = end;
    }

    // Revisit exact repeats, including lowercase occurrences before the label.
    if !known.is_empty() {
        for i in 0..words.len() {
            for n in (1..=6.min(words.len() - i)).rev() {
                let group = &words[i..i + n];
                if group.iter().all(|w| w.key.len() <= 144)
                    && group.windows(2).all(|pair| joins(&pair[0], &pair[1]))
                    && known.contains(&phrase(group))
                {
                    found.push(Contact {
                        span: words[i].span.start..words[i + n - 1].span.end,
                        kind: "name",
                        tier: "medium",
                    });
                    break;
                }
            }
        }
        // A strong label wins over a repeated match at the same position.
        found.sort_by_key(|hit| (hit.span.start, hit.tier == "low"));
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(text: &str) -> Vec<(&'static str, String)> {
        let units: Vec<_> = text.encode_utf16().collect();
        let mut end = 0;
        detect(text)
            .into_iter()
            .map(|hit| {
                assert!(hit.start >= end && hit.start < hit.end);
                end = hit.end;
                (
                    hit.kind,
                    String::from_utf16(&units[hit.start..end]).unwrap(),
                )
            })
            .collect()
    }

    #[test]
    fn international_names_keep_their_own_boundaries() {
        for (line, who) in [
            ("Can Mira Wells join tomorrow?", "Mira Wells"),
            ("Invite Rosa de los Santos.", "Rosa de los Santos"),
            ("Учасниця Олена ван Дорн.", "Олена ван Дорн"),
            ("SILVA COSTA, Ana Rita", "SILVA COSTA, Ana Rita"),
        ] {
            assert_eq!(ranges(line), [("name", who.to_owned())]);
            assert_ne!(detect(line)[0].tier, "low");
        }
    }

    #[test]
    fn distinguish_people_from_repeated_place_names_and_table_values() {
        let line = "Name: Maya Lane\nWalk to Maya Lane itself.";
        assert_eq!(ranges(line), [("name", "Maya Lane".to_owned())]);
        assert_eq!(detect(line)[0].start, 6);
        assert_eq!(
            ranges("full_name,city\nSora Ito,Silver Bay"),
            [("name", "Sora Ito".to_owned())]
        );
    }

    #[test]
    fn machine_fields_do_not_consume_the_next_contact() {
        let line = "Unix time: 1735689600; landline: 2125550118";
        assert_eq!(ranges(line), [("phone", "2125550118".to_owned())]);
        assert_ne!(detect(line)[0].tier, "low");
    }

    #[test]
    fn international_bylines_and_compound_family_names() {
        for name in [
            "S. Y. de la Cruz",
            "W. T. Okeke-Adams",
            "Laila bint Hassan Al-Shammari",
            "María Teresa de la Vega",
            "Mário da Silva Neto",
            "NOVAČ, Žana",
            "Thanh Thị Nguyễn",
        ] {
            let text = format!("🎟️ {name} — 16:00");
            assert_eq!(ranges(&text), [("name", name.to_owned())]);
            assert_ne!(detect(&text)[0].tier, "low");
        }
    }

    #[test]
    fn introductions_and_headings_do_not_become_people() {
        for (sentence, name) in [
            ("I'm Owe ap Bell.", "Owe ap Bell"),
            ("Це Лада Рибак.", "Лада Рибак"),
            ("Recipient: Seul Park", "Seul Park"),
        ] {
            assert_eq!(ranges(sentence), [("name", name.to_owned())]);
            assert_ne!(detect(sentence)[0].tier, "low");
        }
        for sentence in [
            "P.S. This has changed.",
            "A film called “Birch Creek” opened.",
            "Weather from Kite Bay.",
        ] {
            assert!(detect(sentence).iter().all(|m| m.tier == "low"));
        }
    }

    #[test]
    fn both_samples_preserve_the_order_id() {
        for text in [
            "Name: Alice Morgan\nEmail: ada@example.org\nPhone: +1 (202) 555-0147\nOrder ID: 012345678\n\nPlease reply to ada@example.org.",
            "Ім’я: Олена Коваленко\nПошта: ada@example.org\nТелефон: +380 67 123 4567\nНомер замовлення: 012345678\n\nВідповідь на ada@example.org.",
        ] {
            let hits = detect(text);
            assert_eq!(hits.iter().map(|m| m.kind).collect::<Vec<_>>(), ["name", "email", "phone", "email"]);
            assert!(hits.iter().all(|m| m.tier == "high"));
        }
    }

    #[test]
    fn chat_starters_do_not_seed_repeats() {
        let text = "Client: Please reset the password.\nКлієнтка: Доставка затрималась.\nPlease respond.\nCustomer: Call me later.\nCustomer: Jane Reed, thanks.";
        assert_eq!(ranges(text), [("name", "Jane Reed".into())]);
        assert_eq!(ranges("Call Alice Reed."), [("name", "Alice Reed".into())]);
        assert_eq!(ranges("Name: Mary Call"), [("name", "Mary Call".into())]);
    }

    #[test]
    fn unfamiliar_names_use_field_or_surname_evidence() {
        for s in [
            "Applicant: Mira Finch",
            "Замовниця: Віра Крук",
            "“Finn O’Brien”",
            "Pat O'Connor",
        ] {
            let hits = detect(s);
            assert_eq!(hits.len(), 1);
            assert_eq!(hits[0].kind, "name");
            assert_ne!(hits[0].tier, "low");
        }
        assert_eq!(detect("Mira Finch")[0].tier, "low");
    }

    #[test]
    fn distinguish_headings_and_numbered_streets_from_people() {
        assert!(
            detect("Service Notice\nIssue AB-123\n12 Cedar Lane, Unit 4\nNight Mode").is_empty()
        );
        assert_eq!(
            ranges("Name: River Street"),
            [("name", "River Street".into())]
        );
    }

    #[test]
    fn columns_keep_their_labels_and_stop_at_a_different_row_width() {
        let text =
            "badge_id,display_name,phone\r\n0675550188,\"Vega, Cora\",0675550188\r\n0675550188";
        assert_eq!(
            ranges(text),
            [
                ("name", "Vega, Cora".into()),
                ("phone", "0675550188".into()),
                ("phone", "0675550188".into())
            ]
        );
        assert_eq!(
            ranges("Підрядник\tІПН\nЛія Ліс\t0123456789"),
            [("name", "Лія Ліс".into()), ("tax", "0123456789".into())]
        );
    }

    #[test]
    fn headings_expire_after_one_line_including_blank_lines() {
        assert_eq!(
            ranges("Tax ID:\r\n0675550177\r\n0675550177\nІПН\n\n0675550177"),
            [
                ("tax", "0675550177".into()),
                ("phone", "0675550177".into()),
                ("phone", "0675550177".into())
            ]
        );
        assert_eq!(
            ranges("Паспорт заявника: КА 123456"),
            [("passport", "КА 123456".into())]
        );
    }

    #[test]
    fn unicode_separators_preserve_offsets_and_local_keys() {
        let text = "📞 {\"device_id\":\"0675550111\",\"phone\":\"+380\u{202f}67\u{a0}555\u{2009}01 11\"} ada@example.org";
        assert_eq!(
            ranges(text),
            [
                ("phone", "+380\u{202f}67\u{a0}555\u{2009}01 11".into()),
                ("email", "ada@example.org".into())
            ]
        );
    }

    #[test]
    fn bylines_particles_and_speaker_labels_preserve_boundaries() {
        let text = "A. B. Quinn / Léa de la Cruz\nMira Finch: Yes.\nATTENDEE;CN=Uma Roe:mailto:u@example.net";
        assert_eq!(
            ranges(text),
            [
                ("name", "A. B. Quinn".into()),
                ("name", "Léa de la Cruz".into()),
                ("name", "Mira Finch".into()),
                ("name", "Uma Roe".into()),
                ("email", "u@example.net".into())
            ]
        );
        assert!(detect(text).iter().all(|m| m.tier != "low"));
        assert_eq!(
            ranges("A. B. Quinn@example.org"),
            [("email", "Quinn@example.org".into())]
        );
        assert!(detect("SUMMARY:Science Week\n19:30 — Paper Boats\nObject REF-3456").is_empty());
    }

    #[test]
    fn numeric_context_is_local_and_preserves_contacts() {
        let text = "Build number: 3125550194; phone: 3125550194\nSerial number: 0505550142. Call 0505550142\nISBN 978-1-4028-9462-6";
        assert_eq!(
            ranges(text),
            [
                ("phone", "3125550194".into()),
                ("phone", "0505550142".into())
            ]
        );
        let hits = detect("Case 3125550194. Tel: 3125550194");
        assert_eq!(
            hits.iter().map(|m| m.tier).collect::<Vec<_>>(),
            ["low", "high"]
        );
        assert_eq!(
            ranges("Код черги: 005671071 | National ID: 005671071"),
            [("identity", "005671071".into())]
        );
        assert_eq!(
            ranges("Asset barcode +44 7700 900481"),
            [("phone", "+44 7700 900481".into())]
        );
    }

    #[test]
    fn text_table_labels_and_numeric_roles() {
        assert_eq!(
            ranges(
                "transaction_id,phone,card_number\r\n4512783062958123,2025550192,4242424242424242"
            ),
            [
                ("phone", "2025550192".into()),
                ("card", "4242424242424242".into())
            ]
        );
        assert_eq!(
            ranges("ІПН працівника: 2763458710\nTaxId: 2134567890"),
            [("tax", "2763458710".into()), ("tax", "2134567890".into())]
        );
        assert_eq!(
            ranges("Barcodes:\n0675550181\n0675550182\n\n0675550183"),
            [("phone", "0675550183".into())]
        );
    }

    #[test]
    fn a_single_reference_cannot_label_the_rest_of_a_list() {
        assert_eq!(
            ranges("Student number\n0123456789\n0675550187"),
            [("phone", "0675550187".into())]
        );
        assert_eq!(
            ranges("Vendor: 0675550187"),
            [("phone", "0675550187".into())]
        );
        assert_eq!(
            ranges("Прошу перевірити документи особисто. ID-картка:\r\n012345679"),
            [("identity", "012345679".into())]
        );
    }

    #[test]
    fn numeric_roles_stop_at_separators_and_respect_fresh_labels() {
        assert_eq!(ranges("Part number: 0675550191; mobile: 0675550191\nTaxpayer ID (individual): 3121789426\nPersonal ID (national) 004281325"),
            [("phone","0675550191".into()),("tax","3121789426".into()),("identity","004281325".into())]);
        assert_eq!(
            ranges("Passport for travel: ZX 654321. Printed as ZX654321. Order ID: ZX654321"),
            [
                ("passport", "ZX 654321".into()),
                ("passport", "ZX654321".into())
            ]
        );
        assert_eq!(
            ranges("2001029341 — податковий код\n0675550163 — номер заявки"),
            [("tax", "2001029341".into())]
        );
    }

    #[test]
    fn initials_and_json_preserve_name_edges() {
        assert_eq!(
            ranges("K. Ada Flint\nMara T. Pine\n{\"first\":\"Zara\",\"last\":\"Bell\"}"),
            [
                ("name", "K. Ada Flint".into()),
                ("name", "Mara T. Pine".into()),
                ("name", "Zara".into()),
                ("name", "Bell".into())
            ]
        );
    }

    #[test]
    fn reference_suffixes_and_chat_roles_are_not_names() {
        assert!(detect("Оператор: Надішліть форму.").is_empty());
        assert_eq!(
            ranges("Документ 44/Б. Вступниця Емма Сич"),
            [("name", "Емма Сич".into())]
        );
        assert_eq!(
            ranges("National ID. Front: 003456780. Reverse: 003456780."),
            [
                ("identity", "003456780".into()),
                ("identity", "003456780".into())
            ]
        );
    }

    #[test]
    fn structured_fields_stay_distinct() {
        let text = "💳 Card: 4111 1111 1111 1111; IBAN: GB82 WEST 1234 5698 7654 32.\r\nІПН: 0675550111; Passport No. XX123456; ID-картка: 012 345 678.\nПристрій: Device ID 012345678. Order ID: 0675550111";
        assert_eq!(
            ranges(text),
            [
                ("card", "4111 1111 1111 1111".into()),
                ("iban", "GB82 WEST 1234 5698 7654 32".into()),
                ("tax", "0675550111".into()),
                ("passport", "XX123456".into()),
                ("identity", "012 345 678".into()),
            ]
        );
    }

    #[test]
    fn repeated_addresses_and_phones_keep_punctuation_and_line_breaks() {
        let text = "🚀 Привіт. іра+tag@example.org. іра+tag@example.org!\r\n\t(0675550111) 0675550111\n📞 0675550111 0675550111";
        assert_eq!(
            ranges(text),
            [
                ("email", "іра+tag@example.org".into()),
                ("email", "іра+tag@example.org".into()),
                ("phone", "0675550111".into()),
                ("phone", "0675550111".into()),
                ("phone", "0675550111".into()),
                ("phone", "0675550111".into()),
            ]
        );
    }

    #[test]
    fn exact_name_repeats_keep_original_spelling() {
        let text = "мар’яна ковальчук\r\nПІБ: Марʼяна  Ковальчук! Meet Alice Morgan.\nALICE MORGAN";
        assert_eq!(
            ranges(text),
            [
                ("name", "мар’яна ковальчук".into()),
                ("name", "Марʼяна  Ковальчук".into()),
                ("name", "Alice Morgan".into()),
                ("name", "ALICE MORGAN".into()),
            ]
        );
    }

    #[test]
    fn ignore_operational_numbers_and_ocr_substitutions() {
        for s in [
            "",
            "IP: 192.168.100.100",
            "Код пристрою: 012345678",
            "Device ID: 4111111111111111",
            "2027-10-01",
            "example@\nexample.org",
            "+380(67)12345O7",
            "Order ID: +380671234567",
        ] {
            assert!(detect(s).is_empty());
        }
    }

    #[test]
    fn long_utf8_input_preserves_last_offset_without_returning_text() {
        let text = format!("{} Пошта: 1234567890@example.org", "🟦ї".repeat(30000));
        let hits = detect(&text);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].end, text.encode_utf16().count());
        let response = serde_json::to_value(&hits[0]).unwrap();
        assert_eq!(response.as_object().unwrap().len(), 4);
        assert!(response.get("value").is_none());
    }
}
