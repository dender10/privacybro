# Reviewing the P039 examples

Open any numbered text file in a text editor, select all, copy and paste into PrivacyBro Text. The first 25 contain sensitive data. The final five are negative controls. See RESULTS.md for the first run and targets.json for exact labels. These fictional examples are for testing only.

## P039 name changes

Compare the [original run](RESULTS.md) with the [rerun](AFTER.md). All 30 documents used the original text and answer key. A fresh run of the original rules reproduced the baseline before editing.

| Metric | Before, default | After, default | Before, all suggestions | After, all suggestions |
|---|---:|---:|---:|---:|
| Exact name matches | 32/35 | 35/35 | 35/35 | 35/35 |
| Other exact matches | 55/55 | 55/55 | 55/55 | 55/55 |
| Precision | 94.6% | 100% | 90% | 100% |
| Recall | 96.7% | 100% | 100% | 100% |
| False positives | 5 | 0 | 10 | 0 |
| Controls left visible | 36/36 | 36/36 | 34/36 | 36/36 |
| Documents with exactly the expected matches | 25/30 | 30/30 | 23/30 | 30/30 |
| Documents with no sensitive targets and no alerts | 5/5 | 5/5 | 2/5 | 5/5 |

All 90 correct spans kept the same category and endpoints. Of those, 86 kept the same confidence tier. Three moved from unchecked to checked. The fourth, Олег Савчук in file 15, changed from medium to high under a role label and stayed checked. Every non-name match kept its tier.

The original rule treated a chat speaker like a form field. In file 11, it learned the word “The” from “Customer: The replacement router…” and then hid two more copies of “the”. Plain text now distinguishes sentence openings from name fields, recognizes additional role labels and uses surname structure such as O’ followed by a name. It also checks for numbered streets, ticket codes and heading words before suggesting a capitalized phrase.

The examples informed the changes. These scores measure regression on known examples. An unfamiliar one-word name in conversation may still go unnoticed. Streets remain outside the supported redaction categories.

## Errors in the original run

- In 05, 15 and 18 the names Sam O’Neill, Леся Мороз and Chloe Bennett were unchecked.
- In 11 the name rule selected The, two more occurrences of the and Call. In 12 it selected Комірка. These five ordinary words were the only incorrect default selections.
- In 22 and 23 the name rule suggested Example Street and Case CS. In the clean documents 26, 28 and 30 it suggested Scheduled Maintenance, Warehouse Transfer and Dark Mode. All five suggestions were unchecked.
- No email, phone, card, IBAN, tax, passport or ID card target was missed on these examples. Some categories have only three or four cases.

To rerun from the original prepared Windows checkout, use ./scripts/benchmark_text.ps1 at the project root. The harness compiles a copy of the current rules against the cached GNU artifacts. The scorer checks the fixture hashes and prints a fresh report without replacing the baseline. The ZIP contains the examples and records only.

## Independent preview comparison

The optional Edge check uses the same Rust detections and builds the expected text separately from the frozen labels. All 30 previews matched. For the 25 documents with sensitive data, each intercepted Copy request contained exactly the expected output. For the five remaining documents, Copy was disabled. The actual operating system clipboard was untouched. The detector report in AFTER.md describes the separate direct scorer run.

Run these commands from the project root in the prepared checkout. The first command refreshes the test executable used by the second command.

```powershell
./scripts/benchmark_text.ps1
node scripts/test.mjs --text-exports
```
