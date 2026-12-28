# P042 · Offline comparison on 180 frozen documents

The eight-category test has 485 target occurrences, including 190 names. The rules are the current P040 desktop text detector. The AI uses the local screenshot person model directly on text. No OCR was needed.

## All eight categories

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 384/485 | 91.9% | 79.2% | 85.0% | 27 | 388 | 3 | 94 | 65 | 25 | 97 |
| AI | 142/485 | 80.7% | 29.3% | 43.0% | 8 | 143 | 16 | 326 | 147 | 0 | 32 |
| Hybrid | 436/485 | 89.5% | 89.9% | 89.7% | 30 | 440 | 12 | 33 | 34 | 25 | 117 |
| Agreement | 406/485 | 93.5% | 83.7% | 88.4% | 23 | 410 | 1 | 74 | 53 | 24 | 106 |
| Rules with suggestions | 443/485 | 81.7% | 91.3% | 86.3% | 79 | 452 | 11 | 22 | 25 | 73 | 106 |
| Worker scores | 148/485 | 82.7% | 30.5% | 44.6% | 8 | 149 | 15 | 321 | 148 | 0 | 30 |
| Confirm only | 424/485 | 92.6% | 87.4% | 89.9% | 27 | 428 | 3 | 54 | 41 | 25 | 116 |
| Worker hybrid | 440/485 | 89.2% | 90.7% | 90.0% | 32 | 444 | 11 | 30 | 34 | 25 | 118 |

## Names only

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 105/190 | 94.6% | 55.3% | 69.8% | 4 | 105 | 2 | 83 | 60 | 1 | 118 |
| AI | 142/190 | 80.7% | 74.7% | 77.6% | 8 | 143 | 16 | 31 | 35 | 0 | 138 |
| Hybrid | 157/190 | 87.2% | 82.6% | 84.9% | 7 | 157 | 11 | 22 | 25 | 1 | 151 |
| Agreement | 127/190 | 100.0% | 66.8% | 80.1% | 0 | 127 | 0 | 63 | 46 | 0 | 134 |
| Rules with suggestions | 164/190 | 75.2% | 86.3% | 80.4% | 44 | 164 | 10 | 16 | 20 | 37 | 134 |
| Worker scores | 148/190 | 82.7% | 77.9% | 80.2% | 8 | 149 | 15 | 26 | 34 | 0 | 139 |
| Confirm only | 145/190 | 96.0% | 76.3% | 85.0% | 4 | 145 | 2 | 43 | 33 | 1 | 145 |
| Worker hybrid | 161/190 | 86.6% | 84.7% | 85.6% | 9 | 161 | 10 | 19 | 24 | 1 | 150 |

Only name predictions count in this table. For example a name guessed inside an email counts as an extra name here, and as a boundary or category error in the all-category table.

## How to read the scores

Exact matches require both original UTF-16 boundaries and the correct category. Precision is exact matches divided by predictions. Recall is exact matches divided by targets. F1 is their harmonic mean. Extra means no overlap with a target. Hidden includes full coverage under an incorrect category or wider span. Partial leaves some characters visible. Visible means no coverage. Docs exposed counts documents with any partial or visible target. Controls hit counts annotated items that should stay visible. Perfect docs require exact agreement, including negatives.

## Methods fixed before the first comparison

- **Rules** uses the high and medium tiers selected by the app. **Rules with suggestions** also selects every low-tier guess.

- **AI** runs the local person recognizer on the complete document with the same CPU loader and first-subtoken scoring as the screenshot worker. Only people map to a supported PrivacyBro category. The model has no email, phone, card, IBAN, passport, identity or tax labels. The other model classes remain unused.

- **Hybrid** preserves every default result. It adds an AI name if its boundaries agree exactly with a low-tier rule name or every word has person score at least 0.90. Additions may not overlap a default. This produced 52 exact additions, 14 other overlaps and 3 unrelated additions.

- **Agreement** keeps default non-name results and requires exact agreement between AI and any rule tier for every name. This can remove correct defaults.

- **Worker scores** calls the existing People.score on each document with plain-text tokens standing in for OCR words. The worker limits chunks to 20 words, applies its capitalization gate and can truncate at 96 subtokens. It returned model status on all 180 documents. The worker returns combined person confidence, so this variant merges adjacent positive words without begin tags.

## Exploratory follow-ups after seeing the first results

- **Confirm only** retains the defaults and promotes only low-tier names that AI matches exactly. **Worker hybrid** repeats the additive hybrid using the short-context worker scores. Neither was evaluated on a new holdout.

## Reproducibility

The model is Davlan/distilbert-base-multilingual-cased-ner-hrl in worker/ner/model_quantized.onnx. SHA-256 is 24a0b98f4dd4cd92842f5a541272f86f760225a64a29928eddef14bdb2edb986. ONNX Runtime 1.23.2 on CPU, tokenizers 0.22.1. The text adapter retains internal hyphens and apostrophes, splits punctuation, and never joins words across a line break. The first subtoken must score at least 0.50 for B-PER plus I-PER. In the full-document variant a stronger begin tag starts a new name. The longest document encoded to 123 tokens, below the 512 limit. No full document was truncated.

Run .venv/Scripts/python.exe -B scripts/benchmark_p042.py --verify to replay the original AI comparison against rules-before.json, the frozen output captured before implementation. For the current scanner, see [implemented results](AFTER.md). The audit file contains only categories and offsets for the fictional documents.

P039 and P040 were used for previous tuning. P041 was unseen at its first rules run and informed this experiment. All labels are synthetic, with no independent human scoring. These results describe this corpus only.

## P041 · all categories

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 212/313 | 86.2% | 67.7% | 75.8% | 27 | 216 | 3 | 94 | 65 | 25 | 37 |
| AI | 82/313 | 75.9% | 26.2% | 39.0% | 5 | 83 | 14 | 216 | 99 | 0 | 20 |
| Hybrid | 264/313 | 83.8% | 84.3% | 84.1% | 30 | 268 | 12 | 33 | 34 | 25 | 57 |
| Agreement | 242/313 | 89.6% | 77.3% | 83.0% | 23 | 246 | 1 | 66 | 48 | 24 | 51 |
| Rules with suggestions | 271/313 | 73.2% | 86.6% | 79.4% | 79 | 280 | 11 | 22 | 25 | 73 | 46 |
| Worker scores | 87/313 | 79.1% | 27.8% | 41.1% | 5 | 88 | 12 | 213 | 100 | 0 | 18 |
| Confirm only | 252/313 | 88.1% | 80.5% | 84.1% | 27 | 256 | 3 | 54 | 41 | 25 | 56 |
| Worker hybrid | 268/313 | 84.0% | 85.6% | 84.8% | 30 | 272 | 11 | 30 | 34 | 25 | 60 |

### P041 · names only

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 37/122 | 86.0% | 30.3% | 44.8% | 4 | 37 | 2 | 83 | 60 | 1 | 58 |
| AI | 82/122 | 75.9% | 67.2% | 71.3% | 5 | 83 | 14 | 25 | 30 | 0 | 86 |
| Hybrid | 89/122 | 79.5% | 73.0% | 76.1% | 7 | 89 | 11 | 22 | 25 | 1 | 91 |
| Agreement | 67/122 | 100.0% | 54.9% | 70.9% | 0 | 67 | 0 | 55 | 41 | 0 | 79 |
| Rules with suggestions | 96/122 | 64.0% | 78.7% | 70.6% | 44 | 96 | 10 | 16 | 20 | 37 | 74 |
| Worker scores | 87/122 | 79.1% | 71.3% | 75.0% | 5 | 88 | 12 | 22 | 29 | 0 | 86 |
| Confirm only | 77/122 | 92.8% | 63.1% | 75.1% | 4 | 77 | 2 | 43 | 33 | 1 | 85 |
| Worker hybrid | 93/122 | 80.2% | 76.2% | 78.2% | 7 | 93 | 10 | 19 | 24 | 1 | 92 |

## P039 · all categories

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 90/90 | 100.0% | 100.0% | 100.0% | 0 | 90 | 0 | 0 | 0 | 0 | 30 |
| AI | 35/90 | 94.6% | 38.9% | 55.1% | 2 | 35 | 0 | 55 | 25 | 0 | 5 |
| Hybrid | 90/90 | 100.0% | 100.0% | 100.0% | 0 | 90 | 0 | 0 | 0 | 0 | 30 |
| Agreement | 90/90 | 100.0% | 100.0% | 100.0% | 0 | 90 | 0 | 0 | 0 | 0 | 30 |
| Rules with suggestions | 90/90 | 100.0% | 100.0% | 100.0% | 0 | 90 | 0 | 0 | 0 | 0 | 30 |
| Worker scores | 35/90 | 97.2% | 38.9% | 55.6% | 1 | 35 | 0 | 55 | 25 | 0 | 5 |
| Confirm only | 90/90 | 100.0% | 100.0% | 100.0% | 0 | 90 | 0 | 0 | 0 | 0 | 30 |
| Worker hybrid | 90/90 | 100.0% | 100.0% | 100.0% | 0 | 90 | 0 | 0 | 0 | 0 | 30 |

### P039 · names only

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 35/35 | 100.0% | 100.0% | 100.0% | 0 | 35 | 0 | 0 | 0 | 0 | 30 |
| AI | 35/35 | 94.6% | 100.0% | 97.2% | 2 | 35 | 0 | 0 | 0 | 0 | 28 |
| Hybrid | 35/35 | 100.0% | 100.0% | 100.0% | 0 | 35 | 0 | 0 | 0 | 0 | 30 |
| Agreement | 35/35 | 100.0% | 100.0% | 100.0% | 0 | 35 | 0 | 0 | 0 | 0 | 30 |
| Rules with suggestions | 35/35 | 100.0% | 100.0% | 100.0% | 0 | 35 | 0 | 0 | 0 | 0 | 30 |
| Worker scores | 35/35 | 97.2% | 100.0% | 98.6% | 1 | 35 | 0 | 0 | 0 | 0 | 29 |
| Confirm only | 35/35 | 100.0% | 100.0% | 100.0% | 0 | 35 | 0 | 0 | 0 | 0 | 30 |
| Worker hybrid | 35/35 | 100.0% | 100.0% | 100.0% | 0 | 35 | 0 | 0 | 0 | 0 | 30 |

## P040 · all categories

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 82/82 | 100.0% | 100.0% | 100.0% | 0 | 82 | 0 | 0 | 0 | 0 | 30 |
| AI | 25/82 | 80.6% | 30.5% | 44.2% | 1 | 25 | 2 | 55 | 23 | 0 | 7 |
| Hybrid | 82/82 | 100.0% | 100.0% | 100.0% | 0 | 82 | 0 | 0 | 0 | 0 | 30 |
| Agreement | 74/82 | 100.0% | 90.2% | 94.9% | 0 | 74 | 0 | 8 | 5 | 0 | 25 |
| Rules with suggestions | 82/82 | 100.0% | 100.0% | 100.0% | 0 | 82 | 0 | 0 | 0 | 0 | 30 |
| Worker scores | 26/82 | 78.8% | 31.7% | 45.2% | 2 | 26 | 3 | 53 | 23 | 0 | 7 |
| Confirm only | 82/82 | 100.0% | 100.0% | 100.0% | 0 | 82 | 0 | 0 | 0 | 0 | 30 |
| Worker hybrid | 82/82 | 97.6% | 100.0% | 98.8% | 2 | 82 | 0 | 0 | 0 | 0 | 28 |

### P040 · names only

| Method | Exact | Precision | Recall | F1 | Extra | Hidden | Partial | Visible | Docs exposed | Controls hit | Perfect docs |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Rules | 33/33 | 100.0% | 100.0% | 100.0% | 0 | 33 | 0 | 0 | 0 | 0 | 30 |
| AI | 25/33 | 80.6% | 75.8% | 78.1% | 1 | 25 | 2 | 6 | 5 | 0 | 24 |
| Hybrid | 33/33 | 100.0% | 100.0% | 100.0% | 0 | 33 | 0 | 0 | 0 | 0 | 30 |
| Agreement | 25/33 | 100.0% | 75.8% | 86.2% | 0 | 25 | 0 | 8 | 5 | 0 | 25 |
| Rules with suggestions | 33/33 | 100.0% | 100.0% | 100.0% | 0 | 33 | 0 | 0 | 0 | 0 | 30 |
| Worker scores | 26/33 | 78.8% | 78.8% | 78.8% | 2 | 26 | 3 | 4 | 5 | 0 | 24 |
| Confirm only | 33/33 | 100.0% | 100.0% | 100.0% | 0 | 33 | 0 | 0 | 0 | 0 | 30 |
| Worker hybrid | 33/33 | 94.3% | 100.0% | 97.1% | 2 | 33 | 0 | 0 | 0 | 0 | 28 |

## Name scores by document language

UK denotes Ukrainian, EN English and MIX mixed-language documents. These groups use the document language, not the spelling of individual names.

| Language | Docs | Method | Names | Exact | Precision | Recall | Extra | Exposed names |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| EN | 72 | Rules | 67 | 34 | 91.9% | 50.7% | 3 | 33 |
| EN | 72 | AI | 67 | 42 | 76.4% | 62.7% | 0 | 25 |
| EN | 72 | Hybrid | 67 | 55 | 82.1% | 82.1% | 3 | 12 |
| EN | 72 | Agreement | 67 | 39 | 100.0% | 58.2% | 0 | 28 |
| UK | 64 | Rules | 65 | 33 | 91.7% | 50.8% | 1 | 32 |
| UK | 64 | AI | 65 | 50 | 79.4% | 76.9% | 5 | 14 |
| UK | 64 | Hybrid | 65 | 52 | 86.7% | 80.0% | 2 | 13 |
| UK | 64 | Agreement | 65 | 41 | 100.0% | 63.1% | 0 | 24 |
| MIX | 44 | Rules | 58 | 38 | 100.0% | 65.5% | 0 | 20 |
| MIX | 44 | AI | 58 | 50 | 86.2% | 86.2% | 3 | 8 |
| MIX | 44 | Hybrid | 58 | 50 | 94.3% | 86.2% | 2 | 8 |
| MIX | 44 | Agreement | 58 | 47 | 100.0% | 81.0% | 0 | 11 |

[Per-document comparisons](DOCUMENTS.md)
