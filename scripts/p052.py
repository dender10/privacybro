"""Run from repo root on Windows with .venv/Scripts/python.exe -B scripts/p052.py."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys

root = Path.cwd()
work = root / ".checks/p052"
src = root / "src-tauri/src"
env = os.environ.copy()
env["PATH"] = str(root / ".tools/mingw64/bin") + os.pathsep + env["PATH"]
cargo = ["cargo", "+stable-x86_64-pc-windows-gnu", "build", "--offline", "--release"]


def prepare(worker_source=None):
    worker_source = worker_source or root / "worker"
    work.mkdir(exist_ok=True, parents=True)
    shutil.copy(root / "src-tauri/Cargo.lock", work)
    manifest = (root / "src-tauri/Cargo.toml").read_text()
    deps = "\n".join(s for s in manifest.splitlines() if s.startswith(("serde ", "serde_json ", "regex ")))
    (work / "Cargo.toml").write_text('[package]\nname="p052"\nversion="0.1.0"\nedition="2021"\n[dependencies]\n' + deps)
    (work / "src").mkdir(exist_ok=True)
    shutil.copytree(src / "rules", work / "src/rules", dirs_exist_ok=True)
    shutil.copy(src / "rules.rs", work / "src")
    shutil.copy(root / "scripts/p052.rs", work / "src/main.rs")
    shared = "class ImageScanner:" in (root / "worker/ocr.py").read_text(encoding="utf8")
    # Use the same scanner ownership as the app, omitting native commands.
    engine = (src / "engines.rs").read_text(encoding="utf8").split("#[tauri::command]")[0]
    (work / "src/engines.rs").write_text(engine, encoding="utf8")

    def instrument(source, destination, pairs):
        code = source.read_text(encoding="utf-8-sig")
        for old, new in pairs:
            assert old in code, old
            code = code.replace(old, new, 1)
        destination.write_text(code, encoding="utf8")

    instrument(src / "pipe.rs", work / "src/pipe.rs", [
        ('.parent().unwrap();', ';'),
        ('root.join(".venv', 'root.join("../../.venv'),
    ])
    instrument(src / "worker.rs", work / "src/worker.rs", [
        ("struct Reply {", "struct Reply { prep:f64, page:f64, extra:f64,"),
        ("pub struct Scan {", "pub struct Scan { pub prep:f64, pub page:f64, pub extra:f64,"),
        ("let mut masks = detect", "let t=std::time::Instant::now(); let mut masks = detect"),
        ("Ok(Scan {", "crate::RULES.set(crate::ms(t)); Ok(Scan { prep:reply.prep,page:reply.page,extra:reply.extra,"),
    ])
    infer = "|hits| self.names(text, hits)" if "self.names(text, hits)" in (src / "text_scan.rs").read_text(encoding="utf8") else "|| self.names(text)"
    closure, call = infer.split(" ", 1)
    instrument(src / "text_scan.rs", work / "src/text_scan.rs", [
        (infer, closure+" {let t=std::time::Instant::now(); let r="+call+"; crate::MODEL.set(crate::ms(t)); r}"),
        ("let mut matches = detect(text);", "let t=std::time::Instant::now(); let mut matches = detect(text); crate::RULES.set(crate::ms(t));"),
    ])
    (work / "worker").mkdir(exist_ok=True)
    for script in ["ocr", "text_people"]:
        pairs = [
            ("Path(__file__).resolve().parent", repr(str(root / "worker"))),
            ("def serve():", f'def serve():\n    import os\n    Path(__file__).with_suffix(".pid").write_text(str(os.getpid()))'),
        ]
        if shared:
            if script == "ocr":
                pairs.pop()  # The combined process already registered its PID.
            else:
                pairs.append(("from ocr import ImageScanner", "sys.path.insert(0, str(Path(__file__).resolve().parent))\n                from ocr import ImageScanner"))
        if script == "ocr":
            marker = "class ImageScanner" if shared else "def serve"
            pairs += [
                ('Path(__file__).resolve().parent / "tessdata"', 'Path(' + repr(str(root / "worker/tessdata")) + ')'),
                ("rgb = cv2.imdecode", "a = perf_counter()\n        rgb = cv2.imdecode"),
                ("lines = read_lines(self.page, ready, gray.shape)", "b = perf_counter()\n        lines = read_lines(self.page, ready, gray.shape)\n        c = perf_counter()"),
                ("        return lines\n\n\n" + marker, "        self.metrics = dict(prep=(b-a)*1000, page=(c-b)*1000, extra=(perf_counter()-c)*1000)\n        return lines\n\n\n" + marker),
                ("result.update(ner=", "result.update(**readers.metrics, ner="),
            ]
        if script == "ocr" and "--masks" in sys.argv:
            profile = (root / "scripts/profile_ocr.py").read_text(encoding="utf8")
            pairs.append(('if __name__ == "__main__":', profile + '\nif __name__ == "__main__":'))
        instrument(worker_source / f"{script}.py", work / f"worker/{script}.py", pairs)

def resources(pid):
    import ctypes as c
    k = c.WinDLL("kernel32")
    handle = k.OpenProcess(0x410, False, pid)
    if not handle:
        raise OSError("cannot inspect benchmark process")
    try:
        mem = (c.c_size_t * 10)()
        times = [c.c_ulonglong() for _ in range(4)]
        assert c.sizeof(c.c_void_p) == 8
        assert c.WinDLL("psapi").GetProcessMemoryInfo(handle, mem, c.sizeof(mem))
        assert k.GetProcessTimes(handle, *(c.byref(v) for v in times))
        return dict(private=mem[9]/2**20, peak=mem[1]/2**20, rss=mem[2]/2**20, cpu=(times[2].value + times[3].value)/1e7)
    finally:
        k.CloseHandle(handle)


def machine():
    import winreg
    import platform
    with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0") as key:
        cpu = winreg.QueryValueEx(key, "ProcessorNameString")[0].strip()
    return f"Windows {platform.release()}, {cpu}"


def run():
    import time
    for name in ["text_people", "ocr"]:
        (work / f"worker/{name}.pid").unlink(missing_ok=True)
    rows = []
    start = time.perf_counter()
    args = ["--masks"] if "--masks" in sys.argv else []
    paired = "--paired" in sys.argv
    if paired:
        assert args, "Paired checks require --masks"
        args.append("--paired")
    with subprocess.Popen([work / "target/release/p052.exe", *args], stdin=subprocess.PIPE, stdout=subprocess.PIPE, env=env, text=True, encoding="utf8") as proc:
        for line in proc.stdout:
            if line.strip() == "END":
                break
            row = json.loads(line)
            rows.append(row)
            if row["cold"] or len(rows) % 50 == 0:
                print(len(rows), row["id"], round(row["ms"], 2), flush=True)
        else:
            raise RuntimeError("Incomplete benchmark")
        elapsed = time.perf_counter()-start
        pids = {"scanner":proc.pid}
        for name in ["text_people", "ocr"]:
            pid_file = work / f"worker/{name}.pid"
            if pid_file.exists():
                pid = int(pid_file.read_text())
                if pid not in pids.values():
                    pids[name] = pid
        stats = {name:resources(pid) for name,pid in pids.items()}
        proc.stdin.write("\n")
        proc.stdin.flush()
        assert proc.wait(timeout=10)==0
    assert len({r["id"] for r in rows if not r["cold"]})==693
    if paired:
        pairs = []
        for x,y in zip(rows[::2],rows[1::2],strict=True):
            assert x["id"] == y["id"] and x["cold"] == y["cold"]
            assert x["separate"] != y["separate"] and x.get("masks") == y.get("masks"), x["id"]
            a,b = (x,y) if x["separate"] else (y,x)
            if not a["cold"]:
                pairs.append(dict(id=x["id"], separate=a["ms"], shared=b["ms"]))
        assert len(pairs) == 693
        (work/"paired.json").write_text(json.dumps(pairs,indent=2)+"\n",encoding="utf8",newline="\n")
        return
    result = dict(machine=machine(), seconds=elapsed, logical=os.cpu_count(), resources=stats, rows=rows)
    (work / "measurements.json").write_text(json.dumps(result), encoding="utf8")
    print(elapsed, stats)


if __name__ == "__main__":
    prepare()
    subprocess.run(cargo, cwd=work, env=env, check=True)
    if "--lengths" in sys.argv:
        output = subprocess.check_output([work / "target/release/p052.exe", "--lengths"], env=env)
        samples = [json.loads(line) for line in output.splitlines()]
        assert len(samples) == 60
        (work / "lengths.json").write_text(json.dumps(samples), encoding="utf8")
    else:
        run()
