# PrivacyBro | Eight-category stress test · first pass

Ten fictional bilingual layouts. All eight categories appear on every screen. Damaged copies contain deliberately printed errors. Soft copies use small blurred text. Similar contacts represent distinct people. Operational IDs and IPs should remain visible.

| Category | Total | Selected | Including unchecked |
|---|---:|---:|---:|
| name | 19 | 13 | 16 |
| email | 27 | 18 | 25 |
| phone | 27 | 17 | 26 |
| card | 11 | 10 | 10 |
| iban | 11 | 10 | 10 |
| tax | 14 | 10 | 10 |
| passport | 13 | 11 | 11 |
| identity | 12 | 10 | 10 |

## Recovery by printed condition

| Condition | Count | Correct default | Correct with suggestions | Any default | Any with suggestions |
|---|---:|---:|---:|---:|---:|
| original | 80 | 76 | 76 | 77 | 78 |
| similar | 18 | 13 | 13 | 15 | 16 |
| damaged | 22 | 0 | 19 | 0 | 19 |
| soft | 14 | 10 | 10 | 11 | 11 |
| original name | 10 | 9 | 9 | 9 | 9 |
| original email | 10 | 10 | 10 | 10 | 10 |
| original phone | 10 | 10 | 10 | 10 | 10 |
| original passport | 10 | 10 | 10 | 10 | 10 |
| original identity | 10 | 9 | 9 | 9 | 10 |
| original tax | 10 | 9 | 9 | 10 | 10 |
| original card | 10 | 10 | 10 | 10 | 10 |
| original iban | 10 | 9 | 9 | 9 | 9 |
| damaged email | 9 | 0 | 7 | 0 | 7 |
| damaged phone | 9 | 0 | 9 | 0 | 9 |
| similar email | 6 | 6 | 6 | 6 | 6 |
| similar phone | 6 | 6 | 6 | 6 | 6 |
| soft name | 3 | 3 | 3 | 3 | 3 |
| similar name | 2 | 1 | 1 | 1 | 1 |
| similar tax | 2 | 0 | 0 | 2 | 2 |
| soft email | 2 | 2 | 2 | 2 | 2 |
| soft phone | 2 | 1 | 1 | 1 | 1 |
| damaged name | 4 | 0 | 3 | 0 | 3 |
| soft iban | 1 | 1 | 1 | 1 | 1 |
| similar passport | 1 | 0 | 0 | 0 | 0 |
| similar identity | 1 | 0 | 0 | 0 | 1 |
| soft passport | 2 | 1 | 1 | 1 | 1 |
| soft tax | 2 | 1 | 1 | 2 | 2 |
| soft card | 1 | 0 | 0 | 0 | 0 |
| soft identity | 1 | 1 | 1 | 1 | 1 |

Correct requires matching categories. Any counts full ink coverage by any category. With suggestions includes unchecked masks and simulates accepting every suggestion.
All sensitive ink covered on 0/10 positive screens by default and 5/10 with all suggestions. Controls touched with every suggestion enabled: 1/45.

A covered field can still have the wrong category. Review manually before sharing. These results describe the ten constructed cases only.


| Layout | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| 01-itinerary.png | 11 | 0 | 2 | 13 |
| 02-claims.png | 7 | 0 | 3 | 10 |
| 03-fellows.png | 9 | 0 | 6 | 15 |
| 04-signature.png | 10 | 0 | 2 | 12 |
| 05-museum.png | 11 | 0 | 2 | 13 |
| 06-console.png | 8 | 0 | 3 | 11 |
| 07-vendor.png | 11 | 0 | 3 | 14 |
| 08-tour.png | 9 | 0 | 4 | 13 |
| 09-embassy.png | 9 | 0 | 8 | 17 |
| 10-portal.png | 14 | 0 | 2 | 16 |
| Total | 99 | 0 | 35 | 134 |

| Type | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| name | 13 | 0 | 6 | 19 |
| email | 18 | 0 | 9 | 27 |
| phone | 17 | 0 | 10 | 27 |
| card | 10 | 0 | 1 | 11 |
| iban | 10 | 0 | 1 | 11 |
| tax | 10 | 0 | 4 | 14 |
| passport | 11 | 0 | 2 | 13 |
| identity | 10 | 0 | 2 | 12 |

Unmatched suggestions: 14 (12 selected). Fully covered by any selected category: 103. Fully covered by the correct category if all suggestions are checked: 118.

The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. Every screen includes controls.

Controls left entirely visible: 44 of 45. Controls are scored separately from sensitive targets. Each unchecked suggestion is excluded from default masking.

Answer key SHA-256 8103492ef92c6513ab29505f47b176b7cb34f9d43e7d525e8912ee5cc30bfcd3

## 01-itinerary.png

- Control 4 at [332, 341] was masked.
- Target 10, email at [911, 389] was missed. 1132 of 1132 reference pixels uncovered. All suggestions cover it: True.
- Target 11, phone at [911, 411] was missed. 456 of 456 reference pixels uncovered. All suggestions cover it: True.
- Unmatched name at (167, 20), medium priority.
- Unmatched name at (477, 148), high priority.
- Unmatched phone at (328, 343), medium priority.

16 suggestions, 3 unmatched, 2 unchecked.

## 02-claims.png

- Target 4, email at [42, 400] was missed. 1035 of 1035 reference pixels uncovered. All suggestions cover it: True.
- Target 5, phone at [42, 426] was missed. 486 of 486 reference pixels uncovered. All suggestions cover it: True.
- Target 10, iban at [43, 875] was missed. 1879 of 1879 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (38, 901), medium priority.

10 suggestions, 1 unmatched, 2 unchecked.

## 03-fellows.png

- Target 1, name at [65, 209] was missed. 405 of 405 reference pixels uncovered. All suggestions cover it: False.
- Target 4, tax at [894, 209] was missed. 374 of 374 reference pixels uncovered. All suggestions cover it: False.
- Target 6, name at [65, 260] was missed. 397 of 397 reference pixels uncovered. All suggestions cover it: False.
- Target 9, tax at [894, 260] was missed. 392 of 392 reference pixels uncovered. All suggestions cover it: False.
- Target 16, phone at [1054, 416] was missed. 419 of 419 reference pixels uncovered. All suggestions cover it: False.
- Target 17, name at [1054, 465] was missed. 444 of 444 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (890, 211), medium priority.
- Unmatched phone at (890, 262), medium priority.

11 suggestions, 2 unmatched, 0 unchecked.

## 04-signature.png

- Target 11, email at [678, 418] was missed. 1045 of 1045 reference pixels uncovered. All suggestions cover it: False.
- Target 12, phone at [678, 446] was missed. 494 of 494 reference pixels uncovered. All suggestions cover it: True.

11 suggestions, 0 unmatched, 1 unchecked.

## 05-museum.png

- Target 17, email at [761, 571] was missed. 1021 of 1021 reference pixels uncovered. All suggestions cover it: True.
- Target 18, phone at [761, 597] was missed. 436 of 436 reference pixels uncovered. All suggestions cover it: True.
- Unmatched name at (47, 158), medium priority.

14 suggestions, 1 unmatched, 2 unchecked.

## 06-console.png

- Target 15, email at [661, 506] was missed. 981 of 981 reference pixels uncovered. All suggestions cover it: False.
- Target 16, phone at [661, 530] was missed. 470 of 470 reference pixels uncovered. All suggestions cover it: True.
- Target 17, name at [661, 553] was missed. 602 of 602 reference pixels uncovered. All suggestions cover it: True.
- Unmatched name at (47, 203), high priority.

11 suggestions, 1 unmatched, 2 unchecked.

## 07-vendor.png

- Target 16, name at [54, 554] was missed. 507 of 507 reference pixels uncovered. All suggestions cover it: True.
- Target 17, email at [473, 554] was missed. 1086 of 1086 reference pixels uncovered. All suggestions cover it: True.
- Target 18, phone at [710, 554] was missed. 446 of 446 reference pixels uncovered. All suggestions cover it: True.
- Unmatched name at (497, 148), high priority.

15 suggestions, 1 unmatched, 3 unchecked.

## 08-tour.png

- Target 6, identity at [545, 507] was missed. 386 of 386 reference pixels uncovered. All suggestions cover it: False.
- Target 9, email at [43, 730] was missed. 895 of 895 reference pixels uncovered. All suggestions cover it: True.
- Target 10, phone at [43, 757] was missed. 413 of 413 reference pixels uncovered. All suggestions cover it: True.
- Target 11, name at [43, 784] was missed. 470 of 470 reference pixels uncovered. All suggestions cover it: True.
- Unmatched phone at (541, 510), low priority.
- Unmatched name at (362, 686), medium priority.

14 suggestions, 2 unmatched, 4 unchecked.

## 09-embassy.png

- Target 8, passport at [273, 261] was missed. 356 of 356 reference pixels uncovered. All suggestions cover it: False.
- Target 9, identity at [486, 261] was missed. 381 of 381 reference pixels uncovered. All suggestions cover it: False.
- Target 10, tax at [700, 261] was missed. 437 of 437 reference pixels uncovered. All suggestions cover it: False.
- Target 15, email at [49, 527] was missed. 981 of 981 reference pixels uncovered. All suggestions cover it: True.
- Target 16, phone at [49, 550] was missed. 453 of 453 reference pixels uncovered. All suggestions cover it: True.
- Target 20, passport at [1025, 407] was missed. 313 of 313 reference pixels uncovered. All suggestions cover it: False.
- Target 21, tax at [1025, 459] was missed. 408 of 408 reference pixels uncovered. All suggestions cover it: False.
- Target 22, card at [1025, 511] was missed. 466 of 466 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (482, 262), low priority.
- Unmatched phone at (696, 263), medium priority.
- Unmatched phone at (1020, 460), medium priority.

14 suggestions, 3 unmatched, 3 unchecked.

## 10-portal.png

- Target 4, email at [49, 447] was missed. 1085 of 1085 reference pixels uncovered. All suggestions cover it: True.
- Target 5, phone at [49, 471] was missed. 504 of 504 reference pixels uncovered. All suggestions cover it: True.

16 suggestions, 0 unmatched, 2 unchecked.
