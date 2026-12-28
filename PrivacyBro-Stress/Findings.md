# P033 first-pass findings

The unchanged P032 detector ran on ten new fabricated English and Ukrainian screens. Every image contains all eight categories and deliberately misleading controls. The first score uses automatic selections. The second includes every unchecked suggestion. The last column counts remaining exposures even if the mask category is wrong.

| Screenshot | Sensitive fields | Correct default | Correct with suggestions | Still exposed |
|---|---:|---:|---:|---:|
| 01-itinerary.png | 13 | 11 | 13 | 0 |
| 02-claims.png | 10 | 7 | 9 | 1 |
| 03-fellows.png | 15 | 9 | 9 | 4 |
| 04-signature.png | 12 | 10 | 11 | 1 |
| 05-museum.png | 13 | 11 | 13 | 0 |
| 06-console.png | 11 | 8 | 10 | 1 |
| 07-vendor.png | 14 | 11 | 14 | 0 |
| 08-tour.png | 13 | 9 | 12 | 0 |
| 09-embassy.png | 17 | 9 | 11 | 3 |
| 10-portal.png | 16 | 14 | 16 | 0 |
| Total | 134 | 99 | 118 | 10 |

Default selections covered all reference ink for 103 fields under any category. Including all suggestions raised this to 124, of which six had the wrong category. Zero screens had all sensitive ink covered automatically. Five were fully covered with every suggestion. Inspect the other five manually.

There were 14 unmatched suggestions, including 12 selected. An unmatched mask may cover a sensitive value under the wrong category. Only one of 45 labelled controls was masked, a boarding ID on screen 1. The keys do not label every harmless word.

The two tables on screens 3 and 9 merit particular review. Together they account for 12 of the 16 category-specific failures. Screen 2 also has an exposed wrapped IBAN. See Review.html for overlays, RESULTS.md for category and condition breakdowns, and Audit.csv for individual fields.

These tests deliberately combine difficult cases and do not measure typical accuracy. The comparison uses reference ink and scanner coordinates. It does not verify exported files or exact OCR transcription. No thresholds, rules or models were changed. Frozen.json records SHA-256 hashes of the PNGs, answer key, production rule files, Python workers, OCR weights, ONNX model and the production portion of the native worker before its test module.
