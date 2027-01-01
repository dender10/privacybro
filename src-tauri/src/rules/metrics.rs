//! Local negative evidence for resource and performance tables. A generic
//! "Name" header in such a table also labels applications and categories.
use super::{ocr_line::OcrLine, Word};
use std::ops::Range;

pub(super) struct Grid {
    top: u32,
    bottom: u32,
    edges: Vec<u32>,
}

fn percent(word: &Word) -> bool {
    word.text.ends_with('%') && word.text.chars().any(|c| c.is_ascii_digit())
}

fn rate(text: &str) -> bool {
    text.split_once('/').is_some_and(|(unit, time)| {
        unit.chars().filter(|c| c.is_alphabetic()).count() >= 2
            && matches!(time.to_lowercase().as_str(), "s" | "с" | "sec" | "сек")
    })
}

impl Grid {
    pub fn find(rows: &[Vec<Word>]) -> Option<Self> {
        let mut ticks: Vec<_> = rows.iter().flatten().filter(|w| percent(w)).collect();
        if ticks.len() < 3 {
            return None;
        }
        let rates: Vec<_> = rows.iter().flatten().filter(|w| rate(&w.text)).collect();
        if rates.len() < 2 {
            return None;
        }
        ticks.sort_unstable_by_key(|w| w.y);
        let mut ticks = ticks.as_slice();
        while let Some(first) = ticks.first() {
            let h = (first.bottom - first.y).max(8);
            let n = ticks.partition_point(|w| w.y - first.y <= h / 2);
            let mut edges: Vec<_> = ticks[..n].iter().map(|w| w.right).collect();
            ticks = &ticks[n..];
            if n < 3 {
                continue;
            }
            edges.sort_unstable();
            edges.dedup_by(|a, b| a.abs_diff(*b) < 2 * h);
            if edges.len() < 3 {
                continue;
            }
            // Require repeated throughput units aligned under the percentages.
            let mut below: Vec<_> = rates
                .iter()
                .copied()
                .filter(|w| {
                    w.y > first.bottom
                        && w.right >= edges[0].saturating_sub(4 * h)
                        && w.right <= edges[edges.len() - 1] + 4 * h
                })
                .collect();
            below.sort_unstable_by_key(|w| w.y);
            let aligned: Vec<_> = below
                .iter()
                .filter(|w| edges.iter().any(|x| x.abs_diff(w.right) <= h / 2))
                .collect();
            if let (Some(head), Some(tail)) = (aligned.first(), aligned.last()) {
                if tail.y - head.y > h {
                    return Some(Self {
                        top: first.y,
                        bottom: tail.bottom,
                        edges,
                    });
                }
            }
            // Centered headings need not share a right edge with their
            // values. Require three separate rows of the same rate column.
            for a in &below {
                let mut bottom = a.bottom;
                let mut rows = 1;
                for b in &below {
                    if b.y > bottom && b.right.abs_diff(a.right) < h {
                        bottom = b.bottom;
                        rows += 1;
                    }
                }
                if rows >= 3 {
                    return Some(Self {
                        top: first.y,
                        bottom,
                        edges,
                    });
                }
            }
        }
        None
    }

    pub fn control(&self, words: &[Word], index: usize, height: u32) -> bool {
        let word = &words[index];
        let h = (word.bottom - word.y).max(8);
        if word.y > self.top
            && word.y - self.top <= 3 * h
            && word.x >= self.edges[0].saturating_sub(3 * h)
            && word.right <= self.edges.last().unwrap() + 2 * h
            && words.len() == 1
        {
            return true;
        }
        if word.y <= self.top || word.right >= self.edges[0] {
            return false;
        }
        // Isolated category heading followed by a parenthesized item count.
        if let [_, middle @ .., count] = words {
            if index == 0
                && word.y < self.bottom
                && middle.len() <= 2
                && middle
                    .iter()
                    .all(|w| w.text.starts_with(char::is_lowercase))
                && count.x <= middle.last().unwrap_or(word).right + h
                && count
                    .text
                    .strip_prefix('(')
                    .and_then(|s| s.strip_suffix(')'))
                    .is_some_and(|s| {
                        !s.is_empty() && s.len() <= 5 && s.bytes().all(|c| c.is_ascii_digit())
                    })
            {
                return true;
            }
        }
        // Single footer toggle beside a large chevron. OCR often reports
        // that icon as a digit. Require both the icon and the panel edge.
        index == 1
            && words.len() == 2
            && word.y > self.bottom
            && height.saturating_sub(word.bottom) <= 6 * h
            && words[0].x <= 2 * h
            && words[0].right <= word.x
            && word.x - words[0].right <= h
            && words[0].text.chars().count() == 1
            && !words[0].text.chars().any(char::is_alphabetic)
            && words[0].bottom - words[0].y > h
    }

    pub fn split_reading(&self, line: &OcrLine<'_>, span: Range<usize>) -> bool {
        let mut values = line.words_in(span.clone());
        let (Some(first), Some(second), None) = (values.next(), values.next(), values.next())
        else {
            return false;
        };
        let Some(unit) = line.words_in(span.end..line.text.len()).next() else {
            return false;
        };
        let h = (first.bottom - first.y).max(8);
        // Two short numbers in consecutive columns followed by a rate unit.
        // OCR can turn a storage unit into digits and lose decimal commas.
        self.top < first.y
            && first.y <= self.bottom
            && second.x > first.right + h
            && unit.x >= second.right
            && unit.x <= second.right + h
            && first.text.bytes().filter(u8::is_ascii_digit).count() < 9
            && second.text.bytes().filter(u8::is_ascii_digit).count() <= 4
            && rate(&unit.text)
            && self.edges.windows(2).any(|pair| {
                pair[0].abs_diff(first.right) <= h / 2 && pair[1].abs_diff(unit.right) <= h / 2
            })
    }
}

// A currency amount, a decimal star rating and a parenthesized review
// count are separate values even when OCR drops the star between them.
pub(super) fn price_and_rating(line: &OcrLine<'_>, span: Range<usize>) -> bool {
    let mut words = line.words_in(span);
    let (Some(price), Some(rating), Some(count), None) =
        (words.next(), words.next(), words.next(), words.next())
    else {
        return false;
    };
    let price = price.text.as_str();
    let currency = ['$', '€', '£', '₴', '¥', '₹'];
    if !(price.starts_with(currency) || price.ends_with(currency)) {
        return false;
    }
    let decimal = |s: &str| {
        s.replace(',', ".")
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite() && *n >= 0.)
    };
    decimal(price.trim_matches(currency)).is_some()
        && rating.text.contains(['.', ','])
        && decimal(&rating.text).is_some_and(|n| n <= 5.)
        && count
            .text
            .strip_prefix('(')
            .and_then(|s| s.strip_suffix(')'))
            .is_some_and(|s| !s.is_empty() && s.len() <= 6 && s.bytes().all(|c| c.is_ascii_digit()))
}

// OCR can join the first few terms of a numeric comment. Only exclude
// short, regularly spaced arithmetic or quadratic progressions after a
// comment marker. Ordinary phone grouping is insufficient evidence.
pub(super) fn numeric_series(line: &OcrLine<'_>, span: Range<usize>) -> bool {
    let prefix = line.text[..span.start].trim_end();
    if !prefix.ends_with('#') && !prefix.ends_with("//") {
        return false;
    }
    let mut words = line.words_in(span);
    words.next();
    let Some(ns) = words
        .map(|w| w.text.parse::<u16>().ok().map(i32::from))
        .collect::<Option<Vec<_>>>()
    else {
        return false;
    };
    ns.len() >= 4
        && ns.iter().all(|n| *n < 1000)
        && ns.windows(2).all(|v| v[0] < v[1])
        && ns
            .windows(4)
            .all(|v| v[3] - 3 * v[2] + 3 * v[1] - v[0] == 0)
}
