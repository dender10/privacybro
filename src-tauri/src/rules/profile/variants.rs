//! Profile-bound variants only. Never look for a surname by itself.
use regex::Regex;
use std::{ops::Range, sync::LazyLock};

fn clean(s: &str) -> String {
    s.to_lowercase()
        .replace(['’', 'ʼ'], "'")
        .replace(['‑', '–'], "-")
}

fn ukrainian(s: &str) -> bool {
    s.chars()
        .any(|c| matches!(c, 'а'..='я' | 'є' | 'ґ' | 'і' | 'ї'))
}

// Compare scripts in Latin space instead of guessing a unique Cyrillic spelling.
// Ukrainian Cabinet resolution 55 (2010), including word-initial forms and зг.
fn roman(s: &str) -> String {
    let mut out = String::new();
    let mut first = true;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        out.push_str(match c {
            'а' => "a",
            'б' => "b",
            'в' => "v",
            'г' => "h",
            'ґ' => "g",
            'д' => "d",
            'е' => "e",
            'є' => {
                if first {
                    "ye"
                } else {
                    "ie"
                }
            }
            'ж' => "zh",
            'з' if chars.peek() == Some(&'г') => {
                chars.next();
                "zgh"
            }
            'з' => "z",
            'и' => "y",
            'і' => "i",
            'ї' => {
                if first {
                    "yi"
                } else {
                    "i"
                }
            }
            'й' => {
                if first {
                    "y"
                } else {
                    "i"
                }
            }
            'к' => "k",
            'л' => "l",
            'м' => "m",
            'н' => "n",
            'о' => "o",
            'п' => "p",
            'р' => "r",
            'с' => "s",
            'т' => "t",
            'у' => "u",
            'ф' => "f",
            'х' => "kh",
            'ц' => "ts",
            'ч' => "ch",
            'ш' => "sh",
            'щ' => "shch",
            'ь' | '\'' => "",
            'ю' => {
                if first {
                    "yu"
                } else {
                    "iu"
                }
            }
            'я' => {
                if first {
                    "ya"
                } else {
                    "ia"
                }
            }
            _ => {
                out.push(c);
                first = c == '-';
                continue;
            }
        });
        first = false;
    }
    out
}

// The four groups represent genitive, dative, accusative and instrumental.
// Link compatible endings instead of accepting arbitrary word stems.
fn cases(s: &str, family: bool) -> [Vec<String>; 4] {
    let fixed = || std::array::from_fn(|_| vec![s.to_owned()]);
    if !ukrainian(s) || s.chars().count() < 3 {
        return fixed();
    }
    let (suffix, tails) = if family && s.ends_with("ий") {
        ("ий", ["ого", "ому", "ого", "им"])
    } else if family && (s.ends_with("ська") || s.ends_with("цька")) {
        ("а", ["ої", "ій", "у", "ою"])
    } else if s.ends_with("ія") {
        ("я", ["ї", "ї", "ю", "єю"])
    } else if s.ends_with('а') {
        ("а", ["и", "і", "у", "ою"])
    } else if s.ends_with('я') {
        ("я", ["і", "і", "ю", "ею"])
    } else if s.ends_with('ь') {
        ("ь", ["я", "ю еві", "я", "ем"])
    } else if s.ends_with('й') {
        ("й", ["я", "ю єві", "я", "єм"])
    } else if s.ends_with('о') {
        ("о", ["а", "у ові", "а", "ом"])
    } else if s.ends_with([
        'б', 'в', 'г', 'ґ', 'д', 'ж', 'з', 'к', 'л', 'м', 'н', 'п', 'р', 'с', 'т', 'ф', 'х', 'ц',
        'ч', 'ш', 'щ',
    ]) {
        ("", ["а", "у ові", "а", "ом ем"])
    } else {
        return fixed();
    };
    let stem = &s[..s.len() - suffix.len()];
    tails.map(|group| {
        group
            .split_whitespace()
            .map(|tail| format!("{stem}{tail}"))
            .collect()
    })
}

pub(super) struct Name {
    first: String,
    last: String,
    forms: Vec<(String, String)>,
    latin: Vec<(String, String)>,
}

impl Name {
    pub fn parse(value: &str) -> Option<Self> {
        let mut words = value.split_whitespace();
        let first = clean(words.next()?);
        let last = clean(words.next()?);
        if words.next().is_some()
            || [&first, &last].iter().any(|w| {
                w.chars().count() < 2
                    || !w
                        .chars()
                        .all(|c| c.is_alphabetic() || matches!(c, '-' | '\''))
            })
        {
            return None;
        }
        let mut forms = vec![(first.clone(), last.clone())];
        if ukrainian(&first) && ukrainian(&last) {
            for (given, family) in cases(&first, false).iter().zip(cases(&last, true)) {
                for a in given {
                    // Some family names stay unchanged.
                    forms.push((a.clone(), last.clone()));
                    for b in &family {
                        forms.push((a.clone(), b.clone()));
                    }
                }
            }
            forms.sort_unstable();
            forms.dedup();
        }
        let latin = forms.iter().map(|(a, b)| (roman(a), roman(b))).collect();
        Some(Self {
            first,
            last,
            forms,
            latin,
        })
    }

    pub(super) fn exact(&self, first: &str, last: &str) -> bool {
        self.first == clean(first) && self.last == clean(last)
    }

    pub(super) fn vocative(&self, word: &str) -> bool {
        let first = self.first.as_str();
        if !ukrainian(first) || first.chars().count() < 3 {
            return false;
        }
        let (stem, ending) = if let Some(stem) = first.strip_suffix('а') {
            (stem, "о")
        } else if let Some(stem) = first.strip_suffix('я') {
            (stem, if stem.ends_with('і') { "є" } else { "е" })
        } else if let Some(stem) = first.strip_suffix(['ь', 'й']) {
            (stem, "ю")
        } else if let Some(stem) = first.strip_suffix('о') {
            (stem, "е")
        } else if first.ends_with(['к', 'г', 'х']) {
            (first, "у")
        } else if first.ends_with([
            'б', 'в', 'д', 'ж', 'з', 'л', 'м', 'н', 'п', 'р', 'с', 'т', 'ф', 'ч', 'ш',
        ]) {
            (first, "е")
        } else {
            return false;
        };
        clean(word).strip_suffix(ending) == Some(stem)
    }

    fn agrees(&self, a: &str, b: &str, initial: bool) -> bool {
        let cross = ukrainian(a) != ukrainian(&self.first);
        let cross_family = ukrainian(b) != ukrainian(&self.last);
        if initial {
            // Require a dotted initial and a whole, nontrivial family name.
            if self.last.chars().count() < 4 || cross != cross_family {
                return false;
            }
            return if cross {
                roman(b) == roman(&self.last)
                    && roman(&self.first).chars().next() == roman(a).chars().next()
            } else {
                self.first.starts_with(a) && b == self.last
            };
        }
        if cross && cross_family {
            let pair = (roman(a), roman(b));
            return !pair.0.is_empty() && !pair.1.is_empty() && self.latin.contains(&pair);
        }
        if self.forms.iter().any(|(f, l)| a == f && b == l) {
            return true;
        }
        if a != self.first && b != self.last {
            return false;
        }
        self.first.chars().count() + self.last.chars().count() >= 9
            && ((a == self.first && reading_error(&self.last, b))
                || (b == self.last && reading_error(&self.first, a)))
    }
}

fn reading_error(expected: &str, seen: &str) -> bool {
    // One lookalike substitution or a duplicated neighbouring glyph.
    let a: Vec<_> = expected.chars().collect();
    let b: Vec<_> = seen.chars().collect();
    if a.len() < 4 || a.len().abs_diff(b.len()) > 1 {
        return false;
    }
    let i = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    if i == 0 {
        return false;
    }
    if a.len() != b.len() {
        let (long, short) = if a.len() > b.len() {
            (&a, &b)
        } else {
            (&b, &a)
        };
        return long[i] == long[i - 1] && long[i + 1..] == short[i..];
    }
    i < a.len()
        && a[i + 1..] == b[i + 1..]
        && (b[i] == b[i - 1]
            || [
                "0oо", "1ilі", "3з", "5s", "8b", "aа", "cс", "eе", "pр", "xх", "yу",
            ]
            .iter()
            .any(|group| group.contains(a[i]) && group.contains(b[i])))
}

pub(super) fn names(text: &str, entries: &[Name], out: &mut Vec<Range<usize>>) {
    if entries.is_empty() {
        return;
    }
    static TOKEN: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"\b[\p{L}0-9]+(?:['’ʼ‑–-][\p{L}0-9]+)*\b").unwrap());
    let mut it = TOKEN.find_iter(text).peekable();
    while let Some(left) = it.next() {
        let Some(right) = it.peek() else { break };
        let gap = &text[left.end()..right.start()];
        let initial = left.as_str().chars().count() == 1 && gap.starts_with('.');
        let sep = if initial || gap.starts_with(',') {
            &gap[1..]
        } else {
            gap
        };
        if !sep.chars().all(char::is_whitespace) || !super::one_line_break(sep) {
            continue;
        }
        let a = clean(left.as_str());
        let b = clean(right.as_str());
        if entries
            .iter()
            .any(|n| n.agrees(&a, &b, initial) || (!initial && n.agrees(&b, &a, false)))
        {
            out.push(left.start()..right.end());
            // A surname cannot also start a reversed match with the next
            // person's given name. Keep consecutive occurrences independent.
            it.next();
        }
    }
}
