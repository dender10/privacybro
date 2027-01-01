# P061 · Can a small classifier reduce false name alerts?

PrivacyBro already creates possible name spans. This experiment asks whether the numbers describing each span can distinguish a name from ordinary text. It runs offline on [P060](../PrivacyBro-P060/README.md). The desktop app never loads the models.

## How the three models learn

Imagine two capitalized words beside an email address and two capitalized words in a row of navigation links. These examples illustrate the differences in what the models can learn.

* **Logistic Regression** learns a weight for each standardized clue, adds the contributions and converts the result into a score between zero and one. The same clue has the same weight everywhere. A special interaction between capitalization and nearby links would need its own feature.
* **Random Forest** averages the scores of 120 trees trained on different samples with random subsets of clues at each split. A tree can ask about neighboring links first and then treat capitalization differently on each branch. This can capture combinations automatically. Each prediction visits many trees.
* **LightGBM** trains small trees in sequence. Each new tree adjusts the score in the direction that reduces the remaining error. This can focus learning on difficult examples, including misleading examples if labels are noisy.

All three use numeric features. They do not read screenshots or look up names online. The six fits learned from scratch using locally generated labels. No language model API is involved in fitting or scoring.

## Evaluation design

- Fit one classifier per algorithm for each input type. Train on 2,826 screenshot candidates (32 features) or 471 text candidates (27 features). Equal total training weight goes to each class. Seed 61, single CPU thread. Hyperparameters are in [p061.py](../scripts/p061.py).
- Use the highest inclusive threshold retaining every positive in validation, separately for each fit. Validation contains 37 screenshot names and 102 text names. Freeze all six cutoffs before reading any test rows. No retraining or threshold search on test results.
- Measure held-out precision (correct names among flags), recall (known names retained) and F1 (their harmonic mean). Rank zero missed names ahead of F1. Check how the result would affect current proposals before considering speed and size.
- The **full pool** includes extra candidate spans that PrivacyBro does not currently suggest. **Active** means a labeled candidate proposed by P059. The **challenge** slice includes all test screenshot names and 42 difficult non-names, including historical errors. These slices overlap. Audit fields select evaluation rows only.

## Held-out results

The full test sets contain 45 names and 995 other candidates from screenshots, and 75 names and 151 other candidates from text. FP counts incorrect name flags. FN counts missed names.

| Source | Model | Cutoff | Precision | Recall | F1 | FP | FN |
|---|---|---:|---:|---:|---:|---:|---:|
| Screens | Logistic Regression | 0.049987 | 30.56% | 97.78% | 46.56% | 100 | 1 |
| Screens | Random Forest | 0.057437 | 36.36% | 97.78% | 53.01% | 77 | 1 |
| Screens | LightGBM | 0.022278 | 46.32% | 97.78% | 62.86% | 51 | 1 |
| Text | Logistic Regression | 0.063262 | 43.86% | 100.00% | 60.98% | 96 | 0 |
| Text | Random Forest | 0.036133 | 44.64% | 100.00% | 61.73% | 93 | 0 |
| Text | LightGBM | 0.0066212 | 35.55% | 100.00% | 52.45% | 136 | 0 |

### Simulated impact on existing proposals

| Source | Model | Active names kept | Active false flags kept | Challenge false flags kept |
|---|---|---:|---:|---:|
| Screens | Logistic Regression | 44/45 | 3/8 | 16/42 |
| Screens | Random Forest | 44/45 | 3/8 | 14/42 |
| Screens | LightGBM | 44/45 | 2/8 | 9/42 |
| Text | Logistic Regression | 75/75 | No negatives | N/A |
| Text | Random Forest | 75/75 | No negatives | N/A |
| Text | LightGBM | 75/75 | No negatives | N/A |

## Performance on Windows 10, Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz

| Source | Model | Fit ms | 1 candidate ms | 16 candidates ms | 16 P95 ms | Saved KiB | Extra RAM MiB | Total MiB |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Screens | Logistic Regression | 65.7 | 0.523 | 0.508 | 0.576 | 2.1 | 69.5 | 101.1 |
| Screens | Random Forest | 504.2 | 8.254 | 8.233 | 19.123 | 575.8 | 77.1 | 108.4 |
| Screens | LightGBM | 152.1 | 0.267 | 0.609 | 1.273 | 141.8 | 67.8 | 99.2 |
| Text | Logistic Regression | 7.7 | 0.922 | 0.379 | 0.577 | 1.9 | 69.2 | 100.3 |
| Text | Random Forest | 304.1 | 8.767 | 15.476 | 32.274 | 899.1 | 78.2 | 108.8 |
| Text | LightGBM | 35.8 | 0.266 | 0.190 | 0.367 | 173.4 | 67.9 | 98.3 |

Each row uses a fresh Python 3.12.16 process for inference. RAM is the Windows working set after scoring, with the increase over Python, NumPy and the loaded input matrices also shown. The increase includes library loading and allocations. It is specific to these Python implementations. Model file size is separate. Timing is the median of 200 warm prediction calls per batch size after 20 warmups, excluding imports, deserialization, feature extraction, OCR and UI. Fit time is a single training measurement excluding imports. The two fixed batch sizes are illustrative workloads.

## Recommendation

Keep the current detector in control. LightGBM is the strongest single screenshot model for further testing. On the active subset it would suppress six of eight false alarms but also one real name. All three fail the zero-miss requirement on screenshots. For text, Random Forest leads by only 0.75 percentage points of F1 over Logistic Regression. Start with Logistic Regression for a low-latency comparison on fresh text. There is no evidence yet of fewer active text alerts.

### Why coverage matters

Logistic Regression missed test row 11, a two-word span near icons. Both tree models missed row 17, a two-word span with a numeric neighbor. Neither span had a given-name or surname token cue. These are feature observations, not proof of causation. At an ordinary 0.5 cutoff the models missed 3 to 5 screenshot names and 41 to 43 text names, which illustrates the cost of treating a default cutoff as safe.

### Exploratory check after inspecting errors

What if an existing proposal stays whenever **any** of the three models supports it? The [agreement script](../scripts/p061_agreement.py) refitted the three screenshot models with identical settings, verified their original test counts and missed rows, then combined the fixed decisions. On labeled active test proposals the current detector kept 45 names and 8 false alerts (84.91% precision). The simulated filter kept 45 names and 4 false alerts (91.84% precision, 100% recall, 95.74% F1). This would halve these eight false alerts. Applying the same rule to the entire candidate pool would flag 124 non-names. It should only be studied on existing proposals.

The idea came from these test errors, so [this result](exploratory.json) is exploratory and needs an independent evaluation before use. All three models would have to run. Their combined runtime and shared memory have not been measured.

## Reproduce on Windows

From the repository root with Python 3.12 x64 and the P060 numeric files present, run the following in PowerShell. Package setup needs access to the pinned wheels once. The experiment itself runs offline.

```powershell
.venv/Scripts/python.exe -m venv .checks/p061-venv
.checks/p061-venv/Scripts/python.exe -m pip install --only-binary=:all: -r scripts/requirements-p061.txt
.checks/p061-venv/Scripts/python.exe -B scripts/p061.py
.checks/p061-venv/Scripts/python.exe -B scripts/test_p061.py
.checks/p061-venv/Scripts/python.exe -B scripts/p061_agreement.py
```

Local model files in the ignored `.checks/p061/` directory use Python pickle protocol 5. Never deserialize third-party pickles. The benchmark passes its own newly fitted bytes directly to each worker and verifies exact validation score equality after deserialization. It never reads a saved pickle. [results.json](results.json) includes feature order, artifact hashes, parameters of the environment, held-out errors by numeric row, the 0.5 threshold comparison and timings. Repeated runs can differ in timing, memory and serialized bytes.

## Limits

Only labeled synthetic name candidates are scored. Ambiguous spans, partial matches, other sensitive categories and failures to generate a candidate are outside this measurement. Even perfect name recall here cannot establish full screenshot or text coverage. Some suites helped develop earlier hand-written rules. The active screenshot negatives all occur in the test set. Active text test cases have no negatives. Additional independently labeled active negatives and fresh positive cases are needed before changing the app. Keep all existing masks and suggestions while testing any scoring change.
