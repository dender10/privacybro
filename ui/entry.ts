import { startEditor } from './main'
import { startOverlay } from './capture'

// The disposable capture window has no editor document or clipboard listeners.
if ((window as Window & { __privacyCapture?: boolean }).__privacyCapture) {
  void startOverlay()
} else {
  startEditor()
}
