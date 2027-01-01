# Development record

## December 24, 2026 · First milestone

Retrospective summary of the P001/P002 implementation session. The workspace contained one Markdown brief, no prototype, no repository instructions and no logging script. Reviewed both official Infomatrix pages. Initialized Git, excluded the brief and private archive before manual capture and created AGENTS.md. No reviewed rollout was provided. The exact user submission time and external message IDs are unavailable. Local IDs and capture time are recorded privately. No commit or upload occurred.

### Decisions and iterations

1. Started with an in-memory image, separate review boxes and a flattened output. This makes it possible to adjust a mask while reviewing and impossible to remove a mask as a separate layer in the exported PNG.
2. Installed project dependencies and verified both OCR hashes. Used a Python 3.12 virtual environment because the default interpreter was 3.14. The wheel reports the requested Tesseract engine. A missing Microsoft linker led to the project-local WinLibs compiler and installed GNU Rust toolchain. Automatic approval review denied a permanent Git trust setting. Used a command-scoped Git check to inspect this sandbox-created repository.
3. Added preprocessing, page and line readers, bounded stdin/stdout messages and coordinate mapping. Built Rust rules with independent padded boxes. Used whole-word boxes to favor coverage when OCR groups punctuation with a value. The review tiers are heuristics. A tight pair of boxes can overlap in the blank space between them.
4. Added the bilingual canvas editor, synthetic club example, preview, save dialog and copy command. Enabled the TypeScript disposable declarations required by the Tauri API. Inspected generated start and review screens using fabricated data. The Windows desktop automation helper failed during sandbox initialization. Added a hidden WebView2 integration test to exercise the actual embedded UI, native scan command, Python worker, rules and preview.
5. A review test observed the sample before PNG encoding finished. It now waits for results. A Rust test incorrectly expected padded boxes with a five-pixel gap to stay disjoint. Two four-pixel margins overlap by three pixels. Replaced that assertion with exact coordinates and a second-value check. No detector settings changed.
6. One concurrent Rust test run terminated with Windows status 0xc0000005. No specific failing module was established. The serial test run and three consecutive serial repetitions passed. The npm test launcher now runs the native tests sequentially to isolate the Windows event loop. Monitor this on another machine.

### Observed verification on this Windows machine

- Local setup loaded Tesseract 5.5.4 and both languages. TypeScript and Vite built the editor. Cargo produced the Windows debug executable and WebView2 loader. The embedded frontend directory contained HTML, one SVG, CSS and JS only. Git check-ignore confirmed both private files are excluded.
- Four Python tests passed for fabricated bilingual light and dark pages, tiny components, colored panel routing and an empty dark input. These cover selected cases. The colored and tiny tests check preprocessing, without measuring OCR accuracy.
- Five Rust tests passed in each serial run. They cover contact rules, coordinate padding, rejection of a short date and phone overlap inside email, repeated use of one real worker, and an actual hidden Tauri WebView2. The built-in sample produced two email boxes and one phone box. The test checked one opaque preview pixel inside each match.
- Isolated headless Edge with simulated desktop calls passed the editor checks. These include individual selection and low-tier defaults, drawing in reverse, manual removal, file input, preview, PNG decoding, copy data, Ukrainian controls and manual fallback. Pixel comparison covered the exact selected automatic box, manual interior and unselected area, with a two-pixel tolerance band around the manual edge for pointer rounding. The actual Windows clipboard and native save dialog have not been exercised. Tests used no real personal data.

### Synthetic timing observations

The following are the three consecutive serial runs of the same 850 × 320 synthetic mixed-language fixture on this development machine. Each row starts a new worker and submits the fixture twice. Times in milliseconds are taken inside Python. Setup covers reader initialization. Scan covers decode through OCR and line handling. Neither includes process startup, imports, IPC, Rust or UI. These observations do not estimate real-world performance.

| Run | Reader setup | First scan | Warm scan |
| --- | ---: | ---: | ---: |
| 1 | 343 | 376 | 314 |
| 2 | 571 | 822 | 428 |
| 3 | 410 | 761 | 459 |

### Future milestones

Reserve unfamiliar layouts before tuning. Test both languages independently, including dark, mixed, saturated, repeated and empty cases. Measure precision, recall, false alerts, full-image coverage and median/p95 scan time. Evaluate normalized repeats, unchecked one- and two-edit suggestions and candidate names with the pinned quantized NER export and rules fallback. Ukrainian requires independent validation. Complete an offline clean-Windows installation test, licensing review, notices and human review before packaging. Keep reversible conversation pseudonymization separate.

Final check at 2026-12-24T12:18:00.9013477+02:00. Rebuilt the executable and ran npm.cmd test with Cargo in offline mode using the prepared dependencies. TypeScript, Vite, four Python tests, the Edge editor test and five serialized Rust tests passed. Verified the original brief is present verbatim in the private archive. This run used the existing Windows environment.

## Spreadsheet follow-up · December 24, 2026

A user reported that a tilted phone photo and spreadsheet screenshot produced incomplete detections. Added an independent grid pass using fitted screen edges, inverse perspective mapping and header OCR. It covers populated email and phone cells as medium-priority suggestions. The additional pass preserves the page OCR settings. The test fixture draws wrapped synthetic text and simulates perspective. A merged word across two columns exposed a duplicate suggestion. Check both individual cells and adjacent coverage. The optional local_table_counts test reports only counts. These development examples are excluded from reliability metrics. Test processes in the alternate build folder encountered intermittent Windows access violations even with serialized execution. Root cause remains unresolved. Increased the test thread stack and rechecked on the standard build.

Final verification 2026-12-24T12:38:38.2991858+02:00. Five Python tests, headless editor checks and five standard native tests passed. Optional Rust-to-Python checks returned 16 email and 16 phone cell suggestions on the angled photo, 23 and 23 on the second image. Counts alone cannot establish complete pixel coverage. Standard Windows build succeeded.

P006 2026-12-25T22:23:00.6299018+02:00. Codex GPT-6 used PowerShell, patches, Python, Tesseract, OpenCV, Rust/Cargo, TypeScript/Vite and Edge. Changed worker/ocr.py, src-tauri/src/rules.rs and worker.rs, ui/image.ts and main.ts, scripts/test.mjs and documentation. Rejected narrow sidebar grids, added cropped note OCR, exact symbol alignment for compound tokens, timestamp/IP exclusions and paired rectangles. Verified 0/1/1 wrapped matches and no boxes wider than 320 pixels on three originals, without imposing a width cap. Previous grid examples still returned 16 and 23 pairs. These counts are diagnostic only. Five Python tests and editor PNG comparison passed. Six Rust checks passed on retry after intermittent native test access violation. Rebuilt the Windows executable. No human sign-off or exhaustive coverage measurement.

## P007–P010 · 2026-12-25T22:43:17.3713692+02:00 · Reliability iteration

OpenAI Codex GPT-6 used PowerShell, web model cards, uv, Python, npm, Rust/Cargo, Tauri, WebView2 and Edge. P007 and P008 were recorded retrospectively. P009 and P010 resulted in worker/people.py, worker/ocr.py, worker/test_ocr.py, pinned worker/requirements.txt, .gitignore, scripts/setup.mjs, Rust rules.rs and rules/names.rs, worker.rs, desktop_test.rs, UI strings, sample, review controls and project documentation. No delegated prompts. Private inputs and recognized user text were not saved.

Downloaded the specified quantized model from its pinned revision. Checked the published model hash, installed dependencies, verified pip compatibility and ran npm setup. The local worker reuses a CPU session with two intra-op threads and one inter-op thread. Name detection combines model scores with Rust rules and exact normalized repeats. Ukrainian relies on independent checks because it was not in the NER fine-tuning language list. Added dotted IPv4 exclusion and corrections for split phone numbers and OCR confusions. No stand-alone IP detection was added.

Six Python tests including missing-model fallback and the isolated editor/PNG check passed. The first WebView2 test run encountered the previously seen Windows access violation. The full native retry passed nine tests, with a separate optional local-image diagnostic skipped. A second isolated WebView2 check passed. On two synthetic contact cards, 3/3 names per language had selected masks, the phone box extended through the final digit and no IP or heading mask appeared. One English run took 653 ms for OCR, 1460 ms for model setup and 112 ms for name scoring. The Ukrainian card using the same session took 404 ms for OCR and 116 ms for scoring. This is a functional check, not a comparative benchmark. Two additional generated spreadsheet fixtures returned 4/4 populated name cells each plus four email and four phone cells each. These small checks are not general accuracy estimates. Human review and held-out evaluation remain pending.

The previous app stayed open, locking the standard target. Built src-tauri/target/updated/debug/privacybro.exe successfully using a separate Cargo directory. The regular npm start command rebuilds the standard target once the old window is closed. No installer or public upload.

P011 · 2026-12-25T22:49:33.0545663+02:00 · OpenAI Codex GPT-6 created scripts/sample-screens.mjs and seven synthetic PNG fixtures, ANSWER-KEY.md, targets.json and PrivacyBro-Samples.zip. Rendered local HTML/CSS with Playwright Core and Edge, using Lucide icons. Inspected a scaled overview and checked annotated text bounds and archive contents. Six contact layouts include 72 occurrences. One negative control contains IP addresses without contact details. No detector scores or human verification claimed. No AI image model was used.

P012 · 2026-12-25T22:57:13.6961392+02:00. Codex GPT-6 used PowerShell, Python, NumPy, Pillow, Cargo, Rust, the local Tesseract and ONNX worker, Edge and WebView2. Added scripts/check_samples.py, SAMPLE_RESULTS.md and a coordinate-only fixture harness in src-tauri/src/worker.rs. Updated rules.rs and rules/names.rs for split fragments, labels above values, punctuation, padding and duplicate wraps. Baseline 66/72 fully covered and one unrelated suggestion. Final seven-image rerun 72/72 with no unmatched masks. Six Python tests, editor test and ten standard native tests passed. Both development executables rebuilt. See SAMPLE_RESULTS.md for method and limitations.

P014 · 2026-12-26T14:53:58.2746131+02:00 · Codex GPT-6 used local PowerShell, Python, Rust, Cargo, Edge and WebView2. Changed src-tauri/src/rules.rs, src-tauri/src/rules/names.rs, worker/ocr.py and worker/test_ocr.py. Split OCR rows at gutters, excluded interface vocabulary and unreliable single words, linked wrapped contacts and added up to 28 small-print retries. Used temporary in-memory scanner checks on three source screens and one already marked image, then removed the probe in worker.rs. Observed fewer menu selections and recovered contacts. Some small table entries and sidebar contacts still missed. A stricter single-word rule may lose rare names. No complete key for these inputs. npm test passed 12 Rust tests, 7 Python tests and the editor checks. Two optional native tests skipped by default. Ran scripts/check_samples.py separately, 72/72 with no unmatched suggestions on seven tuned fixtures. Built src-tauri/target/updated/debug/privacybro.exe.

P015 · 2026-12-26T15:01:06.8783432+02:00 · OpenAI Codex GPT-6 used PowerShell, web search for the SWIFT registry, Rust, Python, TypeScript, local OCR, Edge and WebView2. Added src-tauri/src/rules/banking.rs and integrated rules.rs, rules/names.rs, ui/image.ts, ui/main.ts and ui/strings.ts. Added fictional in-memory banking fixture and checks in worker/test_ocr.py, src-tauri/src/worker.rs and scripts/test.mjs. A local coordinate-only check on the prior marked bank image found two selected card masks and one selected IBAN without overlapping phone suggestions. No full answer key. Removed temporary diagnostics. Passed 14 native tests, 7 Python tests, editor checks and separate seven-fixture regression (72/72, zero extra masks). Built src-tauri/target/debug/privacybro.exe. Previous running build left open.

P016 · 2026-12-26T15:09:56.5078228+02:00 · Codex GPT-6 used PowerShell, TypeScript, Vite, Edge and Cargo. Updated ui/main.ts, ui/strings.ts, ui/style.css, scripts/test.mjs and README.md. Only low confidence appears as a badge and in the checkbox accessible label. Selection and detection rules unchanged. Frontend build, seven Python tests, Edge editor checks including bilingual labels and desktop debug build passed. Native test suite not rerun.

P017 · 2026-12-26T15:27:57.6302191+02:00 · OpenAI Codex GPT-6 used PowerShell, Python, OpenCV, Tesseract, local NER, Edge and existing Rust test executable. Updated worker/ocr.py and worker/test_ocr.py. Retried stacked rows in up to 24 crops, replaced misaligned heading tokens and corrected narrow phone prefix bounds. Original multiwindow image went from 1 to 3 wrapped suggestions and 10 to 12 emails. Checked OCR box positions. Small annotated crop alone yielded 1 email and 0 phones. No exhaustive key or exported pixel comparison for these inputs. All 8 Python tests, editor checks and 14 standard native tests passed. Both optional checks run separately, seven synthetic fixtures retained 72/72 with no extra masks. Worker-only change, restart required for running workers.

P018 · 2026-12-26T15:39:39.2782775+02:00 · Codex GPT-6 used PowerShell, local Playwright Edge, Rust test harness, Python and NumPy. Added scripts/holdout.mjs, scripts/check_holdout.py, test-only fixture selection in src-tauri/src/worker.rs, PrivacyBro-Holdout and PrivacyBro-Holdout.zip. Created eight synthetic layouts and fixed the browser ink key before running the unchanged scanner. Existing WebView2 files locked, so compiled tests separately in target/holdout. Ran twice with matching totals. Fully covered 66/69 by correct category. One partial email, one missed email and one IBAN partly covered as phone. Control produced two false alerts. Inspected layout overview and control. Verified all eight offline Review.html views in Edge and ZIP integrity. No independent human review recorded.

P019 · 2026-12-26T15:49:22.7338972+02:00 · Codex GPT-6 used PowerShell, Rust, Python, OpenCV, Tesseract, local NER, Edge and WebView2. Changed worker/ocr.py and test_ocr.py, src-tauri/src/rules.rs, rules/names.rs, rules/banking.rs, worker.rs test harness, ui/image.ts, main.ts, strings.ts, scripts/test.mjs and documentation. Built src-tauri/target/holdout/debug/privacybro.exe. Checked five source images using only coordinates and categories. Five visible two-line IBAN cells linked, nine tax cells classified, sheet tab and street false positives removed in examples. No full key on attachments. Passed 15 standard native and nine Python tests plus editor checks. Original regression 72/72 and newer set 66/69 unchanged (one IBAN and two email coverage issues). Address masking remains manual.

P020 · 2026-12-26T16:01:27.9228237+02:00 · OpenAI Codex GPT-6 used PowerShell, Rust, Python, Cargo, Edge and WebView2. Changed src-tauri/src/rules/context.rs, rules.rs, rules/banking.rs and rules/names.rs. Added bilingual label precedence and positioning, protections against order/network confusion, damaged IBAN grouping and email boundary handling. Checked earlier examples locally, corrected a sole proprietor tax-label regression and rechecked the affected image. No full answer key for attachments. npm test passed 17 native, 9 Python and editor checks. Separate native fixture scoring gave 72/72 on seven originals and 69/69 on eight newer images (previously 66/69), no unmatched suggestions on either. These are now tuned examples. Kept baseline outputs intact. Built src-tauri/target/holdout/debug/privacybro.exe.

P021 · 2026-12-26T17:39:43.1037894+02:00 · Codex GPT-6 used PowerShell, Rust test harness, Edge, Playwright Core, NumPy and Python. Added 10 synthetic PNGs with scripts/context-screens.mjs and scored with scripts/check_context.py using a test-only folder option in src-tauri/src/worker.rs. Frozen key 3c968ba23701a0b97d45b8993a33fe7e5ba3384067139a4ed52cf00dba8a2173. Compared hashes for rule and worker sources before and after. No tuning or OCR changes. In PrivacyBro-Context, 53/59 correctly classified and fully covered, 56/59 fully covered by any default mask, 14/26 control fields overmasked. All ten Review.html layouts loaded and toggles tested in Edge. No independent student review reported.

P022 - 2026-12-26T17:52:20.6816044+02:00 - Codex GPT-6 used PowerShell, Rust, Python, Tesseract, OpenCV, Edge and WebView2. Updated worker/ocr.py, worker/test_ocr.py, src-tauri/src/rules.rs, rules/context.rs, rules/names.rs, rules/banking.rs, scripts/check_context.py, documentation and PrivacyBro-Context/After. Added nearby label and column checks, numeric fragment recovery and UI exclusions. npm test including editor checks, 19 Rust tests and 10 Python tests passed. Three optional Rust checks ran separately including five earlier images without a complete key and a table with 14 wraps and zero large regions. Keyed screenshot coverage by category was 72/72, 69/69 and 59/59 across 25 tuned regression images with zero unmatched suggestions. Context improved from 53/59 correct and 12/26 controls clear to 59/59 and 26/26. Verified ten After review images and overlay toggles in Edge. Debug executable rebuilt in src-tauri/target/holdout/debug. These results do not measure unseen accuracy.

## P023 unseen layouts

P023 2026-12-26T18:04:50.8057733+02:00 Codex GPT-6. Generated 10 fabricated English and Ukrainian layouts with scripts/unseen.mjs, reusing the project's Edge rendering and pixel key procedure. Added a test-only folder choice in src-tauri/src/worker.rs and scripts/check_context.py (--unseen). No detector changes. PowerShell, Node, Edge, Python and Rust. 19 native tests passed, 3 optional tests skipped in standard run. Ran sample_boxes separately on the frozen set. Verified all 10 review images and overlay controls in Edge. First pass 41/51 fully covered by correct category, 47/51 by any selected mask, 13/30 controls clear. 28 unmatched selected suggestions, including wrong categories. See PrivacyBro-Unseen/RESULTS.md, Audit.csv, ANSWER-KEY.md, targets.json and Review.html. Synthetic stress cases with deliberately ambiguous IDs, no estimate of real-world frequency.

## P024 numeric context and masking

P024 2026-12-26T18:18:35.9200749+02:00 Codex GPT-6 used PowerShell, Rust, Python, Tesseract, OpenCV, Node, Edge and WebView2. Updated src-tauri/src/rules.rs, rules/context.rs, rules/names.rs, worker/ocr.py, worker/test_ocr.py, scripts/check_context.py and PrivacyBro-Unseen/After. Context uses adjacent labels and aligned identifier columns. Weak form borders no longer qualify as a table on a single wide heading. Targeted original-luminance OCR retries damaged card groups. Vertical bar checks distinguish barcode captions from phones. Added numeric role and barcode tests. No model training. Rebuilt debug app in src-tauri/target/holdout/debug. npm test passed (11 Python, editor and 20 standard Rust tests). Ran three optional native checks separately. Across four tuned synthetic suites, 72/72, 69/69, 59/59 and 51/51 targets were fully covered by matching default categories. No unmatched suggestions. Newest set improved from 41 to 51 correct and 13 to 30 clear controls. Prior context controls 26/26. Spreadsheet check 14 wrapped, zero large. Five local images processed without a full key. Edge verified all ten updated review pages and controls. Results are regression evidence only. Ambiguous labels and OCR errors can still cause misses and excess coverage.

## P025 complex layout evaluation

P025 2026-12-26T18:30:35.7381028+02:00 Codex GPT-6. Rendered ten new complex fictional English and Ukrainian interfaces in Edge with scripts/complex.mjs based on scripts/unseen.mjs. Corrected layout overflow before scanning. Test-only suite selection in src-tauri/src/worker.rs and scripts/check_context.py (--complex). Frozen targets SHA-256 125062a39734720d4f8c8bdcffb8d7a3bf4a41c9bb9482e6adca9425a2dafc37. No detector changes. PowerShell, Node, Edge, Rust, Python, OCR and NER. 20 standard native tests passed, 3 optional skipped in standard run. Ran sample_boxes separately. 70/83 fully correct, 74/83 fully masked under any category, 17/45 controls clear, 40 unmatched selected suggestions. Verified 10 review images and toggles in Edge and inspected mask coordinates. See PrivacyBro-Complex/Review.html, RESULTS.md, Audit.csv, targets.json, ANSWER-KEY.md and ten PNGs. Synthetic stress test only.

## P026 layout analysis and wrapped fields

P026 2026-12-26T18:45:00.5244898+02:00 Codex GPT-6. Used PowerShell, Rust, Python, OpenCV, Tesseract, Node, Edge and WebView2. Changed worker/ocr.py, worker/test_ocr.py, src-tauri/src/rules.rs, rules/context.rs, rules/names.rs and scripts/check_context.py. Added grid continuity checks, page and strip header combination, selective rereading of damaged banking fields, exact display name repeat recovery, cardholder geometry, numeric column cues and wrapped mailbox handling. No training or new dependencies. Built src-tauri/target/holdout/debug/privacybro.exe. npm test passed 21 standard Rust, 12 Python and editor checks. All three optional native checks ran separately. 45 tuned regression images scored 72/72, 69/69, 59/59, 51/51 and 83/83 by category. Zero unmatched suggestions. The three suites with individually labelled controls kept 26/26, 30/30 and 45/45 visible. Spreadsheet check reported 14 wrapped and zero large. Five prior images processed without complete answer keys. Verified ten After review images and toggles in Edge. The known complex suite improved from 70 to 83 fully correct and 17 to 45 clear controls. No unseen accuracy estimate. See PrivacyBro-Complex/After.

## P027 pixel verification

P027 2026-12-26T19:22:39.5936740+02:00. OpenAI Codex GPT-6 reviewed the project and Infomatrix guidance, then added scripts/check_exports.mjs and an optional --exports route in scripts/test.mjs. Replayed coordinate-only native detections through the built editor and checked all channels against independent row spans. Windows PowerShell, web, Node, TypeScript/Vite, Cargo, Python, local Tesseract and ONNX, Edge and WebView2. npm test passed 21 standard Rust tests (three optional skipped), 12 Python tests and editor checks. Reran the editor and Python tests after changing the runner. Ran sample_boxes separately through --exports. All 45 synthetic screenshots passed. Preview and decoded PNG matched the expected map at all 38,294,614 pixels. Masks covered 1,157,446 pixels, including 18 selected two-part detections. Eight images had no selected masks. Copy and Save received identical PNG bytes on every image. No detector or app changes. No new accuracy claims, native save or clipboard verification, or human review.

## P028 approximate name repeats

P028 2026-12-26T20:41:52.3137344+02:00. OpenAI Codex GPT-6 used PowerShell, Rust/Cargo, TypeScript/Vite, Node, Python, Tesseract, ONNX, Edge and WebView2. Changed src-tauri/src/rules/names.rs, worker/test_ocr.py, src-tauri/src/worker.rs, ui/image.ts, src-tauri/src/desktop_test.rs, scripts/test.mjs and README.md. Added unchecked spelling variants from high and medium multiword names and a bilingual sample. Fixed a Rust type mismatch during development. npm test passed 23 Rust and 12 Python tests plus editor checks. Three optional tests skipped by default. Ran sample_boxes separately via scripts/check_samples.py. All 72 targets on seven tuned screenshots remained covered with zero extra suggestions. A file lock interrupted the first build. Retried successfully after fixture scanning ended. Built src-tauri/target/holdout/debug/privacybro.exe. No OCR settings or model changes. No independent accuracy measurement.

## P029 approximate contact repeats

P029 2026-12-27T16:19:14.0480879+02:00. OpenAI Codex GPT-6 used PowerShell, Rust/Cargo, Python, NumPy, Pillow, local OCR and NER, Node, Playwright, Edge and WebView2. Added src-tauri/src/rules/repeats.rs and scripts/score_exports.py. Updated src-tauri/src/rules.rs, rules/names.rs, worker.rs, worker/test_ocr.py, scripts/check_exports.mjs, README.md and SAMPLE_RESULTS.md. Shared the P028 distance helper and limited new email and phone matches to unchecked suggestions based on stronger contacts. No OCR setting or model changes. Passed 25 Rust tests including two real OCR contact cards, 12 Python tests and editor checks. Three optional Rust tests skipped by default. Ran sample_boxes separately through --exports. All 45 tuned screenshots passed, 334/334 occurrences fully covered by category, 101/101 controls visible, zero unmatched and zero unchecked. All 38,294,614 pixels matched. Built src-tauri/target/holdout/debug/privacybro.exe. No independent accuracy estimate or human review.

## P030 mixed contact challenge

P030 2026-12-27T16:27:36.3220014+02:00. OpenAI Codex GPT-6 used PowerShell, local image preview, Node, Playwright, Edge, Cargo, Python/NumPy and the existing OCR and NER worker. Added scripts/challenge.mjs and PrivacyBro-Challenge. Updated test selection in src-tauri/src/worker.rs and scripts/check_exports.mjs, extended scripts/check_context.py and documented results in SAMPLE_RESULTS.md. Corrected layout spacing and control labels before locking targets.json SHA-256 44d2856324728a9d43e8edc0416b62c13be6aee45c76da74349ae034abb56ce4. Compared source hashes of all Rust rules and worker/ocr.py and people.py before and after. No detector edits. 25 native tests passed, three optional skipped by default. Ran sample_boxes separately. 50/78 targets covered by default, 67/78 including unchecked, 25/38 controls clear and 17 unmatched selected suggestions. Inspected overview and checked all ten embedded images and review switches in Edge. Synthetic first-pass evaluation only.

## P031 personal IDs and IBANs

P031 2026-12-27T16:46:21.7329785+02:00. OpenAI Codex GPT-6 used PowerShell, patches, Node, TypeScript/Vite, Playwright, Edge, WebView2, Rust/Cargo, Python and the existing OCR and NER stack. Updated src-tauri/src/rules.rs, rules/banking.rs, rules/context.rs, worker.rs, ui/image.ts, main.ts, strings.ts, worker/ocr.py and test_ocr.py, scripts/challenge.mjs, check_context.py, check_exports.mjs and test.mjs. Added separate passport and ID card labels, truncated display values, table headings and operational ID exclusions. Existing IBAN and tax detection tested. Created PrivacyBro-Identity and verified its ZIP with 19 entries. Frozen key c136532b681c24f0507eff4dcef5a275f8aafd8dd457b7c8b75edc1b4008ee60. Coverage went from 18 to 31, 35 and finally 36 of 36 after handling OCR label variants. All 24 controls clear. Verified both sets of ten review views. The earlier mixed challenge audit in PrivacyBro-Challenge/After matched P030 before the last Ukrainian label variant. 26 standard Rust tests passed, three optional skipped by default, sample_boxes run separately. 13 Python tests and Edge editor checks passed before the last label variant. Built src-tauri/target/holdout/debug/privacybro.exe. No full 45-image rerun or independent accuracy claim.

## P032 mixed contact repairs

P032 2026-12-27T17:00:13.2257893+02:00. OpenAI Codex GPT-6 used PowerShell, local image inspection, Rust/Cargo, Python, NumPy/OpenCV, Tesseract, ONNX, Node, TypeScript/Vite, Edge, Playwright and WebView2. Updated src-tauri/src/rules.rs, rules/context.rs, rules/names.rs, rules/repeats.rs, worker/ocr.py and worker/test_ocr.py. Compared crops and word geometry on the frozen challenge before adding bounded avatar and local phone retries. Adjusted operational labels, heading exclusions, roster and mailbox evidence, split address coverage and repeat handling. No model training or default reader changes. Extended scripts/check_context.py, check_exports.mjs and score_exports.py. Updated PrivacyBro-Challenge/After, README.md and SAMPLE_RESULTS.md. Baseline and private prompts remain separate. Repeated challenge audit matched. Verified both viewer modes, ZIP integrity for PrivacyBro-Challenge-P032.zip and Windows debug build src-tauri/target/holdout/debug/privacybro.exe. 28 standard Rust tests passed, three optional skipped by default. Ran sample_boxes separately through all seven suites. 14 Python tests and editor checks passed. Challenge improved from 50/78 to 57/78 default, 67/78 to 78/78 with suggestions, 25/38 to 38/38 clear controls, 17 to zero unmatched. All 65 known synthetic screenshots scored 427/448 selected and 448/448 with suggestions. All 163 controls clear and no unmatched suggestions. Compared 49,744,890 default pixels and 4,822,484 additional review pixels. No independent human sign-off or new unseen accuracy claim.

## P033 eight-category stress test

P033 2026-12-27T17:59:45.3473551+02:00. OpenAI Codex GPT-6 used PowerShell, Node, Playwright Core, Edge, Lucide, Cargo, Rust, Python, NumPy, local Tesseract and ONNX and local image inspection. Added scripts/stress.mjs, extended scripts/challenge.mjs and scripts/check_context.py, isolated the new fixture flag in scripts/check_exports.mjs and added a test-only folder selector in src-tauri/src/worker.rs. Fixed clipped layout and spacing before freezing the ten fictional PNGs and key 8103492ef92c6513ab29505f47b176b7cb34f9d43e7d525e8912ee5cc30bfcd3. Compiled tests and ran sample_boxes only. Verified 11 production code and model hashes and 11 fixture hashes before and after. No detector tuning. Correct-category full coverage 99/134 automatically and 118/134 including suggestions. Any category 103 and 124. 44/45 controls clear, 14 unmatched including 12 selected. Verified both score modes on all ten images and all 18 ZIP entries. See PrivacyBro-Stress and PrivacyBro-Stress.zip. No independent human review.

## P034 checkpoint

P034 paused. Codex edited src-tauri/src/rules.rs and rules modules, worker/ocr.py and scripts/check_exports.mjs. The local Rust and Python rerun on 10 synthetic P033 screens covered 108/134 by default and 129/134 with suggestions. All 45 controls stayed clear. Three unmatched suggestions remain. Resume with cases 04, 05, 08 and 09 in PrivacyBro-Stress/After/Review.html, then run all 75.

## P034 completed regression run

P034 completed 2026-12-27T20:11:28.6756179+02:00. On the ten frozen P033 screens, correct automatic coverage rose from 99/134 to 112/134 and coverage with all suggestions rose from 118/134 to 134/134. Clear controls rose from 44/45 to 45/45 and unmatched suggestions fell from 14 to zero. Results on the earlier 65 screens held at 427/448 by default and 448/448 with suggestions. All 75 together scored 539/582 and 582/582, with 208/208 controls clear and zero unmatched suggestions. The 43 damaged copies still require review.

OpenAI Codex GPT-6 used PowerShell, Rust, Cargo, Python, NumPy, OpenCV, Tesseract, ONNX Runtime, Node, Playwright Core and Edge. Updated src-tauri/src/rules.rs and rules/context.rs, rules/names.rs and rules/banking.rs, worker/ocr.py, worker/test_ocr.py, scripts/check_exports.mjs, README.md and SAMPLE_RESULTS.md. Added geometry checks for document columns, exact copies in aligned panels, mixed-script labels, operational IDs, roster names and bounded retries for contact and bank text. Added regressions for copy headings and fragmented plus addresses. No model training.

Verified 29 standard Rust tests including the native smoke test, 15 Python tests, editor checks, all eight sample_boxes suites, both viewer modes on all ten screens, the ten unchanged PNG hashes and key, 21 entries in PrivacyBro-Stress-P034.zip and Windows debug build src-tauri/target/holdout/debug/privacybro.exe. Three optional Rust tests were skipped in the standard run. Only sample_boxes ran separately. A temporary Windows build lock cleared after the focused audit finished.

## P035 final layout challenge

P035 2026-12-27T20:20:25.3718765+02:00. First pass on ten new fictional English and Ukrainian layouts. All eight supported categories appear in each. The P034 detector covered 100/135 under the correct category in both modes. Any-category coverage was 103/135 automatically and 107/135 with all suggestions. Clear controls were 31/37 and 30/37. Of 19 unmatched masks, 12 were selected. Only the video editor passed every field and control. Even after review, 28 fields retained exposed pixels, including nine on the skewed fax. These are synthetic coverage checks, with no export test or detector tuning in this milestone.

OpenAI Codex GPT-6 used PowerShell, Node, Edge, Playwright Core, Lucide, Rust/Cargo, Python, Pillow, NumPy, local Tesseract and ONNX, and local preview inspection. Added scripts/finale.mjs. Updated scripts/challenge.mjs, scripts/check_context.py and scripts/check_exports.mjs for fixture selection and isolation. Only the test folder selector changed in src-tauri/src/worker.rs. Verified the original source hash after reversing that test-only change in memory and normalizing line endings. Checked the production rules, OCR, name scorer and model hashes. Corrected grid flow before freezing the ten PNGs and key 819af37383020c7fff640f51397c16b330269f86a55ef95ed82f58814f8adeb0. Checked nonempty disjoint reference ink, ran sample_boxes, verified the hashes again, tested both viewer modes on every page and verified all 18 PrivacyBro-Finale.zip entries. No independent human review.

## P036 document recovery and 85-screen regression

P036 2026-12-27T20:33:33.8199285+02:00. On the ten frozen P035 images, correct coverage rose from 100/135 in both modes to 133/135 automatically and 135/135 with review. Two damaged names stayed unchecked. All 37 controls remained visible and unmatched masks fell from 19 to zero. The earlier 75 retained their previous scores. All 85 known synthetic screenshots together scored 672/717 by default and 717/717 with review, with 245/245 controls clear and zero unmatched masks.

OpenAI Codex GPT-6 used PowerShell, Rust, Cargo, Python, OpenCV, NumPy, Tesseract, ONNX Runtime, Node, Edge, Playwright Core and WebView2. Compared local crop recognition and box geometry against the fabricated key. Updated worker/ocr.py, worker/test_ocr.py, src-tauri/src/rules.rs, rules/names.rs, rules/banking.rs, rules/context.rs and scripts/check_exports.mjs. Changes cover skewed forms, small corroborated repeats, split plus addresses, mixed alphabets, field labels and operational identifiers. Updated README.md, SAMPLE_RESULTS.md and PrivacyBro-Finale/After. No training or new dependencies.

Verified the ten PNG hashes and original key, viewer modes on all ten pages and 21 entries in PrivacyBro-Finale-P036.zip. Passed 30 standard Rust tests, 17 Python tests, editor checks and the offline Windows debug build src-tauri/target/holdout/debug/privacybro.exe. Three optional Rust tests skipped in the standard run. Ran sample_boxes separately across nine suites. Edge compared 65,753,759 default pixels and 14,793,339 additional review pixels. No independent human review.

## P037 planning handoff

P037 planning 2026-12-27T20:36:53.8461023+02:00. OpenAI Codex GPT-6 used PowerShell and file editing to review local project instructions, source entry points and P036 results and prepare P037_HANDOFF.md. P037 proposes behavior-preserving refactoring before P038 text copying. No implementation changes or new test runs. P036 remains the verified baseline.

## P037 refactor for text reuse · December 27, 2026

The original plan is retained in [P037_HANDOFF.md](P037_HANDOFF.md). Following a screenshot from file or paste through the white-backed canvas, Tauri, the local Python worker, Rust and the review list revealed two places where future text editing would otherwise depend on pixels. Contact validation ran inside a loop over OCR boxes, and native image commands and pointer handling shared the UI entry point.

- Before changing matching, captured 85 value-free mask fingerprints from the P036 test executable. Added tests for repeated Ukrainian mailboxes with different OCR confidence, and identical digits in a mailbox, device ID, ID card and order ID. All 28 rule tests passed on the original implementation with these checks. The editor also passed the new zoom and continuation tests before extraction.
- Moved string matching to `rules/contacts.rs` and screen mapping to `rules/ocr_line.rs`. Kept raw mailbox exclusions for banking and phones so a trimmed or rejected candidate cannot expose a new numeric match. Tests check Unicode ranges, a simulated UTF-16 replacement of only the second occurrence, contextual numbers and the private display of a low-confidence tax number. Moved the existing rule tests to `rules/tests.rs`. Both extractions passed the Rust suite after correcting an extra slice reference caught by the compiler.
- Split the editor into screenshot session, canvas, native image calls and shared image functions. Kept startup, translations, review controls and shortcuts in `ui/main.ts`. Confirmed the Rust clipboard handlers already accept images. Left those commands, the worker, model configuration, thresholds, fixtures and original reports unchanged.
- Used the existing GNU toolchain and `src-tauri/target/holdout`. Windows sandbox startup failed, so local commands ran after approval review. While identifying the original test executable, launching the desktop executable with a test flag briefly locked the build. Closed that instance and confirmed the test list before proceeding.

`npm.cmd test` passed the TypeScript/Vite build, 17 Python tests, Edge checks and 37 Rust tests including the WebView2 sample. Three optional tests were skipped there. Ran `node scripts/test.mjs --exports "src-tauri/target/holdout/debug/deps/privacybro-c13c68e4b0b00be6.exe"` using the Cargo-reported test binary, including the optional sample_boxes test. All 85 mask fingerprints, default checkbox states and pixel checks passed. See [per-suite results](SAMPLE_RESULTS.md#p037-screenshot-regression). Rust formatting and Node syntax checks passed. With Cargo offline, `node scripts/cargo.mjs build` produced the Windows debug executable in the same target directory.

Remaining work includes deciding whether P038 should redact pasted text or extract screenshot text. Names, approximate matches, wrapping and spatial context still depend on OCR layout. No text command, native clipboard or dialog test, independent human validation, new accuracy estimate, packaging or clean-machine installation test was included.

## P038 editable plain text

December 27, 2026. The user chose the editable plain text workflow from P037. The first plan was an editable draft, a review of independent ranges, a preview and a deliberate clipboard write. The screenshot tab remains available and keeps its own in-memory session.

### Implementation

- The Windows text commands live in `src-tauri/src/text_commands.rs` and are registered in `main.rs`. Scan takes a string and returns positions, kinds and confidence tiers. No image decoding, Python worker, OCR or NER call is needed. The UI and Rust check the 100,000 UTF-16 unit scan limit. Embedded NULs can truncate Windows clipboard data and are rejected.
- `rules/text.rs` applies the P037 email, phone and labelled tax rules plus banking and document checks. It uses labels in the same line and leaves identified order and device numbers alone. A short label prefix bounds the work on long lines. The initial test of adjacent numbers in parentheses caught a merged phone match. The search copy now separates whole long numbers while preserving their offsets. The shared IPv4 exclusion moved from `ocr_line.rs` to `contacts.rs`. The banking check inspects the IBAN label suffix. The name rules expose existing English and Ukrainian helpers for capitalization, headings, familiar names and surname endings. A second pass looks for exact normalized name repeats. Rules can miss names and can mistake title-case phrases for people.
- Rust walks the ordered UTF-8 matches and converts their offsets to UTF-16 once. The original string remains unchanged. The editor displays one text node, so browser selection and highlighting use these same offsets. Pasted markup stays literal. High and medium detections start selected. Low suggestions are unchecked.
- `ui/text.ts` tracks original line endings separately because textareas normalize them. It validates boundaries, sorts active ranges and merges overlaps. For each selected interval it copies the untouched prefix and inserts four block characters. This avoids leaking the length of an individual value through the number of replacement characters. It leaves surrounding text intact. The output contains no recovery table.
- `ui/text-editor.ts` handles Edit, Review and Preview. A revision counter rejects late matches after edits. Selecting a new range with the pencil turns it into a manual redaction. A failed scan leaves manual review available. Copy is enabled in Preview with a selection and sends only the displayed output via `ui/desktop.ts`. The draft can be cleared separately. `ui/index.html`, `main.ts`, `style.css` and `strings.ts` integrate the two tabs, language controls, input routing and shortcuts.

### Verification on December 28, 2026

Resumed the interrupted build. On the prepared Windows checkout, npm.cmd test passed the TypeScript/Vite build, both Edge editor checks, 17 Python tests and 44 Rust tests including WebView2. Three optional Rust tests were skipped by the standard command. The separate December 27 export run exercised sample_boxes on all 85 fixtures. See [P038 results](SAMPLE_RESULTS.md#p038-regression-and-text-checks). The Ukrainian editor was also visually checked with fabricated text in Edge at 900 × 600. The clipboard was intercepted. No independent human test or clean-machine installation was performed.
With Cargo offline, node scripts/cargo.mjs build produced src-tauri/target/holdout/debug/privacybro.exe in the development checkout.

P038 user review, December 28, 2026. The user tried the text workflow and reported one low-confidence name suggestion in the fictional address “24 Example Street, Apartment 7” from the mixed-language chat. The exact highlighted span was not confirmed. Keep this example for future address testing. No detector change or independent rerun.

P039 baseline · December 28, 2026. [30 synthetic documents](PrivacyBro-Text-P039/RESULTS.md) with 90 exact targets and 36 keep controls frozen before running P038. Default 87/90, five false positives, 25/30 perfect. With all suggestions 90/90, ten false positives, 23/30 perfect. All errors involved names. Untouched text checks passed for 60 outputs. No detector or UI changes. Codex GPT-6 generated the fictional cases and labels, used PowerShell, Rust and Node to build scripts/text_benchmark.rs, scripts/check_text_benchmark.mjs and scripts/benchmark_text.ps1, tested the existing rules and TypeScript replacement function, checked results and packaged PrivacyBro-Text-P039.zip (34 entries). Repeat run confirmed totals. No UI or clipboard testing in this benchmark.

## P039 plain text name fixes · December 28, 2026

First, rerunning the previous detector on the frozen 30 documents reproduced the original report. All ten extra predictions involved names. Three true names were suggestions that started unchecked. The plan was to improve the context of a name and prevent incorrect matches from spreading through exact repeats.

Only the plain text detector in `src-tauri/src/rules/text.rs` changed in the app. Form labels support unfamiliar names. In chat, an unfamiliar capitalized word followed by lowercase prose has weaker evidence. Skipping that word before the repeat pass avoids a cascade of matches. A surname beginning with O and an apostrophe adds evidence. The detector also checks for numbered street phrases, ticket codes and common heading endings. This change does not add address redaction. A person with an unusual single name or a name resembling a heading can still be missed.

Tests include alternate names, a surname that is also a verb, a name that looks like a street and bilingual chat openings. All 47 standard Rust tests passed, including WebView2. Three optional tests were skipped in the standard run. The screenshot export suite runs sample_boxes separately. The 17 Python tests and both editor checks passed. The text scorer verifies the original fixture hashes and the TypeScript replacement function. Updated `scripts/check_text_benchmark.mjs` and `scripts/test.mjs` also check the actual editor output with intercepted native calls. See the [before and after comparison](PrivacyBro-Text-P039/README.md).

The first Windows build attempt encountered a shared file lock while the test harness was active. Retrying with offline Cargo after the scanner finished rebuilt src-tauri/target/holdout/debug/privacybro.exe. All 85 screenshot fingerprints and initial selections matched the reference. The [results](SAMPLE_RESULTS.md#p039-name-fixes-and-full-regression) include exact text counts and screenshot pixel checks.

P040 · December 28, 2026. [Unfamiliar text baseline](PrivacyBro-Text-P040/README.md). Froze 30 fictional documents, 82 sensitive spans and 52 controls before testing the unchanged P039 rules. Default 49 exact, 4 wrong categories, 29 exposed and 9 extra. All suggestions 69 exact, 5 wrong categories, 8 exposed and 23 extra. Both runs matched. All 60 formatting checks passed. P039 still scored 90/90. No fixes.

## P040 text fixes · December 28, 2026

The P039 detector reproduced the P040 baseline. Of the 33 default mismatches, 29 left a value visible and four hid a value as the wrong type. The goal was to use the context a reader sees when deciding what the same number means in different places.

The new Rust module `src-tauri/src/rules/text_fields.rs` reads short headings, inline keys and simple quoted or tabular columns. A heading expires after the next line and a table ends when a row has the wrong width. The detector in `rules/text.rs` keeps positions in the original string, including Unicode phone separators and Windows line breaks. It considers bylines, speaker and calendar fields, surname particles and other evidence for unfamiliar names. It also checks for titles and operational references. Four additional Rust tests use alternative fictional examples. Screenshot rules and OCR settings stayed unchanged.

The benchmark script now saves follow-up results separately. P039 output stayed identical. P040 reached 82 exact matches, with all 52 controls clear. Both editor checks passed, along with 17 Python tests and 51 Rust tests including the WebView2 smoke test. Three optional tests were skipped by the standard Rust command. The screenshot harness invokes sample_boxes separately. See the [comparison](SAMPLE_RESULTS.md#p040-fixes-and-full-regression). The parser assumes single-line table records. Names and headings can still be ambiguous, so manual review remains important.

The nine screenshot suites passed all 85 fingerprint and pixel checks. The Windows offline Cargo build produced `src-tauri/target/holdout/debug/privacybro.exe`. The separate P040 results ZIP passed a 37-entry content check.

## P041 · Unseen text evaluation · December 28, 2026

After tuning P040, the next question was whether the same rules can recognize sensitive data in new contexts. I used 120 new fictional documents with 313 targets and 187 controls. The plain texts and labelled answer key were frozen before running the detector. Twenty documents have no sensitive spans. Each case has its own scenario. The author knew the previous failure modes and deliberately varied headings, names, scripts, spacing and misleading numbers.

Codex added suite selection in scripts/benchmark_text.ps1 and scripts/text_benchmark.rs, scoring in scripts/check_p041.mjs and shared browser checks in scripts/check_text_previews.mjs, scripts/test.mjs and scripts/check_text_benchmark.mjs. The benchmark separates exact recognition, complete coverage, partial masking, exposure, wrong categories and extra predictions. No application or detector changes.

The [P041 report](PrivacyBro-Text-P041/README.md) shows 65 of 100 positive documents with at least one default exposure. Names made up 85 of 97 exposed spans. Six passports were missed even after selecting every suggestion. P039 and P040 still scored 90/90 and 82/82. The replay matched all P041 predictions. Edge verified the selected output for 120 new documents and both older sets, with native commands intercepted. The 17 Python worker tests passed. No new screenshot run in this text milestone. Next priorities are name boundaries, missed passport contexts and false phone matches on identifiers.

P041 method review. A breakdown of the original frozen predictions showed 186/194 high-tier predictions were exact, 26/52 medium and 59/124 low. Within medium, names were 19/22 exact and phones were 7/30. The current editor selects both high and medium by default. Confidence tiers are rule decisions, not calibrated probabilities. A candidate experiment would evaluate phone context separately from person recognition, with a fresh test set kept out of tuning. No app changes or new model run.

## P042 · Local AI comparison · December 28, 2026

The first step was to measure how much the existing local person recognizer contributes before changing any application code. The benchmark checks frozen fixtures, invokes the current Rust text detector and reuses worker/people.py with CPU inference. A full-document pass keeps more text around a name. A second pass uses the screenshot worker's own short chunks and capitalization gate on text tokens. The model identifies people, places, organizations and dates. Only people correspond to a current redaction category.

The main hybrid preserved the defaults and added model names when both sources agreed or all words passed a fixed 0.90 threshold. It added 52 exact names but also three unrelated masks and nine partial matches. Requiring exact agreement on every name avoided all name errors but lost 18 correct default names. As a follow-up, preserving the defaults and confirming only optional names added 40 correct matches without any additional errors here. All 40 came from P041. This exploratory finding needs a fresh test set. Phone false positives need a separate method.

The benchmark in scripts/benchmark_p042.py and [comparison](PrivacyBro-Text-P042/RESULTS.md) are separate from the desktop app. Rebuilt the rules harness, verified all three frozen text sets, checked P041 rules against recorded predictions and reran the eight comparisons. All 180 documents returned model status from the image worker scorer. The independent Node check reproduced exact, coverage and extra counts and verified 1,440 direct replacements with ui/text.ts. No screenshot, native clipboard or browser workflow was run in this experiment.

## P042 implementation · December 28, 2026

The earlier experiment suggested two distinct changes. Use the local person recognizer to confirm uncertain names. Use the meaning of nearby fields to distinguish numeric references from phone numbers. The pre-change scanner was replayed against all 180 documents and its default and all-suggestion output matched the original P042 experiment.

The desktop now checks for optional person matches after running Rust rules. When needed, it sends the draft over a private pipe to an isolated local Python worker that reuses the installed people model. The worker returns only UTF-16 boundaries. Only an exact match for both boundaries promotes a low-tier name to medium. No model-only span is added. Workers share the pipe implementation but have separate processes and model instances. No OCR runs on a pasted draft. If the request fails or exceeds 15 seconds, the text scanner retains all rule matches. The model runs on at most eight overlapping windows of 512 tokens, with 48 tokens of overlap. The rules still check the entire draft. Drafts and model inputs stay in memory.

Nearby numeric labels can identify a passport, personal ID or tax number before the phone fallback. Direct contact cues take priority. Strong evidence for operational fields such as barcodes receives a score of −6 and weaker labels such as a generic reference receive −3. Grouping, parentheses, a domestic prefix and card evidence can raise that score. Candidates at −4 or less are removed, and other negative scores go to optional review. The weights are hand-set decisions, not estimated probabilities. Labels can be misleading, so users still need to check the preview.

[Before and after](PrivacyBro-Text-P042/AFTER.md) gives the results by category and case. Numeric context increased exact defaults from 384 to 396 and reduced extra predictions from 27 to four. AI confirmation added another 40 exact names with no further extras. All 180 documents were rescored repeatedly. The script verifies every previously covered target position and exact match in default and all-suggestions modes. The original model experiment can be replayed from the frozen rules-before.json. No new holdout was used.

Passed 57 standard Rust tests, including WebView2, exact promotion and rules fallback. Three optional tests were skipped in the standard run. The screenshot command invokes sample_boxes separately. The 17 OCR worker tests and four new text worker tests passed, including overlapping windows, UTF-16 offsets, budget limits and all 180 model outputs. Browser tests passed for both editors, 180 text previews, 146 intercepted copies and 34 disabled Copy buttons. Direct TypeScript replacements agreed in all 360 cases.

All 85 screenshot fingerprint, coverage and pixel comparisons passed. See the [full regression](SAMPLE_RESULTS.md#p042-implementation-and-full-regression--december-28-2026). The offline Windows development build succeeded at src-tauri/target/holdout/debug/privacybro.exe.

P043 · December 28, 2026. Froze 120 new fictional documents with 262 target occurrences and 166 controls. Added P043 selection to scripts/text_benchmark.rs, benchmark_text.ps1, check_p041.mjs and test.mjs. No application changes. [Results](PrivacyBro-Text-P043/RESULTS.md) reproduced on repeat. Rules alone found 158 exact. Local AI added 40 exact, two partial and one extra. Edge verified 120 previews, 105 intercepted copies and 15 disabled Copy controls. All 240 direct replacement checks and 17 Python tests passed. No new screenshot run.

## P043 fixes · December 28, 2026

The initial P043 scan reproduced 32 extra default predictions, including 25 phone and four card guesses. The previous 180 results also replayed exactly before changes. A number alone cannot distinguish a reference from a personal contact. For this pass the detector looks for a role in the nearest clause, examines up to six nearby words and stops at field separators and intervening values. The same roles apply to headings and structured columns. An explicitly separated label after a number can also supply its role. A confirmed passport series and digits can match an unlabelled copy with different spacing. Normalization is for comparison only. The editor keeps original UTF-16 positions.

The text rules also recognize additional forms of names, including initials and separate JSON fields. Testing caught two problems during development. A following phone field was used to classify a preceding reference and a chat role was taken as a person's introduction. The parser now distinguishes a quoted caption from a new field and handles that chat role separately. Added Rust regression cases for those boundaries, labelled repeats, corrections and punctuation. The AI weights and confirmation threshold are unchanged.

The [300-document comparison](PrivacyBro-Text-P043/AFTER.md) checks exact matches and character coverage in both modes and compares against the saved P042 predictions. No previous exact match or covered target character was lost. P043 has now informed development. New structures, misleading labels and unfamiliar names can still cause errors.

Final checks passed for 60 Rust tests (three optional skipped), 17 Python worker tests, 600 direct replacements, 300 browser previews, 246 intercepted copies and 54 disabled Copy checks. The Windows debug build succeeded. Native clipboard actions were intercepted. No screenshot suite was requested or rerun in this text milestone.


## 2026-12-28 · Repository backup through P043

Prepared a source snapshot through P043. Git preserves file bytes across Windows checkouts because the benchmark verifies hashes. See the fresh Windows setup in README.md for restoring dependencies and model files. P044 is paused.

## P044 · Unfamiliar names and numerical contexts · 2026-12-29

Extended the text benchmark harness for a [P044 baseline](PrivacyBro-Text-P044/README.md) against the unchanged P043 app. Froze 120 new texts, 172 sensitive occurrences and 172 harmless controls before scanning. Default selections left 31 of 100 positive documents exposed. Of 65 unrelated masks, 51 were phone predictions. Unfamiliar names accounted for 29 of 34 exposed occurrences. No detector fixes were made.

Verified repeat predictions, independent coverage counts, 240 direct substitutions, the frontend build, 17 Python OCR tests, 120 Edge previews, 103 intercepted copies and 17 disabled Copy states. Reproduced the existing 300-text P043 comparison. Checked the offline review filters and verified all 126 archive entries. No screenshot benchmark or native clipboard test in this milestone.

## P044 · Numerical context and name boundaries

P044 separates numeric shape from the decision to select a mask. The scanner compares nearby contact, payment and operational wording within each field. It handles more table separators and short modifiers around document labels. A disputed reference can stay unchecked even when its digits pass a card checksum. Clear order fields remain excluded. International names can now include particles, reversed order, initials and compound surnames. The editor warns in English and Ukrainian that unchecked suggestions stay visible.

The [frozen comparison](PrivacyBro-Text-P044/AFTER.md) reproduced twice with no lost exact matches or coverage in either mode. The 420 synthetic texts improved from 814 to 878 exact default matches out of 919. Twenty-eight still expose some information. The six remaining P044 misses are all optional names. Sixty of the 65 original P044 extras moved to unchecked. The remainder disappeared from the suggestions with those exact spans and labels. The tradeoff is an additional review burden, especially with unlabelled numbers.

Checked 840 direct substitutions and independently compared covered character positions. The Windows test run passed the build, 17 Python tests, editor flows, WebView2 smoke test and 65 Rust tests with three optional checks ignored. Edge verified 120 default previews, 97 default intercepted copies, 23 disabled Copy states and 78 individual opt-in previews and copies. No native clipboard call was made by the benchmark. Screenshot rules were unchanged and the full 85-image corpus was not rerun.

## P045 · Screenshot confidence

Used P044 numerical evidence for OCR candidates while preserving explicit form fields, table geometry, split lines and document masking. Context can move disputed numbers into review. Unchecked card guesses cannot seed automatic copies. Name detection shares surname particles with the text scanner and uses adjacent word boxes for initials and multipart surnames. No UI or OCR model changes.

An initial trial downgraded a genuine signature number and changed another existing mask. OCR can leave an incomplete phrase alongside a number. The revised rule requires conflicting evidence before downgrading an otherwise plausible contact for that reason. All 85 baseline fingerprints then matched. The [eight new tests](SAMPLE_RESULTS.md#p045--screenshot-confidence) improved from 11/12 to 12/12 targets fully covered, and from ten to zero extra automatic masks. The editor passed all ten individual opt-ins and reversals. All 420 plain text predictions and the P044 report reproduced. Windows tests passed with 17 Python tests, 68 Rust tests and four opt-in Rust checks omitted by the normal run. The screenshot benchmarks ran two of those separately.

## P046 · Screenshot baseline

Generated 30 fictional screenshots across ten layout families. Froze PNGs and labels before running the P045 production scanner twice through a Rust harness. Both runs agreed. Eight screens passed by default. The score requires full pixel coverage by the correct type. No detector edits. The local review illustrates the predicted coordinates.

## P046 · Screenshot improvements

The initial 30-scene benchmark exposed three problems. Numbers lost their labels across OCR blocks, names lost parts at punctuation and some text boxes appeared to clip letters. The goal was to cover every sensitive value and leave unrelated fields visible. The existing checkboxes, plain text workflow and local models stay in place.

The Rust detector now checks where a short heading sits relative to the whole group of digits and looks for intervening text. It can borrow a label from the left when the label is in a smaller font. It also uses the text detector’s field vocabulary to distinguish personal numbers from references. A first trial lost a damaged phone suggestion in a signature. A tax caption in another panel overlapped the number by four pixels vertically. The weaker overlap test now requires a nearby label. A separate test guards this case.

For names, the detector considers surname-first lists, pairs of initials, particles, hyphenation and adjacent family names. It checks spacing, local labels and the existing person scores. An early pass covered 49 of 50 values. Checking the geometry of paired initials recovered the remaining case where OCR interpreted an initial as a digit. Sparse forms with at most two recognized lines and multiple pairs of aligned text regions can trigger up to 16 single-line retries. The default OCR language data and model settings remain unchanged.

The worker checks for connected strokes crossing an OCR word boundary on a stable background. It sends only the extra coordinates alongside ordinary OCR. Rust expands a selected or optional mask only on edges where ink escapes its existing padding. An extra one to three pixels depend on character height. This applies to wrapped masks too. Layout and repeat matching still use the original boxes.

We audited the original scoring separately. Labels and values can share pixels inside a CSS line box. A second rendering hides all values without moving any labels. Comparing the renderings isolates the value strokes. Both metrics and every original benchmark file are preserved in the [comparison](PrivacyBro-Scenes/AFTER.md). The examples were used during development and need independent review.

The final Windows run reproduced the masks for every earlier screenshot. All 85 P036 images matched their fingerprints, the eight P045 probes passed and all 420 text predictions reproduced. On the 30 new images, default strict coverage rose from 33 to 41 of 50 under the original measure and from 40 to 50 with isolated value ink. All 40 controls stayed clear by default. Selecting every suggestion would cover 29 of them. See the [full test record](SAMPLE_RESULTS.md#p046--screenshot-improvements) and [offline viewer](PrivacyBro-Scenes/COMPARE.html).

## P047 · Unseen screenshot baseline

Froze 30 PNGs and their value-only labels before scanning. The unchanged P046 scanner covered 39/50 fields fully, 4 partly and missed 7. It left 23/40 controls clear and added 21 extra masks. Eight of 30 screens passed. Names accounted for ten of the eleven incomplete fields. Selecting all suggestions covered one ID under another category and left only four controls clear. Rebuild with scripts/benchmark_frontier.ps1 and run `.venv/Scripts/python.exe -B scripts/frontier.py --verify` on the prepared Windows checkout. No fixes applied.

## P048 · Generalizing the P047 fixes

The first plan was to separate what a number looks like from what it represents. A valid card checksum can occur in a serial number. The rules now combine units and identifier types with nearby subjects. In screenshots they compare alignment, gaps and intervening cells, including captions on the right or below. A clear measurement can remove a false suggestion. Ambiguous references still need review. Explicit personal labels and international dial prefixes carry stronger evidence.

The first Frontier attempt reached 47/50. Later iterations grouped initials, surname-first forms, particles and suffixes using word positions, Unicode case, structured name keys and local person scores. A damaged letter is tolerated only with supporting evidence. Two OCR passes sometimes began at the same pixel but disagreed about the last word. Preferring a longer high-confidence group recovered the missing suffix. Window controls and status labels helped distinguish headings from names.

The final [results](SAMPLE_RESULTS.md#p048--numerical-context-and-international-names) cover 153 screenshots and 420 texts. The scanner kept the same OCR configuration and local model. Misaligned captions can still hide a real contact from suggestions. A name in an app title, scripts without uppercase letters, uncommon suffixes and short connectors remain risks. More unfamiliar layouts and a human check are needed.

## P049 · Text suggestion review

We separated false text suggestions from selected masks and partial hits. Most false names were capitalized phrases such as titles, places and field labels. Reference numbers, codes, coordinates and measurements can have the same shape as phones or satisfy a payment checksum.

An early filter dropped four real name matches. In particular, a destination can be a person, and the local model sometimes classifies a true name as an organization or location. We now confirm exact model ranges before checking unconfirmed pairs for caption, address and list structure. If inference fails, the original name suggestions stay available. A roster name next to a contact is protected. Numerical checks are restricted to optional phone and card candidates and use the closest clause, field role and formatting. Generic case and trace labels remain ambiguous.

The [comparison](PrivacyBro-Text-P044/P049.md) records 181 → 66 false suggestions with unchanged target coverage. Tightening a language rule can still conceal a real suggestion in unfamiliar prose. New independent examples should include names shared with places, mixed languages and operational records with embedded contacts.

## P050 · Fresh text challenge

We tested whether the previous suggestion filters generalize to different texts. The plan matched the P044 language split and added role conflicts, bilingual bylines, structured records, payment lookalikes and 20 negative documents. P050 freezes the examples and answer key before inference. The unchanged scanner recovered ten more fully hidden values with optional selections, while introducing 48 extra masks. [The scorecard](PrivacyBro-Text-P050/RESULTS.md) separates partial masks, complete misses and category errors. No rule changes in this milestone.

## P051 · International names and text suggestions

First reproduced the frozen predictions for the previous 420 documents and the 120 new ones. A leading verb or role could take the place of a surname. Added context checks before grouping words, extended compound and inverted names, and used column headings to distinguish people from places. Checked object roles separately for each occurrence because a street and a person can share a spelling. Used field and measurement context to separate contact numbers from operational values.

The first combined pass improved exact matches but retained five default extras. Reviewing strong object cues and unconfirmed lists reduced default extras to zero. The [540-text comparison](PrivacyBro-Text-P050/P051.md) checks exact categories, boundaries and every previously covered UTF-16 position in both modes. It also checks 1,080 TypeScript replacements. No OCR tuning. A separate blind evaluation is still needed, especially for ambiguous titles and languages beyond English and Ukrainian.

## P052 · Performance baseline

The aim was to locate delays before changing OCR defaults. An isolated release-mode scanner build times production calls, with extra clocks in copies under .checks. The first invocation of each expensive component is measured separately. Verified all 540 text predictions against P051 and required the model on all 153 screenshots. Screenshot accuracy was not rescored. Image preparation and OCR took 174.82 of 193.40 warm screenshot seconds. Next, profile supplemental passes and measure the coverage impact of any proposed change. See the [P052 report](PrivacyBro-Performance-P052/P052.md).

## P053 · Scanner optimization

First profiled the previous scanner with a fresh paired baseline. Switched RGB channel reductions to OpenCV, ran the geometric form check alongside page OCR and kept Tesseract calls in order. An attempted raw image handoff changed 25 screenshots and reduced full default coverage from 784 to 774 of 829 fields. Restored the original Pillow handoff and reran the suite. For longer text, Rust now sends optional name ranges to the local worker so it can skip windows that cannot affect a candidate or its immediate neighbours. This preserves the original tokenization, window overlap and eight-window limit. Text inference uses up to four CPU threads based on available logical processors. Screenshot scoring retains two threads. See the [P053 comparison](PrivacyBro-Performance-P053/P053.md).

## P053.1 · Scanner lifecycle modes

P053 measured first-use delays. P053.1 moves worker initialization off the UI thread and adds a readiness acknowledgement without sending a document. Balanced preloads at app launch and releases idle workers after 15 minutes. Performance keeps workers available. Memory Saver releases them after each scan. Active calls retain their worker references through mode switches. Only the preference is saved. This milestone does not enable Windows auto-start or a tray process. See [scanner settings](README.md#scanner-settings).

## P053.2 · Shared local model

P053.1 kept two copies of the same name model after preloading. Text and image scanners now share a locked process handle and a single model session. The worker recognizes PNG and UTF-8 requests and restores OCR token limits after text requests, including errors. Text-only use on demand avoids starting OCR. Loading the vocabulary after graph initialization lowered the temporary peak for Memory Saver. Balanced remains the default with a 15-minute idle timeout. Scans that need a busy shared worker wait for their turn.

An experiment disabling ONNX buffer reuse reduced memory further but gave no clear speed benefit. Kept the normal allocator. The main before and after runs were separated by several hours. Added alternating independent and shared scans to help distinguish worker ownership from changes in system load. See the [measurement report](PrivacyBro-Performance-P053.2/P053.2.md) for the methods and limitations.

The WebView smoke test left its 75-second watchdog active after success. Two longer Rust runs exited with code 2 during later tests. The smoke test now cancels and joins its watchdog when the event loop returns. The timeout still protects against a stalled window.

The frontend build, 23 OCR tests and Edge settings and editor checks passed. After the watchdog fix, the Rust suite passed 83 tests with 5 ignored. The memory test passed separately. All 5 text worker tests passed and the Windows development executable rebuilt successfully. No installer or clean offline installation was tested.

## P053.3 · Screenshot latency

A small thread-limit experiment was inconclusive. Kept the original OCR settings. For images up to six megapixels the existing background thread prepares spreadsheet, note and contact geometry while Tesseract reads the page. Once page text is available, a warm model can score an isolated snapshot while OCR checks small regions. Only identical word groups reuse scores within that request. Each scoring pass has a 2,048-token limit, so changed groups can add work. Reader order, final token accounting and mask rules remain unchanged.

The preloaded scanner processed 153 synthetic screenshots in 230.34 seconds, down from 262.07 seconds (12.1%). Median time fell from 1,532 to 1,400 ms and P95 from 4,004 to 3,227 ms. 119 images were faster. Every mask matched P053.2. The same pixel scores apply, with 784/829 default targets, 829/829 with suggestions, zero default extras and 27 optional extras. [Matched timing report](PrivacyBro-Performance-P053.3/P053.3.md). All 25 OCR tests and 5 text worker tests passed, including checks for changed context, token limits and separation between requests. No new desktop memory or cold-start measurement.

## P053.4 · Screenshot speed

Published and verified P053.3 at 222e8cc before starting. The goal was a warm median below one second with identical masks. Disabling inversion changed full-page recognition on six of 16 probes, so automatic inversion stayed enabled. Direct grayscale input with an explicit 96 DPI matched those probes. The previous raw-byte experiment in P053 had changed results. This time the release scanner checked every mask before accepting the change.

At four or more selected contact crops, a second English reader can help on the existing layout thread. Selection order, retry limits and merge order are unchanged. A busy thread can leave the original reader to finish the work. The optional reader can add memory until worker eviction. For document labels the English fallback can run alongside the bilingual read, with the bilingual result retaining priority.

In an alternating run of 153 synthetic screenshots, the preloaded median changed from 521.34 to 512.71 ms and P95 from 1,525.06 to 1,443.21 ms. Total time fell from 102.86 to 98.39 seconds. The slowest scan increased from 2,481 to 2,536 ms. 122 scans were under one second before and 128 afterwards. All mask locations, categories, tiers and continuation boxes matched the saved baseline. [Full timing report](PrivacyBro-Performance-P053.4/P053.4.md). All 27 OCR and 5 text worker tests passed. No new memory, startup or installer test.

## P054 · Windows region capture

The aim was to make protected capture available while another app is open. Rust registers one available Windows shortcut and hosts the tray. A disposable transparent WebView converts a drag in either direction to fractions of its viewport. The backend maps them to physical screen coordinates, hides the overlay, waits for the compositor and reads the selected pixels into a top-down bitmap. Capture is limited to 24 megapixels and 16,384 pixels on each axis. The capture remains in memory.

Quick Review starts with the existing default checks. Automatic covers all suggestions. Incomplete model checks, scan errors and zero selected masks require editor review. Manual and Open editor transfer the PNG in memory to the existing editor for a fresh scan. The previous window can regain focus when copying completes. The scanner preference and the new workflow preference remain independent. The tray menu is English. The settings, picker and preview support English and Ukrainian.

Verified the frontend build, 27 OCR tests, Edge settings, capture and both editor suites. The Rust suite passed 86 tests with six ignored. The isolated Windows tray and WebView2 capture test passed separately. It used a synthetic region and intercepted final copy. A separate GDI test used a memory bitmap. Physical key presses, real desktop capture, clipboard replacement, focus restoration and mixed-DPI monitor layouts still need live review. No fresh installation or packaging was tested.

## P054.1 · Windows startup

The development binary had the Windows console subsystem (3). The rebuilt executable uses the GUI subsystem (2), verified in the PE header. Rust test binaries retain console output. No interactive launch was performed.

## P054.2 · Clean region selection

The previous picker hid its WebView and then sampled the live desktop. The user reported that the measured dimensions and green selection edges appeared in the image. The new picker takes a clean in-memory frame before any selection UI appears. It draws a crosshair, a dimmed exterior and a thin white guide outside the crop. Mouse moves invalidate the strips swept by the two moving edges. The original bitmap is the only source of pixels for the PNG.

A dedicated thread runs the Windows picker while a hidden preview WebView initializes. A one-shot handoff sends the selected PNG, an error or cancellation. Full desktop frames are never sent to the WebView or OCR worker. Two temporary 32-bit surfaces need about 16 MiB at 1080p and 63 MiB at 4K, before crop and encoding buffers. Losing focus or changing display configuration cancels the selection. The shortcut, workflow choices and detection logic remain unchanged.

## P054.3 · False positives in performance tables

The person model assigned high scores to two interface labels. A separate experiment showed that joining short numbers across aligned columns could produce a phone suggestion. The new screenshot rule requires a row of at least three percentages and repeated aligned rates below it. It checks the shape of a group heading with a count or a footer toggle with an icon. It also skips weak unlabelled phone candidates that span two matching columns next to a rate unit. No application or label blacklist is needed.

The rule can miss cropped tables or unfamiliar units. An unfamiliar single name with a count in a similar layout could still be mistaken for a heading. Keep reviewing captures. OCR settings, pasted text and the model are unchanged.

## P054.4 · Empty table cells in screenshots

Bilingual OCR switched scripts in a results column. The local model scored one cell as a person, and the repeat pass propagated that decision to another row. The screenshot name detector now excludes isolated English and Ukrainian missing-value labels before matching names or repeats. A small set of Cyrillic OCR substitutions is accepted only when a neighboring row in that column confirms the placeholder spelling. Multiword names stay eligible. A crop without a clear reference cell can still produce an incorrect suggestion. A standalone name identical to a placeholder may be missed. Text mode and the model are unchanged.

Two Windows instances were active. The requested restart closed both and launched one rebuilt instance. The build and regular tests used the existing project tools.

## P055 · Everyday screens without private data

Measure unwanted masks on ordinary interfaces independently of recall on sensitive examples. The Everyday suite contains 15 layout families with two tasks each, rendered in English and Ukrainian. The app and website groups each contain 30 screens. The suite includes light and dark themes. Authored content and reserved example domains keep the test offline. Every expected target list is empty. PNG hashes freeze the exact test inputs.

The draft run had 40 detections. A review found misaligned column headers in the resource tables. The final renderer aligns the columns and disables GPU rendering. The final images were scanned twice with the same detector. The two runs matched exactly. Results retain only file identifiers, model status, mask geometry, types and tiers. Quick Review selects high and medium confidence masks by default. Automatic includes low confidence suggestions. Neither the product nor the original 153 positive test images changed.

The interactive gallery supports filtering by surface, language and detection status, viewing original images and zooming in on overlays. A headless Edge check verified offline loading of all 60 images, filters, overlays, zoom, Escape, the close button and narrow-screen width. Related examples share layouts, so comparisons are descriptive.

## P056 · Distinguishing interface labels from people

The user suggested distinguishing UI headlines from names. On the P055 screens the model sometimes assigned near-certain person scores to labels. Exact repeats could then propagate an error across several cards. Raising the global threshold would also affect real people.

The screenshot detector now checks surrounding cells before a single token can seed repeated names. It uses local text height to compare row and column alignment. Examples include dates with file sizes, a time column with status values, numerical comparisons, repeated badges, checklists and settings controls. The rules preserve separate evidence such as inline labels, participant headings, recognized name forms and adjacent email addresses. A generic Name heading in a file or resource table can describe items. A currency amount with a decimal rating and a parenthesized review count is excluded from weak unlabelled phone matches.

The targeted replay initially removed 33 of 43 masks. Handling OCR gutters, damaged icons and missing table cells removed the remaining ten. The full check then rescanned all input images. The new tests include the same token as a timetable heading, a labelled person and an entry in a scheduled row. The tests also cover repeated names near participant labels, a full name on a card and numeric lookalikes.

The negative set guided development. The results measure regression behavior on these fixtures. Unfamiliar single names in strongly structured layouts can still be missed. Cropped headers may leave too little context. The pasted-text rules, OCR defaults and pretrained models did not change.

## P057 · Browser controls and social context

The user's field test exposed false names in browser controls and incomplete or duplicate boxes. The screenshot name pass now treats an action beside window controls and an acronym next to a mode selector as interface evidence before exact repeats. A real byline can contain initials, so summary attribution requires additional evidence. An action followed by a full name stays eligible for protection.

The editor distinguishes usernames, numeric link fragments and publication credits. Timestamped or labelled handles are selected by default. Ambiguous standalone mentions are suggestions. A matched numeric conversation link retains its protection level under Link ID. Publication metadata can identify an author or channel without establishing whether a person's identity is safe to disclose. Existing byline masks keep their confidence level.

Overlapping OCR readings of names on one line use the union of their bounds with the stronger tier. The OCR edge check can follow closely spaced uppercase strokes after a clipped word until a gap. It cannot recover a completely missed name and may overextend if spaces are unusually narrow. Search titles, avatars and public figures are not automatically exempt. No pasted-text or model changes were made.

## P057 fresh benchmark of 100 screenshots (2026-12-31)

The goal was to measure nuisance masks on new everyday screens after P057. Four different tasks per layout provided 50 app and 50 website scenes, split evenly between English and Ukrainian in each group. The renderer checked layout and froze PNG hashes before scanning. No PNG hash was duplicated internally or shared with the previous 60 fixtures. Only the new set was scanned. The benchmark retained category, confidence tier, geometry, fixture ID and model status. Recognized text stayed in memory.

The unchanged local scanner found 54 masks on 34 screens, with 50 masks selected on 30 screens in Quick Review. An independent recount agreed. Spot checks showed product and filter labels on a Ukrainian storefront marked as names and a sequence of squares in a code comment marked as a phone number. Offline Edge checks covered 100 loaded images, filters, zoom, overlay visibility, Escape and narrow layout. See [the frozen report](PrivacyBro-P057/README.md).

## P058 | Context for everyday screenshots (2026-12-31)

P057 marked 53 ordinary labels as names and one numerical example as a phone number. The screenshot rules now check nearby metadata before accepting a candidate as a source of repeated names. Repeated item ratings, units, navigation groups, column headings, timestamps and form controls can explain why a capitalized label appears. Person fields, recognizable name forms and neighboring contact information take priority. A regular sequence of small numbers in a code comment can be excluded from weak phone candidates. A numeric placeholder after a phone or ID label no longer creates a second username box. A recovered phone expands to cover both previous rectangles.

The first focused pass removed 35 of 54 false positives. A subsequent full run left two shopping labels and dropped one real name on a synthetic dispatch board. The country and area codes resembled review metadata. The final version distinguishes phone punctuation from ratings and protects a name above an aligned email. Added Rust counterexamples include contacts, menu items, numerical series, mode selectors, usernames, area codes and forum metadata. These changes affect screenshots only. The Windows development build succeeded. No running instance was restarted.

The same 100 screens were used for development and regression. The next generalization check should reserve previously unseen layouts and pair clean examples with versions containing synthetic personal data. Investigate recurring patterns before changing the detector.

## P059 | New UI layouts and independent checks (2026-12-31)

The owner asked to track precision, recall, F1, speed and memory while reducing false positives on fresh screenshots. The generator produced 20 layout families with five variants each. The 80 development screens included dashboards, flight boards and color palettes. Four whole layouts were reserved for the first evaluation after tuning. The fixed PNGs were checked for duplicate hashes against both previous clean sets. No private values or OCR transcripts are stored in the results.

P058 produced 53 false positives on the 80 development screenshots. A first replay removed 47 of them. Further tests used repeated sample text, OCR errors in short units, and alignment between headings and values to resolve the six remaining cases. The new Rust checks look for supporting interface structure before a candidate can seed repeated name masks. For example, a destination column requires aligned clock rows and a matching header. Identity cues, including participant fields and email addresses, retain priority. Detection thresholds for pasted text and the OCR models did not change.

Held-out errors decreased from ten to eight. The same six screenshots still triggered flags. The next independent test should use new layout families with paired positive examples. The remaining converter and basket issues are documented for later review. [Inspect both runs](PrivacyBro-P059/index.html).

## P060 | Offline contextual features and training data (2026-12-31)

Earlier improvements removed many interface mistakes, leaving few hard negatives in current predictions. P060 therefore samples ordinary title-case and person-like spans as well as current suggestions. The Rust adapter runs after final mask generation in a temporary scanner copy. Its 32 features describe casing, model confidence, repetition, nearby contact details and table geometry in relative units. A separate text extractor computes 27 features with bounded context and UTF-16 range matching. Personal strings, token identifiers and image pixels are excluded from the exported tables. Geometry and numeric feature rows are cached privately under .checks.

Input labels are not features. Overlaps with other private categories, partial names and ambiguous spans are excluded. Audit metadata is separated from numeric matrices. Screenshot groups are split by original suite or layout family and text groups by generation suite with a check for identical normalized templates. The loader can select a challenge subset containing names and current or historical false alarms. Some prior examples were used to develop P059, so future generalization checks need additional independent data.

The application and worker sources were unchanged throughout the run. No runtime inference or training was added. The next milestone can train a small local classifier on the training partition. Future decisions require active false alarms in validation and shadow testing before any automatic filtering.

## P061 | 2026-12-31 | Local name classifiers

Compared Logistic Regression, Random Forest and LightGBM for names separately on screenshots and text. For every fit we kept all validation names, then tested those fixed cutoffs. Each model missed one of 45 held-out screenshot names. All retained 75 text names, but active text negatives were absent. The next evaluation needs fresh layouts with labeled true names and active false alerts. No changes to the scanner, OCR, app dependencies or masking. See the [P061 report](PrivacyBro-P061/README.md).

## P062 | 2026-12-31 | Frozen ensemble evaluation

The P061 any-model rule was tested on 100 new synthetic screens. Default false alarms fell from 96 to 60 with unchanged ink coverage, but two templates supplied 27 removals. The separate Python scorer added 114.7 MiB. Kept the experiment offline. [Report](PrivacyBro-P062/README.md).

## P063 | 2027-01-01 | Personal protection

Following P062, the project owner prioritized explicitly saved personal details. We kept the scanner, editor and capture workflows. The app starts with general names off, skips general name inference in both input paths and still checks structured fields. A per-scan snapshot keeps decisions consistent during edits. The Rust matcher works on UTF-16 editor ranges and OCR word geometry. DPAPI protects the versioned profile before file replacement. A failed read blocks scans, and an explicit reset is available. See [profile instructions](README.md#personal-protection-on-windows). The historical no-profile benchmark functions still exercise broad detection. Future accuracy reports must identify the profile and name mode. No new accuracy or speed claim.

## P063 | 2027-01-01 | Local profile behavior check

A local behavior check with general person detection off exposed failures when names were reversed or abbreviated, addresses were reformatted and fields were split across lines. No detector changes were made.

## P064 | 2027-01-01 | Personal matching variants

Added two-part name order and initial handling, paired Ukrainian case endings, comparison across scripts, constrained OCR errors, street and number variants and matches across adjacent lines. Dotted initials require a complete surname of at least four characters. General name detection remains off by default. Two-line image matches retain separate rectangles. An existing repetition test caught an overlapping reversed pair across two identical consecutive names. Consuming each matched pair once preserves separate masks.

## P064 | 2027-01-01 | Profile save correction

A second instance could keep its old matcher and save the stale profile over a newer file. The store now compares encrypted revisions at each scan and form open. Scans reuse compiled matchers until the revision changes. Saving and deleting require the revision seen by the editor. A file lock serializes writers and encrypted read-back verifies success. Test cases include reopening the real form in WebView2 and a stale second editor. No change to the profile format or detector rules.

## P064 | 2027-01-01 | Windows editor recovery

A responsive native window could remain after losing the WebView2 page that supplied the editor controls. Showing that window again could leave it blank. The original trigger is unknown. The old preview treated an enqueued JavaScript event as a completed image transfer. An undelivered event could also occupy the transfer slot indefinitely.

A closed test controller still returned its cached URL. A no-op script submission returned ERROR_INVALID_STATE. The app now checks the controller on focus and open, listens for browser and main renderer exits, and builds a replacement before retiring the failed editor. It preserves the tray, shortcut and Rust state. A retry delay limits repeated failure loops. A slow response alone does not discard the document.

The preview sends a numbered notification until the editor claims the image. Bytes are transferred once per attempt. The editor confirms after decoding and installing the image, before OCR completes. A rejection or ten-second timeout releases the slot and leaves the live preview available for retry. Losing the entire shared browser can still lose both windows' in-memory data.

## P064 | 2027-01-01 | GitHub checkpoint

The P064 checkpoint groups the Windows tray workflow, local profile matching, editor recovery and synthetic benchmarks since P053.3. Publication checks covered 360 PNG files, 18 JSON files, 12 CSV structures and syntax in 25 Python and 13 Node scripts. These checks do not measure detection accuracy.

## P064.1 | 2027-01-01 | Context for saved values

Running OCR on a screenshot that already contains drawn review boxes gave a misleading baseline. We compared the clean originals separately and retained a second comparison for the marked copies. The first implementation missed paired values when line numbers interrupted reading order. A second boundary check found that the OCR box for a comma overlapped the last digit of an underlined phone.

The new rules require the saved pair in a filename or two complementary adjacent fields. An address to a person needs a salutation and an inflected given name from a saved Ukrainian pair. Detached cells to the left may be skipped for adjacent labelled fields only. Narrow breaks in a handle can be joined when the whole identifier agrees and a handle marker or field label is present. When masks cover the same identifier, their combined extent is preserved. Date-shaped groups require clock evidence to suppress an ambiguous phone candidate.

A local OCR retry reads up to six small areas with script or field conflicts on screenshots up to six million pixels. Retries use the existing readers. The worker receives two mode flags and no saved values. Only the Rust profile matcher can accept these extra observations. A failed retry leaves the base OCR intact. Extra reads can cost time on dense mixed-script screens. No new general name model or default change.
