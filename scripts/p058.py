"""Check P058 against the frozen P057 negatives and the existing coverage suites.
Run from the project root with .venv/Scripts/python.exe -B scripts/p058.py.
"""
from collections import Counter
import json
from pathlib import Path

import everyday
import p056

folder = Path("PrivacyBro-P057")


def merged_duplicates(masks):
    """P057 can put a handle and a damaged phone on the same OCR word.
    Only accept their exact bounding union with the original phone tier.
    """
    result = [m.copy() for m in masks]
    for tag in masks:
        if tag["kind"] != "handle" or "continuation" in tag:
            continue
        for phone in result:
            if phone["kind"] != "phone" or phone["tier"] != tag["tier"]:
                continue
            bounds = {"x": min, "y": min, "right": max, "bottom": max}
            if all(abs(tag[k] - phone[k]) <= 1 for k in bounds):
                for k, combine in bounds.items():
                    phone[k] = combine(phone[k], tag[k])
                result.remove(tag)
                break
    return result


def coverage(expected, screens):
    """Score all labeled pixels, including the effect of merging a duplicate."""
    import p053
    scores = [[Counter(), Counter()] for _ in range(2)]
    seen = set()
    for name, fields in p053.screens():
        seen.add(name)
        for side, outputs in enumerate((expected, screens)):
            for include_low in (False, True):
                masks = [m for m in outputs[name] if include_low or m["tier"] != "low"]
                score, _ = p053.measure(fields, masks)
                scores[side][include_low].update(score)
    assert len(seen) == 153
    for version, result in zip(("P057", "P058"), scores):
        print(version, [{k: c[k] for k in ("full", "targets", "extra", "controls", "clear")}
                        for c in result])
    assert all(a["full"] == b["full"] for a, b in zip(*scores))
    print("Text targets", [(c["full"], c["targets"]) for c in p053.text_scores()])


def compare():
    fixtures = everyday.fixtures(folder, 100)
    baseline = json.loads((folder / "results.json").read_bytes())
    assert [r["file"] for r in baseline] == [f["file"] for f in fixtures]
    expected = json.loads((folder / "p057-coverage.json").read_bytes())
    assert len(expected) == 213
    assert sum(len(v) for v in expected.values()) == 858
    assert sum(len(merged_duplicates(v)) for v in expected.values()) == 857
    assert not any(v for k, v in expected.items() if k.startswith("PrivacyBro-Everyday/"))
    assert {f"PrivacyBro-Everyday/{r['file']}" for r in everyday.fixtures()} <= expected.keys()
    screens = p056.scan_suites(extra=(folder.name, len(fixtures)))
    after = [{"file": row["file"], "ner": "model",
              "masks": screens[f"{folder.name}/{row['file']}"]} for row in fixtures]
    for label, rows in [("P057", baseline), ("P058", after)]:
        masks = [m for r in rows for m in r["masks"]]
        print(label, len(masks), "false positives on", sum(bool(r["masks"]) for r in rows),
              "screens", Counter((m["kind"], m["tier"]) for m in masks), flush=True)
    changed = [k for k in expected if screens[k] != merged_duplicates(expected[k])]
    assert not changed, f"Other screenshots changed: {changed}"
    print("153 positive screens retained all masks after merging overlapping duplicates. 60 clean screens unchanged.")
    assert not any(r["masks"] for r in after), "New set still contains false positives"
    coverage(expected, screens)
    everyday.record(after, folder / "p058.json")


if __name__ == "__main__":
    compare()
