$ErrorActionPreference='Stop'
$env:PATH="$PWD/.tools/mingw64/bin;$env:PATH"
$env:CARGO_MANIFEST_DIR="$PWD/src-tauri"
$d="$PWD/src-tauri/target/holdout/debug/deps"
New-Item -ItemType Directory -Force .checks/p047/rules | Out-Null
Copy-Item src-tauri/src/rules.rs,src-tauri/src/pipe.rs,src-tauri/src/worker.rs .checks/p047/
Copy-Item src-tauri/src/rules/*.rs .checks/p047/rules/
(Get-Content scripts/screen_benchmark.rs -Raw).Replace("PrivacyBro-Scenes/","PrivacyBro-Frontier/") | Set-Content -Encoding ascii .checks/p047/main.rs
rustc +stable-x86_64-pc-windows-gnu --edition 2021 .checks/p047/main.rs -L dependency=$d --extern serde_json="$d/libserde_json-3198776784917248.rlib" --extern serde="$d/libserde-9abb5fce1e28c697.rlib" --extern regex="$d/libregex-bcc22a643a6f1ab2.rlib" -o .checks/p047/scan.exe
exit $LASTEXITCODE
