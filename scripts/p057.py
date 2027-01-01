"""Run the frozen P057 holdout only. The executable uses the same scanner as the Windows build."""
from pathlib import Path
import json
import everyday

directory = Path("PrivacyBro-P057")
items = everyday.fixtures(directory, 100)
old = everyday.fixtures()
assert not ({r["sha256"] for r in old} & {r["sha256"] for r in items})
assert len({r["layout"] for r in items}) == 25
for key, value in [("surface","app"),("language","uk"),("theme","light")]:
    assert sum(r[key] == value for r in items) == 50
everyday.build(directory)
everyday.scan(directory, 100, "results.json")
results = json.loads((directory / "results.json").read_bytes())
assert all(r["ner"] == "model" for r in results)
print("Completed 100 unique P057 screenshots with the name model active on every image.")
