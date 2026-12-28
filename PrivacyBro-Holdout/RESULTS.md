# PrivacyBro | Fresh layout benchmark

These synthetic layouts were created and labelled before the first scan. The detector was unchanged. A repeated occurrence counts separately. A wrapped address counts once.

| Layout | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| 01-en-calendar.png | 7 | 0 | 0 | 7 |
| 02-uk-transfer.png | 4 | 0 | 1 | 5 |
| 03-mixed-dispatch.png | 17 | 1 | 0 | 18 |
| 04-uk-mobile-directory.png | 15 | 0 | 0 | 15 |
| 05-en-checkout.png | 4 | 0 | 0 | 4 |
| 06-uk-invoice.png | 7 | 0 | 0 | 7 |
| 07-mixed-live.png | 12 | 0 | 1 | 13 |
| 08-control-storage.png | 0 | 0 | 0 | 0 |
| Total | 66 | 1 | 2 | 69 |

| Type | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| name | 28 | 0 | 0 | 28 |
| email | 18 | 1 | 1 | 20 |
| phone | 17 | 0 | 0 | 17 |
| card | 2 | 0 | 0 | 2 |
| iban | 1 | 0 | 1 | 2 |

Unmatched suggestions: 3 (3 selected). Fully covered by any selected category: 66. Fully covered by the correct category if all suggestions are checked: 66.

The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. The control has no targets.

Answer key SHA-256 cbe8458b9baa111bb8850c088de45afbf2c1209ff690221261e6bbc0ca2c5833

## 01-en-calendar.png


7 suggestions, 0 unmatched, 0 unchecked.

## 02-uk-transfer.png

- Target 2, iban at [70, 768] was missed. 5208 of 5208 reference pixels uncovered. All suggestions cover it: False.
- Unmatched phone at (397, 774), medium priority.

5 suggestions, 1 unmatched, 0 unchecked.

## 03-mixed-dispatch.png

- Target 8, email at [491, 323] was partial. 145 of 743 reference pixels uncovered. All suggestions cover it: False.

18 suggestions, 0 unmatched, 0 unchecked.

## 04-uk-mobile-directory.png


15 suggestions, 0 unmatched, 0 unchecked.

## 05-en-checkout.png


4 suggestions, 0 unmatched, 0 unchecked.

## 06-uk-invoice.png


7 suggestions, 0 unmatched, 0 unchecked.

## 07-mixed-live.png

- Target 6, email at [882, 177] was missed. 1278 of 1278 reference pixels uncovered. All suggestions cover it: False.

13 suggestions, 0 unmatched, 0 unchecked.

## 08-control-storage.png

- Unmatched phone at (937, 387), medium priority.
- Unmatched card at (906, 470), medium priority.

2 suggestions, 2 unmatched, 0 unchecked.
