# P044 · Unfamiliar names and confusing numbers

**P044 update** · [Compare before and after offline](COMPARE.html) or open the [420-text scorecard](AFTER.md). The original baseline follows below.

The default now gets 166/172 targets exactly right with zero extra masks on this challenge. Sixty previously automatic false alarms are now unchecked suggestions. Review them individually. Selecting everything recovers the six remaining names but adds 101 unnecessary masks. The remaining names are in [007](007.txt), [025](025.txt), [028](028.txt), [029](029.txt) and twice in [033](033.txt). The two lowercase names and four other unfamiliar spellings are all available for review.

To reproduce the update, rebuild the scanner with `./scripts/benchmark_text.ps1 -P044`, then run `node scripts/check_p042.mjs --p044 --verify`. The original `check_p041.mjs --p044 --verify` command below applies only to the pre-change scanner. The answer key and original predictions are unchanged.

## Before the fixes

[Open the offline review](REVIEW.html) locally to filter all 120 examples and compare the original with the redacted preview. The [scorecard](RESULTS.md) lists every discrepancy by file. [Targets](targets.json), [fingerprints](Frozen.json) and [predictions](predictions.json) are included.

**31 of 100 texts with sensitive data still exposed something under default settings.** Seven had no selected masks at all. Of the other 20 texts, which contained only harmless data, ten had unwanted redactions.

| Selection | Exact | Precision | Recall | Fully hidden | Partly visible | Fully visible | Extra masks | Perfect texts |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Rules only | 93/172 | 56.7% | 54.1% | 97 | 3 | 72 | 64 | 25/120 |
| Default with local AI | 134/172 | 64.1% | 77.9% | 138 | 6 | 28 | 65 | 44/120 |
| All suggestions | 144/172 | 52.6% | 83.7% | 152 | 15 | 5 | 107 | 34/120 |

An exact match needs the correct label and both boundaries. The default selected 209 masks. Of these, 134 were exact, 65 covered harmless text only and ten overlapped sensitive information without matching it exactly. Three tax numbers were fully covered as phones, one name was covered too broadly and six names were only partly covered. All suggestions left 19 positive texts exposed and flagged all 20 negative texts.

## Where it struggled

- **False alarms were mostly numeric.** The scanner found all 23 phone numbers. Of 77 default phone predictions, 51 covered harmless data and three covered tax numbers. Compare [041](041.txt), where it hid both a print job and an identical phone number, with [088](088.txt), where it correctly preserved the parcel number. In [106](106.txt) it treated a software version and two byte counts as phones.
- **Card checks alone cannot determine intent.** All 11 card targets were exact. Another 11 harmless values were masked as cards, including the merchant reference in [085](085.txt) and the terminal number in [095](095.txt). Several non-card references were deliberately constructed to pass the card checksum.
- **Names caused 29 of 34 exposures.** The default matched 53 of 83 names exactly. Both instances of Đỗ Thị Yến in [002](002.txt) lost only their first two words. Amina bint remained visible in [009](009.txt). [015](015.txt) shows the effect of reversing the same name. [069](069.txt) included an extra introductory word.
- **AI confirmation helped.** The model promoted 45 optional name suggestions. Of those, 41 were exact, three overlapped a name and one was unrelated. It can confirm only ranges already proposed by the rules. Even selecting everything left parts of 19 names visible.
- **Documents need context.** Four national IDs appeared only as unchecked phones, including [062](062.txt). The passport in the bilingual table in [074](074.txt) was missed even with every suggestion enabled.

## How to interpret this test

These are invented records for testing only. Files 001–040 emphasize unfamiliar names, 041–080 pair contacts or document numbers with lookalikes, 081–100 cover payments and 101–120 contain no in-scope secrets. There are 48 English, 48 Ukrainian and 24 mixed texts. Each occurrence counts separately. Operational references, isolated number endings, place names, dates and titles are meant to remain visible. Labels use UTF-16 positions with the end excluded.

The 120 texts and 81 distinct normalized name strings were checked against the earlier 300 texts before running the detector. No full name string or document repeated from those texts after normalization. This says nothing about the model’s training data. Authors knew previous failure modes and intentionally chose hard cases. There is no independent human scoring. The earlier 300 examples reproduced the [P043 results](../PrivacyBro-Text-P043/AFTER.md). The scores here measure a new mix of examples and cannot estimate everyday accuracy.

## Reproduce in the prepared Windows checkout

The app source matches commit `24a1a2a`. Only the benchmark harness was extended. Run the following from the project root with the prepared GNU debug dependencies and local model.

```powershell
./scripts/benchmark_text.ps1 -P044
node scripts/check_p041.mjs --p044 --verify
.checks/p039/scan.exe --p044 --rules-only
npm.cmd run build
node scripts/test.mjs --text-exports --p044
node scripts/check_p042.mjs --p043 --verify
```

The normal scanner aborts on unexpected model fallback. A second run matched the frozen report and predictions. Independent character coverage checks agreed with the totals. The editor passed 240 direct substitutions and all 120 Edge previews using the actual predictions. Copy was intercepted 103 times and disabled in 17 cases. This checks selection and replacement behavior without touching the system clipboard. The HTML review is a standalone snapshot of the original run.
