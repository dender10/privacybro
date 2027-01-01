//! Offline training adapter, compiled as a child of rules in the benchmark only.
//! Candidate selection, numeric features and supervision are separate. This
//! module never receives labels, template IDs, suite names or split membership.
use super::{names, Detection, Word};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct Example {
    // For matching to synthetic ink annotations only. Not part of the model.
    bounds: [u32; 4],
    proposed: bool,
    features: Features,
}

#[derive(Serialize, Default)]
struct Features {
    words: u32,
    letters: u32,
    capitals: u32,
    upper_tokens: u32,
    joined: u32,
    initials: u32,
    given_tokens: u32,
    surname_tokens: u32,
    person_max: i32,
    person_mean: i32,
    confidence_min: i32,
    relative_height: u32,
    aspect: u32,
    same_row: u32,
    numeric_peers: u32,
    column_peers: u32,
    similar_width_peers: u32,
    repeated: u32,
    lowercase_repeats: u32,
    nearby_label: u32,
    nearby_email: u32,
    nearby_phone: u32,
    nearby_handle: u32,
    nearby_amount: u32,
    nearby_percent: u32,
    nearby_time: u32,
    nearby_link: u32,
    nearby_icons: u32,
    nearby_numbers: u32,
    preceding_colon: u32,
    numeric_below: u32,
    short_peers: u32,
}

fn height(w: &Word) -> u32 {
    w.bottom.saturating_sub(w.y).max(1)
}

fn bounds(words: &[&Word]) -> [u32; 4] {
    [
        words.iter().map(|w| w.x).min().unwrap(),
        words.iter().map(|w| w.y).min().unwrap(),
        words.iter().map(|w| w.right).max().unwrap(),
        words.iter().map(|w| w.bottom).max().unwrap(),
    ]
}

fn contains(b: [u32; 4], w: &Word) -> bool {
    (b[0]..b[2]).contains(&w.x.midpoint(w.right)) && (b[1]..b[3]).contains(&w.y.midpoint(w.bottom))
}

struct Token<'a> {
    w: &'a Word,
    key: String,
    digits: usize,
    len: usize,
}

struct Context<'a> {
    tokens: Vec<Token<'a>>,
    typical: u32,
}

impl<'a> Context<'a> {
    fn new(lines: &'a [Vec<Word>]) -> Self {
        let tokens: Vec<_> = lines
            .iter()
            .flatten()
            .map(|w| Token {
                w,
                key: names::key(&w.text),
                digits: w.text.bytes().filter(u8::is_ascii_digit).count(),
                len: w.text.chars().count(),
            })
            .collect();
        let mut heights: Vec<_> = tokens.iter().map(|t| height(t.w)).collect();
        heights.sort_unstable();
        Self {
            tokens,
            typical: heights.get(heights.len() / 2).copied().unwrap_or(1),
        }
    }

    fn features(&self, words: &[&Word]) -> Features {
        let mut f = Features {
            words: words.len() as u32,
            person_max: -1,
            person_mean: -1,
            confidence_min: 100,
            ..Default::default()
        };
        let mut scores = 0;
        let mut total = 0;
        let mut keys = Vec::new();
        for w in words {
            let k = names::key(&w.text);
            let letters = w.text.chars().filter(|c| c.is_alphabetic()).count() as u32;
            f.letters += letters;
            f.capitals += w.text.chars().filter(|c| c.is_uppercase()).count() as u32;
            f.upper_tokens += u32::from(letters > 0 && !w.text.chars().any(char::is_lowercase));
            f.initials += u32::from(letters == 1 && w.text.ends_with('.'));
            f.joined += u32::from(w.text.contains(['-', '’', 'ʼ', '\'']));
            f.given_tokens += u32::from(names::given(&k));
            f.surname_tokens += u32::from(names::surname(&k));
            keys.push(k);
            f.confidence_min = f.confidence_min.min(w.conf.round() as i32);
            if let Some(score) = w.person {
                let s = (score.clamp(0., 1.) * 1000.).round() as i32;
                scores += 1;
                total += s;
                f.person_max = f.person_max.max(s);
            }
        }
        if scores > 0 {
            f.person_mean = total / scores;
        }
        let b = bounds(words);
        let h = b[3].saturating_sub(b[1]).max(1);
        let width = b[2].saturating_sub(b[0]);
        f.relative_height = (100 * h / self.typical).min(600);
        f.aspect = (100 * width / h).min(6000);
        for t in &self.tokens {
            let v = t.w;
            if contains(b, v) {
                continue;
            }
            let dy = v.y.midpoint(v.bottom).abs_diff(b[1].midpoint(b[3]));
            let dx = b[0].saturating_sub(v.right).max(v.x.saturating_sub(b[2]));
            let inline = dy <= h.max(height(v)) / 2;
            let aligned = v.x.abs_diff(b[0]) <= h;
            if !t.key.is_empty() && keys.contains(&t.key) {
                f.repeated += 1;
                f.lowercase_repeats += u32::from(v.text.starts_with(char::is_lowercase));
            }
            if inline {
                f.same_row += 1;
                f.numeric_peers += u32::from(t.digits > 0);
                f.short_peers += u32::from(t.len <= 2);
            } else if aligned && dy <= 20 * h {
                f.column_peers += 1;
                f.similar_width_peers +=
                    u32::from(v.right.saturating_sub(v.x).abs_diff(width) <= h);
            }
            if dy > 5 * h || dx > 14 * h {
                continue;
            }
            let s = &v.text;
            if (inline && v.right <= b[0] && dx <= 5 * h) || (aligned && v.bottom <= b[1]) {
                f.nearby_label += u32::from(names::label(&t.key));
                f.preceding_colon += u32::from(s.ends_with(':'));
            }
            f.nearby_email += u32::from(s.contains('@') && s.contains('.'));
            f.nearby_handle += u32::from(s.starts_with('@') && t.len >= 3);
            f.nearby_phone += u32::from(t.digits >= 9 || s.starts_with('+') && t.digits >= 1);
            f.nearby_amount += u32::from(s.contains(['$', '€', '£', '₴', '¥']));
            f.nearby_percent += u32::from(s.contains('%'));
            f.nearby_time += u32::from(t.digits >= 3 && s.contains(':'));
            f.nearby_link += u32::from(s.contains('/') && s.contains('.'));
            f.nearby_icons +=
                u32::from(t.len <= 2 && t.digits == 0 && !s.chars().any(char::is_alphabetic));
            f.nearby_numbers += u32::from(t.digits > 0);
            f.numeric_below += u32::from(t.digits > 0 && aligned && v.y >= b[3]);
        }
        f
    }
}

fn possible(w: &Word) -> bool {
    let s = w.text.trim_matches(|c: char| !c.is_alphanumeric());
    (2..=40).contains(&s.chars().count())
        && s.chars().all(|c| c.is_alphabetic() || "-'’ʼ".contains(c))
        && (s.starts_with(char::is_uppercase) || w.person.unwrap_or_default() >= 0.4)
}

pub(crate) fn extract(lines: &[Vec<Word>], masks: &[Detection]) -> Vec<Example> {
    let ctx = Context::new(lines);
    let mut out = Vec::new();
    // Match final, possibly merged masks back to the best OCR row. Compute
    // all features from the same unpadded token boxes as unselected spans.
    for m in masks.iter().filter(|m| matches!(m.kind, "name" | "credit")) {
        let b = [m.x, m.y, m.right, m.bottom];
        let Some(words) = lines
            .iter()
            .map(|r| r.iter().filter(|w| contains(b, w)).collect::<Vec<_>>())
            .filter(|r| !r.is_empty())
            .max_by_key(|r| {
                let a = bounds(r);
                a[2].saturating_sub(a[0])
            })
        else {
            continue;
        };
        out.push(Example {
            bounds: b,
            proposed: true,
            features: ctx.features(&words),
        });
    }
    // Include high-scoring UI words filtered out by earlier rules, not just
    // the few mistakes still visible after those rules.
    for row in lines {
        for (i, first) in row.iter().enumerate() {
            if !possible(first) || out.iter().any(|e| e.proposed && contains(e.bounds, first)) {
                continue;
            }
            let mut group = vec![first];
            for w in row.iter().skip(i + 1).take(2) {
                let prev = group.last().unwrap();
                if !possible(w)
                    || w.x < prev.x
                    || w.x.saturating_sub(prev.right) > height(prev).max(height(w))
                    || w.y.abs_diff(prev.y) > height(prev).max(height(w)) / 2
                    || prev.text.ends_with(':')
                {
                    break;
                }
                group.push(w);
            }
            let b = bounds(&group);
            if !out.iter().any(|e| e.bounds == b) {
                out.push(Example {
                    bounds: b,
                    proposed: false,
                    features: ctx.features(&group),
                });
            }
        }
    }
    out
}
