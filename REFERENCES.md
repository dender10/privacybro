# Sources and version record

Checked during the December 24, 2026 development session. The machine clock supplied the date. These are development references. The distribution inventory and legal review remain open.

## Competition

- [Infomatrix Software Development rubric](https://www.infomatrix.ro/categories/software-development.html) covers AI credits, human oversight, product quality, technical understanding, presentation, documentation and booth design.
- [Infomatrix regulations](https://infomatrix.ro/regulations/) sections 5–7 and 10 cover English project materials, development evidence, presentation and rights. Review the current rules with the supervisor before submitting. No project license or publication permission has been assumed.

## OCR models and runtime

- [Tesseract fast integer LSTM models](https://github.com/tesseract-ocr/tessdata_fast/tree/87416418657359cb625c412a48b6e1d6d41c29bd), Apache-2.0, English and Ukrainian. Upstream revision 87416418657359cb625c412a48b6e1d6d41c29bd. SHA-256 checksums below are enforced by scripts/setup.mjs. No training or fine-tuning took place here.
  - eng.traineddata `7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2`
  - ukr.traineddata `d59e53e2bded32f4445f124b4b00240fcac7e8044c003ab822ccb94f0b3db59b`
- [tesserocr 2.13.0](https://pypi.org/project/tesserocr/2.13.0/) Windows wheel, MIT. Reports [Tesseract](https://github.com/tesseract-ocr/tesseract) 5.5.4 (Apache-2.0) and [Leptonica](https://github.com/DanBloomberg/leptonica) 1.87.0 (BSD-style). The wheel includes more native image libraries. Retain all relevant third-party notices before redistribution.
- [Python](https://www.python.org/) 3.12.16 (PSF), [NumPy](https://pypi.org/project/numpy/2.2.6/) 2.2.6 (BSD-3-Clause with bundled notices), [OpenCV headless](https://pypi.org/project/opencv-python-headless/4.12.0.88/) 4.12.0.88 (Apache-2.0 plus third-party notices), [Pillow](https://pypi.org/project/pillow/12.2.0/) 12.2.0 (MIT-CMU). Refer to the installed wheel metadata and license directories for native dependencies.
- The [pinned multilingual NER export](https://huggingface.co/Xenova/distilbert-base-multilingual-cased-ner-hrl/tree/c2a4dbf593c57f47004c5bc2d3770d311aee9c43) is a future evaluation candidate specified in the brief. It is absent from this build. Validate its license chain and Ukrainian performance separately before use.

## Desktop and development

- [Tauri](https://tauri.app/) 2.13.1 and API 2.13.0 (MIT or Apache-2.0), [regex](https://crates.io/crates/regex) 1.13.2 (MIT or Apache-2.0), [arboard](https://crates.io/crates/arboard) 3.7.0 (MIT or Apache-2.0), [image](https://crates.io/crates/image) 0.25.10 (MIT or Apache-2.0), [rfd](https://crates.io/crates/rfd) 0.15.4 (MIT). See src-tauri/Cargo.lock for the Rust graph.
- Node.js 24.11.1, npm 11.13.0, TypeScript 5.9.3 (Apache-2.0), Vite 7.3.8 (MIT), [Lucide](https://lucide.dev/license) 0.577.0 (ISC and applicable Feather MIT notices), Playwright Core 1.57.0 (Apache-2.0). See package-lock.json. Edge, WebView2, Segoe UI and Arial are Windows environment components, not included for redistribution.
- [WinLibs portable GCC 16.2.0, POSIX SEH UCRT x64 r3](https://github.com/brechtsanders/winlibs_mingw/releases/tag/16.2.0posix-23.1.3-14.0.0-ucrt-r3), archive SHA-256 `3c69305081e4a647144339a936244fcf7d3d9e558319e1ad7be2cd2886d4b6a1`. Development only. Rust stable GNU toolchain and uv 0.14.0 used locally. Check linked runtime dependencies before choosing a distribution toolchain.
- OpenAI Codex assistance and local project brief are credited in AI_USAGE.md. Original illustration, sample and app icon were written as code during this session. No historical prototype code or third-party screenshot was used.

The spreadsheet change uses the existing OpenCV and Tesseract dependencies. Two private user examples informed development. They are excluded from distribution and are unsuitable as independent evaluation data.

P006 uses the existing Tesseract and OpenCV tools for note segmentation and character geometry. Six private images supplied for local troubleshooting were excluded from the repository and demo.

## Local name recognition · December 25, 2026

The formerly planned model is now used locally. [Xenova quantized ONNX export](https://huggingface.co/Xenova/distilbert-base-multilingual-cased-ner-hrl/tree/c2a4dbf593c57f47004c5bc2d3770d311aee9c43) of [Davlan multilingual DistilBERT NER](https://huggingface.co/Davlan/distilbert-base-multilingual-cased-ner-hrl). The upstream card lists AFL-3.0 and ten NER fine-tuning languages including English and excluding Ukrainian. The export card points to the original model. Check terms for the converted weights, tokenizer and underlying data before bundling.

The SHA-256 of model_quantized.onnx is 24a0b98f4dd4cd92842f5a541272f86f760225a64a29928eddef14bdb2edb986. scripts/setup.mjs pins and verifies that file, tokenizer.json and config.json. [ONNX Runtime CPU 1.23.2](https://pypi.org/project/onnxruntime/1.23.2/) uses MIT and [Tokenizers 0.22.1](https://pypi.org/project/tokenizers/0.22.1/) uses Apache-2.0. The Windows wheel versions and transitive dependencies are recorded in worker/requirements.txt. No model training was performed.

P011 uses local Playwright Core 1.57.0, Edge, Lucide 0.577.0 and Windows fonts as listed above. All contact examples are fabricated. Ukrainian-style numbers use a dummy 00 operator code. Test data only.

P012 used the original P011 fixtures and targets.json, the previously cited runtime and no new external assets.

P014 reused the existing Tesseract 5.5.4, OpenCV, NumPy and multilingual ONNX model described above. User examples were used locally for troubleshooting only. Regression fixtures are synthetic. No new model or dependency.

P015. [SWIFT IBAN Registry, Ukraine section](https://www.swift.com/swift-resource/9606/download?language=en#page=92) reviewed for structure and length. Local Rust implementations of Luhn and ISO 13616 IBAN mod 97 checks. No new model, package or bundled reference data file. Existing Lucide icons and local OCR runtime as credited above.

P016 reused the existing local editor stack with CSS styling. No new resources or dependencies.

P017 reused the existing local OCR and test stack, with a new in-memory synthetic sidebar. User screenshots were examined locally only.

P018 reused the P011 rendering helpers, previously credited local Playwright Core, Edge, Lucide and Windows fonts. All layouts and contacts were synthesized locally. No external screenshots or image model.

P019 uses the existing Rust, Tesseract, OpenCV and Lucide resources. No added models or downloaded assets. Private examples used for local checks only. Automated regression fixtures are fabricated.

P020 used the existing local Rust regex engine, Tesseract and multilingual NER runtime, prior synthetic fixtures and local layout observations. No new model, package or training dataset.

P021. Reused the local P018 scoring and layout helpers, Windows fonts, Lucide icons and existing Playwright Core and Edge environment. All scenarios are fictional. Reused numeric strings across roles to isolate context errors. No external screenshots.

P022 reused existing local OCR, Rust, Edge, Playwright, Python and the P011, P018 and P021 synthetic fixtures. No external resources, dependencies or model changes.

P023. Reused the P021 Playwright Core and Microsoft Edge fixture workflow and Lucide icons (ISC with inherited MIT notices). No additional model or dataset. Fictional fixtures authored by Codex GPT-6. Installed playwright-core and lucide versions respectively 1.57.0 and 0.577.0.

P024. Reused the P023 synthetic answer key and existing local Tesseract 5.5.4, OpenCV, NER and browser stack. No new external assets, models or dependencies. Numeric layout rules and tests authored with Codex GPT-6.

P025. Reused P023 Playwright Core, Edge, Lucide icons and browser ink comparison scripts. No new dependencies, model or third-party dataset. Layouts and fabricated values created by Codex GPT-6.

P026. Reused P025 fixture generator, frozen key and existing OCR, NER, browser and testing dependencies. No external datasets or models added. Codex GPT-6 authored the new rules and tests.

P027. Reused the project's five synthetic suites, Rust sample_boxes harness, existing local Tesseract and ONNX models, Playwright Core 1.57.0 and Microsoft Edge. No new dependencies, datasets or model changes. Rechecked the Infomatrix [rubric](https://www.infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/) on December 26, 2026.

P028. Codex implemented the standard Levenshtein edit distance in Rust using Unicode characters. Reused the existing local models, Windows Arial, test harness and synthetic fixtures. No new dependency, model, external code or dataset.

P029. Reused P028 Unicode Levenshtein distance, the existing Rust regex library, five fabricated answer keys and the P027 editor test. The read-only scorer follows the reference pixel methods in check_samples.py, check_holdout.py and check_context.py. Existing local Tesseract, language data and ONNX model unchanged. No new dependencies, pretrained models or datasets from outside the project.

P030. Codex GPT-6 reused rendering and ink measurement code from scripts/complex.mjs and the scorer and offline viewer from scripts/check_context.py. The new fabricated layouts use existing Lucide icons, Playwright Core, Edge and system fonts. The P029 Tesseract and ONNX stack was unchanged. No new dependencies, training or external screenshot sources.

P031. Reused the P030 Edge renderer and viewer, the P025 synthetic IBAN generator, the existing IBAN length and checksum rules, Lucide IdCard, Rust regex and existing OCR and NER dependencies. No new external data, model, training or dependency. Document patterns are project heuristics.

P032. Reused P030 and P031 answer keys, the five earlier regression suites, P027 and P029 export checks and the P030 viewer. Code changes use the existing Tesseract bilingual reader, OpenCV, NumPy, Rust regex, ONNX name scorer, Playwright Core and Edge. No new dependencies, downloaded models, external screenshots or training.

P033. Reused the P030/P031 Edge rendering and reference ink code, synthetic IBAN generator, existing dummy card examples and offline viewer. No external screenshots, new models or dependencies. Model and production code hashes are in PrivacyBro-Stress/Frozen.json.

P034 reused the local P033 fixtures and baseline in PrivacyBro-Stress. See After for partial results.

P034 completion. Reused the eight local synthetic suites, existing pinned OCR and name models, and P032 pixel checks. No new third-party dependencies or model files. PrivacyBro-Stress/After now contains the completed audit. Frozen.json records the original P033 baseline.

P035 reused the P030/P033 Edge rendering, reference ink, offline viewer and synthetic account generator, installed Lucide icons and existing local OCR and NER assets. No new models, dependencies or external screenshots. See PrivacyBro-Finale/Frozen.json for the pre-test hashes and the separately labelled test build.

P036 reused the P035 frozen synthetic key, eight previous local suites, P034 in-memory export checks, installed Tesseract 5.5.4 English and Ukrainian readers, OpenCV line detection and existing ONNX name model. No new resources or license changes.

P037 planning used the existing build prompt, local implementation and P036 reports. No new dependencies, models or assets.

P037 implementation. Rechecked the [Software Development rubric](https://infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/). Reused the nine local synthetic suites and P036 detector to produce value-free per-image regression fingerprints with Node's built-in SHA-256. Rechecked the two tessdata_fast hashes and quantized Xenova DistilBERT hash against the existing frozen inventory. The Tesseract, English and Ukrainian weights, ONNX CPU runtime and NER source, license notes and Ukrainian limitations above still apply. No training, new dependencies, external example images or new model files. Redistribution review remains open.

P038. Reused the P037 UTF-8 contact ranges, existing English and Ukrainian rules and the pinned Rust regex, Tauri 2, arboard, Lucide, TypeScript and Playwright dependencies listed above. Inspected the installed arboard 3.7.0 Windows implementation for Unicode clipboard I/O. Used the browser's CSS Custom Highlight API and DOM Range for review. The text path adds no pretrained model, external dataset, dependencies or training. The OCR and NER resources and license limitations above still apply to screenshots. Revisited the [Infomatrix Software Development rubric](https://infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/). The P038 sample text and tests are fabricated.

P038 manual review used a fictional mixed-language support conversation generated by Codex GPT-6 in this project. No external dataset.

P039 reused P038 rules and editor functions, installed GNU Rust and Node 24 tooling, and the previous fictional address in case 22. No new model, training, dependency or external data.

P039 fixes. Reused the existing 30 fictional text documents, frozen labels, nine screenshot sets, mask fingerprints and installed dependencies and models. The rules, scripts and tests used no new external dataset, pretrained model, training or dependency. The Infomatrix guidance on disclosure and documentation was revisited. Previous source and licensing notes remain applicable.

P040 reused the P039 test harness, Rust rules and TypeScript output function. Codex generated all fictional documents and labels. No new model, external data or dependency.

P040 fixes reuse the local P039 and P040 fictional examples and frozen keys, nine screenshot sets, P036 mask fingerprints, and existing Rust, TypeScript, OCR and name detection components. Earlier model versions, sources and license notes still apply. No new dependencies, pretrained models, training or external data were added.

P041 reused the local P040 production text rules, TypeScript editor, test tools and previous benchmarks. No external text corpus, additional model or dependency was used. Existing software and license notes still apply. The [Software Development rubric](https://infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/) were reviewed for documentation and disclosure.

P041 method review used the local P041 answer key and predictions, Rust text and contact rules, TypeScript selection logic and the existing screenshot model notes above. No new dependencies or external data.

P042 reused the local quantized Xenova export of Davlan/distilbert-base-multilingual-cased-ner-hrl documented above and the same worker/people.py CPU loader, ONNX Runtime 1.23.2 and tokenizers 0.22.1. Model SHA-256 is 24a0b98f4dd4cd92842f5a541272f86f760225a64a29928eddef14bdb2edb986. Prior upstream license, redistribution and Ukrainian fine-tuning limitations still apply. Frozen P039–P041 texts were the only inputs. No new dependency, model or external resource.

P042 implementation uses the same pinned multilingual DistilBERT person model, tokenizer and CPU runtime identified for the P042 experiment above. The previous model license, language and redistribution caveats still apply. The text path uses the existing local weights in worker/ner. It adds no model downloads, dependencies or external dataset. Tests use P039–P041 fictional text, the P042 frozen predictions, nine screenshot sets and the P036 ordered fingerprints.

P043 reused the P042 text scanner, existing local quantized multilingual DistilBERT weights, worker and P041 evaluation scripts. Existing version, license and language limitations apply. No external dataset or new dependencies.

P043 fixes reuse the P039, P040, P041 and P043 fictional sets, saved P042 and P043 predictions, existing Rust and TypeScript components and the previously credited local person model. Model, dependency and license notes remain unchanged. No external data or new packages.


## 2026-12-28 · Repository backup through P043

The snapshot uses [Git attributes](https://git-scm.com/docs/gitattributes) to disable line ending conversion and preserve benchmark files.

## P044 · Unfamiliar names and numerical contexts · 2026-12-29

P044 reused the P043 text detector, P041 scoring script, existing TypeScript editor and pinned local Xenova export of Davlan multilingual DistilBERT credited above. Existing model version, licensing and Ukrainian language limitations apply. All new test data is fictional. No new dependencies or external datasets.

## P044 · Numerical context and name boundaries

The P044 revision reuses the P039, P040, P041, P043 and P044 fictional datasets, the original P043 and P044 production predictions and the previously credited Xenova quantized multilingual DistilBERT model. Model versions, licensing limits and Ukrainian language caveats are unchanged. No new package, weights or outside dataset.

## P045 · Screenshot confidence

P045 uses the existing P044 text rules, P036 screenshot fingerprints, nine existing image sets and eight newly fabricated examples rendered in Edge using the installed Arial font. Screenshot OCR and person recognition use the same local Tesseract language files and quantized multilingual DistilBERT export already credited here. Versions, language limitations and license notes remain unchanged. No font files, additional weights or external data were added.

## P046 · Screenshot baseline

The P046 benchmark uses the previously credited P045 local OCR and person model, existing Playwright and Edge, system fonts, Pillow and NumPy. Existing license and language limitations apply. No new dependency or external dataset.

## P046 · Screenshot improvements

The work reuses the frozen P046 synthetic screenshots, the earlier nine screenshot suites and P045 probes. The local readers remain Tesseract 5.5.4 with the English and Ukrainian data credited above. The person scorer uses the same pinned Xenova ONNX export of Davlan multilingual DistilBERT. The upstream model card lists AFL-3.0 and does not list Ukrainian among the fine-tuning languages. Existing redistribution checks remain open.

Ink detection uses the installed OpenCV connected-component implementation and NumPy. Rendering and checks use the existing Pillow, Windows Arial font, Edge and Playwright Core 1.57.0. The test package contains fabricated data and review files. No new weights, dependencies, external images or font binaries were added.

## P047 · Unseen screenshot baseline

Reused the P046 renderer logic, viewer, scorer and Rust harness with the existing Edge, Playwright and Windows fonts. The credited Tesseract 5.5.4 English and Ukrainian data and Xenova ONNX export of Davlan multilingual DistilBERT remain unchanged. Earlier license and language limitations apply. No new model or external dataset.

## P048 · Reused resources

Reused the project’s fabricated P036 through P047 fixtures, mask fingerprints, ink scoring, text labels, and P046 comparison viewer. The existing Tesseract 5.5.4, tesserocr 2.13.0, English and Ukrainian tessdata_fast and quantized Xenova export of Davlan multilingual DistilBERT are unchanged. The earlier source, license and language notes still apply. No new dependency, weights or external dataset. Reviewed the [Software Development rubric](https://www.infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/) for documentation and AI credit.

## P049 · Text suggestion review

Reused the original P039, P040, P041, P043 and P044 synthetic documents and annotations, frozen P048 predictions and the P042 comparison code. The existing Xenova quantized ONNX export of Davlan multilingual DistilBERT and its tokenizer are unchanged. The source, pinned revision, license and language limitations previously documented here still apply. No new external data or software.

## P050 · Fresh text challenge

P050 reuses the P041 scorer, P044 challenge structure, P049 scanner, the existing quantized Xenova export of Davlan multilingual DistilBERT and Playwright Core 1.57.0. Previously documented model source, version, licensing and language limitations apply. No new weights, third-party corpus or dependency. The invented texts include payment test patterns and reserved example domains.

## P051 · International names and text suggestions

Reused the project’s P039–P044 and P050 synthetic text sets, P049 and P050 predictions, and local [Xenova DistilBERT NER export](https://huggingface.co/Xenova/distilbert-base-multilingual-cased-ner-hrl/tree/c2a4dbf593c57f47004c5bc2d3770d311aee9c43). The [Davlan upstream card](https://huggingface.co/Davlan/distilbert-base-multilingual-cased-ner-hrl) lists AFL-3.0. Ukrainian is outside its listed fine-tuning languages. Existing redistribution checks still apply. No new third-party resources entered the application.

## P052 · Performance baseline

P052 reused the P051 synthetic text comparison and P048 screenshot suite, including eight P045 probes. It used the existing pinned Tesseract, English and Ukrainian language files, and Xenova multilingual DistilBERT ONNX export. The model version, source and licensing notes above still apply. The Windows measurements use GetProcessTimes, GetProcessMemoryInfo, PowerShell and WebView2. No additional weights or datasets were downloaded.

## P053 · Scanner optimization

P053 reused the P052 release harness, the P051 text results and the original P036, P045, P046 and P047 screenshot annotations and pixel scoring methods. The additional English and Ukrainian long-text probes were fabricated for this milestone. The scanner still uses the previously credited Tesseract models and Xenova export of Davlan multilingual DistilBERT with the same dependency versions and license limitations. No new dependencies.

## P053.1 · Scanner lifecycle modes

The three modes reuse the previously documented Tauri 2 configuration directory, Python workers, Tesseract and local DistilBERT model. The gauge icon comes from the existing Lucide dependency. The worker lifecycle tests use a fabricated Frontier screenshot. No dependencies, third-party datasets or model versions changed.

## P053.2 · Shared local model

P053.2 reuses the credited local ONNX Runtime, tokenizer, multilingual DistilBERT weights, Tesseract readers and synthetic P052 workload. No model, license or dependency changed. The Windows measurements use Get-CimInstance for process ancestry and Get-Process for working set, private memory and individual peak working set. Shared pages can contribute to several working sets. The hidden development window includes WebView2.

## P053.3 · Screenshot latency

P053.3 reuses the P053.2 synthetic screenshot annotations, Tesseract and multilingual DistilBERT dependencies and existing Python concurrent.futures, OpenCV and NumPy installations. The comparison uses both worker revisions with the same pinned weights. No new dependencies or datasets.

## P053.4 · Screenshot speed

P053.4 compares against GitHub commit 222e8cc. It uses the same local Tesseract 5.5.4 readers and language data, tesserocr SetImageBytes and SetSourceResolution, OpenCV, Python concurrent.futures and the P053.2 synthetic mask snapshot. The Pillow path remains a test reference. No new packages, models or licenses.

## P054 · Windows region capture

Used the existing locked Tauri 2.13.1 with its tray-icon feature, [tray-icon 0.27.0](https://github.com/tauri-apps/tray-icon) and [windows-sys 0.61.2](https://github.com/microsoft/windows-rs) for Win32 hotkeys, GDI and desktop composition. Both crate manifests list MIT OR Apache-2.0. The repository icon, Lucide icons, local OCR models and image redaction code are reused. No installer or new model was distributed. Review notices before packaging.

## P054.1 · Windows startup

Used the Rust windows_subsystem attribute and the local Windows PE optional header. No new dependencies.

## P054.2 · Clean region selection

Reuses windows-sys 0.61.2 with the System LibraryLoader feature, Win32 GDI bitmap operations and the Tauri async runtime. The Windows snipping shortcut was a usability reference. The picker and tests were implemented locally. No new model, asset or crate was added.

## P054.3 · False positives in performance tables

The existing local OCR and person model, the P051 text predictions and the P053.2 screenshot mask baseline were reused. The reported screenshot was inspected locally and excluded from the test corpus. Regression tests use fabricated OCR tokens. No new model, library or redistributed asset was added.

## P054.4 · Empty table cells in screenshots

Reused the existing bilingual OCR reader, local person model, P051 predictions and P053.2 mask baseline. The image was processed locally in memory. The regression tests use fabricated inputs. No new external model, library or dataset was introduced.

## P055 · Everyday screens without private data

The [Everyday fixtures](PrivacyBro-Everyday/README.md) use original HTML and CSS, Microsoft Edge via the existing playwright-core 1.57.0 (Apache-2.0) and Lucide 0.577.0 ([ISC and MIT notices](PrivacyBro-Everyday/Lucide-LICENSE.txt)). The system fonts are rendered locally. No third-party screenshots, site assets or accounts were used. The benchmark reuses scripts/p052.py and the existing credited Tesseract and multilingual DistilBERT dependencies and licenses. No new pretrained weights or packages were added.

## P056 · Distinguishing interface labels from people

Reused the [P055 screens and saved detections](PrivacyBro-Everyday/README.md), the P051 text predictions, the P053.2 screenshot mask baseline and the existing P052 Rust/Python test adapter. The P056 gallery uses the existing local Edge, Playwright and Lucide resources credited above. No new third-party component, external dataset or pretrained model was introduced.

## P057 · Browser controls and social context

P057 uses the project's credited Tesseract reader, multilingual person model, OpenCV and NumPy, plus the existing Lucide icons. The clipped-word test renders a fabricated example with Pillow and a local Windows font. No new dependency or font redistribution. Regression checks reuse the P053.2 mask reference and selected P055 fixtures.

## P057 fresh benchmark of 100 screenshots (2026-12-31)

The fabricated scenes and procedural illustrations extend the local Everyday benchmark. Rendering used installed Microsoft Edge with [Playwright Core 1.57.0](https://www.npmjs.com/package/playwright-core/v/1.57.0) (Apache-2.0) and [Lucide 0.577.0](https://www.npmjs.com/package/lucide/v/0.577.0) icons ([ISC and MIT notices](PrivacyBro-P057/Lucide-LICENSE.txt)). The scanner reused the project's existing local OCR and multilingual person model documented above. No live account content, external screenshots, new model or new dependency was used.

## P058 | Context for everyday screenshots (2026-12-31)

P058 reuses the P057 original synthetic scenes, Lucide icons with the existing notice, Playwright Core 1.57.0 and offline Microsoft Edge. The existing OCR, local multilingual name model and dependencies were reused without training, downloads or changes to model files. The comparison uses the existing P053 pixel and text scorers and P051 text predictions. The same Infomatrix Software Development rubric and competition regulations apply. No new external dataset or new runtime dependency was added.

## P059 | New UI layouts and independent checks (2026-12-31)

This benchmark reuses the local P057 CSS and icon helpers, the P058 offline viewer and the project’s P052, P053 and P056 scanner and scoring tools. The original scenes use Playwright Core 1.57.0 (Apache-2.0) with installed Edge and Lucide 0.577.0 ([ISC and MIT notices](PrivacyBro-P059/Lucide-LICENSE.txt)). Existing OCR and multilingual person models retain their previously recorded versions and licenses. No new dependencies, external datasets or model weights were introduced. The [Infomatrix software rubric](https://www.infomatrix.ro/categories/software-development.html) and [regulations](https://www.infomatrix.ro/regulations/) were consulted.

## P060 | Offline contextual features and training data (2026-12-31)

P060 reuses the documented local OCR and multilingual person model, the Rust P052 benchmark adapter, P053 value-pixel scorers, P058 and P059 mask references, historical Everyday and P057 clean sets, and P039, P040, P041, P043, P044 and P050 synthetic texts with P051 predictions. It uses existing NumPy, Python 3.12, Rust and Node tooling. No new third-party dependency, model, online training API or external dataset was introduced. See the [software development rubric](https://www.infomatrix.ro/categories/software-development.html) and [regulations](https://www.infomatrix.ro/regulations/) for contest documentation requirements.

## P061 | 2026-12-31 | Local name classifiers

[P060](PrivacyBro-P060/README.md) supplied the synthetic numeric examples and existing feature definitions. The [training environment](scripts/requirements-p061.txt) used CPython 3.12.16 (PSF license), [scikit-learn 1.7.2](https://pypi.org/project/scikit-learn/1.7.2/) (BSD-3-Clause) for Logistic Regression and Random Forest, and [Microsoft LightGBM 4.6.0](https://pypi.org/project/lightgbm/4.6.0/) (MIT) for boosted trees. NumPy 2.2.6, SciPy 1.15.3, joblib 1.5.2 and threadpoolctl 3.6.0 use BSD-3-Clause project licenses. Wheels can include additional third-party notices. These packages and locally fitted models are for offline experiments only. No redistribution assessment or bundling was performed. Windows working set measurements reuse scripts/p052.py. The [Infomatrix rubric](https://www.infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/) were consulted for documentation.

## P062 | 2026-12-31 | Frozen ensemble evaluation

Reused P052 scanner instrumentation, P057 layout helpers, P060 numeric features and the three locally fitted P061 screen models with their pinned dependencies. Synthetic layouts were rendered locally in Microsoft Edge via playwright-core 1.57.0 (Apache-2.0) with Lucide 0.577.0 ([ISC and MIT notices](PrivacyBro-P062/Lucide-LICENSE.txt)). OpenCV and NumPy compared visible and hidden synthetic text renders. No third-party screenshots or new pretrained weights.

## P063 | 2027-01-01 | Personal protection

Microsoft [CryptProtectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata) and [CryptUnprotectData](https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptunprotectdata) document DPAPI scope, integrity checking and buffer management. The existing windows-sys 0.61.2 dependency (MIT OR Apache-2.0) now enables Win32_Security_Cryptography. User-scoped encryption is provided by Windows. No cryptographic primitives, pretrained models or dependencies were added to the distribution. The existing OCR and optional DistilBERT resources and their prior credits still apply.

## P063 | 2027-01-01 | Local profile behavior check

The local behavior check reused the P063 Rust detector and existing OCR dependencies. Pillow with installed Windows fonts and NumPy generated and measured synthetic layouts in memory. No fonts, test inputs or profile values were redistributed.

## P064 | 2027-01-01 | Personal matching variants

The comparison key for cross-script names uses the Ukrainian Cabinet of Ministers Resolution No. 55 (2010) [romanization table](https://dpss.gov.ua/storage/app/sites/12/uploaded-files/sertifikati-na-eksport-z-ukrayini/table-transliteration.pdf), including initial and internal vowel forms. It compares names in Latin script without claiming a unique reverse spelling. Case endings and reading-error checks are local heuristics. Existing Rust regex, OCR assets, Pillow and NumPy were reused. No new libraries, external inference services or weights were added.

## P064 | 2027-01-01 | Profile save correction

Existing Windows DPAPI storage and Rust standard library file locking are used for the save correction. No new dependencies or model weights. The regression uses the existing native WebView2 and headless Edge harnesses and synthetic profile values.

## P064 | 2027-01-01 | Windows editor recovery

Microsoft [WebView2 process events and recovery](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-related-events) describes browser and renderer exits and how to recreate affected views. Windows builds now directly use [webview2-com 0.39.1](https://docs.rs/webview2-com/0.39.1/webview2_com/) (MIT), already in the Tauri dependency graph. The Windows runtime remains a separate prerequisite. The diagnostic and regression checks use Tauri, Rust, WebView2 and the existing local Playwright harness. No installer was produced or redistribution audit performed.

## P064 | 2027-01-01 | GitHub checkpoint

Checkpoint verification used the existing Git, Python, Pillow and Node tools. The benchmark folders retain their fixture descriptions and credits. The project review used the [Infomatrix Software Development rubric](https://www.infomatrix.ro/categories/software-development.html) and [regulations](https://infomatrix.ro/regulations/).

## P064.1 | 2027-01-01 | Context for saved values

Reused the existing Tesseract 5.5.4 English and Ukrainian readers, OpenCV, NumPy, Rust regex and the local synthetic UI benchmark. The tests use fabricated identities. The additional evaluation was performed privately against material supplied by the owner. The inflection rules are application heuristics with limited coverage of irregular forms. No additional weights or third-party packages were introduced.
