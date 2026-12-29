//! Infer the role of a number from the closest field, independent of the
//! spelling of separators, label order and whether this is a table or prose.
use super::Field;

fn tokens(s: &str) -> Vec<String> {
    s.split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .map(str::to_lowercase)
        .collect()
}

// Prefer a specific role over generic words like "code", "file" and "ID".
// Only cross short modifiers. Stop at unrelated values or field boundaries.
pub(super) fn role(prefix: &str) -> Field {
    use Field::*;
    let clause = prefix
        .trim_end_matches(|c: char| !c.is_alphanumeric())
        .rsplit([',', ';', '|', '\t', '\n', '{', '}', '"', '.', '!', '?'])
        .next()
        .unwrap_or("");
    // A short parenthesis may qualify a field without changing the subject.
    // Keep numbers and field boundaries intact to avoid crossing into a new field.
    let subject = clause.rsplit_once('(').and_then(|(before, tail)| {
        let (note, after) = tail.split_once(')')?;
        (note.chars().all(|c| c.is_alphabetic() || c.is_whitespace())
            && note.split_whitespace().count() <= 10
            && matches!(after.trim(), "is" | "was" | "number"))
        .then_some(before)
    });
    let parts = tokens(subject.unwrap_or(clause));
    let mut hint = Unknown;
    for (i, w) in parts.iter().rev().take(8).enumerate() {
        let word = w.as_str();
        if word.chars().any(|c| c.is_ascii_digit()) {
            break;
        }
        let kind = match word {
            "passport" | "passports" | "ppt" | "паспорт" | "паспорта" | "паспорту" => {
                Passport
            }
            "tin" | "tax" | "taxpayer" | "taxid" | "іпн" | "рнокпп" | "податковий" | "податків" => {
                Tax
            }
            // "taxpayer identification number" is a tax identifier.
            "identification"
                if parts
                    .iter()
                    .rev()
                    .nth(i + 1)
                    .is_some_and(|v| matches!(v.as_str(), "taxpayer" | "tax")) =>
            {
                Tax
            }
            "identity" | "national" | "personal" | "identification"
                if parts
                    .iter()
                    .any(|v| matches!(v.as_str(), "id" | "card" | "identification")) =>
            {
                Identity
            }
            "картки" | "картка" if parts.iter().any(|v| v == "id") => Identity,
            "телефон" | "тел" | "mobile" | "telephone" | "phone" | "callback" | "call" | "tel"
            | "sms" | "fax" | "cell" => Phone,
            "pan" | "iban" | "картка" | "картки" | "cardholder" => break,
            "serial"
            | "barcode"
            | "isbn"
            | "sku"
            | "inventory"
            | "shipment"
            | "tracking"
            | "parcel"
            | "серійний"
            | "інвентарний"
            | "штрихкод"
            | "артикул"
            | "маркування"
            | "лічильника" => Reference,
            "receipt" | "file" | "license" | "routing" | "part" | "lot" | "job" | "draw"
            | "session" | "error" | "collection" | "case" | "employee" | "pass" | "member"
            | "refund" | "batch" | "event" | "transaction" | "ticket" | "claim" | "product"
            | "device" | "order" | "support" | "invoice" | "registration"
                if hint == Reference || i == 0 && matches!(word, "event" | "member") =>
            {
                Reference
            }
            "conversation" | "термінал" | "протокол" | "рулон" if i == 0 => {
                Reference
            }
            "верстата"
            | "справи"
            | "запрошення"
            | "збірки"
            | "переказу"
            | "заявки"
            | "авіанакладної"
            | "запиту"
            | "черги"
            | "візиту"
            | "замовлення"
            | "відправлення"
            | "рейсу" => {
                if parts
                    .iter()
                    .any(|v| matches!(v.as_str(), "номер" | "код" | "ідентифікатор"))
                {
                    Reference
                } else {
                    break;
                }
            }
            "реєстраційний" if hint == Reference => Reference,
            "id"
            | "number"
            | "identifier"
            | "ref"
            | "reference"
            | "no"
            | "code"
            | "номер"
            | "код"
            | "ідентифікатор" => {
                hint = Reference;
                continue;
            }
            "or" | "та" | "або" | "but" | "to" | "with" | "і" if i > 0 => break,
            _ => continue,
        };
        return kind;
    }
    Unknown
}

// Labels following a value must be explicitly separated, never ordinary
// continuation prose. Also allow a field name in the next quoted cell.
pub(super) fn trailing(s: &str) -> Field {
    let rest = s.trim_start_matches([' ', '"']);
    if !rest.starts_with(['—', '–', '(', ';']) {
        return Field::Unknown;
    }
    // A following field with its own value cannot describe this value.
    // A semicolon can introduce a quoted caption in a CSV export.
    if rest.starts_with(';') && !rest[1..].trim_start().starts_with('"') {
        return Field::Unknown;
    }
    let phrase = rest[rest.chars().next().unwrap().len_utf8()..]
        .trim_start_matches([' ', '"', '«'])
        .split([')', ',', ';', '|', '.', '"'])
        .next()
        .unwrap_or("");
    if phrase.contains([':', '='])
        || phrase.chars().any(|c| c.is_ascii_digit())
        || phrase.split_whitespace().count() > 4
    {
        return Field::Unknown;
    }
    role(phrase)
}
