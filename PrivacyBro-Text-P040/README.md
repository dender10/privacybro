# P040 · Plain text before and after

The default selection now covers all 82 labelled values across these 30 fictional documents. The original detector left 29 values visible and hid another four under the wrong category. The fix removed nine extra redactions, so the six documents containing only controls stay unchanged.

Open the [original results](RESULTS.md) or the [rerun](AFTER.md) for each document. Both reports use the same numbered files and frozen answer key. Each occurrence counts once. An exact match needs the correct category and both boundaries.

| Measure | Default before | Default after | All before | All after |
|---|---:|---:|---:|---:|
| Exact matches | 49/82 | 82/82 | 69/82 | 82/82 |
| Completely visible | 29 | 0 | 8 | 0 |
| Hidden under the wrong category | 4 | 0 | 5 | 0 |
| Extra predictions | 9 | 0 | 23 | 0 |
| Controls untouched | 43/52 | 52/52 | 33/52 | 52/52 |
| Documents exactly correct | 10/30 | 30/30 | 9/30 | 30/30 |

## What changed

- The rules now recognize multiple initials, surname particles and more context for unfamiliar names in dialogue, calendars and documents. Default name matches improved from 9 to 33 of 33.
- The parser uses nearby labels in stacked forms and consistent table columns. Quoted surname-first names stay together. Tax IDs improved from 1 to 5 of 5, identity numbers from 4 to 5 of 5 and passports from 3 to 6 of 6.
- Nonbreaking spaces inside a telephone number preserve the original selection boundaries. Phone matches improved from 10 to 11 of 11. Email, card and IBAN scores stayed perfect.
- Labels for operational IDs and context around place names, titles and headings reduce unnecessary redactions. For example, in [19](19.txt) the same digits can appear in both an ordinary badge number and a sensitive national ID.

Edge checked 30 previews, 24 intercepted copies and six cases with Copy disabled. Compare [original positions](predictions.json) with [updated positions](predictions-after.json). Both files contain offsets, categories and tiers for fictional examples. The original ZIP preserves the first run.

These are known regression examples. The rules can still miss unfamiliar people, confuse titles with names or misread irregular tables. Review the preview before copying. The table reader expects one record per line and a consistent column count. No new address category was added.

## What the original detector missed with all suggestions

- [01](01.txt) misses both Zoë van der Meer and N. J. Walsh.
- [10](10.txt) misses both surname-first CSV names.
- [02](02.txt), [18](18.txt) and [20](20.txt) each miss one passport. The surrounding text uses a qualified label, a series description or a line break.
- [21](21.txt) misses a Ukrainian phone number separated by nonbreaking spaces.

Four tax IDs and one personal ID in [13](13.txt), [14](14.txt) and [20](20.txt) are covered as phones with all suggestions. These are category errors, separate from the eight leaks.

All nine default extra predictions were operational numbers. Examples include a JSON device identifier, CSV badge IDs and an inventory serial number that looks like a card. Selecting every suggestion also hides names of places, films and events. A reviewer should inspect the optional matches individually.

## Original baseline method and limits

Before scoring, the examples and UTF-16 answer key were frozen in Frozen.json. The two runs gave identical reports. The harness compiles the current Rust rules in a test directory. The TypeScript redaction function was compared with a second implementation on the 60 default and all-suggestion outputs. See predictions.json for the original boundaries and tiers. No app, clipboard or OCR tests were needed for this text-only baseline.

From the prepared Windows checkout run ./scripts/benchmark_text.ps1 -P040 to score the current detector. The original report and predictions remain separate. The first run preceded tuning. Codex GPT-6 wrote the examples, labels and checks. Independent human review is pending.
