import { invoke } from '@tauri-apps/api/core'
import { type Mask, decode, png, redactedPng } from './image'
import type { ScanResult } from './screenshot'
import type { Match } from './text'

export type EngineMode = 'performance' | 'balanced' | 'memorySaver'
export const engineMode = () => invoke<EngineMode>('engine_mode')
export const setEngineMode = (mode: EngineMode) => invoke<void>('set_engine_mode', {mode})

export const pasteText = () => invoke<string>('paste_text')
export const scanText = (text: string) => invoke<Match[]>('scan_text',{text})
export const copyText = (text: string) => invoke<void>('copy_text',{text})

export async function scanImage(source: HTMLCanvasElement) {
  return invoke<ScanResult>('scan', await png(source))
}

export async function pasteImage() {
  const data = await invoke<ArrayBuffer>('paste_image')
  return decode(new Blob([data], {type:'image/png'}))
}

export type Destination = 'save' | 'copy'

export async function writeImage(source: HTMLCanvasElement, masks: Mask[], destination: Destination) {
  const data = await redactedPng(source,masks)
  if (destination === 'save') return invoke<boolean>('save_png',data)
  await invoke('copy_image',data)
  return true
}
