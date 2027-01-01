"""P061. Run locally on P060 numeric matrices, outside the desktop application."""
import os

for thread_var in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS"):
    os.environ[thread_var] = "1"

import csv
import hashlib
import json
import platform
import subprocess
import sys
from importlib.metadata import version
from pathlib import Path
from time import perf_counter_ns

import numpy as np

from p052 import machine, resources
from p060_data import ROOT, load

OUTPUT = ROOT.parent / "PrivacyBro-P061"
CACHE = ROOT.parent / ".checks/p061"
DATASETS = ("screens", "text")
MODELS = ("logistic", "forest", "lightgbm")
SEED = 61


def metrics(y, scores, threshold):
    positive = scores >= threshold
    tp = int(positive[y == 1].sum())
    fp = int(positive[y == 0].sum())
    fn = int(y.sum()) - tp
    tn = len(y) - tp - fp - fn
    return dict(tp=tp, fp=fp, fn=fn, tn=tn, precision=tp / max(1, tp + fp),
                recall=tp / max(1, tp + fn), f1=2 * tp / max(1, 2 * tp + fp + fn))


def cutoff(y, scores):
    # Largest inclusive cutoff that keeps every validation name.
    return float(scores[y == 1].min())


def audit(dataset, split, n):
    with (ROOT / dataset / f"{split}.audit.csv").open(encoding="utf8") as f:
        rows = list(csv.DictReader(f))
    if len(rows) != n:
        raise ValueError("Misaligned audit rows")
    return rows


def fit(kind, x, y):
    if kind == "logistic":
        from sklearn.linear_model import LogisticRegression
        from sklearn.pipeline import make_pipeline
        from sklearn.preprocessing import StandardScaler
        model = make_pipeline(StandardScaler(), LogisticRegression(
            class_weight="balanced", max_iter=2000, random_state=SEED))
    elif kind == "forest":
        from sklearn.ensemble import RandomForestClassifier
        model = RandomForestClassifier(n_estimators=120, max_depth=12, min_samples_leaf=2,
                                       class_weight="balanced", n_jobs=1, random_state=SEED)
    else:
        import lightgbm as lgb
        config = dict(objective="binary", learning_rate=0.06, num_leaves=15,
                      min_data_in_leaf=8, lambda_l2=1, num_threads=1, verbosity=-1,
                      deterministic=True, force_col_wise=True, seed=SEED)
        counts = np.bincount(y)
        training = lgb.Dataset(x, label=y, weight=len(y) / (2 * counts[y]))
        start = perf_counter_ns()
        model = lgb.train(config, training, num_boost_round=100)
        return model, (perf_counter_ns() - start) / 1e6
    start = perf_counter_ns()
    model.fit(x, y)
    return model, (perf_counter_ns() - start) / 1e6


def predict(kind, model, x):
    if kind == "lightgbm":
        return model.predict(x, num_threads=1)
    return model.predict_proba(x)[:, 1]


def train():
    import pickle
    CACHE.mkdir(exist_ok=True, parents=True)
    frozen = {}
    for dataset in DATASETS:
        x, y, features = load(dataset)
        vx, vy, _ = load(dataset, "validation")
        for kind in MODELS:
            model, elapsed = fit(kind, x, y)
            scores = predict(kind, model, vx)
            threshold = cutoff(vy, scores)
            artifact = pickle.dumps(model, protocol=5)
            path = CACHE / f"{dataset}-{kind}.pkl"
            path.write_bytes(artifact)
            entry = dict(dataset=dataset, model=kind, features=features, fit_ms=elapsed,
                         threshold=threshold, validation=metrics(vy, scores, threshold),
                         size_bytes=len(artifact), sha256=hashlib.sha256(artifact).hexdigest())
            frozen[dataset, kind] = (entry, artifact, scores)
            print(f"Trained {dataset} {kind} in {elapsed:.1f} ms", flush=True)
    return frozen


def benchmark(connection, dataset, kind):
    """Fresh process. Only deserialize bytes just fitted by our parent."""
    import pickle
    vx, _, _ = load(dataset, "validation")
    x, _, _ = load(dataset, "test")
    batches = [x[i:i+16] for i in range(len(x) - 15)]
    base = resources(os.getpid())
    artifact = connection.recv_bytes()
    model = pickle.loads(artifact)
    del artifact
    validation = predict(kind, model, vx)
    scores = predict(kind, model, x)
    timings = {}
    for n in (1, 16):
        samples = []
        for i in range(220):
            batch = batches[(i * 17) % len(batches)][:n]
            start = perf_counter_ns()
            predict(kind, model, batch)
            duration = perf_counter_ns() - start
            if i >= 20:
                samples.append(duration / 1e6)
        timings[str(n)] = dict(median_ms=float(np.median(samples)),
                               p95_ms=float(np.percentile(samples, 95)))
    end = resources(os.getpid())
    ram = dict(base_mib=base["rss"], total_mib=end["rss"],
               extra_mib=end["rss"] - base["rss"], private_delta_mib=end["private"] - base["private"])
    connection.send((validation, scores, timings, ram))
    connection.close()


def evaluate(entry, artifact, original):
    import multiprocessing as mp
    dataset, kind = entry["dataset"], entry["model"]
    ctx = mp.get_context("spawn")
    parent, child = ctx.Pipe()
    process = ctx.Process(target=benchmark, args=(child, dataset, kind))
    process.start()
    child.close()
    with parent:
        parent.send_bytes(artifact)
        validation, scores, timings, memory = parent.recv()
    process.join()
    if process.exitcode:
        raise RuntimeError("Benchmark worker failed")
    np.testing.assert_array_equal(validation, original)
    _, y, _ = load(dataset, "test")
    rows = audit(dataset, "test", len(y))
    active = np.array([r["p059_proposed"] == "1" for r in rows])
    threshold = entry["threshold"]
    entry.update(timings=timings, memory=memory, test=metrics(y, scores, threshold),
                 default_test=metrics(y, scores, 0.5),
                 active=metrics(y[active], scores[active], threshold))
    if dataset == "screens":
        hard = (y == 1) | active | np.array([r["historical_overlap"] == "1" for r in rows])
        entry["challenge"] = metrics(y[hard], scores[hard], threshold)
    entry["misses"] = [dict(row=int(i + 1), score=float(scores[i]), active=bool(active[i]))
                       for i in np.flatnonzero((y == 1) & (scores < threshold))]
    print(dataset, kind, entry["test"], entry["active"], flush=True)
    return entry


def run():
    frozen = train()  # Set every threshold before accessing any test partition.
    entries = [evaluate(*args) for args in frozen.values()]
    packages = {p: version(p) for p in ("numpy", "scipy", "scikit-learn", "lightgbm",
                                        "threadpoolctl", "joblib")}
    result = dict(machine=machine(), python=platform.python_version(), packages=packages,
                  seed=SEED, results=entries)
    OUTPUT.mkdir(exist_ok=True)
    (OUTPUT / "results.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf8")


if __name__ == "__main__":
    run()
