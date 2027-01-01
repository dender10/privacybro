"""Write a compact English data card for the fabricated P060 examples."""
import json
from p060_data import ROOT, load, load_challenge

summary = json.loads((ROOT / "summary.json").read_bytes())
lines = [
    "# P060 · Context training data", "",
    "This is a labeled dataset for distinguishing personal names from ordinary interface and document text. "
    "The extractor runs only in an offline benchmark. No classifier is trained, shipped or called by PrivacyBro in P060.", "",
    "## Partitions", "",
    "| Dataset | Partition | Inputs | Inputs with usable rows | Names | Other | Total |",
    "|---|---|---:|---:|---:|---:|---:|",
]
checks = []
for mode in ("screens", "text"):
    info = summary[mode]
    for split, s in info["splits"].items():
        x, y, features = load(mode, split)
        assert len(features) == len(info["features"])
        lines.append(f"| {mode} | [{split}]({mode}/{split}.csv) | {s['sources']} | "
                     f"{s['represented']} | {s['names']} | {s['non_names']} | {s['rows']} |")
    checks.append(f"- **{mode}** has {len(features)} features. Skipped "
                  f"{info['excluded'].get('partial_or_other',0)} ambiguous or other private spans and "
                  f"{info['excluded'].get('unverified',0)} spans without reliable supervision.")
for split in ("train", "validation", "test"):
    _, y, _ = load_challenge(split)
    checks.append(f"- The **{split}** challenge slice has {int(y.sum())} names and {int((y==0).sum())} difficult negatives.")
lines += ["", *checks, "",
    "Read the full [schema and counts](summary.json). CSV column label is 1 for a personal name and 0 for a non-name. "
    "A label of 0 never authorizes unmasking another category. Use a separate classifier per dataset. "
    "The last two columns in the separate audit files are prior decisions and overlap with earlier name mistakes. "
    "Never train on audit fields, file identity or partition membership.", "",
    "## Load the training data", "",
    "From the repository root in the project Python environment, use the loader below.", "",
    "```python", "import sys", 'sys.path.insert(0, "scripts")', "from p060_data import load, load_challenge",
    'X, y, feature_names = load("screens", "train")', 'hard_X, hard_y, _ = load_challenge("train")', "```", "",
    "The challenge slice keeps names and verified negatives flagged by P059 or overlapping a previous false name mask. "
    "One old mask can match several candidate spans. This subset deliberately changes class balance. "
    "It is part of the main matrix. Never append it to the training rows as an independent dataset. "
    "All eight current false alarms from the clean screenshot suites are in the test partition. "
    "There are no active P059 negatives among the labeled training or validation screen candidates. "
    "Use historical mistakes for development and obtain additional active examples before calibrating a live threshold.", "",
    "Select thresholds on validation. Keep test rows for a final check. Groups are assigned before training. "
    "The screenshot split holds whole annotated suites together and groups clean screens by layout family across batches. "
    "The text split keeps generation suites together and co-locates exact normalized templates. No source ID crosses partitions. "
    "Previously benchmarked examples and shared styling limit independence. Test rows have not been used to train a P060 classifier, "
    "but many examples informed older hand-written rules. They cannot replace a future field test.", "",
    "## Labeling", "",
    "Screens come from the 153 pixel-labeled fixtures and the 260 clean Everyday, P057 and P059 examples. "
    "The offline Rust adapter returns name and credit masks plus additional capitalized or model-supported spans. "
    "A positive must cover all measured ink of a single name. An explicit control or a candidate on a clean screen gives a negative. "
    "The text adapter uses the 540 synthetic documents, existing suggestions and additional capitalized runs. "
    "Exact annotated name ranges are positive. Marked controls and unmatched suggestions without any private overlap are negative. "
    "The UTF-16 offsets are matched before export. Partial names, other private categories and ambiguous unlabeled spans are excluded. "
    "These are automatically assigned synthetic labels without new human review.", "",
    "## Feature interpretation", "",
    "Common features count words, letters, capitalization, joined tokens, initials, repetitions, nearby labels, links, handles, amounts and numbers. "
    "Text uses a window of up to 120 characters on either side and also counts line boundaries, punctuation and greeting cues. "
    "Screens measure row and column neighbors in units of local text height, plus existing given-name and surname cues, OCR confidence "
    "and model scores. Person scores use 0–1000 with −1 for missing. Confidence uses the OCR scale up to 100. Relative height and aspect "
    "are ratios multiplied by 100. No vocabulary, exact strings, absolute coordinates or raw images are in the training matrices.", "",
    "## Limitations and safe evaluation", "",
    "The candidate pool deliberately includes near misses and easy background examples. Its class proportions differ from live suggestions. "
    "A model can learn shortcuts from style or the many clean screens. Evaluate on active candidates and separately on the full pool, "
    "report recall by class and review false negatives individually. Start in shadow mode before considering changes to masking. "
    "Predictions on new inputs can still be wrong.", "",
    "## Verification and reproduction", "",
    f"The scanner matched all {summary['verified']['screens']} frozen screenshot mask sets and {summary['verified']['texts']} text predictions. "
    f"Offline extraction across the screens took a median {summary['offline_ms']['median']:.3f} ms and "
    f"P95 {summary['offline_ms']['p95']:.3f} ms per image. This measures the extra extraction pass only, excluding recognition, "
    "serialization and labeling. Normal app code and model files were unchanged.", "",
    "Run from the project root with the existing local prerequisites. Run these commands sequentially because the harness shares its temporary build folder.", "",
    "```powershell", ".venv/Scripts/python.exe -B scripts/scan_p060.py",
    ".venv/Scripts/python.exe -B scripts/p060.py",
    ".venv/Scripts/python.exe -B scripts/test_p060.py",
    ".venv/Scripts/python.exe -B scripts/test_p060_rust.py",
    ".venv/Scripts/python.exe -B scripts/p060_report.py", "```", "",
    "Synthetic benchmark geometry and numeric features are cached in the ignored .checks directory. No recognized words are written. "
    "Runtime dependencies are unchanged. The existing reference and AI usage documents credit the scanner, fixture generators and development tools.",
]
(ROOT / "README.md").write_text("\n".join(lines)+"\n", encoding="utf8", newline="\n")
print("\n".join(lines[:16]))
