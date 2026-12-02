import { crc32, inflateSync } from 'node:zlib'
import { describe, expect, it } from 'vitest'
import { encodeOpaquePng } from './pngEncoder'

interface PngChunk {
  type: string
  data: Buffer
  checksum: number
}

function chunksOf(png: Buffer): PngChunk[] {
  const chunks: PngChunk[] = []
  for (let offset = 8; offset < png.length;) {
    const length = png.readUInt32BE(offset)
    const type = png.toString('latin1', offset + 4, offset + 8)
    const data = png.subarray(offset + 8, offset + 8 + length)
    chunks.push({ type, data, checksum: png.readUInt32BE(offset + 8 + length) })
    offset += length + 12
  }
  return chunks
}

describe('encodeOpaquePng', () => {
  const rgba = Uint8Array.from([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 9, 8, 7, 255])
  const png = encodeOpaquePng(rgba, 2, 2)

  it('writes the PNG signature and the expected chunks', () => {
    expect(png.subarray(0, 8)).toEqual(Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))
    expect(chunksOf(png).map((chunk) => chunk.type)).toEqual(['IHDR', 'IDAT', 'IEND'])
  })

  it('describes an 8 bit RGB image of the right size', () => {
    const header = chunksOf(png)[0]?.data
    expect(header?.readUInt32BE(0)).toBe(2)
    expect(header?.readUInt32BE(4)).toBe(2)
    expect([header?.[8], header?.[9]]).toEqual([8, 2])
  })

  it('stores unfiltered rows without the alpha channel', () => {
    const idat = chunksOf(png)[1]?.data ?? Buffer.alloc(0)
    expect([...inflateSync(idat)]).toEqual([0, 255, 0, 0, 0, 255, 0, 0, 0, 0, 255, 9, 8, 7])
  })

  it('signs every chunk with its CRC', () => {
    for (const chunk of chunksOf(png)) {
      expect(chunk.checksum).toBe(crc32(chunk.data, crc32(chunk.type)))
    }
  })
})
