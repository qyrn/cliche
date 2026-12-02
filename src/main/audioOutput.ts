import { execFile } from 'node:child_process'

const DEFAULT_MONITOR = '@DEFAULT_MONITOR@'
const DUMP_TIMEOUT_MS = 3_000
const DUMP_MAX_BYTES = 32 * 1024 * 1024
const SAFE_SINK_NAME = /^[\w.:@-]+$/

type Properties = Record<string, unknown>

interface GraphObject {
  id?: number
  type?: string
  info?: { props?: Properties; 'output-node-id'?: number; 'input-node-id'?: number }
  metadata?: { key?: string; value?: unknown }[]
}

interface AudioNode {
  name: string
  mediaClass: string
  linkGroup: string | null
  isDevice: boolean
}

function textProperty(properties: Properties, key: string): string | null {
  const value = properties[key]
  return typeof value === 'string' ? value : null
}

function readNodes(graph: GraphObject[]): Map<number, AudioNode> {
  const nodes = new Map<number, AudioNode>()
  for (const object of graph) {
    const properties = object.info?.props
    if (object.type !== 'PipeWire:Interface:Node' || typeof object.id !== 'number' || !properties) {
      continue
    }
    const name = textProperty(properties, 'node.name')
    const mediaClass = textProperty(properties, 'media.class')
    if (name && mediaClass) {
      nodes.set(object.id, {
        name,
        mediaClass,
        linkGroup: textProperty(properties, 'node.link-group'),
        isDevice: properties['device.id'] !== undefined
      })
    }
  }
  return nodes
}

function readLinks(graph: GraphObject[]): Map<number, number[]> {
  const targets = new Map<number, number[]>()
  for (const object of graph) {
    const from = object.info?.['output-node-id']
    const to = object.info?.['input-node-id']
    if (object.type === 'PipeWire:Interface:Link' && typeof from === 'number' && typeof to === 'number') {
      targets.set(from, [...(targets.get(from) ?? []), to])
    }
  }
  return targets
}

function readDefaultSinkName(graph: GraphObject[]): string | null {
  for (const object of graph) {
    for (const entry of object.metadata ?? []) {
      const value = entry.value
      if (entry.key === 'default.audio.sink' && value && typeof value === 'object' && 'name' in value) {
        return typeof value.name === 'string' ? value.name : null
      }
    }
  }
  return null
}

function nextNodes(id: number, nodes: Map<number, AudioNode>, links: Map<number, number[]>): number[] {
  return (links.get(id) ?? []).flatMap((target) => {
    const node = nodes.get(target)
    if (node?.mediaClass === 'Stream/Input/Audio' && node.linkGroup) {
      return [...nodes]
        .filter(
          ([, other]) => other.linkGroup === node.linkGroup && other.mediaClass === 'Stream/Output/Audio'
        )
        .map(([otherId]) => otherId)
    }
    return node?.mediaClass === 'Audio/Sink' ? [target] : []
  })
}

export function findHeardSinkName(graph: GraphObject[]): string | null {
  const defaultSinkName = readDefaultSinkName(graph)
  const nodes = readNodes(graph)
  const links = readLinks(graph)
  const start = [...nodes].find(
    ([, node]) => node.name === defaultSinkName && node.mediaClass === 'Audio/Sink'
  )
  if (!start) {
    return null
  }
  const visited = new Set<number>()
  const queue = [start[0]]
  for (const id of queue) {
    if (visited.has(id)) {
      continue
    }
    visited.add(id)
    const node = nodes.get(id)
    if (node?.mediaClass === 'Audio/Sink' && node.isDevice) {
      return node.name
    }
    queue.push(...nextNodes(id, nodes, links))
  }
  return start[1].name
}

function dumpAudioGraph(): Promise<GraphObject[]> {
  return new Promise((resolve) => {
    execFile('pw-dump', { timeout: DUMP_TIMEOUT_MS, maxBuffer: DUMP_MAX_BYTES }, (error, output) => {
      try {
        const graph: unknown = error ? [] : JSON.parse(output)
        resolve(Array.isArray(graph) ? (graph as GraphObject[]) : [])
      } catch {
        resolve([])
      }
    })
  })
}

export async function heardAudioMonitor(): Promise<string> {
  const sinkName = findHeardSinkName(await dumpAudioGraph())
  return sinkName && SAFE_SINK_NAME.test(sinkName) ? `${sinkName}.monitor` : DEFAULT_MONITOR
}
