# PrivacyBro | Context benchmark

These synthetic layouts were created and labelled before the first scan. The detector was unchanged. A repeated occurrence counts separately. A wrapped address counts once.

| Layout | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| 01-en-rental.png | 4 | 0 | 1 | 5 |
| 02-uk-creator.png | 4 | 0 | 0 | 4 |
| 03-en-payout.png | 3 | 0 | 2 | 5 |
| 04-uk-pickup.png | 4 | 0 | 1 | 5 |
| 05-mixed-accreditation.png | 21 | 0 | 0 | 21 |
| 06-uk-grant.png | 7 | 0 | 1 | 8 |
| 07-en-travel.png | 5 | 0 | 0 | 5 |
| 08-mixed-reconciliation.png | 5 | 0 | 1 | 6 |
| 09-en-control.png | 0 | 0 | 0 | 0 |
| 10-uk-control.png | 0 | 0 | 0 | 0 |
| Total | 53 | 0 | 6 | 59 |

| Type | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| name | 19 | 0 | 2 | 21 |
| email | 15 | 0 | 0 | 15 |
| phone | 14 | 0 | 0 | 14 |
| card | 1 | 0 | 1 | 2 |
| iban | 3 | 0 | 0 | 3 |
| tax | 1 | 0 | 3 | 4 |

Unmatched suggestions: 18 (18 selected). Fully covered by any selected category: 56. Fully covered by the correct category if all suggestions are checked: 53.

The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. The last two screens contain only controls.

Controls left entirely visible: 12 of 26. Controls are scored separately from sensitive targets. Each unchecked suggestion is excluded from default masking.

Answer key SHA-256 3c968ba23701a0b97d45b8993a33fe7e5ba3384067139a4ed52cf00dba8a2173

## 01-en-rental.png

- Target 4, name at [665, 427] was missed. 360 of 360 reference pixels uncovered. All suggestions cover it: False.

4 suggestions, 0 unmatched, 0 unchecked.

## 02-uk-creator.png

- Control 5 at [150, 493] was masked.
- Unmatched phone at (146, 495), high priority.

5 suggestions, 1 unmatched, 0 unchecked.

## 03-en-payout.png

- Target 1, card at [82, 435] was missed. 4624 of 4624 reference pixels uncovered. All suggestions cover it: False.
- Target 4, tax at [610, 825] was missed. 1579 of 1579 reference pixels uncovered. All suggestions cover it: False.
- Control 6 at [513, 1131] was masked.
- Unmatched phone at (608, 833), medium priority.
- Unmatched card at (509, 1140), high priority.

5 suggestions, 2 unmatched, 0 unchecked.

## 04-uk-pickup.png

- Target 5, name at [150, 578] was missed. 411 of 411 reference pixels uncovered. All suggestions cover it: False.
- Unmatched name at (52, 76), medium priority.

5 suggestions, 1 unmatched, 0 unchecked.

## 05-mixed-accreditation.png

- Control 4 at [1005, 238] was masked.
- Control 8 at [1005, 298] was masked.
- Control 12 at [1005, 359] was masked.
- Control 16 at [1005, 419] was masked.
- Control 20 at [1005, 479] was masked.
- Control 24 at [1005, 539] was masked.
- Control 28 at [1005, 599] was masked.
- Unmatched phone at (1002, 240), medium priority.
- Unmatched phone at (1002, 300), medium priority.
- Unmatched phone at (1002, 361), medium priority.
- Unmatched phone at (1002, 421), medium priority.
- Unmatched phone at (1002, 481), medium priority.
- Unmatched phone at (1002, 541), medium priority.
- Unmatched phone at (1002, 601), medium priority.

28 suggestions, 7 unmatched, 0 unchecked.

## 06-uk-grant.png

- Target 2, tax at [216, 301] was missed. 594 of 594 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (213, 301), medium priority.

8 suggestions, 1 unmatched, 0 unchecked.

## 07-en-travel.png

- Control 2 at [638, 377] was masked.
- Unmatched card at (635, 380), medium priority.

6 suggestions, 1 unmatched, 0 unchecked.

## 08-mixed-reconciliation.png

- Target 3, tax at [1032, 300] was missed. 455 of 455 reference pixels uncovered. All suggestions cover it: False.
- Control 7 at [1032, 595] was masked.
- Unmatched phone at (1029, 303), high priority.
- Unmatched phone at (1029, 598), high priority.

7 suggestions, 2 unmatched, 0 unchecked.

## 09-en-control.png


0 suggestions, 0 unmatched, 0 unchecked.

## 10-uk-control.png

- Control 1 at [325, 212] was masked.
- Control 2 at [273, 259] was masked.
- Control 6 at [325, 619] was masked.
- Unmatched phone at (321, 215), high priority.
- Unmatched card at (269, 262), medium priority.
- Unmatched phone at (321, 621), medium priority.

3 suggestions, 3 unmatched, 0 unchecked.
