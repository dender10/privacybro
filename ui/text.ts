// All offsets are half-open UTF-16 ranges in the original string. The Rust
// boundary converts byte indices once, before selections reach the editor.
export type Span = { start: number, end: number }
export type Match = Span & {
  kind: 'personal' | 'name' | 'email' | 'phone' | 'card' | 'iban' | 'tax' | 'passport' | 'identity'
  tier: 'high' | 'medium' | 'low'
}
export type Redaction = Span & {
  kind: Match['kind'] | 'manual'
  tier: Match['tier']
  enabled: boolean
}

export const textLimit = 100_000
export const validText = (value: string) => value.length <= textLimit && !value.includes('\0')
const newline = /\r\n?|\n/g
const normalize = (value: string) => value.replace(newline,'\n')

// A textarea displays CRLF and CR as LF. Keep the original separators for
// untouched lines, including when a paste is inserted into an existing draft.
export class Draft {
  value = ''
  private endings: string[] = []

  get original() {
    let i = 0
    return this.value.replace(/\n/g, () => this.endings[i++])
  }

  replace(start: number, end: number, inserted: string) {
    const left = this.value.slice(0,start)
    const before = left.match(/\n/g)?.length ?? 0
    const removed = this.value.slice(start,end).match(/\n/g)?.length ?? 0
    this.endings = this.endings.slice(0,before)
      .concat(inserted.match(newline) ?? [],this.endings.slice(before+removed))
    const added = normalize(inserted)
    this.value = left + added + this.value.slice(end)
    return start + added.length
  }

  edit(next: string, cursor: number) {
    let start = 0, oldEnd = this.value.length, newEnd = next.length
    // The cursor distinguishes identical neighbouring lines when deleting
    // one of them. The untouched suffix keeps its own line endings.
    while (oldEnd > 0 && newEnd > cursor && this.value[oldEnd-1] === next[newEnd-1]) {
      oldEnd--
      newEnd--
    }
    while (start < oldEnd && start < newEnd && this.value[start] === next[start]) start++
    this.replace(start,oldEnd,next.slice(start,newEnd))
  }
}

function boundary(text: string, offset: number) {
  return Number.isInteger(offset) && offset >= 0 && offset <= text.length &&
    !(offset > 0 && /[\uDC00-\uDFFF]/.test(text.charAt(offset))) &&
    !(text[offset-1] === '\r' && text[offset] === '\n')
}

export function validSpan(text: string, span: Span) {
  return span.start < span.end && boundary(text,span.start) && boundary(text,span.end)
}

export function selections(text: string, matches: Match[]): Redaction[] {
  return matches.map(m => {
    if (!validSpan(text,m)) throw new Error('Invalid match bounds')
    return {...m,enabled:m.tier !== 'low'}
  })
}

// Merge selected overlaps before replacing anything. Unchecking a nested
// detection must never expose part of a larger manual selection.
export function redact(text: string, items: Redaction[]) {
  const ranges: Span[] = []
  for (const {start,end} of items.filter(m=>m.enabled).sort((a,b)=>a.start-b.start)) {
    if (!validSpan(text,{start,end})) throw new Error('Invalid redaction bounds')
    const last = ranges.at(-1)
    if (last && start < last.end) last.end = Math.max(last.end,end)
    else ranges.push({start,end})
  }
  let output = '', cursor = 0
  for (const {start,end} of ranges) {
    output += text.slice(cursor,start) + '████'
    cursor = end
  }
  return output + text.slice(cursor)
}
