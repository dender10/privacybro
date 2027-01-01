//! Browser and social surfaces. Keep identity evidence separate from UI
//! actions, and never infer that a person is safe to show from a page title.
use super::{
    names::{given, key, label, surname},
    ocr_line::OcrLine,
    Detection, Word,
};
use std::ops::Range;

fn row_near(a: &Word, b: &Word) -> bool {
    (a.y + a.bottom).abs_diff(b.y + b.bottom) <= (a.bottom - a.y).max(b.bottom - b.y).max(8)
}

fn action(a: &Word, b: &Word, lines: &[Vec<Word>], width: u32, height: u32) -> bool {
    if a.x < width / 2
        || a.y > height / 8
        || given(&key(&b.text))
        || surname(&key(&b.text))
        || b.x < a.right
        || b.x - a.right > (a.bottom - a.y).max(8)
        || !row_near(a, b)
        || !matches!(
            key(&a.text).as_str(),
            "ask" | "open" | "launch" | "search" | "запитати" | "відкрити" | "запустити"
        )
        || !b
            .text
            .trim_matches(|c: char| !c.is_alphabetic())
            .starts_with(char::is_uppercase)
    {
        return false;
    }
    // A compact action immediately before the window control cluster.
    let mut controls = lines
        .iter()
        .flatten()
        .filter(|v| {
            v.x > b.right
                && row_near(a, v)
                && v.text.chars().count() <= 2
                && v.right - v.x <= 2 * (a.bottom - a.y).max(8)
        })
        .map(|v| v.x)
        .collect::<Vec<_>>();
    controls.sort_unstable();
    controls.dedup_by(|a, b| a.abs_diff(*b) < 8);
    controls.len() >= 2 || (!controls.is_empty() && address_below(a, lines))
}

pub(super) fn address_below(w: &Word, lines: &[Vec<Word>]) -> bool {
    let h = (w.bottom - w.y).max(8);
    lines.iter().flatten().any(|p| {
        p.y > w.bottom && p.y - w.y < 7 * h && p.text.contains('.') && p.text.contains('/')
    })
}

// Exclude controls only from the name pass. Keep the original text for
// contact scanning even if the toolbar also contains an account or address.
pub(super) fn clear_actions(rows: &mut [Vec<Word>], lines: &[Vec<Word>], width: u32, height: u32) {
    for row in rows {
        for i in 0..row.len() {
            if !acronym(&row[i], lines) {
                continue;
            }
            let personal = i > 0
                && label(&key(&row[i - 1].text))
                && !matches!(key(&row[i - 1].text).as_str(), "from" | "від");
            if personal || given(&key(&row[i].text)) || surname(&key(&row[i].text)) {
                continue;
            }
            if i >= 2
                && matches!(key(&row[i - 1].text).as_str(), "від" | "by" | "from")
                && mode_label(&key(&row[i - 2].text))
            {
                row[i - 2].text.clear();
            }
            row[i].text.clear();
            for j in [i.checked_sub(1), Some(i + 1)].into_iter().flatten() {
                if let Some(neighbor) = row.get_mut(j) {
                    if mode_label(&key(&neighbor.text)) {
                        neighbor.text.clear();
                    }
                }
            }
        }
        for i in 1..row.len() {
            // A command followed by a full name can be a contact search.
            if row.get(i + 1).is_some_and(|v| {
                v.text.starts_with(char::is_uppercase)
                    && v.x.saturating_sub(row[i].right) <= (row[i].bottom - row[i].y).max(8)
            }) {
                continue;
            }
            if action(&row[i - 1], &row[i], lines, width, height) {
                row[i - 1].text.clear();
                row[i].text.clear();
            }
        }
    }
}

fn mode_label(label: &str) -> bool {
    matches!(
        label,
        "mode" | "режим" | "overview" | "огляд" | "preview" | "перегляд" | "summary" | "підсумок"
    )
}

fn acronym(w: &Word, lines: &[Vec<Word>]) -> bool {
    let raw = w.text.trim_matches(|c: char| !c.is_alphabetic());
    if !(2..=4).contains(&raw.chars().count()) || !raw.chars().all(char::is_uppercase) {
        return false;
    }
    // A mode selector or attribution, including the case where OCR split
    // a tab strip into separate runs. Initials in personal fields survive.
    let h = (w.bottom - w.y).max(8);
    lines.iter().flatten().any(|p| {
        if !row_near(w, p) {
            return false;
        }
        // Rescanning a short control can extend its bounds into the acronym.
        let left = p.x < w.x && p.right.abs_diff(w.x) <= h;
        let right = p.x >= w.right && p.x - w.right <= h;
        if !left && !right {
            return false;
        }
        match key(&p.text).as_str() {
            v if mode_label(v) => true,
            // A byline may contain real initials. Only treat a technology
            // abbreviation as a generator when paired with a summary cue.
            "від" | "by" | "from"
                if left
                    && matches!(raw, "AI" | "AІ" | "АІ" | "ШІ" | "ШI" | "ИИ" | "LLM" | "GPT") =>
            {
                lines.iter().flatten().any(|v| {
                    v.right <= p.x
                        && p.x - v.right <= h
                        && row_near(p, v)
                        && matches!(
                            key(&v.text).as_str(),
                            "огляд" | "відповідь" | "overview" | "summary"
                        )
                })
            }
            _ => false,
        }
    })
}

// A signed numeric route in a browser URL identifies a conversation. It is
// still potentially sensitive. Keep the same mask and tier with a better label.
pub(super) fn link_id(line: &OcrLine<'_>, span: Range<usize>) -> bool {
    let mut hits = line.words_in(span);
    let (Some(w), None) = (hits.next(), hits.next()) else {
        return false;
    };
    let Some((url, id)) = w.text.rsplit_once('#') else {
        return false;
    };
    let id = id.trim_start_matches(['/', '-']);
    let host = url
        .split_once("://")
        .map_or(url, |(_, s)| s)
        .split('/')
        .next()
        .unwrap_or("");
    host.contains('.')
        && !host.contains('@')
        && id.len() >= 9
        && id.bytes().all(|c| c.is_ascii_digit())
}

fn age(s: &str) -> bool {
    matches!(
        s,
        "ago"
            | "назад"
            | "тому"
            | "yesterday"
            | "вчора"
            | "min"
            | "mins"
            | "hours"
            | "год"
            | "хв"
            | "днів"
    )
}

fn handle(s: &str) -> bool {
    let Some(value) = s.trim_start_matches(['(', '[']).strip_prefix('@') else {
        return false;
    };
    let value = value.trim_end_matches(['.', ',', ':', ';', ')', ']', '!', '✓', '✔']);
    (2..=40).contains(&value.chars().count())
        && value.chars().any(char::is_alphabetic)
        && value
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '.' | '-'))
        && !value.contains("..")
}

fn masked_number(text: &str) -> bool {
    let Some(body) = text.strip_prefix('@') else {
        return false;
    };
    (7..=14).contains(&body.chars().count())
        && body.chars().filter(char::is_ascii_digit).count() >= 5
        && body
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, 'x' | 'X' | 'х' | 'Х'))
}

pub(super) fn handles(rows: &[Vec<Word>], found: &mut Vec<Detection>, width: u32, height: u32) {
    for row in rows {
        for (i, w) in row.iter().enumerate() {
            if w.column.is_some() || !handle(&w.text) {
                continue;
            }
            let tail = &row[i + 1..];
            let timed = tail.iter().take(5).any(|v| age(&key(&v.text)))
                && tail
                    .iter()
                    .take(3)
                    .any(|v| v.text.chars().any(|c| c.is_ascii_digit()));
            let labelled = i > 0
                && matches!(
                    key(&row[i - 1].text).as_str(),
                    "user"
                        | "username"
                        | "handle"
                        | "author"
                        | "by"
                        | "автор"
                        | "користувач"
                        | "користувачем"
                        | "пользователем"
                );
            if !timed && !labelled && w.text.trim_end_matches('.').contains('.') {
                continue;
            }
            let x = (w.x + w.right) / 2;
            let y = (w.y + w.bottom) / 2;
            // In a numeric field OCR sometimes substitutes @ for zero.
            // Placeholder digits are not enough to infer a username. If a
            // damaged phone was recovered, preserve both boxes in its union.
            if !timed
                && !labelled
                && masked_number(&w.text)
                && i > 0
                && matches!(
                    key(&row[i - 1].text).as_str(),
                    "phone"
                        | "telephone"
                        | "mobile"
                        | "телефон"
                        | "мобільний"
                        | "id"
                        | "ід"
                        | "номер"
                )
            {
                if let Some(phone) = found.iter_mut().find(|d| {
                    d.kind == "phone" && (d.x..d.right).contains(&x) && (d.y..d.bottom).contains(&y)
                }) {
                    phone.x = phone.x.min(w.x.saturating_sub(3));
                    phone.y = phone.y.min(w.y.saturating_sub(3));
                    phone.right = phone.right.max((w.right + 3).min(width));
                    phone.bottom = phone.bottom.max((w.bottom + 4).min(height));
                }
                continue;
            }
            if found.iter().any(|d| {
                matches!(d.kind, "email" | "handle")
                    && ((d.x..d.right).contains(&x) && (d.y..d.bottom).contains(&y)
                        || d.continuation.as_ref().is_some_and(|c| {
                            (c.x..c.right).contains(&x) && (c.y..c.bottom).contains(&y)
                        }))
            }) {
                continue;
            }
            found.push(Detection {
                kind: "handle",
                tier: if labelled || timed { "medium" } else { "low" },
                value: w.text.clone(),
                continuation: None,
                x: w.x.saturating_sub(3),
                right: (w.right + 3).min(width),
                y: w.y.saturating_sub(3),
                bottom: (w.bottom + 4).min(height),
            });
        }
    }
}

// Credit lines in video or article lists can be people or channel names.
// Give the reviewer context without weakening the existing protection.
pub(super) fn credit(d: &Detection, rows: &[Vec<Word>]) -> bool {
    if d.kind != "name" || d.continuation.is_some() || d.value.split_whitespace().count() < 2 {
        return false;
    }
    let h = (d.bottom - d.y).max(8);
    let title = rows.iter().any(|r| {
        r.len() >= 2
            && r.first().is_some_and(|v| {
                v.x.abs_diff(d.x) <= h && v.bottom < d.y && d.y - v.bottom <= h * 2
            })
    });
    title
        && rows.iter().any(|r| {
            r.first().is_some_and(|v| {
                v.x.abs_diff(d.x) <= h
                    && v.y >= d.bottom.saturating_sub(h / 3)
                    && v.y <= d.bottom + 2 * h
            }) && r.iter().any(|v| v.text.chars().any(|c| c.is_ascii_digit()))
                && r.iter().any(|v| {
                    let word = key(&v.text);
                    matches!(word.as_str(), "views" | "переглядів" | "просмотров")
                        || age(&word)
                        || ["назад", "тому", "ago"].iter().any(|s| word.ends_with(s))
                })
        })
}
