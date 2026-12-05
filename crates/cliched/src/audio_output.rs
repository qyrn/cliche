use std::collections::{HashMap, HashSet, VecDeque};
use std::time::Duration;

use serde_json::Value;
use tokio::process::Command;

const DEFAULT_MONITOR: &str = "@DEFAULT_MONITOR@";
const DUMP_TIMEOUT: Duration = Duration::from_secs(3);

struct AudioNode {
    name: String,
    media_class: String,
    link_group: Option<String>,
    is_device: bool,
}

fn text_of<'a>(properties: &'a Value, key: &str) -> Option<&'a str> {
    properties.get(key)?.as_str()
}

fn read_nodes(graph: &[Value]) -> HashMap<u64, AudioNode> {
    graph
        .iter()
        .filter(|object| object["type"] == "PipeWire:Interface:Node")
        .filter_map(|object| {
            let id = object["id"].as_u64()?;
            let properties = object.get("info")?.get("props")?;
            Some((
                id,
                AudioNode {
                    name: text_of(properties, "node.name")?.to_owned(),
                    media_class: text_of(properties, "media.class")?.to_owned(),
                    link_group: text_of(properties, "node.link-group").map(str::to_owned),
                    is_device: properties.get("device.id").is_some(),
                },
            ))
        })
        .collect()
}

fn read_links(graph: &[Value]) -> HashMap<u64, Vec<u64>> {
    let mut targets: HashMap<u64, Vec<u64>> = HashMap::new();
    for object in graph
        .iter()
        .filter(|object| object["type"] == "PipeWire:Interface:Link")
    {
        let info = &object["info"];
        if let (Some(from), Some(to)) = (
            info["output-node-id"].as_u64(),
            info["input-node-id"].as_u64(),
        ) {
            targets.entry(from).or_default().push(to);
        }
    }
    targets
}

fn read_default_sink_name(graph: &[Value]) -> Option<&str> {
    graph
        .iter()
        .filter_map(|object| object["metadata"].as_array())
        .flatten()
        .find(|entry| entry["key"] == "default.audio.sink")
        .and_then(|entry| entry["value"]["name"].as_str())
}

fn next_nodes(
    id: u64,
    nodes: &HashMap<u64, AudioNode>,
    links: &HashMap<u64, Vec<u64>>,
) -> Vec<u64> {
    let Some(targets) = links.get(&id) else {
        return Vec::new();
    };
    targets
        .iter()
        .flat_map(|target| {
            let Some(node) = nodes.get(target) else {
                return Vec::new();
            };
            match (&node.link_group, node.media_class.as_str()) {
                (Some(group), "Stream/Input/Audio") => nodes
                    .iter()
                    .filter(|(_, other)| {
                        other.link_group.as_ref() == Some(group)
                            && other.media_class == "Stream/Output/Audio"
                    })
                    .map(|(other_id, _)| *other_id)
                    .collect(),
                (_, "Audio/Sink") => vec![*target],
                _ => Vec::new(),
            }
        })
        .collect()
}

pub fn find_heard_sink_name(graph: &[Value]) -> Option<String> {
    let default_name = read_default_sink_name(graph)?;
    let nodes = read_nodes(graph);
    let links = read_links(graph);
    let (start, start_node) = nodes
        .iter()
        .find(|(_, node)| node.name == default_name && node.media_class == "Audio/Sink")?;
    let mut visited = HashSet::new();
    let mut queue = VecDeque::from([*start]);
    while let Some(id) = queue.pop_front() {
        if !visited.insert(id) {
            continue;
        }
        if let Some(node) = nodes
            .get(&id)
            .filter(|node| node.media_class == "Audio/Sink" && node.is_device)
        {
            return Some(node.name.clone());
        }
        queue.extend(next_nodes(id, &nodes, &links));
    }
    Some(start_node.name.clone())
}

fn is_safe_sink_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || "_.:@-".contains(character))
}

async fn dump_audio_graph() -> Vec<Value> {
    let output = tokio::time::timeout(
        DUMP_TIMEOUT,
        Command::new("pw-dump").kill_on_drop(true).output(),
    )
    .await;
    match output {
        Ok(Ok(output)) if output.status.success() => {
            serde_json::from_slice(&output.stdout).unwrap_or_default()
        }
        _ => Vec::new(),
    }
}

pub async fn heard_audio_monitor() -> String {
    match find_heard_sink_name(&dump_audio_graph().await) {
        Some(name) if is_safe_sink_name(&name) => format!("{name}.monitor"),
        _ => DEFAULT_MONITOR.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn node(id: u64, name: &str, media_class: &str, extra: Value) -> Value {
        let mut props = json!({ "node.name": name, "media.class": media_class });
        if let (Some(props), Some(extra)) = (props.as_object_mut(), extra.as_object()) {
            props.extend(extra.clone());
        }
        json!({ "id": id, "type": "PipeWire:Interface:Node", "info": { "props": props } })
    }

    fn link(from: u64, to: u64) -> Value {
        json!({ "type": "PipeWire:Interface:Link", "info": { "output-node-id": from, "input-node-id": to } })
    }

    fn default_sink(name: &str) -> Value {
        json!({ "type": "PipeWire:Interface:Metadata", "metadata": [{ "key": "default.audio.sink", "value": { "name": name } }] })
    }

    #[test]
    fn keeps_a_default_sink_that_is_a_real_device() {
        let graph = [
            node(
                47,
                "alsa_output.analog",
                "Audio/Sink",
                json!({ "device.id": 52 }),
            ),
            default_sink("alsa_output.analog"),
        ];
        assert_eq!(
            find_heard_sink_name(&graph).as_deref(),
            Some("alsa_output.analog")
        );
    }

    #[test]
    fn follows_a_virtual_sink_through_its_filter_chain_to_the_headset() {
        let graph = [
            node(91, "sonar_media", "Audio/Sink", json!({})),
            node(
                159,
                "sonar_media_eq_in",
                "Stream/Input/Audio",
                json!({ "node.link-group": "chain-1" }),
            ),
            node(
                160,
                "sonar_media_eq_out",
                "Stream/Output/Audio",
                json!({ "node.link-group": "chain-1" }),
            ),
            node(
                398,
                "bluez_output.headset",
                "Audio/Sink",
                json!({ "device.id": 376 }),
            ),
            node(
                47,
                "alsa_output.analog",
                "Audio/Sink",
                json!({ "device.id": 52 }),
            ),
            link(91, 159),
            link(160, 398),
            default_sink("sonar_media"),
        ];
        assert_eq!(
            find_heard_sink_name(&graph).as_deref(),
            Some("bluez_output.headset")
        );
    }

    #[test]
    fn falls_back_to_the_default_sink_when_it_leads_nowhere() {
        let graph = [
            node(91, "null_sink", "Audio/Sink", json!({})),
            default_sink("null_sink"),
        ];
        assert_eq!(find_heard_sink_name(&graph).as_deref(), Some("null_sink"));
    }

    #[test]
    fn gives_up_without_a_default_sink() {
        let graph = [node(
            47,
            "alsa_output.analog",
            "Audio/Sink",
            json!({ "device.id": 52 }),
        )];
        assert_eq!(find_heard_sink_name(&graph), None);
    }

    #[test]
    fn refuses_sink_names_that_could_break_the_pipeline() {
        assert!(is_safe_sink_name("bluez_output.12:34-a2dp"));
        assert!(!is_safe_sink_name("sink ! fakesink"));
    }
}
