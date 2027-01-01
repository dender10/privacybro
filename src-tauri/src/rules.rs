mod banking;
mod contacts;
mod context;
mod interface;
mod metrics;
mod names;
mod ocr_line;
pub(crate) mod profile;
mod repeats;
pub(crate) mod text;
mod text_fields;
mod text_numbers;
mod text_roles;
mod web;

use contacts::EMAIL;
use context::Field;
use ocr_line::{phone_text, OcrLine};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Clone, Deserialize)]
pub struct Word {
    #[serde(default)]
    column: Option<String>,
    #[serde(default)]
    person: Option<f32>,
    text: String,
    conf: f32,
    x: u32,
    y: u32,
    right: u32,
    bottom: u32,
}

#[derive(Serialize, Debug)]
struct Continuation {
    x: u32,
    y: u32,
    right: u32,
    bottom: u32,
}

#[derive(Serialize, Debug)]
pub struct Detection {
    #[serde(skip_serializing_if = "Option::is_none")]
    continuation: Option<Continuation>,
    kind: &'static str,
    tier: &'static str,
    value: String,
    x: u32,
    y: u32,
    right: u32,
    bottom: u32,
}

// Only join fragments on neighbouring baselines in the same text column.
fn wrapped(lines: &[Vec<Word>], width: u32, height: u32) -> Vec<Detection> {
    let mut result = Vec::new();
    for words in lines {
        let Some(first) = words.last() else { continue };
        let prefix = first.text.trim_start_matches(['"', '\'', '(']);
        // A mailbox can break in the local part at a plus tag or dot.
        let local_break = !prefix.contains('@')
            && prefix.ends_with(['+', '.', '-', '_'])
            && prefix.len() >= 4
            && prefix
                .chars()
                .all(|c| c.is_alphanumeric() || "._+-".contains(c));
        if (!local_break && !prefix.contains('@')) || EMAIL.is_match(prefix) {
            continue;
        }
        let h = first.bottom.saturating_sub(first.y).max(5);
        let next = lines
            .iter()
            .filter_map(|l| l.first())
            .filter(|w| {
                w.y > first.y + h / 2
                    && w.y <= first.bottom + h
                    && (w.x.abs_diff(first.x) <= h * 2 || w.x.abs_diff(words[0].x) <= h)
                    && w.column.is_none()
                    && w.text.contains('@') == local_break
                    && EMAIL.is_match(&format!("{prefix}{}", w.text))
            })
            .min_by_key(|w| w.y);
        let Some(last) = next else { continue };
        let suffix = last
            .text
            .trim_end_matches(['.', ',', ';', ')', '"', '?', '!', ':', '…']);
        let value = format!("{prefix}{suffix}");
        let Some(m) = EMAIL.find(&value) else {
            continue;
        };
        if m.end() != value.len()
            || m.start() >= prefix.len()
            || suffix.contains('@') != local_break
        {
            continue;
        }
        // The full page and a cropped note may report the same two lines.
        if result.iter().any(|d: &Detection| {
            d.x.abs_diff(first.x) <= h
                && d.y.abs_diff(first.y) <= h / 2
                && d.right.abs_diff(first.right) <= h
        }) {
            continue;
        }
        result.push(Detection {
            kind: "email",
            tier: "medium",
            value: m.as_str().to_owned(),
            x: first.x.saturating_sub(2),
            y: first.y.saturating_sub(1),
            right: (first.right + 2).min(width),
            bottom: (first.bottom + 1).min(height),
            continuation: Some(Continuation {
                x: last.x.saturating_sub(2),
                y: last.y.saturating_sub(1),
                right: (last.right + 2).min(width),
                bottom: (last.bottom + 1).min(height),
            }),
        });
    }
    result
}

static PHONE_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:\+\s*|\()[0-9][0-9 ()–—‑.-]*$").unwrap());
static PHONE_END: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[0-9]{1,5}(?:[–—‑.-][0-9]{2,4}){0,2}[.,;)]?$").unwrap());

fn wrapped_phones(lines: &[Vec<Word>], width: u32, height: u32) -> Vec<Detection> {
    let mut out = Vec::new();
    for row in lines {
        let Some(last) = row.last() else { continue };
        if !row.iter().any(|w| w.text.contains(['+', '('])) {
            continue;
        }
        let raw = row
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let normalized = phone_text(&raw);
        let Some(prefix) = PHONE_START.find(&normalized) else {
            continue;
        };
        let digits: String = prefix
            .as_str()
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        let expected = if digits.starts_with("380") {
            12
        } else if digits.starts_with('1') {
            11
        } else {
            0
        };
        if digits.len() < 5
            || digits.len() >= 12
            || (digits.len() >= 10 && expected <= digits.len() && !prefix.as_str().ends_with('-'))
        {
            continue;
        }
        let Some(first) = row.get(raw[..prefix.start()].matches(' ').count()) else {
            continue;
        };
        let h = (last.bottom - last.y).max(first.bottom - first.y).max(6);
        let next = lines
            .iter()
            .flatten()
            .filter(|w| {
                let n = w.text.chars().filter(char::is_ascii_digit).count();
                w.y > last.y + h / 2
                    && w.y <= last.bottom + h
                    && (w.x.abs_diff(first.x) <= h || w.x.abs_diff(row[0].x) <= h)
                    && PHONE_END.is_match(&w.text)
                    && (n >= 2 || (expected > 0 && prefix.as_str().ends_with('-')))
                    && (expected == 0
                        || digits.len() + n == expected
                        || (digits.len() + n + 1 == expected && prefix.as_str().ends_with('-')))
            })
            .min_by_key(|w| w.y);
        let Some(next) = next else { continue };
        let total = digits.len() + next.text.chars().filter(char::is_ascii_digit).count();
        if !(9..=15).contains(&total) {
            continue;
        }
        out.push(Detection {
            kind: "phone",
            tier: "medium",
            value: format!("{} {}", &raw[prefix.start()..], next.text),
            x: first.x.saturating_sub(4),
            y: first.y.min(last.y).saturating_sub(3),
            right: (last.right + 4).min(width),
            bottom: (first.bottom.max(last.bottom) + 3).min(height),
            continuation: Some(Continuation {
                x: next.x.saturating_sub(4),
                y: next.y.saturating_sub(3),
                right: (next.right + 4 + if total < expected { h } else { 0 }).min(width),
                bottom: (next.bottom + 3).min(height),
            }),
        });
    }
    out
}

pub fn detect(lines: &[Vec<Word>], width: u32, height: u32) -> Vec<Detection> {
    detect_with(lines, width, height, None)
}

pub(crate) fn detect_with(
    lines: &[Vec<Word>],
    width: u32,
    height: u32,
    profile: Option<&profile::Matcher>,
) -> Vec<Detection> {
    let general = profile.is_none_or(|p| p.profile.general_names);
    // A single OCR line can span several windows. Never join digits across
    // a column gutter or a jump back to the left edge of a new baseline.
    let mut sections = Vec::new();
    let mut previous = Vec::new();
    for row in lines {
        // Cell rows already carry one or two independent ink rectangles.
        if row.first().is_some_and(|w| w.column.is_some()) {
            previous.push(&row[..0]);
            sections.push(row.clone());
            continue;
        }
        let mut start = 0;
        let mut left = &row[..0];
        for (i, pair) in row.windows(2).enumerate() {
            let (a, b) = (&pair[0], &pair[1]);
            let h = (a.bottom - a.y).min(b.bottom - b.y).max(8);
            if b.x > a.right + h * 2 || b.x < a.x || a.y.abs_diff(b.y) > h {
                previous.push(left);
                left = &row[start..=i];
                sections.push(left.to_vec());
                start = i + 1;
            }
        }
        if start < row.len() {
            previous.push(left);
            sections.push(row[start..].to_vec());
        }
    }
    let context = context::Context::new(&sections);
    let lines = &sections;
    let mut found = wrapped(lines, width, height);
    for phone in wrapped_phones(lines, width, height) {
        // Note crops and page OCR can return the same wrapped number.
        if !found.iter().any(|d| {
            d.kind == "phone"
                && d.x.abs_diff(phone.x) <= 4
                && d.y.abs_diff(phone.y) <= 4
                && d.right.abs_diff(phone.right) <= 4
        }) {
            found.push(phone);
        }
    }
    if general {
        found.extend(names::detect(lines, width, height, &context));
    }
    let mut cells = Vec::new();
    let mut order_cells = Vec::new();
    let mut candidates = repeats::Candidates::default();
    let mut documents = std::collections::HashMap::new();
    let mut copies = Vec::new();
    let wrapped_ibans = banking::wrapped(lines, width, height);
    for (words, left) in lines.iter().zip(previous) {
        if let Some(word) = words.first() {
            if let Some(column) = &word.column {
                if column == "order" {
                    if words.len() == 1 {
                        order_cells.push(word);
                    }
                    continue;
                }
                let kind = match column.as_str() {
                    "email" => "email",
                    "name" if general => "name",
                    "phone" => "phone",
                    "tax" => "tax",
                    "passport" => "passport",
                    "identity" => "identity",
                    "iban" => "iban",
                    _ => continue,
                };
                cells.push(Detection {
                    continuation: words.get(1).map(|part| Continuation {
                        x: part.x,
                        y: part.y,
                        right: part.right,
                        bottom: part.bottom,
                    }),
                    kind,
                    tier: "medium",
                    value: String::new(),
                    x: word.x,
                    y: word.y,
                    right: word.right,
                    bottom: word.bottom,
                });
                continue;
            }
        }
        let ocr = OcrLine::from_words(words);
        let line = ocr.text.as_str();
        // A whole numeric field can be classified from its caption. Never
        // discard a mixed line, a signed phone or an explicit personal field.
        let numeric = line.bytes().filter(u8::is_ascii_digit).count() >= 9
            && line
                .chars()
                .all(|c| c.is_ascii_digit() || c.is_whitespace() || c == '-');
        let caption = numeric.then(|| context.caption(words)).flatten();
        if matches!(caption, Some((_, true)))
            && !matches!(
                context.field(left, "", &words[0]),
                Field::Identity | Field::Phone | Field::Tax | Field::Card | Field::Passport
            )
        {
            continue;
        }
        let emails = contacts::Emails::find(line);
        let mut phones = phone_text(line);
        let field_at = |start: usize| {
            let prefix = &line[..start];
            let layout = context.field(left, prefix, &words[0]);
            if layout != Field::Unknown {
                return layout;
            }
            if !prefix.chars().any(char::is_alphanumeric) {
                if let Some((
                    role @ (Field::Identity
                    | Field::Tax
                    | Field::Phone
                    | Field::Card
                    | Field::Reference),
                    _,
                )) = caption
                {
                    return role;
                }
                return context.above_value(words);
            }
            // Extend short inline labels with prose and structured field
            // roles, but never infer a role across an unrelated OCR row.
            let begin = prefix.char_indices().rev().nth(127).map_or(0, |(i, _)| i);
            match text_fields::classify(&prefix[begin..]) {
                f @ (Field::Tax | Field::Identity | Field::Passport | Field::Reference) => f,
                _ => Field::Unknown,
            }
        };
        // A copy panel may omit labels. Keep exact keys in this scan only.
        if !words.is_empty()
            && (context.in_copy_block(&words[0])
                || (words.len() == 1
                    && words[0].bottom - words[0].y <= 11
                    && field_at(0) == Field::Unknown))
            && !matches!(field_at(0), Field::Order | Field::Network | Field::Product)
        {
            copies.push(words.as_slice());
        }
        for mut bank in banking::find(line, &emails, field_at) {
            if bank.kind == "card" {
                let mut hit = contacts::Contact {
                    span: bank.span.clone(),
                    kind: bank.kind,
                    tier: bank.tier,
                };
                text_numbers::review_ocr(line, &mut hit, field_at(bank.span.start));
                bank.tier = hit.tier;
            }
            let key = banking::document_key(&line[bank.span.clone()]);
            if bank.tier != "low" {
                documents.insert(key, (bank.kind, bank.display.clone()));
            }
            // Block the whole range before phone matching, preserving byte offsets.
            phones.replace_range(bank.span.clone(), &"#".repeat(bank.span.len()));
            let d = ocr.bank_mask(bank, width, height);
            // The country code or bank letters can have a high person score.
            found.retain(|old| {
                !matches!(old.kind, "name" | "phone")
                    || old.x >= d.right
                    || old.right <= d.x
                    || old.y >= d.bottom
                    || old.bottom <= d.y
                    || (old.y + old.bottom) / 2 < d.y
                    || (old.y + old.bottom) / 2 >= d.bottom
                    || (old.x + old.right) / 2 < d.x
                    || (old.x + old.right) / 2 >= d.right
            });
            if !found
                .iter()
                .any(|a| a.kind == d.kind && a.x.abs_diff(d.x) <= 5 && a.y.abs_diff(d.y) <= 4)
            {
                found.push(d);
            }
        }
        candidates.collect(&ocr, &phones, field_at, width, height);
        let numbers = contacts::phones(line, &phones, &emails, field_at).filter_map(|mut hit| {
            let field = field_at(hit.span.start);
            if hit.kind == "phone"
                && field == Field::Unknown
                && interface::clock_date(lines, &ocr, hit.span.clone())
            {
                return None;
            }
            text_numbers::review_ocr(line, &mut hit, field);
            if hit.kind == "phone"
                && field == Field::Unknown
                && hit.tier != "high"
                && metrics::numeric_series(&ocr, hit.span.clone())
            {
                return None;
            }
            if hit.kind == "phone"
                && hit.tier == "low"
                && field == Field::Unknown
                && !phones[hit.span.clone()].starts_with('+')
                && (context
                    .metrics
                    .as_ref()
                    .is_some_and(|grid| grid.split_reading(&ocr, hit.span.clone()))
                    || metrics::price_and_rating(&ocr, hit.span.clone()))
            {
                return None;
            }
            Some(hit)
        });
        for contact in emails.matches().chain(numbers) {
            let mut d = ocr.contact_mask(&contact, width, height);
            if d.kind == "phone"
                && field_at(contact.span.start) == Field::Unknown
                && web::link_id(&ocr, contact.span.clone())
            {
                d.kind = "linkId";
            }
            if matches!(d.kind, "tax" | "identity") {
                let digits: String = phones[contact.span]
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect();
                d.value = format!("•••• {}", &digits[digits.len().saturating_sub(4)..]);
                documents.insert(digits, (d.kind, d.value.clone()));
            }
            if d.x < d.right && d.y < d.bottom {
                // Page and note OCR can both see the same printed line.
                if !found.iter().any(|prev| {
                    let overlap = prev.right.min(d.right).saturating_sub(prev.x.max(d.x));
                    let vertical = prev.bottom.min(d.bottom).saturating_sub(prev.y.max(d.y));
                    prev.kind == d.kind
                        && overlap * 5 >= (prev.right - prev.x).max(d.right - d.x) * 4
                        && vertical * 2 >= (prev.bottom - prev.y).max(d.bottom - d.y)
                }) {
                    found.push(d);
                }
            }
        }
    }
    // Only suppress overlapping fallback detections inside the same printed region.
    let covers = |cell: &Detection, d: &Detection| {
        let x = (d.x + d.right) / 2;
        let y = (d.y + d.bottom) / 2;
        let inside = |l, t, r, b| (l..r).contains(&x) && (t..b).contains(&y);
        inside(cell.x, cell.y, cell.right, cell.bottom)
            || cell
                .continuation
                .as_ref()
                .is_some_and(|c| inside(c.x, c.y, c.right, c.bottom))
    };
    found.retain(|d| !wrapped_ibans.iter().any(|a| covers(a, d)));
    found.extend(wrapped_ibans);
    // The second line can be a valid address by itself. Keep one checkbox.
    let tails: Vec<_> = found
        .iter()
        .filter(|m| m.kind == "email")
        .filter_map(|m| {
            m.continuation
                .as_ref()
                .map(|c| (c.x, c.y, c.right, c.bottom))
        })
        .collect();
    found.retain(|m| {
        m.kind != "email"
            || m.continuation.is_some()
            || !tails.iter().any(|&(x, y, r, b)| {
                m.x.abs_diff(x) <= 5
                    && m.y.abs_diff(y) <= 5
                    && m.right.abs_diff(r) <= 5
                    && m.bottom.abs_diff(b) <= 5
            })
    });
    found.retain(|d| !cells.iter().any(|a| covers(a, d)));
    // Negative columns carry only geometry. Require containment and a
    // plain numeric value so a real contact pasted over a grid can survive.
    found.retain(|d| {
        if !matches!(d.kind, "phone" | "card")
            || d.continuation.is_some()
            || (d.kind == "phone" && !d.value.bytes().all(|b| b.is_ascii_digit()))
        {
            return true;
        }
        !order_cells.iter().any(|c| {
            d.x + 6 >= c.x
                && d.right <= c.right + 6
                && (c.y..c.bottom).contains(&((d.y + d.bottom) / 2))
        })
    });
    for row in copies {
        let raw = row.iter().map(|w| w.text.as_str()).collect::<String>();
        let key = banking::document_key(&raw);
        let Some((kind, display)) = documents.get(&key).or_else(|| {
            // Small passport series often switch scripts. Require both
            // prefix letters and a unique matching six-digit serial.
            let serial = key.chars().skip(2).collect::<String>();
            if serial.len() != 6
                || !serial.bytes().all(|b| b.is_ascii_digit())
                || !key.chars().take(2).all(char::is_alphabetic)
            {
                return None;
            }
            let mut matches = documents
                .iter()
                .filter(|(k, (kind, _))| *kind == "passport" && k.ends_with(&serial));
            let hit = matches.next()?.1;
            matches.next().is_none().then_some(hit)
        }) else {
            continue;
        };
        let mask = Detection {
            kind,
            tier: "medium",
            value: display.clone(),
            continuation: None,
            x: row[0].x.saturating_sub(4),
            right: (row.last().unwrap().right + 4).min(width),
            y: row.iter().map(|w| w.y).min().unwrap().saturating_sub(3),
            bottom: (row.iter().map(|w| w.bottom).max().unwrap() + 3).min(height),
        };
        if cells.iter().any(|c| covers(c, &mask))
            || order_cells.iter().any(|c| {
                c.x <= mask.x + 5
                    && c.right + 5 >= mask.right
                    && (c.y..c.bottom).contains(&((mask.y + mask.bottom) / 2))
            })
        {
            continue;
        }
        if found
            .iter()
            .any(|a| a.kind == mask.kind && covers(a, &mask))
        {
            continue;
        }
        found.retain(|a| !covers(&mask, a) || !matches!(a.kind, "phone" | "name"));
        found.push(mask);
    }
    found.extend(cells);
    candidates.append(&mut found, &order_cells);
    web::handles(lines, &mut found, width, height);
    for detection in &mut found {
        if web::credit(detection, lines) {
            detection.kind = "credit";
        }
    }
    if !general {
        found.retain(|d| !matches!(d.kind, "name" | "credit"));
    }
    if let Some(profile) = profile {
        profile.add_image(lines, width, height, &mut found);
    }
    found.sort_by_key(|d| (d.y, d.x));
    found
}

// Only grow masks that already contain the OCR word. Never move the
// recognition boxes used for field matching, ordering or repeat detection.
pub(crate) fn cover_ink(masks: &mut [Detection], edges: &[[u32; 8]], width: u32, height: u32) {
    let grow = |x: &mut u32, y: &mut u32, right: &mut u32, bottom: &mut u32| {
        let original = (*x, *y, *right, *bottom);
        for &[l, t, r, b, il, it, ir, ib] in edges {
            if l < original.0 || t < original.1 || r > original.2 || b > original.3 {
                continue;
            }
            let pad = (b.saturating_sub(t) / 12).clamp(1, 3);
            if il < *x {
                *x = il.saturating_sub(pad);
            }
            if it < *y {
                *y = it.saturating_sub(pad);
            }
            if ir > *right {
                *right = ir.saturating_add(pad).min(width);
            }
            if ib > *bottom {
                *bottom = ib.saturating_add(pad).min(height);
            }
        }
    };
    for mask in masks {
        grow(&mut mask.x, &mut mask.y, &mut mask.right, &mut mask.bottom);
        if let Some(part) = &mut mask.continuation {
            grow(&mut part.x, &mut part.y, &mut part.right, &mut part.bottom);
        }
    }
}

#[cfg(test)]
mod tests;
