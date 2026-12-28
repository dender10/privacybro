# PrivacyBro | Complex layouts after layout changes

These are known regression images. The detector was tuned after the initial scan. One wrapped address counts once.

| Layout | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| 01-en-marina.png | 12 | 0 | 0 | 12 |
| 02-uk-insurance.png | 8 | 0 | 0 | 8 |
| 03-en-radio.png | 11 | 0 | 0 | 11 |
| 04-uk-courier.png | 4 | 0 | 0 | 4 |
| 05-uk-royalties.png | 21 | 0 | 0 | 21 |
| 06-en-dispute.png | 9 | 0 | 0 | 9 |
| 07-uk-shifts.png | 13 | 0 | 0 | 13 |
| 08-en-rewards.png | 5 | 0 | 0 | 5 |
| 09-en-metrics.png | 0 | 0 | 0 | 0 |
| 10-uk-catalogue.png | 0 | 0 | 0 | 0 |
| Total | 83 | 0 | 0 | 83 |

| Type | Full | Partial | Missed | Total |
|---|---:|---:|---:|---:|
| name | 32 | 0 | 0 | 32 |
| email | 16 | 0 | 0 | 16 |
| phone | 18 | 0 | 0 | 18 |
| card | 3 | 0 | 0 | 3 |
| iban | 7 | 0 | 0 | 7 |
| tax | 7 | 0 | 0 | 7 |

Unmatched suggestions: 0 (0 selected). Fully covered by any selected category: 83. Fully covered by the correct category if all suggestions are checked: 83.

The native scanner returned coordinates only. Full coverage requires every reference pixel inside a default-selected mask of the correct category. Reference pixels differ by more than 32 in at least one RGB channel between the browser screenshots with targets visible and hidden, within the rounded text rectangles. An unmatched suggestion touches no same-category target ink. The score does not measure spelling, excess mask area, export or performance on real private screenshots. The last two screens contain only controls.

Controls left entirely visible: 45 of 45. Controls are scored separately from sensitive targets. Each unchecked suggestion is excluded from default masking.

Answer key SHA-256 125062a39734720d4f8c8bdcffb8d7a3bf4a41c9bb9482e6adca9425a2dafc37

## 01-en-marina.png


12 suggestions, 0 unmatched, 0 unchecked.

## 02-uk-insurance.png


8 suggestions, 0 unmatched, 0 unchecked.

## 03-en-radio.png


11 suggestions, 0 unmatched, 0 unchecked.

## 04-uk-courier.png


4 suggestions, 0 unmatched, 0 unchecked.

## 05-uk-royalties.png


21 suggestions, 0 unmatched, 0 unchecked.

## 06-en-dispute.png


9 suggestions, 0 unmatched, 0 unchecked.

## 07-uk-shifts.png


13 suggestions, 0 unmatched, 0 unchecked.

## 08-en-rewards.png


5 suggestions, 0 unmatched, 0 unchecked.

## 09-en-metrics.png


0 suggestions, 0 unmatched, 0 unchecked.

## 10-uk-catalogue.png


0 suggestions, 0 unmatched, 0 unchecked.

On the ten complex layouts, selected mask area outside the browser text rectangles fell from 96,340 to 20,295 pixels (78.9% reduction). The separate NumPy comparison counted the union of selected rectangles including continuations, then removed all sensitive reference rectangles per image. This includes protective padding and is not a count of unrelated words obscured.
