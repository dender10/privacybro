"""Measure false masks on the frozen Everyday fixture set from the repository root."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import p052 as harness

folder = Path("PrivacyBro-Everyday")


def build(directory=folder, *, timed=False):
    # Reuse the local scanner adapter and shared OCR worker without the timing profiler.
    harness.prepare()
    main = harness.work / "src/main.rs"
    prologue = main.read_text(encoding="utf8").split("// In a paired run")[0]
    main.write_text(prologue + """
fn main() {
    let workers = engines::Workers::default();
    for file in std::env::args().skip(1) {
        let data = fs::read(std::path::Path::new("PrivacyBro-Everyday").join(&file)).unwrap();
        let scan = workers.image.scan(data).expect("scanner failed");
        assert!(matches!(scan.ner.as_str(), "model" | "idle"));
        let mut masks = serde_json::to_value(scan.masks).unwrap();
        for mask in masks.as_array_mut().unwrap() {
            mask.as_object_mut().unwrap().retain(|k,_| matches!(k.as_str(),
                "kind" | "tier" | "x" | "y" | "right" | "bottom" | "continuation"));
        }
        println!("{}", json!({"file":file, "masks":masks, "ner":scan.ner}));
    }
}
""", encoding="utf8", newline="\n")
    if directory != folder:
        assert re.fullmatch(r"PrivacyBro-[A-Za-z0-9-]+", directory.name)
        main.write_text(main.read_text(encoding="utf8").replace('"PrivacyBro-Everyday"', '"'+directory.name+'"'),
                        encoding='utf8', newline='\n')
    if timed:
        # Allow the sampler to read both processes after the last reply.
        source = main.read_text(encoding="utf8")
        source = source.replace("let scan = workers", "let start = Instant::now(); let scan = workers")
        source = source.replace("let mut masks =", "let elapsed = ms(start); let mut masks =")
        source = source.replace('"ner":scan.ner', '"ner":scan.ner, "ms":elapsed, "rules":RULES.get()')
        main.write_text(source.rstrip()[:-1] + '    std::io::stdin().read_line(&mut String::new()).unwrap();\n}\n',
                        encoding="utf8", newline="\n")
    subprocess.run(harness.cargo, cwd=harness.work, env=harness.env, check=True)


def fixtures(folder=folder, count=60):
    manifest = json.loads((folder / "manifest.json").read_bytes())
    assert len(manifest) == count == len({row["sha256"] for row in manifest})
    files = [row["file"] for row in manifest]
    assert len(set(files)) == len(files)
    for item in manifest:
        assert re.fullmatch(r"[a-z0-9-]+\.png", item["file"]) and item["targets"] == []
        assert hashlib.sha256((folder / item["file"]).read_bytes()).hexdigest() == item["sha256"]
    return manifest


def scan(folder=folder, count=60, out="p056.json"):
    manifest = fixtures(folder, count)
    files = [row["file"] for row in manifest]
    results = []
    with subprocess.Popen([harness.work / "target/release/p052.exe", *files],
                          env=harness.env, stdout=subprocess.PIPE, text=True, encoding="utf8") as proc:
        for i, line in enumerate(proc.stdout):
            row = json.loads(line)
            assert row["file"] == files[i]
            for m in row["masks"]:
                assert m["tier"] in {"high", "medium", "low"} and "value" not in m
                for rect in [m] + ([m["continuation"]] if m.get("continuation") else []):
                    assert 0 <= rect["x"] < rect["right"] <= manifest[i]["width"]
                    assert 0 <= rect["y"] < rect["bottom"] <= manifest[i]["height"]
            results.append(row)
            if (i+1) % 10 == 0:
                print(i+1, "screens scanned", sum(len(r["masks"]) for r in results), "masks", flush=True)
        assert proc.wait() == 0 and len(results) == len(files)
    record(results, folder / out)


def record(results, out):
    if out.exists():
        assert results == json.loads(out.read_bytes()), "Results changed. Preserve the original baseline."
    else:
        out.write_text(json.dumps(results, indent=2) + "\n", encoding="utf8", newline="\n")


if __name__ == "__main__":
    build()
    if "--build-only" not in sys.argv:
        scan()
