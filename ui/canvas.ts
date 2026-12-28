import { type Box, type Mask, boxes, paint } from './image'
import type { Mode, ScreenshotSession } from './screenshot'

type Point = {x: number, y: number}

// Keep pointer state and display scale here. The session stores original image pixels.
export function attachCanvas(session: ScreenshotSession, refresh: () => void) {
  const canvas = document.querySelector('canvas')!
  const ctx = canvas.getContext('2d')!
  const stage = document.querySelector<HTMLElement>('#stage')!
  const button = (id: string) => document.querySelector<HTMLButtonElement>('#' + id)!
  let zoom = 1
  let autoFit = true
  let hover: Mask | undefined
  let drag: {anchor: Point, box: Box, target?: Box} | undefined

  function redraw() {
    const {source, mode, masks} = session
    if (!source) return
    if (mode === 'preview') {
      paint(ctx, source, masks)
      return
    }
    ctx.drawImage(source, 0, 0)
    function outline(b: Box, color: string, active: boolean) {
      ctx.fillStyle = color + (active ? '51' : '27')
      ctx.strokeStyle = color
      ctx.lineWidth = (active ? 3 : 1.8) / zoom
      ctx.fillRect(b.x, b.y, b.right-b.x, b.bottom-b.y)
      ctx.strokeRect(b.x, b.y, b.right-b.x, b.bottom-b.y)
      if (active) {
        ctx.fillStyle = color
        for (const x of [b.x,b.right]) for (const y of [b.y,b.bottom])
          ctx.fillRect(x-3/zoom, y-3/zoom, 6/zoom, 6/zoom)
      }
    }
    for (const m of masks) {
      if (!m.enabled) ctx.setLineDash([5/zoom, 4/zoom])
      for (const b of boxes(m))
        if (drag?.target !== b) outline(b, m.enabled ? '#008b75' : '#b7750c', m === hover)
      ctx.setLineDash([])
    }
    if (drag) outline(drag.box, '#6758bf', true)
  }

  function scale(factor?: number) {
    const {source} = session
    if (!source) return
    autoFit = factor === undefined
    const fit = Math.min((stage.clientWidth-58)/source.width, (stage.clientHeight-58)/source.height, 1)
    zoom = Math.min(5, Math.max(fit, factor ?? fit))
    canvas.style.width = source.width * zoom + 'px'
    canvas.style.height = source.height * zoom + 'px'
    button('fit').textContent = Math.round(zoom*100) + '%'
    button('minus').disabled = zoom <= fit
    button('plus').disabled = zoom >= 5
    redraw()
  }

  function setMode(next: Mode) {
    drag = undefined
    hover = undefined
    session.mode = next
    refresh()
  }

  function point(e: PointerEvent): Point {
    const box = canvas.getBoundingClientRect()
    return {
      x: Math.round(Math.max(0, Math.min(1,(e.clientX-box.left)/box.width))*canvas.width),
      y: Math.round(Math.max(0, Math.min(1,(e.clientY-box.top)/box.height))*canvas.height)
    }
  }

  function hit({x,y}: Point) {
    const tolerance = 6 / zoom
    for (const m of [...session.masks].reverse()) {
      for (const b of boxes(m)) {
        const left = Math.abs(x-b.x) <= tolerance
        const top = Math.abs(y-b.y) <= tolerance
        if ((left || Math.abs(x-b.right) <= tolerance) && (top || Math.abs(y-b.bottom) <= tolerance))
          return {m, b, anchor:{x:left ? b.right : b.x, y:top ? b.bottom : b.y}}
        if (x>=b.x && x<=b.right && y>=b.y && y<=b.bottom) return {m,b}
      }
    }
  }

  canvas.onpointerdown = e => {
    if (session.busy || session.mode === 'preview' || e.button !== 0 || drag) return
    const p = point(e)
    const match = session.mode === 'review' ? hit(p) : undefined
    if (match && !match.anchor) {
      match.m.enabled = !match.m.enabled
      refresh()
    } else if (session.mode === 'draw' || match?.anchor) {
      canvas.setPointerCapture(e.pointerId)
      drag = {anchor:match?.anchor ?? p, target:match?.b, box:match?.b ?? {...p, right:p.x, bottom:p.y}}
    }
  }

  function bounds(p: Point, a: Point) {
    return {x:Math.min(a.x,p.x), y:Math.min(a.y,p.y), right:Math.max(a.x,p.x), bottom:Math.max(a.y,p.y)}
  }

  canvas.onpointermove = e => {
    if (drag) drag.box = bounds(point(e),drag.anchor)
    else if (session.mode === 'review') {
      const match = hit(point(e))
      hover = match?.m
      canvas.style.cursor = match?.anchor ? 'crosshair' : match ? 'pointer' : 'default'
    } else return
    redraw()
  }
  canvas.onpointerleave = () => highlight()
  canvas.onpointercancel = () => setMode('review')
  canvas.onpointerup = e => {
    if (!drag) return
    const box = bounds(point(e),drag.anchor)
    if (box.right-box.x >= 2 && box.bottom-box.y >= 2) {
      if (drag.target) Object.assign(drag.target,box)
      else session.masks.push({...box, enabled:true, value:'', tier:'high', kind:'manual'})
    }
    setMode('review')
  }

  function highlight(mask?: Mask) {
    hover = mask
    redraw()
  }

  function reset() {
    canvas.width = session.source?.width ?? 1
    canvas.height = session.source?.height ?? 1
    setMode('review')
    scale()
  }

  function render() {
    canvas.style.cursor = session.mode === 'draw' ? 'crosshair' : 'default'
    redraw()
  }

  button('minus').onclick = () => scale(zoom / 1.25)
  button('plus').onclick = () => scale(zoom * 1.25)
  button('fit').onclick = () => scale()
  new ResizeObserver(() => { if (autoFit) scale() }).observe(stage)

  return { reset, setMode, highlight, render }
}
