import { describe, expect, it } from 'vitest'
import { recordingAreaOf } from './recordingArea'

describe('recordingAreaOf', () => {
  it('turns frame pixels into KWin logical coordinates on a scaled screen', () => {
    const screen = { x: 0, y: 0, width: 1536, height: 960 }
    expect(recordingAreaOf({ x: 460, y: 184, width: 1000, height: 785 }, 1920, screen)).toEqual({
      x: 368,
      y: 147,
      width: 800,
      height: 628,
      scale: 1.25
    })
  })

  it('places the area on the screen it was taken from', () => {
    const screen = { x: 1920, y: 120, width: 2560, height: 1440 }
    expect(recordingAreaOf({ x: 10, y: 20, width: 300, height: 200 }, 2560, screen)).toEqual({
      x: 1930,
      y: 140,
      width: 300,
      height: 200,
      scale: 1
    })
  })

  it('refuses an area too thin to film', () => {
    expect(
      recordingAreaOf({ x: 0, y: 0, width: 1, height: 400 }, 1920, { x: 0, y: 0, width: 1920, height: 1080 })
    ).toBeNull()
  })
})
