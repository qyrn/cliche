import { crc32, deflateSync } from 'node:zlib'

const PNG_SIGNATURE = Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])
const BIT_DEPTH = 8
const COLOR_TYPE_RGB = 2
const FILTER_NONE = 0
const COMPRESSION_LEVEL = 6

function chunk(type: string, data: Buffer): Buffer {
  const header = Buffer.alloc(8)
  header.writeUInt32BE(data.length, 0)
  header.write(type, 4, 'latin1')
  const checksum = Buffer.alloc(4)
  checksum.writeUInt32BE(crc32(data, crc32(header.subarray(4))) >>> 0, 0)
  return Buffer.concat([header, data, checksum])
}

function filteredRgbRows(rgba: Uint8Array, width: number, height: number): Buffer {
  const rowLength = width * 3 + 1
  const rows = Buffer.alloc(rowLength * height)
  for (let row = 0; row < height; row++) {
    let target = row * rowLength
    rows[target++] = FILTER_NONE
    const rowEnd = (row + 1) * width * 4
    for (let source = row * width * 4; source < rowEnd; source += 4) {
      rows[target++] = rgba[source] ?? 0
      rows[target++] = rgba[source + 1] ?? 0
      rows[target++] = rgba[source + 2] ?? 0
    }
  }
  return rows
}

export function encodeOpaquePng(rgba: Uint8Array, width: number, height: number): Buffer {
  const header = Buffer.alloc(13)
  header.writeUInt32BE(width, 0)
  header.writeUInt32BE(height, 4)
  header[8] = BIT_DEPTH
  header[9] = COLOR_TYPE_RGB
  return Buffer.concat([
    PNG_SIGNATURE,
    chunk('IHDR', header),
    chunk('IDAT', deflateSync(filteredRgbRows(rgba, width, height), { level: COMPRESSION_LEVEL })),
    chunk('IEND', Buffer.alloc(0))
  ])
}
