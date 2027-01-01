"""P061 threshold, data boundary and saved report checks."""
import json
import unittest

from p061 import (DATASETS, MODELS, OUTPUT, audit, cutoff, load,
                  metrics, np)


class Comparison(unittest.TestCase):
    def test_threshold_ties_keep_names(self):
        y = np.array([1, 0, 0, 1])
        scores = np.array([0.8, 0.2, 0.3, 0.3])
        t = cutoff(y, scores)
        self.assertEqual(t, 0.3)
        self.assertEqual(metrics(y, scores, t),
                         dict(tp=2, fp=1, fn=0, tn=1, precision=2/3, recall=1, f1=0.8))
        self.assertEqual(metrics(y, scores, 0.9)["fn"], 2)

    def test_partition_boundaries(self):
        for dataset in DATASETS:
            seen = set()
            for split in ("train", "validation", "test"):
                _, y, features = load(dataset, split)
                rows = audit(dataset, split, len(y))
                self.assertTrue(set(features).isdisjoint(rows[0]))
                keys = {(k, r[k]) for k in ("source_id", "group") for r in rows}
                self.assertTrue(keys.isdisjoint(seen))
                seen.update(keys)

    def test_all_results(self):
        rows = json.loads((OUTPUT / "results.json").read_bytes())["results"]
        self.assertCountEqual([(r["dataset"], r["model"]) for r in rows],
                              [(d, m) for d in DATASETS for m in MODELS])
        for r in rows:
            self.assertEqual(r["validation"]["fn"], 0)
            _, y, features = load(r["dataset"], "test")
            self.assertEqual(list(features), r["features"])
            active = np.array([a["p059_proposed"] == "1"
                               for a in audit(r["dataset"], "test", len(y))])
            for key, labels in (("test", y), ("default_test", y), ("active", y[active])):
                s = r[key]
                self.assertEqual(s["tp"] + s["fn"], labels.sum())
                self.assertEqual(s["tn"] + s["fp"], len(labels) - labels.sum())
            self.assertEqual(r["test"]["fn"], len(r["misses"]))
            self.assertEqual(r["active"]["fn"], sum(m["active"] for m in r["misses"]))
            for b in r["timings"].values():
                self.assertGreaterEqual(b["p95_ms"], b["median_ms"])
                self.assertGreater(b["median_ms"], 0)


if __name__ == "__main__":
    unittest.main()
