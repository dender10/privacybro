//! Optional offline inference. Rust remains the authority for which ranges
//! exist. The child process can only confirm exact low-tier person ranges.
use crate::pipe::Worker;
use crate::rules::text::{detect, TextMatch};
use std::{collections::HashSet, sync::Mutex};

#[derive(Default)]
pub(crate) struct TextScanner(Mutex<Option<Worker>>);

fn confirm(matches: &mut [TextMatch], ranges: HashSet<(usize, usize)>) {
    for m in matches {
        if m.kind == "name" && m.tier == "low" && ranges.contains(&(m.start, m.end)) {
            m.tier = "medium";
        }
    }
}

impl TextScanner {
    fn names(&self, text: &str) -> Result<HashSet<(usize, usize)>, &'static str> {
        let mut slot = self.0.lock().map_err(|_| "worker")?;
        let mut worker = match slot.take() {
            Some(w) => w,
            None => Worker::start("text_people.py")?,
        };
        let names = worker.request(text.as_bytes().to_vec(), 15)?;
        *slot = Some(worker);
        Ok(names)
    }

    // The benchmark checks the fallback flag. Desktop callers always get
    // the complete rule scan, including reviewable names if inference fails.
    pub(crate) fn scan(&self, text: &str) -> (Vec<TextMatch>, bool) {
        self.scan_with(text, || self.names(text))
    }

    fn scan_with(
        &self,
        text: &str,
        infer: impl FnOnce() -> Result<HashSet<(usize, usize)>, &'static str>,
    ) -> (Vec<TextMatch>, bool) {
        let mut matches = detect(text);
        if matches.iter().any(|m| m.kind == "name" && m.tier == "low") {
            match infer() {
                Ok(ranges) => confirm(&mut matches, ranges),
                Err(_) => return (matches, true),
            }
        }
        (matches, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_optional_names_with_exact_utf16_offsets_can_change() {
        let mut hits = [
            TextMatch {
                start: 3,
                end: 15,
                kind: "name",
                tier: "low",
            },
            TextMatch {
                start: 16,
                end: 25,
                kind: "phone",
                tier: "low",
            },
            TextMatch {
                start: 26,
                end: 31,
                kind: "name",
                tier: "high",
            },
            TextMatch {
                start: 32,
                end: 45,
                kind: "name",
                tier: "low",
            },
        ];
        confirm(
            &mut hits,
            HashSet::from([(3, 15), (16, 25), (26, 31), (32, 41), (99, 101)]),
        );
        assert_eq!(hits.map(|h| h.tier), ["medium", "low", "high", "low"]);
    }

    #[test]
    fn model_error_keeps_rules_and_reviewable_names() {
        let text = "Mira Finch, mira@example.org";
        let (hits, failed) = TextScanner::default().scan_with(text, || Err("worker"));
        assert!(failed);
        assert_eq!(
            serde_json::to_value(hits).unwrap(),
            serde_json::to_value(detect(text)).unwrap()
        );
    }

    #[test]
    fn no_model_needed_for_structured_fields() {
        let scanner = TextScanner::default();
        let (hits, failed) = scanner.scan("Phone: +1 415 555 0144");
        assert!(!failed && hits.len() == 1 && scanner.0.lock().unwrap().is_none());
    }
}
