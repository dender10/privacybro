#![allow(dead_code)]
mod engines;
mod pipe;
mod rules;
mod text_scan;
mod worker;
use serde_json::json;
use std::{cell::Cell, fs, time::Instant};

thread_local! {
    static RULES: Cell<f64> = const { Cell::new(0.) };
    static MODEL: Cell<f64> = const { Cell::new(0.) };
}
fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.
}
// In a paired run each document goes through the shared slot and through
// independent text and image slots. Reverse the order on alternate documents.
fn measure(paired: bool, index: usize, cold: bool, timed: impl Fn(bool, bool)) {
    if paired {
        timed(cold, index % 2 == 0);
        timed(cold, index % 2 != 0);
    } else {
        timed(cold, false);
    }
}
fn main() {
    let paired = std::env::args().any(|arg| arg == "--paired");
    let separate_text = text_scan::TextScanner::default();
    let separate_image = worker::Scanner::default();
    let workers = engines::Workers::default();
    let texts = &workers.text;
    if std::env::args().nth(1).as_deref() == Some("--lengths") {
        for sample in ["P039/01", "P041/001"] {
            let seed = fs::read_to_string(format!("PrivacyBro-Text-{sample}.txt")).unwrap();
            for length in [1000, 5000, 10000] {
                let chunk = format!("{seed}\n");
                let s = chunk.repeat(length / chunk.chars().count() + 1);
                for trial in 0..=10 {
                    MODEL.set(0.);
                    let t = Instant::now();
                    let (_, fallback) = texts.scan(&s);
                    let total = ms(t);
                    assert!(!fallback);
                    if trial > 0 {
                        println!(
                            "{}",
                            json!({"seed":sample,"chars":s.chars().count(),"ms":total,
                            "rules":RULES.get(),"model_request":MODEL.get()})
                        );
                    }
                }
            }
        }
        return;
    }
    let screens = &workers.image;
    let expected: serde_json::Value =
        serde_json::from_slice(&fs::read("PrivacyBro-Text-P050/predictions-p051.json").unwrap())
            .unwrap();
    let mut index = 0;
    let mut warmed = false;
    for (suite, count, width) in [
        ("P039", 30, 2),
        ("P040", 30, 2),
        ("P041", 120, 3),
        ("P043", 120, 3),
        ("P044", 120, 3),
        ("P050", 120, 3),
    ] {
        for i in 1..=count {
            let file = format!("{i:0width$}.txt");
            let s = fs::read_to_string(format!("PrivacyBro-Text-{suite}/{file}")).unwrap();
            let id = format!("{suite}/{file}");
            let timed = |cold: bool, separate: bool| {
                let scanner = if separate { &separate_text } else { texts };
                MODEL.set(0.);
                let t = Instant::now();
                let (hits, fallback) = scanner.scan(&s);
                let total = ms(t);
                assert!(!fallback);
                assert!(
                    expected[index]["suite"] == suite
                        && expected[index]["file"] == file
                        && expected[index]["hits"] == serde_json::to_value(hits).unwrap()
                );
                println!(
                    "{}",
                    json!({"id":id,"separate":separate,"cold":cold,"chars":s.chars().count(),"ms":total,"rules":RULES.get(),"model_request":MODEL.get()})
                );
            };
            if index == 0
                || (!warmed
                    && rules::text::detect(&s)
                        .iter()
                        .any(|m| m.kind == "name" && m.tier == "low"))
            {
                measure(paired, index, true, timed);
                warmed = MODEL.get() > 0.;
            }
            measure(paired, index, false, timed);
            index += 1;
        }
    }
    assert_eq!(index, 540);
    let masks = std::env::args().any(|s| s == "--masks");
    let mut count = 0;
    for (folder, n) in [
        ("PrivacyBro-Frontier", 30),
        ("PrivacyBro-Scenes", 30),
        (".checks/p045", 8),
        ("PrivacyBro-Samples", 7),
        ("PrivacyBro-Holdout", 8),
        ("PrivacyBro-Context", 10),
        ("PrivacyBro-Unseen", 10),
        ("PrivacyBro-Complex", 10),
        ("PrivacyBro-Challenge", 10),
        ("PrivacyBro-Identity", 10),
        ("PrivacyBro-Stress", 10),
        ("PrivacyBro-Finale", 10),
    ] {
        let mut files: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "png"))
            .collect();
        files.sort();
        assert_eq!(files.len(), n);
        for path in files {
            let id = format!("{folder}/{}", path.file_name().unwrap().to_str().unwrap());
            let timed = |cold: bool, separate: bool| {
                let scanner = if separate { &separate_image } else { screens };
                let data = fs::read(&path).unwrap();
                let t = Instant::now();
                let scan = scanner.scan(data).unwrap();
                let total = ms(t);
                assert_eq!(scan.ner, "model");
                assert_eq!(cold, scan.first);
                let mut boxes = serde_json::Value::Null;
                if masks {
                    boxes = serde_json::to_value(scan.masks).unwrap();
                    for mask in boxes.as_array_mut().unwrap() {
                        mask.as_object_mut().unwrap().remove("value");
                    }
                }
                println!(
                    "{}",
                    json!({"id":id,"separate":separate,"cold":cold,"ms":total,"rules":RULES.get(),
                    "masks":boxes,"setup":scan.setup_ms,"ocr":scan.scan_ms,"ner_setup":scan.ner_setup_ms,
                    "ner":scan.ner_ms,"prep":scan.prep,"page":scan.page,"extra":scan.extra})
                );
            };
            if count == 0 {
                measure(paired, count, true, timed);
            }
            measure(paired, count, false, timed);
            count += 1;
        }
    }
    assert_eq!(count, 153);
    println!("END");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
}
