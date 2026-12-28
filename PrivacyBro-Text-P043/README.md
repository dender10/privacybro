# P043 · Testing P042 on new text

[Open the follow-up comparison for all 300 texts](AFTER.md). The rest of this page describes the original baseline.

**40 of 100 documents with sensitive data had at least one visible or partially visible target after default redaction.** Five had no default matches at all. Ten of the 20 negative documents were left alone. Selecting all suggestions reduced the number of documents with exposures to 28 but redacted something in every negative document.

[Open the full scorecard and numbered examples](RESULTS.md). The [frozen answer key](targets.json) and [first predictions](predictions.json) use UTF-16 positions with the end excluded.

| Method | Exact | Precision | Recall | Fully hidden | Partial | Visible | Extra | Perfect docs |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| P042 rules without AI | 158/262 | 79.4% | 60.3% | 167 | 1 | 94 | 31 | 34/120 |
| P042 default | 198/262 | 81.8% | 75.6% | 207 | 3 | 52 | 32 | 51/120 |
| All suggestions | 212/262 | 65.0% | 80.9% | 228 | 15 | 19 | 82 | 30/120 |

## What to inspect

- AI confirmation promoted 43 suggestions. Forty were exact. In [004](004.txt) it missed the initial and in [075](075.txt) it covered only part of a passenger name. It also promoted a location in [025](025.txt).
- Of 32 extra default masks, 25 were phone predictions, four were cards and three were names. [111](111.txt) shows both numeric false alarms in a parts list. In [091](091.txt) the app correctly separated a barcode and phone with identical digits.
- [026](026.txt) shows a second passport occurrence missed after a spacing change. [044](044.txt) has two ID occurrences offered as unchecked phone numbers. [072](072.txt) shows name fields missed in JSON.
- The 207 fully hidden targets include seven with an incorrect category and two with excess masking. Of the remaining 55 exposed targets, 37 were names, 11 passports, six identity numbers and one tax number.

## Method

These 120 synthetic documents use 48 English, 48 Ukrainian and 24 mixed-language scenarios. Files 001–025 cover correspondence, 026–050 documents and tax, 051–070 payments, 071–080 structured records, 081–100 longer threads and 101–120 negatives. Repeated occurrences count separately. Operational references, titles, places and addresses should remain visible. All payment and contact details are fictional test data. Do not use them for real transactions.

The documents and labels were frozen before running the unchanged P042 detector. The AI author knew previous failure modes. This targeted challenge set has no independent human scoring. A difference from older tuned sets does not establish a software regression. The previous 180 texts also reproduced their P042 results.

The original pre-fix checkout used `./scripts/benchmark_text.ps1 -P043` and `node scripts/check_p041.mjs --p043 --verify`. Run `node scripts/test.mjs --text-exports --p043` for the editor. The rules comparison uses `.checks/p039/scan.exe --p043 --rules-only`. The regular scanner fails the benchmark on unexpected model fallback.

Both runs matched. Independent character coverage counts and 240 direct replacement checks passed. Edge verified 120 default previews, 105 intercepted copies and 15 disabled Copy buttons against actual selections. Native clipboard calls were intercepted. These checks establish that the editor applied the selections correctly, even when the detector chose the wrong text.
