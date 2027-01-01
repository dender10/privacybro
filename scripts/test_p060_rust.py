"""Run P060-only tests using the same Rust benchmark sources as scan_p060.py."""
import shutil
import subprocess

import p052 as h
from scan_p060 import prepare


def run():
    prepare()
    rules=h.work/"src/rules"
    shutil.copy("scripts/test_p060_features.rs",rules/"test_p060_features.rs")
    with (rules/"p060_features.rs").open("a",encoding="utf8",newline="\n") as f:
        f.write('\n#[cfg(test)]\n#[path="test_p060_features.rs"]\nmod tests;\n')
    subprocess.run([h.cargo[0],h.cargo[1],"test","--offline","--release","p060_features::"],
                   cwd=h.work,env=h.env,check=True)

if __name__=="__main__":
    run()
