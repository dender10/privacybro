# P032 mixed contact repairs and 65-screen regression

December 27, 2026. The scanner processed all 65 synthetic screenshots on Windows. A target counts only when the matching category covers all reference ink. Each occurrence counts separately. A control must stay entirely visible. Unmatched suggestions touch no target ink in their own category.

| Suite | Images | Default coverage | With suggestions | Clear controls | Unmatched |
|---|---:|---:|---:|---:|---:|
| Samples | 7 | 72/72 | 72/72 | No individual keys | 0 |
| Holdout | 8 | 69/69 | 69/69 | No individual keys | 0 |
| Context | 10 | 59/59 | 59/59 | 26/26 | 0 |
| Unseen | 10 | 51/51 | 51/51 | 30/30 | 0 |
| Complex | 10 | 83/83 | 83/83 | 45/45 | 0 |
| Challenge | 10 | 57/78 | 78/78 | 38/38 | 0 |
| Identity | 10 | 36/36 | 36/36 | 24/24 | 0 |
| Total | 65 | 427/448 | 448/448 | 163/163 | 0 |

All 55 earlier non-challenge screenshots retained their selected coverage. Overall, 57/65 images passed with the default selection, including ten empty selections. The other eight had deliberately damaged copies. Checking the suggestions on those eight produced full coverage across 65/65 images.

## Mixed challenge before and after

| Measure | P030 | P032 |
|---|---:|---:|
| Full default coverage | 50/78 | 57/78 |
| Full coverage with all suggestions | 67/78 | 78/78 |
| Damaged copies covered with suggestions | 16/21 | 21/21 |
| Labelled controls left visible | 25/38 | 38/38 |
| Unmatched suggestions | 17 | 0 |

The 21 unchecked occurrences comprise five names, eight emails and eight phones. All 33 originals, 18 similar but distinct contacts and six softened copies were selected automatically. In the updated offline viewer, toggle **Include unchecked masks in score** to compare both conditions. In the actual app, review each suggestion individually. A similar value can belong to someone else.

The changes address separated ID labels, UI headings mistaken for names, skipped or mixed-script display names, partial email masks, distorted phone glyphs and small phone text. The two new bounded OCR retries require evidence from other contacts. They can miss text when the supporting contact is absent or unreadable.

## Export checks

The Edge test replayed the coordinate-only native scanner output through the editor. All 49,744,890 default pixels matched the independent expected map, including 1,406,529 masked pixels and 19 selected two-part detections. A second pass compared another 4,822,484 pixels after accepting suggestions on eight images. Preview and decoded Save matched. Copy received identical PNG bytes. Save and Copy were intercepted in memory, so the native Windows clipboard and file dialog were outside this test.

These are known, tuned regression cases. They do not estimate accuracy on unfamiliar screenshots, measure exact OCR transcription or rule out excess coverage outside labelled controls. No input text was logged.
