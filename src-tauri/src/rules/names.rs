//! Name candidates come from geometry, casing, field labels and local PER scores.
//! The word indexes are also the source of the final pixel bounds.
use super::repeats::similar;
use super::{Detection, Word};
use std::collections::{HashMap, HashSet};

fn clean(s: &str) -> &str {
    s.trim_matches(|c: char| !c.is_alphabetic())
}

pub(super) fn key(s: &str) -> String {
    clean(s).to_lowercase().replace(['’', 'ʼ'], "'")
}

pub(super) fn label(s: &str) -> bool {
    matches!(
        s,
        "name"
            | "guest"
            | "surname"
            | "customer"
            | "client"
            | "patient"
            | "employee"
            | "user"
            | "author"
            | "отримувач"
            | "recipient"
            | "sender"
            | "from"
            | "dear"
            | "hello"
            | "hi"
            | "mr"
            | "mrs"
            | "ms"
            | "dr"
            | "ім'я"
            | "піб"
            | "прізвище"
            | "клієнт"
            | "клієнтка"
            | "пацієнт"
            | "автор"
            | "від"
            | "одержувач"
            | "особа"
            | "passenger"
            | "користувач"
            | "вітаю"
            | "привіт"
            | "пан"
            | "пані"
            | "директор"
            | "власник"
            | "бухгалтер"
            | "інженер"
            | "секретар"
            | "керівника"
            | "дзвонив"
            | "дзвонила"
            | "набрати"
            | "написати"
    )
}

pub(super) fn heading(s: &str) -> bool {
    label(s)
        || matches!(
            s,
            "berth"
                | "обід"
                | "копія"
                | "виписка"
                | "claim"
                | "passport"
                | "паспорт"
                | "добові"
                | "дублер"
                | "мате"
                | "другий"
                | "примірник"
                | "carbon"
                | "planner"
                | "line"
                | "queue"
                | "партер"
                | "місце"
                | "філія"
                | "замовник"
                | "serial"
                | "badge"
                | "batch"
                | "самовивіз"
                | "перевірити"
                | "тариф"
                | "преміум"
                | "рнокпп"
                | "іпн"
                | "phoknn"
                | "inh"
                | "вул"
                | "вулиця"
                | "email"
                | "iban"
                | "card"
                | "bank"
                | "number"
                | "картки"
                | "номер"
                | "банк"
                | "phone"
                | "mobile"
                | "telephone"
                | "cell"
                | "tax"
                | "tracking"
                | "invoice"
                | "contact"
                | "support"
                | "ticket"
                | "account"
                | "profile"
                | "settings"
                | "new"
                | "details"
                | "status"
                | "team"
                | "manager"
                | "address"
                | "message"
                | "company"
                | "total"
                | "first"
                | "last"
                | "full"
                | "primary"
                | "login"
                | "id"
                | "server"
                | "sales"
                | "notes"
                | "date"
                | "відділ"
                | "телефон"
                | "тел"
                | "моб"
                | "мобільний"
                | "tel"
                | "пошта"
                | "контакти"
                | "контактні"
                | "дані"
                | "підтримка"
                | "новий"
                | "адреса"
                | "статус"
                | "профіль"
                | "імейл"
                | "компанія"
                | "повідомлення"
                | "налаштування"
                | "місто"
                | "файл"
                | "правка"
                | "вид"
                | "вигляд"
                | "вставка"
                | "формат"
                | "формули"
                | "вирівнювання"
                | "вирівняння"
                | "данные"
                | "данне"
                | "редагування"
                | "пошук"
                | "папка"
                | "закладки"
                | "документи"
                | "архів"
                | "посада"
                | "головна"
                | "перекази"
                | "платежі"
                | "поповнення"
                | "вчора"
                | "сьогодні"
                | "ось"
                | "записав"
                | "картка"
                | "клієнта"
                | "рахунок"
                | "фоп"
                | "тов"
                | "hr"
                | "pm"
                | "dev"
                | "it"
                | "фінанси"
                | "бухгалтерія"
                | "юрист"
                | "укр"
                | "file"
                | "edit"
                | "view"
                | "insert"
                | "format"
                | "tools"
                | "help"
                | "home"
                | "search"
                | "favorites"
                | "bookmarks"
                | "messages"
                | "direct"
                | "today"
                | "yesterday"
                | "alignment"
                | "data"
                | "review"
                | "archive"
                | "environment"
                | "production"
                | "staging"
                | "development"
                | "dashboard"
        )
}

// Small fallback for common given names, not an exhaustive dictionary.
pub(super) fn given(s: &str) -> bool {
    matches!(
        s,
        "alice"
            | "anna"
            | "ada"
            | "alex"
            | "john"
            | "james"
            | "jane"
            | "mary"
            | "david"
            | "sarah"
            | "emily"
            | "robert"
            | "oliver"
            | "sophia"
            | "michael"
            | "daniel"
            | "emma"
            | "andrii"
            | "oleksandr"
            | "olena"
            | "iryna"
            | "dmytro"
            | "oksana"
            | "taras"
            | "ivan"
            | "олена"
            | "оксана"
            | "андрій"
            | "іван"
            | "тарас"
            | "олександр"
            | "олександра"
            | "дмитро"
            | "марія"
            | "іріна"
            | "ірина"
            | "мар'яна"
            | "наталія"
            | "софія"
            | "вікторія"
            | "олег"
            | "микола"
            | "катерина"
            | "богдан"
            | "анна"
            | "сергій"
            | "максим"
            | "юлія"
            | "данило"
            | "тетяна"
            | "артем"
            | "євген"
            | "юрий"
            | "юрій"
            | "світлана"
            | "владислав"
            | "павло"
            | "ігор"
            | "олексій"
            | "наталя"
            | "тетяно"
            | "оксано"
    )
}

pub(super) fn surname(s: &str) -> bool {
    s.chars().count() >= 5
        && [
            "енко",
            "єнко",
            "чук",
            "щук",
            "ський",
            "ська",
            "ович",
            "івна",
            "ївна",
            "enko",
            "chuk",
            "sky",
            "skyi",
        ]
        .iter()
        .any(|end| s.ends_with(end))
}

fn initials(text: &str) -> bool {
    let text = text.trim_end_matches([',', '!', '?', ')']);
    let Some(body) = text.strip_suffix('.') else {
        return false;
    };
    let parts: Vec<_> = body.split('.').collect();
    parts.len() <= 2
        && parts
            .iter()
            .all(|p| p.chars().count() == 1 && p.starts_with(char::is_uppercase))
}

fn plausible(w: &Word) -> bool {
    let s = clean(&w.text);
    let n = s.chars().count();
    !w.text.starts_with('(')
        && !w.text.contains(['@', '/', '=', ':'])
        && !w.text.chars().any(|c| c.is_numeric())
        && (2..=36).contains(&n)
        && s.starts_with(char::is_uppercase)
        && s.chars().all(|c| c.is_alphabetic() || "-'’ʼ".contains(c))
        && !heading(&key(s))
}

// OCR sometimes treats window borders and icons as tall letter pairs.
fn implausible_box(w: &Word, row: &[Word]) -> bool {
    let h = w.bottom - w.y;
    h > 32
        && row
            .iter()
            .filter(|other| (other.bottom - other.y) * 3 < h)
            .take(2)
            .count()
            == 2
}

fn adjacent(a: &Word, b: &Word) -> bool {
    let h = (a.bottom - a.y).max(b.bottom - b.y).max(6);
    b.x >= a.x
        && b.x <= a.right + h * 3 / 2
        && a.y.abs_diff(b.y) <= h / 2
        && !a.text.ends_with([',', ';', ':', '!', '?'])
        && (!a.text.ends_with('.') || initials(&a.text))
}

fn mask(words: &[Word], tier: &'static str, width: u32, height: u32) -> Detection {
    // Large type can lose ascenders or descenders in the OCR box.
    let h = words.iter().map(|w| w.bottom - w.y).max().unwrap();
    let above = (h / 6).clamp(2, 10);
    let below = (h / 3).clamp(2, 10);
    Detection {
        kind: "name",
        tier,
        continuation: None,
        value: words
            .iter()
            .map(|w| w.text.as_str())
            .collect::<Vec<_>>()
            .join(" "),
        x: words.iter().map(|w| w.x).min().unwrap().saturating_sub(3),
        y: words
            .iter()
            .map(|w| w.y)
            .min()
            .unwrap()
            .saturating_sub(above),
        right: (words.iter().map(|w| w.right).max().unwrap() + 3).min(width),
        bottom: (words.iter().map(|w| w.bottom).max().unwrap() + below).min(height),
    }
}

fn phrase(words: &[Word]) -> String {
    words
        .iter()
        .map(|w| key(&w.text))
        .collect::<Vec<_>>()
        .join(" ")
}

// Index each full name with one word left blank. Only compare spellings
// when the other words match in order. Low suggestions never seed the index.
fn variants(name: &str) -> impl Iterator<Item = (Vec<&str>, &str)> {
    let words: Vec<_> = name.split(' ').collect();
    (0..words.len()).filter_map(move |i| {
        if !(2..=3).contains(&words.len())
            || !words.iter().all(|w| (3..=36).contains(&w.chars().count()))
        {
            return None;
        }
        let mut pattern = words.clone();
        pattern[i] = "";
        Some((pattern, words[i]))
    })
}

fn suggest_variants(
    known: &HashSet<String>,
    lines: &[Vec<Word>],
    out: &mut Vec<Detection>,
    width: u32,
    height: u32,
) {
    let mut index = HashMap::new();
    for name in known {
        for (pattern, word) in variants(name) {
            index.entry(pattern).or_insert_with(Vec::new).push(word);
        }
    }
    if index.is_empty() {
        return;
    }
    for line in lines {
        for n in [3, 2] {
            for group in line.windows(n) {
                if !group.windows(2).all(|p| adjacent(&p[0], &p[1]))
                    || group.iter().any(|w| {
                        w.text.contains(['@', '/', '=', ':'])
                            || w.text.chars().any(char::is_numeric)
                            || !clean(&w.text)
                                .chars()
                                .all(|c| c.is_alphabetic() || "-'’ʼ".contains(c))
                    })
                {
                    continue;
                }
                let name = phrase(group);
                if known.contains(&name)
                    || !variants(&name).any(|(pattern, word)| {
                        index.get(&pattern).is_some_and(|choices| {
                            // Avoid comparing an entire directory of common names.
                            choices.len() <= 64
                                && choices.iter().any(|other| {
                                    let fold = |s: &str| {
                                        s.replace('і', "i")
                                            .replace('а', "a")
                                            .replace('е', "e")
                                            .replace('о', "o")
                                            .replace('с', "c")
                                            .replace('р', "p")
                                            .replace('м', "m")
                                    };
                                    similar(word, other)
                                        || fold(word) == fold(other)
                                        || similar(&fold(word), &fold(other))
                                })
                        })
                    })
                {
                    continue;
                }
                let candidate = mask(group, "low", width, height);
                if !out.iter().any(|d| {
                    d.x <= candidate.x + 3
                        && d.y <= candidate.y + 3
                        && d.right + 3 >= candidate.right
                        && d.bottom + 3 >= candidate.bottom
                }) {
                    out.push(candidate);
                }
            }
        }
    }
}

// A multi-column page can split a single word across two TSV lines.
// Rejoin only touching alphabetic fragments on the same visual baseline.
fn repair_fragments(lines: &mut [Vec<Word>]) {
    for pair in 1..lines.len() {
        let (before, after) = lines.split_at_mut(pair);
        let prev = &mut before[pair - 1];
        let next = &mut after[0];
        let (Some(a), Some(b)) = (prev.last(), next.first()) else {
            continue;
        };
        if a.person.unwrap_or_default() < 0.5
            || a.right.abs_diff(b.x) > 1
            || a.y.abs_diff(b.y) > 3
            || !b.text.starts_with(char::is_lowercase)
            || !b.text.chars().all(char::is_alphabetic)
            || !a.text.chars().all(char::is_alphabetic)
        {
            continue;
        }
        let mut part = prev.pop().unwrap();
        let tail = &mut next[0];
        part.text.push_str(&tail.text);
        part.y = part.y.min(tail.y);
        part.bottom = part.bottom.max(tail.bottom);
        part.right = tail.right;
        *tail = part;
    }
}

fn name_field(row: &[Word]) -> bool {
    matches!(
        phrase(row).as_str(),
        "full name"
            | "first name"
            | "last name"
            | "name"
            | "surname"
            | "піб"
            | "ім'я"
            | "прізвище"
            | "повне ім'я"
            | "прізвище та ім'я"
    )
}

fn holder_position(lines: &[Vec<Word>], first: &Word) -> bool {
    let h = (first.bottom - first.y).max(8);
    lines.iter().any(|row| {
        let digits = if row
            .first()
            .is_some_and(|w| w.text.chars().count() == 1 && !w.text.chars().any(char::is_numeric))
        {
            &row[1..]
        } else {
            &row[..]
        };
        matches!(digits.len(), 3 | 4)
            && digits[0].x.abs_diff(first.x) <= 3 * h
            && digits[0].bottom <= first.y
            && first.y - digits[0].bottom <= 4 * h
            && matches!(
                digits
                    .iter()
                    .map(|w| w.text.len())
                    .collect::<Vec<_>>()
                    .as_slice(),
                [4, 4, 4, 4] | [4, 6, 5]
            )
            && digits
                .iter()
                .all(|w| w.text.bytes().all(|b| b.is_ascii_digit()))
    })
}

pub(super) fn detect(
    input: &[Vec<Word>],
    width: u32,
    height: u32,
    fields_context: &super::context::Context,
) -> Vec<Detection> {
    let mut repaired = input.to_vec();
    repair_fragments(&mut repaired);
    // A commemorative street name is not a contact. Exclude just the street
    // segment from both the candidate and repeated-name passes.
    // A single damaged glyph can invalidate a whole uppercase holder.
    // Only repair candidates just below a grouped card number.
    for row in &mut repaired {
        if (2..=3).contains(&row.len())
            && row.iter().all(|w| {
                w.text.chars().filter(|c| c.is_uppercase()).count() >= 2
                    && w.text.chars().filter(|c| !c.is_uppercase()).count() <= 1
                    && !w.text.contains('@')
            })
            && holder_position(input, &row[0])
        {
            for w in row.iter_mut() {
                w.text.retain(char::is_uppercase);
            }
        }
        let mut remaining = 0;
        for w in row {
            if matches!(
                key(&w.text).as_str(),
                "вул" | "вулиця" | "пров" | "проспект" | "пр-т" | "бульвар"
            ) {
                remaining = 3;
            } else if remaining > 0 {
                let ends = w.text.ends_with([',', ';']);
                if clean(&w.text).starts_with(char::is_uppercase) && !w.text.contains('@') {
                    w.text.clear();
                    remaining -= 1;
                } else {
                    remaining = 0;
                }
                if ends {
                    remaining = 0;
                }
            }
        }
    }
    let lines = &repaired[..];
    let mailboxes: Vec<_> = lines
        .iter()
        .flatten()
        .filter_map(|w| {
            w.text
                .split_once('@')
                .map(|(local, _)| (w, local.to_lowercase()))
        })
        .collect();
    let participant_headers: Vec<_> = lines
        .iter()
        .filter(|row| {
            row.len() == 1
                && matches!(
                    key(&row[0].text).as_str(),
                    "учасник" | "participant" | "attendee" | "fellow" | "applicant"
                )
        })
        .map(|row| &row[0])
        .collect();
    let fields: Vec<_> = lines
        .iter()
        .filter(|row| !row.is_empty() && row.len() <= 4 && name_field(row))
        .collect();
    let mut out = Vec::new();
    let mut known = HashSet::new();
    for words in lines {
        let mut i = 0;
        while i < words.len() {
            let first = &words[i];
            // A display name can lose its initial capital. Require strong
            // evidence for both words before accepting a lowercase first word.
            let lost_capital = first.person.unwrap_or_default() >= 0.9
                && given(&key(&first.text))
                && first.text.chars().all(char::is_alphabetic)
                && words.get(i + 1).is_some_and(|w| {
                    plausible(w) && adjacent(first, w) && w.person.unwrap_or_default() >= 0.9
                });
            if (!plausible(first) && !lost_capital) || implausible_box(first, words) {
                i += 1;
                continue;
            }
            let h = (first.bottom - first.y).max(8);
            // Avatar initials are separate from the following display name.
            if i == 0
                && first.text.chars().count() <= 3
                && first.text.chars().all(char::is_uppercase)
                && words
                    .get(1)
                    .is_some_and(|w| w.x > first.right + h && plausible(w))
                && words.get(2).is_some_and(plausible)
            {
                i += 1;
                continue;
            }
            if i == 0 && fields_context.field(&[], "", first) == super::Field::Product {
                break;
            }
            let inline = i > 0
                && !words[i - 1].text.ends_with(['!', '?'])
                && (label(&key(&words[i - 1].text))
                    || words[i - 1].text.eq_ignore_ascii_case("call"))
                && first.x.saturating_sub(words[i - 1].right) <= h * 5;
            // Uppercase holder line aligned with a four-group payment card.
            let holder = i == 0
                && (2..=3).contains(&words.len())
                && words
                    .iter()
                    .all(|w| plausible(w) && w.text.chars().all(char::is_uppercase))
                && holder_position(lines, first);
            let labelled = holder
                || inline
                || (i == 0 && fields_context.field(&[], "", first) == super::Field::Person)
                || (i == 0
                    && fields.iter().any(|row| {
                        let field = &row[0];
                        field.x.abs_diff(first.x) <= h
                            && first.y >= field.bottom
                            && first.y - field.bottom <= h * 2
                    }));
            let mut end = i + 1;
            while end < words.len() && end < i + 3 && adjacent(&words[end - 1], &words[end]) {
                let w = &words[end];
                let initial = initials(&w.text);
                if (!plausible(w) && !initial) || implausible_box(w, words) {
                    break;
                }
                if end == i + 2
                    && !(initial
                        || words[end - 1].text.ends_with('.')
                        || surname(&key(&w.text))
                        || surname(&key(&words[end - 1].text))
                        || w.person.unwrap_or_default() >= 0.65
                        || labelled)
                {
                    break;
                }
                end += 1;
            }
            let group = &words[i..end];
            let multi = group.len() > 1;
            // Department values and appointment service labels sometimes
            // receive high person scores from an isolated capitalized word.
            if !multi
                && !labelled
                && (matches!(
                    key(&first.text).as_str(),
                    "art"
                        | "sound"
                        | "lighting"
                        | "hair"
                        | "production"
                        | "design"
                        | "finance"
                        | "sales"
                ) && lines.iter().any(|r| {
                    r.len() == 1
                        && key(&r[0].text) == "department"
                        && r[0].x.abs_diff(first.x) <= h
                        && r[0].bottom < first.y
                        && first.y - r[0].bottom < 32 * h
                }) || words
                    .get(i + 1)
                    .is_some_and(|w| matches!(w.text.as_str(), "·" | "•" | "-"))
                    && words.get(i + 2).is_some_and(|w| {
                        matches!(
                            key(&w.text).as_str(),
                            "vaccination" | "microchip" | "dental"
                        )
                    }))
            {
                i += 1;
                continue;
            }
            // A code and separator followed by an isolated title is a resource tag.
            if !multi
                && !labelled
                && i >= 2
                && matches!(words[i - 1].text.as_str(), "·" | "•" | "-")
                && words[i - 2].text.contains('-')
                && words[i - 2].text.chars().any(char::is_numeric)
                && words[i - 2].text.chars().any(char::is_alphabetic)
            {
                i += 1;
                continue;
            }
            let score = group.iter().filter_map(|w| w.person).fold(0f32, f32::max);
            let is_given = given(&key(&first.text));
            let pattern = multi
                && (is_given
                    || group
                        .iter()
                        .any(|w| surname(&key(&w.text)) || given(&key(&w.text))));
            // An isolated, poorly read toolbar word can get a high model score.
            // Keep given names, surnames and explicitly labelled fields.
            if !multi
                && !labelled
                && !is_given
                && !surname(&key(&first.text))
                && (first.conf < 60.0 || score < 0.75)
            {
                i += 1;
                continue;
            }
            if multi
                && !labelled
                && !pattern
                && first.text.chars().all(char::is_uppercase)
                && first.text.chars().count() <= 2
                && first.person.unwrap_or_default() < 0.2
            {
                i += 1;
                continue;
            }
            if multi
                && !labelled
                && !pattern
                && first.conf < 35.0
                && group.iter().all(|a| a.conf < 75.0)
            {
                i += 1;
                continue;
            }
            // A participant column may contain names in several languages.
            // Confirm the alignment with a mailbox on the same row.
            let participant = i == 0
                && participant_headers.iter().any(|header| {
                    header.x.abs_diff(first.x) <= h
                        && header.bottom <= first.y
                        && first.y - header.bottom < h * 25
                });
            let roster = multi
                && mailboxes.iter().any(|(w, local)| {
                    if w.x <= group.last().unwrap().right || w.y.abs_diff(first.y) > h / 2 {
                        return false;
                    }
                    // The full pair in the adjacent address can corroborate a
                    // name even when the model assigns a low person score.
                    participant
                        || (group.len() == 2
                            && group.iter().all(|word| {
                                let part = key(&word.text);
                                part.chars().count() >= 3
                                    && local.split(['.', '_', '-']).any(|s| s == part)
                            }))
                });
            let tier = if labelled || (multi && score >= 0.88) {
                "high"
            } else if roster || pattern || score >= 0.75 || (multi && score >= 0.4) {
                "medium"
            } else if (multi && first.person.is_none()) || score >= 0.2 || is_given {
                "low"
            } else {
                i += 1;
                continue;
            };
            if tier != "low" {
                known.insert(phrase(group));
            }
            out.push(mask(group, tier, width, height));
            i = end;
        }
    }
    // Revisit the original words, including lowercase repeats. Each occurrence
    // stays independently reviewable even when confidence came from another line.
    if !known.is_empty() {
        for line in lines {
            for i in 0..line.len() {
                for n in (1..=3.min(line.len() - i)).rev() {
                    let group = &line[i..i + n];
                    if group.windows(2).all(|p| adjacent(&p[0], &p[1]))
                        && known.contains(&phrase(group))
                    {
                        let repeat = mask(group, "medium", width, height);
                        if !out.iter().any(|d| {
                            d.x <= repeat.x
                                && d.right >= repeat.right
                                && d.y <= repeat.y
                                && d.bottom >= repeat.bottom
                                && d.tier != "low"
                        }) {
                            out.push(repeat);
                        }
                        break;
                    }
                }
            }
        }
    }
    out.sort_by_key(|d| (d.y, d.x));
    let mut unique: Vec<Detection> = Vec::new();
    for d in out {
        if let Some(prev) = unique
            .iter_mut()
            .find(|p| p.x.abs_diff(d.x) <= 5 && p.y.abs_diff(d.y) <= 4)
        {
            if prev.tier == "low" && d.tier != "low" {
                *prev = d
            }
        } else {
            unique.push(d);
        }
    }
    suggest_variants(&known, lines, &mut unique, width, height);
    unique
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spelling_distance_counts_characters() {
        assert!(similar("коваленко", "ковалинко"));
        assert!(similar("коваленко", "коволинко"));
        assert!(similar("morgan", "morgann"));
        assert!(similar("morgan", "morgn"));
        assert!(!similar("morgan", "morgan"));
        assert!(!similar("morgan", "martin"));
        assert!(!similar("alice", "alexa"));
    }

    #[test]
    fn approximate_names_need_a_strong_seed_and_adjacent_words() {
        let row = |text: &str, y| {
            text.split_whitespace()
                .enumerate()
                .map(|(i, s)| Word {
                    text: s.into(),
                    x: i as u32 * 70,
                    right: i as u32 * 70 + 62,
                    y,
                    bottom: y + 15,
                    column: None,
                    person: None,
                    conf: 95.0,
                })
                .collect::<Vec<_>>()
        };
        let mut separated = row("alice morgun", 220);
        separated[1].x += 100;
        separated[1].right += 100;
        let rows = [
            row("alice morgun", 10),
            row("Name: Alice Morgan", 40),
            row("alice morgan,", 70),
            row("alixe morgan", 100),
            row("alixe morgun", 130),
            row("alice morgun", 160),
            row("alice morgun@example.org", 190),
            separated,
        ];
        let hits = super::super::detect(&rows, 400, 250);
        let names: Vec<_> = hits
            .iter()
            .filter(|d| d.kind == "name")
            .map(|d| (d.y, d.tier))
            .collect();
        assert_eq!(
            names,
            [
                (8, "low"),
                (38, "high"),
                (68, "medium"),
                (98, "low"),
                (158, "low")
            ]
        );
    }
}
