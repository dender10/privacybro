"""Windows screenshot benchmarks from the project root. Keep OCR and model outputs in memory."""
import json
from pathlib import Path
import sys
import subprocess
import everyday
import p052 as h

folder = Path("PrivacyBro-P059")


def scan(mode):
    assert mode in ("before", "trial", "after")
    items = everyday.fixtures(folder, 100)
    groups = {split: {r["layout"] for r in items if r["split"] == split}
              for split in ("dev", "holdout")}
    assert len(groups["dev"]) == 16 and len(groups["holdout"]) == 4
    assert groups["dev"].isdisjoint(groups["holdout"])
    if mode == "trial":
        items = [r for r in items if r["split"] == "dev"]
    files = [r["file"] for r in items]
    everyday.build(folder, timed=True)
    rows = []
    with subprocess.Popen([h.work / "target/release/p052.exe", files[0], *files],
                          env=h.env, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf8") as proc:
        for i, file in enumerate([files[0], *files]):
            r = json.loads(proc.stdout.readline())
            assert r["file"] == file and r["ner"] == "model"
            assert all("value" not in m for m in r["masks"])
            if not i:
                cold = r["ms"]
                worker = int((h.work / "worker/text_people.pid").read_text())
                continue
            r["rss"] = sum(h.resources(pid)["rss"] for pid in (proc.pid, worker))
            rows.append(r)
            if i % 20 == 0:
                print(i, "scanned", flush=True)
        proc.stdin.write("\n")
        proc.stdin.flush()
        assert proc.wait(timeout=15) == 0
    for label in (["dev", "holdout"] if mode == "after" else ["dev"]):
        selected = [r for r, item in zip(rows, items) if item["split"] == label]
        print(label, sum(bool(r["masks"]) for r in selected), "affected",
              sum(len(r["masks"]) for r in selected), "masks")
        if label == "dev":
            for r in selected:
                if r["masks"]:
                    print(r["file"], [(m["kind"], m["tier"], m["x"], m["y"]) for m in r["masks"]])
    if mode != "trial":
        result = dict(machine=h.machine(), cold=cold, rows=rows)
        dest = folder / (mode + ".json")
        if dest.exists():
            saved = json.loads(dest.read_bytes())["rows"]
            assert [(r["file"], r["masks"]) for r in rows] == [(r["file"], r["masks"]) for r in saved]
        else:
            everyday.record(result, dest)


if __name__ == "__main__":
    scan(sys.argv[1])
