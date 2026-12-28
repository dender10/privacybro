"""Compare default same-kind mask coverage on the seven synthetic screenshots."""
import json
import sys
from pathlib import Path
import subprocess

import numpy as np
from PIL import Image

root = Path(__file__).resolve().parents[1]
folder = root / "PrivacyBro-Samples"
import os
if len(sys.argv) != 2:
    sys.exit("Pass the test executable path printed by cargo test --no-run.")
harness = Path(sys.argv[1]).resolve()
debug = harness.parent.parent
os.environ["PATH"] = str(debug) + os.pathsep + os.environ["PATH"]
os.environ["RUST_MIN_STACK"] = "8388608"
# Invoke the real scanner in the test harness without writing OCR text.
result = subprocess.run([harness,"sample_boxes","--ignored","--nocapture","--test-threads=1"],
                         stdout=subprocess.PIPE, text=True, check=True)
answers = json.loads((folder/"targets.json").read_text(encoding="utf8"))
predictions = [json.loads(line.split("PBBOX ")[1]) for line in result.stdout.splitlines() if "PBBOX " in line]
assert len(predictions)==len(answers)==7
passed=True
for page,masks in zip(answers,predictions):
    image = np.array(Image.open(folder/page["file"]).convert("RGB"), dtype=np.int16)
    used=set()
    full=0
    print(page["file"])
    for target in page["targets"]:
        missed=total=0
        for x,y,r,b in target["boxes"]:
            patch=image[y:b,x:r]
            background=np.median(patch.reshape(-1,3),axis=0)
            ink=np.max(abs(patch-background),axis=2)>45
            assert ink.any()
            covered=np.zeros_like(ink)
            for i,m in enumerate(masks):
                if m["kind"]!=target["kind"]: continue
                for box in [m]+([m["continuation"]] if "continuation" in m else []):
                    a,c=max(x,box["x"]),max(y,box["y"])
                    u,v=min(r,box["right"]),min(b,box["bottom"])
                    if u<=a or v<=c or not ink[c-y:v-y,a-x:u-x].any(): continue
                    used.add(i)
                    if m["tier"]!="low": covered[c-y:v-y,a-x:u-x]=True
            missed+=int((ink & ~covered).sum())
            total+=int(ink.sum())
        if missed:
            print("  gap",target["kind"],ascii(target["value"]),target["boxes"],missed,total)
        else: full+=1
    for i,m in enumerate(masks):
        if i not in used: print("  extra",m)
    print("  full",full,"of",len(page["targets"]),"masks",len(masks),"unchecked",sum(m["tier"]=="low" for m in masks))
    passed &= full == len(page["targets"]) == len(used) == len(masks)
if not passed:
    sys.exit("Review missing, partial, duplicate or unmatched masks.")
