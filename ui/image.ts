export type Box = { x: number, y: number, right: number, bottom: number }
export type Mask = Box & {
  continuation?: Box
  kind: 'name' | 'email' | 'phone' | 'card' | 'iban' | 'tax' | 'passport' | 'identity' | 'manual'
  value: string
  tier: 'high' | 'medium' | 'low'
  enabled: boolean
}

export function surface(w: number, h: number) {
  const c = document.createElement('canvas')
  c.width = w
  c.height = h
  return c
}

export async function decode(blob: Blob) {
  if (blob.size > 100_000_000) throw 'large'
  if (!['image/jpeg','image/png','image/webp'].includes(blob.type)) throw 'invalid'
  const bitmap = await createImageBitmap(blob)
  try {
    if (bitmap.width*bitmap.height > 24_000_000 || Math.max(bitmap.width,bitmap.height) > 16384) throw 'large'
    const c = surface(bitmap.width,bitmap.height)
    const g = c.getContext('2d')!
    // Composite transparency once so OCR sees the exact same pixels as the user.
    g.fillStyle = 'white'
    g.fillRect(0,0,c.width,c.height)
    g.drawImage(bitmap,0,0)
    return c
  } finally { bitmap.close() }
}

export function boxes(mask: Mask): Box[] {
  return mask.continuation ? [mask, mask.continuation] : [mask]
}

// Draw all opaque masks at native resolution before any display scaling.
export function paint(ctx: CanvasRenderingContext2D, source: HTMLCanvasElement, masks: Mask[]) {
  ctx.drawImage(source, 0, 0)
  ctx.fillStyle = '#111827'
  for (const m of masks) {
    if (!m.enabled) continue
    for (const b of boxes(m))
      ctx.fillRect(b.x, b.y, b.right - b.x, b.bottom - b.y)
  }
}

export async function png(canvas: HTMLCanvasElement) {
  const blob = await new Promise<Blob>((resolve, reject) =>
    canvas.toBlob(b => b ? resolve(b) : reject(), 'image/png'))
  return new Uint8Array(await blob.arrayBuffer())
}

export function redactedPng(source: HTMLCanvasElement, masks: Mask[]) {
  const out = surface(source.width,source.height)
  paint(out.getContext('2d')!,source,masks)
  return png(out)
}

export function sample(uk: boolean) {
  const c = surface(1000, 620)
  const g = c.getContext('2d')!
  const text = (value: string, x: number, y: number, size = 28, bold = false) => {
    g.fillStyle = '#20344b'
    g.font = (bold ? 'bold ' : '') + size + 'px Arial'
    g.fillText(value, x, y)
  }
  g.fillStyle = '#f6f7fa'
  g.fillRect(0, 0, c.width, c.height)
  g.fillStyle = '#fff'
  g.fillRect(48, 44, 904, 532)
  text(uk ? 'Контактні дані' : 'Contact details', 96, 125, 38, true)
  text(uk ? 'ПІБ: Олена Коваленко' : 'Name: Alice Morgan', 96, 176)
  g.fillStyle = '#dce2e8'
  g.fillRect(96, 212, 800, 2)
  g.fillRect(96, 408, 800, 2)
  text(uk ? 'Пошта' : 'Email', 96, 285, 26, true)
  text('ada@example.org', 352, 285)
  text(uk ? 'Телефон' : 'Phone', 96, 358, 26, true)
  text('+1 (202) 555-0147', 352, 358)
  text(uk ? 'Запитання?' : 'Any questions?', 96, 465, 26, true)
  text(uk ? 'Пишіть на ada@example.org' : 'Write to ada@example.org', 96, 508)
  // Deliberate spelling difference for the unchecked repeat demo.
  text(uk ? 'олена ковалинко' : 'alice morgun', 96, 551)
  return c
}
