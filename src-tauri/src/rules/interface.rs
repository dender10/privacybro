//! Recognize roles in the two-dimensional layout before a name can seed repeats.
//! OCR can deliver separate columns in arbitrary order. Work in units of local
//! text height and compare aligned cells, never absolute screen coordinates.
#[path = "captions.rs"]
mod captions;
#[path = "panels.rs"]
mod panels;

use super::{
    names::{heading, key},
    Word,
};

#[derive(Debug, PartialEq)]
pub(super) enum Role {
    Navigation,
    Control,
    TableHeader,
    FileMetadata,
    Status,
    CardLabel,
    Checklist,
    Product,
    Icon,
}

fn height(w: &Word) -> u32 {
    (w.bottom - w.y).max(8)
}
fn same_line(a: &Word, b: &Word) -> bool {
    a.y.abs_diff(b.y) <= height(a).max(height(b)) * 2 / 3
}
fn number(w: &Word) -> bool {
    w.text.chars().any(|c| c.is_ascii_digit())
}
fn clock(w: &Word) -> bool {
    w.text.split_once(':').is_some_and(|(a, b)| {
        (1..=2).contains(&a.len())
            && b.len() == 2
            && a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit())
    })
}
// Page OCR can concatenate the final minutes of a clock with a date,
// or read overlapping month groups on the next baseline. Require both
// calendar structure and a neighbouring clock, never a digit count alone.
pub(super) fn clock_date(
    lines: &[Vec<Word>],
    line: &super::OcrLine<'_>,
    span: std::ops::Range<usize>,
) -> bool {
    use std::sync::LazyLock;
    static DATE: LazyLock<regex::Regex> = LazyLock::new(|| {
        regex::Regex::new(
        r"^(?:[0-2]?[0-9]|3[01])\s*[./-]\s*(?:0?[1-9]|1[012])\s*[./-]\s*(?:(?:0?[1-9]|1[012])\s*[./-]\s*)?(?:19|20)[0-9]{2}$"
    ).unwrap()
    });
    let raw = &line.text[span.clone()];
    if !raw.contains(['.', '/', '-']) {
        return false;
    }
    if let Some(prefix) = line.text[..span.start].strip_suffix(':') {
        let hour = prefix
            .rsplit(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("");
        if let Some((minutes, date)) = raw.split_once(char::is_whitespace) {
            if hour.len() <= 2
                && hour.parse::<u8>().is_ok_and(|v| v < 24)
                && minutes.len() == 2
                && minutes.parse::<u8>().is_ok_and(|v| v < 60)
                && DATE.is_match(date.trim())
            {
                return true;
            }
        }
    }
    if !DATE.is_match(raw) {
        return false;
    }
    let mut words = line.words_in(span);
    let Some(first) = words.next() else {
        return false;
    };
    let last = words.last().unwrap_or(first);
    let h = height(first);
    lines.iter().flatten().any(|w| {
        clock(w)
            && w.y.abs_diff(first.y) <= h * 2
            && w.x <= last.right + h
            && w.right + h >= first.x
    })
}

fn date(w: &Word) -> bool {
    w.text.bytes().filter(u8::is_ascii_digit).count() >= 6
        && w.text.matches(['.', '/', '-']).count() == 2
}
fn count(w: &Word) -> bool {
    let s = w.text.trim_matches(['(', ')', '.']);
    !s.is_empty() && s.len() <= 4 && s.bytes().all(|c| c.is_ascii_digit())
}

pub(super) struct Layout<'a> {
    cells: &'a [Vec<Word>],
    words: Vec<&'a Word>,
    comparison: Vec<&'a Word>,
    times: Vec<&'a Word>,
    dates: Vec<&'a Word>,
    size_units: Vec<&'a Word>,
    width: u32,
    screen_height: u32,
}

impl<'a> Layout<'a> {
    pub fn new(cells: &'a [Vec<Word>], width: u32, screen_height: u32) -> Self {
        let words: Vec<_> = cells
            .iter()
            .flatten()
            .filter(|w| w.column.is_none())
            .collect();
        let comparison = cells
            .iter()
            .filter_map(|row| {
                let [a] = row.as_slice() else { return None };
                if !matches!(key(&a.text).as_str(), "before" | "previous" | "було" | "до") {
                    return None;
                }
                words
                    .iter()
                    .any(|b| {
                        b.x > a.right
                            && same_line(a, b)
                            && matches!(
                                key(&b.text).as_str(),
                                "after" | "current" | "стало" | "після"
                            )
                    })
                    .then_some(a)
            })
            .collect();
        let times = words.iter().copied().filter(|w| clock(w)).collect();
        let dates = words.iter().copied().filter(|w| date(w)).collect();
        let size_units = words
            .iter()
            .copied()
            .filter(|w| {
                matches!(
                    w.text.as_str(),
                    "KB" | "MB" | "GB" | "KiB" | "MiB" | "КБ" | "МБ" | "ГБ"
                )
            })
            .collect();
        Self {
            cells,
            words,
            comparison,
            times,
            dates,
            size_units,
            width,
            screen_height,
        }
    }

    pub fn role(&self, cell: &[Word], i: usize, labelled: bool) -> Option<Role> {
        let w = &cell[i];
        let h = height(w);
        if w.column.is_some()
            || self
                .words
                .iter()
                .any(|v| same_line(w, v) && v.text.contains('@') && v.text.contains('.'))
        {
            return None;
        }
        if let Some(role) = self.file_role(w) {
            return Some(role);
        }
        if labelled {
            return None;
        }
        let peers: Vec<_> = self
            .words
            .iter()
            .copied()
            .filter(|v| same_line(w, v))
            .collect();
        let column: Vec<_> = self
            .words
            .iter()
            .copied()
            .filter(|v| v.x.abs_diff(w.x) <= h / 2 && !same_line(w, v))
            .collect();

        if let Some(role) = self.table_role(w, &peers, &column) {
            return Some(role);
        }
        // Repeated badges across columns and rows identify a card grid.
        // Counted column headings and short titles sit beside those badges.
        if self.card_label(w) {
            return Some(Role::CardLabel);
        }

        // A repeated row of icons in two separate panes can be read as
        // the same two letters. Require implausibly wide glyphs as well.
        if cell.len() == 1
            && w.text.chars().count() <= 2
            && w.right - w.x >= h * 2
            && peers
                .iter()
                .any(|p| p.x.abs_diff(w.x) > h * 6 && p.text == w.text && p.right - p.x >= h * 2)
        {
            return Some(Role::Icon);
        }

        // A price and a review count sit directly under each catalog title.
        if self
            .cells
            .iter()
            .filter(|r| {
                r.first().is_some_and(|p| {
                    p.y >= w.bottom
                        && p.y - w.bottom <= h * 2
                        && number(p)
                        && r.len() >= 3
                        && r.last()
                            .is_some_and(|q| count(q) && q.text.starts_with('('))
                })
            })
            .count()
            >= 2
            && column
                .iter()
                .any(|p| p.y >= w.bottom && p.y - w.bottom <= h * 2 && number(p))
        {
            return Some(Role::Product);
        }

        if self.checklist(w, cell, i, &column) {
            return Some(Role::Checklist);
        }

        // Top navigation and settings panels have rows of short controls
        // and a separate rail. A prominent title by itself is not evidence.
        if w.y < self.screen_height / 5
            && w.x < self.width / 4
            && i == 1
            && cell[0].text.chars().count() <= 2
            && peers.iter().filter(|v| heading(&key(&v.text))).count() >= 2
        {
            return Some(Role::Navigation);
        }
        if self.settings_panel(w, cell, i, &peers) {
            return Some(Role::Control);
        }
        None
    }

    fn file_role(&self, w: &Word) -> Option<Role> {
        let h = height(w);
        // A file list may have a generic Name column. A run of timestamp
        // pairs and byte sizes distinguishes it from a people directory.
        if self.dates.len() >= 3 && self.times.len() >= 3 && self.size_units.len() >= 2 {
            let aligned = self
                .dates
                .iter()
                .filter(|d| d.x.abs_diff(w.x) <= h && d.y > w.bottom)
                .count();
            if aligned >= 3
                && self
                    .dates
                    .iter()
                    .any(|d| d.x.abs_diff(w.x) <= h && d.y > w.bottom && d.y - w.bottom < 8 * h)
            {
                return Some(Role::TableHeader);
            }
            if let Some(d) = self.dates.iter().find(|d| same_line(w, d)) {
                let ext = w.x > d.right
                    && w.text.chars().count() <= 5
                    && w.text.chars().all(char::is_uppercase)
                    && self
                        .size_units
                        .iter()
                        .any(|u| u.x > w.right && same_line(u, w));
                let folder = w.right < d.x
                    && self.words.iter().any(|v| {
                        same_line(w, v)
                            && v.x > d.right
                            && matches!(
                                key(&v.text).as_str(),
                                "folder" | "directory" | "папка" | "тека" | "каталог"
                            )
                    });
                if ext || folder {
                    return Some(Role::FileMetadata);
                }
            }
        }
        None
    }

    fn table_role(&self, w: &Word, peers: &[&Word], column: &[&Word]) -> Option<Role> {
        let h = height(w);
        // Timetable column titles and status cells. A clock anywhere on
        // its own is insufficient. Require several rows of aligned times.
        if self.times.len() >= 3 {
            if peers.len() >= 3
                && peers.iter().any(|p| {
                    self.times
                        .iter()
                        .filter(|t| {
                            t.x.abs_diff(p.x) <= h && t.y > p.bottom && t.y - p.bottom < 24 * h
                        })
                        .count()
                        >= 3
                })
                && column
                    .iter()
                    .filter(|v| v.y > w.bottom && v.y - w.bottom < 24 * h)
                    .count()
                    >= 3
                && !peers.iter().any(|v| clock(v))
            {
                return Some(Role::TableHeader);
            }
            if self.times.iter().any(|v| same_line(w, v))
                && column.iter().any(|v| {
                    v.bottom < w.y
                        && matches!(
                            key(&v.text).as_str(),
                            "status" | "state" | "статус" | "стан"
                        )
                })
                && column
                    .iter()
                    .filter(|v| self.times.iter().any(|t| same_line(t, v)))
                    .count()
                    >= 2
            {
                return Some(Role::Status);
            }
        }

        // Numeric comparison matrices. Distinguish the two comparison
        // axes from a generic table that may list actual people.
        if self.comparison.iter().any(|a| {
            self.words
                .iter()
                .filter(|v| {
                    v.x.abs_diff(a.x) <= h
                        && v.y > a.bottom
                        && v.y - a.bottom <= 15 * h
                        && number(v)
                })
                .count()
                >= 2
                && (same_line(a, w)
                    || w.right < a.x
                        && a.bottom < w.y
                        && w.y - a.bottom <= 15 * h
                        && peers.iter().any(|v| v.x.abs_diff(a.x) <= h && number(v)))
        }) {
            return Some(Role::TableHeader);
        }

        None
    }

    fn checklist(&self, w: &Word, cell: &[Word], i: usize, column: &[&Word]) -> bool {
        let h = height(w);
        // Left checklist alongside a numbered, multi-line instruction list.
        i == 1
            && cell[0].text.chars().count() <= 2
            && w.x < self.width / 3
            && self
                .words
                .iter()
                .filter(|v| {
                    v.x.abs_diff(cell[0].x) <= h / 2
                        && v.y.abs_diff(w.y) <= 10 * h
                        && v.text.chars().count() <= 2
                })
                .count()
                >= 3
            && column
                .iter()
                .filter(|v| v.y.abs_diff(w.y) <= 10 * h)
                .count()
                >= 2
            && self
                .cells
                .iter()
                .filter(|r| {
                    r.len() >= 4
                        && r[0].x > w.right
                        && r[0].y.abs_diff(w.y) <= 10 * h
                        && r.iter().any(|v| v.text.starts_with(char::is_lowercase))
                })
                .count()
                >= 2
            && self
                .words
                .iter()
                .filter(|v| v.x > w.right && v.y.abs_diff(w.y) <= 10 * h && count(v))
                .count()
                >= 2
    }

    fn settings_panel(&self, w: &Word, cell: &[Word], i: usize, peers: &[&Word]) -> bool {
        let h = height(w);
        let title = w.y < self.screen_height / 8
            && w.x < self.width / 4
            && i == 1
            && cell[0].text.chars().count() <= 2;
        let toggle = peers.iter().any(|v| {
            v.x > self.width * 3 / 4
                && matches!(
                    key(&v.text).as_str(),
                    "on" | "off"
                        | "enabled"
                        | "disabled"
                        | "увімкнено"
                        | "вимкнено"
                        | "увімкнути"
                        | "вимкнути"
                )
        });
        if !title && !toggle {
            return false;
        }
        let rail = self
            .cells
            .iter()
            .filter(|r| {
                r.first().is_some_and(|p| {
                    p.x < self.width / 5 && p.y > self.screen_height / 8 && r.len() <= 3
                })
            })
            .count();
        rail >= 4
            && self
                .words
                .iter()
                .filter(|v| {
                    v.x > self.width / 4
                        && v.x < self.width / 2
                        && v.y > self.screen_height / 8
                        && v.text.chars().count() <= 2
                        && v.right - v.x <= 2 * h
                })
                .count()
                >= 2
    }

    fn card_label(&self, w: &Word) -> bool {
        let h = height(w);
        // Most documents do not contain three columns with matching labels.
        if self.cells.len() < 6 {
            return false;
        }
        let badge_rows = |p: &&Word| p.x.abs_diff(w.x) < 3 * h && p.y.abs_diff(w.y) <= 7 * h;
        self.words.iter().copied().filter(badge_rows).any(|p| {
            if p.text.chars().count() < 3 || number(p) {
                return false;
            }
            let across = self
                .words
                .iter()
                .filter(|q| q.text == p.text && same_line(p, q) && q.x.abs_diff(p.x) > 6 * h)
                .take(2)
                .count();
            if across < 2
                || !self
                    .words
                    .iter()
                    .any(|q| q.text == p.text && q.x.abs_diff(p.x) < h && q.y.abs_diff(p.y) > 5 * h)
            {
                return false;
            }
            if p.text == w.text {
                return true;
            }
            let counted = self
                .cells
                .iter()
                .filter(|r| r.last().is_some_and(|v| same_line(v, w) && count(v)) && r.len() >= 2)
                .count();
            if counted >= 2 && w.bottom < p.y {
                return true;
            }
            // Card titles below a badge, with a separate row of counters.
            p.bottom < w.y
                && w.y - p.bottom < 3 * h
                && self.words.iter().any(|q| {
                    q.x >= w.x
                        && q.x - w.x < 7 * h
                        && q.y > w.bottom
                        && q.y - w.bottom < 4 * h
                        && number(q)
                })
        })
    }
}
