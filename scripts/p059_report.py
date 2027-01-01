"""Summarize the frozen P059 run without rerunning OCR."""
import json
from pathlib import Path
from statistics import median, quantiles

root = Path("PrivacyBro-P059")


def read(file):
    return json.loads((root / file).read_bytes())


manifest = read("manifest.json")
before, after = read("before.json"), read("after.json")
scores = read("coverage.json")
assert before["machine"] == after["machine"]
for run in (before, after):
    assert [r["file"] for r in run["rows"]] == [r["file"] for r in manifest]
    assert all(r["ner"] == "model" for r in run["rows"])


def prf(tp, fp, total):
    return " | ".join(f"{x:.2%}" for x in
                      (tp / (tp + fp), tp / total, 2 * tp / (tp + fp + total)))


def totals(rows):
    masks = [m for r in rows for m in r["masks"]]
    return (len(masks), sum(bool(r["masks"]) for r in rows),
            sum(m["tier"] != "low" for m in masks),
            sum(any(m["tier"] != "low" for m in r["masks"]) for r in rows))


report = [
    "# P059 · Fresh interface benchmark", "",
    "[Switch between the two scans](index.html)", "",
    "The 100 synthetic screens contain no private data. Eighty were available for development. "
    "Four different layouts with five cases each were held out. All 100 PNGs are identical across runs. "
    "Each false positive is one proposed mask, regardless of how many lines it spans.", "",
    "| Group | Screens | All flags | Screens flagged | Quick Review flags | Quick Review screens flagged |",
    "|---|---:|---:|---:|---:|---:|"]
for key, value in [(None,"All"), ("split","dev"), ("split","holdout"), ("language","en"),
                   ("language","uk"), ("surface","app"), ("surface","web")]:
    groups = [[r for r, info in zip(run["rows"], manifest) if not key or info[key] == value]
              for run in (before,after)]
    pair = zip(*(totals(g) for g in groups))
    report.append(f"| {value} | {len(groups[0])} | " + " | ".join(f"{x} → {y}" for x,y in pair)+" |")
report.extend(["", "## Where the errors remain", "",
    "The development set went from 53 false positives to zero. On the held-out layouts, ten flags fell to "
    "eight. The same six screens still triggered a flag. Seven remaining flags were on the basket pages "
    "and one was in a converter window. All were classified as names. The layouts share some controls, "
    "so these 20 samples are a limited check of generalization.", "",
    "## Precision, recall and F1", "",
    "The screenshot scores combine 153 labeled screenshots, 160 previous clean screens and 100 new ones. "
    "An empty test set of private fields alone cannot measure recall. "
    "Each field counts once when the correct type covers all its measured pixels, even when it needs multiple boxes. "
    "An unmatched mask counts as a false positive. Text hits require matching offsets and category. "
    "Quick Review includes high and medium confidence. All includes optional suggestions. "
    "Precision = TP / (TP + FP), recall = TP / (TP + FN), F1 = 2 × TP / (2 × TP + FP + FN). "
    "Each repeated text prediction counts independently. Both runs kept the same labeled field coverage.", "",
    "| Input | Version | Mode | TP | FP | FN | Precision | Recall | F1 |",
    "|---|---|---|---:|---:|---:|---:|---:|---:|"])
for mode, name in enumerate(("Quick Review", "All")):
    c = scores["screens"][mode]
    for version, run in [("P058",before),("P059",after)]:
        tp, total = c["full"], c["targets"]
        fp = c["extra"] + totals(run["rows"])[0 if mode else 2]
        report.append(f"| 413 screens | {version} | {name} | {tp} | {fp} | {total-tp} | {prf(tp,fp,total)} |")
    c = scores["texts"][mode]
    tp, total, fp = c["full"], c["targets"], c["hits"] - c["full"]
    report.append(f"| 540 texts | Both | {name} | {tp} | {fp} | {total-tp} | {prf(tp,fp,total)} |")
report.extend(["", "## Scanner performance", "", before["machine"], "",
    "Each run starts a release scanner, warms it once and scans the same 100 PNGs in order. "
    "Times include recognition and rules, excluding file reads and the desktop UI. Memory is the sum of "
    "the scanner and worker working sets sampled after each request. Shared pages may be counted twice. "
    "The maximum is a sample, not a continuous peak. Single runs are sensitive to background activity.", "",
    "| Version | Cold scan | Median | P95 | Median Rust rules | Median memory | Max sampled memory |",
    "|---|---:|---:|---:|---:|---:|---:|"])
for label, run in [("P058",before),("P059",after)]:
    ms, rules, rss = ([r[k] for r in run["rows"]] for k in ("ms","rules","rss"))
    p95 = quantiles(ms, n=20, method="inclusive")[-1]
    report.append(f"| {label} | {run['cold']:.0f} ms | {median(ms):.0f} ms | {p95:.0f} ms | "
                  f"{median(rules):.2f} ms | {median(rss):.1f} MiB | {max(rss):.1f} MiB |")
report.extend(["","## Reproduction","",
    "From the project root on Windows, use the existing project dependencies. The initial run used "
    "`scripts/p059.py before` with the frozen P058 scanner. Use the following commands for the new version.", "",
    "```powershell",".venv/Scripts/python.exe -B scripts/p059.py after",
    ".venv/Scripts/python.exe -B scripts/verify_p059.py",
    ".venv/Scripts/python.exe -B scripts/p059_report.py",
    "node scripts/p058-report.mjs --p059","```","",
    "Reruns validate masks and preserve the original timing samples. The scenes use fictional examples, "
    "local HTML and Lucide icons. The generator is `node scripts/p059.mjs --generate`. "
    "Browser and font changes can affect rendering. These results cannot predict the error rate on live apps.", "",
    "The holdout remains a record of the first comparison. After inspecting its errors, treat it as a regression set "
    "for future work and choose new layouts for an independent evaluation."])
(root/"README.md").write_text("\n".join(report)+"\n",encoding="utf8",newline="\n")
print("\n".join(report))
