"""Score all synthetic screenshots, preserving the original reports and labels."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

from PIL import Image
import score_p046 as scoring
from run_p046 import fixtures, validate
from compare_p046 import HTML


def checked(path, digest):
    data = path.read_bytes()
    assert hashlib.sha256(data).hexdigest() == digest, path
    return json.loads(data)


def compare(folder, pages, baseline, scans, record):
    print(folder)
    current = dict(zip((p["file"] for p in pages), scans, strict=True))
    for predictions in (baseline, current):
        validate(pages, predictions)
    # Use the same value-only pixel metric and threshold on both sides.
    scoring.ROOT = folder
    report = ["# P048 · " + folder.name, "", "[Compare the screenshots](P048.html)", "",
              "Before uses the saved scanner output at P047. After uses the P048 rules. "
              "Strict coverage requires every measured value pixel under the right category. "
              "A pass also requires all controls clear and no extra masks. "
              "These fabricated cases informed development and lack independent human review.", ""]
    report.extend(scoring.compare(pages, baseline, current, True))
    rows = []
    for page in pages:
        file = page["file"]
        with Image.open(folder / file) as image:
            fields = [(t["kind"], *scoring.value_pixels(page, t, *image.size))
                      for t in page["targets"]]
        sides = []
        for predictions in (baseline, current):
            masks = predictions[file]
            scores = []
            for all_on in (False, True):
                score, _ = scoring.measure(fields, [m for m in masks if all_on or m["tier"] != "low"])
                scores.append({k: score[k] for k in ("targets", "full", "controls", "clear",
                                                     "extra", "visible_ink")})
            sides.append(dict(masks=masks, scores=scores))
        rows.append(dict(file=file, title=page.get("title", file), sides=sides,
                         targets=[dict(kind=t["kind"], boxes=t["boxes"]) for t in page["targets"]]))
    html = (HTML.replace("P046", "P048").replace("Before · P045", "Before · P047")
            .replace("AFTER.md", "P048.md")
            .replace("__SCENES__", json.dumps(rows).replace("<", r"\u003c")))
    for name, data in [("P048.md", "\n".join(report)), ("P048.html", html),
                       ("predictions-p048.json", json.dumps(current, indent=2) + "\n")]:
        path = folder / name
        if record and not path.exists():
            path.write_text(data, encoding="utf8", newline="\n")
        else:
            assert path.read_text(encoding="utf8") == data, path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--record", action="store_true")
    parser.add_argument("--saved", action="store_true", help="Read a prior local coordinate-only run")
    args = parser.parse_args()
    if args.saved:
        output = Path(".checks/p048-all.jsonl").read_bytes()
    else:
        subprocess.run(["node", "scripts/check_p045.mjs", "--render"], check=True)
        output = subprocess.check_output([".checks/p046/scan.exe", "--p048"])
    scans = list(map(json.loads, output.splitlines()))
    assert len(scans) == 153
    assert all("value" not in mask for scan in scans for mask in scan)
    scenes = Path("PrivacyBro-Scenes")
    pages, _ = fixtures()
    compare(scenes, scoring.load_values(pages),
            checked(scenes / "predictions-after.json",
                    "473d0405d4e0a011002ff428a9a9e5da74b8e21bd5e5824a0bca33dcd73357dc"),
            scans[30:60], args.record)
    frontier = Path("PrivacyBro-Frontier")
    hashes = checked(frontier / "Frozen.json",
                     "c131c4bf48ea605fb0ecc9444ade3363b7508bcbe40a31e0017ca10cc20e6722")
    for file, digest in hashes.items():
        assert hashlib.sha256((frontier / file).read_bytes()).hexdigest() == digest
    compare(frontier, json.loads((frontier / "targets.json").read_bytes()),
            checked(frontier / "predictions.json",
                    "edb120b754f35cfb542be8202260caffdba6b9887d86f3605d54b53ba11c1eb9"),
            scans[:30], args.record)
    subprocess.run(["node", "scripts/check_p045.mjs", "--score-stdin"],
                   input=json.dumps(scans[60:68]).encode(), check=True)
    fingerprints = json.loads(Path("scripts/p036-masks.json").read_bytes())
    start = 68
    for suite in ("Samples", "Holdout", "Context", "Unseen", "Complex", "Challenge",
                  "Identity", "Stress", "Finale"):
        folder = Path("PrivacyBro-" + suite)
        predictions = {}
        for path in sorted(folder.glob("*.png")):
            masks = scans[start]
            start += 1
            data = json.dumps(masks, separators=(",", ":")).encode()
            assert hashlib.sha256(data).hexdigest() == fingerprints.pop(suite + "/" + path.name), path
            predictions[path.name] = masks
        subprocess.run([sys.executable, "-B", "scripts/score_exports.py", folder],
                       input=json.dumps(predictions).encode(), check=True)
    assert not fingerprints and start == 153
    print("All 153 scans scored. All 85 P036 mask fingerprints matched.")


if __name__ == "__main__":
    main()
