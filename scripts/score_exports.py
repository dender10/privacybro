"""Read coordinate-only scanner output on stdin. Never rewrite baseline reports."""
import json
from pathlib import Path
import sys

import numpy as np
from PIL import Image


def ink(target, image):
    if "ink" in target:
        for y, left, right in target["ink"]:
            for x in range(left, right):
                yield x, y
    else:
        # The original seven fixtures have only text rectangles.
        for left, top, right, bottom in target["boxes"]:
            patch = image[top:bottom, left:right]
            bg = np.median(patch.reshape(-1, 3), axis=0)
            ys, xs = np.where(np.max(abs(patch - bg), axis=2) > 45)
            assert len(xs)
            yield from zip(xs + left, ys + top)


def pixels_in(mask, x, y):
    hit = np.zeros(len(x), dtype=bool)
    for box in (mask, mask.get("continuation")):
        if box:
            hit |= ((x >= box["x"]) & (x < box["right"]) &
                    (y >= box["y"]) & (y < box["bottom"]))
    return hit


def main():
    folder = Path(sys.argv[1])
    pages = json.loads((folder / "targets.json").read_text(encoding="utf8"))
    scans = json.load(sys.stdin)
    assert [p["file"] for p in pages] == sorted(scans)
    full = targets = clear = controls = extras = unchecked = complete = 0
    review = review_complete = review_clear = 0
    unexpected = 0
    for page in pages:
        masks = scans[page["file"]]
        unchecked += sum(m["tier"] == "low" for m in masks)
        touched = set()
        image = None
        if any("ink" not in t for t in page["targets"]):
            image = np.asarray(Image.open(folder / page["file"]).convert("RGB"), dtype=np.int16)
        passed = True
        reviewed = True
        for number, target in enumerate(page["targets"], 1):
            x, y = np.array(list(ink(target, image))).T
            covered = np.zeros(len(x), dtype=bool)
            optional = covered.copy()
            control = target["kind"] == "ignore"
            for i, mask in enumerate(masks):
                if not control and mask["kind"] != target["kind"]:
                    continue
                hit = pixels_in(mask, x, y)
                optional |= hit
                if not control and hit.any():
                    touched.add(i)
                if mask["tier"] != "low":
                    covered |= hit
            if control:
                controls += 1
                clear += int(not covered.any())
                review_clear += int(not optional.any())
                reviewed &= not optional.any()
                passed &= not covered.any()
            else:
                targets += 1
                # Only the intentionally damaged copies are meant to be unchecked.
                if target.get("role") != "damaged" and not covered.all():
                    unexpected += 1
                    print(page["file"], "default coverage lost", number, target["kind"])
                full += int(covered.all())
                review += int(optional.all())
                reviewed &= bool(optional.all())
                passed &= bool(covered.all())
            if (control and optional.any()) or (not control and not optional.all()):
                print(page["file"], "check field", number, target["kind"])
        extras += len(masks) - len(touched)
        complete += int(passed)
        review_complete += int(reviewed)
        if not reviewed or len(touched) != len(masks):
            print(page["file"], "coverage passed", passed, "unmatched", len(masks) - len(touched))

    print(folder.name, f"coverage {full}/{targets}, controls {clear}/{controls}, "
          f"images {complete}/{len(pages)}, unmatched {extras}, unchecked {unchecked}")
    print(f"Including suggestions: {review}/{targets}, controls {review_clear}/{controls}, "
          f"images {review_complete}/{len(pages)}")
    if unexpected or review != targets or review_clear != controls or extras:
        sys.exit(1)


if __name__ == "__main__":
    main()
