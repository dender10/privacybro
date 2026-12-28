# P041 · 120 new text tests

**65 of 100 documents containing sensitive data still exposed at least one value by default.** Turning on every suggestion reduced that to 25. It also increased extra redactions from 27 to 79. Inspecting the preview is essential.

[Open the full report](RESULTS.md) for scores by category, scenario, language and document. Each numbered link opens the original fictional text. The [answer key](targets.json) and [predictions](predictions.json) use UTF-16 offsets, with the end excluded.

| Result | Default | With all suggestions |
|---|---:|---:|
| Correct category and boundaries | 212/313 | 271/313 |
| Fully hidden | 216/313 | 280/313 |
| Fully hidden under wrong category | 4 | 9 |
| Partly visible | 3 | 11 |
| Entirely visible | 94 | 22 |
| Documents with any exposure | 65/100 | 25/100 |
| Extra predictions outside sensitive spans | 27 | 79 |
| Controls untouched | 162/187 | 114/187 |
| Documents exactly correct | 37/120 | 46/120 |
| Negative documents untouched | 11/20 | 3/20 |

Eight more values are partially covered when all suggestions are selected because the additional matches cover only part of previously visible names. Overall, 64 more values are fully hidden. The 124 optional predictions include 59 exact matches, five identity numbers labelled as phones, eight partial matches and 52 extras.

## Cases to try in the editor

1. [033 · Passport transliteration](033.txt) contains two passport references in different scripts. Neither received a suggestion. [094 · Dispatch at a permit desk](094.txt) separates the value from the question by a speaker change.
2. [016 · Community garden](016.txt) leaves the beginning of an email visible before an apostrophe. [030 · Queue confirmation](030.txt) masks only part of a three-word Ukrainian name.
3. [062 · Import failure](062.txt) treats both an ordinary record ID and a tax ID as phone numbers. [108 · Book catalogue](108.txt) marks an ISBN as a phone.
4. [074 · Forwarded mail](074.txt) masks the surname and leaves the given name. [092 · Shift schedule](092.txt) leaves all three name occurrences visible. For contrast, [049 · Payroll](049.txt) includes names, IBANs, tax IDs and hours in a table.

Names account for 85 of the 97 default exposures. Even after all suggestions, 26 names, six passport occurrences and one email remain partly or entirely visible. Four tax IDs are fully hidden under the wrong category by default. All five missed identity numbers are available as optional phone suggestions.

## How the test works

Codex GPT-6 wrote 120 distinct fictional documents and labelled them before scanning with the unchanged P040 rules. No P039 or P040 document was reused. Files 001–100 contain sensitive information. Files 101–120 contain only controls. There are 49 English, 45 Ukrainian and 26 mixed-language documents. The examples include emoji, combining marks, nonbreaking spaces, quoted fields and different line endings. Do not use any of the fabricated contact or payment details for real transactions.

The key covers the eight current categories. It counts each occurrence of a person's printed name, including a standalone name field, and each full identifier separately. Addresses and isolated last-four hints are outside scope. Operational references, dates, amounts and titles should remain visible. The files and key are fingerprinted in Frozen.json. The labels have no independent human review. These deliberately difficult cases are a regression baseline, not a population sample.

From the prepared Windows checkout run `./scripts/benchmark_text.ps1 -P041` to compile the scanner and score the set. Run `node scripts/check_p041.mjs --verify` to compare with the recorded P040 predictions. The first run and repeat agreed. A separate Python comparison confirmed the coverage and error totals by comparing sets of character positions.

Run `node scripts/test.mjs --text-exports --p041` to check the built editor in Edge. The test supplies real Rust predictions through intercepted native commands. It checks what the selected predictions should produce, independently of how well those predictions match the answer key. All 120 default previews and 103 intercepted copies matched. Copy was disabled in 17 cases with no selected matches, including six documents containing sensitive information. No system clipboard or native paste dialog was exercised. Direct TypeScript replacement checks passed for 240 outputs across both modes.

