import { describe, expect, it } from 'vitest'
import { borderAround, elapsedLabel, pillPosition } from './indicatorLayout'

const viewport = { width: 1536, height: 960 }
const pill = { width: 200, height: 32 }

describe('borderAround', () => {
  it('draws the frame outside the recorded area', () => {
    expect(borderAround({ x: 100, y: 100, width: 50, height: 40 })).toEqual({
      x: 96,
      y: 96,
      width: 58,
      height: 48
    })
  })
})

describe('pillPosition', () => {
  it('puts the pill under the area, aligned on its right edge', () => {
    expect(pillPosition({ x: 300, y: 100, width: 400, height: 300 }, pill, viewport)).toEqual({
      x: 500,
      y: 410
    })
  })

  it('moves the pill above when the area reaches the bottom', () => {
    expect(pillPosition({ x: 300, y: 500, width: 400, height: 450 }, pill, viewport)).toEqual({
      x: 500,
      y: 458
    })
  })

  it('keeps the pill on screen for a narrow area near the left edge', () => {
    expect(pillPosition({ x: 0, y: 0, width: 50, height: 50 }, pill, viewport)).toEqual({ x: 0, y: 60 })
  })

  it('hides the pill when the area fills the screen, so it never ends up in the video', () => {
    expect(pillPosition({ x: 0, y: 0, ...viewport }, pill, viewport)).toBeNull()
  })
})

describe('elapsedLabel', () => {
  it('counts minutes and seconds, then hours', () => {
    expect([0, 7_400, 65_000, 3_725_000].map(elapsedLabel)).toEqual(['0:00', '0:07', '1:05', '1:02:05'])
  })
})
