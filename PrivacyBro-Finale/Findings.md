# P035  /  Final layout challenge

First pass with the P034 detector on ten new synthetic screens. The only Rust change selects the folder in the test harness. The code and model hashes, test build, answer key and PNG hashes are in Frozen.json.

| Screen | Fields | Correct default | Correct with suggestions | Exposed by default | Exposed with suggestions | Controls touched by default / with suggestions |
|---|---:|---:|---:|---:|---:|---:|
| 01-radio.png | 13 | 11 | 11 | 2 | 1 | 1 / 1 |
| 02-receipt.png | 12 | 9 | 9 | 3 | 2 | 1 / 1 |
| 03-merge.png | 14 | 11 | 11 | 3 | 3 | 0 / 0 |
| 04-yard.png | 15 | 10 | 10 | 5 | 5 | 1 / 2 |
| 05-proof.png | 15 | 13 | 13 | 2 | 2 | 1 / 1 |
| 06-vault.png | 13 | 8 | 8 | 3 | 2 | 0 / 0 |
| 07-shift.png | 14 | 13 | 13 | 1 | 1 | 1 / 1 |
| 08-reel.png | 13 | 13 | 13 | 0 | 0 | 0 / 0 |
| 09-fax.png | 12 | 2 | 2 | 9 | 9 | 0 / 0 |
| 10-steps.png | 14 | 10 | 10 | 4 | 3 | 1 / 1 |
| Total | 135 | 100 | 100 | 32 | 28 | 6 / 7 |

Correct means all reference ink was covered by the expected category. Exposed means some reference ink remained visible under every mask in that mode. Accepting all seven unchecked masks covered four extra fields under other categories and touched one more control.

## What stood out

- Only the video editor covered all fields and preserved all controls. The fax alone accounted for 9 of 28 remaining exposures.
- All ten original names and all ten original emails passed. Only five original ID cards and five IBANs did.
- Of 25 deliberately corrupted repeats, 21 were covered automatically. Of 22 small blurred repeats, only 10 received complete correct-category coverage. The printed substitutions simulate OCR errors. They are separate from errors the OCR engine may introduce.
- Six phone-shaped operational numbers were masked by default. These include the track, receipt, truck, page, pager and notification identifiers.

Open Review.html locally to inspect the masks and compare selection modes. RESULTS.md has category and field details. Audit.csv lists default decisions against the fabricated labels. This benchmark does not verify PNG exports, real-world accuracy or the cause of each miss.
