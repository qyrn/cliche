import { describe, expect, it } from 'vitest'
import { cropRgba, shrinkToBgra } from './regionPixels'

function opaqueFrame(width: number, height: number): Uint8Array {
  const pixels = new Uint8Array(width * height * 4)
  for (let index = 0; index < width * height; index++) {
    pixels.set([index, index * 2, index * 3, 255], index * 4)
  }
  return pixels
}

describe('cropRgba', () => {
  it('keeps only the rows and columns of the region', () => {
    const cropped = cropRgba(opaqueFrame(4, 3), 4, { x: 1, y: 1, width: 2, height: 2 })
    expect([...cropped].filter((_value, index) => index % 4 === 0)).toEqual([5, 6, 9, 10])
  })
})

describe('shrinkToBgra', () => {
  it('leaves a small image at its size and swaps red and blue', () => {
    const preview = shrinkToBgra(Uint8Array.from([10, 20, 30, 255]), 1, 1, 360)
    expect(preview).toMatchObject({ width: 1, height: 1 })
    expect([...preview.bgra]).toEqual([30, 20, 10, 255])
  })

  it('averages the pixels it merges', () => {
    const rgba = Uint8Array.from([0, 0, 0, 255, 100, 50, 20, 255])
    const preview = shrinkToBgra(rgba, 2, 1, 1)
    expect(preview).toMatchObject({ width: 1, height: 1 })
    expect([...preview.bgra]).toEqual([10, 25, 50, 255])
  })
})
