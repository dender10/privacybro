//! Infer a short caption's job from other rows. A PER score measures the
//! spelling in a text fragment, which may contain only one isolated word.
use super::{height, number, same_line, Layout, Word};
use crate::rules::names::{key, label};

fn tiny(w: &Word) -> bool {
    w.text.chars().count() <= 2
}

fn menu_word(w: &Word) -> bool {
    matches!(
        key(&w.text).as_str(),
        "file"
            | "edit"
            | "view"
            | "tools"
            | "help"
            | "файл"
            | "редагування"
            | "вигляд"
            | "інструменти"
            | "довідка"
    )
}

fn measure(w: &Word) -> bool {
    let s = w
        .text
        .trim_start_matches(|c: char| c.is_numeric() || "., ".contains(c));
    matches!(
        s.to_lowercase().as_str(),
        "ml" | "мл" | "g" | "г" | "kg" | "кг" | "oz" | "lb" | "l" | "л"
    )
}

fn rating(row: &[Word]) -> bool {
    row.windows(2).any(|ab| {
        let n = &ab[1].text;
        n.starts_with('(') && number(&ab[1]) && number(&ab[0]) && ab[0].text.contains(['.', ','])
    })
}

impl Layout<'_> {
    // This is called only after the name pass has checked for direct
    // identity evidence. Multiword names require stronger contrary evidence.
    pub(in crate::rules) fn caption(&self, cell: &[Word], i: usize, end: usize) -> bool {
        let w = &cell[i];
        let h = height(w);
        let group = &cell[i..end];
        let icon = group.len() == 2 && tiny(w) && group[1].x >= w.x + h;
        let title = if icon { &group[1] } else { w };
        let single = group.len() == 1 || icon;
        let x = title.x;
        let y = title.y;
        let aligned = |p: &Word| p.x.abs_diff(x) <= h;
        let above = |p: &Word| p.bottom < y && y - p.bottom < 26 * h;

        if group.iter().any(|p| p.column.is_some())
            || self.words.iter().any(|p| {
                (p.text.contains('@')
                    && p.text.chars().any(char::is_alphanumeric)
                    && (same_line(title, p) || (aligned(p) && p.y > y && p.y - y < 4 * h)))
                    || (aligned(p)
                        && above(p)
                        && (label(&key(&p.text))
                            || matches!(
                                key(&p.text).as_str(),
                                "people"
                                    | "members"
                                    | "contacts"
                                    | "employees"
                                    | "users"
                                    | "player"
                                    | "staff"
                                    | "гравець"
                                    | "учасники"
                                    | "контакти"
                                    | "працівники"
                            )))
            })
        {
            return false;
        }

        if self.catalog(title) || self.sample_heading(group) {
            return true;
        }
        // A compact tab with an icon, other tabs and an address bar below.
        if icon
            && y < self.screen_height / 8
            && x < self.width / 4
            && crate::rules::web::address_below(title, self.cells)
        {
            return true;
        }
        // A compact action under both the product rating and price, above
        // a column of specifications. OCR often reads the cart as letters.
        if group.len() == 2
            && w.text.chars().count() <= 3
            && w.text
                .chars()
                .filter(|c| c.is_alphabetic())
                .all(char::is_uppercase)
            && self
                .words
                .iter()
                .any(|p| aligned(p) && above(p) && y - p.y < 5 * h && number(p))
            && self.cells.iter().any(|r| {
                r.first()
                    .is_some_and(|p| aligned(p) && above(p) && y - p.y < 10 * h)
                    && (rating(r) || r.iter().filter(|p| number(p)).count() >= 2)
            })
            && self
                .words
                .iter()
                .filter(|p| aligned(p) && p.y > y && p.y - y <= 18 * h)
                .count()
                >= 3
        {
            return true;
        }
        if !single {
            return false;
        }

        let row: Vec<_> = self
            .words
            .iter()
            .copied()
            .filter(|p| same_line(title, p))
            .collect();
        self.structured_label(title, &row)
            || self.controls(title, cell, i, &row)
            || self.numeric_table(title, &row)
            || self.tile_grid(title)
            || self.publication(cell, i)
            || self.topic(title, cell, end, &row)
    }

    fn catalog(&self, title: &Word) -> bool {
        let h = height(title);
        let y = title.y;
        let aligned = |p: &Word| p.x.abs_diff(title.x) <= h;
        // Catalog and menu titles sit immediately above quantities or review
        // totals. Require a second item with matching metadata.
        let below = |p: &Word| {
            p.x.abs_diff(title.x) <= h + h / 2
                && p.y >= y
                && p.y + h / 3 >= title.bottom
                && p.y - y <= 5 * h
        };
        // Telephone country and area codes can mimic review counts.
        // Require a decimal rating or a short digit run with a dropped point.
        let review = |pair: &[Word]| {
            pair[0]
                .text
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | ','))
                && number(&pair[0])
                && pair[1].text.starts_with('(')
                && number(&pair[1])
                && (pair[0].text.contains(['.', ',']) || pair[0].text.len() == 2)
                && pair[0].text.chars().count() <= 4
                && pair[1].x.saturating_sub(pair[0].right) < h * 2
        };
        if self
            .cells
            .iter()
            .any(|r| r.windows(2).any(|pair| below(&pair[0]) && review(pair)))
            && self
                .cells
                .iter()
                .flat_map(|r| r.windows(2))
                .filter(|pair| review(pair))
                .take(3)
                .count()
                == 3
        {
            return true;
        }
        // OCR often joins a weight with its unit, or drops the unit.
        // Check for repeated aligned quantities and a separate price column.
        let quantity = |p: &Word| {
            number(p) && p.text.chars().count() <= 5 && !p.text.contains([':', '/', '%'])
        };
        if !self
            .words
            .iter()
            .any(|p| below(p) && quantity(p) && p.y - y <= 3 * h)
            || self
                .words
                .iter()
                .filter(|p| aligned(p) && quantity(p))
                .take(2)
                .count()
                < 2
        {
            return false;
        }
        let portions = self
            .cells
            .iter()
            .filter(|r| {
                r.iter()
                    .enumerate()
                    .any(|(j, p)| measure(p) && (number(p) || j > 0 && number(&r[j - 1])))
            })
            .take(2)
            .count();
        let prices = self
            .words
            .iter()
            .filter(|p| number(p) && p.text.contains(['$', '€', '£', '₴', '¥']))
            .take(3)
            .count();
        portions >= 2 || prices >= 3
    }

    fn controls(&self, title: &Word, cell: &[Word], i: usize, row: &[&Word]) -> bool {
        let (x, y, h) = (title.x, title.y, height(title));
        let aligned = |p: &Word| p.x.abs_diff(x) <= h;
        // A menu bar provides evidence for the row itself and for a panel of
        // sliders or paired controls below it. Never exempt a whole window.
        let menu = self
            .words
            .iter()
            .filter(|p| p.y < self.screen_height / 5 && menu_word(p))
            .take(3)
            .count()
            >= 3;
        if menu
            && y < self.screen_height / 5
            && row.iter().filter(|p| menu_word(p)).count() >= 2
            && menu_word(title)
        {
            return true;
        }
        if menu && x > self.width / 2 && self.panel_control(title) {
            return true;
        }

        // A navigation rail has a separate, repeated icon gutter. A single
        // avatar or a plain list of names does not establish this pattern.
        if x < self.width / 4 && self.rail(title) {
            return true;
        }

        // Byte counts followed by a bullet and a repeated transfer state.
        if i > 0
            && tiny(&cell[i - 1])
            && self
                .cells
                .iter()
                .filter(|r| {
                    r.iter().any(|p| aligned(p) && p.text == title.text)
                        && r.iter().any(|p| {
                            let unit = key(&p.text).replace('м', "m").replace('в', "b");
                            matches!(unit.as_str(), "kb" | "mb" | "gb" | "кб" | "mб" | "гб")
                        })
                })
                .take(2)
                .count()
                == 2
        {
            return true;
        }

        false
    }

    fn numeric_table(&self, title: &Word, row: &[&Word]) -> bool {
        let (x, y, h) = (title.x, title.y, height(title));
        let aligned = |p: &Word| p.x.abs_diff(x) <= h;
        let above = |p: &Word| p.bottom < y && y - p.bottom < 26 * h;
        let numeric = row
            .iter()
            .filter(|p| p.x > title.right && number(p))
            .count();
        // Quantities, points or totals recur in columns next to short item
        // names. Require a domain header to distinguish a people leaderboard.
        if numeric >= 3
            && self.words.iter().any(|p| {
                above(p)
                    && p.x >= x.saturating_sub(3 * h)
                    && matches!(
                        key(&p.text).as_str(),
                        "item"
                            | "product"
                            | "quantity"
                            | "club"
                            | "team"
                            | "товар"
                            | "кількість"
                            | "клуб"
                            | "команда"
                            | "перемоги"
                            | "нічиї"
                            | "won"
                            | "drawn"
                    )
            })
            && self
                .words
                .iter()
                .filter(|p| aligned(p) && p.y.abs_diff(y) < 24 * h)
                .count()
                >= 4
        {
            return true;
        }
        // Repeated pairs of labels and percentage readouts in a dashboard.
        if row
            .iter()
            .filter(|p| number(p) && p.text.contains('%'))
            .count()
            >= 2
            && self
                .words
                .iter()
                .filter(|p| number(p) && p.text.contains('%'))
                .count()
                >= 4
        {
            return true;
        }

        false
    }

    fn topic(&self, title: &Word, cell: &[Word], end: usize, row: &[&Word]) -> bool {
        let (y, h) = (title.y, height(title));
        // Topic tags in front of an explicit update timestamp.
        if row
            .iter()
            .filter(|p| {
                p.x >= self.width / 5 && !number(p) && p.text.starts_with(char::is_uppercase)
            })
            .count()
            >= 3
            && self.cells.iter().any(|r| {
                r.first()
                    .is_some_and(|p| number(p) && p.y > y && p.y - y < 10 * h)
                    && r.iter().any(|p| {
                        matches!(
                            key(&p.text).as_str(),
                            "answers" | "replies" | "відповіді" | "відповідей"
                        )
                    })
            })
            && row.iter().any(|p| {
                p.x > title.right
                    && matches!(
                        key(&p.text).as_str(),
                        "updated" | "modified" | "оновлено" | "змінено"
                    )
            })
            && row.iter().any(|p| number(p))
            && row
                .iter()
                .any(|p| matches!(key(&p.text).as_str(), "ago" | "тому" | "назад"))
        {
            return true;
        }
        // A topical chip echoing an ordinary lowercase word in the page.
        // Preserve names seen only in title case, even if repeated.
        let norm = key(&title.text);
        let ordinary = self.words.iter().any(|p| {
            p.text.starts_with(char::is_lowercase)
                && key(&p.text) == norm
                && p.y.abs_diff(y) > 2 * h
        });
        if ordinary
            && row.iter().filter(|p| p.text.chars().count() >= 3).count() >= 3
            && self.words.iter().any(|p| {
                matches!(
                    key(&p.text).as_str(),
                    "chat" | "чат" | "запитання" | "follow-up"
                )
            })
            && row.iter().any(|p| p.x > title.right + h)
        {
            return true;
        }
        // A large section heading directly below navigation, with multiple
        // rows of evenly aligned event times and smaller captions below.
        cell.get(end)
            .is_some_and(|p| p.text.starts_with(char::is_lowercase))
            && self.times.iter().filter(|p| p.y > y).count() >= 6
            && self
                .times
                .iter()
                .any(|p| p.y > y && self.times.iter().filter(|q| same_line(p, q)).count() >= 3)
            && self.words.iter().any(|p| {
                p.bottom < y
                    && y - p.y < 6 * h
                    && matches!(
                        key(&p.text).as_str(),
                        "categories" | "категорії" | "огляд" | "explore" | "home" | "головна"
                    )
            })
    }

    // A service code in a repeating timetable can have the same suffix as a surname.
    pub(in crate::rules) fn route(&self, cell: &[Word], i: usize) -> bool {
        let w = &cell[i];
        let h = height(w);
        let coded = |row: &[Word]| {
            row.len() == 2
                && row[0].x.abs_diff(w.x) < h
                && row[1].text.len() <= 4
                && row[1].text.parse::<u16>().is_ok()
        };
        i == 0
            && coded(cell)
            && self.times.len() >= 4
            && self.cells.iter().filter(|r| coded(r)).count() >= 3
            && self
                .cells
                .iter()
                .filter(|r| coded(r) && r[0].text == w.text)
                .count()
                >= 2
            && self
                .times
                .iter()
                .filter(|p| p.x > w.right && p.y.abs_diff(w.y) < 2 * h)
                .count()
                >= 2
    }

    fn panel_control(&self, w: &Word) -> bool {
        let h = height(w);
        let nearby = |p: &&Word| p.y.abs_diff(w.y) < 24 * h && p.x > self.width / 2;
        let column = self
            .words
            .iter()
            .copied()
            .filter(nearby)
            .filter(|p| p.x.abs_diff(w.x) <= h)
            .count();
        let values = self
            .words
            .iter()
            .copied()
            .filter(nearby)
            .filter(|p| p.x > w.right + 5 * h && number(p))
            .count();
        if column >= 4 && values >= 2 {
            return true;
        }
        // A dialog has a cancel/apply footer and two columns of options.
        self.words.iter().any(|p| {
            p.y > w.bottom
                && p.y - w.y <= 22 * h
                && p.x > self.width / 2
                && matches!(key(&p.text).as_str(), "cancel" | "скасувати")
        }) && self
            .words
            .iter()
            .copied()
            .filter(nearby)
            .filter(|p| p.x > self.width * 3 / 4)
            .count()
            >= 3
            && self
                .words
                .iter()
                .copied()
                .filter(nearby)
                .filter(|p| p.x < self.width * 2 / 3)
                .count()
                >= 3
    }

    fn rail(&self, w: &Word) -> bool {
        let h = height(w);
        let aligned = |p: &&Word| p.x.abs_diff(w.x) <= h && p.y.abs_diff(w.y) < 24 * h;
        let menu = self
            .words
            .iter()
            .copied()
            .filter(aligned)
            .filter(|p| {
                matches!(
                    key(&p.text).as_str(),
                    "settings"
                        | "history"
                        | "apps"
                        | "system"
                        | "library"
                        | "overview"
                        | "налаштування"
                        | "історія"
                        | "програми"
                        | "система"
                        | "бібліотека"
                        | "огляд"
                        | "ціна"
                        | "рейтинг"
                        | "price"
                        | "rating"
                )
            })
            .count();
        menu >= 2
            && self.words.iter().copied().filter(aligned).count() >= 4
            && self
                .words
                .iter()
                .filter(|p| p.x < w.x && w.x - p.x <= 4 * h && tiny(p))
                .count()
                >= 3
    }

    fn tile_grid(&self, w: &Word) -> bool {
        let h = height(w);
        // Thumbnails with short captions and tiny trailing buttons. Require
        // three matching columns in two rows separated by the artwork.
        let mut columns = Vec::new();
        for p in self
            .words
            .iter()
            .filter(|p| same_line(p, w) && !tiny(p) && !number(p))
        {
            if self
                .words
                .iter()
                .any(|q| same_line(p, q) && tiny(q) && q.x > p.right + 4 * h && q.x - p.x <= 32 * h)
            {
                columns.push(p.x);
            }
        }
        columns.sort_unstable();
        columns.dedup_by(|a, b| a.abs_diff(*b) < 6 * h);
        columns.len() >= 3
            && self.words.iter().any(|p| {
                p.x.abs_diff(w.x) < h
                    && p.y.abs_diff(w.y) > 7 * h
                    && columns.iter().all(|x| {
                        self.words
                            .iter()
                            .any(|q| q.x.abs_diff(*x) < h && same_line(p, q) && !tiny(q))
                    })
            })
    }

    fn publication(&self, cell: &[Word], i: usize) -> bool {
        let w = &cell[i];
        let h = height(w);
        // View counts and age on the same line. A byline is a separate
        // row. A title is two rows above this metadata with a repeated
        // channel in between.
        let count_line = |p: &Word| number(p) && p.text.ends_with(['K', 'k', 'M', 'М', 'К', 'к']);
        if cell[..i].iter().any(count_line)
            && cell[..i].iter().filter(|p| number(p)).count() >= 2
            && w.text.chars().count() <= 5
            && self.words.iter().filter(|p| count_line(p)).take(3).count() >= 3
        {
            return true;
        }
        if !cell
            .get(i + 1)
            .is_some_and(|p| p.text.starts_with(char::is_lowercase))
        {
            return false;
        }
        let below = |p: &&Word| p.x.abs_diff(w.x) < h && p.y > w.bottom && p.y - w.y <= 5 * h;
        self.words.iter().copied().filter(below).any(|p| {
            count_line(p)
                && self.words.iter().copied().filter(below).any(|q| {
                    q.y < p.y
                        && self
                            .words
                            .iter()
                            .filter(|v| v.x.abs_diff(q.x) < h && v.text == q.text)
                            .take(3)
                            .count()
                            == 3
                })
        })
    }
}
