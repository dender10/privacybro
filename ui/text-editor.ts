import { ArrowRight, Pencil, Trash2, createElement } from 'lucide'
import { copyText, pasteText, scanText } from './desktop'
import { strings, type Key } from './strings'
import { Draft, redact, selections, textLimit, validSpan, validText, type Redaction, type Span } from './text'

type Step = 'edit' | 'review' | 'preview'

const sample = {
  en: 'Name: Alice Morgan\nEmail: ada@example.org\nPhone: +1 (202) 555-0147\nOrder ID: 012345678\n\nPlease reply to ada@example.org.',
  uk: 'Ім’я: Олена Коваленко\nПошта: ada@example.org\nТелефон: +380 67 123 4567\nНомер замовлення: 012345678\n\nВідповідь на ada@example.org.'
}

export function attachTextEditor(toast: (key: Key) => void) {
  const element = (id: string) => document.getElementById(id)!
  const button = (id: string) => element(id) as HTMLButtonElement
  const input = element('draft') as HTMLTextAreaElement
  const passage = element('passage')
  const list = element('textList')
  const mark = button('textMark')
  const draft = new Draft()
  let language: keyof typeof strings = 'en'
  let t = strings[language]
  let step: Step = 'edit'
  let items: Redaction[] = []
  let adjusting: Redaction | undefined
  let scanned = false, failed = false, edited = false
  let scanning = false, busy = false
  let revision = 0

  // Use a single text node so DOM selection, CSS highlights and Rust ranges
  // share one coordinate system. Never parse pasted content as markup.
  function rangeFor(span: Span) {
    const range = new Range()
    range.setStart(passage.firstChild!,span.start)
    range.setEnd(passage.firstChild!,span.end)
    return range
  }

  function selection(): Span | undefined {
    const selected = document.getSelection()
    if (step !== 'review' || !selected?.rangeCount || selected.isCollapsed) return
    const range = selected.getRangeAt(0)
    if (range.startContainer !== passage.firstChild || range.endContainer !== passage.firstChild) return
    const span = {start:range.startOffset,end:range.endOffset}
    if (validSpan(passage.textContent!,span)) return span
  }

  function highlight() {
    if (!CSS.highlights) return
    CSS.highlights.delete('hidden-text')
    CSS.highlights.delete('visible-text')
    if (step !== 'review') return
    const hidden = new Highlight(), visible = new Highlight()
    hidden.priority = 1
    for (const item of items) (item.enabled ? hidden : visible).add(rangeFor(item))
    CSS.highlights.set('hidden-text',hidden)
    CSS.highlights.set('visible-text',visible)
  }

  function locate(item: Redaction) {
    const range = rangeFor(item)
    passage.focus({preventScroll:true})
    const selected = document.getSelection()!
    selected.removeAllRanges()
    selected.addRange(range)
    passage.scrollTop += range.getBoundingClientRect().top - passage.getBoundingClientRect().top - 48
  }

  function action(icon: typeof Pencil, title: string, click: () => void) {
    const b = document.createElement('button')
    b.title = title
    b.setAttribute('aria-label',title)
    b.append(createElement(icon))
    b.onclick = click
    return b
  }

  function renderList() {
    const editing = step === 'edit'
    const reviewing = step === 'review'
    const count = items.filter(m=>m.enabled).length
    element('textCount').hidden = editing
    element('textCount').textContent = String(items.length)
    element('textSummary').textContent = editing
      ? scanning ? t.scanning : scanned ? t.textReviewReady : t.textReady
      : count + ' / ' + items.length + ' ' + t.selected
    const all = button('textAll')
    all.hidden = !reviewing || !items.length
    all.disabled = !!adjusting
    all.textContent = count === items.length ? t.none : t.all
    list.replaceChildren()
    if (editing || failed || !items.length) {
      const p = document.createElement('p')
      p.textContent = editing ? t.textStart : failed ? t.textFailed : t.textEmpty
      list.append(p)
      if (editing && !input.value) {
        const example = action(ArrowRight,t.textSample,()=>insert(sample[language]))
        example.className = 'link'
        example.id = 'textSample'
        example.prepend(t.textSample)
        list.append(example)
      }
      if (editing) return
    }
    const source = reviewing ? passage.textContent! : ''
    items.forEach((item,i) => {
      const row = document.createElement('div')
      row.className = 'row ' + item.kind
      row.classList.toggle('adjusting',item === adjusting)
      const title = item.kind === 'manual' ? t.textManual : t[item.kind]
      const details = document.createElement('div')
      details.className = 'details'
      const strong = document.createElement('strong')
      strong.textContent = title
      details.append(strong)
      if (item.tier === 'low') {
        const low = document.createElement('small')
        low.textContent = t.low
        details.append(low)
      }
      const value = document.createElement('div')
      value.className = 'value'
      value.textContent = reviewing ? source.slice(item.start,item.end) : item.enabled ? t.hidden : t.notSelected
      details.append(value)
      const check = document.createElement('input')
      check.type = 'checkbox'
      check.checked = item.enabled
      check.disabled = !reviewing || !!adjusting
      check.setAttribute('aria-label',title+' '+(i+1)+(item.tier === 'low' ? ', '+t.low : ''))
      check.onchange = () => {
        item.enabled = check.checked
        render()
        list.querySelectorAll('input')[i].focus({preventScroll:true})
      }
      row.append(check,details)
      if (reviewing && !adjusting) {
        details.onclick = () => locate(item)
        row.append(action(Pencil,t.adjust,()=>{
          adjusting = item
          render()
          locate(item)
        }))
        if (item.kind === 'manual') row.append(action(Trash2,t.delete,()=>{
          items.splice(i,1)
          render()
        }))
      }
      list.append(row)
    })
  }

  function render() {
    const editing = step === 'edit'
    const reviewing = step === 'review'
    const source = draft.original
    const valid = validText(source)
    input.hidden = !editing
    input.readOnly = busy
    input.placeholder = t.placeholder
    passage.hidden = editing
    const content = editing ? '' : reviewing ? source : redact(source,items)
    if (passage.textContent !== content) passage.textContent = content
    highlight()
    element('textLabel').textContent = step === 'preview' ? t.redacted : t.original
    element('textSize').textContent = source.length.toLocaleString(language) + ' / ' + textLimit.toLocaleString(language)
    element('textSize').hidden = !editing
    element('textHint').textContent = !valid ? t.textLimit : editing ? (edited ? t.textEdited : t.textDraft)
      : reviewing ? (adjusting ? t.textAdjust : t.textSelect) : t.textResult
    const selected = items.some(m=>m.enabled)
    const unchecked = items.some(item=>item.tier === 'low' && !item.enabled)
    element('textNotice').textContent = editing ? t.textLocal
      : !reviewing && !selected ? t.textNone
      : unchecked ? t.textUnchecked
      : reviewing ? t.textWarning : t.textCheck
    for (const [id,active] of [['textEdit',editing],['textReview',reviewing],['textPreview',step==='preview']] as const) {
      button(id).setAttribute('aria-pressed',String(active))
      button(id).disabled = busy || (id !== 'textEdit' && (!scanned || scanning)) || !!adjusting
    }
    button('textClear').disabled = busy || !source
    button('textPaste').hidden = !editing
    button('textPaste').disabled = busy || scanning
    button('textScan').hidden = !editing
    button('textScan').disabled = busy || scanning || !source.trim() || !valid
    button('textScan').querySelector('span')!.textContent = scanned && !failed ? t.review : t.findText
    mark.hidden = !reviewing
    mark.disabled = !selection()
    mark.querySelector('span')!.textContent = adjusting ? t.update : t.addSelection
    button('textCancel').hidden = !adjusting
    button('showRedacted').hidden = !reviewing
    button('showRedacted').disabled = !!adjusting
    button('copyText').hidden = step !== 'preview'
    button('copyText').disabled = busy || !selected
    renderList()
  }

  function changeStep(next: Step) {
    if (busy || (next !== 'edit' && !scanned)) return
    adjusting = undefined
    step = next
    render()
    passage.scrollTop = list.scrollTop = 0
    if (next === 'edit') input.focus()
  }

  function invalidate() {
    revision++
    edited = !!draft.value && (edited || scanned || scanning)
    scanned = scanning = failed = false
    items = []
    adjusting = undefined
    step = 'edit'
    render()
  }

  function insert(text: string) {
    if (busy || !text || step !== 'edit') return
    const {selectionStart:start, selectionEnd:end} = input
    if (!validText(text) || draft.value.length - (end-start) + text.length > textLimit) {
      toast('textLimit')
      return
    }
    const cursor = draft.replace(start,end,text)
    input.value = draft.value
    input.setSelectionRange(cursor,cursor)
    invalidate()
    input.focus()
  }

  input.oninput = () => {
    draft.edit(input.value,input.selectionEnd)
    invalidate()
  }
  button('textClear').onclick = () => {
    if (!confirm(t.discardText)) return
    draft.replace(0,draft.value.length,'')
    input.value = ''
    invalidate()
    input.focus()
  }
  button('textPaste').onclick = async () => {
    busy = true
    render()
    try {
      const text = await pasteText()
      busy = false
      if (!text) toast('textClipboard')
      else insert(text)
    } catch (error) {
      toast(error === 'text_limit' ? 'textLimit' : 'textClipboard')
    } finally {
      busy = false
      render()
    }
  }
  button('textScan').onclick = async () => {
    if (scanned && !failed) return changeStep('review')
    const atStart = revision
    const text = draft.original
    scanning = true
    render()
    try {
      const matches = await scanText(text)
      if (atStart !== revision) return
      items = selections(text,matches)
      failed = false
    } catch (error) {
      if (error === 'profile') toast('profileLocked')
      if (atStart !== revision) return
      items = []
      failed = true
    }
    scanning = false
    scanned = true
    edited = false
    changeStep('review')
  }
  button('textAll').onclick = () => {
    const enabled = !items.every(m=>m.enabled)
    items.forEach(m=>m.enabled = enabled)
    render()
  }
  document.addEventListener('selectionchange',()=>{ mark.disabled = !selection() })
  passage.oncopy = e => {
    // Highlights in Review still contain the literal original.
    if (step === 'review') {
      e.preventDefault()
      toast('reviewCopy')
    }
  }
  passage.onkeydown = e => {
    if (e.ctrlKey && e.key.toLowerCase() === 'a') {
      e.preventDefault()
      const range = rangeFor({start:0,end:passage.textContent!.length})
      const selected = document.getSelection()!
      selected.removeAllRanges()
      selected.addRange(range)
    }
  }
  mark.onmousedown = e => e.preventDefault()
  mark.onclick = () => {
    const span = selection()
    if (!span) return
    const item: Redaction = {...span,kind:'manual',tier:'high',enabled:true}
    if (adjusting) items.splice(items.indexOf(adjusting),1,item)
    else items.push(item)
    adjusting = undefined
    items.sort((a,b)=>a.start-b.start)
    document.getSelection()?.removeAllRanges()
    render()
    list.children[items.indexOf(item) + Number(failed)]?.scrollIntoView({block:'nearest'})
  }
  button('textCancel').onclick = () => changeStep('review')
  button('textEdit').onclick = () => changeStep('edit')
  button('textReview').onclick = () => changeStep('review')
  button('showRedacted').onclick = button('textPreview').onclick = () => changeStep('preview')
  button('copyText').onclick = async () => {
    if (step !== 'preview' || busy || !items.some(m=>m.enabled)) return
    busy = true
    render()
    try {
      await copyText(passage.textContent!)
      toast('textCopied')
    } catch {
      toast('error')
    } finally {
      busy = false
      render()
    }
  }
  return {
    translate(lang: keyof typeof strings) { language = lang; t = strings[language]; render() },
    focus() { if (step === 'edit') input.focus() },
    empty() { return !draft.value },
    paste(text: string) {
      if (step === 'edit') insert(text)
      else toast('editToPaste')
    },
    escape() { if (step === 'preview' || adjusting) changeStep('review') }
  }
}
