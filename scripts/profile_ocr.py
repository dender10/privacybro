# Injected into an isolated worker copy by scripts/p052.py --masks.
# Aggregate time only. Nested functions can overlap.
def profile_stage(fn):
    def call(*args, **kwargs):
        start = perf_counter()
        try:
            return fn(*args, **kwargs)
        finally:
            totals[fn.__name__] = totals.get(fn.__name__, 0) + perf_counter() - start
    return call


totals = {}
for key in list(globals()):
    if key.startswith("retry_") or key in ("table_regions", "ink_extensions", "note_lines", "preprocess", "read_lines", "text_regions"):
        globals()[key] = profile_stage(globals()[key])

original_scan = Readers.scan


def timed_scan(self, *args, **kwargs):
    lines = original_scan(self, *args, **kwargs)
    Path(__file__).with_suffix(".stats").write_text(json.dumps(totals))
    return lines


Readers.scan = timed_scan
