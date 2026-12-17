use cliche_shared::geometry::Region;

const BORDER_GAP: i32 = 4;
const PILL_GAP: i32 = 10;

pub fn border_around(region: Region, viewport: (i32, i32)) -> Option<Region> {
    let (viewport_width, viewport_height) = viewport;
    let left = region.x - BORDER_GAP;
    let top = region.y - BORDER_GAP;
    let right = region.right() + BORDER_GAP;
    let bottom = region.bottom() + BORDER_GAP;
    let fits_outside =
        left >= 0 && top >= 0 && right <= viewport_width && bottom <= viewport_height;
    fits_outside.then_some(Region {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

pub fn pill_position(region: Region, pill: (i32, i32), viewport: (i32, i32)) -> Option<(i32, i32)> {
    let (pill_width, pill_height) = pill;
    let (viewport_width, viewport_height) = viewport;
    let below = region.bottom() + PILL_GAP;
    let above = region.y - PILL_GAP - pill_height;
    let y = if below + pill_height <= viewport_height {
        below
    } else if above >= 0 {
        above
    } else {
        return None;
    };
    let x = (region.right() - pill_width)
        .max(0)
        .min(viewport_width - pill_width);
    Some((x.max(0), y))
}

pub fn elapsed_label(seconds: u64) -> String {
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGION: Region = Region {
        x: 100,
        y: 100,
        width: 400,
        height: 300,
    };

    #[test]
    fn the_frame_sits_just_outside_the_filmed_area() {
        assert_eq!(
            border_around(REGION, (1000, 800)),
            Some(Region {
                x: 96,
                y: 96,
                width: 408,
                height: 308
            })
        );
    }

    #[test]
    fn no_frame_when_it_would_land_in_the_video() {
        let full = Region {
            x: 0,
            y: 0,
            width: 1536,
            height: 960,
        };
        assert_eq!(border_around(full, (1536, 960)), None);
        let against_the_top = Region { y: 2, ..REGION };
        assert_eq!(border_around(against_the_top, (1000, 800)), None);
    }

    #[test]
    fn the_pill_goes_below_then_above_then_nowhere() {
        assert_eq!(
            pill_position(REGION, (150, 30), (1000, 800)),
            Some((350, 410))
        );
        assert_eq!(
            pill_position(REGION, (150, 30), (1000, 430)),
            Some((350, 60))
        );
        let full = Region {
            x: 0,
            y: 0,
            width: 1000,
            height: 800,
        };
        assert_eq!(pill_position(full, (150, 30), (1000, 800)), None);
    }

    #[test]
    fn elapsed_time_reads_like_a_clock() {
        assert_eq!(elapsed_label(7), "0:07");
        assert_eq!(elapsed_label(754), "12:34");
        assert_eq!(elapsed_label(3_725), "1:02:05");
    }
}
