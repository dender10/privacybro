import type { Mask } from './image'

export type Mode = 'review' | 'preview' | 'draw'

// The editor owns each checkbox. The scanner only returns its confidence tier.
export type ScanResult = { masks: Omit<Mask, 'enabled'>[], ner: string }

export class ScreenshotSession {
  source: HTMLCanvasElement | null = null
  masks: Mask[] = []
  mode: Mode = 'review'
  status: 'scanning' | 'failed' | 'ready' = 'ready'
  nameMode = ''
  busy = false

  replace(source: HTMLCanvasElement | null) {
    this.source = source
    this.masks = []
    this.status = source ? 'scanning' : 'ready'
    this.nameMode = ''
  }

  applyScan(result: ScanResult) {
    this.nameMode = result.ner
    this.masks = result.masks.map(m => ({...m,enabled:m.tier !== 'low'}))
    this.status = 'ready'
  }

  toggleAll() {
    const enabled = !this.masks.every(m => m.enabled)
    this.masks.forEach(m => m.enabled = enabled)
  }
}
