"""Compare P046 mask geometry with frozen labels, without handling recognized text."""
from collections import Counter
import json

import numpy as np
from PIL import Image

from run_p046 import ROOT, arguments, fixtures, read, validate


def pixels(image, target):
    # Keep the original P046 foreground threshold and half-open coordinates.
    for left, top, right, bottom in target["boxes"]:
        patch = image[top:bottom, left:right]
        bg = np.median(patch.reshape(-1, 3), axis=0)
        y, x = np.where(np.max(abs(patch - bg), axis=2) > 45)
        assert len(x)
        yield x + left, y + top


def value_pixels(page, target, width, height):
    """Read half-open runs from the separately rendered value-only layer."""
    blocks = []
    seen = {}
    for y, left, right in target["ink"]:
        if not (0 <= y < height and 0 <= left < right <= width):
            raise ValueError(f"Invalid value run in {page['file']}")
        if left < seen.get(y, 0):
            raise ValueError(f"Overlapping or unsorted runs in {page['file']}")
        seen[y] = right
        blocks.append((np.arange(left, right), np.full(right-left, y)))
    if not blocks:
        raise ValueError(f"No value ink in {page['file']}")
    return np.concatenate([x for x, _ in blocks]), np.concatenate([y for _, y in blocks])


def load_values(pages):
    values = json.loads(read("value-ink.json",
                             "2089bd151fecc0b01688bdf97781eb8b460a99797e3b0cee00159316d6d7e73d"))
    for page, annotated in zip(pages, values, strict=True):
        assert page["file"] == annotated["file"]
        for old, new in zip(page["targets"], annotated["targets"], strict=True):
            assert old["kind"] == new["kind"] and old["boxes"] == new["boxes"]
    return values


def covered(mask, x, y):
    hit = np.zeros(len(x), dtype=bool)
    for box in (mask, mask.get("continuation")):
        if box:
            hit |= ((x >= box["x"]) & (x < box["right"]) &
                    (y >= box["y"]) & (y < box["bottom"]))
    return hit


def measure(fields, masks):
    counts = Counter()
    coverage = []
    touched = set()
    for kind, x, y in fields:
        strict = np.zeros(len(x), dtype=bool)
        any_kind = strict.copy()
        for index, mask in enumerate(masks):
            hit = covered(mask, x, y)
            any_kind |= hit
            if kind == mask["kind"] and hit.any():
                strict |= hit
                touched.add(index)
        coverage.append((strict, any_kind))
        if kind == "ignore":
            counts["clear"] += int(not any_kind.any())
            counts["controls"] += 1
            counts["control_ink"] += int(any_kind.sum())
            continue
        counts["targets"] += 1
        counts["ink"] += len(x)
        counts[kind] += 1
        counts["full_" + kind] += int(strict.all())
        counts["full"] += int(strict.all())
        counts["miss"] += int(not strict.any())
        counts["partial"] += int(strict.any() and not strict.all())
        counts["hidden"] += int(any_kind.all())
        counts["strict_left"] += int((~strict).sum())
        counts["visible_ink"] += int((~any_kind).sum())
    for index, mask in enumerate(masks):
        if index not in touched:
            counts["extra"] += 1
            counts["extra_" + mask["kind"]] += 1
    counts["exposed"] = int(counts["visible_ink"] > 0)
    counts["pass"] = int(not (counts["strict_left"] or counts["control_ink"] or counts["extra"]))
    counts["negative"] = int(not counts["targets"])
    counts["clean"] = int(not counts["targets"] and not masks)
    return counts, coverage


def changes(fields, old, new):
    notes = []
    for i, ((kind, x, _), (s0, a0), (s1, a1)) in enumerate(zip(fields, old, new, strict=True), 1):
        if kind == "ignore":
            before, after = int(a0.sum()), int(a1.sum())
            lost = int((a1 & ~a0).sum())
            if before != after or lost:
                notes.append(f"#{i} control ink {before} → {after} ({lost} newly masked)")
        else:
            lost = int((a0 & ~a1).sum())
            strict_loss = int((s0 & ~s1).sum())
            if not s0.all() or not s1.all():
                note = (f"#{i} {kind} strict gaps {int((~s0).sum())} → {int((~s1).sum())}"
                        f", visible {int((~a0).sum())} → {int((~a1).sum())} of {len(x)}")
                if lost or strict_loss:
                    note += f" ({lost} newly visible, {strict_loss} newly outside correct type)"
                notes.append(note)
    return " · ".join(notes) or "—"


def summary(c):
    return (f"{c['full']}/{c['targets']} | {c['partial']} | {c['miss']} | "
            f"{c['hidden']}/{c['targets']} | {c['visible_ink']}/{c['ink']} | {c['exposed']} | "
            f"{c['clear']}/{c['controls']} | {c['extra']} | {c['clean']}/{c['negative']} | {c['pass']}")


def compare(pages, before, after, values_only):
    out = []
    samples = []
    for page in pages:
        with Image.open(ROOT / page["file"]) as png:
            image = np.asarray(png.convert("RGB"), dtype=np.int16)
        if values_only:
            fields = [(t["kind"], *value_pixels(page, t, image.shape[1], image.shape[0]))
                      for t in page["targets"]]
        else:
            fields = [(t["kind"], x, y) for t in page["targets"] for x, y in pixels(image, t)]
        assert len(fields) == len(page["targets"])
        samples.append((page["file"], fields))
    for all_on in [False, True]:
        heading = "All suggestions" if all_on else "Default selection"
        totals = [Counter(), Counter()]
        details = []
        for file, fields in samples:
            results = [measure(fields, [m for m in dataset[file] if all_on or m["tier"] != "low"])
                       for dataset in (before, after)]
            (old, old_bits), (new, new_bits) = results
            totals[0].update(old)
            totals[1].update(new)
            detail = changes(fields, old_bits, new_bits)
            delta = [f"{old[k]} → {new[k]}" for k in ("full", "visible_ink", "clear", "extra")]
            details.append(f"| [{file}]({file}) | " + " | ".join(delta) + f" | {detail} |")
        a, b = totals
        print(heading)
        for label, row in zip(("Before", "After"), totals):
            print(label, summary(row))
        out += [f"### {heading}", "",
                "| Run | Strict | Partial | Missed | Hidden | Visible ink | Exposed | Clear controls | Extras | Clean negatives | Passes |",
                "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
                f"| Before | {summary(a)} |", f"| After | {summary(b)} |", "",
                "| Type | Targets | Strict before | Strict after | Extra before | Extra after |",
                "|---|---:|---:|---:|---:|---:|"]
        for kind in sorted({k for _, fields in samples for k, _, _ in fields if k != "ignore"}):
            out.append(f"| {kind} | {a[kind]} | {a['full_'+kind]} | {b['full_'+kind]} | "
                       f"{a['extra_'+kind]} | {b['extra_'+kind]} |")
        out += ["", "Arrows show before and after. Field numbers follow the answer key. "
                "Strict gaps and visible counts measure ink pixels. Newly visible pixels are "
                "checked individually even when other parts of the same field gained coverage.", "",
                "| File | Strict | Visible ink | Clear controls | Extras | Field differences and remaining gaps |",
                "|---|---:|---:|---:|---:|---|", *details, ""]
    return out


def report(pages, before, after, values=None):
    validate(pages, before)
    validate(pages, after)
    out = ["# P046 · Screenshot detection comparison", "",
           "[Original P045 baseline](RESULTS.md) on the same 30 fictional screenshots. "
           "The first 25 contain sensitive fields. Five contain only controls.", "",
           "Strict coverage requires masks of the expected type over every ink pixel. "
           "Hidden counts complete coverage by any type. Visible ink counts pixels outside every mask. "
           "Exposed counts images with any visible sensitive ink. An extra mask touches no target of its own type. "
           "A pass requires strict coverage, all controls untouched and no extras.", ""]
    methods = [("Original rectangles", pages)]
    if values is not None:
        methods.append(("Value-only ink", values))
        out += ["[Compare both scans side by side](COMPARE.html). "
                "The viewer uses value-only ink. Unchecked suggestions stay visible by default.", "",
                "The original rectangles sometimes include ink from a neighbouring label. "
                "The second comparison uses separately rendered value-only ink on the same screenshots "
                "with exactly the same masks. Comparing before and after within each section isolates "
                "detector changes from annotation changes.", "",
                "The frozen baseline counts images with incomplete coverage by the expected type. "
                "Here, Exposed counts images with visible pixels even after masks of every type are combined. "
                "One original field was fully covered by a different type.", ""]
    for method, dataset in methods:
        out += [f"## {method}", ""]
        print(method)
        out.extend(compare(dataset, before, after, method == "Value-only ink"))
    out += ["## Method", "",
            "In the original method, foreground differs from the median of the labelled rectangle by more than 45 in at least "
            "one RGB channel. Overlapping masks count once per pixel. A single masked foreground pixel "
            "fails a control. The benchmark does not measure all surrounding text or transcription quality. "
            "To isolate the values, the renderer verified each original PNG byte for byte and took a second "
            "screenshot with only the values hidden. It compared the two renderings at the same threshold "
            "and checked that every changed pixel fell inside a labelled box. The original boxes contain "
            "34 additional foreground pixels across nine sensitive fields. All 34 are absent from the "
            "value layer. The frozen inputs, answer key and earlier predictions remain intact.", "",
            "These examples informed development and lack independent human scoring. "
            "Check the actual preview before sharing. Selecting every suggestion also hides 29 controls.", ""]
    return "\n".join(out)


def main():
    args = arguments()
    pages, before = fixtures()
    path = ROOT / "AFTER.md"
    after = json.loads(read("predictions-after.json")) if args.after else before
    result = report(pages, before, after, load_values(pages) if args.after else None)
    if args.after and args.verify:
        if path.read_text(encoding="utf8") != result:
            raise ValueError("P046 comparison changed")
        print("Comparison verified")
    elif args.after:
        path.write_text(result, encoding="utf8")
    else:
        print("Baseline only. Use --after for the comparison.")


if __name__ == "__main__":
    main()
