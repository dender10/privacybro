//! Repeated labels and measurements in screenshot interfaces. Only short
//! candidates without personal evidence reach these checks.
use super::{height, number, same_line, Layout, Word};
use crate::rules::names::key;

fn navigation(w: &Word) -> bool {
    matches!(
        key(&w.text).as_str(),
        "home"
            | "explore"
            | "favorites"
            | "browse"
            | "categories"
            | "settings"
            | "головна"
            | "огляд"
            | "обране"
            | "категорії"
            | "налаштування"
    )
}

// Map labels may have units in a separate box or directly after the number.
fn distance(row: &[Word]) -> bool {
    row.iter().enumerate().any(|(i, p)| {
        let unit = key(&p.text);
        matches!(
            unit.as_str(),
            "km" | "км" | "m" | "м" | "mi" | "т" | "ш" | "п"
        ) && (number(p) || i > 0 && number(&row[i - 1]))
    })
}

fn swatch(p: &Word) -> bool {
    // Recover six hex digits even when a copy icon is glued to the value.
    let Some(code) = p.text.strip_prefix('#') else {
        return false;
    };
    (6..=9).contains(&code.chars().count()) && code.chars().take(6).all(|c| c.is_ascii_hexdigit())
}

impl Layout<'_> {
    pub(super) fn sample_heading(&self, group: &[Word]) -> bool {
        group.len() == 2
            && group[0].text.chars().count() <= 3
            && group[0].text.chars().any(|c| !c.is_alphabetic())
            && group[0].y < self.screen_height / 8
            && self.sample_text(&group[1])
    }

    pub(super) fn structured_label(&self, title: &Word, row: &[&Word]) -> bool {
        self.site_title(title)
            || self.sample_text(title)
            || self.measurements(title, row)
            || self.destination(title, row)
            || self.player_title(title)
    }

    // A browser tab, URL bar and navigation must occur in that order.
    // Restrict the decision to the leading site label on either strip.
    fn site_title(&self, w: &Word) -> bool {
        if w.x > self.width / 5 || w.y > self.screen_height / 3 {
            return false;
        }
        let h = height(w);
        self.words.iter().any(|url| {
            if !url.text.contains('.')
                || !url.text.contains('/')
                || url.y > self.screen_height / 4
                || url.y.abs_diff(w.y) > 7 * h
            {
                return false;
            }
            let top = w.bottom <= url.y;
            if !top && w.y < url.bottom {
                return false;
            }
            let links = self
                .words
                .iter()
                .filter(|p| {
                    p.y >= url.bottom
                        && p.y - url.y < 7 * h
                        && p.x > w.right
                        && (top || same_line(w, p))
                        && navigation(p)
                })
                .take(2)
                .count();
            links == 2
                && self.words.iter().any(|p| {
                    p.x.abs_diff(w.x) < 2 * h
                        && p.y.abs_diff(w.y) < 14 * h
                        && (if top {
                            p.y >= url.bottom
                        } else {
                            p.bottom <= url.y
                        })
                        && (key(&p.text) == key(&w.text)
                            || top
                                && self.words.iter().any(|q| {
                                    same_line(w, q)
                                        && q.x > w.right
                                        && q.x - w.right < 5 * h
                                        && q.text.chars().count() <= 2
                                }))
                })
        })
    }

    // Font previews show the same multiword sample in several rows with
    // different widths. This protects ordinary lists with repeated labels.
    fn sample_text(&self, w: &Word) -> bool {
        let h = height(w);
        let top = w.y < self.screen_height / 8 && w.x < self.width / 4;
        let preview = self.words.iter().any(|p| {
            p.y < self.screen_height / 3
                && matches!(
                    key(&p.text).as_str(),
                    "preview" | "перегляд" | "px" | "font" | "шрифти"
                )
        });
        if !preview {
            return false;
        }
        self.cells.iter().any(|r| {
            if r.len() < 4 || r[0].x < self.width / 3 || (!top && !same_line(&r[0], w)) {
                return false;
            }
            let mut widths = Vec::new();
            for other in self.cells.iter().filter(|s| {
                s.len() >= 4
                    && s[0].x > self.width / 3
                    && s[0].y.abs_diff(r[0].y) < 30 * h
                    && s.len() == r.len()
                    && s.last().unwrap().text == r.last().unwrap().text
                    && (s[1].text == r[1].text
                        || s.iter()
                            .zip(r)
                            .take(4)
                            .all(|(a, b)| a.text.chars().count() == b.text.chars().count()))
            }) {
                widths.push(other.last().unwrap().right.saturating_sub(other[0].x));
            }
            widths.sort_unstable();
            widths.len() >= 3
                && widths.last().unwrap() - widths[0] >= h
                && (top || w.x <= r[0].x + h)
        })
    }

    // Look for a row of labels with a corresponding row of short values.
    // No single unit or number is enough to establish a group of cards.
    fn measurements(&self, w: &Word, row: &[&Word]) -> bool {
        let h = height(w);
        let mut labels: Vec<_> = row
            .iter()
            .filter(|p| p.text.chars().count() >= 3 && !number(p))
            .map(|p| p.x)
            .collect();
        labels.sort_unstable();
        labels.dedup_by(|a, b| a.abs_diff(*b) < 5 * h);
        if labels.len() < 3 {
            return false;
        }
        let lower: Vec<_> = self
            .words
            .iter()
            .copied()
            .filter(|p| p.y >= w.bottom.saturating_sub(h / 3) && p.y > w.y && p.y - w.y < 6 * h)
            .collect();
        if lower.iter().any(|p| p.x.abs_diff(w.x) <= h && swatch(p))
            && lower.iter().filter(|p| swatch(p)).count() >= 3
        {
            return true;
        }
        let unit = |p: &Word| {
            p.text.contains('°')
                || matches!(
                    key(&p.text).as_str(),
                    "ml" | "мл"
                        | "h"
                        | "год"
                        | "km/h"
                        | "км/год"
                        | "hpa"
                        | "km"
                        | "км"
                        | "mph"
                        | "m/s"
                        | "м/с"
                )
        };
        if !lower
            .iter()
            .any(|p| p.x.abs_diff(w.x) <= 9 * h && number(p))
        {
            return false;
        }
        let values = lower
            .iter()
            .filter(|p| number(p) && p.text.chars().count() <= 6)
            .count();
        let units = lower.iter().filter(|p| unit(p)).count();
        let local = lower.iter().any(|p| p.x.abs_diff(w.x) < 8 * h && unit(p));
        values >= 3
            && (units >= 2 && local
                || labels.len() >= 4
                    && values >= labels.len() * 2
                    && self
                        .cells
                        .iter()
                        .any(|r| r.iter().any(|p| p.y > w.y && p.y - w.y < 6 * h && unit(p))))
    }

    fn destination(&self, w: &Word, row: &[&Word]) -> bool {
        let h = height(w);
        let above = |p: &Word| p.bottom < w.y && w.y - p.y <= 30 * h;
        if self.times.len() >= 3
            && self.times.iter().any(|p| same_line(w, p))
            && self.words.iter().any(|p| {
                above(p)
                    && p.x.abs_diff(w.x) < 2 * h
                    && matches!(
                        key(&p.text).as_str(),
                        "destination" | "arrival" | "напрямок" | "призначення"
                    )
            })
        {
            return true;
        }
        if !row.iter().any(|p| p.x > w.right && number(p)) {
            return false;
        }
        // The bilingual reader may read the unit m as a similar Cyrillic glyph.
        // A repeated, short numeric suffix alone is insufficient for those cases.
        self.cells
            .iter()
            .filter_map(|r| r.first().map(|p| (r, p)))
            .filter(|(r, p)| p.y.abs_diff(w.y) < 24 * h && distance(r))
            .filter(|(_, p)| {
                self.words
                    .iter()
                    .any(|q| q.x.abs_diff(w.x) < h && same_line(q, p))
            })
            .take(3)
            .count()
            == 3
            && self
                .cells
                .iter()
                .any(|r| r.first().is_some_and(|p| same_line(w, p)) && distance(r))
    }

    // A heading over the elapsed and total times beside a queue of tracks.
    fn player_title(&self, w: &Word) -> bool {
        let h = height(w);
        w.x < self.width / 3
            && self
                .times
                .iter()
                .filter(|p| p.y > w.y && p.y - w.y < 4 * h && p.x < self.width / 2)
                .count()
                >= 2
            && self.times.iter().filter(|p| p.x > self.width / 2).count() >= 3
            && self.words.iter().any(|p| {
                p.x > self.width / 2
                    && p.y < w.y
                    && matches!(
                        key(&p.text).as_str(),
                        "queue" | "playlist" | "черга" | "список"
                    )
            })
    }
}
