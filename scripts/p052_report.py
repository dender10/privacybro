"""Build the performance report using only timings, counts and synthetic identifiers."""
from pathlib import Path
import json
import math
from statistics import median, mean
import sys

base = Path(sys.argv[1] if len(sys.argv) > 1 else ".checks/p052")


def read(name):
    return json.loads((base / (name + ".json")).read_text(encoding="utf-8-sig"))


data = read("measurements")
rows = data["rows"]
warm = [r for r in rows if not r["cold"]]
texts = [r for r in warm if "chars" in r]
images = [r for r in warm if "ocr" in r]
assert len(texts) == 540 and len(images) == 153
assert len({r["id"] for r in warm}) == 693
report = []


def table(headers, body):
    report.append("| " + " | ".join(headers) + " |")
    report.append("| " + " | ".join(["---"] * len(headers)) + " |")
    for row in body:
        assert len(row) == len(headers)
        report.append("| " + " | ".join(map(str, row)) + " |")
    report.append("")


def summary(title, group, key="ms"):
    v = sorted(r[key] for r in group)
    return [title, len(v), *[f"{x:.2f}" for x in
            (median(v), v[math.ceil(.95 * len(v))-1], mean(v), v[-1], sum(v)/1000)]]


header = ["Workload", "N", "Median ms", "P95 ms", "Mean ms", "Max ms", "Total s"]
report.extend(["# P052 · Local scanner performance", "",
    data.get("machine", "Windows") + f", {data['logical']} logical processors. " +
    "Optimized Rust scanner and the existing local CPU workers. Synthetic inputs only.", "",
    "## Warm scans", "",
    f"Text lengths ranged from {min(t['chars'] for t in texts)} to {max(t['chars'] for t in texts)} characters. "
    f"Image preparation and OCR used {100*sum(r['ocr'] for r in images)/sum(r['ms'] for r in images):.1f}% of total warm screenshot time. "
    "Investigate repeated recognition and layout passes before changing detection rules. "
    "Check accuracy again after each optimization.", ""])
model = [r for r in texts if r["model_request"]]
table(header, [summary("All texts", texts),
               summary("Texts without model", [r for r in texts if not r["model_request"]]),
               summary("Texts with model", model), summary("All screenshots", images)])
table(["Proposed budget", "Under budget", "Share"], [
    [label, f"{n}/{len(group)}", f"{100*n/len(group):.1f}%"]
    for label, group, limit in [("Text <50 ms", texts, 50), ("Screenshot <500 ms", images, 500),
                                ("Screenshot <1 s", images, 1000)]
    for n in [sum(r["ms"] < limit for r in group)]])
report.extend(["## First use", ""])
table(["First invocation", "File", "Cold ms", "Immediate repeat ms"], [
    ["Screenshot" if "ocr" in r else ("Text with model" if r["model_request"] else "Text rules"),
     r["id"], f"{r['ms']:.2f}", f"{next(w['ms'] for w in warm if w['id']==r['id']):.2f}"]
    for r in rows if r["cold"]])
cold = next(r for r in rows if r["cold"] and "ocr" in r)
report.extend([f"First screenshot reader setup took {cold['setup']} ms, model setup {cold['ner_setup']} ms, "
               f"OCR pipeline {cold['ocr']} ms and model scoring {cold['ner']} ms. "
               "The remaining time includes interpreter startup, imports, transport and Rust work.", "",
               "## Components", ""])
table(header, [summary(label, group, key) for label, group, key in [
    ("Text Rust detection", texts, "rules"), ("Text model request including IPC", model, "model_request"),
    ("Image decode and preprocessing", images, "prep"), ("First page OCR", images, "page"),
    ("Additional OCR, layout and edge work", images, "extra"),
    ("Complete OCR pipeline including the three rows above", images, "ocr"),
    ("Screenshot model scoring", images, "ner"), ("Screenshot Rust rules and ink coverage", images, "rules")]])
report.extend(["## By fixture set", ""])
table(header, [summary(key, [r for r in warm if r["id"].rsplit("/", 1)[0] == key])
               for key in dict.fromkeys(r["id"].rsplit("/", 1)[0] for r in warm)])
report.extend(["## Slowest warm cases", ""])
table(["File", "Total ms", "Rust ms", "Model or request ms", "OCR pipeline ms"],
      [[r["id"], f"{r['ms']:.2f}", f"{r['rules']:.2f}", f"{r.get('ner',r.get('model_request')):.2f}", r.get("ocr", "–")]
       for group in (texts, images) for r in sorted(group, key=lambda r: -r["ms"])[:5]])
report.extend(["## Resource use", ""])
stats = data["resources"]
table(["Component", "Peak working set MiB", "End working set MiB", "CPU seconds"],
      [[name, f"{v['peak']:.1f}", f"{v['rss']:.1f}", f"{v['cpu']:.2f}"] for name, v in stats.items()])
wall = data["seconds"]
cpu = sum(v["cpu"] for v in stats.values())
report.extend([f"The batch ran for {wall:.2f} s including cold calls, fixture reads and verification. "
               f"The {len(stats)} measured processes averaged {100*cpu/(wall*data['logical']):.1f}% of machine CPU capacity. "
               "Working sets include shared pages and peaks need not coincide. The scanner retained its workers.", ""])
if (base / "lengths.json").exists():
    extra = read("lengths")
    report.extend(["## Additional length probes", "",
                   "Repeated synthetic blocks, ten warm calls per size after one warm-up. "
                   "These measure latency only. They do not test long-document recall or extend the 540 texts.", ""])
    table(header, [summary(f"{seed}, {n} characters, {mode}", group)
        for seed,n in dict.fromkeys((r["seed"], r["chars"]) for r in extra)
        for group in [[r for r in extra if r["seed"]==seed and r["chars"]==n]]
        for mode in ["model" if all(r["model_request"] for r in group) else "rules"]])
if (base / "desktop.json").exists():
    trials = read("desktop")
    report.extend(["## Desktop startup and idle", "",
                   "Separate Windows development build. Time to first visible top-level window handle, "
                   "sampled every 15 ms, excludes any guarantee of editor readiness. "
                   "Idle samples cover the app and its WebView2 descendants for 15 s after settling for 4 s. "
                   "No document was opened. This does not represent a future tray mode.", ""])
    table(["Trial", "Window ms", "Processes", "Idle CPU %", "Working set MiB", "Private commit MiB"],
          [[t["trial"], f"{t['windowMs']:.1f}", t["processes"], f"{t['cpuPercent']:.3f}",
            f"{t['workingMiB']:.1f}", f"{t['privateMiB']:.1f}"] for t in trials])
report.extend(["## Method and limits", "",
    "One sequential warm observation per fixture. The first rule call, first text model request and "
    "first screenshot are each repeated to exclude initialization from the warm sample. "
    "Cold means a new process or a previously unused component, with no OS cache flush. "
    "P95 uses nearest rank. Stage medians cannot be added to reconstruct total medians.", "",
    "The timer covers the scanner call including worker communication. It excludes reading fixtures, "
    "clipboard and WebView transport, screen capture, drawing, review and export. Text model requests "
    "include Python and pipe overhead. Screenshot OCR and model totals use rounded worker timings. The outer OCR timer includes method return and cleanup outside the three inner timers. "
    "All text predictions were checked against P051. Every screenshot required active model inference. "
    "Screenshot accuracy was not rescored. Results apply to this machine and workload.", "",
    "To reproduce on the prepared Windows checkout with P045 probes in .checks/p045, run the following "
    "commands in order. The final command writes the report to .checks/p052.", "",
    "```powershell", "npm.cmd run build", "node scripts/cargo.mjs build", "node scripts/check_p045.mjs --render",
    ".venv/Scripts/python.exe -B scripts/p052.py",
    ".venv/Scripts/python.exe -B scripts/p052.py --lengths",
    "& scripts/p052_desktop.ps1", ".venv/Scripts/python.exe -B scripts/p052_report.py", "```", ""])
(base / "P052.md").write_text("\n".join(report), encoding="utf8", newline="\n")
