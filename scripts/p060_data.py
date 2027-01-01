"""Load one P060 numeric matrix. Audit fields cannot enter X through this API."""
import csv
import json
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1] / "PrivacyBro-P060"


def load(dataset="screens", split="train"):
    if dataset not in ("screens", "text") or split not in ("train", "validation", "test"):
        raise ValueError("Unknown dataset or partition")
    info = json.loads((ROOT / "summary.json").read_bytes())[dataset]
    path = ROOT / dataset / (split + ".csv")
    with path.open(encoding="utf8") as stream:
        header = next(csv.reader(stream))
    if header != ["label", *info["features"]]:
        raise ValueError("Matrix schema mismatch")
    matrix = np.loadtxt(path, delimiter=",", skiprows=1, dtype=np.float32, ndmin=2)
    expected = info["splits"][split]
    if matrix.shape != (expected["rows"], len(header)) or not np.isfinite(matrix).all():
        raise ValueError("Invalid data")
    y = matrix[:, 0]
    if set(y) != {0, 1} or int(y.sum()) != expected["names"]:
        raise ValueError("Invalid labels")
    return matrix[:, 1:].copy(), y.astype(np.uint8), tuple(header[1:])

def load_challenge(split="train"):
    """Keep all screen names and verified current or historical false alarms.

    This intentionally enriched slice tests difficult decisions. Use the full
    matrices as well. Do not estimate production class frequencies from it.
    """
    x, y, features = load("screens", split)
    with (ROOT / "screens" / (split + ".audit.csv")).open(encoding="utf8") as f:
        rows = list(csv.DictReader(f))
    if len(rows) != len(y):
        raise ValueError("Audit length mismatch")
    # Select rows using metadata without handing any metadata to the model.
    keep = (y == 1) | np.asarray([
        r["historical_overlap"] == "1" or r["p059_proposed"] == "1"
        for r in rows
    ])
    return x[keep], y[keep], features
