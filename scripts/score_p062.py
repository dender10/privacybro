"""Benchmark the frozen name-only union as an isolated Python scorer."""
import hashlib
import json
import os
import pickle
import time
from pathlib import Path
from p061 import np, predict, MODELS, resources

cache = Path(".checks/p062")
entries = json.loads(Path("PrivacyBro-P061/results.json").read_bytes())["results"]
models = []
start = time.perf_counter()
for kind in MODELS:
    e = next(r for r in entries if r["model"] == kind and r["dataset"] == "screens")
    # Only the locally fitted P061 files matching the original hashes are trusted.
    data = Path(f".checks/p061/screens-{kind}.pkl").read_bytes()
    if hashlib.sha256(data).hexdigest() != e["sha256"]:
        raise ValueError("P061 model mismatch")
    models.append((kind, pickle.loads(data), e["threshold"]))
    assert e["features"] == entries[0]["features"]
features = entries[0]["features"]
load_ms = (time.perf_counter()-start)*1000


def score(row):
    selected = {tuple(c["bounds"]): c["features"] for c in row["examples"] if c["proposed"]}
    indices, values = [], []
    for i, m in enumerate(row["masks"]):
        if m["kind"] != "name":
            continue
        key = tuple(m[k] for k in ("x","y","right","bottom"))
        if key in selected:
            indices.append(i)
            values.append([selected[key][k] for k in features])
    if not values:
        return [], 0
    x = np.asarray(values, dtype=np.float32)
    keep = np.any([predict(k, model, x) >= t for k, model, t in models], axis=0)
    return [i for i, flag in zip(indices, keep) if not flag], len(values)


rows = json.loads((cache/"scan.json").read_bytes())
for row in rows:
    if score(row)[1]:
        break
results = []
for row in rows:
    timings = []
    for _ in range(5):
        t = time.perf_counter_ns()
        drop, n = score(row)
        timings.append((time.perf_counter_ns()-t)/1e6)
    results.append(dict(drop=drop, scored=n, ms=float(np.median(timings))))
rss = resources(os.getpid())["rss"]
(cache/"scores.json").write_text(json.dumps(dict(rows=results, rss=rss, load_ms=load_ms)))
print("Scored",sum(r["scored"] for r in results),"removed",sum(len(r["drop"]) for r in results),"RSS",rss)
