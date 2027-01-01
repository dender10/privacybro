//! Screenshot adapter. A joined OCR line and its word positions must stay
//! together. Pasted text already has its own offsets and never needs this step.
use super::{banking, contacts, context, Detection, Word};
use std::ops::Range;

pub(super) struct OcrLine<'a> {
    pub text: String,
    spans: Vec<(usize, usize, &'a Word)>,
}

impl<'a> OcrLine<'a> {
    pub fn from_words(words: &'a [Word]) -> Self {
        // Rust regex returns byte offsets. Remember which bytes belong to each box.
        let mut line = String::new();
        let mut spans = Vec::new();
        for word in words {
            // A missed dot can split a mailbox into two touching OCR
            // tokens. Keep the original word boxes and consume both pieces.
            if !line.is_empty()
                && !context::mailbox_fragment(&words[spans.len() - 1], word)
                && !banking::split_card(&words[spans.len() - 1], word)
            {
                line.push(' ');
            }
            let start = line.len();
            line.push_str(&word.text);
            spans.push((start, line.len(), word));
        }

        Self { text: line, spans }
    }

    pub fn word_range(&self, first: usize, last: usize) -> Range<usize> {
        self.spans[first].0..self.spans[last].1
    }

    pub fn words_in(&self, span: Range<usize>) -> impl Iterator<Item = &Word> {
        self.spans
            .iter()
            .filter(move |(start, end, _)| *start < span.end && *end > span.start)
            .map(|(_, _, word)| *word)
    }

    pub fn bank_mask(&self, bank: banking::Match, width: u32, height: u32) -> Detection {
        let mut d = Detection {
            continuation: None,
            kind: bank.kind,
            tier: bank.tier,
            value: bank.display,
            x: width,
            y: height,
            right: 0,
            bottom: 0,
        };
        for w in self.words_in(bank.span) {
            d.x = d.x.min(w.x.saturating_sub(3));
            d.y = d.y.min(w.y.saturating_sub(2));
            d.right = d.right.max((w.right + 3).min(width));
            d.bottom = d.bottom.max((w.bottom + 3).min(height));
        }
        d
    }

    pub fn contact_mask(&self, contact: &contacts::Contact, width: u32, height: u32) -> Detection {
        let line = &self.text;
        let span = &contact.span;
        let kind = contact.kind;
        // Keep whole words so punctuation and edge pixels are covered.
        let mut d = Detection {
            continuation: None,
            kind,
            tier: contact.tier,
            value: line[span.clone()].to_owned(),
            x: width,
            y: height,
            right: 0,
            bottom: 0,
        };
        for word in self.words_in(span.clone()) {
            d.x = d.x.min(word.x.saturating_sub(4));
            d.y = d.y.min(word.y.saturating_sub(3));
            // A fused trailing punctuation glyph can borrow part of the last letter.
            let pad = if kind == "email" && line[span.end..].starts_with(" ,") {
                ((word.bottom - word.y) / 3).clamp(4, 8)
            } else {
                4
            };
            d.right = d.right.max(word.right.saturating_add(pad).min(width));
            // A split domain box can stop just above a descender.
            let below = if kind == "email" && word.text.starts_with('@') {
                4
            } else {
                3
            };
            d.bottom = d.bottom.max(word.bottom.saturating_add(below).min(height));
            // An explicit tax label keeps its original high tier.
            if word.conf < 65.0 && d.tier == "high" && kind != "tax" {
                d.tier = "medium";
            }
        }
        // When OCR separates a comma from an underlined identifier, its
        // box can overlap (and take pixels from) the final digit.
        if matches!(kind, "personal" | "phone") && line[span.end..].starts_with(" ,") {
            if let Some(tail) = self.words_in(span.end..span.end + 2).next() {
                let h = tail.bottom.saturating_sub(tail.y);
                if tail.x < d.right.saturating_sub(4) && tail.right.saturating_sub(tail.x) <= h {
                    d.right = d.right.max(tail.right.min(width));
                }
            }
        }
        d
    }
}

pub(super) fn phone_text(line: &str) -> String {
    let mut text = line.to_owned();
    // Correct common OCR substitutions only beside digits in a numeric token.
    let bytes = line.as_bytes();
    for (i, b) in line.bytes().enumerate() {
        if !matches!(b, b'O' | b'o' | b'I' | b'l' | b'|') {
            continue;
        }
        let left = i > 0 && bytes[i - 1].is_ascii_digit();
        let right = bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
        let at_end = bytes.get(i + 1).is_none_or(|c| !c.is_ascii_alphabetic());
        if (left && (right || at_end)) || (right && (i == 0 || !bytes[i - 1].is_ascii_alphabetic()))
        {
            text.replace_range(i..i + 1, if matches!(b, b'O' | b'o') { "0" } else { "1" });
        }
    }
    contacts::exclude_ipv4(&mut text);
    text
}
