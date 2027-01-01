import { existsSync } from 'node:fs'
import { resolve, delimiter } from 'node:path'
import { spawnSync } from 'node:child_process'

// Prefer the normal Rust toolchain unless this checkout has the portable compiler.
const bin = resolve('.tools/mingw64/bin')
const args = [process.argv[2], '--manifest-path', 'src-tauri/Cargo.toml', '--locked']
if (existsSync(resolve(bin, 'gcc.exe'))) {
  process.env.PATH = bin + delimiter + process.env.PATH
  args.unshift('+stable-x86_64-pc-windows-gnu')
}
// The WebView2 smoke test owns a Windows event loop. Run it in isolation.
if (process.argv[2] === 'test') {
  process.env.RUST_MIN_STACK ??= '8388608'
  args.push('--', '--test-threads=1')
  if (process.argv.includes('--capture')) args.push('--ignored', '--exact', 'desktop_test::capture_flow::tray_and_overlay')
  if (process.argv.includes('--recovery')) args.push('--ignored', '--exact', 'desktop_test::capture_flow::recover_editor')
  if (process.argv.includes('--memory')) args.push('--ignored', '--exact', 'desktop_test::memory_modes')
}
const result = spawnSync('cargo', args, { stdio: 'inherit' })
if (result.error) console.error(result.error.message)
process.exitCode = result.status ?? 1
