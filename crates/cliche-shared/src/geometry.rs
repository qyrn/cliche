#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Region {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Bounds {
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragZone {
    Move,
    North,
    South,
    East,
    West,
    NorthEast,
    NorthWest,
    SouthEast,
    SouthWest,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

impl Region {
    pub fn right(&self) -> i32 {
        self.x + self.width
    }

    pub fn bottom(&self) -> i32 {
        self.y + self.height
    }

    pub fn contains_point(&self, point: Point) -> bool {
        point.x >= f64::from(self.x)
            && point.x < f64::from(self.right())
            && point.y >= f64::from(self.y)
            && point.y < f64::from(self.bottom())
    }

    pub fn contains(&self, inner: &Region) -> bool {
        inner.x >= self.x
            && inner.y >= self.y
            && inner.right() <= self.right()
            && inner.bottom() <= self.bottom()
    }

    pub fn is_at_least(&self, size: i32) -> bool {
        self.width >= size && self.height >= size
    }
}

impl DragZone {
    pub fn cursor_name(self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::North | Self::South => "ns-resize",
            Self::East | Self::West => "ew-resize",
            Self::NorthEast | Self::SouthWest => "nesw-resize",
            Self::NorthWest | Self::SouthEast => "nwse-resize",
        }
    }

    fn moves_top(self) -> bool {
        matches!(self, Self::North | Self::NorthEast | Self::NorthWest)
    }

    fn moves_bottom(self) -> bool {
        matches!(self, Self::South | Self::SouthEast | Self::SouthWest)
    }

    fn moves_left(self) -> bool {
        matches!(self, Self::West | Self::NorthWest | Self::SouthWest)
    }

    fn moves_right(self) -> bool {
        matches!(self, Self::East | Self::NorthEast | Self::SouthEast)
    }
}

fn region_from_edges(left: f64, top: f64, right: f64, bottom: f64, bounds: Bounds) -> Region {
    let clamp_x = |value: f64| (value.round() as i32).clamp(0, bounds.width);
    let clamp_y = |value: f64| (value.round() as i32).clamp(0, bounds.height);
    let x1 = clamp_x(left.min(right));
    let x2 = clamp_x(left.max(right));
    let y1 = clamp_y(top.min(bottom));
    let y2 = clamp_y(top.max(bottom));
    Region {
        x: x1,
        y: y1,
        width: x2 - x1,
        height: y2 - y1,
    }
}

pub fn region_between(anchor: Point, current: Point, bounds: Bounds) -> Region {
    region_from_edges(anchor.x, anchor.y, current.x, current.y, bounds)
}

pub fn zone_at(rect: Region, point: Point, grab_margin: f64) -> Option<DragZone> {
    let left = f64::from(rect.x);
    let top = f64::from(rect.y);
    let right = f64::from(rect.right());
    let bottom = f64::from(rect.bottom());
    let within_x = point.x >= left - grab_margin && point.x <= right + grab_margin;
    let within_y = point.y >= top - grab_margin && point.y <= bottom + grab_margin;
    if !within_x || !within_y {
        return None;
    }
    let north = (point.y - top).abs() <= grab_margin;
    let south = !north && (point.y - bottom).abs() <= grab_margin;
    let west = (point.x - left).abs() <= grab_margin;
    let east = !west && (point.x - right).abs() <= grab_margin;
    let edge = match (north, south, west, east) {
        (true, _, true, _) => Some(DragZone::NorthWest),
        (true, _, _, true) => Some(DragZone::NorthEast),
        (_, true, true, _) => Some(DragZone::SouthWest),
        (_, true, _, true) => Some(DragZone::SouthEast),
        (true, ..) => Some(DragZone::North),
        (_, true, ..) => Some(DragZone::South),
        (_, _, true, _) => Some(DragZone::West),
        (_, _, _, true) => Some(DragZone::East),
        _ => None,
    };
    if edge.is_some() {
        return edge;
    }
    let inside = point.x > left && point.x < right && point.y > top && point.y < bottom;
    inside.then_some(DragZone::Move)
}

pub fn adjust_region(
    original: Region,
    zone: DragZone,
    delta_x: f64,
    delta_y: f64,
    bounds: Bounds,
) -> Region {
    if zone == DragZone::Move {
        let max_x = f64::from((bounds.width - original.width).max(0));
        let max_y = f64::from((bounds.height - original.height).max(0));
        return Region {
            x: (f64::from(original.x) + delta_x).clamp(0.0, max_x).round() as i32,
            y: (f64::from(original.y) + delta_y).clamp(0.0, max_y).round() as i32,
            ..original
        };
    }
    let mut left = f64::from(original.x);
    let mut top = f64::from(original.y);
    let mut right = f64::from(original.right());
    let mut bottom = f64::from(original.bottom());
    if zone.moves_top() {
        top += delta_y;
    }
    if zone.moves_bottom() {
        bottom += delta_y;
    }
    if zone.moves_left() {
        left += delta_x;
    }
    if zone.moves_right() {
        right += delta_x;
    }
    region_from_edges(left, top, right, bottom, bounds)
}

pub fn nudge_region(
    region: Region,
    arrow: Arrow,
    step: i32,
    resize: bool,
    bounds: Bounds,
) -> Region {
    let (direction_x, direction_y) = match arrow {
        Arrow::Left => (-1, 0),
        Arrow::Right => (1, 0),
        Arrow::Up => (0, -1),
        Arrow::Down => (0, 1),
    };
    let delta_x = direction_x * step;
    let delta_y = direction_y * step;
    if !resize {
        return adjust_region(
            region,
            DragZone::Move,
            f64::from(delta_x),
            f64::from(delta_y),
            bounds,
        );
    }
    Region {
        width: (region.width + delta_x).clamp(1, (bounds.width - region.x).max(1)),
        height: (region.height + delta_y).clamp(1, (bounds.height - region.y).max(1)),
        ..region
    }
}

pub fn window_at(windows: &[Region], point: Point) -> Option<Region> {
    windows
        .iter()
        .copied()
        .find(|window| window.contains_point(point))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Bounds = Bounds {
        width: 100,
        height: 80,
    };

    fn point(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    #[test]
    fn region_between_orders_and_clamps_corners() {
        let region = region_between(point(50.0, 70.0), point(-10.0, 90.0), BOUNDS);
        assert_eq!(
            region,
            Region {
                x: 0,
                y: 70,
                width: 50,
                height: 10
            }
        );
    }

    #[test]
    fn zone_at_finds_corners_edges_and_inside() {
        let rect = Region {
            x: 10,
            y: 10,
            width: 40,
            height: 30,
        };
        assert_eq!(
            zone_at(rect, point(10.0, 10.0), 3.0),
            Some(DragZone::NorthWest)
        );
        assert_eq!(
            zone_at(rect, point(50.0, 40.0), 3.0),
            Some(DragZone::SouthEast)
        );
        assert_eq!(zone_at(rect, point(30.0, 11.0), 3.0), Some(DragZone::North));
        assert_eq!(zone_at(rect, point(49.0, 25.0), 3.0), Some(DragZone::East));
        assert_eq!(zone_at(rect, point(30.0, 25.0), 3.0), Some(DragZone::Move));
        assert_eq!(zone_at(rect, point(80.0, 25.0), 3.0), None);
    }

    #[test]
    fn moving_stays_inside_bounds() {
        let rect = Region {
            x: 10,
            y: 10,
            width: 40,
            height: 30,
        };
        let moved = adjust_region(rect, DragZone::Move, 200.0, -50.0, BOUNDS);
        assert_eq!(
            moved,
            Region {
                x: 60,
                y: 0,
                width: 40,
                height: 30
            }
        );
    }

    #[test]
    fn resizing_past_the_opposite_edge_flips() {
        let rect = Region {
            x: 10,
            y: 10,
            width: 40,
            height: 30,
        };
        let resized = adjust_region(rect, DragZone::West, 50.0, 0.0, BOUNDS);
        assert_eq!(
            resized,
            Region {
                x: 50,
                y: 10,
                width: 10,
                height: 30
            }
        );
    }

    #[test]
    fn shift_arrows_resize_from_the_bottom_right() {
        let rect = Region {
            x: 10,
            y: 10,
            width: 40,
            height: 30,
        };
        assert_eq!(nudge_region(rect, Arrow::Left, 10, true, BOUNDS).width, 30);
        assert_eq!(nudge_region(rect, Arrow::Down, 1, false, BOUNDS).y, 11);
    }

    #[test]
    fn window_at_picks_the_first_match() {
        let windows = [
            Region {
                x: 0,
                y: 0,
                width: 10,
                height: 10,
            },
            Region {
                x: 0,
                y: 0,
                width: 50,
                height: 50,
            },
        ];
        assert_eq!(window_at(&windows, point(5.0, 5.0)), Some(windows[0]));
        assert_eq!(window_at(&windows, point(60.0, 5.0)), None);
    }
}
