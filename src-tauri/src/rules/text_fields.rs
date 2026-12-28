//! Local labels for pasted tables, exported records and stacked forms.
//! Use offsets into the original text, even when a CSV field is quoted.
use super::{context, text_roles, Field};
use std::ops::Range;

pub(super) fn classify(prefix: &str) -> Field {
    let label = prefix.trim_end_matches(|c: char| !c.is_alphanumeric());
    let label = label
        .rsplit(['"', '{', ',', ';', '|'])
        .next()
        .unwrap_or("")
        .trim()
        .replace(['_', '‑', '-'], " ");
    let lower = label.to_lowercase();
    let mut words = lower.split_whitespace().rev();
    let last = words.next().unwrap_or_default();
    let prev = words.next().unwrap_or_default();
    // Form labels may be followed by a short linking verb in prose.
    for link in [
        " is",
        " carries",
        " reads",
        " remains",
        " не змінився",
        " не змінилася",
        " вказано",
    ] {
        if let Some(label) = lower.strip_suffix(link) {
            let field = context::classify(label.trim_end_matches(['»', '"']));
            if matches!(
                field,
                Field::Passport | Field::Identity | Field::Tax | Field::Phone
            ) {
                return field;
            }
            if label
                .trim_end_matches('»')
                .ends_with("ідентифікаційний код")
            {
                return Field::Tax;
            }
        }
    }
    if lower.ends_with("паспорт громадянина україни") {
        return Field::Passport;
    }
    match (prev, last) {
        (_, "taxid")
        | ("іпн" | "рнокпп", "працівника" | "працівниці" | "отримувача")
        | ("ідентифікаційний", "код") => Field::Tax,
        ("transaction" | "parcel" | "voyage", "id") | ("student", "number") => Field::Reference,
        ("паспорт", "серії" | "заявника" | "заявниці" | "громадянина") => {
            Field::Passport
        }
        ("id", "картки") => Field::Identity,
        (
            "sensor" | "upload" | "badge" | "device" | "claim" | "booking" | "serial" | "object",
            "number" | "id" | "reference" | "no",
        )
        | ("номер" | "код", "звернення" | "заявки" | "сесії")
        | ("property", "reference") => Field::Order,
        (_, "підрядник" | "учасник" | "applicant" | "candidate" | "contractor") => {
            Field::Person
        }
        _ => match context::classify(&label) {
            Field::Unknown => text_roles::role(prefix),
            f => f,
        },
    }
}

// Only a short standalone heading may label the very next line.
pub(super) fn heading(line: &str) -> Field {
    // Descriptions of a pasted numeric row may specify the leading field.
    if line.len() <= 512 {
        let lower = line.to_lowercase();
        if let Some(first) = lower
            .split(['.', ',', ';'])
            .find(|s| s.contains("перші ") || s.contains("first "))
        {
            if first.contains("цифр") || first.contains("digits") {
                let role = text_roles::role(first);
                if matches!(role, Field::Tax | Field::Identity | Field::Phone) {
                    return role;
                }
            }
        }
    }
    if line.len() > 512
        || line.contains(['\t', ',', ';'])
        || line.chars().any(|c| c.is_ascii_digit())
    {
        return Field::Unknown;
    }
    let line = line.rsplit(['.', '!', ';']).next().unwrap_or("").trim();
    if line.chars().count() > 64 {
        return Field::Unknown;
    }
    if line.ends_with(':')
        && matches!(
            line.trim_end_matches(':').split_whitespace().last(),
            Some("barcodes" | "Barcodes" | "штрихкоди")
        )
    {
        return Field::BarcodeList;
    }
    let bare = line.trim_end_matches([' ', ':', '=', '—']);
    if bare.split_whitespace().count() > 3 && !line.ends_with('?') {
        return Field::Unknown;
    }
    match classify(bare) {
        f @ (Field::Passport
        | Field::Identity
        | Field::Tax
        | Field::Iban
        | Field::Card
        | Field::Phone
        | Field::Reference) => f,
        _ => Field::Unknown,
    }
}

fn cells(line: &str, separator: char) -> Option<Vec<Range<usize>>> {
    let mut quoted = false;
    let mut start = 0;
    let mut cells = Vec::new();
    for (i, c) in line.char_indices() {
        if c == '"' {
            quoted = !quoted;
        }
        if !quoted && c == separator {
            cells.push(start..i);
            start = i + 1;
        }
    }
    cells.push(start..line.len());
    if quoted {
        return None;
    }
    for span in &mut cells {
        let raw = &line[span.clone()];
        let trimmed = raw.trim_matches([' ', '"']);
        span.start += raw.len() - raw.trim_start_matches([' ', '"']).len();
        span.end = span.start + trimmed.len();
    }
    Some(cells)
}

pub(super) struct Table {
    separator: char,
    fields: Vec<Field>,
}

impl Table {
    pub fn header(line: &str) -> Option<Self> {
        let separator = ['\t', ',', ';'].into_iter().find(|&c| line.contains(c))?;
        if line.len() > 1024 || line.chars().any(|c| c.is_ascii_digit()) {
            return None;
        }
        let columns = cells(line, separator)?;
        if columns
            .iter()
            .any(|s| s.len() > 60 || line[s.clone()].contains([':', '@']))
        {
            return None;
        }
        let fields: Vec<_> = columns
            .iter()
            .map(|s| {
                let cell = &line[s.clone()];
                match cell.to_lowercase().as_str() {
                    "reference" | "sku" | "serial" | "part_no" | "part number" => Field::Reference,
                    "пасажир" | "passenger" | "holder" | "billing_name" => Field::Person,
                    _ => classify(cell),
                }
            })
            .collect();
        let recognized = fields.iter().filter(|&&f| f != Field::Unknown).count();
        let inventory = (fields.contains(&Field::Order) || fields.contains(&Field::Reference))
            && columns.iter().any(|s| {
                matches!(
                    line[s.clone()].to_lowercase().as_str(),
                    "sku" | "qty" | "item" | "quantity" | "bin"
                )
            });
        (recognized >= 2 || inventory).then_some(Self { separator, fields })
    }

    pub fn row(&self, line: &str) -> Option<Vec<(Range<usize>, Field)>> {
        let spans = cells(line, self.separator)?;
        if spans.len() != self.fields.len() {
            return None;
        }
        Some(spans.into_iter().zip(self.fields.iter().copied()).collect())
    }
}
