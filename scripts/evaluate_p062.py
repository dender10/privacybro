"""Evaluate actual ink coverage, including the union of overlapping masks."""
import json
from collections import Counter
from pathlib import Path
import cv2
import numpy as np
from p052 import machine

root = Path("PrivacyBro-P062")
cache = Path(".checks/p062")
manifest = json.loads((root/"manifest.json").read_bytes())
rows = json.loads((cache/"scan.json").read_bytes())
scores = json.loads((cache/"scores.json").read_bytes())
assert len(rows) == len(scores["rows"]) == len(manifest) == 100


def fields(item):
    if not item["targets"]:
        return []
    file = item["file"]
    diff = np.any(cv2.imread(str(root/file)) != cv2.imread(str(cache/file)), axis=2)
    result = []
    for target in item["targets"]:
        x, y, r, b = (target[k] for k in ("x","y","right","bottom"))
        # Include glyph overhang outside the CSS advance width.
        x, y, r, b = x-4, y-4, r+4, b+4
        ys, xs = np.where(diff[y:b,x:r])
        assert len(xs)>30
        result.append((target["kind"],xs+x,ys+y))
    assert sum(len(x) for _,x,y in result) == diff.sum()
    return result


def evaluate(masks, targets):
    covered = [np.zeros(len(x),dtype=bool) for _,x,y in targets]
    fp = []
    for mask in masks:
        hit = False
        for box in [mask,mask.get("continuation")]:
            if not box:
                continue
            for i, (_,x,y) in enumerate(targets):
                overlap = (x>=box["x"]) & (x<box["right"]) & (y>=box["y"]) & (y<box["bottom"])
                covered[i] |= overlap
                hit |= bool(overlap.any())
        if not hit:
            fp.append(mask["kind"])
    return dict(fp=fp, covered=[kind for (kind,_,_),c in zip(targets,covered) if c.all()],
                partial=sum(int(c.any() and not c.all()) for c in covered),
                pixels=sum(int(c.sum()) for c in covered))


details = []
for item, row, score in zip(manifest,rows,scores["rows"]):
    targets = fields(item)
    data = dict(file=item["file"],clean=not targets,scored=score["scored"],removed=len(score["drop"]),
                base_ms=row["ms"]-row["feature_ms"], extract_ms=row["feature_ms"],
                score_ms=score["ms"], combined_ms=row["ms"]+score["ms"], rss=row["rss"])
    for mode in ("default","all"):
        for method in ("current","combined"):
            masks = [m for i,m in enumerate(row["masks"]) if
                     (mode=="all" or m["tier"]!="low") and
                     (method=="current" or i not in score["drop"])]
            data[mode+"_"+method] = evaluate(masks,targets)
    details.append(data)


def stats(values):
    return dict(median=float(np.median(values)), p95=float(np.percentile(values,95)))


summary = dict(machine=machine(), scorer_rss=scores["rss"], load_ms=scores["load_ms"],
               scored=sum(d["scored"] for d in details),active=sum(d["scored"]>0 for d in details))
for mode in ("default","all"):
    for method in ("current","combined"):
        key = mode+"_"+method
        summary[key] = dict(
            fp=sum(len(d[key]["fp"]) for d in details),
            categories=dict(Counter(k for d in details for k in d[key]["fp"])),
            clean=sum(len(d[key]["fp"]) for d in details if d["clean"]),
            affected=sum(bool(d[key]["fp"]) for d in details),
            covered=dict(Counter(k for d in details for k in d[key]["covered"])),
            partial=sum(d[key]["partial"] for d in details))
    summary[mode+"_pixel_losses"] = [d["file"] for d in details if
        d[mode+"_current"]["pixels"] > d[mode+"_combined"]["pixels"]]
for key in ("base_ms","combined_ms","score_ms","extract_ms","rss"):
    summary[key] = stats([d[key] for d in details])
summary["added_ms"] = stats([d["score_ms"]+d["extract_ms"] for d in details])
summary["active_ms"] = stats([d["score_ms"] for d in details if d["scored"]])
print(json.dumps(summary))
(root/"results.json").write_text(json.dumps(dict(summary=summary,rows=details),indent=2)+"\n")
