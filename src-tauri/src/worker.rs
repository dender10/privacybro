use crate::pipe::Worker;
use crate::rules::{detect_with, Detection, Word};
use serde::{Deserialize, Serialize};
#[cfg(test)]
use std::{path::Path, process::Command};

#[derive(Deserialize)]
struct Reply {
    lines: Vec<Vec<Word>>,
    #[serde(default)]
    edges: Vec<[u32; 8]>,
    #[serde(default)]
    profile_rows: Vec<Vec<Word>>,
    first: bool,
    setup_ms: u64,
    scan_ms: u64,
    ner: String,
    ner_setup_ms: u64,
    ner_ms: u64,
}

#[derive(Serialize)]
pub struct Scan {
    pub masks: Vec<Detection>,
    pub first: bool,
    pub setup_ms: u64,
    pub scan_ms: u64,
    pub ner: String,
    pub ner_setup_ms: u64,
    pub ner_ms: u64,
}

#[derive(Default)]
pub struct Scanner(pub(crate) crate::pipe::Slot);

impl Scanner {
    #[cfg(test)]
    pub(crate) fn loaded(&self) -> bool {
        self.0.lock().unwrap().is_some()
    }

    pub(crate) fn preload(&self) {
        Worker::preload(&self.0, "text_people.py");
    }

    pub fn scan(&self, png: Vec<u8>) -> Result<Scan, &'static str> {
        self.scan_profile(png, None)
    }

    pub(crate) fn scan_profile(
        &self,
        mut png: Vec<u8>,
        profile: Option<&crate::rules::profile::Matcher>,
    ) -> Result<Scan, &'static str> {
        if png.len() < 24 || png.len() > 100_000_000 || !png.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err("image");
        }
        let width = u32::from_be_bytes(png[16..20].try_into().unwrap());
        let height = u32::from_be_bytes(png[20..24].try_into().unwrap());
        if width.saturating_mul(height) > 24_000_000 {
            return Err("image");
        }
        let mut slot = self.0.lock().map_err(|_| "worker")?;
        let mut worker = match slot.take() {
            Some(existing) => existing,
            None => Worker::start("text_people.py")?,
        };
        // Two independent flags. No saved values are sent to the worker.
        if let Some(p) = profile {
            png[0] = match (p.profile.general_names, p.needs_retries()) {
                (false, false) => 0x88,
                (true, false) => 0x89,
                (false, true) => 0x8a,
                (true, true) => 0x8b,
            };
        }
        let reply: Reply = worker.request(png, 60)?;
        *slot = Some(worker); // On failure Drop stops the child and the next request restarts it.
        let mut masks = detect_with(&reply.lines, width, height, profile);
        if let Some(matcher) = profile {
            matcher.add_retries(&reply.profile_rows, width, height, &mut masks);
        }
        crate::rules::cover_ink(&mut masks, &reply.edges, width, height);
        Ok(Scan {
            masks,
            first: reply.first,
            setup_ms: reply.setup_ms,
            scan_ms: reply.scan_ms,
            ner: reply.ner,
            ner_setup_ms: reply.ner_setup_ms,
            ner_ms: reply.ner_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // Only the fabricated images rendered by scripts/check_p045.mjs.
    #[test]
    #[ignore = "P045 synthetic confidence probes"]
    fn p045_boxes() {
        let scanner = Scanner::default();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join(".checks/p045");
        for i in 1..=8 {
            let png = std::fs::read(dir.join(format!("{i:02}.png"))).unwrap();
            let scan = scanner.scan(png).unwrap();
            assert_eq!(scan.ner, "model");
            let mut masks = serde_json::to_value(scan.masks).unwrap();
            for mask in masks.as_array_mut().unwrap() {
                mask.as_object_mut().unwrap().remove("value");
            }
            println!("PBBOX {masks}");
        }
    }

    #[test]
    #[ignore = "optional local coordinate review"]
    fn check_regions() {
        let scanner = Scanner::default();
        for (i, path) in
            std::env::split_paths(&std::env::var_os("PB_CHECK_FILES").unwrap()).enumerate()
        {
            let result = scanner.scan(std::fs::read(path).unwrap()).unwrap();
            let boxes = serde_json::to_value(result.masks).unwrap();
            println!("page {i}");
            for m in boxes.as_array().unwrap() {
                let k = m["kind"].as_str().unwrap();
                print!(
                    "{}{},{}-{},{}{} ",
                    &k[..1],
                    m["x"],
                    m["y"],
                    m["right"],
                    m["bottom"],
                    if m["continuation"].is_object() {
                        "*"
                    } else {
                        ""
                    }
                );
            }
            println!();
        }
    }
    #[test]
    #[ignore = "optional local image check, reports counts only"]
    fn local_table_counts() {
        let png = std::fs::read(std::env::var_os("PB_TABLE_IMAGE").unwrap()).unwrap();
        let scan = Scanner::default().scan(png).unwrap();
        let masks = serde_json::to_value(scan.masks).unwrap();
        println!(
            "Wrapped: {}, large: {}",
            masks
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m.get("continuation").is_some())
                .count(),
            masks
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m["right"].as_u64().unwrap() - m["x"].as_u64().unwrap() > 320)
                .count()
        );
        for kind in ["email", "phone"] {
            let matches: Vec<_> = masks
                .as_array()
                .unwrap()
                .iter()
                .filter(|m| m["kind"] == kind)
                .collect();
            println!(
                "{}: {} total, {} grid",
                kind,
                matches.len(),
                matches.iter().filter(|m| m["value"] == "").count()
            );
        }
    }

    #[test]
    #[ignore = "run via scripts/check_samples.py on synthetic fixtures"]
    fn sample_boxes() {
        let scanner = Scanner::default();
        let holdout = std::env::var_os("PB_HOLDOUT").is_some();
        let unseen = std::env::var_os("PB_UNSEEN").is_some();
        let identity = std::env::var_os("PB_IDENTITY").is_some();
        let finale = std::env::var_os("PB_FINALE").is_some();
        let stress = finale || std::env::var_os("PB_STRESS").is_some();
        let challenge = stress || identity || std::env::var_os("PB_CHALLENGE").is_some();
        let complex = challenge || std::env::var_os("PB_COMPLEX").is_some();
        let context = complex || unseen || std::env::var_os("PB_CONTEXT_SET").is_some();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .join(if finale {
                "PrivacyBro-Finale"
            } else if stress {
                "PrivacyBro-Stress"
            } else if identity {
                "PrivacyBro-Identity"
            } else if challenge {
                "PrivacyBro-Challenge"
            } else if complex {
                "PrivacyBro-Complex"
            } else if unseen {
                "PrivacyBro-Unseen"
            } else if context {
                "PrivacyBro-Context"
            } else if holdout {
                "PrivacyBro-Holdout"
            } else {
                "PrivacyBro-Samples"
            });
        let mut files: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "png"))
            .collect();
        files.sort();
        assert_eq!(
            files.len(),
            if context {
                10
            } else if holdout {
                8
            } else {
                7
            }
        );
        for path in files {
            let scan = scanner.scan(std::fs::read(path).unwrap()).unwrap();
            if !holdout && !context {
                assert_eq!(scan.ner, "model");
            }
            let mut masks = serde_json::to_value(scan.masks).unwrap();
            for m in masks.as_array_mut().unwrap() {
                m.as_object_mut().unwrap().remove("value");
            }
            println!("PBBOX {masks}");
        }
    }

    #[test]
    fn banking_screen() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let fixture = Command::new(root.join(".venv/Scripts/python.exe"))
            .current_dir(root.join("worker"))
            .args([
                "-B",
                "-c",
                "import sys,test_ocr;sys.stdout.buffer.write(test_ocr.bank_screen())",
            ])
            .output()
            .unwrap();
        assert!(fixture.status.success());
        let scan = Scanner::default().scan(fixture.stdout).unwrap();
        let masks = serde_json::to_value(scan.masks).unwrap();
        let items = masks.as_array().unwrap();
        assert_eq!(items.len(), 3);
        for (i, kind) in ["card", "iban", "phone"].iter().enumerate() {
            assert_eq!(items[i]["kind"], *kind);
            assert_ne!(items[i]["tier"], "low");
            if i < 2 {
                assert_eq!(items[i]["value"].as_str().unwrap().chars().count(), 9);
                assert!(items[i]["x"].as_u64().unwrap() <= 42);
                assert!(items[i]["right"].as_u64().unwrap() > [315, 538][i]);
            }
        }
    }

    #[test]
    fn bilingual_contact_cards() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let scanner = Scanner::default();
        for (lang, names, phone_end) in [
            ("en", ["Alice Morgan", "Daniel Hart", "Sarah Lewis"], 393),
            (
                "uk",
                ["Олена Коваленко", "Іван Петренко", "Марія Бондар"],
                461,
            ),
        ] {
            let fixture = Command::new(root.join(".venv/Scripts/python.exe"))
                .current_dir(root.join("worker"))
                .args([
                    "-B",
                    "-c",
                    "import sys,test_ocr;sys.stdout.buffer.write(test_ocr.contacts(sys.argv[1]))",
                    lang,
                ])
                .output()
                .unwrap();
            assert!(fixture.status.success());
            let scan = scanner.scan(fixture.stdout).unwrap();
            assert_eq!(scan.ner, "model");
            println!(
                "{lang}: OCR {}ms, name model setup {}ms, inference {}ms",
                scan.scan_ms, scan.ner_setup_ms, scan.ner_ms
            );
            let data = serde_json::to_value(scan.masks).unwrap();
            let items = data.as_array().unwrap();
            assert_eq!(items.len(), 8, "{lang}: unexpected number of masks");
            assert_eq!(items[5]["kind"], "email");
            assert_ne!(items[5]["tier"], "low");
            assert_eq!(items[6]["kind"], "email");
            assert_eq!(items[6]["tier"], "low");
            assert_eq!(items[7]["kind"], "phone");
            assert_eq!(items[7]["tier"], "low");
            assert_eq!(items[4]["kind"], "name");
            assert_eq!(items[4]["tier"], "low");
            assert!(items[4]["y"].as_u64().unwrap() > 440);
            for (i, name) in names.iter().enumerate() {
                assert_eq!(items[i]["kind"], "name");
                assert_eq!(items[i]["value"], *name);
                assert_ne!(items[i]["tier"], "low");
            }
            assert_eq!(items[3]["kind"], "phone");
            assert!(items[3]["right"].as_u64().unwrap() >= phone_end);
        }
    }

    #[test]
    fn real_worker_round_trip() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let fixture = Command::new(root.join(".venv/Scripts/python.exe"))
            .current_dir(root.join("worker"))
            .args([
                "-B",
                "-c",
                "import sys,test_ocr;sys.stdout.buffer.write(test_ocr.fixture())",
            ])
            .output()
            .unwrap();
        assert!(fixture.status.success());
        let scanner = Scanner::default();
        assert!(scanner.scan(vec![0]).is_err());
        for first in [true, false] {
            let scan = scanner.scan(fixture.stdout.clone()).unwrap();
            assert_eq!(scan.first, first);
            assert_eq!(scan.masks.len(), 3);
            println!(
                "first={first}, setup={} ms, OCR={} ms",
                scan.setup_ms, scan.scan_ms
            );
        }
    }
}
