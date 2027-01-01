import { invoke } from '@tauri-apps/api/core'
import { decode, paint, type Mask } from './image'
import { writeImage } from './desktop'
import type { ScanResult } from './screenshot'
import { strings, type Key } from './strings'

type Workflow = 'quickReview' | 'automatic' | 'manual'
type Preferences = {mode: Workflow, shortcut: string | null, uk: boolean}
const el = (id: string) => document.getElementById(id)!
const btn = (id: string) => el(id) as HTMLButtonElement

export function installCapture(toast: (key: Key) => void, open: (image: HTMLCanvasElement, accepted: () => void) => Promise<void>) {
  const dialog = el('workflowDialog') as HTMLDialogElement
  const form = el('workflowForm') as HTMLFormElement
  let mode: Workflow = 'quickReview'
  let t = strings.en
  let saving = false
  const update = () => el('workflowLabel').textContent = t[mode === 'manual' ? 'manualWorkflow' : mode]
  const show = () => {
    if (document.querySelector('dialog[open]')) return
    el('workflowError').hidden = true
    form.querySelectorAll<HTMLInputElement>('input').forEach(input => input.checked = input.value === mode)
    dialog.showModal()
    form.querySelector<HTMLInputElement>('input:checked')?.focus()
  }
  btn('captureSettings').onclick = show
  btn('cancelWorkflow').onclick = () => dialog.close()
  dialog.oncancel = e => { if (saving) e.preventDefault() }
  form.onsubmit = async e => {
    e.preventDefault()
    if (saving) return
    const selected = new FormData(form).get('workflow') as Workflow
    if (selected === mode) return dialog.close()
    saving = true
    const controls = form.querySelectorAll<HTMLInputElement | HTMLButtonElement>('input,button')
    controls.forEach(c => c.disabled = true)
    try {
      await invoke('set_workflow', {mode:selected})
      mode = selected
      update()
      dialog.close()
    } catch {
      el('workflowError').hidden = false
    } finally {
      saving = false
      controls.forEach(c => c.disabled = false)
    }
  }
  btn('captureRegion').onclick = () => {
    void invoke('start_capture').catch(() => toast('captureError'))
  }
  window.addEventListener('capture-settings', show)
  window.addEventListener('capture-error', () => toast('captureError'))
  window.addEventListener('edit-capture', async event => {
    const id = (event as CustomEvent<number>).detail
    // The native sender retries notifications while a replacement page loads.
    const bytes = await invoke<ArrayBuffer>('take_capture', {id}).catch(() => null)
    if (!bytes) return
    let accepted = false
    const reply = (ok: boolean) => {
      accepted = ok
      void invoke('accept_capture', {id, accepted}).catch(() => {})
    }
    try {
      if (saving) return
      dialog.close()
      const image = await decode(new Blob([bytes], {type:'image/png'}))
      await open(image, () => reply(true))
    } catch { toast('captureError') }
    finally { if (!accepted) reply(false) }
  })
  return {
    async translate(lang: 'uk' | 'en') {
      t = strings[lang]
      update()
      try {
        const prefs = await invoke<Preferences>('capture_preferences', {uk:lang === 'uk'})
        mode = prefs.mode
        update()
        for (const id of ['shortcutLabel','captureKey']) {
          el(id).textContent = prefs.shortcut ?? ''
          el(id).hidden = !prefs.shortcut
        }
        el('shortcutConflict').hidden = !!prefs.shortcut
        el('captureSettings').hidden = el('captureRegion').hidden = false
      } catch {
        // The editor also runs on platforms without a Windows capture provider.
        el('captureSettings').hidden = el('captureRegion').hidden = true
      }
    }
  }
}

export async function startOverlay() {
  document.body.className = 'captureWindow'
  document.body.innerHTML = `
    <section id="floating" hidden>
      <div class="captureHeading"><b>PrivacyBro</b><span id="captureStatus" role="status"></span>
        <button id="dismiss">×</button></div>
      <button id="thumbnail" disabled><canvas hidden></canvas><span id="progress"></span></button>
      <div id="captureHint"></div>
      <div class="captureActions">
        <button id="editRegion" disabled></button>
        <button id="copyRegion" class="primary" disabled></button>
      </div>
    </section>`
  const floating = el('floating')
  const edit = btn('editRegion')
  const copy = btn('copyRegion')
  const thumb = btn('thumbnail')
  const preview = thumb.querySelector('canvas')!
  const status = el('captureStatus')
  const hint = el('captureHint')
  const progress = el('progress')
  const dismiss = btn('dismiss')
  let phase: 'scan'|'review'|'writing'|'done' = 'scan'
  let data: Uint8Array<ArrayBuffer> | undefined
  let source: HTMLCanvasElement | undefined
  let masks: Mask[] = []
  let canCopy = false
  let prefs: Preferences
  let t = strings.en

  function finish(copied = false) {
    if (phase === 'done') return
    phase = 'done'
    data = undefined
    source = undefined
    masks = []
    preview.width = 0
    void invoke('finish_capture',{copied}).catch(() => window.close())
  }
  const cancelled = () => phase === 'done'
  const cancel = () => { if (phase !== 'writing') finish() }
  dismiss.onclick = cancel
  window.oncontextmenu = e => { e.preventDefault(); cancel() }
  window.onkeydown = e => {
    if (e.key === 'Escape') cancel()
    if (e.ctrlKey && e.key.toLowerCase() === 's') e.preventDefault()
    if (e.key === 'Enter' && document.activeElement === document.body) void confirm()
  }
  window.addEventListener('confirm-capture', () => void confirm())

  function actions(busy: boolean) {
    dismiss.disabled = busy
    edit.disabled = thumb.disabled = busy || !data
    copy.disabled = busy || !canCopy
  }

  async function confirm() {
    if (phase !== 'review' || copy.disabled || !source) return
    phase = 'writing'
    actions(true)
    try {
      await writeImage(source,masks,'copy')
      status.textContent = t.quickCopied
      hint.textContent = ''
      preview.hidden = true
      progress.hidden = false
      progress.textContent = '✓'
      finish(true)
    } catch {
      phase = 'review'
      actions(false)
      hint.textContent = t.error
    }
  }
  copy.onclick = confirm
  async function openEditor() {
    if (!data || cancelled() || phase === 'writing') return
    phase = 'writing'
    actions(true)
    try {
      await invoke('edit_capture',data)
      finish()
    } catch {
      phase = 'review'
      actions(false)
      floating.hidden = false
      if (preview.hidden) {
        status.textContent = t.captureTitle
        progress.hidden = false
        progress.textContent = '!'
      }
      hint.textContent = t.editorRetry
      await invoke('show_preview').catch(() => finish())
    }
  }
  thumb.onclick = edit.onclick = openEditor

  async function reviewRegion() {
    try {
      data = new Uint8Array(await invoke<ArrayBuffer>('capture_region'))
      if (cancelled()) return
      if (prefs.mode === 'manual') return await openEditor()
      floating.hidden = false
      status.textContent = t.scanning
      progress.textContent = '•••'
      await invoke('show_preview')
      if (cancelled()) return
      const [image, result] = await Promise.all([
        decode(new Blob([data], {type:'image/png'})), invoke<ScanResult>('scan',data)
      ])
      if (cancelled()) return
      source = image
      const automatic = prefs.mode === 'automatic'
      const complete = result.ner === 'model' || result.ner === 'idle'
      masks = result.masks.map(m => ({...m,enabled:automatic || m.tier !== 'low'}))
      const covered = masks.filter(m => m.enabled).length
      const visible = masks.length - covered
      preview.width = image.width
      preview.height = image.height
      paint(preview.getContext('2d')!,image,masks)
      progress.hidden = true
      preview.hidden = false
      phase = 'review'
      canCopy = complete && covered > 0
      actions(false)
      status.textContent = covered + ' ' + t.coveredCount
      if (!complete || !covered) {
        copy.disabled = true
        hint.textContent = !complete ? t.reviewOnly : visible ? visible+' '+t.visibleCount+'. '+t.reviewOnly : t.empty
        return
      }
      if (visible) status.textContent += ' · '+visible+' '+t.visibleCount
      hint.textContent = visible ? t.textUnchecked : t.checkCapture
      if (prefs.shortcut) hint.textContent += '  '+prefs.shortcut+' · '+t.shortcutConfirm
      if (automatic) await confirm()
    } catch (error) {
      if (cancelled()) return
      if (error === 'cancelled') return finish()
      phase = 'review'
      floating.hidden = false
      progress.hidden = false
      progress.textContent = '!'
      status.textContent = t.captureTitle
      hint.textContent = error === 'profile' ? t.profileLocked : error === 'large' ? t.large : data ? t.failed : t.captureError
      masks = []
      actions(false)
      await invoke('show_preview').catch(() => finish())
    }
  }

  try {
    prefs = await invoke<Preferences>('capture_preferences')
    t = prefs.uk ? strings.uk : strings.en
    document.documentElement.lang = prefs.uk ? 'uk' : 'en'
    dismiss.title = t.cancel
    edit.textContent = thumb.title = t.openEditor
    copy.textContent = t.quickCopy
    await reviewRegion()
  } catch { finish() }
}
