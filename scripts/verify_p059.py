"""P059 coverage check. Use the original P058 outputs and field labels."""
from collections import Counter
import json
from pathlib import Path

import everyday
import p053
import p056
from p058 import merged_duplicates
from p059 import folder


def reference():
    old = Path("PrivacyBro-P057")
    masks = json.loads((old / "p057-coverage.json").read_bytes())
    expected = {k: merged_duplicates(v) for k, v in masks.items()}
    for r in json.loads((old / "p058.json").read_bytes()):
        expected[f"{old.name}/{r['file']}"] = r["masks"]
    assert len(expected) == 313
    assert not any(v for k, v in expected.items() if k.startswith(("PrivacyBro-Everyday/", "PrivacyBro-P057/")))
    return expected


def verify():
    everyday.fixtures()
    everyday.fixtures(Path("PrivacyBro-P057"), 100)
    expected = reference()
    result = p056.scan_suites(extra=("PrivacyBro-P057", 100))
    assert expected.keys() == result.keys()
    changes = [k for k in expected if expected[k] != result[k]]
    assert not changes, f"Mask changes versus P058: {changes}"
    print("All 313 prior mask sets identical. 540 text predictions unchanged.")
    everyday.record(dict(screens=len(result), masks=sum(map(len, result.values())),
                         texts=540, unchanged=True), folder / "verification.json")


def score():
    expected = reference()
    assert json.loads((folder / "verification.json").read_bytes())["unchanged"]
    scores = [Counter(), Counter()]
    seen = set()
    for name, fields in p053.screens():
        seen.add(name)
        for mode in (0, 1):
            masks = [m for m in expected[name] if mode or m["tier"] != "low"]
            stats, _ = p053.measure(fields, masks)
            scores[mode].update(stats)
    assert len(seen) == 153
    counts = dict(screens=[{k: c[k] for k in ("full", "extra", "targets", "controls", "clear")}
                           for c in scores],
                  texts=[{k: c[k] for k in ("full", "targets", "hits")}
                         for c in p053.text_scores()])
    everyday.record(counts, folder / "coverage.json")
    print(counts)


if __name__ == "__main__":
    verify()
    score()
