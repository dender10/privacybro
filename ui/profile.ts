import { invoke } from '@tauri-apps/api/core'
import { type Key, strings } from './strings'

const fields = ['names', 'phones', 'addresses', 'usernames', 'custom'] as const
type Field = typeof fields[number]
type Profile = Record<Field, string[]> & {generalNames: boolean}

export function installProfile(language: () => keyof typeof strings, toast: (key: Key) => void) {
  const dialog = document.querySelector<HTMLDialogElement>('#profileDialog')!
  const form = document.querySelector<HTMLFormElement>('#profileForm')!
  const input = (key: Field) => form.elements.namedItem(key) as HTMLTextAreaElement
  const general = form.elements.namedItem('generalNames') as HTMLInputElement
  const error = document.querySelector('#profileError')!
  const button = (id: string) => document.querySelector<HTMLButtonElement>('#' + id)!
  let saving = false
  let unreadable = false
  let revision = 0

  function controls(busy: boolean) {
    for (const key of fields) input(key).disabled = busy || unreadable
    general.disabled = button('saveProfile').disabled = busy || unreadable
    button('deleteProfile').disabled = busy
    button('cancelProfile').disabled = saving
  }

  function showError(key: Key) {
    error.textContent = strings[language()][key]
    error.removeAttribute('hidden')
    error.scrollIntoView({block:'nearest'})
  }

  // Only request the decrypted values while the user edits them.
  button('profileSettings').onclick = async () => {
    const request = ++revision
    unreadable = false
    error.setAttribute('hidden','')
    controls(true)
    dialog.showModal()
    try {
      const current = await invoke<Profile>('get_profile')
      if (!dialog.open || request !== revision) return
      for (const key of fields) input(key).value = current[key].join('\n')
      general.checked = current.generalNames
      controls(false)
      input('names').focus()
    } catch {
      if (!dialog.open || request !== revision) return
      unreadable = true
      controls(false)
      showError('profileLocked')
    }
  }
  dialog.onclose = () => {
    ++revision
    form.reset()
  }
  dialog.oncancel = e => { if (saving) e.preventDefault() }
  button('cancelProfile').onclick = () => dialog.close()

  async function change(remove: boolean) {
    if (saving || (!remove && unreadable)) return
    if (remove && !confirm(strings[language()].profileConfirm)) return
    const profile = {generalNames: general.checked} as Profile
    for (const key of fields) {
      profile[key] = [...new Set(input(key).value.split('\n').map(v => v.trim()).filter(Boolean))]
    }
    saving = true
    controls(true)
    try {
      if (remove) await invoke('delete_profile')
      else await invoke('save_profile', {profile})
      dialog.close()
      toast(remove ? 'profileDeleted' : 'profileSaved')
    } catch (reason) {
      showError(reason === 'profile_changed' ? 'profileChanged'
        : reason === 'profile_busy' ? 'profileBusy'
        : reason === 'invalid_phone' ? 'profilePhoneError'
        : reason === 'invalid_profile' ? 'profileInvalid' : 'modeErrorProfile')
    } finally {
      saving = false
      controls(false)
    }
  }
  form.onsubmit = e => { e.preventDefault(); void change(false) }
  button('deleteProfile').onclick = () => change(true)
}
