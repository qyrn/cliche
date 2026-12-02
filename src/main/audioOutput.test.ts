import { describe, expect, it } from 'vitest'
import { findHeardSinkName } from './audioOutput'

function node(id: number, name: string, mediaClass: string, extra: Record<string, unknown> = {}) {
  return {
    id,
    type: 'PipeWire:Interface:Node',
    info: { props: { 'node.name': name, 'media.class': mediaClass, ...extra } }
  }
}

function link(from: number, to: number) {
  return { type: 'PipeWire:Interface:Link', info: { 'output-node-id': from, 'input-node-id': to } }
}

function defaultSink(name: string) {
  return { type: 'PipeWire:Interface:Metadata', metadata: [{ key: 'default.audio.sink', value: { name } }] }
}

describe('findHeardSinkName', () => {
  it('keeps a default sink that is a real device', () => {
    const graph = [
      node(47, 'alsa_output.analog', 'Audio/Sink', { 'device.id': 52 }),
      defaultSink('alsa_output.analog')
    ]
    expect(findHeardSinkName(graph)).toBe('alsa_output.analog')
  })

  it('follows a virtual sink through its filter chain to the headset', () => {
    const graph = [
      node(91, 'sonar_media', 'Audio/Sink'),
      node(159, 'sonar_media_eq_in', 'Stream/Input/Audio', { 'node.link-group': 'chain-1' }),
      node(160, 'sonar_media_eq_out', 'Stream/Output/Audio', { 'node.link-group': 'chain-1' }),
      node(398, 'bluez_output.headset', 'Audio/Sink', { 'device.id': 376 }),
      node(47, 'alsa_output.analog', 'Audio/Sink', { 'device.id': 52 }),
      link(91, 159),
      link(160, 398),
      defaultSink('sonar_media')
    ]
    expect(findHeardSinkName(graph)).toBe('bluez_output.headset')
  })

  it('falls back to the default sink when it leads nowhere', () => {
    const graph = [node(91, 'null_sink', 'Audio/Sink'), defaultSink('null_sink')]
    expect(findHeardSinkName(graph)).toBe('null_sink')
  })

  it('gives up without a default sink', () => {
    expect(findHeardSinkName([node(47, 'alsa_output.analog', 'Audio/Sink', { 'device.id': 52 })])).toBeNull()
  })
})
