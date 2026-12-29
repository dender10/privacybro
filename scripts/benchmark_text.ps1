param([switch]$P040, [switch]$P041, [switch]$P043, [switch]$P044, [switch]$P050, [switch]$P051, [switch]$BuildOnly)
# From the prepared Windows checkout. Only the fabricated corpus is read.
$ErrorActionPreference = 'Stop'
$originalPath=$env:PATH
$originalManifest=$env:CARGO_MANIFEST_DIR
try {
    $env:PATH="$PWD/.tools/mingw64/bin;$env:PATH"
    $d="$PWD/src-tauri/target/holdout/debug/deps"
    New-Item -ItemType Directory -Force .checks/p039/rules | Out-Null
    Copy-Item src-tauri/src/rules.rs,src-tauri/src/pipe.rs,src-tauri/src/text_scan.rs .checks/p039/
    $env:CARGO_MANIFEST_DIR="$PWD/src-tauri"
    Copy-Item src-tauri/src/rules/*.rs .checks/p039/rules/
    Copy-Item scripts/text_benchmark.rs .checks/p039/main.rs
    # These artifact IDs belong to the locked GNU development build.
    rustc +stable-x86_64-pc-windows-gnu --edition 2021 .checks/p039/main.rs -L dependency=$d --extern serde_json="$d/libserde_json-3198776784917248.rlib" --extern serde="$d/libserde-9abb5fce1e28c697.rlib" --extern regex="$d/libregex-bcc22a643a6f1ab2.rlib" -o .checks/p039/scan.exe
    if ($LASTEXITCODE -ne 0) {exit $LASTEXITCODE}
    if ($BuildOnly) {exit 0}
    if ($P051) {node scripts/check_p042.mjs --p051 --verify}
    elseif ($P050) { node scripts/check_p041.mjs --p050 --verify }
    elseif ($P044) { node scripts/check_p041.mjs --p044 }
    elseif ($P043) { node scripts/check_p041.mjs --p043 }
    elseif ($P041) { node scripts/check_p041.mjs }
    elseif ($P040) { node scripts/check_text_benchmark.mjs --p040 } else { node scripts/check_text_benchmark.mjs }
    exit $LASTEXITCODE
} finally {
    $env:PATH=$originalPath
    $env:CARGO_MANIFEST_DIR=$originalManifest
}
