//! Optional offline inference. Rust remains the authority for which ranges
//! exist. The child process can only confirm exact low-tier person ranges.
use crate::pipe::Worker;
use crate::rules::text::{detect, TextMatch};
use std::collections::HashSet;

#[derive(Default)]
pub(crate) struct TextScanner(pub(crate) crate::pipe::Slot);

fn confirm(matches: &mut [TextMatch], ranges: HashSet<(usize, usize)>) {
    for m in matches {
        if m.kind == "name" && m.tier == "low" && ranges.contains(&(m.start, m.end)) {
            m.tier = "medium";
        }
    }
}

impl TextScanner {
    #[cfg(test)]
    pub(crate) fn loaded(&self) -> bool {
        self.0.lock().unwrap().is_some()
    }

    fn names(
        &self,
        text: &str,
        matches: &[TextMatch],
    ) -> Result<HashSet<(usize, usize)>, &'static str> {
        let mut slot = self.0.lock().map_err(|_| "worker")?;
        let mut worker = match slot.take() {
            Some(w) => w,
            None => Worker::start("text_people.py")?,
        };
        // Keep short requests on the original UTF-8 protocol. Long documents
        // carry a NUL-prefixed table of possible UTF-16 ranges. The editor
        // rejects embedded NULs. No text or positions persist between calls.
        let mut request = Vec::new();
        if text.len() > 512 {
            request.push(0);
            let optional = matches
                .iter()
                .filter(|m| m.kind == "name" && m.tier == "low");
            request.extend_from_slice(&(optional.clone().count() as u32).to_le_bytes());
            for m in optional {
                request.extend_from_slice(&(m.start as u32).to_le_bytes());
                request.extend_from_slice(&(m.end as u32).to_le_bytes());
            }
        }
        request.extend_from_slice(text.as_bytes());
        let names = worker.request(request, 15)?;
        *slot = Some(worker);
        Ok(names)
    }

    // The benchmark checks the fallback flag. Desktop callers always get
    // the complete rule scan, including reviewable names if inference fails.
    pub(crate) fn scan(&self, text: &str) -> (Vec<TextMatch>, bool) {
        self.scan_with(text, |hits| self.names(text, hits))
    }

    pub(crate) fn scan_profile(
        &self,
        text: &str,
        profile: &crate::rules::profile::Matcher,
    ) -> Vec<TextMatch> {
        let mut hits = if profile.profile.general_names {
            self.scan(text).0
        } else {
            crate::rules::text::detect_with(text, false)
        };
        profile.add_text(text, &mut hits);
        hits
    }

    fn scan_with(
        &self,
        text: &str,
        infer: impl FnOnce(&[TextMatch]) -> Result<HashSet<(usize, usize)>, &'static str>,
    ) -> (Vec<TextMatch>, bool) {
        let mut matches = detect(text);
        if matches.iter().any(|m| m.kind == "name" && m.tier == "low") {
            match infer(&matches) {
                Ok(ranges) => {
                    confirm(&mut matches, ranges);
                    crate::rules::text::review_names(text, &mut matches);
                }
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
    fn captions_wait_for_confirmation_and_leave_utf16_positions_intact() {
        let text = "🎧 Choose “Velvet Lantern” from the menu.\r\nMira Finch";
        let scanner = TextScanner::default();
        let rules = detect(text);
        let caption = rules
            .iter()
            .find(|m| m.kind == "name" && m.start < 20)
            .unwrap();
        assert_eq!(caption.tier, "low");
        let range = (caption.start, caption.end);
        let (filtered, failed) = scanner.scan_with(text, |_| Ok(HashSet::new()));
        assert!(!failed);
        assert_eq!(filtered.len(), 1);
        assert_eq!(
            filtered[0].start,
            text.find("Mira")
                .map(|i| text[..i].encode_utf16().count())
                .unwrap()
        );
        let (confirmed, _) = scanner.scan_with(text, |_| Ok(HashSet::from([range])));
        assert!(confirmed
            .iter()
            .any(|m| (m.start, m.end) == range && m.tier == "medium"));
        let (fallback, failed) = scanner.scan_with(text, |_| Err("worker"));
        assert!(failed);
        assert_eq!(fallback.len(), rules.len());
    }

    #[test]
    fn keep_unfamiliar_name_beside_contact_even_without_confirmation() {
        let scanner = TextScanner::default();
        let (hits, failed) = scanner.scan_with("Mira Finch 3125550155", |_| Ok(HashSet::new()));
        assert!(!failed);
        assert!(hits
            .iter()
            .any(|h| h.kind == "name" && h.start == 0 && h.end == 10));
    }

    #[test]
    fn model_error_keeps_rules_and_reviewable_names() {
        let text = "Mira Finch, mira@example.org";
        let (hits, failed) = TextScanner::default().scan_with(text, |_| Err("worker"));
        assert!(failed);
        assert_eq!(
            serde_json::to_value(hits).unwrap(),
            serde_json::to_value(detect(text)).unwrap()
        );
    }

    #[test]
    fn long_request_preserves_candidate_offsets_after_emoji() {
        let prefix = format!("🎨 {}Please contact ", "the note is ready. ".repeat(140));
        let start = prefix.encode_utf16().count();
        let text = format!("{prefix}Maria Lopez. {}", "this is a note. ".repeat(120));
        let candidate = TextMatch {
            kind: "name",
            tier: "low",
            start,
            end: start + 11,
        };
        let names = TextScanner::default().names(&text, &[candidate]).unwrap();
        assert!(names.contains(&(start, start + 11)));
    }

    #[test]
    fn no_model_needed_for_structured_fields() {
        let scanner = TextScanner::default();
        let (hits, failed) = scanner.scan("Phone: +1 415 555 0144");
        assert!(!failed && hits.len() == 1 && scanner.0.lock().unwrap().is_none());
    }
}
