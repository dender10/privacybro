# PrivacyBro · seven synthetic screenshots

December 25, 2026 · Development regression check

| Screenshot | Before | After | What changed |
|---|---:|---:|---|
| English mail | 7/8 | 8/8 | Rejoined touching name fragments from separate OCR lines. |
| Ukrainian chat | 4/5 | 5/5 | Covered the contact header and dropped a false name after a greeting. |
| Bilingual roster | 36/36 | 36/36 | All 12 records retained coverage. |
| Dark team chat | 8/9 | 9/9 | Covered the last letter of an address beside a comma. |
| Ukrainian contact | 4/5 | 5/5 | Scaled vertical padding for large letters. |
| Support ticket | 7/9 | 9/9 | Used the aligned label above a name and located its repeat. |
| IP control | 0 alerts | 0 alerts | No contacts expected. |
| **Total** | **66/72** | **72/72** | **91.7% to 100% on these examples** |

By type, names went from 23/28 to 28/28, emails from 21/22 to 22/22 and phones stayed at 22/22. Before the changes there were two untouched names, four partial targets, one unrelated suggestion and two excess boxes on otherwise matched targets. The final run had 72 selected boxes or linked pairs for 72 occurrences, with zero unmatched suggestions.

## Method

The Rust test harness runs the same Scanner as the desktop app, including local OCR, ONNX name scoring and Rust detection. The comparison uses PrivacyBro-Samples/targets.json, the machine-readable answer key from the sample generator. Each repeat is separate. A wrapped value requires coverage on both lines. Only same-category high and medium masks count as selected. The harness emits coordinates and tiers without the matched text.

The key gives text rectangles, including whitespace. Inside each rectangle, the comparison estimates ink as pixels more than 45 levels from its median background in any RGB channel. All such pixels must be covered to count. This checks estimated text coverage, not exact transcription, faint antialiasing or how much neighbouring content is covered. It compares pre-export coordinates. The separate browser editor test checks PNG pixel replacement.

These samples informed the changes. They are regression cases, not an independent accuracy estimate. Keep fresh layouts separate for future evaluation.

## Reproduce

With dependencies installed, run `npm.cmd run build` then `cargo test --manifest-path src-tauri/Cargo.toml --no-run` with your Windows toolchain. On the prepared GNU checkout set the portable compiler folder on PATH and use `cargo +stable-x86_64-pc-windows-gnu`. Pass the resulting test executable path to `.venv\Scripts\python.exe -B scripts/check_samples.py <test-executable>`. Use only the seven synthetic PNGs in the sample directory.

## P020 context classification regression

P020 · 2026-12-26T16:01:27.9228237+02:00 · OpenAI Codex GPT-6 used PowerShell, Rust, Python, Cargo, Edge and WebView2. Changed src-tauri/src/rules/context.rs, rules.rs, rules/banking.rs and rules/names.rs. Added bilingual label precedence and positioning, protections against order/network confusion, damaged IBAN grouping and email boundary handling. Checked earlier examples locally, corrected a sole proprietor tax-label regression and rechecked the affected image. No full answer key for attachments. npm test passed 17 native, 9 Python and editor checks. Separate native fixture scoring gave 72/72 on seven originals and 69/69 on eight newer images (previously 66/69), no unmatched suggestions on either. These are now tuned examples. Kept baseline outputs intact. Built src-tauri/target/holdout/debug/privacybro.exe.

The eight-layout set went from 18/20 to 20/20 emails and from 1/2 to 2/2 IBANs. Names, phones and cards stayed at 28/28, 17/17 and 2/2 respectively. The control now has zero alerts. These figures measure full target ink coverage by category and do not evaluate excess area or OCR spelling.

## P022 spatial context regression

P022 - 2026-12-26T17:52:20.6816044+02:00 - Codex GPT-6 used PowerShell, Rust, Python, Tesseract, OpenCV, Edge and WebView2. Updated worker/ocr.py, worker/test_ocr.py, src-tauri/src/rules.rs, rules/context.rs, rules/names.rs, rules/banking.rs, scripts/check_context.py, documentation and PrivacyBro-Context/After. Added nearby label and column checks, numeric fragment recovery and UI exclusions. npm test including editor checks, 19 Rust tests and 10 Python tests passed. Three optional Rust checks ran separately including five earlier images without a complete key and a table with 14 wraps and zero large regions. Keyed screenshot coverage by category was 72/72, 69/69 and 59/59 across 25 tuned regression images with zero unmatched suggestions. Context improved from 53/59 correct and 12/26 controls clear to 59/59 and 26/26. Verified ten After review images and overlay toggles in Edge. Debug executable rebuilt in src-tauri/target/holdout/debug. These results do not measure unseen accuracy.

## P023 unseen layouts

P023 2026-12-26T18:04:50.8057733+02:00 Codex GPT-6. Generated 10 fabricated English and Ukrainian layouts with scripts/unseen.mjs, reusing the project's Edge rendering and pixel key procedure. Added a test-only folder choice in src-tauri/src/worker.rs and scripts/check_context.py (--unseen). No detector changes. PowerShell, Node, Edge, Python and Rust. 19 native tests passed, 3 optional tests skipped in standard run. Ran sample_boxes separately on the frozen set. Verified all 10 review images and overlay controls in Edge. First pass 41/51 fully covered by correct category, 47/51 by any selected mask, 13/30 controls clear. 28 unmatched selected suggestions, including wrong categories. See PrivacyBro-Unseen/RESULTS.md, Audit.csv, ANSWER-KEY.md, targets.json and Review.html. Synthetic stress cases with deliberately ambiguous IDs, no estimate of real-world frequency.

## P024 numeric context and masking

P024 2026-12-26T18:18:35.9200749+02:00 Codex GPT-6 used PowerShell, Rust, Python, Tesseract, OpenCV, Node, Edge and WebView2. Updated src-tauri/src/rules.rs, rules/context.rs, rules/names.rs, worker/ocr.py, worker/test_ocr.py, scripts/check_context.py and PrivacyBro-Unseen/After. Context uses adjacent labels and aligned identifier columns. Weak form borders no longer qualify as a table on a single wide heading. Targeted original-luminance OCR retries damaged card groups. Vertical bar checks distinguish barcode captions from phones. Added numeric role and barcode tests. No model training. Rebuilt debug app in src-tauri/target/holdout/debug. npm test passed (11 Python, editor and 20 standard Rust tests). Ran three optional native checks separately. Across four tuned synthetic suites, 72/72, 69/69, 59/59 and 51/51 targets were fully covered by matching default categories. No unmatched suggestions. Newest set improved from 41 to 51 correct and 13 to 30 clear controls. Prior context controls 26/26. Spreadsheet check 14 wrapped, zero large. Five local images processed without a full key. Edge verified all ten updated review pages and controls. Results are regression evidence only. Ambiguous labels and OCR errors can still cause misses and excess coverage.

## P025 complex layout evaluation

P025 2026-12-26T18:30:35.7381028+02:00 Codex GPT-6. Rendered ten new complex fictional English and Ukrainian interfaces in Edge with scripts/complex.mjs based on scripts/unseen.mjs. Corrected layout overflow before scanning. Test-only suite selection in src-tauri/src/worker.rs and scripts/check_context.py (--complex). Frozen targets SHA-256 125062a39734720d4f8c8bdcffb8d7a3bf4a41c9bb9482e6adca9425a2dafc37. No detector changes. PowerShell, Node, Edge, Rust, Python, OCR and NER. 20 standard native tests passed, 3 optional skipped in standard run. Ran sample_boxes separately. 70/83 fully correct, 74/83 fully masked under any category, 17/45 controls clear, 40 unmatched selected suggestions. Verified 10 review images and toggles in Edge and inspected mask coordinates. See PrivacyBro-Complex/Review.html, RESULTS.md, Audit.csv, targets.json, ANSWER-KEY.md and ten PNGs. Synthetic stress test only.

## P026 layout analysis and wrapped fields

P026 2026-12-26T18:45:00.5244898+02:00 Codex GPT-6. Used PowerShell, Rust, Python, OpenCV, Tesseract, Node, Edge and WebView2. Changed worker/ocr.py, worker/test_ocr.py, src-tauri/src/rules.rs, rules/context.rs, rules/names.rs and scripts/check_context.py. Added grid continuity checks, page and strip header combination, selective rereading of damaged banking fields, exact display name repeat recovery, cardholder geometry, numeric column cues and wrapped mailbox handling. No training or new dependencies. Built src-tauri/target/holdout/debug/privacybro.exe. npm test passed 21 standard Rust, 12 Python and editor checks. All three optional native checks ran separately. 45 tuned regression images scored 72/72, 69/69, 59/59, 51/51 and 83/83 by category. Zero unmatched suggestions. The three suites with individually labelled controls kept 26/26, 30/30 and 45/45 visible. Spreadsheet check reported 14 wrapped and zero large. Five prior images processed without complete answer keys. Verified ten After review images and toggles in Edge. The known complex suite improved from 70 to 83 fully correct and 17 to 45 clear controls. No unseen accuracy estimate. See PrivacyBro-Complex/After.

On the ten complex layouts, selected mask area outside the browser text rectangles fell from 96,340 to 20,295 pixels (78.9% reduction). The separate NumPy comparison counted the union of selected rectangles including continuations, then removed all sensitive reference rectangles per image. This includes protective padding and is not a count of unrelated words obscured.

## P027 pixel verification

P026 measured whether mask coordinates covered the intended fields. This separate test checks whether the editor actually replaces the selected pixels. Run the following in PowerShell from the prepared project root. Use only the original synthetic PNGs in the five fixture directories.

1. Run `npm.cmd test` and find the test executable path printed after `Running unittests`.
2. Run `node scripts/test.mjs --exports "<test-executable>"` using that path. The test prints suite counts and aggregate pixel totals. It writes no review files.

The native scanner reads each fixture. Its test harness drops the recognized values. Headless Edge opens the same fixture and receives the rectangles and tiers through a simulated desktop call. The test builds a separate pixel map by marking horizontal spans for each high or medium box and its continuation. Overlaps count once. It checks that both preview and decoded Save PNG use opaque RGBA (17, 24, 39, 255) inside this map and preserve the editor input elsewhere. Copy must receive identical PNG bytes. A control with no selected masks should stay unchanged.

The test stops at the desktop command boundary. It does not exercise the Windows clipboard or save dialog. It can pass even when OCR misses a field, so use the answer-key checks above to assess detection.

All 45 synthetic screenshots passed. Preview and decoded PNG matched the expected map at all 38,294,614 pixels. Masks covered 1,157,446 pixels, including 18 selected two-part detections. Eight images had no selected masks. Copy and Save received identical PNG bytes on every image.

## P028 approximate name repeats

Two fabricated contact cards, one English and one Ukrainian, each produced one extra unchecked name at the deliberately misspelled signature. The English WebView2 demo verified that selecting this suggestion masks the signature while the original stays hidden. Unit tests covered insertion, deletion, substitution, two Cyrillic edits, repeated occurrences, column gaps and rejection of a match that would require chaining from a weak suggestion. The seven original synthetic layouts retained 72/72 selected targets with no additional suggestions. The other 38 layouts and P027 pixel sweep were not rerun for this change.

This feature assumes one changed word and at least one matching word. Similar names can refer to different people. These examples test behavior and do not measure accuracy on new screenshots.

## P029 approximate email and phone repeats

On December 27, 2026, the updated scanner processed all five tuned synthetic suites. The P027 command now runs scripts/score_exports.py on the same coordinates it passes to Edge. The scorer reads the existing keys and leaves old reports untouched. Coverage requires every reference ink pixel to fall inside a selected mask of the matching category. A control must have no ink under any selected mask. Unmatched suggestions include unchecked boxes.

| Suite | Images passed | Sensitive occurrences covered | Controls fully visible | Unmatched suggestions |
|---|---:|---:|---:|---:|
| Samples | 7/7 | 72/72 | No individual keys | 0 |
| Holdout | 8/8 | 69/69 | No individual keys | 0 |
| Context | 10/10 | 59/59 | 26/26 | 0 |
| Unseen | 10/10 | 51/51 | 30/30 | 0 |
| Complex | 10/10 | 83/83 | 45/45 | 0 |
| Total | 45/45 | 334/334 | 101/101 | 0 |

All 38,294,614 pixels matched the expected preview and decoded PNG. Selected masks covered 1,157,446 pixels with 18 linked detections. Eight images had no selected masks. Copy and Save received identical bytes in the simulated desktop calls. These totals match P027. Native clipboard and file dialog behavior remain outside this test.

None of these 45 screenshots produced an unchecked suggestion. They establish regression coverage only. Two separate in-memory contact cards exercised the new recovery path. Both English and Ukrainian tests found the original email and phone and a separate unchecked copy of each with a missing domain dot or a misread digit. Rust tests also covered two edits, earlier occurrences, independent valid contacts and rejected candidates. A dry run with no predictions scored zero of 334 sensitive targets.

The suites have informed earlier tuning, including the one named Unseen. These figures cannot estimate accuracy on unfamiliar images or the frequency of false near matches.

## P030 mixed contact challenge

December 27, 2026. Ten fresh fictional English and Ukrainian layouts, scored before any tuning. The P029 detector and OCR code were unchanged. The key was frozen before scanning. See [overview](PrivacyBro-Challenge/Overview.jpg), [interactive review](PrivacyBro-Challenge/Review.html), [results](PrivacyBro-Challenge/RESULTS.md) and [field audit](PrivacyBro-Challenge/Audit.csv).

| Condition | Default full coverage | Including unchecked suggestions |
|---|---:|---:|
| Clearly printed originals | 27/33 | 28/33 |
| Similar but distinct contacts | 18/18 | 18/18 |
| Deliberately damaged copies | 0/21 | 16/21 |
| Small blurred copies | 5/6 | 5/6 |
| All sensitive occurrences | 50/78 (64.1%) | 67/78 (85.9%) |

Seventeen of 70 selected suggestions touched no same-category target. All 17 unchecked suggestions contributed to recovery. Damaged copies accounted for eight recovered emails, six phones and two names. Three partial original masks still exposed some ink. Only 25/38 controls stayed entirely visible. The telemetry-only control had one false phone on a volume ID. No positive screen had full coverage by default. The interpreter and print shop screens had full coverage with every suggestion enabled, but both also lost control text. Check both missed and unnecessary masks.

The deliberately damaged cases are printed strings, not evidence about how often OCR introduces those mistakes. Blurred copies test raster quality separately. The detector did not log recognized strings. The comparison measures reference ink and does not evaluate exact OCR spelling or exported PNGs. These ten layouts are now known test cases.

To repeat with the original PNGs and frozen key, run the test build as in P027, then use `.venv\Scripts\python.exe -B scripts/check_context.py "<test-executable>" --challenge --regression`. The flag writes a separate After directory. The original generator is scripts/challenge.mjs. Regeneration depends on local fonts and Edge and can change the key, so use a separate checkout for it.

## P031 personal IDs and IBANs

Ten new synthetic screens compare [baseline](PrivacyBro-Identity/Review.html) and [updated](PrivacyBro-Identity/After/Review.html) masks. The same digits appear as sensitive personal identifiers and as operational IDs. The last screenshot contains six controls only.

| Category | Baseline | Updated |
|---|---:|---:|
| Passport | 0/9 | 9/9 |
| ID card | 0/9 | 9/9 |
| Tax ID | 9/9 | 9/9 |
| IBAN | 9/9 | 9/9 |
| Order and device IDs left visible | 22/24 | 24/24 |

Unmatched suggestions fell from 22 (two selected) to zero. The IBANs include grouped, compact and two-line examples. The comparison measures same-category selected mask coverage of reference ink. It does not test document validity or prove accuracy on unseen layouts. These cases informed the OCR label corrections.

With the P027 test executable, run `.venv\Scripts\python.exe -B scripts/check_context.py "<test-executable>" --identity --regression` against the supplied key. The generator is `node scripts/challenge.mjs --identity`. Regeneration can change the key depending on font and browser versions. Preserve the original PNGs and key for comparisons.

## P032 mixed contact repairs and 65-screen regression

December 27, 2026. The scanner processed all 65 synthetic screenshots on Windows. A target counts only when the matching category covers all reference ink. Each occurrence counts separately. A control must stay entirely visible. Unmatched suggestions touch no target ink in their own category.

| Suite | Images | Default coverage | With suggestions | Clear controls | Unmatched |
|---|---:|---:|---:|---:|---:|
| Samples | 7 | 72/72 | 72/72 | No individual keys | 0 |
| Holdout | 8 | 69/69 | 69/69 | No individual keys | 0 |
| Context | 10 | 59/59 | 59/59 | 26/26 | 0 |
| Unseen | 10 | 51/51 | 51/51 | 30/30 | 0 |
| Complex | 10 | 83/83 | 83/83 | 45/45 | 0 |
| Challenge | 10 | 57/78 | 78/78 | 38/38 | 0 |
| Identity | 10 | 36/36 | 36/36 | 24/24 | 0 |
| Total | 65 | 427/448 | 448/448 | 163/163 | 0 |

All 55 earlier non-challenge screenshots retained their selected coverage. Overall, 57/65 images passed with the default selection, including ten empty selections. The other eight had deliberately damaged copies. Checking the suggestions on those eight produced full coverage across 65/65 images.

### Mixed challenge before and after

| Measure | P030 | P032 |
|---|---:|---:|
| Full default coverage | 50/78 | 57/78 |
| Full coverage with all suggestions | 67/78 | 78/78 |
| Damaged copies covered with suggestions | 16/21 | 21/21 |
| Labelled controls left visible | 25/38 | 38/38 |
| Unmatched suggestions | 17 | 0 |

The 21 unchecked occurrences comprise five names, eight emails and eight phones. All 33 originals, 18 similar but distinct contacts and six softened copies were selected automatically. In the updated offline viewer, toggle **Include unchecked masks in score** to compare both conditions. In the actual app, review each suggestion individually. A similar value can belong to someone else.

The changes address separated ID labels, UI headings mistaken for names, skipped or mixed-script display names, partial email masks, distorted phone glyphs and small phone text. The two new bounded OCR retries require evidence from other contacts. They can miss text when the supporting contact is absent or unreadable.

### Export checks

The Edge test replayed the coordinate-only native scanner output through the editor. All 49,744,890 default pixels matched the independent expected map, including 1,406,529 masked pixels and 19 selected two-part detections. A second pass compared another 4,822,484 pixels after accepting suggestions on eight images. Preview and decoded Save matched. Copy received identical PNG bytes. Save and Copy were intercepted in memory, so the native Windows clipboard and file dialog were outside this test.

These are known, tuned regression cases. They do not estimate accuracy on unfamiliar screenshots, measure exact OCR transcription or rule out excess coverage outside labelled controls. No input text was logged.

## P033 eight-category stress test

See [first-pass findings](PrivacyBro-Stress/Findings.md), [category results](PrivacyBro-Stress/RESULTS.md) and [interactive review](PrivacyBro-Stress/Review.html). Ten fresh bilingual screenshots contained 134 sensitive occurrences and 45 controls. The unchanged P032 detector covered 99 under the correct category automatically and 118 with all suggestions. Ten fields still had exposed ink with every suggestion enabled. Five of ten screens achieved complete coverage under any category after review. One boarding ID was masked. The original report is a first-pass benchmark only.

Run the current test executable with the supplied frozen fixtures via `.venv\Scripts\python.exe -B scripts/check_context.py "<test-executable>" --stress --regression`. Keep the baseline intact. The generator is `node scripts/challenge.mjs --stress` and should only be run in a separate copy because rendering depends on local fonts and browser versions.

## P034 checkpoint

P034 paused. Codex edited src-tauri/src/rules.rs and rules modules, worker/ocr.py and scripts/check_exports.mjs. The local Rust and Python rerun on 10 synthetic P033 screens covered 108/134 by default and 129/134 with suggestions. All 45 controls stayed clear. Three unmatched suggestions remain. Resume with cases 04, 05, 08 and 09 in PrivacyBro-Stress/After/Review.html, then run all 75.

## P034 completed regression run

[Earlier stress results](PrivacyBro-Stress/RESULTS.md) · [Updated audit](PrivacyBro-Stress/After/RESULTS.md) · [Review the masks](PrivacyBro-Stress/After/Review.html)

| Synthetic suite | Screens | Default | All suggestions | Clear controls | Unmatched |
|---|---:|---:|---:|---:|---:|
| Samples | 7 | 72/72 | 72/72 | None labelled | 0 |
| Holdout | 8 | 69/69 | 69/69 | None labelled | 0 |
| Context | 10 | 59/59 | 59/59 | 26/26 | 0 |
| Unseen | 10 | 51/51 | 51/51 | 30/30 | 0 |
| Complex | 10 | 83/83 | 83/83 | 45/45 | 0 |
| Challenge | 10 | 57/78 | 78/78 | 38/38 | 0 |
| Identity | 10 | 36/36 | 36/36 | 24/24 | 0 |
| Stress | 10 | 112/134 | 134/134 | 45/45 | 0 |
| Total | 75 | 539/582 | 582/582 | 208/208 | 0 |

The earlier 65 screens retained their P032 results. On the ten stress screens, automatic coverage improved from 99 to 112 and coverage including suggestions improved from 118 to 134. All 80 originals, 18 similar contacts or identifiers and 14 blurred copies were covered automatically. All 22 deliberately damaged copies stayed unchecked.

A field passes when masks of the correct category cover every reference ink pixel. Across all suites, 57 of 75 screens passed by default and 75 passed after accepting suggestions. The 43 intentionally damaged copies on 18 screens remain visible unless selected. These are known synthetic cases used during development. The test cannot establish accuracy on new layouts or detect every possible excess mask outside the labelled controls.

Edge compared all 58,181,625 default pixels, including 1,705,483 masked pixels and 23 two-part selections, then 13,259,219 pixels after accepting suggestions on 18 screens. Preview and decoded PNG matched the expected map. Copy received identical PNG bytes. The test intercepted Save and Copy in memory and did not exercise the Windows file dialog or clipboard.

## P035 final layout challenge

P035 2026-12-27T20:20:25.3718765+02:00. First pass on ten new fictional English and Ukrainian layouts. All eight supported categories appear in each. The P034 detector covered 100/135 under the correct category in both modes. Any-category coverage was 103/135 automatically and 107/135 with all suggestions. Clear controls were 31/37 and 30/37. Of 19 unmatched masks, 12 were selected. Only the video editor passed every field and control. Even after review, 28 fields retained exposed pixels, including nine on the skewed fax. These are synthetic coverage checks, with no export test or detector tuning in this milestone.

[Findings](PrivacyBro-Finale/Findings.md) · [Offline viewer](PrivacyBro-Finale/Review.html) · [Detailed results](PrivacyBro-Finale/RESULTS.md). Use the --finale --regression flags with scripts/check_context.py and a compiled test executable for future comparisons so the original report stays intact.

## P036 document recovery and 85-screen regression

[Initial findings](PrivacyBro-Finale/Findings.md) · [Updated scores](PrivacyBro-Finale/After/RESULTS.md) · [Interactive comparison of selection modes](PrivacyBro-Finale/After/Review.html)

| Synthetic suite | Screens | Default | All suggestions | Clear controls | Unmatched |
|---|---:|---:|---:|---:|---:|
| Samples | 7 | 72/72 | 72/72 | None labelled | 0 |
| Holdout | 8 | 69/69 | 69/69 | None labelled | 0 |
| Context | 10 | 59/59 | 59/59 | 26/26 | 0 |
| Unseen | 10 | 51/51 | 51/51 | 30/30 | 0 |
| Complex | 10 | 83/83 | 83/83 | 45/45 | 0 |
| Challenge | 10 | 57/78 | 78/78 | 38/38 | 0 |
| Identity | 10 | 36/36 | 36/36 | 24/24 | 0 |
| Stress | 10 | 112/134 | 134/134 | 45/45 | 0 |
| Finale | 10 | 133/135 | 135/135 | 37/37 | 0 |
| Total | 85 | 672/717 | 717/717 | 245/245 | 0 |

A field passes when the correct category covers every reference ink pixel. All previous suites retained their scores. The final ten improved from 100/135 in both modes. Automatic coverage includes 80 originals, eight similar fields, 22 blurred copies and 23 of 25 damaged copies. Two mixed-script names remain suggestions on the radio transcript and mobile history. The tilted fax improved from 2/12 to 12/12. All 37 controls stayed clear in both modes, up from 31 automatically and 30 with all suggestions.

Across all nine suites, 65/85 screens passed by default and 85/85 after accepting the 45 unchecked suggestions. The Edge editor test compared 65,753,759 pixels including 2,065,674 masked pixels and 27 two-part selections. It repeated the comparison for 14,793,339 pixels on 20 screens with suggestions. Preview and decoded PNG matched the expected map. Copy received identical bytes. Save and Copy were intercepted in memory, so native dialogs and clipboard contents were outside the test.

These are tuned synthetic regression cases. The test cannot establish accuracy on unfamiliar layouts, verify transcription or exclude excess masking outside labelled controls. The additional crop work can increase latency. This run did not measure scan times.

## P037 screenshot regression

All 85 synthetic screenshots retained the same mask order, categories, tiers, rectangles, continuations and default selections as P036. The 45 unchecked suggestions on 20 screens still require review. The other 65 screens passed by default.

| Suite | Screens | Default | With suggestions | Controls clear in both | Unchecked | Unmatched |
|---|---:|---:|---:|---:|---:|---:|
| Samples | 7 | 72/72 | 72/72 | None labelled | 0 | 0 |
| Holdout | 8 | 69/69 | 69/69 | None labelled | 0 | 0 |
| Context | 10 | 59/59 | 59/59 | 26/26 | 0 | 0 |
| Unseen | 10 | 51/51 | 51/51 | 30/30 | 0 | 0 |
| Complex | 10 | 83/83 | 83/83 | 45/45 | 0 | 0 |
| Challenge | 10 | 57/78 | 78/78 | 38/38 | 21 | 0 |
| Identity | 10 | 36/36 | 36/36 | 24/24 | 0 | 0 |
| Stress | 10 | 112/134 | 134/134 | 45/45 | 22 | 0 |
| Finale | 10 | 133/135 | 135/135 | 37/37 | 2 | 0 |
| Total | 85 | 672/717 | 717/717 | 245/245 | 45 | 0 |

Before rebuilding the detector, the existing P036 test executable ran `sample_boxes` across all nine suites. It removes each recognized value before emitting the ordered mask array. [P036 fingerprints](scripts/p036-masks.json) contains the SHA-256 of the compact JSON array for each fixture. The [export check](scripts/check_exports.mjs) recomputes every digest, checks each checkbox in order and scores the same masks against the original keys. It never updates the reference file. The frozen Stress and Finale keys and their 20 PNGs also passed their original hash checks.

Edge compared 65,753,759 pixels under default selections, including 2,065,674 masked pixels and 27 selected two-part masks. Ten images had no default selection. On the 20 screens with unchecked suggestions it checked another 14,793,339 pixels after selecting all. Preview and decoded Save output matched expected pixels. Copy received the same PNG bytes as Save.

Run the [P037 checks](P037_HANDOFF.md#reproduce-the-p037-checks) to repeat the comparison. Save, Copy and native paste were intercepted. The real clipboard and save dialog were untested. These checks cover known synthetic inputs and do not validate transcription, unfamiliar layouts or possible overmasking outside the reference controls.

## P038 regression and text checks

The December 27 run of the nine synthetic screenshot suites retained every P037 score in the table above. All 85 ordered mask fingerprints and initial selections matched P036. Coverage was 672/717 by default and 717/717 after enabling 45 suggestions on 20 screens. All 245 controls stayed clear, with zero unmatched masks. Edge checked 65,753,759 default pixels including 2,065,674 masked pixels and 27 two-part selections, plus 14,793,339 review pixels. The final text-only changes to selection and copy handling were checked separately in Edge.

The plain text tests used fabricated examples for all eight categories, repeated addresses and names, punctuation, operational numbers, emoji, Ukrainian and mixed line endings. Edge tested manual selection, adjustments, overlaps, editing during a scan, failure handling and the exact preview payload. WebView2 used the real Rust text detector with intercepted clipboard commands. These examples do not measure accuracy on unfamiliar text. No system clipboard or native Save dialog was exercised.

P039 baseline · December 28, 2026. [30 synthetic documents](PrivacyBro-Text-P039/RESULTS.md) with 90 exact targets and 36 keep controls frozen before running P038. Default 87/90, five false positives, 25/30 perfect. With all suggestions 90/90, ten false positives, 23/30 perfect. All errors involved names. Untouched text checks passed for 60 outputs. No detector or UI changes. Codex GPT-6 generated the fictional cases and labels, used PowerShell, Rust and Node to build scripts/text_benchmark.rs, scripts/check_text_benchmark.mjs and scripts/benchmark_text.ps1, tested the existing rules and TypeScript replacement function, checked results and packaged PrivacyBro-Text-P039.zip (34 entries). Repeat run confirmed totals. No UI or clipboard testing in this benchmark.

## P039 name fixes and full regression

December 28, 2026. [Comparison and changed names](PrivacyBro-Text-P039/README.md) · [Original text scores](PrivacyBro-Text-P039/RESULTS.md) · [Revised scores](PrivacyBro-Text-P039/AFTER.md) · [Download both reports and examples](PrivacyBro-Text-P039-After.zip)

| Check | Before | After |
|---|---:|---:|
| Text exact matches by default | 87/90 | 90/90 |
| Text exact matches with all suggestions | 90/90 | 90/90 |
| Text false positives, default / all | 5 / 10 | 0 / 0 |
| Text documents exactly correct, default / all | 25 / 23 | 30 / 30 |
| Screenshot coverage by default | 672/717 | 672/717 |
| Screenshot coverage with all suggestions | 717/717 | 717/717 |
| Screens completely covered, default / all | 65 / 85 | 65 / 85 |
| Screenshot controls clear | 245/245 | 245/245 |
| Unmatched screenshot masks | 0 | 0 |

The text baseline was reproduced before editing. The 30 fictional documents and answer key stayed byte-identical. All 55 non-name matches kept their categories, boundaries and tiers. The Edge comparison checked all 30 previews, 25 intercepted copies and five disabled Copy buttons. All 60 direct replacement comparisons passed.

For screenshots the previous P038 results and frozen P036 mask fingerprints are the reference. All nine suites were rerun with the updated Rust test executable. All 85 ordered fingerprints and initial checkbox states matched, including 27 selected two-part masks. Edge checked 65,753,759 pixels by default including 2,065,674 masked pixels. Another 14,793,339 pixels passed after enabling 45 suggestions on 20 images. Preview, decoded Save and intercepted Copy agreed. These are tuned synthetic cases. Native clipboard operations and dialogs were intercepted.

P040 · December 28, 2026. [Unfamiliar text baseline](PrivacyBro-Text-P040/README.md). Froze 30 fictional documents, 82 sensitive spans and 52 controls before testing the unchanged P039 rules. Default 49 exact, 4 wrong categories, 29 exposed and 9 extra. All suggestions 69 exact, 5 wrong categories, 8 exposed and 23 extra. Both runs matched. All 60 formatting checks passed. P039 still scored 90/90. No fixes.

## P040 fixes and full regression

December 28, 2026. The [P040 comparison](PrivacyBro-Text-P040/README.md) links the first run and the updated per-document reports. The before column uses the P039 detector for all 60 texts. The first 30 were already used to tune P039. The new 30 were unfamiliar at the first run and have now been used for tuning.

| Text measure | Before | After |
|---|---:|---:|
| P039 exact by default | 90/90 | 90/90 |
| P040 exact by default | 49/82 | 82/82 |
| Combined exact by default | 139/172 | 172/172 |
| Combined fully hidden by default | 143/172 | 172/172 |
| Fully visible by default | 29 | 0 |
| Hidden under the wrong category by default | 4 | 0 |
| Extra default redactions | 9 | 0 |
| Untouched controls by default | 79/88 | 88/88 |
| Perfect documents by default | 40/60 | 60/60 |
| Combined exact with every suggestion | 159/172 | 172/172 |
| Combined fully hidden with every suggestion | 164/172 | 172/172 |
| Extra redactions with every suggestion | 23 | 0 |
| Untouched controls with every suggestion | 69/88 | 88/88 |
| Perfect documents with every suggestion | 39/60 | 60/60 |

Exact means both boundaries and the category agree with the key. The original P040 default precision was 79.0% and recall was 59.8%. Both reached 100% on these examples. There were no partially hidden targets. The P039 output stayed byte-identical, including tiers and order. Both frozen keys and all 60 original texts were checked against their ZIPs. Direct replacement agreed in both modes for all 120 outputs. Headless Edge checked 60 previews against the labels, 49 intercepted copies and 11 cases with Copy disabled.

### Screenshot comparison

The reference is the previous P039 screenshot run and the P036 fingerprints. The updated Rust executable rescanned all 85 images. The table shows targets fully covered with the right category. All ordered fingerprints and initial checkbox states matched, including 27 selected two-part masks.

| Suite | Images | Default before | Default after | After review | Controls clear |
|---|---:|---:|---:|---:|---:|
| Samples | 7 | 72/72 | 72/72 | 72/72 | 0/0 |
| Holdout | 8 | 69/69 | 69/69 | 69/69 | 0/0 |
| Context | 10 | 59/59 | 59/59 | 59/59 | 26/26 |
| Unseen | 10 | 51/51 | 51/51 | 51/51 | 30/30 |
| Complex | 10 | 83/83 | 83/83 | 83/83 | 45/45 |
| Challenge | 10 | 57/78 | 57/78 | 78/78 | 38/38 |
| Identity | 10 | 36/36 | 36/36 | 36/36 | 24/24 |
| Stress | 10 | 112/134 | 112/134 | 134/134 | 45/45 |
| Finale | 10 | 133/135 | 133/135 | 135/135 | 37/37 |
| Total | 85 | 672/717 | 672/717 | 717/717 | 245/245 |

Before and after, 65/85 images had full coverage by default. Enabling the 45 low-confidence suggestions across 20 images brought coverage to 85/85. All controls stayed clear in both modes and no mask was unmatched. Edge compared preview and decoded PNG output across 65,753,759 pixels by default, including 2,065,674 masked pixels, and another 14,793,339 pixels with suggestions enabled. Intercepted copy bytes matched the saved PNG bytes. Native dialogs and the system clipboard were outside this check.

Both text sets and all screenshot sets contain known synthetic cases. These results measure regression on those cases. Independent human scoring and accuracy on unseen data remain open.

## P041 unseen text baseline · December 28, 2026

[Summary and examples](PrivacyBro-Text-P041/README.md) · [Per-document results](PrivacyBro-Text-P041/RESULTS.md) · [Original test pack](PrivacyBro-Text-P041.zip)

The unchanged P040 rules identified 212/313 exact targets by default and 271/313 with all suggestions. Complete coverage was 216/313 and 280/313. There were 94 fully visible and three partly visible default targets. Enabling every suggestion left 22 visible and 11 partial. Extra predictions rose from 27 to 79. Perfect documents rose from 37/120 to 46/120. Default output left 11/20 negative documents untouched, compared with 3/20 with all suggestions. The direct replacement check passed for 240 outputs. All 120 default previews, 103 intercepted copies and 17 disabled Copy buttons behaved as expected for the detector output. These known synthetic cases require independent review.

## P042 · Offline comparison · December 28, 2026

[All results and methods](PrivacyBro-Text-P042/RESULTS.md) · [Document-level name comparison](PrivacyBro-Text-P042/DOCUMENTS.md)

On 180 fictional documents with 485 targets, default rules matched 384 exactly, AI alone 142, and the main additive hybrid 436. Only names are supported by the model among the eight categories. Of 190 names these methods found 105, 142 and 157 respectively. The exploratory confirmation-only strategy matched 145 names exactly and retained all defaults, for 424/485 exact overall. The 27 unrelated default predictions remained. On P041 alone this raised recall from 67.7% to 80.5% and precision from 86.2% to 88.1%. No changes were made to application behavior. These are comparisons on known data, not an independent holdout.

## P042 implementation and full regression · December 28, 2026

[Text results by case and category](PrivacyBro-Text-P042/AFTER.md) · [Earlier AI comparison](PrivacyBro-Text-P042/RESULTS.md)

The before column uses the original desktop rules captured before implementation. The after column uses production AI confirmation and numerical context scoring. Each occurrence is counted once. An exact match has both correct boundaries and the correct category.

| Selection and metric | Before | After |
|---|---:|---:|
| Default text matches | 384/485 | 436/485 |
| Default precision | 91.9% | 98.4% |
| Default recall | 79.2% | 89.9% |
| Extra default predictions | 27 | 4 |
| Fully covered text targets | 388 | 436 |
| Partial / entirely visible targets | 3 / 94 | 3 / 46 |
| Documents with an exposure | 65/180 | 35/180 |
| Perfect documents | 97/180 | 143/180 |
| Exact text matches with all suggestions | 443/485 | 455/485 |
| Screenshot targets fully covered by default | 672/717 | 672/717 |
| Screenshot targets covered with all suggestions | 717/717 | 717/717 |
| Fully covered screenshots by default | 65/85 | 65/85 |
| Screenshot controls clear | 245/245 | 245/245 |
| Unmatched screenshot masks | 0 | 0 |

The 52 exact gains include 40 confirmed names, eight newly hidden document numbers and four corrected tax categories. No previously exact target or covered character in a labelled span was lost. The remaining four default extras are name guesses in P041 files 048, 079 and 083. All 31 negative documents stayed unchanged by default. Three documents with sensitive data had no default selection. Use manual review even if the selection list is empty.

All nine screenshot suites were rescanned with the new Rust test executable. All ordered fingerprints and initial checkbox states matched P036. The 45 initially unchecked suggestions on 20 screenshots were still optional. Preview and decoded PNG checks passed for 65,753,759 default pixels including 2,065,674 masked pixels. Another 14,793,339 pixels passed after selecting the optional masks. Intercepted copy bytes matched the saved PNGs.

The editor checks used intercepted native calls. Text passed 180 previews, 146 intercepted copies, 34 disabled Copy checks and 360 direct replacements. These are known synthetic regression sets. The results do not establish accuracy on unfamiliar data.

P043 · [120 unfamiliar text examples](PrivacyBro-Text-P043/README.md) scored with unchanged P042. Default 198/262 exact, 81.8% precision, 75.6% recall and 32 extras. With all suggestions 212/262 exact, 65.0% precision, 80.9% recall and 82 extras. The earlier 180 texts reproduced their previous results.

## P043 numerical classification

[Detailed comparison for all 300 documents](PrivacyBro-Text-P043/AFTER.md). Exact default matches rose from 634/747 to 680/747. Precision rose from 92.6% to 98.7% and recall from 84.9% to 91.0%. Extra default redactions fell from 36 to four. All 51 negative documents stayed clear by default. The earlier 180 cases preserved every previous exact match and gained three. The 120 P043 cases gained 43, with all 126 numeric targets matched exactly. Twenty P043 name occurrences remained partly or fully visible and one was masked too broadly.

All suggestions raised exact matches from 667 to 712 and reduced extras from 130 to 89. Selecting everything still introduces unnecessary masks. No previously hidden target character became visible in either mode. The test is a regression check on known synthetic examples.

## P044 · Unfamiliar names and numerical contexts · 2026-12-29

[Review 120 new examples](PrivacyBro-Text-P044/README.md) · [Detailed scorecard](PrivacyBro-Text-P044/RESULTS.md). The unchanged P043 detector got 134 of 172 occurrences exactly right, with 64.1% precision and 77.9% recall. It fully hid 138, partially hid six and missed 28 entirely. All suggestions increased exact recall to 83.7% and reduced precision to 52.6%. These new cases deliberately contain lookalikes. The prior 300 results still reproduce.

## P044 · Numerical context and name boundaries

The [P044 comparison](PrivacyBro-Text-P044/AFTER.md) covers all 420 texts. Across the new 120, default precision went from 64.1% to 100.0% and recall from 77.9% to 96.5%. Unnecessary default masks fell from 65 to zero. Six name occurrences remain unchecked. Selecting all suggestions recovers all 172 targets and masks 101 harmless values. Earlier texts gained 32 exact matches with no loss of previous coverage. These are development results on known synthetic cases.

## P045 · Screenshot confidence

The [eight new tests](scripts/check_p045.mjs) compare the same synthetic screenshots through the local OCR worker with model inference enabled. Each has three labelled values rendered in 22 px Arial. This small set deliberately pairs personal data with similar operational values. All measurements use ink inside predefined value areas. A target counts as fully hidden only when masks of the expected kind cover all its ink.

| Selection | Fully hidden | Partially hidden | Harmless fields untouched | Extra selected masks |
|---|---:|---:|---:|---:|
| Before, default | 11/12 | 1 | 2/12 | 10 |
| After, default | 12/12 | 0 | 12/12 | 0 |
| After, every suggestion checked | 12/12 | 0 | 2/12 | 10 |

The ten extra masks were eight phone predictions and two card predictions. The update leaves them unchecked. The name in test 05 now includes the entire compound surname. The tests include an identical print reference and phone, payment and terminal-like references, Ukrainian document labels, timestamps, software versions and byte counts. On these tests, checking everything would obscure ten harmless fields. On the older suites some damaged contacts still need those optional masks.

The original 85 screenshots matched all P036 fingerprints. Default coverage remained 672/717 occurrences across 65 complete images. Enabling the 45 optional masks on 20 images gave 717/717 and 85/85. All 245 controls stayed clear in both modes. No unmatched masks. Edge checked 65,753,759 default pixels including 2,065,674 masked pixels, plus 14,793,339 review pixels. The new eight tests also checked each optional box on and off individually. Preview, decoded PNG and intercepted Copy agreed. Native clipboard writes and Save dialogs were intercepted.

### Reproduce on the prepared Windows checkout

Run `npm.cmd test` and use the Rust test executable printed by Cargo in both commands.

```powershell
node scripts/test.mjs --p045-exports "<test executable>"
node scripts/test.mjs --exports "<test executable>"
```

To compare builds with the same ignored Rust fixture reader, run `node scripts/check_p045.mjs "<before>" "<after>"`. It generates only fictional PNGs in the ignored test workspace. The before detector used the screenshot source from immediately before P045 with the test reader added. The older reference fingerprints and labels were kept unchanged. These synthetic cases were used during development. They do not measure accuracy on unfamiliar screens, difficult OCR or different fonts.

## P046 · Screenshot baseline

[30 unfamiliar screenshots](PrivacyBro-Scenes/RESULTS.md) scored against unchanged P045. Defaults covered 33/50 completely with 31 extra masks and 16/40 clear controls. All suggestions covered 34/50 with 38 extras. Seven of 11 partial matches had 1–12 exposed ink pixels. Four left hundreds uncovered.

## P046 · Screenshot improvements

[Side-by-side viewer](PrivacyBro-Scenes/COMPARE.html) · [Per-image results](PrivacyBro-Scenes/AFTER.md) · [Original baseline](PrivacyBro-Scenes/RESULTS.md)

The same 30 fictional images and saved P045 predictions are used in both comparisons. Strict coverage means the correct type covers all measured foreground pixels. A control is an unrelated field that should stay visible.

| Default selection | Before | After |
|---|---:|---:|
| Correctly covered fields in original rectangles | 33/50 | 41/50 |
| Correctly covered fields using value-only ink | 40/50 | 50/50 |
| Complete names using value-only ink | 17/24 | 24/24 |
| Exposed value pixels across all types | 7,284 | 0 |
| Controls left clear | 16/40 | 40/40 |
| Extra automatic masks | 31 | 0 |
| Screens passing all checks using value-only ink | 8/30 | 30/30 |

The renderer reproduced each frozen PNG byte for byte. It then hid only the values and compared every pixel at the original contrast threshold. Nine sensitive boxes included 34 pixels from outside their values, and seven controls included 27 such pixels. No value pixels were added or fell outside the original boxes. This explains the nine remaining partials on the original test. On these 30 examples, selecting every optional suggestion would add 30 extra masks and cover 29 controls without improving coverage. Review them individually.

Three examples to try in the viewer

- **03 · Batch inspection** previously left part of the name visible. The new mask includes the initials and surname.
- **21 · Boarding pass** previously missed both the name and passport. The sparse-form retry recovered both while the unrelated number stayed clear.
- **26 · End of day** had four extra automatic masks. All three lookalike values now stay visible by default.

An isolated experiment disabled only the final ink expansion. None of these 30 images needed it after the detection fixes. A separate controlled check used the same synthetic email at four Arial sizes from 24 to 48 pixels on light and dark backgrounds. Simulating a word box clipped by four to eight pixels left 1,178 pixels exposed with the ordinary padding. Measuring connected ink covered all of them without reaching the neighboring word. The tests exercise a known clipping error. They do not measure how often it occurs naturally.

The editor check compared 31,584,000 preview and saved pixels across all 30 images, and a further 24,214,400 pixels across the 23 screens with optional suggestions. Copy and Save returned identical bytes. The browser intercepted both actions in memory.

To reproduce the checks on the prepared Windows development machine with the locked GNU Rust dependencies, run the following from the project root. The value-layer check requires the same Edge and font rendering. The scanner and scorer verification commands read the frozen files without replacing them.

```powershell
npm.cmd test
node scripts/scenes.mjs --value-ink
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/benchmark_screens.ps1
.venv/Scripts/python.exe -B scripts/run_p046.py --after --verify
.venv/Scripts/python.exe -B scripts/score_p046.py --after --verify
node scripts/test.mjs --p046-exports
node scripts/test.mjs --p045-exports "<test executable>"
node scripts/test.mjs --exports "<test executable>"
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/benchmark_text.ps1 -P044
node scripts/check_p042.mjs --p044 --verify
```

The two commands with a test executable use the path printed by Cargo. To rebuild just the comparison viewer from stored coordinates, run `.venv/Scripts/python.exe -B scripts/compare_p046.py`. The data informed development. Unseen material, different scripts, lower contrast, touching letters and unusual layouts still require human review.

### P046 regression checks

All 85 earlier images matched their original P036 mask fingerprints, including order, category, tier, geometry and initial selection. Default coverage stayed at 672/717. The remaining 45 damaged copies were available for review. Including them covered 717/717 and left all 245 controls clear. The editor compared 65,753,759 pixels by default and 14,793,339 more on the 20 images with suggestions. The eight P045 probes retained 12/12 targets and 12/12 clear controls by default, with 10 successful individual opt-ins and reversals.

All 420 text documents reproduced the existing P044 comparison, with 878/919 exact by default and all 613 controls clear. The Windows test command passed the frontend build, editor checks, 20 Python tests and 73 Rust tests. Four optional Rust tests were omitted in the normal run. Two of those were exercised separately by the screenshot checks.

## P047 · Unseen screenshot baseline

The unchanged P046 scanner covered 39/50 fields fully, 4 partly and missed 7. It left 23/40 controls clear and added 21 extra masks. Eight of 30 screens passed. Names accounted for ten of the eleven incomplete fields. Selecting all suggestions covered one ID under another category and left only four controls clear. See the [results](PrivacyBro-Frontier/RESULTS.md) and [viewer](PrivacyBro-Frontier/REVIEW.html). The ten new layout families each have three variations. These synthetic examples deliberately stress known risks and lack independent human review.

## P048 · Numerical context and international names

All 153 synthetic screenshots and 420 synthetic texts were rescanned locally on Windows. Before uses the saved P047 Frontier results, P046 Scenes value-only measurements, P045 probes, P036 fingerprints and P044 text predictions. The P044 predictions were also reproduced before the text change. The fixtures informed development and have no independent human validation.

| Screenshot set | Default full before → after | Default controls clear | All full before → after | All controls clear |
|---|---:|---:|---:|---:|
| Earlier 85 | 672 → 672 / 717 | 245 → 245 / 245 | 717 → 717 / 717 | 245 → 245 / 245 |
| Eight probes | 12 → 12 / 12 | 12 → 12 / 12 | 12 → 12 / 12 | 2 → 2 / 12 |
| [30 Scenes](PrivacyBro-Scenes/P048.md) | 50 → 50 / 50 | 40 → 40 / 40 | 50 → 50 / 50 | 11 → 24 / 40 |
| [30 Frontier](PrivacyBro-Frontier/P048.md) | 39 → 50 / 50 | 23 → 40 / 40 | 39 → 50 / 50 | 4 → 40 / 40 |
| **153 total** | **773 → 784 / 829** | **320 → 337 / 337** | **818 → 829 / 829** | **262 → 311 / 337** |

Full means complete coverage under the expected category using each suite's original ink annotations, including the separate value layers on Scenes and Frontier. Controls are harmless fields that should remain visible. All means every optional suggestion is enabled. The earlier 85 masks matched every stored fingerprint. Their 45 intentionally damaged copies still need review. All 26 controls affected by enabling every suggestion are in Scenes and the eight probes.

Frontier passed 8 → 30 of 30 by default. Strict name coverage rose from 15 to 25 of 25. Identity coverage rose from two to three of three. Default extra masks fell from 21 to zero and measured sensitive ink left visible fell from 5,934 pixels to zero. Under all suggestions, extras fell from 41 to zero on Frontier and 30 to 17 on Scenes. A pass requires full coverage, no extra masks and no affected controls. Open the [Frontier viewer](PrivacyBro-Frontier/P048.html) or [Scenes viewer](PrivacyBro-Scenes/P048.html) locally with the PNGs alongside it.

[Text comparison and individual documents](PrivacyBro-Text-P044/P048.md)

| 420 documents | Exact before → after | Fully hidden | Controls clear | Extras | Exposed documents |
|---|---:|---:|---:|---:|---:|
| Default | 878 → 878 / 919 | 879 → 879 | 613 → 613 / 613 | 0 → 0 | 28 → 28 |
| All suggestions | 903 → 903 / 919 | 904 → 904 | 431 → 436 / 613 | 186 → 181 | 9 → 9 |

Exact requires matching category and boundaries. Hidden allows any covering type. Even with every suggestion, two fields remain partial and thirteen are missed. Review each suggestion and inspect the result before sharing.

### Reproduction on the prepared Windows checkout

Run from the repository root. The screenshot runner renders the eight synthetic probes, reads only the benchmark folders and verifies the stored reports. The text runner checks each target, with and without suggestions, and all 840 replacements.

~~~powershell
npm.cmd test
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/benchmark_screens.ps1
.venv/Scripts/python.exe -B -X utf8 scripts/compare_p048.py
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/benchmark_text.ps1 -P044
node scripts/check_p042.mjs --p048 --verify
~~~

The frontend build, both editor checks, 20 Python tests and 75 active Rust tests passed. Four Rust tests were ignored by the standard command. Separate runs exercised sample_boxes and p045_boxes. Edge loaded both comparison pages across all 60 images and all three modes. No clean install, packaging or independent accuracy study was performed.

## P049 · Text suggestion review

[Full comparison and remaining errors by document](PrivacyBro-Text-P044/P049.md)

The P048 baseline contained 207 unchecked suggestions. Of these, 181 touched no sensitive field. The new run kept all 26 suggestions that touched sensitive text and removed 115 false suggestions. The remaining 66 extras occur in 57 documents. All default positions, categories and tiers were unchanged.

| Across 420 fabricated documents | P048 | P049 |
|---|---:|---:|
| False name suggestions | 93 | 39 |
| False phone suggestions | 77 | 25 |
| False card suggestions | 11 | 2 |
| Total unchecked suggestions | 207 | 92 |
| Exact by default | 878/919 | 878/919 |
| Exact including suggestions | 903/919 | 903/919 |
| Precision including suggestions | 83.1% | 92.9% |
| Harmless fields clear including suggestions | 436/613 | 549/613 |
| Perfect documents including suggestions | 274/420 | 353/420 |

Precision here includes default masks. Among unchecked suggestions alone, 25 of 92 now match an exact target and one overlaps a target. Enabling everything still leaves two fields partially visible and thirteen missed across nine documents. These known synthetic inputs were used for development. No independent human validation.

Run on the prepared Windows checkout with the existing local model.

~~~powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/benchmark_text.ps1 -P044
node scripts/check_p042.mjs --p049 --verify
npm.cmd test
~~~

The P044 flag builds the harness and exercises the latest collection. The P049 comparison covers all five collections. Two full production runs agreed. The report checks all 840 replacements, exact matches, individual covered positions and preservation of every suggestion overlapping any labelled target. The editor checks, 20 Python tests and 78 active Rust tests passed. Four optional Rust tests were ignored. The screenshot corpus was outside this text-only comparison.

## P050 · Fresh text challenge

[Scorecard](PrivacyBro-Text-P050/RESULTS.md) · [Offline viewer](PrivacyBro-Text-P050/REVIEW.html) · [ZIP](PrivacyBro-Text-P050.zip)

The unchanged P049 scanner returned 137/161 exact by default and 146/161 with all suggestions. Exposure affected 20/120 and 12/120 documents respectively. Nine extra defaults and 48 additional false suggestions were found. Names accounted for 39 of those 48. This is a separate challenge set. The original 420 texts were excluded. The frozen predictions reproduced, all 240 replacements and 240 offline viewer states matched, and Edge verified 120 previews, 96 intercepted default copies, 24 disabled copies and 49 individual opt-ins.

Run these commands from the prepared checkout with the built UI and local model.

~~~powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts/benchmark_text.ps1 -P050
node scripts/test.mjs --text-exports --p050 --verify
node scripts/review_p050.mjs
~~~

The last command rebuilds the viewer from the saved predictions. No detector tuning or independent human validation.

## P051 · International names and text suggestions

[Full results, per-set comparisons and remaining errors](PrivacyBro-Text-P050/P051.md). Rebuild and verify on the prepared Windows development machine with `& scripts/benchmark_text.ps1 -P051`.

| All 540 texts | Before | After |
| --- | ---: | ---: |
| Exact default matches out of 1,080 | 1,015 | 1,039 |
| Fully hidden by default | 1,018 | 1,040 |
| Default extras | 9 | 0 |
| False unchecked suggestions | 114 | 63 |
| Exact with every suggestion | 1,049 | 1,064 |
| Fully hidden with every suggestion | 1,053 | 1,065 |

The 120 P050 texts went from 137 to 161 exact default matches out of 161. Earlier default results stayed at 878 of 919. The earlier texts still have 39 visible and one partly covered target by default, along with one category or boundary error on a fully hidden target. These synthetic examples informed development. They do not measure performance on unseen documents.

## P052 · Performance baseline

[P052 timings and reproduction steps](PrivacyBro-Performance-P052/P052.md). On one Windows 10 Core i5-8250U machine, the median warm scan took 0.67 ms for the 540 texts and 1,034.02 ms for the 153 screenshots. P95 was 60.34 ms and 2,569.48 ms respectively. The text model was needed on 211 texts. The first model-backed text took 3.57 seconds and first screenshot 6.90 seconds. Timings exclude clipboard, display and export. The proposed budgets are goals and the synthetic workload is not representative of every machine or document.

## P053 · Paired optimization results

[Timings, field counts and limitations](PrivacyBro-Performance-P053/P053.md). The same laptop ran all 540 texts and 153 screenshots before and after optimization. Warm total text time fell from 10.50 to 8.66 seconds and warm screenshot time from 198.72 to 162.70 seconds. Text median rose from 0.76 to 0.87 ms while P95 fell from 72.34 to 62.19 ms. Text worker CPU time increased from 22.8 to 35.5 seconds. Screenshot median fell from 1,121 to 872 ms. Just 26 screenshots finished under 500 ms.

All text hits matched P051 and all screenshot masks matched the fresh baseline. Exact default text matches stayed at 1,039 of 1,080. Full default screenshot fields stayed at 784 of 829. Selecting all suggestions covered all 829 fields and added 27 extra masks. No default extras on either set. Verified 82 Rust tests with four ignored, 23 Python tests, both editor checks, and the production frontend build. This is a local scanner benchmark on synthetic examples.

## P053.1 · Worker lifecycle verification

The frontend and Windows development build passed. The suite passed 83 Rust tests with four ignored, 23 Python tests and both editor checks. Edge verified cancellation, mode changes, a failed save, Ukrainian labels and compact layout. WebView2 verified that the native dialog loaded Balanced and saved Memory Saver in an isolated settings file.

The Rust lifecycle test asserted the 900-second production timeout and used a 500 ms test interval to exercise actual worker eviction, restart and scan protection. Masks for the same synthetic Frontier image matched before and after idle expiry, in Performance and in Memory Saver. The test reopened the saved mode. This is a functional check. It does not replace the P053 benchmark or measure new startup times.

## P053.2 · Shared local model

[Full comparison and reproduction steps](PrivacyBro-Performance-P053.2/P053.2.md)

Windows desktop worker working sets after the sample screenshot were 476.8 → 262.2 MiB in Performance and 477.2 → 261.3 MiB in Balanced. Memory Saver peak worker usage dropped from 291.0 to 268.9 MiB for text and 343.0 to 316.9 MiB for the screenshot. Its idle worker usage stayed zero. Total app working set for the Memory Saver screenshot was 610.7 → 614.6 MiB. The desktop test checked each mode on two examples. The full corpus used a persistent scanner.

All 540 text predictions and 153 screenshot mask sets matched. Default coverage stayed at 1,039/1,080 and 784/829 respectively with zero extras. Including suggestions gave 1,064/1,080 and 829/829 with 63 and 27 extras.

Warm batch time for texts changed from 9.46 to 9.49 seconds and screenshots from 173.79 to 263.68 seconds in runs hours apart. Alternating separate and shared workers on the final code gave 9.89 → 10.13 seconds and 335.73 → 330.43 seconds. Both paired intervals include zero. Startup also varied substantially. Speed parity remains unverified.

## P053.3 · Screenshot latency

The preloaded scanner processed 153 synthetic screenshots in 230.34 seconds, down from 262.07 seconds (12.1%). Median time fell from 1,532 to 1,400 ms and P95 from 4,004 to 3,227 ms. 119 images were faster. Every mask matched P053.2. The same pixel scores apply, with 784/829 default targets, 829/829 with suggestions, zero default extras and 27 optional extras. [Matched timing report](PrivacyBro-Performance-P053.3/P053.3.md). These are warm scanner times. Startup, clipboard operations and rendering were excluded.

## P053.4 · Screenshot speed

In an alternating run of 153 synthetic screenshots, the preloaded median changed from 521.34 to 512.71 ms and P95 from 1,525.06 to 1,443.21 ms. Total time fell from 102.86 to 98.39 seconds. The slowest scan increased from 2,481 to 2,536 ms. 122 scans were under one second before and 128 afterwards. All mask locations, categories, tiers and continuation boxes matched the saved baseline. The earlier 1,400 ms P053.3 median came from a different session. Both versions met the target in this session. [Full timing report](PrivacyBro-Performance-P053.4/P053.4.md).

## P054 · Windows region capture

Synthetic checks covered reverse drags, negative monitor coordinates, settings and save failures, Quick Review confirmation, opaque copy pixels including wrapped masks, Automatic coverage of optional masks, Manual handoff, cancelling an in-flight scan, and scan failures. Native tests used a memory bitmap and a separate hidden WebView2 session with a tray icon. No user desktop pixels or real clipboard writes were needed. The P053.4 timings measure scanner performance only. End-to-end capture latency remains unmeasured.

## P054.2 · Native selection tests

The 88 regular Rust tests passed with 6 ignored. The isolated tray and WebView2 test also passed, along with 27 OCR tests and the headless Edge editor and capture checks. Synthetic tests checked all pixels of a crop with distinct corner colors, all drag directions, cancellation, and a hidden native selection through the preview to an intercepted copy. The Windows development executable rebuilt successfully. Physical desktop capture, mixed-DPI behavior and live drag latency were not measured.

## P054.3 · False positives in performance tables

Two false person boxes fell to zero in a local replay after approximating the removal of existing markup in memory. A synthetic row that reproduced the phone suggestion went from one suggestion to zero in the performance table. The original unmarked numeric row was unavailable. The tests retained a known given name and labelled and international phone numbers.

All 540 synthetic text predictions matched P051. All 153 synthetic screenshot mask sets matched P053.2 exactly. Default coverage remained 1,039/1,080 text targets and 784/829 screenshot targets, with zero default extras. With suggestions the corresponding counts remained 1,064/1,080 and 829/829, with 63 and 27 extras. The reported case is outside these suites. The Windows development build succeeded and 91 Rust tests passed with 6 ignored.

## P054.4 · Empty table cells in screenshots

The supplied marked screenshot produced two person detections before the change and zero afterwards. This separate diagnostic was not added to the benchmark. Two new tests cover placeholder repetition, cross-script OCR, a similar token in a different column and a full name containing a placeholder word. All 540 synthetic text results and all 153 screenshot mask sets matched the saved baselines. The Windows suite passed 93 tests with 6 ignored.

## P055 · Everyday screens without private data

Two scans of all [60 synthetic screenshots](PrivacyBro-Everyday/README.md) matched exactly. Quick Review selected 42 false name masks on 21 screens (35%). Automatic also included one false phone mask, giving 43 false detections on 22 screens (36.7%). There were 38 screens with no detections. The 30 English screens had 11 false detections, the 30 Ukrainian screens 32. The Ukrainian project board alone accounted for nine masks, including seven occurrences of the same label. The phone suggestion spanned a product price, rating and review count. These are negative examples only. They cannot measure missed private data. [View the offline gallery](PrivacyBro-Everyday/index.html).

## P056 · Distinguishing interface labels from people

The Windows run of scripts/p056.py checked 540 pasted texts and 213 screenshots. All 540 text predictions matched P051. All 153 legacy mask sets matched P053.2 exactly, including positions, categories, tiers and wrapped regions. Default target coverage stayed at 1,039/1,080 for text and 784/829 for screenshots. Including suggestions stayed at 1,064/1,080 and 829/829 respectively. The original optional extras remained at 63 for text and 27 for screenshots.

On 60 synthetic screens without private data, Quick Review went from 42 false masks on 21 screens to zero. Automatic went from 43 on 22 screens to zero. The 43 comprised 42 name masks and one phone suggestion. This set was used for tuning. [Compare the local overlays](PrivacyBro-Everyday/index.html). The Windows development build succeeded and 97 tests passed with six ignored.

## P057 · Browser controls and social context

Only focused tests were requested. The final Windows build succeeded. Fifteen selected Rust tests and three OCR tests passed. Sample screenshots 01, 02, 04 and 06 retained all 31 baseline masks exactly. Everyday cases 16 UK, 19 EN and 20 UK stayed clear. The full 213 screenshots and 540 texts were not rerun.

A local replay of an already marked video page removed a toolbar false positive, detected four handle occurrences and retained the byline under a more specific category. The marked account example retained both detections in the targeted replay. Some marked images produced OCR clipping warnings. Overlays affect recognition and opaque redactions prevent checking the original content. Tests for short controls, duplicate boxes, numeric link fragments and surname extension used fabricated data. These checks cannot establish unchanged coverage across the full corpus.

## P057 fresh benchmark of 100 screenshots (2026-12-31)

On [100 new synthetic screens with no private data](PrivacyBro-P057/README.md), P057 returned 54 false positives on 34 screens. Quick Review preselected 50 on 30 screens. Four additional screens had only an optional suggestion. The remaining 66 screens had no flags. Names accounted for 53 masks and phone numbers for one. Ukrainian interfaces had 44 flags on 25 of 50 screens and English interfaces had 10 on 9 of 50. These scenes measure false positives only. The two language groups have different tasks and shared layouts, so this comparison cannot isolate language as a cause.

## P058 | Context for everyday screenshots (2026-12-31)

[P057 and P058 overlays](PrivacyBro-P057/p058.html) show the same 100 frozen synthetic scenes. Quick Review fell from 50 false masks on 30 screens to zero. Four low confidence suggestions on four more screens were eliminated. Including all suggestions, 54 false positives on 34 screens became zero. The prior 60 clean examples also stayed clear.

Across the 153 legacy screens, default target coverage remained 784/829 and coverage including suggestions remained 829/829. One overlapping handle and damaged phone became one phone suggestion covering their combined bounds. All other mask records matched P057. Optional extras changed from 28 to 27. All 540 pasted texts retained the same predictions, with 1,039/1,080 default and 1,064/1,080 including suggestions. The Windows build passed and 112 active Rust tests passed with six ignored. These synthetic regression results cannot predict future false positive rates.

## P059 | New UI layouts and independent checks (2026-12-31)

[P059 benchmark and scoring method](PrivacyBro-P059/README.md) · [Offline comparison](PrivacyBro-P059/index.html)

On the new 100 clean screenshots, the count fell from 63 false positives on 32 screens to eight on six. Default masks fell from 61 to six and low confidence suggestions stayed at two. On 80 development screens the count fell from 53 to zero. The 20 held-out examples changed from ten to eight with six affected screens in both versions. Seven remaining detections were shopping labels and one was a converter heading.

All 313 earlier screenshot mask sets and all 540 pasted-text predictions matched their references. Default coverage was 784/829 screenshot fields and 1,039/1,080 text fields. Including optional suggestions, these counts were 829/829 and 1,064/1,080. See the report for precision and F1 on the combined sample. Warm scan medians were 717 and 675 ms, with median summed scanner and worker working sets of 272.4 and 271.8 MiB. Timing differences include normal run-to-run variation. The Windows development build succeeded. 118 Rust tests passed and six were ignored.

## P060 | Offline contextual features and training data (2026-12-31)

The [data card](PrivacyBro-P060/README.md) covers 5,045 screenshot candidates (243 names) and 887 text candidates (449 names), 5,932 total. The screen training split has 161 positive and 2,665 negative examples. Its challenge subset includes 103 difficult negative candidates from historical errors. None of the active P059 false positives on clean screenshots are available to tune the model. All eight are reserved for testing.

P060 matched all 413 P059 screenshot mask sets and 540 pasted-text predictions. The additional offline extraction pass measured 0.134 ms median and 0.452 ms P95 on 413 screens. It is outside the app execution path. No new whole-app latency or memory comparison was made. Three Rust feature tests and five Python tests passed. No model accuracy or training time is claimed.

## P061 | 2026-12-31 | Local name classifiers

[Six local fits](PrivacyBro-P061/README.md) used 2,826 screenshot and 471 text training rows. LightGBM had the best screenshot F1 (62.86%) but missed one of 45 names. Random Forest led text F1 (61.73%) with 75 of 75 names retained. These are synthetic candidate metrics. The five P060 and three P061 tests passed, pip check found no broken requirements and 32 scanner files matched the P060 snapshot. No new end-to-end OCR run or live filtering.

## P062 | 2026-12-31 | Frozen ensemble evaluation

[P062](PrivacyBro-P062/README.md) tested 100 unique synthetic screenshots. Default false alarms 96 to 60, including suggestions 100 to 64. Both covered 95 of 100 fields. Component-based median estimates 1267.3 to 1277.3 ms and 276.7 to 391.4 MiB. No app deployment.

## P063 | 2027-01-01 | Personal protection

The desktop build succeeded. 123 Rust tests passed and six opt-in tests were ignored. The five new tests cover Windows encryption and persistence, corruption and deletion, matching and UTF-16 positions, optional name behavior, padded image masks and a real OCR pass on a fabricated contact card. All 28 Python tests passed. Headless Edge checked editing, failure handling, deletion, language, compact layouts, capture and the editors. The native WebView2 test explicitly opted into general detection for its historical sample. The P062 batch and complete historical datasets were not rerun. These checks do not measure real-world recall or guarantee detection of every saved value.

## P064 | 2027-01-01 | Personal matching variants

The P064 desktop build succeeded and 128 Rust tests passed with six opt-in tests ignored. A private local replay used 10 synthetic screenshots and 50 texts under one profile. Default screenshot coverage rose from 44/50 to 50/50 fields and positive text coverage from 31/45 to 45/45. All five clean texts stayed unflagged. No unrelated masks occurred. Additional checks included 20 negative texts, nine positive texts, two cross-script probes and 10 clean synthetic screens. This measures a known regression set with limited layouts. It cannot predict accuracy or false positives on unseen material.

## P064 | 2027-01-01 | Profile save correction

Before the correction a stale second editor overwrote the two-address, one-phrase fixture with a one-address, zero-phrase profile. Afterward it saw the new settings, rejected the stale write and retained all entries on reload. 129 Rust tests passed, six ignored. All 28 Python tests and headless editor and capture checks passed. No broader accuracy benchmark was run.

## P064 | 2027-01-01 | Windows editor recovery

The local Windows build passed TypeScript and Vite, the browser UI checks, 28 Python tests and 130 standard Rust tests. Seven Rust tests were ignored by default. Two of the seven passed separately with `node scripts/cargo.mjs test --capture` and `node scripts/cargo.mjs test --recovery`. Five optional checks were not run.

The recovery test closed the controller while retaining the native host. Separate runs terminated only the browser or only the renderer belonging to a disposable test instance with its own WebView2 data folder. Both process exits triggered replacement without restarting the Rust host. Each test checked an editable synthetic screenshot, missing-event timeout, cancellation and retry. No physical capture, personal screenshot or clipboard write was used in those tests. Production restart showed one PrivacyBro process and 12 editor buttons. These checks do not establish the original Windows failure trigger or guarantee recovery of in-memory documents.

## P064.1 | 2027-01-01 | Context for saved values

Compared the scanner at 43cb758 with P064.1 through local Rust scanner harnesses. Both used the same installed OCR readers, with supplemental readings enabled only in the updated scanner. The same saved profile was used with general names off. Manually chosen interior rectangles marked each occurrence of a saved value or expected structured field. A hit requires a single default-enabled mask covering the full rectangle. A partial mask counts as a miss. An unrelated box overlaps no target. Duplicate boxes covering an already covered field are counted separately.

| Evaluation | P064 | P064.1 |
|---|---:|---:|
| Seven clean originals, covered regions | 103/111 | 111/111 |
| Originals with every target covered | 3/7 | 7/7 |
| Duplicate boxes on the originals | 3 | 0 |
| Unrelated boxes on the originals | 0 | 0 |
| Additional checkout | 17/17 | 17/17 |
| Marked copies, covered regions | 54/111 | 58/111 |
| Alerts on 20 clean synthetic controls | 0 | 0 |

No previously covered region was lost. The 20 controls were every third file in the sorted Everyday set. These are known examples used during development. Interior rectangle coverage cannot certify every edge pixel, measure overmasking within a box or predict unseen accuracy. Review markup interfered with OCR. Scan the original whenever possible.

The clean payment and clock examples already passed at this resolution. Two simulated clock/date OCR readings lost their false phone alerts. A synthetic split username gained the missing match. A different account stayed unselected and a real phone near a clock remained protected.

The Windows build, the browser checks, 29 Python tests and 136 Rust tests passed. Seven optional Rust tests were skipped. No full historical benchmark or clean installer validation was performed.
