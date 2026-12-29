#![allow(dead_code)]
mod pipe;
mod rules;
mod worker;
fn main() {
    let scanner = worker::Scanner::default();
    let mut paths = Vec::new();
    if std::env::args().nth(1).as_deref() == Some("--p048") {
        // Fixed synthetic suites only. No user paths or OCR text in the output.
        for (folder, count) in [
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
            let mut files: Vec<_> = std::fs::read_dir(folder)
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|ext| ext == "png"))
                .collect();
            files.sort();
            assert_eq!(files.len(), count);
            paths.extend(files);
        }
    } else {
        paths.extend(
            (1..=30).map(|i| std::path::PathBuf::from(format!("PrivacyBro-Scenes/{i:02}.png"))),
        );
    }
    for path in paths {
        let png = std::fs::read(path).unwrap();
        let scan = scanner.scan(png).unwrap();
        assert_eq!(scan.ner, "model");
        let mut masks = serde_json::to_value(scan.masks).unwrap();
        for mask in masks.as_array_mut().unwrap() {
            mask.as_object_mut().unwrap().remove("value");
        }
        println!("{masks}");
    }
}
