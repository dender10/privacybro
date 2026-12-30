"""Compare P053.2 measured Windows memory, latency and value-free predictions."""
from pathlib import Path
import numpy as np
from p053 import read, evaluate, text_scores, summary

folder = Path("PrivacyBro-Performance-P053.2")
sides = ("before", "after")
runs = [read(folder / f"{side}.json") for side in sides]
assert runs[0]["machine"] == runs[1]["machine"]
modes = [{(row["mode"],row["phase"]):row for row in read(folder / f"{side}-modes.json")} for side in sides]
assert modes[0].keys() == modes[1].keys() and len(modes[0]) == 12
pairs = [{r["id"]:r for r in d["rows"] if not r["cold"]} for d in runs]
for a,b in zip(runs[0]["rows"],runs[1]["rows"],strict=True):
    assert a["id"] == b["id"] and a["cold"] == b["cold"]
    assert a.get("masks") == b.get("masks"), a["id"]
screens = evaluate(*pairs)
texts = text_scores()
out = ["# P053.2 · Memory, speed and detection", "", runs[0]["machine"], "",
       "## Windows desktop samples", "",
       "All memory figures are MiB. Private commit is memory reserved against the Windows commit limit. "
       "Working sets measure resident pages and can count shared pages twice across processes. "
       "Worker peak is the highest individual Python process peak, not a sum. "
       "The last two columns measure startup or scan call time in seconds, excluding memory sampling.", "",
       "| Mode and phase | Total private before / after | Total working set | Worker working set | Largest worker peak | Time before | Time after |",
       "| --- | --- | --- | --- | --- | --- | --- |"]
for key in modes[0]:
    samples = [d[key] for d in modes]
    mem = [r["memory"] for r in samples]
    if key[1]=="idle" and key[0]!="performance":
        assert all(m["workerWorking"]==0 for m in mem)
    else:
        if key != ("memorySaver","ready"):
            assert all(m["workerWorking"]>0 for m in mem)
    cols = [" / ".join(f"{m[k]:.1f}" for m in mem)
            for k in ("totalPrivate","totalWorking","workerWorking","largestWorkerPeak")]
    times = [f"{r['seconds']:.3f}" if "seconds" in r else "–" for r in samples]
    out.append("| " + " | ".join([" ".join(key),*cols,*times]) + " |")
out.extend(["", "The hidden Tauri development window used the same UI, WebView2 and production scanner lifecycle for each mode. "
    "Startup measures mode selection to worker readiness after the window settled. Memory samples use the Windows process tree. "
    "Each mode used P041/001 and Frontier/01 once. Samples were taken just before releasing the scan, with a shortened eight-second Balanced timeout. "
    "Memory Saver normally releases the worker immediately. Background memory after app launch or eviction can vary with WebView2.", "",
    "## Release scanner, all 693 documents", "",
    "One sequential corpus run per version using production scanner ownership, first-use probes separated. "
    "The full run reuses the scanner. The individual mode probes above check loading and unloading separately. "
    "No clipboard, rendering or export time is included. P95 uses nearest rank.", "",
    "| Warm scans | Count | Median ms before / after | P95 ms | Mean ms | Total seconds | Total change |",
    "| --- | --- | --- | --- | --- | --- | --- |"])
for name,test in [("Texts",lambda r:"chars" in r), ("Model texts",lambda r:r.get("model_request",0)>0),
                  ("Screenshots",lambda r:"ocr" in r)]:
    groups = [[v for v in side.values() if test(v)] for side in pairs]
    assert [r["id"] for r in groups[0]] == [r["id"] for r in groups[1]]
    n=len(groups[0])
    values=[summary(g,"ms") for g in groups]
    cols=[" / ".join(f"{t:.2f}" for t in col) for col in zip(*[(m,p,s/n,s/1000) for m,p,_,s in values])]
    out.append(f"| {name} | {n} | " + " | ".join(cols) + f" | {100*(values[1][-1]/values[0][-1]-1):+.1f}% |")
out.append("")
for side,d in zip(sides,runs):
    workers = [v for k,v in d["resources"].items() if k!="scanner"]
    out.append(f"- {side.title()} took {d['seconds']:.2f} s including first use and checks. "
               f"Final worker working set was {sum(r['rss'] for r in workers):.1f} MiB. "
               f"Private commit was {sum(r['private'] for r in workers):.1f} MiB.")
out.extend(["", "The two full runs were hours apart on the same laptop. Page OCR alone took " +
            " and ".join(f"{sum(r.get('page',0) for r in side.values())/1000:.2f} s" for side in pairs) +
            " respectively. Machine load and temperature were uncontrolled."])
if (folder / "paired.json").exists():
    matched = read(folder / "paired.json")
    assert [x["id"] for x in matched] == list(pairs[1])
    out.extend(["", "## Alternating timing check", "",
        "Each document went through independent text and image workers and a shared worker in alternating order. "
        "Both paths used the final code. This isolates the scheduling and model reuse change from other edits. "
        "The first-use probes are excluded. All predictions were checked again. "
        "Concurrent requests were outside this test. A busy shared worker queues additional requests.", "",
        "| Warm scans | Count | Median ms separate / shared | P95 ms | Total seconds | Total change |",
        "| --- | --- | --- | --- | --- | --- |"])
    ranges = []
    rng = np.random.default_rng(532)
    for name, key in [("Texts","chars"), ("Screenshots","ocr")]:
        rows = [x for x in matched if key in pairs[1][x["id"]]]
        # Resample complete pairs to keep document difficulty matched.
        timings = np.array([[x["separate"], x["shared"]] for x in rows])
        changes = []
        for _ in range(100):
            idx = rng.integers(len(rows), size=(100,len(rows)))
            a,b = timings[idx].sum(axis=1).T
            changes.extend(100*(b/a-1))
        low,high = np.percentile(changes,[2.5,97.5])
        ranges.append(f"{name.lower()} {low:+.1f}% to {high:+.1f}%")
        values = [summary(rows,k) for k in ("separate","shared")]
        cols = [" / ".join(f"{t:.2f}" for t in col) for col in zip(*[(m,p,s/1000) for m,p,_,s in values])]
        out.append(f"| {name} | {len(rows)} | " + " | ".join(cols) + f" | {100*(values[1][-1]/values[0][-1]-1):+.1f}% |")
    out.extend(["", "Estimated 95% intervals for the total time change were " + " and ".join(ranges) +
                ". These use 10,000 paired bootstrap samples of documents with seed 532. "
                "They describe variation across the tested documents. They cannot rule out machine load, "
                "correlated timings or startup regressions. Text ran before OCR in both configurations, "
                "so both text workers followed the same code path."])
out.extend(["","## Accuracy", "",
    "All text predictions and tiers were asserted against P051 on both runs. All screenshot mask coordinates, categories, confidence tiers and continuation boxes matched each other. "
    "Text uses exact boundaries and category. Screenshots require every labelled value pixel under a mask of the correct category. All includes optional suggestions.", "",
    "| Mode | Correct before | Correct after | Extras before / after | Clear controls before / after |",
    "| --- | --- | --- | --- | --- |"])
for name, counts in [("Text",[texts,texts]),("Screenshot",screens)]:
    for i, label in enumerate(["default","all"]):
        a,b = [s[i] for s in counts]
        out.append(f"| {name} {label} | {a['full']}/{a['targets']} | {b['full']}/{b['targets']} | "
                   f"{a['extra']} / {b['extra']} | {a['clear']}/{a['controls']} / {b['clear']}/{b['controls']} |")
out.extend(["","## Reproduction", "",
    "Use the same prepared checkout and synthetic P045 probes on both revisions. Run `node scripts/cargo.mjs test --memory` and "
    "`.venv/Scripts/python.exe -B scripts/p052.py --masks --lifecycle` separately. "
    "Copy modes.json and measurements.json from .checks/p052 into this folder as before-modes.json and before.json or their after counterparts. "
    "For alternating timings run the same scanner with `--masks --paired` on the final revision and copy paired.json here. "
    "Run `.venv/Scripts/python.exe -B scripts/p0532.py` to rescore and rebuild the comparison. "
    "The fixtures are synthetic. Results from one machine do not guarantee latency or coverage on other workloads."])
(folder/"P053.2.md").write_text("\n".join(out)+"\n",encoding="utf8",newline="\n")
