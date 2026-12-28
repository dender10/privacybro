// Draw the same shield and two redaction bars as the window header in a Windows icon.
import { mkdirSync, writeFileSync } from 'node:fs'
const n = 64
const file = Buffer.alloc(22 + 40 + n*n*4 + n*n/8)
file.writeUInt16LE(1, 2)
file.writeUInt16LE(1, 4)
file[6] = file[7] = n
file.writeUInt16LE(1, 10)
file.writeUInt16LE(32, 12)
file.writeUInt32LE(file.length-22, 14)
file.writeUInt32LE(22, 18)
file.writeUInt32LE(40, 22)
file.writeUInt32LE(n, 26)
file.writeUInt32LE(n*2, 30)
file.writeUInt16LE(1, 34)
file.writeUInt16LE(32, 36)
for (let y=0; y<n; y++) for (let x=0; x<n; x++) {
  const dx = Math.abs(x-31.5)
  const inside = dx < 26 && y >= 2 + dx*.4 && y < 62 - dx*.56 - dx*dx*.024
  const bar = (y >= 21 && y < 28 && dx < 14) || (y >= 33 && y < 40 && dx < 10)
  if (inside) file.writeUInt32LE(bar ? 0xffffffff : 0xff087c70, 62+4*((n-1-y)*n+x))
}
mkdirSync('src-tauri/icons', {recursive:true})
writeFileSync('src-tauri/icons/icon.ico',file)
