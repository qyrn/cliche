import { messagesFor } from '../../shared/i18n/messages'
import type { IndicatorState } from '../../shared/types'
import { requireElement } from '../requireElement'
import { translatePage } from '../translatePage'
import { borderAround, elapsedLabel, pillPosition } from './indicatorLayout'

const TICK_MS = 250

const frame = requireElement('#frame', HTMLDivElement)
const pill = requireElement('#pill', HTMLParagraphElement)
const elapsed = requireElement('#elapsed', HTMLTimeElement)

let shown: IndicatorState | null = null

function place(element: HTMLElement, x: number, y: number): void {
  element.style.left = `${x}px`
  element.style.top = `${y}px`
}

function layout(): void {
  if (!shown) {
    return
  }
  const border = borderAround(shown.region)
  place(frame, border.x, border.y)
  frame.style.width = `${border.width}px`
  frame.style.height = `${border.height}px`
  frame.hidden = false
  pill.hidden = false
  const viewport = { width: window.innerWidth, height: window.innerHeight }
  const position = pillPosition(
    shown.region,
    { width: pill.offsetWidth, height: pill.offsetHeight },
    viewport
  )
  pill.hidden = position === null
  if (position) {
    place(pill, position.x, position.y)
  }
}

function tick(): void {
  if (shown) {
    elapsed.textContent = elapsedLabel(Date.now() - shown.startedAt)
  }
}

translatePage(messagesFor(navigator.language))
window.indicator.onShow((state) => {
  shown = state
  tick()
  layout()
})
window.addEventListener('resize', layout)
window.setInterval(tick, TICK_MS)
