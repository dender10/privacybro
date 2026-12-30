"""Compare paired optimized scanner runs on the P052 workloads."""
from collections import Counter
from pathlib import Path
from statistics import median
import json
import math
import subprocess

import numpy as np
from PIL import Image

from run_p046 import fixtures
from score_exports import ink
from score_p046 import load_values, measure, value_pixels

folder = Path("PrivacyBro-Performance-P053")


def read(path):
    return json.loads(path.read_bytes())


def screens():
    # Recover ground truth from the original pixel-based scorers.
    probes = subprocess.check_output(["node", "--input-type=module", "-e", """
        import {render} from './scripts/check_p045.mjs'
        console.log = () => {}
        process.stdout.write(JSON.stringify(await render()))
    """])
    for i, targets in enumerate(json.loads(probes), 1):
        yield f".checks/p045/{i:02}.png", [
            ("ignore" if t["kind"] == "keep" else t["kind"], *np.asarray(t["ink"]).T)
            for t in targets]
    for suite in ("Frontier", "Scenes", "Samples", "Holdout", "Context", "Unseen",
                  "Complex", "Challenge", "Identity", "Stress", "Finale"):
        base = Path("PrivacyBro-" + suite)
        pages = load_values(fixtures()[0]) if suite == "Scenes" else read(base / "targets.json")
        for page in pages:
            path = base / page["file"]
            with Image.open(path) as img:
                image = None
                if any("ink" not in t for t in page["targets"]):
                    image = np.asarray(img.convert("RGB"), dtype=np.int16)
                fields = [(t["kind"], *(value_pixels(page, t, *img.size) if "ink" in t
                          else np.asarray(list(ink(t, image))).T)) for t in page["targets"]]
                yield path.as_posix(), fields


def text_scores():
    # The Rust harness requires every hit and tier to match this snapshot in both runs.
    counts = [Counter(), Counter()]
    docs = {}
    for row in read(Path("PrivacyBro-Text-P050/predictions-p051.json")):
        suite = row["suite"]
        if suite not in docs:
            docs[suite] = {x["file"]: x["labels"] for x in read(Path("PrivacyBro-Text-" + suite) / "targets.json")}
        labels = docs[suite].pop(row["file"])
        targets = [t for t in labels if t["kind"] != "keep"]
        for all_on, total in enumerate(counts):
            hits = [h for h in row["hits"] if all_on or h["tier"] != "low"]
            total["targets"] += len(targets)
            total["hits"] += len(hits)
            for t in labels:
                units = sum(max(0, min(t["end"], h["end"]) - max(t["start"], h["start"])) for h in hits)
                if t["kind"] == "keep":
                    total["controls"] += 1
                    total["clear"] += int(not units)
                else:
                    total["full"] += int(any(all(h[k] == t[k] for k in ("start", "end", "kind")) for h in hits))
                    total["hidden"] += int(units == t["end"] - t["start"])
            total["extra"] += sum(not any(t["start"] < h["end"] and h["start"] < t["end"]
                                          for t in targets) for h in hits)
    assert not any(docs.values()) and counts[0]["targets"] == 1080
    return counts


def evaluate(before, after):
    assert len(before) == len(after) == 693 and before.keys() == after.keys()
    results = [[Counter(), Counter()] for _ in range(2)]
    ids = set()
    changes = []
    for name, fields in screens():
        ids.add(name)
        pair = [side[name]["masks"] for side in (before, after)]
        if pair[0] != pair[1]:
            changes.append(name)
        for mode in range(2):
            for side, masks in enumerate(pair):
                assert all("value" not in m for m in masks)
                score, _ = measure(fields, [m for m in masks if mode or m["tier"] != "low"])
                results[side][mode].update(score)
    assert len(ids) == 153
    print("Changed screenshot predictions", changes)
    for side in results:
        print([{k: score[k] for k in ("full","targets","clear","controls","extra","pass")} for score in side])
    assert not changes, "Check each difference before accepting the run"
    return results

def summary(rows, key):
    values = sorted(r[key] for r in rows)
    return median(values), values[math.ceil(.95 * len(values))-1], max(values), sum(values)


def main():
    data = [read(folder / f"{side}.json") for side in ("before","after")]
    pairs = [{r["id"]:r for r in d["rows"] if not r["cold"]} for d in data]
    assert data[0]["machine"] == data[1]["machine"]
    results = evaluate(*pairs)
    text = text_scores()
    report = ["# P053 · Paired performance and detection checks", "", data[0]["machine"],
              "", "## Warm times in milliseconds", "",
              "| Workload | N | Median before | After | P95 before | After | Max before | After | Total time change |",
              "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"]
    for name, key, test in [
        ("Text", "ms", lambda r:"chars" in r),
        ("Rules only", "ms", lambda r:r.get("model_request")==0),
        ("Text with local model", "ms", lambda r:r.get("model_request", 0)>0),
        ("Screenshots", "ms", lambda r:"ocr" in r),
        ("Decode and preparation", "prep", lambda r:"ocr" in r),
        ("First OCR pass", "page", lambda r:"ocr" in r),
        ("Supplemental work", "extra", lambda r:"ocr" in r),
        ("Image model", "ner", lambda r:"ocr" in r),
        ("Image rules", "rules", lambda r:"ocr" in r),
    ]:
        ids = [k for k,r in pairs[0].items() if test(r)]
        a,b = [summary([p[k] for k in ids],key) for p in pairs]
        report.append(f"| {name} | {len(ids)} | " + "".join(f"{x:.2f} | " for values in zip(a[:3],b[:3]) for x in values) + f"{100*(b[3]/a[3]-1):+.1f}% |")
    earlier = read(Path("PrivacyBro-Performance-P052/measurements.json"))
    report.extend(["", "## Historical P052 timings", "",
        "These older timings show run-to-run variability. The fresh before and after measurements above used the same additional profiling hooks.", ""])
    for ext in (".txt", ".png"):
        stats = summary([r for r in earlier["rows"] if not r["cold"] and r["id"].endswith(ext)], "ms")
        report.append(f"- {ext} median {stats[0]:.2f} ms, P95 {stats[1]:.2f} ms and total {stats[-1]/1000:.2f} s.")
    report.extend(["","## Paired results and budgets",""])
    for ext, limits in [(".txt", (50,)), (".png", (500, 1000))]:
        ids = [k for k in pairs[0] if k.endswith(ext)]
        times = [[p[k]["ms"] for k in ids] for p in pairs]
        faster = sum(b<a for a,b in zip(*times))
        report.append(f"- {ext} total warm time went from {sum(times[0])/1000:.2f} s to {sum(times[1])/1000:.2f} s. "
                      f"{faster} of {len(ids)} cases were faster.")
        for limit in limits:
            vals = [sum(t < limit for t in side) for side in times]
            report.append(f"- {ext} under {limit} ms went from {vals[0]} to {vals[1]} of {len(ids)}.")
    for a,b in zip(*[[r for r in d["rows"] if r["cold"]] for d in data], strict=True):
        assert a["id"]==b["id"]
        assert a.get("masks") == b.get("masks")
        report.append(f"- First use of {a['id']} went from {a['ms']:.1f} ms to {b['ms']:.1f} ms.")
    report.extend(["","## Accuracy", "",
        "Every warm mask, including category, tier, continuation and coordinates, matched on all 153 screenshots. "
        "Each text run required exact equality with every P051 hit on 540 documents. The table counts exact text spans "
        "with the right category and screenshot fields with every labelled pixel under the right category. "
        "An extra mask has no corresponding target. For screenshots this also requires a matching category.", "",
        "| Mode | Before | After | Controls clear before | After | Extras before | After |",
        "| --- | --- | --- | --- | --- | --- | --- |"])
    for name, sides in [("Texts",[text,text]),("Screenshots",results)]:
        for mode in range(2):
            a,b = [s[mode] for s in sides]
            report.append(f"| {name} {'all' if mode else 'default'} | {a['full']}/{a['targets']} | {b['full']}/{b['targets']} | {a['clear']}/{a['controls']} | {b['clear']}/{b['controls']} | {a['extra']} | {b['extra']} |")
    report.extend(["", "## Longer text probes", "",
        "The text model alone was timed on invented documents. Each mode had one warm-up and three measured calls. "
        "Before used two inference threads and every eligible window. After used up to four threads and only windows relevant to a candidate or its neighbours. "
        "These trials check the same candidate confirmations and are separate from the 540 text scans.", ""])
    for sample in read(folder/"long.json"):
        report.append(f"- {sample['mode'].title()}, {sample['characters']} characters, {sample['confirmed']}/{sample['candidates']} "
                      f"confirmed, median {sample['median_ms']:.2f} ms.")
    report.extend(["","## Resource use",""])
    for label,d in zip(("Before","After"),data):
        cpu=sum(s["cpu"] for s in d["resources"].values())
        report.append(f"- {label} took {d['seconds']:.2f} s wall time and {cpu:.2f} CPU seconds including first calls and verification. "
                      f"Text worker CPU time was {d['resources']['text_people']['cpu']:.2f} s. "
                      f"Peak OCR worker working set was {d['resources']['ocr']['peak']:.1f} MiB.")
    report.extend(["","## Implementation and rejected trial","",
        "The final scanner uses OpenCV for channel differences and checks tilted forms concurrently with recognition. "
        "The same Tesseract image conversion, passes and thresholds are retained. An earlier raw-pixel handoff changed "
        "25 screenshots and reduced default coverage from 784 to 774 fields. It was reverted before the final run.", "",
        "## Method","",
        "Sequential release scanner runs on the same machine in fixed order, one warm observation per fixture. "
        "First use is separate. P95 uses nearest rank. Timers cover the scanner and local workers, excluding clipboard, drawing and export. "
        "The profiling hooks are identical on both sides. Stage timings include synchronization and may overlap. "
        "CPU scheduling and temperature can affect individual runs. These development fixtures cannot establish accuracy on unseen data.", "",
        "Run `.venv/Scripts/python.exe -B scripts/p052.py --masks` on each revision with the same benchmark scripts and prepared P045 fixtures. "
        "Save .checks/p052/measurements.json as before.json and after.json in the report folder. "
        "Run `.venv/Scripts/python.exe -B scripts/p053_long.py` on the optimized version for the separate probes. Run `.venv/Scripts/python.exe -B scripts/p053.py` to check the paired results and regenerate this report."])
    (folder/"P053.md").write_text("\n".join(report)+"\n", encoding="utf8", newline="\n")


if __name__ == "__main__":
    main()
