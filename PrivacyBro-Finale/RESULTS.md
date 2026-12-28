# PrivacyBro | Final layout challenge · first pass

Ten fictional bilingual layouts. All eight categories appear on every screen. Damaged copies contain deliberately printed errors. Soft copies use small blurred text. Similar contacts represent distinct people. Operational IDs and IPs should remain visible.

| Category | Total | Selected | Including unchecked |
|---|---:|---:|---:|
| name | 20 | 16 | 16 |
| email | 28 | 26 | 26 |
| phone | 28 | 25 | 25 |
| card | 11 | 8 | 8 |
| iban | 10 | 5 | 5 |
| tax | 12 | 8 | 8 |
| passport | 14 | 7 | 7 |
| identity | 12 | 5 | 5 |

## Recovery by printed condition

| Condition | Count | Correct default | Correct with suggestions | Any default | Any with suggestions |
|---|---:|---:|---:|---:|---:|
| original | 80 | 62 | 62 | 64 | 68 |
| similar | 8 | 7 | 7 | 7 | 7 |
| damaged | 25 | 21 | 21 | 21 | 21 |
| soft | 22 | 10 | 10 | 11 | 11 |
| original name | 10 | 10 | 10 | 10 | 10 |
| original email | 10 | 10 | 10 | 10 | 10 |
| original phone | 10 | 9 | 9 | 9 | 9 |
| damaged email | 10 | 9 | 9 | 9 | 9 |
| damaged name | 5 | 3 | 3 | 3 | 3 |
| damaged phone | 10 | 9 | 9 | 9 | 9 |
| original card | 10 | 8 | 8 | 8 | 9 |
| original iban | 10 | 5 | 5 | 5 | 5 |
| original passport | 10 | 7 | 7 | 7 | 7 |
| original identity | 10 | 5 | 5 | 5 | 8 |
| original tax | 10 | 8 | 8 | 10 | 10 |
| soft email | 4 | 4 | 4 | 4 | 4 |
| soft phone | 4 | 3 | 3 | 3 | 3 |
| soft passport | 4 | 0 | 0 | 0 | 0 |
| soft card | 1 | 0 | 0 | 0 | 0 |
| similar email | 4 | 3 | 3 | 3 | 3 |
| similar phone | 4 | 4 | 4 | 4 | 4 |
| soft name | 5 | 3 | 3 | 3 | 3 |
| soft identity | 2 | 0 | 0 | 0 | 0 |
| soft tax | 2 | 0 | 0 | 1 | 1 |

Correct requires matching categories. Any counts full ink coverage by any category. With suggestions includes unchecked masks and simulates accepting every suggestion.
All sensitive ink covered on 1/10 positive screens by default and 1/10 with all suggestions. Controls touched with every suggestion enabled: 7/37.

A covered field can still have the wrong category. Review manually before sharing. These results describe the ten constructed cases only.


| Layout | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| 01-radio.png | 11 | 0 | 2 | 13 |
| 02-receipt.png | 9 | 0 | 3 | 12 |
| 03-merge.png | 11 | 0 | 3 | 14 |
| 04-yard.png | 10 | 1 | 4 | 15 |
| 05-proof.png | 13 | 1 | 1 | 15 |
| 06-vault.png | 8 | 0 | 5 | 13 |
| 07-shift.png | 13 | 0 | 1 | 14 |
| 08-reel.png | 13 | 0 | 0 | 13 |
| 09-fax.png | 2 | 1 | 9 | 12 |
| 10-steps.png | 10 | 0 | 4 | 14 |
| Total | 100 | 3 | 32 | 135 |

| Type | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| name | 16 | 0 | 4 | 20 |
| email | 26 | 1 | 1 | 28 |
| phone | 25 | 1 | 2 | 28 |
| card | 8 | 0 | 3 | 11 |
| iban | 5 | 1 | 4 | 10 |
| tax | 8 | 0 | 4 | 12 |
| passport | 7 | 0 | 7 | 14 |
| identity | 5 | 0 | 7 | 12 |

Unmatched suggestions: 19 (12 selected). Fully covered by any selected category: 103. Fully covered by the correct category if all suggestions are checked: 100.

The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. Every screen includes controls.

Controls left entirely visible: 31 of 37. Controls are scored separately from sensitive targets. Each unchecked suggestion is excluded from default masking.

Answer key SHA-256 819af37383020c7fff640f51397c16b330269f86a55ef95ed82f58814f8adeb0

## 01-radio.png

- Target 5, name at [101, 467] was missed. 548 of 548 reference pixels uncovered. All suggestions cover it: False.
- Control 9 at [582, 680] was masked.
- Target 11, identity at [1028, 182] was missed. 416 of 416 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (1020, 155), low priority.
- Unmatched phone at (578, 683), medium priority.

13 suggestions, 2 unmatched, 1 unchecked.

## 02-receipt.png

- Control 1 at [326, 249] was masked.
- Target 4, identity at [335, 358] was missed. 343 of 343 reference pixels uncovered. All suggestions cover it: False.
- Target 13, passport at [46, 833] was missed. 266 of 266 reference pixels uncovered. All suggestions cover it: False.
- Target 16, card at [46, 902] was missed. 483 of 483 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (323, 251), medium priority.
- Unmatched phone at (331, 360), low priority.
- Unmatched name at (44, 621), low priority.
- Unmatched name at (167, 803), medium priority.

13 suggestions, 4 unmatched, 2 unchecked.

## 03-merge.png

- Target 14, iban at [337, 647] was missed. 1304 of 1304 reference pixels uncovered. All suggestions cover it: False.
- Target 17, name at [195, 739] was missed. 360 of 360 reference pixels uncovered. All suggestions cover it: False.
- Target 18, identity at [661, 739] was missed. 287 of 287 reference pixels uncovered. All suggestions cover it: False.

11 suggestions, 0 unmatched, 0 unchecked.

## 04-yard.png

- Target 2, passport at [48, 295] was missed. 343 of 343 reference pixels uncovered. All suggestions cover it: False.
- Control 10 at [767, 364] was masked.
- Target 14, name at [917, 285] was missed. 395 of 395 reference pixels uncovered. All suggestions cover it: False.
- Target 15, passport at [917, 337] was missed. 266 of 266 reference pixels uncovered. All suggestions cover it: False.
- Target 16, identity at [917, 360] was missed. 303 of 303 reference pixels uncovered. All suggestions cover it: False.
- Target 18, iban at [378, 634] was partial. 44 of 1541 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (764, 367), high priority.
- Unmatched phone at (45, 475), low priority.

13 suggestions, 2 unmatched, 1 unchecked.

## 05-proof.png

- Target 8, iban at [303, 537] was missed. 1888 of 1888 reference pixels uncovered. All suggestions cover it: False.
- Control 17 at [948, 423] was masked.
- Target 18, email at [732, 561] was partial. 152 of 765 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (944, 425), medium priority.
- Unmatched phone at (548, 537), low priority.
- Unmatched card at (355, 538), medium priority.

19 suggestions, 3 unmatched, 1 unchecked.

## 06-vault.png

- Target 4, passport at [185, 267] was missed. 375 of 375 reference pixels uncovered. All suggestions cover it: False.
- Target 5, identity at [203, 298] was missed. 407 of 407 reference pixels uncovered. All suggestions cover it: False.
- Target 6, tax at [176, 329] was missed. 461 of 461 reference pixels uncovered. All suggestions cover it: False.
- Target 7, card at [220, 440] was missed. 763 of 763 reference pixels uncovered. All suggestions cover it: False.
- Target 17, tax at [686, 553] was missed. 374 of 374 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (163, 329), medium priority.
- Unmatched phone at (208, 440), low priority.
- Unmatched phone at (684, 553), medium priority.

11 suggestions, 3 unmatched, 1 unchecked.

## 07-shift.png

- Control 11 at [666, 408] was masked.
- Target 17, phone at [947, 484] was missed. 359 of 359 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (662, 410), medium priority.

14 suggestions, 1 unmatched, 0 unchecked.

## 08-reel.png


13 suggestions, 0 unmatched, 0 unchecked.

## 09-fax.png

- Target 3, phone at [73, 407] was missed. 532 of 532 reference pixels uncovered. All suggestions cover it: False.
- Target 4, passport at [472, 272] was missed. 439 of 439 reference pixels uncovered. All suggestions cover it: False.
- Target 5, identity at [474, 336] was missed. 413 of 413 reference pixels uncovered. All suggestions cover it: False.
- Target 6, tax at [475, 400] was missed. 448 of 448 reference pixels uncovered. All suggestions cover it: False.
- Target 7, card at [668, 449] was missed. 639 of 639 reference pixels uncovered. All suggestions cover it: False.
- Target 8, iban at [567, 487] was missed. 1256 of 1256 reference pixels uncovered. All suggestions cover it: False.
- Target 12, email at [479, 583] was missed. 988 of 988 reference pixels uncovered. All suggestions cover it: False.
- Target 13, phone at [479, 611] was partial. 1 of 477 reference pixels uncovered. All suggestions cover it: False.
- Target 14, passport at [480, 642] was missed. 259 of 259 reference pixels uncovered. All suggestions cover it: False.
- Target 15, tax at [480, 667] was missed. 295 of 295 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (473, 400), medium priority.

4 suggestions, 1 unmatched, 0 unchecked.

## 10-steps.png

- Target 5, identity at [421, 385] was missed. 387 of 387 reference pixels uncovered. All suggestions cover it: False.
- Target 7, name at [70, 476] was missed. 457 of 457 reference pixels uncovered. All suggestions cover it: False.
- Target 8, passport at [181, 479] was missed. 299 of 299 reference pixels uncovered. All suggestions cover it: False.
- Target 10, iban at [340, 633] was missed. 1268 of 1268 reference pixels uncovered. All suggestions cover it: False.
- Control 18 at [413, 1080] was masked.
- Unmatched phone at (418, 387), low priority.
- Unmatched card at (338, 657), medium priority.
- Unmatched phone at (410, 1082), high priority.

13 suggestions, 3 unmatched, 1 unchecked.
