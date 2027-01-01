# P060 · Context training data

This is a labeled dataset for distinguishing personal names from ordinary interface and document text. The extractor runs only in an offline benchmark. No classifier is trained, shipped or called by PrivacyBro in P060.

## Partitions

| Dataset | Partition | Inputs | Inputs with usable rows | Names | Other | Total |
|---|---|---:|---:|---:|---:|---:|
| screens | [train](screens/train.csv) | 245 | 219 | 161 | 2665 | 2826 |
| screens | [validation](screens/validation.csv) | 80 | 80 | 37 | 1142 | 1179 |
| screens | [test](screens/test.csv) | 88 | 83 | 45 | 995 | 1040 |
| text | [train](text/train.csv) | 300 | 246 | 272 | 199 | 471 |
| text | [validation](text/validation.csv) | 120 | 95 | 102 | 88 | 190 |
| text | [test](text/test.csv) | 120 | 72 | 75 | 151 | 226 |

- **screens** has 32 features. Skipped 25 ambiguous or other private spans and 2104 spans without reliable supervision.
- **text** has 27 features. Skipped 191 ambiguous or other private spans and 1958 spans without reliable supervision.
- The **train** challenge slice has 161 names and 103 difficult negatives.
- The **validation** challenge slice has 37 names and 27 difficult negatives.
- The **test** challenge slice has 45 names and 42 difficult negatives.

Read the full [schema and counts](summary.json). CSV column label is 1 for a personal name and 0 for a non-name. A label of 0 never authorizes unmasking another category. Use a separate classifier per dataset. The last two columns in the separate audit files are prior decisions and overlap with earlier name mistakes. Never train on audit fields, file identity or partition membership.

## Load the training data

From the repository root in the project Python environment, use the loader below.

```python
import sys
sys.path.insert(0, "scripts")
from p060_data import load, load_challenge
X, y, feature_names = load("screens", "train")
hard_X, hard_y, _ = load_challenge("train")
```

The challenge slice keeps names and verified negatives flagged by P059 or overlapping a previous false name mask. One old mask can match several candidate spans. This subset deliberately changes class balance. It is part of the main matrix. Never append it to the training rows as an independent dataset. All eight current false alarms from the clean screenshot suites are in the test partition. There are no active P059 negatives among the labeled training or validation screen candidates. Use historical mistakes for development and obtain additional active examples before calibrating a live threshold.

Select thresholds on validation. Keep test rows for a final check. Groups are assigned before training. The screenshot split holds whole annotated suites together and groups clean screens by layout family across batches. The text split keeps generation suites together and co-locates exact normalized templates. No source ID crosses partitions. Previously benchmarked examples and shared styling limit independence. Test rows have not been used to train a P060 classifier, but many examples informed older hand-written rules. They cannot replace a future field test.

## Labeling

Screens come from the 153 pixel-labeled fixtures and the 260 clean Everyday, P057 and P059 examples. The offline Rust adapter returns name and credit masks plus additional capitalized or model-supported spans. A positive must cover all measured ink of a single name. An explicit control or a candidate on a clean screen gives a negative. The text adapter uses the 540 synthetic documents, existing suggestions and additional capitalized runs. Exact annotated name ranges are positive. Marked controls and unmatched suggestions without any private overlap are negative. The UTF-16 offsets are matched before export. Partial names, other private categories and ambiguous unlabeled spans are excluded. These are automatically assigned synthetic labels without new human review.

## Feature interpretation

Common features count words, letters, capitalization, joined tokens, initials, repetitions, nearby labels, links, handles, amounts and numbers. Text uses a window of up to 120 characters on either side and also counts line boundaries, punctuation and greeting cues. Screens measure row and column neighbors in units of local text height, plus existing given-name and surname cues, OCR confidence and model scores. Person scores use 0–1000 with −1 for missing. Confidence uses the OCR scale up to 100. Relative height and aspect are ratios multiplied by 100. No vocabulary, exact strings, absolute coordinates or raw images are in the training matrices.

## Limitations and safe evaluation

The candidate pool deliberately includes near misses and easy background examples. Its class proportions differ from live suggestions. A model can learn shortcuts from style or the many clean screens. Evaluate on active candidates and separately on the full pool, report recall by class and review false negatives individually. Start in shadow mode before considering changes to masking. Predictions on new inputs can still be wrong.

## Verification and reproduction

The scanner matched all 413 frozen screenshot mask sets and 540 text predictions. Offline extraction across the screens took a median 0.134 ms and P95 0.452 ms per image. This measures the extra extraction pass only, excluding recognition, serialization and labeling. Normal app code and model files were unchanged.

Run from the project root with the existing local prerequisites. Run these commands sequentially because the harness shares its temporary build folder.

```powershell
.venv/Scripts/python.exe -B scripts/scan_p060.py
.venv/Scripts/python.exe -B scripts/p060.py
.venv/Scripts/python.exe -B scripts/test_p060.py
.venv/Scripts/python.exe -B scripts/test_p060_rust.py
.venv/Scripts/python.exe -B scripts/p060_report.py
```

Synthetic benchmark geometry and numeric features are cached in the ignored .checks directory. No recognized words are written. Runtime dependencies are unchanged. The existing reference and AI usage documents credit the scanner, fixture generators and development tools.
