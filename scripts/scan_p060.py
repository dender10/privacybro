"""P060 offline feature capture. Run from the repository root with Python -B.
Only the benchmark copy of the scanner includes the feature module.
"""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
from statistics import median

import everyday
import p052 as h
import verify_p059

cache = Path(".checks/p060")
root = Path("PrivacyBro-P060")


def fixtures():
    expected = verify_p059.reference()
    for suite, n in (("Everyday",60),("P057",100),("P059",100)):
        everyday.fixtures(Path("PrivacyBro-"+suite), n)
    # P045 uses eight rendered, synthetic probes.
    if not all(Path(f".checks/p045/{i:02}.png").is_file() for i in range(1,9)):
        subprocess.run(["node","scripts/check_p045.mjs","--render"],check=True)
    for r in json.loads(Path("PrivacyBro-P059/after.json").read_bytes())["rows"]:
        expected["PrivacyBro-P059/"+r["file"]] = r["masks"]
    assert len(expected)==413
    return expected


def replace(file, old, new):
    data = file.read_text(encoding="utf8")
    assert data.count(old)==1, old
    file.write_text(data.replace(old,new), encoding="utf8", newline="\n")


def prepare():
    h.prepare()
    src = h.work / "src"
    shutil.copy("scripts/p060_features.rs",src/"rules/p060_features.rs")
    with (src/"rules.rs").open("a", encoding="utf8", newline="\n") as f:
        f.write("\npub(crate) mod p060_features;\n")
    # Add a side channel to the benchmark only, after masks and ink are final.
    worker = src/"worker.rs"
    replace(worker,"pub struct Scan {","pub struct Scan { pub samples:Vec<crate::rules::p060_features::Example>, pub feature_ms:f64,")
    replace(worker,"Ok(Scan {", """
        let start=std::time::Instant::now();
        let samples=crate::rules::p060_features::extract(&reply.lines,&masks);
        let feature_ms=crate::ms(start);
        Ok(Scan {samples,feature_ms,""")
    main = src/"main.rs"
    replace(main,'("PrivacyBro-Frontier", 30),','''("PrivacyBro-P059",100),
        ("PrivacyBro-P057",100),
        ("PrivacyBro-Everyday",60),
        ("PrivacyBro-Frontier", 30),''')
    replace(main, 'assert_eq!(count, 153);', 'assert_eq!(count, 413);')
    replace(main, '"masks":boxes,', '"examples":scan.samples,"feature_ms":scan.feature_ms,"masks":boxes,')
    subprocess.run(h.cargo,cwd=h.work,env=h.env,check=True)


def snapshot():
    files = sorted(Path("src-tauri/src").rglob("*.rs")) + sorted(Path("worker").glob("*.py"))
    return {str(p):hashlib.sha256(p.read_bytes()).hexdigest() for p in files}


def scan():
    expected=fixtures()
    source=snapshot()
    cache.mkdir(exist_ok=True,parents=True)
    prepare()
    rows={}
    texts=set()
    with subprocess.Popen([h.work/"target/release/p052.exe","--masks"],env=h.env,
                          stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True,encoding="utf8") as proc:
        for line in proc.stdout:
            if line.strip()=="END":
                break
            r=json.loads(line)
            if r["cold"]:
                continue
            name=r["id"]
            if "ocr" not in r:
                texts.add(name)
                if len(texts)==540:
                    print("540 text predictions matched",flush=True)
                continue
            assert name not in rows and expected[name]==r["masks"], name
            assert sum(m["kind"] in ("name","credit") for m in r["masks"])==sum(
                e["proposed"] for e in r["examples"]), name
            assert all(all(type(v) is int for v in e["features"].values()) for e in r["examples"])
            rows[name]={k:r[k] for k in ("examples","feature_ms")}
            if len(rows)%25==0:
                print(len(rows),"screens matched",sum(len(a["examples"]) for a in rows.values()),"candidates",flush=True)
        else:
            raise RuntimeError("Incomplete scan")
        proc.stdin.write("\n")
        proc.stdin.flush()
        assert proc.wait(timeout=15)==0
    assert len(texts)==540 and rows.keys()==expected.keys() and source==snapshot()
    # No OCR strings, partial tokens, image bytes or user clipboard contents.
    result=dict(source=source, text_count=len(texts), rows=rows,
                extractor=hashlib.sha256(Path("scripts/p060_features.rs").read_bytes()).hexdigest())
    (cache/"numeric.json").write_text(json.dumps(result), encoding="utf8")
    print(len(rows),"mask sets unchanged. Offline extraction median ms",
          round(median(r["feature_ms"] for r in rows.values()),3))


if __name__=="__main__":
    scan()
