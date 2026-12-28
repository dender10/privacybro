import { createHash } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { execFileSync } from 'node:child_process'

const run = (file, args) => execFileSync(file, args, { stdio: 'inherit' })
const uv = existsSync('.tools/bin/uv.exe') ? '.tools/bin/uv.exe' : 'uv'
if (!existsSync('.venv/Scripts/python.exe')) run(uv, ['venv', '--python', '3.12', '.venv'])
run(uv, ['pip', 'install', '--python', '.venv/Scripts/python.exe', '--only-binary', ':all:', '-r', 'worker/requirements.txt'])
const commit = '87416418657359cb625c412a48b6e1d6d41c29bd'
const hashes = {
  eng: '7d4322bd2a7749724879683fc3912cb542f19906c83bcc1a52132556427170b2',
  ukr: 'd59e53e2bded32f4445f124b4b00240fcac7e8044c003ab822ccb94f0b3db59b'
}
const digest = data => createHash('sha256').update(data).digest('hex')
mkdirSync('worker/tessdata', { recursive: true })
for (const [lang, sha] of Object.entries(hashes)) {
  const file = 'worker/tessdata/' + lang + '.traineddata'
  if (existsSync(file) && digest(readFileSync(file)) === sha) continue
  const res = await fetch('https://raw.githubusercontent.com/tesseract-ocr/tessdata_fast/' + commit + '/' + lang + '.traineddata')
  if (!res.ok) throw new Error('Cannot download ' + lang)
  const data = Buffer.from(await res.arrayBuffer())
  if (digest(data) !== sha) throw new Error('Unexpected model checksum for ' + lang)
  writeFileSync(file, data)
}
// Download only at setup time. Runtime inference opens local files directly.
const revision = 'c2a4dbf593c57f47004c5bc2d3770d311aee9c43'
const model = 'https://huggingface.co/Xenova/distilbert-base-multilingual-cased-ner-hrl/resolve/' + revision
const files = {
  'config.json': '38847be4dc6699b1218a749ed69f888c2ccc7b4deba98e3c4a1cac8cb34d54c8',
  'tokenizer.json': 'bf1b59b7b11c95f194f51708d918eea378e09d05f84c0e1656dc5180e8117088',
  'onnx/model_quantized.onnx': '24a0b98f4dd4cd92842f5a541272f86f760225a64a29928eddef14bdb2edb986'
}
mkdirSync('worker/ner', { recursive: true })
for (const [name, sha] of Object.entries(files)) {
  const file = 'worker/ner/' + name.split('/').pop()
  if (existsSync(file) && digest(readFileSync(file)) === sha) continue
  const res = await fetch(model + '/' + name)
  if (!res.ok) throw new Error('Cannot download ' + name)
  const data = Buffer.from(await res.arrayBuffer())
  if (digest(data) !== sha) throw new Error('Unexpected model checksum for ' + name)
  writeFileSync(file, data)
}
run('.venv/Scripts/python.exe', ['-I', '-B', 'worker/ocr.py', '--check'])
