//! Keep the original row's field labels when OCR gutters split values.
//! A value can use its own label, or a short aligned heading just above it.
use super::{banking, Word};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Field {
    Phone,
    Tax,
    Passport,
    Identity,
    Card,
    Iban,
    Order,
    Network,
    Person,
    CopyBlock,
    Product,
    Reference,
    BarcodeList,
    Unknown,
}

pub(super) fn classify(text: &str) -> Field {
    use Field::*;
    let cleaned = text.trim_end_matches(|c: char| !c.is_alphanumeric());
    // OCR can mix Latin and Cyrillic capitals in a bank label. Keep the
    // title-case Ukrainian first name distinct from an all-caps label.
    if let Some(token) = cleaned.split_whitespace().last() {
        let canonical = token
            .replace('І', "I")
            .replace('В', "B")
            .replace('А', "A")
            .replace('Н', "N")
            .replace('М', "M");
        if matches!(canonical.as_str(), "IBAN" | "IBAM") {
            return Iban;
        }
    }
    let mut words = cleaned.split_whitespace().rev().map(|s| {
        s.trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase()
    });
    let last = words.next().unwrap_or_default();
    let prior = words.next().unwrap_or_default();
    let normalized = cleaned
        .to_lowercase()
        .replace(['і', '1'], "i")
        .replace(['-', '‑', '–'], " ");
    let label = normalized.split_whitespace().collect::<Vec<_>>();
    let core = match label.as_slice() {
        [base @ .., "no" | "number" | "номер"] => base,
        _ => label.as_slice(),
    };
    match core {
        [.., "track" | "truck" | "page" | "pager" | "notification", "id"]
        | [.., "чек"]
        | [.., "номер", "перепустки"] => return Order,
        [.., "id" | "i0", "картка"] => return Identity,
        [.., "card_number"] => return Card,
        // Mixed-script OCR sometimes loses the first two letters of картка.
        [.., "id", suffix]
            if suffix.len() == 5
                && suffix.ends_with("rka")
                && suffix.bytes().all(|b| b.is_ascii_alphabetic()) =>
        {
            return Identity
        }
        [.., "passport" | "паспорт" | "паспорта" | "паспорту"] => {
            return Passport
        }
        // Ukrainian OCR may substitute Cyrillic Р or a zero for Latin D.
        [.., "iр" | "i0" | "iд" | "iо" | "io", "картка" | "картки"]
        | [.., "id" | "ld" | "io" | "ip" | "ib", "karka" | "kapka" | "karta" | "kartka" | "kaptka" | "kapta"]
        | [.., "id" | "ld" | "identity", "card" | "картка" | "картки"]
        | [.., "national" | "personal", "id"]
        | [.., "посвiдчення", "особи"] => return Identity,
        [.., "device" | "order", "id" | "ld"]
        | [.., "id", "пристрою" | "замовлення"]
        | [.., "код" | "номер" | "koa" | "kod", "пристрою"] => return Order,
        [.., "tax", "id"] => return Tax,
        _ => {}
    }
    // OCR can merge the two upright strokes of an uppercase tax heading.
    if banking::tax_label(&last)
        || matches!(last.as_str(), "шн" | "щн" | "іп" | "пн" | "ін")
        || matches!(
            cleaned.split_whitespace().last(),
            Some("шн" | "щн" | "ШН" | "ЩН" | "ІП" | "ПН" | "ІН")
        )
        || (last.chars().count() == 6
            && last
                .chars()
                .zip("рнокпп".chars())
                .filter(|(a, b)| a != b)
                .count()
                <= 1)
    {
        return Tax;
    }
    // A sole proprietor field may include the owner's name between
    // the tax label and the value. Do not cross another value or field.
    if cleaned.contains("ФОП") || cleaned.contains("фоп") {
        let extra = words.by_ref().take(4).collect::<Vec<_>>();
        let mut owner = std::iter::once(last.as_str())
            .chain(std::iter::once(prior.as_str()))
            .chain(extra.iter().map(String::as_str));
        for i in 0..=3 {
            let Some(part) = owner.next() else { break };
            if part == "фоп"
                && i > 0
                && owner.next().is_some_and(|v| {
                    banking::tax_label(v)
                        // OCR can merge the first two letters of ІПН into Ш.
                        || matches!(v,"шн"|"щн"|"іп"|"пн"|"ін")
                })
            {
                return Tax;
            }
            if part.is_empty()
                || !part
                    .chars()
                    .all(|c| c.is_alphabetic() || "'’ʼ-".contains(c))
            {
                break;
            }
        }
    }
    match (prior.as_str(), last.as_str()) {
        (_, "копія" | "konia" | "copy" | "duplicate") => CopyBlock,
        ("tax", "id" | "number") | ("податковий", "номер") => Tax,
        ("card", "number" | "no") | ("номер", "картки") => Card,
        ("phone" | "mobile", "number" | "no") | ("номер", "телефону") => Phone,
        (_, "merchant" | "vendor") => Product,
        ("product" | "item" | "file" | "company", "name") => Product,
        ("номер", "договору" | "контракту" | "поліса" | "відправлення")
        | ("код", "бригади")
        | (_, "артикул" | "договір")
        | ("packet", "count" | "id")
        | ("session" | "application" | "bike" | "volume" | "boarding", "id")
        | ("room" | "lock", "code")
        | ("bag", "tag")
        | ("shelf", "number")
        | ("код", "проєкту" | "проекту")
        | (_, "квиток")
        | ("booking" | "member" | "stream" | "trace", "id")
        | ("customer", "number")
        | ("код", "маршруту")
        | (_, "run_id" | "batch_id" | "order_id")
        | (
            "badge" | "patient" | "receipt" | "serial" | "batch" | "contract" | "order" | "invoice"
            | "ticket" | "tracking" | "shipment",
            "code" | "number" | "id" | "no",
        )
        | ("номер" | "homep" | "код" | "id", "замовлення" | "накладної" | "заявки") => {
            Order
        }
        ("ip" | "ipv4" | "source", "address") | ("default", "gateway") | ("шлюз", "мережі") => {
            Network
        }
        ("full" | "client" | "employee" | "customer" | "contact", "name") => Person,
        ("контактна", "особа") | ("contact", "person") | ("emergency", "contact") => {
            Person
        }
        (_, "отримувач" | "піб" | "name" | "прізвище") => Person,
        (_, "iban" | "іban" | "ibаn" | "іваn") => Iban,
        (_, "ip" | "ipv4" | "gateway" | "dns" | "шлюз" | "ip-адреса" | "ip-адрес") => {
            Network
        }
        (_, "order" | "invoice" | "tracking" | "замовлення" | "накладна") => {
            Order
        }
        (
            _,
            "phone" | "telephone" | "mobile" | "cell" | "tel" | "тел" | "моб" | "телефон"
            | "мобільний",
        ) => Phone,
        (_, "card" | "pan" | "картка" | "картки" | "картку" | "visa" | "mastercard") => {
            Card
        }
        _ => Unknown,
    }
}

pub(super) fn heading(row: &[Word]) -> Field {
    if row.len() <= 2 && row.first().is_some_and(|w| w.text.to_lowercase() == "чек") {
        return Field::Order;
    }
    if let [.., a, b] = row {
        if a.text.eq_ignore_ascii_case("pager") && b.text.eq_ignore_ascii_case("id") {
            return Field::Order;
        }
    }
    if row.is_empty()
        || row.len() > 4
        || row.iter().any(|w| {
            let token = w.text.to_lowercase();
            token.contains('@')
                || (token.chars().any(|c| c.is_ascii_digit())
                    && !matches!(
                        token.trim_end_matches(':'),
                        "1d" | "і0-картка" | "i0-картка"
                    ))
        })
    {
        return Field::Unknown;
    }
    let text = row
        .iter()
        .map(|w| w.text.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    // IBAN is sometimes followed by a role such as "recipient".
    if classify(&row[0].text) == Field::Iban && row.len() <= 2 {
        return Field::Iban;
    }
    classify(&text)
}

pub(super) struct Context<'a> {
    words: Vec<&'a Word>,
    headings: Vec<(&'a Word, &'a Word, Field)>,
}
impl<'a> Context<'a> {
    pub fn new(sections: &'a [Vec<Word>]) -> Self {
        let headings = sections
            .iter()
            .filter_map(|row| {
                let kind = heading(row);
                if kind == Field::Unknown {
                    None
                } else {
                    Some((&row[0], row.last().unwrap(), kind))
                }
            })
            .collect();
        Self {
            headings,
            words: sections
                .iter()
                .flatten()
                .filter(|w| w.column.is_none())
                .collect(),
        }
    }

    pub fn in_copy_block(&self, first: &Word) -> bool {
        let h = (first.bottom - first.y).max(8);
        self.headings
            .iter()
            .filter(|(a, b, _)| {
                a.x.abs_diff(first.x) <= h && b.bottom < first.y && first.y - b.bottom <= h * 16
            })
            .max_by_key(|(_, b, _)| b.bottom)
            .is_some_and(|(_, _, kind)| *kind == Field::CopyBlock)
    }

    pub fn field(&self, previous: &[Word], prefix: &str, first: &Word) -> Field {
        let local = classify(prefix);
        if local != Field::Unknown {
            return local;
        }
        // Stop at intervening content. A previous value never labels the next.
        if prefix.chars().any(char::is_alphanumeric) {
            return Field::Unknown;
        }
        let h = (first.bottom - first.y).max(8);
        // A label and its value may arrive in separate OCR blocks. Stay on
        // the same baseline and stop at the first intervening text.
        let aligned = |w: &Word| (w.bottom + w.y).abs_diff(first.y + first.bottom) <= h;
        if let Some(last) = previous.last() {
            if aligned(last) && last.right <= first.x {
                // OCR can keep the preceding cell and its neighbour's
                // label together, e.g. an email followed by "Invoice ID".
                if previous.len() > 2 && heading(&previous[previous.len() - 2..]) == Field::Order {
                    return Field::Order;
                }
                let prev = heading(previous);
                if prev != Field::Unknown {
                    return prev;
                }
            }
        } else if let Some((_, last, kind)) = self
            .headings
            .iter()
            .filter(|(_, w, _)| w.right <= first.x && first.x - w.right <= h * 64 && aligned(w))
            .max_by_key(|(_, w, _)| w.right)
        {
            let blocked = self
                .words
                .iter()
                .any(|w| w.x >= last.right && w.right <= first.x && aligned(w));
            if !blocked {
                return *kind;
            }
        }
        // Short tables can have too few rows for the spreadsheet pass.
        // Follow like-shaped document values up to a multi-column header.
        let shape = |s: &str| {
            let digits = s.bytes().filter(u8::is_ascii_digit).count();
            if (8..=10).contains(&digits) && s.len() == digits {
                Some(digits)
            } else if (6..=8).contains(&digits)
                && s.chars().take_while(|c| c.is_alphabetic()).count() == 2
                && s.chars().count() == digits + 2
            {
                Some(0)
            } else {
                None
            }
        };
        if let Some(form) = shape(&first.text) {
            let mut top = first.y;
            for _ in 0..32 {
                let Some(w) = self
                    .words
                    .iter()
                    .filter(|w| {
                        w.bottom <= top
                            && w.y < top
                            && top - w.bottom <= 5 * h
                            && w.x.abs_diff(first.x) <= h
                    })
                    .max_by_key(|w| w.bottom)
                else {
                    break;
                };
                if let Some((_, _, kind)) =
                    self.headings.iter().find(|(a, _, _)| std::ptr::eq(*a, *w))
                {
                    if matches!(kind, Field::Passport | Field::Identity | Field::Tax)
                        && self
                            .headings
                            .iter()
                            .any(|(a, _, _)| a.y.abs_diff(w.y) <= h && a.x.abs_diff(w.x) > 4 * h)
                    {
                        return *kind;
                    }
                    break;
                }
                if shape(&w.text) != Some(form) {
                    break;
                }
                top = w.y;
            }
        }
        // Follow an unruled identifier column only through consecutive
        // rows of aligned numbers. Stop at gaps or a new heading.
        if first.text.bytes().all(|b| b.is_ascii_digit() || b == b'.') && first.text.len() >= 9 {
            let mut top = first.y;
            for _ in 0..64 {
                let Some(w) = self
                    .words
                    .iter()
                    .filter(|w| {
                        w.bottom <= top && top - w.bottom <= h * 7 && w.x.abs_diff(first.x) <= h
                    })
                    .max_by_key(|w| w.bottom)
                else {
                    break;
                };
                if self.headings.iter().any(|(start, _, kind)| {
                    std::ptr::eq(*start, *w) && matches!(kind, Field::Order | Field::Network)
                }) {
                    return Field::Order;
                }
                if w.text.len().abs_diff(first.text.len()) > 4
                    || !w.text.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                    || w.y >= top
                {
                    break;
                }
                top = w.y;
            }
        }
        // Form fields often indent the text relative to their headings.
        self.headings
            .iter()
            .filter(|(w, end, _)| {
                w.x.abs_diff(first.x) <= h * 3 / 2
                    && end.bottom <= first.y
                    && first.y - end.bottom <= h * 3
            })
            .min_by_key(|(w, end, _)| (first.y - end.bottom, w.x.abs_diff(first.x)))
            .filter(|(_, end, _)| {
                !self.words.iter().any(|w| {
                    w.y >= end.bottom
                        && w.bottom <= first.y
                        && w.right >= first.x.saturating_sub(h)
                        && w.x <= first.right
                })
            })
            .map_or(Field::Unknown, |(_, _, kind)| *kind)
    }
}

pub(super) fn mailbox_fragment(a: &Word, b: &Word) -> bool {
    let Some((local, _)) = b.text.split_once('@') else {
        return false;
    };
    if local.is_empty()
        || a.right.abs_diff(b.x)
            > if a.text.ends_with('+') {
                (a.bottom - a.y).clamp(3, 18) / 2
            } else {
                1
            }
        || a.y.abs_diff(b.y) > 3
        || a.bottom.abs_diff(b.bottom) > 5
    {
        return false;
    }
    let prev = a.text.to_lowercase();
    !matches!(
        prev.as_str(),
        "email" | "mail" | "пошта" | "пошти" | "to" | "from" | "send" | "or" | "або"
    ) && a
        .text
        .chars()
        .all(|c| c.is_alphanumeric() || "_+-".contains(c) || (c == '.' && prev.ends_with('+')))
        && a.text.chars().count() >= 2
        && local.starts_with(char::is_alphanumeric)
}
