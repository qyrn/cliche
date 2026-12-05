use serde::Deserialize;

use crate::geometry::Region;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
pub struct LogicalRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Deserialize)]
pub struct WindowLayout {
    pub screen: LogicalRect,
    #[serde(default)]
    pub windows: Vec<LogicalRect>,
}

impl LogicalRect {
    fn is_usable(&self) -> bool {
        [self.x, self.y, self.width, self.height]
            .iter()
            .all(|value| value.is_finite())
            && self.width > 0.0
            && self.height > 0.0
    }
}

pub fn parse_window_layout(json: &str) -> Option<WindowLayout> {
    let layout: WindowLayout = serde_json::from_str(json).ok()?;
    layout.screen.is_usable().then_some(layout)
}

fn clipped_to_frame(
    window: &LogicalRect,
    screen: &LogicalRect,
    scale: f64,
    frame_width: i32,
    frame_height: i32,
) -> Region {
    let left = (((window.x - screen.x) * scale).round() as i32).max(0);
    let top = (((window.y - screen.y) * scale).round() as i32).max(0);
    let right = (((window.x + window.width - screen.x) * scale).round() as i32).min(frame_width);
    let bottom = (((window.y + window.height - screen.y) * scale).round() as i32).min(frame_height);
    Region {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}

pub fn window_regions(layout: &WindowLayout, frame_width: i32, frame_height: i32) -> Vec<Region> {
    let scale = f64::from(frame_width) / layout.screen.width;
    layout
        .windows
        .iter()
        .rev()
        .filter(|window| window.is_usable())
        .map(|window| clipped_to_frame(window, &layout.screen, scale, frame_width, frame_height))
        .filter(|region| region.width > 0 && region.height > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_logical_windows_to_frame_pixels_topmost_first() {
        let json = r#"{"screen":{"x":0,"y":0,"width":1536,"height":960},
            "windows":[{"x":0,"y":0,"width":1536,"height":922.4},{"x":296,"y":74.88,"width":1088,"height":742.4}]}"#;
        let layout = parse_window_layout(json).expect("layout");
        let regions = window_regions(&layout, 1920, 1200);
        assert_eq!(
            regions[0],
            Region {
                x: 370,
                y: 94,
                width: 1360,
                height: 928
            }
        );
        assert_eq!(
            regions[1],
            Region {
                x: 0,
                y: 0,
                width: 1920,
                height: 1153
            }
        );
    }

    #[test]
    fn rejects_an_empty_screen() {
        assert!(parse_window_layout(r#"{"screen":{"x":0,"y":0,"width":0,"height":0}}"#).is_none());
    }
}
