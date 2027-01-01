"""Post-hoc agreement check only. Never change the frozen thresholds."""
import json

from p061 import MODELS, OUTPUT, audit, fit, load, metrics, np, predict


def run():
    entries = json.loads((OUTPUT / "results.json").read_bytes())["results"]
    x, y, _ = load("screens", "train")
    tx, ty, _ = load("screens", "test")
    rows = audit("screens", "test", len(ty))
    active = np.array([row["p059_proposed"] == "1" for row in rows])
    hard = active | (ty == 1) | np.array([row["historical_overlap"] == "1" for row in rows])
    decisions = []
    for kind in MODELS:
        entry = next(r for r in entries if r["model"] == kind and r["dataset"] == "screens")
        model, _ = fit(kind, x, y)
        scores = predict(kind, model, tx)
        flags = scores >= entry["threshold"]
        misses = [int(i+1) for i in np.flatnonzero((ty == 1) & ~flags)]
        if (metrics(ty, scores, entry["threshold"]) != entry["test"]
                or misses != [m["row"] for m in entry["misses"]]
                or metrics(ty[active], scores[active], entry["threshold"]) != entry["active"]):
            raise ValueError("The fitted model failed to reproduce P061 results")
        decisions.append(flags)
    # This diagnostic was motivated by test mistakes. Never use it for calibration.
    supported = np.any(decisions, axis=0)
    result = {key: metrics(ty[mask], supported[mask], 1) for key, mask in
              (("active", active), ("challenge", hard), ("all", np.ones_like(active)))}
    print(json.dumps(result))
    (OUTPUT / "exploratory.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf8")


if __name__ == "__main__":
    run()
