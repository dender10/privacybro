"""Compare two preloaded screenshot workers. Run --snapshot before editing worker/*.py."""
import json
from statistics import median
from math import ceil
import shutil
import subprocess
import sys

from p052 import prepare, work, root, cargo, env

revision = "4" if "--p0534" in sys.argv else "3"
old = root / f".checks/p053{revision}"
output = root / f"PrivacyBro-Performance-P053.{revision}"


def build():
    # Keep the old adapters isolated but use the very same weights and inputs.
    prepare(old)
    folder = work / "worker"
    for name in ("ocr", "text_people", "people"):
        src = (old if name == "people" else folder) / (name + ".py")
        code = src.read_text(encoding="utf8")
        code = code.replace("from people import", "from previous_people import")
        code = code.replace("from ocr import", "from previous_ocr import")
        if name == "people":
            code = code.replace("Path(__file__).resolve().parent", f"Path({str(root / 'worker')!r})")
        else:
            code = code.replace("from previous_people import", "sys.path.insert(0, str(Path(__file__).resolve().parent))\nfrom previous_people import")
        (folder/("previous_"+name+".py")).write_text(code,encoding="utf8")
    prepare()
    main = work/"src/main.rs"
    code = main.read_text(encoding="utf8")
    a = code.index("    let texts =")
    b = code.index("    let mut count =")
    code = code[:a] + """
    let screens = &workers.image;
    pipe::Worker::preload(&separate_image.0, "previous_text_people.py");
    screens.preload();
    assert!(separate_image.0.lock().unwrap().is_some());
    assert!(screens.0.lock().unwrap().is_some());
    let masks = true;
    """ + code[b:]
    main.write_text(code.replace("let separate_text =", "let _separate_text ="), encoding="utf8")
    subprocess.run(cargo,cwd=work,env=env,check=True)


def compare():
    # Skip profile_ocr.py file writes in both paths. The harness strips word values.
    build()
    reference = json.loads((root/"PrivacyBro-Performance-P053.2/after.json").read_bytes())
    expected = {r["id"]:r["masks"] for r in reference["rows"] if "ocr" in r and not r["cold"]}
    rows = []
    with subprocess.Popen([work/"target/release/p052.exe","--paired"],stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE,env=env,text=True,encoding="utf8") as proc:
        for line in proc.stdout:
            if line.strip()=="END":
                break
            row = json.loads(line)
            assert row.pop("masks")==expected[row["id"]], (row["id"], row["separate"])
            if row["cold"]:
                continue
            rows.append(row)
            if len(rows)%40==0 or len(rows)==2:
                print(len(rows)//2, [round(sum(x["ms"] for x in rows if x["separate"]==side)/1000,2)
                                     for side in (True,False)],flush=True)
        else:
            raise RuntimeError("Incomplete comparison")
        proc.stdin.write("\n")
        proc.stdin.flush()
        assert proc.wait(timeout=10)==0
    assert len(rows)==306
    for side in (True,False):
        assert [x["id"] for x in rows if x["separate"]==side]==list(expected)
    output.mkdir(exist_ok=True)
    (output/"timings.json").write_text(json.dumps(rows,indent=2)+"\n",encoding="utf8",newline="\n")


def report():
    import numpy as np
    rows = json.loads((output/"timings.json").read_bytes())
    old_rows, new_rows = [[r for r in rows if r["separate"] == side] for side in (True, False)]
    assert len(old_rows) == 153
    assert [r["id"] for r in old_rows] == [r["id"] for r in new_rows]
    before, after = [np.array([r["ms"] for r in group]) for group in (old_rows,new_rows)]
    faster = int(sum(after < before))
    rng = np.random.default_rng(533)
    sample = rng.integers(153, size=(10000,153))
    diffs = (after[sample].sum(axis=1)/before[sample].sum(axis=1)-1)*100
    low, high = np.percentile(diffs,[2.5,97.5])
    lines = [f"# P053.{revision} · Warm screenshot latency", "",
             "Both scanners produced the saved P053.2 masks for all 153 synthetic screenshots. "
             "This includes coordinates, categories, review tiers and continuation boxes. "
             "The original pixel scores therefore remain 784/829 default and 829/829 with suggestions, "
             "with 0 and 27 extras respectively. The comparison excludes recognized text and mask values.", "",
             "| Measure | Before | After | Change |", "| --- | ---: | ---: | ---: |"]
    for name, metric in [("Total seconds", lambda x: sum(x)/1000),
                         ("Mean ms",np.mean), ("Median ms",median),
                         ("P95 ms",lambda x: sorted(x)[ceil(len(x)*.95)-1]),
                         ("Slowest ms",max)]:
        a,b = metric(before), metric(after)
        lines.append(f"| {name} | {a:.2f} | {b:.2f} | {100*(b/a-1):+.1f}% |")
    scoring_note = ("Some scoring now overlaps OCR retries, so the individual stage timers have changed meaning. "
                    if revision == "3" else "Both versions overlap name scoring with OCR retries. ")
    lines.extend(["",f"{faster} of 153 screenshots were faster. The paired bootstrap 95% interval for "
                  f"total time change was {low:+.1f}% to {high:+.1f}% (10,000 resamples, seed 533). "
                  "It describes document variation within one run. Machine load and temperature were uncontrolled.",
                  "", "## Method", "",
                  "The same Windows laptop ran two preloaded workers with the same local weights. "
                  "The release Rust scanner alternated which version went first for each image. "
                  "Each worker scanned one extra warm-up image. Timings include IPC, decoding, OCR, "
                  "name scoring and mask generation. They exclude file reads, app startup, rendering and export. "
                  + scoring_note + "The timings measure one scan at a time and do not predict concurrent throughput.", "",
                  "Run `scripts/p0533.py --snapshot` with the prepared Python environment before editing the worker. "
                  "Run `scripts/p0533.py` afterwards. The snapshot under `.checks` contains only worker source. "
                  "Use `--report` to summarize the saved timings. See [P053.2](../PrivacyBro-Performance-P053.2/P053.2.md) for the pixel scoring baseline."])
    if revision == "4":
        position = lines.index("## Method")
        lines[position:position] = [
            f"{sum(before < 1000)} of 153 scans finished under one second before and "
            f"{sum(after < 1000)} afterwards.", "",
            "P053.3 had a 1,400 ms median in a previous session. Both versions ran faster here. "
            "Only the alternating comparison above estimates the effect of this change. "
            "On dense contact images the new worker can keep an extra English reader in memory. "
            "This run did not benchmark memory or startup.", ""]
        lines[-1] = ("The baseline was commit `222e8cc`. Use `scripts/p0533.py --p0534 --snapshot` with the "
                     "P053.3 worker files before applying the changes. Then run `scripts/p0533.py --p0534` "
                     "with P053.4. Add `--report` to read saved timings. The snapshot includes only worker "
                     "source. See [P053.2](../PrivacyBro-Performance-P053.2/P053.2.md) for pixel scores.")
    (output/f"P053.{revision}.md").write_text("\n".join(lines)+"\n",encoding="utf8",newline="\n")
    print("\n".join(lines[4:12]))


if __name__=="__main__":
    if "--snapshot" in sys.argv:
        old.mkdir(exist_ok=False)
        for name in ("ocr.py","text_people.py","people.py"):
            shutil.copyfile(root/"worker"/name,old/name)
    else:
        if "--report" not in sys.argv:
            compare()
        report()
