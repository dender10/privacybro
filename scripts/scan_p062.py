"""Run one paired OCR pass. Save only numeric geometry, decisions and timings."""
import hashlib
import json
import subprocess
from pathlib import Path
import p052 as h
from scan_p060 import snapshot

root = Path("PrivacyBro-P062")
cache = Path(".checks/p062")
manifest = json.loads((root/"manifest.json").read_bytes())
assert len(manifest) == 100
for r in manifest:
    assert hashlib.sha256((root/r["file"]).read_bytes()).hexdigest() == r["sha256"]
source = snapshot()
rows = []
with subprocess.Popen([h.work/"target/release/p052.exe","--masks"], env=h.env,
                      stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding="utf8") as proc:
    for line in proc.stdout:
        if line.strip() == "END":
            break
        r = json.loads(line)
        if r["cold"]:
            continue
        assert all("value" not in m for m in r["masks"])
        assert r["id"] == str(root)+"/"+manifest[len(rows)]["file"]
        pid = int((h.work/"worker/text_people.pid").read_text())
        r["rss"] = sum(h.resources(p)["rss"] for p in (pid,proc.pid))
        rows.append(r)
        if len(rows)%20 == 0:
            print(len(rows), "scanned", flush=True)
    else:
        raise RuntimeError("Incomplete scan")
    proc.stdin.write("\n")
    proc.stdin.flush()
    assert proc.wait(timeout=20)==0
assert len(rows)==100 and source==snapshot()
(cache/"scan.json").write_text(json.dumps(rows), encoding="utf8")
