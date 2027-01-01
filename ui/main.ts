import { installProfile } from './profile'
import { installCapture } from './capture'
import { type EngineMode, engineMode, setEngineMode, type Destination, pasteImage, scanImage, writeImage } from './desktop'
import { ArrowRight, Clipboard, Copy, Download, Eye, FileText, FolderOpen, Gauge, Highlighter, Image, Info, Pencil,
  AtSign, Link2, CreditCard, IdCard, Landmark, LockKeyhole, Mail, Minus, Phone, Plus, Scan, SquareDashed, Trash2, UserRound, X,
  createIcons, createElement } from 'lucide'
import { type Key, strings } from './strings'
import { decode, sample } from './image'
import { ScreenshotSession } from './screenshot'
import { attachCanvas } from './canvas'
import { attachTextEditor } from './text-editor'

export function startEditor() {
  createIcons({ icons: { UserRound, ArrowRight, Clipboard, Copy, Download, Eye, FolderOpen, Gauge,
    FileText, Highlighter, Image, Info, LockKeyhole, Minus, Pencil, Plus, Scan, SquareDashed, Trash2, X } })

  const $ = (s: string) => document.querySelector<HTMLElement>(s)!
  const button = (id: string) => document.querySelector<HTMLButtonElement>('#' + id)!
  const file = document.querySelector<HTMLInputElement>('#file')!
  const session = new ScreenshotSession()
  const view = attachCanvas(session, refresh)
  const textEditor = attachTextEditor(toast)
  let textMode = false
  let lang: 'en' | 'uk' = navigator.language.startsWith('uk') ? 'uk' : 'en'
  let t = strings[lang]
  let toastTimer = 0

  installProfile(() => lang, toast)
  const settings = document.querySelector<HTMLDialogElement>('#engineDialog')!
  const modeForm = document.querySelector<HTMLFormElement>('#engineForm')!
  const options = modeForm.querySelectorAll<HTMLInputElement>('input[name=mode]')
  let mode: EngineMode = 'balanced'
  let saving = false

  button('engineSettings').disabled = true
  engineMode().then(current => {
    mode = current
    $('#modeLabel').textContent = t[mode]
    button('engineSettings').disabled = false
  }).catch(() => { button('engineSettings').hidden = true })

  button('engineSettings').onclick = () => {
    $('#modeError').hidden = true
    options.forEach(option => option.checked = option.value === mode)
    settings.showModal()
    modeForm.querySelector<HTMLInputElement>('input:checked')?.focus()
  }
  button('cancelMode').onclick = () => settings.close()
  settings.oncancel = e => { if (saving) e.preventDefault() }
  modeForm.onsubmit = async e => {
    e.preventDefault()
    if (saving) return
    const selected = new FormData(modeForm).get('mode') as EngineMode
    if (selected === mode) return settings.close()
    saving = true
    $('#modeError').hidden = true
    const controls = modeForm.querySelectorAll<HTMLInputElement | HTMLButtonElement>('input,button')
    controls.forEach(c => c.disabled = true)
    try {
      await setEngineMode(selected)
      mode = selected
      $('#modeLabel').textContent = t[mode]
      settings.close()
    } catch {
      $('#modeError').hidden = false
    } finally {
      saving = false
      controls.forEach(c => c.disabled = false)
    }
  }

  function toast(key: Key) {
    clearTimeout(toastTimer)
    $('#toast').textContent = t[key]
    $('#toast').hidden = false
    toastTimer = window.setTimeout(() => $('#toast').hidden = true, 3400)
  }

  function translate(language: 'en' | 'uk') {
    lang = language
    t = strings[lang]
    $('#modeLabel').textContent = t[mode]
    document.documentElement.lang = lang
    document.querySelectorAll<HTMLElement>('[data-t]').forEach(e => e.textContent = t[e.dataset.t as Key])
    document.querySelectorAll<HTMLElement>('[data-title]').forEach(e => {
      e.title = t[e.dataset.title as Key]
      e.setAttribute('aria-label', e.title)
    })
    document.querySelectorAll<HTMLElement>('#languages button').forEach(e => {
      e.setAttribute('aria-pressed', String(e.lang === lang))
      e.onclick = () => translate(e.lang as 'en' | 'uk')
    })
    capture.translate(language)
    textEditor.translate(language)
    refresh()
  }

  function switchEditor(text: boolean) {
    textMode = text
    document.body.classList.remove('over')
    $('#toast').hidden = true
    refresh()
    if (text) textEditor.focus()
  }

  function refresh() {
    const {source, masks, mode, busy, status, nameMode} = session
    $('#textEditor').hidden = !textMode
    button('imageMode').setAttribute('aria-pressed',String(!textMode))
    button('textMode').setAttribute('aria-pressed',String(textMode))
    $('#home').hidden = textMode || !!source
    $('#editor').hidden = textMode || !source
    $('.file-actions').hidden = textMode || !source
    if (textMode) return
    document.querySelectorAll<HTMLButtonElement>('[data-open],[data-paste],#sample,#copy,#export,#clear,#draw,#all')
      .forEach(b => b.disabled = busy)
    const list = $('#list')
    list.replaceChildren()
    if (!source) return
    for (const name of ['review','preview','draw']) {
      button(name).setAttribute('aria-pressed', String(mode === name))
    }
    $('#size').textContent = source.width + ' × ' + source.height + ' px'
    $('#hint').textContent = t[mode === 'draw' ? 'drawHint' : mode === 'preview' ? 'previewHint' : 'reviewHint']
    const selected = masks.filter(m => m.enabled).length
    $('#count').textContent = String(masks.length)
    $('#summary').textContent = status === 'scanning' ? t.scanning : selected + ' / ' + masks.length + ' ' + t.selected
    button('all').hidden = !masks.length
    button('all').textContent = selected === masks.length ? t.none : t.all
    if (status === 'ready' && (nameMode === 'rules' || nameMode === 'partial')) {
      const notice = document.createElement('p')
      notice.textContent = t[nameMode]
      list.append(notice)
    }
    if (status === 'failed' || (!masks.length && status === 'ready')) {
      const message = document.createElement('p')
      message.textContent = status === 'failed' ? t.failed : t.empty
      list.append(message)
    }
    masks.forEach((m, i) => {
      const row = document.createElement('div')
      row.className = 'row ' + m.kind
      const check = document.createElement('input')
      check.type = 'checkbox'
      check.setAttribute('aria-label', t[m.kind] + ' ' + (i+1))
      check.checked = m.enabled
      check.disabled = busy
      check.onchange = () => {
        m.enabled = check.checked
        refresh()
        list.querySelectorAll('input')[i].focus({preventScroll:true})
      }
      row.onclick = e => { if (e.target !== check) check.click() }
      row.onmouseenter = () => view.highlight(m)
      row.onmouseleave = () => view.highlight()
      const icon = document.createElement('span')
      icon.className = 'icon'
      icon.append(createElement({personal:LockKeyhole,name:UserRound,handle:AtSign,credit:UserRound,linkId:Link2,email:Mail,phone:Phone,card:CreditCard,iban:Landmark,tax:IdCard,passport:IdCard,identity:IdCard,manual:SquareDashed}[m.kind]))
      const details = document.createElement('div')
      details.className = 'details'
      const title = document.createElement('strong')
      title.textContent = t[m.kind]
      details.append(title)
      if (m.kind !== 'manual' && m.tier === 'low') {
        const level = document.createElement('small')
        level.textContent = t.low
        details.append(level)
        check.setAttribute('aria-label', t[m.kind] + ' ' + (i+1) + ', ' + t.low)
      }
      const value = document.createElement('div')
      value.className = 'value'
      value.textContent = mode === 'preview' ? (m.enabled ? t.hidden : t.visible)
        : m.value || (m.kind === 'manual' ? (m.right-m.x) + ' × ' + (m.bottom-m.y) + ' px'
          : (lang === 'uk' ? 'Клітинка таблиці' : 'Table cell') + ' · #' + (i+1))
      details.append(value)
      row.append(check,icon,details)
      if (m.kind === 'manual') {
        const remove = document.createElement('button')
        remove.append(createElement(Trash2))
        remove.title = t.delete
        remove.disabled = busy
        remove.onclick = e => { e.stopPropagation(); masks.splice(i,1); view.highlight(); refresh() }
        row.append(remove)
      }
      list.append(row)
    })
    view.render()
  }

  function replaceScreenshot(source: HTMLCanvasElement | null) {
    session.replace(source)
    view.reset()
  }

  async function load(read: () => Promise<HTMLCanvasElement> | HTMLCanvasElement, accepted?: () => void) {
    if (session.busy || (session.source && !confirm(t.replace))) return
    session.busy = true
    refresh()
    try {
      const next = await read()
      replaceScreenshot(next)
      accepted?.()
      try {
        session.applyScan(await scanImage(next))
      } catch (error) {
        if (error === 'profile') toast('profileLocked')
        session.status = 'failed'
      }
    } catch (e) {
      toast(e === 'large' || e === 'clipboard' ? e : 'invalid')
    } finally {
      session.busy = false
      refresh()
    }
  }

  async function output(destination: Destination) {
    const {source,masks} = session
    if (!source || session.busy || (!masks.some(m => m.enabled) && !confirm(t.noMasks))) return
    session.busy = true
    refresh()
    try {
      if (await writeImage(source,masks,destination)) toast(destination === 'copy' ? 'copied' : 'saved')
    } catch (e) {
      toast(e === 'extension' ? 'extension' : 'error')
    } finally {
      session.busy = false
      refresh()
    }
  }

  document.querySelectorAll<HTMLButtonElement>('[data-open]').forEach(b => b.onclick = () => file.click())
  document.querySelectorAll<HTMLButtonElement>('[data-paste]').forEach(b => b.onclick = () => load(pasteImage))
  function openFile(f?: File) {
    if (f) void load(() => decode(f))
  }
  file.onchange = () => { openFile(file.files?.[0]); file.value = '' }
  document.onpaste = e => {
    if (e.target instanceof HTMLTextAreaElement && e.target.closest('#profileDialog')) return
    if (document.querySelector('dialog[open]')) return e.preventDefault()
    const item = e.clipboardData?.files[0]
    const plain = e.clipboardData?.getData('text/plain')
    e.preventDefault()
    if (textMode || (!session.source && !item && plain && textEditor.empty())) {
      if (!textMode) switchEditor(true)
      if (plain) textEditor.paste(plain)
      else toast('textClipboard')
      return
    }
    if (item) openFile(item)
    else void load(pasteImage)
  }
  document.ondragover = e => {
    e.preventDefault()
    if (!document.querySelector('dialog[open]') && !textMode) document.body.classList.add('over')
  }
  document.ondragleave = e => { if (!e.relatedTarget) document.body.classList.remove('over') }
  document.ondrop = e => {
    e.preventDefault()
    document.body.classList.remove('over')
    if (!document.querySelector('dialog[open]') && !textMode) openFile(e.dataTransfer?.files[0])
  }
  document.onkeydown = e => {
    if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 's') return e.preventDefault()
    if (document.querySelector('dialog[open]')) return
    if (textMode) {
      if (e.key === 'Escape') textEditor.escape()
      if (e.ctrlKey && ['o','s'].includes(e.key.toLowerCase())) e.preventDefault()
      return
    }
    if (e.key === 'Escape') view.setMode('review')
    if (e.ctrlKey && e.key.toLowerCase() === 'o') { e.preventDefault(); if (!session.busy) file.click() }
    if (e.ctrlKey && e.key.toLowerCase() === 's') { e.preventDefault(); void output('save') }
  }
  button('imageMode').onclick = () => switchEditor(false)
  button('textMode').onclick = button('openText').onclick = () => switchEditor(true)
  button('sample').onclick = () => load(() => sample(lang === 'uk'))
  button('export').onclick = () => output('save')
  button('copy').onclick = () => output('copy')
  button('clear').onclick = () => {
    if (!confirm(t.replace)) return
    replaceScreenshot(null)
  }
  button('all').onclick = () => {
    session.toggleAll()
    refresh()
  }
  button('preview').onclick = () => view.setMode('preview')
  button('review').onclick = () => view.setMode('review')
  button('draw').onclick = () => view.setMode(session.mode === 'draw' ? 'review' : 'draw')
  const capture = installCapture(toast, async (source, accepted) => {
    if (session.busy) return toast('captureBusy')
    if (settings.open && !saving) settings.close()
    switchEditor(false)
    await load(() => source, accepted)
  })
  translate(lang)
}
