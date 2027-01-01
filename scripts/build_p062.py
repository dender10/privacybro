"""Create a benchmark-only scanner that emits P060 features after detection."""
import shutil
import subprocess
import p052 as h
from scan_p060 import replace

h.prepare()
src = h.work / "src"
shutil.copy("scripts/p060_features.rs", src / "rules/p060_features.rs")
with (src / "rules.rs").open("a", encoding="utf8") as f:
    f.write("\npub(crate) mod p060_features;\n")
worker = src / "worker.rs"
replace(worker, "pub struct Scan {", "pub struct Scan { pub samples:Vec<crate::rules::p060_features::Example>, pub feature_ms:f64,")
replace(worker, "Ok(Scan {", """
    let start=std::time::Instant::now();
    let samples=crate::rules::p060_features::extract(&reply.lines,&masks);
    let feature_ms=crate::ms(start);
    Ok(Scan {samples,feature_ms,""")
main = src / "main.rs"
code = main.read_text(encoding="utf8")
code = code[:code.index("    let expected:")] + code[code.index("    let masks ="):]
code = code[:code.index("    for (folder")] + '    for (folder,n) in [("PrivacyBro-P062",100)] {\n' + code[code.index("        let mut files"):]
main.write_text(code.replace("count, 153", "count, 100").replace('"masks":boxes,',
    '"examples":scan.samples,"feature_ms":scan.feature_ms,"masks":boxes,'), encoding="utf8")
subprocess.run(h.cargo, cwd=h.work, env=h.env, check=True)
