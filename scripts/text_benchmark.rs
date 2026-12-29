#![allow(dead_code)]
mod pipe;
mod rules;
mod text_scan;
fn main() {
    let (suite, count, width) = match std::env::args().nth(1).as_deref() {
        Some("--p050") => ("P050", 120, 3),
        Some("--p044") => ("P044", 120, 3),
        Some("--p043") => ("P043", 120, 3),
        Some("--p041") => ("P041", 120, 3),
        Some("--p040") => ("P040", 30, 2),
        _ => ("P039", 30, 2),
    };
    let scanner = text_scan::TextScanner::default();
    let rules_only = std::env::args().any(|arg| arg == "--rules-only");
    for i in 1..=count {
        let file = format!("PrivacyBro-Text-{suite}/{i:0width$}.txt");
        let s = std::fs::read_to_string(file).unwrap();
        let matches = if rules_only {
            rules::text::detect(&s)
        } else {
            let (hits, fallback) = scanner.scan(&s);
            assert!(!fallback, "Model unavailable in benchmark");
            hits
        };
        println!("{}", serde_json::to_string(&matches).unwrap());
    }
}
