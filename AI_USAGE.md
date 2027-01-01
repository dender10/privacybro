# AI use and evidence

## P001 and P002 · December 24, 2026

The user asked OpenAI Codex (GPT-6, exact build unavailable) to carry out the Markdown project brief. That brief specified the first Windows redaction workflow, OCR defaults, privacy constraints, milestone plan and Infomatrix disclosure procedure. P001 identifies the chat request and P002 the supplied document. Verbatim originals are stored privately. This public-facing index summarizes their purpose. No delegated agent or other generative model was used.

Codex read the official competition sources, set up the repository and dependencies, implemented the desktop and worker code, authored the SVG, icon, synthetic examples and tests, ran checks and wrote the documentation. Tools included web access, PowerShell, patch editing, npm, uv, Cargo, the compiler toolchain and automated tests. See DEVELOPMENT_LOG.md for failures and results. No AI service is called while processing a screenshot.

Tesseract uses two pretrained neural OCR models locally. The deterministic Rust rules handle email and phone detection. The references file identifies the weights, checksums, versions and licensing information. The proposed NER model was not used. No historical prototype results are claimed. Automated test results do not establish human review.

## Submission and presentation credit

Use the English credit in SUBMISSION.md along with this prompt index and model references. Update all three when work changes. Before any public submission, the student and supervisor should check the organizer's citation expectations and arrange permission for any necessary verbatim excerpts. Do not attach the private archive or include personal data. Record actual human review in HUMAN_CONTRIBUTIONS.md.

## P003–P005 · December 24, 2026

P003 asked whether names are detected. P004 reported problems with a photographed phone display. P005 reported missed spreadsheet values. OpenAI Codex (GPT-6) answered the scope question and implemented and tested screen correction, column-based masks and duplicate handling using the existing tools. No additional models or delegated agents. Attachments were excluded from the archive and repository for privacy.

P006. The user reported excessive mask area and asked for wrapped emails. OpenAI Codex GPT-6 revised the worker, rules and editor, wrote regression checks and ran local tests. No new models or delegated prompts.

## P007–P010 · December 25, 2026

P007 concerned startup and language support. P008 was interrupted during inspection. P009 requested English and Ukrainian names. P010 added IP and phone fixes. OpenAI Codex GPT-6 implemented the local ONNX integration, Rust rules, UI, tests and documentation using web references, PowerShell, uv, npm, Cargo, Edge and WebView2. The name scorer runs the Xenova quantized export of Davlan multilingual DistilBERT. See REFERENCES.md for sources and limitations. No delegated agents were used.

P011 requested realistic bilingual test screenshots. Codex GPT-6 authored the synthetic fixtures and answer key and checked their layouts with local Edge. The detector was not tuned on this set.

P012 requested automated comparison and fixes. Codex GPT-6 implemented the harness, tuned the detector and reran the seven synthetic examples. See SAMPLE_RESULTS.md.

P014. Codex GPT-6 implemented and tested interface filtering, tighter contact selection and local OCR retries after user feedback. See DEVELOPMENT_LOG.md for limitations.

P015. Codex GPT-6 added local card and IBAN checks, bilingual review rows, masked value display and automated tests. See DEVELOPMENT_LOG.md for verification and README.md for scope.

P016. Codex GPT-6 implemented and tested the bilingual low-confidence badge.

P017. Codex GPT-6 investigated a sidebar screenshot, corrected OCR geometry and added a fabricated stacked-row regression test. See DEVELOPMENT_LOG.md for verification.

P018. Codex GPT-6 created a new synthetic benchmark, pixel scorer and offline viewer. No detector tuning. Results apply to these eight images only.

P019. Codex GPT-6 implemented and tested separate tax ID review, linked IBAN regions, street context and tighter cell geometry with local tools. See DEVELOPMENT_LOG.md.

P020. Codex GPT-6 implemented bilingual field classification, contextual IBAN recovery, mailbox boundary checks and regression tests. The original holdout was consulted during development and is now a regression set.

P021. Codex GPT-6 generated bilingual context benchmark layouts and answers, performed the native scan, checked the offline viewer and prepared a report. Detector hashes were unchanged.

P022. Codex GPT-6 investigated split OCR blocks and numeric fragments, updated the layout and table rules and tests, and added a separate regression output path for the context benchmark.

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

## P034 completion

OpenAI Codex GPT-6 used PowerShell, Rust, Cargo, Python, NumPy, OpenCV, Tesseract, ONNX Runtime, Node, Playwright Core and Edge. Updated src-tauri/src/rules.rs and rules/context.rs, rules/names.rs and rules/banking.rs, worker/ocr.py, worker/test_ocr.py, scripts/check_exports.mjs, README.md and SAMPLE_RESULTS.md. Added geometry checks for document columns, exact copies in aligned panels, mixed-script labels, operational IDs, roster names and bounded retries for contact and bank text. Added regressions for copy headings and fragmented plus addresses. No model training.

P034 completed 2026-12-27T20:11:28.6756179+02:00. On the ten frozen P033 screens, correct automatic coverage rose from 99/134 to 112/134 and coverage with all suggestions rose from 118/134 to 134/134. Clear controls rose from 44/45 to 45/45 and unmatched suggestions fell from 14 to zero. Results on the earlier 65 screens held at 427/448 by default and 448/448 with suggestions. All 75 together scored 539/582 and 582/582, with 208/208 controls clear and zero unmatched suggestions. The 43 damaged copies still require review.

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

## P037 implementation · December 27, 2026

The user requested a behavior-preserving refactor, an 85-screen regression check and preparation for text copying. A follow-up requested continued work. OpenAI Codex GPT-6 reviewed the implementation and competition guidance, separated Rust contact ranges from OCR geometry, expanded Rust and export tests, ran the comparisons and updated the English documentation. A delegated Codex GPT-6 editor agent extracted TypeScript screenshot state, canvas interactions and native image calls, and expanded and ran the Edge tests. Exact model builds were unavailable. Requests and the delegation are recorded privately by hand because the archive script was absent.

Tools included web access for Infomatrix guidance, PowerShell, file editing, Python 3.12, Rust/Cargo, Node, npm, TypeScript/Vite, Playwright Core, Edge and WebView2. Testing reused local Tesseract, OpenCV and ONNX name scoring. See [model sources and license notes](REFERENCES.md), [implementation history](DEVELOPMENT_LOG.md) and [screenshot results](SAMPLE_RESULTS.md#p037-screenshot-regression). All 37 standard Rust tests, 17 Python tests, editor checks and 85 screenshot comparisons passed. No independent human review was recorded. No generative service handles screenshot data at runtime.

## P038 editable plain text · December 27, 2026

The user chose editable text with paste, detection review, manual changes, preview and explicit copy. OpenAI Codex GPT-6 designed and implemented the bilingual editor, range handling, Tauri commands, browser and WebView2 integration tests and documentation. A delegated Codex GPT-6 agent implemented and tested the Rust text matcher, shared helpers and synthetic examples. The parent agent provided the two bilingual sample strings and reviewed the resulting code and tests. Exact build IDs unavailable. The user prompt, delegated request and follow-up are recorded in the ignored manual archive. The archive script was absent.

PowerShell, patches, web lookup of Infomatrix guidance, Node, TypeScript, Vite, Playwright Core, Edge, Rust, Cargo and WebView2 were used. The existing Python, Tesseract and ONNX stack was used for screenshot regression only. See [development and testing](DEVELOPMENT_LOG.md#p038-editable-plain-text) and [sources](REFERENCES.md). No generative service processes user text. No independent human review recorded.

P038 completion checks, December 28, 2026. Codex GPT-6 resumed the interrupted build, checked Git exclusions and verified both editors, 44 Rust tests and 17 Python tests. The prior 85-image export run matched the reference checks. Automated clipboard interception leaves actual Windows clipboard behavior unverified.

P038 follow-up. Codex GPT-6 drafted three fictional text examples, explained startup and recorded the user's manual feedback. No automated tests were repeated.

P039 baseline · December 28, 2026. [30 synthetic documents](PrivacyBro-Text-P039/RESULTS.md) with 90 exact targets and 36 keep controls frozen before running P038. Default 87/90, five false positives, 25/30 perfect. With all suggestions 90/90, ten false positives, 23/30 perfect. All errors involved names. Untouched text checks passed for 60 outputs. No detector or UI changes. Codex GPT-6 generated the fictional cases and labels, used PowerShell, Rust and Node to build scripts/text_benchmark.rs, scripts/check_text_benchmark.mjs and scripts/benchmark_text.ps1, tested the existing rules and TypeScript replacement function, checked results and packaged PrivacyBro-Text-P039.zip (34 entries). Repeat run confirmed totals. No UI or clipboard testing in this benchmark.

## P039 name fixes · December 28, 2026

OpenAI Codex GPT-6 traced incorrect name detections, updated the plain text rules, added unit tests, extended the browser comparison and wrote the [before and after results](SAMPLE_RESULTS.md#p039-name-fixes-and-full-regression). PowerShell, patch editing, web guidance, GNU Rust and Cargo, Node, Edge, Playwright, WebView2 and the existing local OCR and name models for screenshots were used. The text rules use no new model. All 30 texts and 85 screenshots were rerun. The prompt was captured manually. No delegated agents or independent human scoring in this iteration.

P040. Codex GPT-6 used PowerShell, Rust, Node and Python for fictional examples, labels, scoring, analysis and ZIP checks. Changed scripts/benchmark_text.ps1, scripts/text_benchmark.rs and scripts/check_text_benchmark.mjs for suite selection. Created PrivacyBro-Text-P040 and PrivacyBro-Text-P040.zip. No delegation, detector changes or independent human scoring.

P040 fixes. Codex GPT-6 used PowerShell, Python, Rust, Cargo, Node, WebView2, Edge and Playwright to reproduce the baseline, implement plain-text rules and tests, update the scoring script and verify the [results](SAMPLE_RESULTS.md#p040-fixes-and-full-regression). The 30 P040 documents and their labels were available during tuning. No external text or new models were used. The archive entry was captured manually. No delegation or independent human scoring occurred in this iteration.

P041. Codex GPT-6 wrote the 120 fictional examples and expected spans, added the scoring and preview tests, ran the unchanged Rust detector and documented the [results](PrivacyBro-Text-P041/RESULTS.md). PowerShell and Python prepared and checked the corpus and ZIP. Node, GNU Rust, Playwright and Edge tested predictions, direct substitution and browser output. Web access was used to review the competition guidelines. No delegated prompts or new model training. AI-authored labels still need independent human review.

P041 method review. Codex GPT-6 inspected the text detection and selection code and recomputed precision by tier and category from frozen predictions with Python. This analysis used no new model or test data.

P042. Codex GPT-6 built scripts/benchmark_p042.py and the PrivacyBro-Text-P042 results, document comparison and value-free prediction file. PowerShell, Python, Rust, Node, NumPy, ONNX Runtime and the existing local Davlan/Xenova model were used for the [experiment](PrivacyBro-Text-P042/RESULTS.md). Confirm-only and worker hybrid were exploratory additions after the first comparison. All eight runs were reproduced. No training, external data, delegation, product integration or independent human scoring.

P042 implementation. Codex GPT-6 implemented optional name confirmation, text number scoring, worker isolation, transport reuse, tests and reports. Used PowerShell, GNU Rust, Cargo, Python, Node, TypeScript, ONNX Runtime, WebView2, Edge and Playwright. Reused the existing local person model and the earlier synthetic benchmarks. See the [implemented results](PrivacyBro-Text-P042/AFTER.md). No additional training or delegated agents. The prompt was recorded manually. No independent review of these labels or predictions has been reported.

P043. Codex GPT-6 authored and labelled 120 fictional texts and used PowerShell, Python, Rust, Node, Edge and Playwright to evaluate P042, verify the report and package the examples. The author knew earlier weaknesses. No independent scoring or delegated work.

P043 fixes. Codex GPT-6 implemented context classification and name boundary handling in Rust and extended the Node benchmark. Used PowerShell, Python, Node, GNU Cargo, Rust, WebView2, Edge and Playwright for the [300-text comparison](PrivacyBro-Text-P043/AFTER.md). No delegation, training or independent human scoring.


## 2026-12-28 · Repository backup through P043

Codex inspected the Git exclusions and test archives and prepared the first repository snapshot. The private prompt records remain local.

## P044 · Unfamiliar names and numerical contexts · 2026-12-29

Codex GPT-6 and three delegated agents prepared the fictional P044 baseline. The agents drafted and annotated 40 name examples, 40 contact and document examples and 20 negative controls. The parent drafted 20 payments, reviewed and adjusted examples, froze labels, extended the harness and produced the [results](PrivacyBro-Text-P044/README.md), offline viewer and ZIP. Tools included PowerShell, Python, GNU Rust, Node, TypeScript, Edge and Playwright. Prompts recorded manually in the private archive. No model training or independent human evaluation.

## P044 · Numerical context and name boundaries

Codex GPT-6 implemented numerical context and review notices, integrated the changes and ran the tests. Two delegated Codex agents worked on name boundaries and the comparison harness. Tools included PowerShell, Python, GNU Rust, Cargo, Node, TypeScript, ONNX Runtime, Playwright, Edge and WebView2. The [comparison](PrivacyBro-Text-P044/AFTER.md) uses the original frozen labels and the same person model. Prompts were recorded manually. No training or independent human scoring.

## P045 · Screenshot confidence

Codex GPT-6 implemented shared numerical context, screenshot name boundaries, Rust tests and Edge export checks. A delegated GPT-6 agent wrote the initial eight synthetic probes and scoring script and checked the original detector. The parent integrated the script with the existing editor test, ran the comparisons and reviewed regressions. Used PowerShell, Rust, GNU Cargo, Python, Node, TypeScript, Edge, WebView2 and Playwright. Private prompts were recorded manually. No new model or training.

## P046 · Screenshot baseline

Codex GPT-6 generated and labelled 30 fictional screenshots, built the local Rust runner, Python scorer and offline viewer, and verified repeated predictions using PowerShell, Node, Playwright, Edge, Rust and Python. No delegated work or independent scoring.

## P046 · Screenshot improvements

Codex GPT-6 implemented and tested the spatial matching rules, sparse OCR retry, connected-component measurements, mask expansion, name-boundary refinements and regression checks. A delegated GPT-6 agent worked on international names and tests. Another extended the comparison scripts and built and checked the offline viewer. The parent integrated those changes, rerendered the value layer, checked the earlier signatures, ran the desktop and benchmark tests and documented the results.

Tools included PowerShell, Rust, Python, Node, Playwright and Edge. No training or new inference service was used. The local OCR and person model limitations in REFERENCES.md still apply. The two scoring methods expose a measurement problem discovered after inspecting the baseline. Neither represents a blind accuracy estimate. See [the measurements and reproduction commands](SAMPLE_RESULTS.md#p046--screenshot-improvements).

## P047 · Unseen screenshot baseline

Codex GPT-6 authored synthetic layouts, values, labels and the test runner. It ran the local scanner once, scored both selections, checked field separation and opened all 30 viewer entries in Edge. The test uses saved coordinates without recognized text.

## P048 · Detection and comparison

OpenAI Codex GPT-6 implemented the Rust field, number and name rules and regression tests. It adapted the P036, P045, P046, P047 and text benchmark tools, ran the Windows checks and wrote the comparison pages and documentation. Tools included PowerShell, Rust, Python, Node, Playwright and Edge. The official Infomatrix rubric and regulations were consulted. The exact request and task instructions are held privately under P048. No delegation, retraining or new model. See [verification and limitations](SAMPLE_RESULTS.md#p048--numerical-context-and-international-names).

## P049 · Text suggestion review

OpenAI Codex GPT-6 analyzed aggregate errors and local model responses, wrote Rust text filters and tests, extended the Node comparison harness, and ran the Windows checks. PowerShell, Node, Rust, Python and the existing local model were used. The P049 prompt is recorded privately. No delegation, model training or new dependencies. See [measurements](SAMPLE_RESULTS.md#p049--text-suggestion-review).

## P050 · Fresh text challenge

OpenAI Codex GPT-6 authored the 120 synthetic examples and answer key, extended the existing text harness, built an offline viewer and ran checks in PowerShell, Rust, Node, Python and headless Edge with Playwright. The first scan used the unchanged P049 model and rules. The exact request is in the private P050 record. No delegated generation or training. See [results](PrivacyBro-Text-P050/README.md).

## P051 · International names and text suggestions

OpenAI Codex GPT-6 used PowerShell, Rust, Node and Python to reproduce the frozen baseline, analyze synthetic errors, implement text rules and regression tests, and compare 540 documents. The private archive contains the P051 request. No delegation, training or new dependencies. See [P051 results](PrivacyBro-Text-P050/P051.md).

## P052 · Performance baseline

OpenAI Codex GPT-6 wrote the benchmark runner, timing instrumentation, Windows resource checks and report generator using Rust, PowerShell and Python. The assistant reviewed the project brief and Infomatrix guidance, ran local tests and summarized their limitations. The request is in the private P052 archive. No delegated work, model training or new dependencies.

## P053 · Scanner optimization

OpenAI Codex GPT-6 used local Rust, Python, PowerShell, Node and Edge benchmark tools. Codex implemented the scanner optimizations, wrote regression tests, timed the original and revised scanner and checked the synthetic masks and text spans. No delegation, training, new weights or external inference. The P053 request is recorded in the ignored private archive.

## P053.1 · Scanner lifecycle modes

OpenAI Codex GPT-6 implemented the background lifecycle controller and readiness protocol in Rust and Python, plus English and Ukrainian settings in the TypeScript desktop interface. Codex used PowerShell, Rust, Node, Python, Edge and WebView2 for implementation and verification. The exact request is recorded privately. No delegation or additional model training.

## P053.2 · Shared local model

OpenAI Codex GPT-6 changed Rust worker ownership and Python request handling, added tests, and measured memory and latency using PowerShell, Rust, Python, Node, Edge and WebView2. Codex compared predictions against the saved synthetic data. The request and continuation are recorded privately. No delegation, model training or external inference.

## P053.3 · Screenshot latency

OpenAI Codex GPT-6 used local Python, Rust and PowerShell to profile OCR, overlap layout and name checks, add regression tests and run a paired timing comparison. The exact request is recorded privately. No delegation, new model training or remote inference.

## P053.4 · Screenshot speed

OpenAI Codex GPT-6 used Git, PowerShell, Python and the Rust benchmark harness. Codex compared grayscale input methods, tested the effect of disabling inversion, implemented parallel crop checks, added regression tests and compared both worker versions on all 153 synthetic images. The user request is recorded privately. No delegation, additional training or external inference.

## P054 · Windows region capture

OpenAI Codex GPT-6 used local Rust, TypeScript, PowerShell, Python, Node, headless Edge and WebView2. Codex implemented the tray, registered hotkey, GDI region capture, temporary WebView, workflow preference, bilingual UI and regression tests. The exact request is stored in the ignored private archive. No delegated agents, remote model inference or new training.

## P054.1 · Windows startup

Codex GPT-6 updated the Rust subsystem attribute, rebuilt the Windows development executable and verified its PE header with PowerShell.

## P054.2 · Clean region selection

OpenAI Codex GPT-6 used PowerShell, Python, Rust, TypeScript, Node, Edge and WebView2. Codex designed a native frozen-frame picker and added synthetic pixel and message tests. The private archive records the request. No uploaded screenshot was copied into project files or fixtures.

## P054.3 · False positives in performance tables

OpenAI Codex GPT-6 investigated a user report with a local, in-memory OCR replay. It implemented screenshot layout checks in Rust and wrote three synthetic regression tests. PowerShell, Python, Cargo and Node ran the checks and the Windows build. The original numeric reading is uncertain because the supplied image already included markings.

## P054.4 · Empty table cells in screenshots

OpenAI Codex GPT-6 used local Python OCR and a temporary Rust diagnostic program to reproduce a screenshot report. Codex implemented and tested isolated placeholder recognition in the Rust name detector, used PowerShell and Node to build the app, and restarted it at the user's request. The private prompt archive excludes the attachment.

## P055 · Everyday screens without private data

OpenAI Codex GPT-6 authored bilingual synthetic examples, offline rendering templates, a local scanner benchmark and an interactive results gallery. Codex used PowerShell, Node, Edge with Playwright, Python and Rust, inspected sample renderings, corrected a table alignment issue and verified two runs of the final corpus. The original user prompt is recorded privately.

## P056 · Distinguishing interface labels from people

OpenAI Codex GPT-6 designed the role checks, updated screenshot rules, added fabricated counterexamples, implemented the regression runner and updated the offline gallery. Codex used Rust, Python, PowerShell, Node and Edge via Playwright to inspect layout and compare masks with the saved baselines. The private archive records the user's request. No new weights or training were used.

## P057 · Browser controls and social context

OpenAI Codex GPT-6 used PowerShell, Rust, Python, TypeScript and Node to investigate five marked examples locally, implement contextual screenshot rules and editor labels, and build targeted regression tests. No attachment was copied to the repository. The private archive records the request. No new model was trained or added.

## P057 fresh benchmark of 100 screenshots (2026-12-31)

OpenAI Codex GPT-6 authored 100 fabricated scenes, rendered local browser fixtures, adapted the existing scanner harness, ran the P057 benchmark and built the offline report. Files include scripts/p057-cases.mjs, scripts/p057-kit.mjs, scripts/p057.mjs, scripts/everyday.py, scripts/p057.py, scripts/p057-report.mjs and PrivacyBro-P057/. The detector was unchanged. The local name model was active in all 100 results. The fixtures share 25 design families and cannot establish accuracy on live sites or coverage of sensitive data. Prompt details are in the ignored local archive.

## P058 | Context for everyday screenshots (2026-12-31)

OpenAI Codex GPT-6 used PowerShell, Rust, Python, Node, Playwright and offline Microsoft Edge to investigate the fabricated P057 examples, implement and test layout rules, build the Windows app, and prepare a comparison report. It examined the synthetic source layouts and derived token shapes, positions and confidence signals without storing OCR text. The local OCR and person models were unchanged. The original 100 screens guided tuning and cannot serve as a blind test. The prompt and work summary are in the private archive.

## P059 | New UI layouts and independent checks (2026-12-31)

OpenAI Codex GPT-6 generated the local HTML scenes, extended the Rust screenshot rules, added tests and prepared the comparison gallery and metrics. Playwright and offline Microsoft Edge rendered 100 invented screenshots. The work used PowerShell, Python 3.12, Node, Rust and the existing local OCR and name models. No model training, private account content or live website screenshots were used. The results on the 20 reserved examples were opened only after the detector was frozen. They share basic controls with the development examples. This is a small synthetic evaluation with no recorded human review. The verbatim prompt remains in the private archive.

## P060 | Offline contextual features and training data (2026-12-31)

OpenAI Codex GPT-6 built the offline Rust and Python feature extractors, candidate labeling, grouped splits, data loader, tests and [dataset documentation](PrivacyBro-P060/README.md). It used PowerShell, the existing Rust/Python scanner, Node and local benchmark fixtures. It consulted the Infomatrix materials. All labels derive from fabricated data, pixel annotations, synthetic text ranges or explicitly clean screens. Numeric name scores reuse the existing local person recognizer. No new model was trained or downloaded. The current run is not human-reviewed and does not establish future model accuracy. The user prompt is in the ignored private archive.

## P061 | 2026-12-31 | Local name classifiers

OpenAI Codex (GPT-6) wrote and ran the offline comparison scripts, selected fixed settings and validation cutoffs, reviewed numeric errors and documented results. Six models were trained locally from the project's synthetic P060 matrices using scikit-learn and LightGBM. No pretrained weights or external AI API were used for these fits. The additional agreement check was proposed after inspecting test mistakes. Raw prompts remain private. No model controls a live decision.

## P062 | 2026-12-31 | Frozen ensemble evaluation

OpenAI Codex GPT-6 designed the synthetic fixtures and paired evaluation, generated the screens, executed the frozen P061 models and checked aggregate and per-image results. No model training, threshold changes or user screenshots. Prompt archived privately.

## P063 | 2027-01-01 | Personal protection

OpenAI Codex (GPT-6) implemented the Windows user-scoped DPAPI store, the shared Rust profile matcher, optional general detection, OCR-only worker routing, bilingual editor, documentation and regression tests. No training, downloads of weights or external inference were added. The previous three-model experiment remains offline. The user prompt is recorded privately. No personal profile was collected from the user.

## P063 | 2027-01-01 | Local profile behavior check

Codex ran a user-requested local profile evaluation with generated examples, using the existing detector and local OCR. The case report contains outcomes only and remains outside the public project files.

## P064 | 2027-01-01 | Personal matching variants

OpenAI Codex (GPT-6) implemented Rust profile variants, generated synthetic checks, reproduced the earlier cases locally and tested the Windows build. No external model or training was added. User-provided profile values were used locally for this requested evaluation. The private report contains outcomes and case descriptions only.

## P064 | 2027-01-01 | Profile save correction

OpenAI Codex (GPT-6) reconstructed a stale two-instance save with fabricated data and implemented local revision checks, locked replacement, verification and bilingual error messages. The requested recovery used local input in memory and the app’s encrypted store. No profile contents are published.

## P064 | 2027-01-01 | Windows editor recovery

OpenAI Codex (GPT-6) examined process metadata and the native editor and preview flow, implemented Windows WebView2 recovery and an acknowledged in-memory transfer, and wrote regression tests using fabricated images. No OCR, detector or model settings changed.

## P064 | 2027-01-01 | GitHub checkpoint

OpenAI Codex (GPT-6) reviewed the Windows checkout for the GitHub checkpoint, checked private file exclusions and validated the benchmark file formats. No new model was trained or added.

## P064.1 | 2027-01-01 | Context for saved values

OpenAI Codex (GPT-6) reviewed matching rules, prepared in-memory evaluation scripts, defined target regions by visual inspection, implemented the changes and wrote synthetic regression checks. The private replay used owner-supplied images and the existing local encrypted profile. No profile entries, OCR text or images were added to the repository. No new model was trained.
