const FLOATING_GAP: f32 = 8.0;
const SCREEN_EDGE: f32 = 8.0;
const LOUPE_GAP: f32 = 18.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Area {
    fn right(&self) -> f32 {
        self.left + self.width
    }

    fn bottom(&self) -> f32 {
        self.top + self.height
    }
}

pub fn size_readout_position(rect: Area, readout: Size) -> (f32, f32) {
    let above = rect.top - readout.height - FLOATING_GAP / 2.0;
    let top = if above >= SCREEN_EDGE {
        above
    } else {
        rect.top + FLOATING_GAP / 2.0
    };
    (rect.left.max(SCREEN_EDGE), top)
}

pub fn action_bar_position(rect: Area, bar: Size, viewport: Size) -> (f32, f32) {
    let below = rect.bottom() + FLOATING_GAP;
    let above = rect.top - bar.height - FLOATING_GAP;
    let inside = rect.bottom() - bar.height - FLOATING_GAP;
    let top = if below + bar.height <= viewport.height - SCREEN_EDGE {
        below
    } else if above >= SCREEN_EDGE {
        above
    } else {
        inside
    };
    let preferred_left = rect.right() - bar.width;
    let max_left = viewport.width - bar.width - SCREEN_EDGE;
    (preferred_left.max(SCREEN_EDGE).min(max_left), top)
}

pub fn loupe_position(cursor: (f32, f32), loupe: Size, viewport: Size) -> (f32, f32) {
    let (x, y) = cursor;
    let right = x + LOUPE_GAP;
    let below = y + LOUPE_GAP;
    let left = if right + loupe.width > viewport.width - SCREEN_EDGE {
        x - LOUPE_GAP - loupe.width
    } else {
        right
    };
    let top = if below + loupe.height > viewport.height - SCREEN_EDGE {
        y - LOUPE_GAP - loupe.height
    } else {
        below
    };
    (left.max(SCREEN_EDGE), top.max(SCREEN_EDGE))
}

#[cfg(test)]
mod tests {
    use super::*;

    const VIEWPORT: Size = Size {
        width: 1000.0,
        height: 800.0,
    };
    const BAR: Size = Size {
        width: 300.0,
        height: 40.0,
    };

    #[test]
    fn action_bar_sits_below_the_right_edge_when_it_fits() {
        let rect = Area {
            left: 100.0,
            top: 100.0,
            width: 400.0,
            height: 200.0,
        };
        assert_eq!(action_bar_position(rect, BAR, VIEWPORT), (200.0, 308.0));
    }

    #[test]
    fn action_bar_goes_inside_a_full_screen_selection() {
        let rect = Area {
            left: 0.0,
            top: 0.0,
            width: 1000.0,
            height: 800.0,
        };
        assert_eq!(action_bar_position(rect, BAR, VIEWPORT), (692.0, 752.0));
    }

    #[test]
    fn readout_drops_inside_when_there_is_no_room_above() {
        let rect = Area {
            left: 0.0,
            top: 5.0,
            width: 10.0,
            height: 10.0,
        };
        assert_eq!(
            size_readout_position(
                rect,
                Size {
                    width: 60.0,
                    height: 20.0
                }
            ),
            (8.0, 9.0)
        );
    }

    #[test]
    fn loupe_flips_near_the_bottom_right_corner() {
        let loupe = Size {
            width: 120.0,
            height: 150.0,
        };
        assert_eq!(
            loupe_position((990.0, 790.0), loupe, VIEWPORT),
            (852.0, 622.0)
        );
        assert_eq!(loupe_position((10.0, 10.0), loupe, VIEWPORT), (28.0, 28.0));
    }
}
