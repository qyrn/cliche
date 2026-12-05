use crate::geometry::Region;
use crate::window_layout::LogicalRect;

const MIN_LOGICAL_SIDE: i32 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecordingArea {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub scale: f64,
}

pub fn recording_area_of(
    region: Region,
    frame_width: i32,
    screen: &LogicalRect,
) -> Option<RecordingArea> {
    let scale = f64::from(frame_width) / screen.width;
    let logical = |value: i32| (f64::from(value) / scale).round() as i32;
    let left = logical(region.x);
    let top = logical(region.y);
    let width = logical(region.right()) - left;
    let height = logical(region.bottom()) - top;
    (width >= MIN_LOGICAL_SIDE && height >= MIN_LOGICAL_SIDE).then(|| RecordingArea {
        x: screen.x.round() as i32 + left,
        y: screen.y.round() as i32 + top,
        width,
        height,
        scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(x: f64, y: f64, width: f64, height: f64) -> LogicalRect {
        LogicalRect {
            x,
            y,
            width,
            height,
        }
    }

    #[test]
    fn turns_frame_pixels_into_kwin_logical_coordinates() {
        let area = recording_area_of(
            Region {
                x: 460,
                y: 184,
                width: 1000,
                height: 785,
            },
            1920,
            &screen(0.0, 0.0, 1536.0, 960.0),
        );
        assert_eq!(
            area,
            Some(RecordingArea {
                x: 368,
                y: 147,
                width: 800,
                height: 628,
                scale: 1.25
            })
        );
    }

    #[test]
    fn places_the_area_on_the_screen_it_was_taken_from() {
        let area = recording_area_of(
            Region {
                x: 10,
                y: 20,
                width: 300,
                height: 200,
            },
            2560,
            &screen(1920.0, 120.0, 2560.0, 1440.0),
        );
        assert_eq!(
            area,
            Some(RecordingArea {
                x: 1930,
                y: 140,
                width: 300,
                height: 200,
                scale: 1.0
            })
        );
    }

    #[test]
    fn refuses_an_area_too_thin_to_film() {
        let area = recording_area_of(
            Region {
                x: 0,
                y: 0,
                width: 1,
                height: 400,
            },
            1920,
            &screen(0.0, 0.0, 1920.0, 1080.0),
        );
        assert_eq!(area, None);
    }
}
