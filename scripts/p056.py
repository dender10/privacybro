"""Check all P051 text hits, P053.2 screenshot masks and the frozen P055 negatives.
Run from the repository root with .venv/Scripts/python.exe -B scripts/p056.py.
"""
from collections import Counter
import json
import subprocess

import everyday
import p052 as h


def scan_suites(extra=None):
    # The Rust harness checks text hits in memory and strips values from masks.
    # Use the plain OCR worker. No profiling, PID sampling or saved OCR output.
    h.prepare()
    main = h.work / "src/main.rs"
    source = main.read_text(encoding="utf8")
    start = '("PrivacyBro-Frontier", 30),'
    assert source.count(start) == 1 and "assert_eq!(count, 153);" in source
    suites = [("PrivacyBro-Everyday", 60)]
    if extra:
        suites.append(extra)
    folders = "".join(f'("{name}", {n}),\n        ' for name, n in suites)
    count = 153 + sum(n for _, n in suites)
    source = source.replace(start, folders + start)
    source = source.replace("assert_eq!(count, 153);", f"assert_eq!(count, {count});")
    main.write_text(source, encoding="utf8", newline="\n")
    subprocess.run(h.cargo, cwd=h.work, env=h.env, check=True)

    texts, screens = set(), {}
    with subprocess.Popen([h.work / "target/release/p052.exe", "--masks"],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          text=True, encoding="utf8", env=h.env) as proc:
        for line in proc.stdout:
            if line.strip() == "END":
                break
            r = json.loads(line)
            if r["cold"]:
                continue
            if "ocr" not in r:
                texts.add(r["id"])
                if len(texts) == 540:
                    print("540 text predictions matched", flush=True)
                continue
            screens[r["id"]] = r["masks"]
            if len(screens) % 25 == 0:
                print(len(screens), "screenshots checked", flush=True)
        else:
            raise RuntimeError("incomplete benchmark")
        proc.stdin.write("\n")
        proc.stdin.flush()
        assert proc.wait(timeout=15) == 0
    assert len(texts) == 540 and len(screens) == count
    return screens


def check():
    items = everyday.fixtures()
    files = {f"{everyday.folder.name}/{item['file']}" for item in items}
    saved = json.loads((h.root / "PrivacyBro-Performance-P053.2/after.json").read_bytes())
    expected = {r["id"]: r["masks"] for r in saved["rows"] if "ocr" in r and not r["cold"]}
    assert len(expected) == 153 and len(files) == 60

    screens = scan_suites()
    assert screens.keys() == files | expected.keys()
    assert all(screens[k] == v for k, v in expected.items()), "Legacy masks changed"
    before = json.loads((everyday.folder / "results.json").read_bytes())
    assert {r["file"] for r in before} == {item["file"] for item in items}
    after = [{"file": item["file"], "masks": screens[f"{everyday.folder.name}/{item['file']}"],
              "ner": "model"} for item in items]  # p052.rs requires model success on every scan.
    for label, rows in [("P055", before), ("P056", after)]:
        print(label, "affected", sum(bool(r["masks"]) for r in rows),
              "tiers", dict(Counter(m["tier"] for r in rows for m in r["masks"])))
    assert all(not r["masks"] for r in after), "Everyday false positives remain"
    everyday.record(after, everyday.folder / "p056.json")
    print("All 153 prior screenshot mask sets identical. 60 clean screenshots.")


if __name__ == "__main__":
    check()
