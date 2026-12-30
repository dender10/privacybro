"""Verify the sparse window path against exhaustive inference on fabricated text."""
import json
import os
from pathlib import Path
import sys
from statistics import median
from time import perf_counter

sys.path.insert(0, str(Path("worker").resolve()))
from text_people import People, person_ranges


def case(dense):
    spacer = "today we reviewed the project and shared our notes. " * (2 if dense else 45)
    people = ["Maria Lopez", "Олена Коваль", "Peter Brown"]
    text = "🎨 " + spacer
    spans = []
    for n in range(18 if dense else 3):
        text += "Please contact "
        name = people[n % len(people)]
        start = len(text.encode("utf-16-le")) // 2
        spans.append((start, start + len(name)))
        text += name + ". " + spacer
    return text, set(spans)


def run():
    samples = []
    for dense in (False, True):
        text, spans = case(dense)
        reference = None
        for mode in ("before", "after"):
            model = People()
            model.load(threads=2 if mode == "before" else min(4, max(1, (os.cpu_count() or 2)//2)))
            model.tokenizer.enable_truncation(max_length=512, stride=48)
            times = []
            for trial in range(4):
                t = perf_counter()
                matches = person_ranges(model, text, None if mode == "before" else sorted(spans))
                if trial:
                    times.append((perf_counter()-t)*1000)
                confirmed = spans.intersection(map(tuple, matches))
                if reference is None:
                    reference = confirmed
                assert reference and confirmed == reference
            samples.append(dict(mode=mode, dense=dense, characters=len(text),
                                candidates=len(spans), confirmed=len(confirmed),
                                median_ms=median(times), times_ms=times))
            print(mode, len(text), len(confirmed), round(median(times), 2), flush=True)
            del model
    Path("PrivacyBro-Performance-P053/long.json").write_text(
        json.dumps(samples, indent=2)+"\n", encoding="utf8", newline="\n")


if __name__ == "__main__":
    run()
