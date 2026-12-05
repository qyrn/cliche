use cliche_shared::geometry::{
    Arrow, Bounds, DragZone, Point, Region, adjust_region, nudge_region, region_between, window_at,
    zone_at,
};

const MIN_SELECTION_PIXELS: i32 = 4;
const CROSSHAIR_CURSOR: &str = "crosshair";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gesture {
    Idle,
    Drawing {
        anchor: Point,
    },
    Adjusting {
        zone: DragZone,
        start: Point,
        original: Region,
    },
    Blurring {
        anchor: Point,
    },
}

pub struct Selector {
    bounds: Bounds,
    windows: Vec<Region>,
    gesture: Gesture,
    selection: Option<Region>,
    hovered_window: Option<Region>,
    blurring: bool,
    blur_draft: Option<Region>,
    blurs: Vec<Region>,
    scanned_zone: Option<Region>,
}

impl Selector {
    pub fn new(bounds: Bounds, windows: Vec<Region>) -> Self {
        Self {
            bounds,
            windows,
            gesture: Gesture::Idle,
            selection: None,
            hovered_window: None,
            blurring: false,
            blur_draft: None,
            blurs: Vec::new(),
            scanned_zone: None,
        }
    }

    pub fn selection(&self) -> Option<Region> {
        self.selection
    }

    pub fn highlighted(&self) -> Option<Region> {
        self.selection.or(self.hovered_window)
    }

    pub fn blur_draft(&self) -> Option<Region> {
        self.blur_draft
    }

    pub fn blurs(&self) -> &[Region] {
        &self.blurs
    }

    pub fn is_blurring(&self) -> bool {
        self.blurring
    }

    pub fn is_idle(&self) -> bool {
        self.gesture == Gesture::Idle
    }

    pub fn shows_aim_hint(&self) -> bool {
        self.selection.is_none() && self.is_idle()
    }

    pub fn shows_actions(&self) -> bool {
        self.selection.is_some() && self.is_idle()
    }

    pub fn wants_loupe(&self) -> bool {
        self.selection.is_none() || !self.is_idle()
    }

    pub fn export_region(&self) -> Region {
        self.selection.unwrap_or(Region {
            x: 0,
            y: 0,
            width: self.bounds.width,
            height: self.bounds.height,
        })
    }

    pub fn press(&mut self, point: Point, grab_margin: f64) {
        let zone = self
            .selection
            .and_then(|selection| zone_at(selection, point, grab_margin));
        if self.blurring {
            self.gesture = Gesture::Blurring { anchor: point };
            self.blur_draft = Some(region_between(point, point, self.bounds));
        } else if let (Some(original), Some(zone)) = (self.selection, zone) {
            self.gesture = Gesture::Adjusting {
                zone,
                start: point,
                original,
            };
        } else {
            self.gesture = Gesture::Drawing { anchor: point };
            self.selection = Some(region_between(point, point, self.bounds));
        }
    }

    pub fn drag(&mut self, point: Point) {
        match self.gesture {
            Gesture::Drawing { anchor } => {
                self.selection = Some(region_between(anchor, point, self.bounds))
            }
            Gesture::Adjusting {
                zone,
                start,
                original,
            } => {
                let moved = adjust_region(
                    original,
                    zone,
                    point.x - start.x,
                    point.y - start.y,
                    self.bounds,
                );
                self.selection = Some(moved);
            }
            Gesture::Blurring { anchor } => {
                self.blur_draft = Some(region_between(anchor, point, self.bounds))
            }
            Gesture::Idle => {}
        }
    }

    pub fn release(&mut self, point: Point) -> bool {
        let blur_count = self.blurs.len();
        match self.gesture {
            Gesture::Idle => return false,
            Gesture::Blurring { .. } => {
                if let Some(draft) = self
                    .blur_draft
                    .take()
                    .filter(|draft| draft.is_at_least(MIN_SELECTION_PIXELS))
                {
                    self.blurs.push(draft);
                }
            }
            Gesture::Drawing { .. } | Gesture::Adjusting { .. } => {
                let too_small = self
                    .selection
                    .is_some_and(|selection| !selection.is_at_least(MIN_SELECTION_PIXELS));
                if too_small {
                    let drawing = matches!(self.gesture, Gesture::Drawing { .. });
                    self.selection = if drawing {
                        window_at(&self.windows, point)
                    } else {
                        None
                    };
                }
            }
        }
        self.hovered_window = None;
        self.gesture = Gesture::Idle;
        self.blurs.len() != blur_count
    }

    pub fn hover(&mut self, point: Point) -> bool {
        if self.selection.is_some() || !self.is_idle() {
            return false;
        }
        let hovered = window_at(&self.windows, point);
        let changed = hovered != self.hovered_window;
        self.hovered_window = hovered;
        changed
    }

    pub fn cursor_at(&self, point: Point, grab_margin: f64) -> &'static str {
        if self.blurring || !self.is_idle() {
            return CROSSHAIR_CURSOR;
        }
        self.selection
            .and_then(|selection| zone_at(selection, point, grab_margin))
            .map_or(CROSSHAIR_CURSOR, DragZone::cursor_name)
    }

    pub fn is_inside_selection(&self, point: Point) -> bool {
        !self.blurring
            && self
                .selection
                .is_some_and(|selection| zone_at(selection, point, 0.0) == Some(DragZone::Move))
    }

    pub fn nudge(&mut self, arrow: Arrow, step: i32, resize: bool) -> bool {
        match self.selection {
            Some(selection) if self.is_idle() => {
                self.selection = Some(nudge_region(selection, arrow, step, resize, self.bounds));
                true
            }
            _ => false,
        }
    }

    pub fn toggle_blurring(&mut self) -> Option<Region> {
        let selection = self.selection?;
        self.blurring = !self.blurring;
        if !self.blurring || self.scanned_zone == Some(selection) {
            return None;
        }
        self.scanned_zone = Some(selection);
        Some(selection)
    }

    pub fn add_blurs(&mut self, areas: &[Region]) {
        self.blurs.extend_from_slice(areas);
    }

    pub fn remove_last_blur(&mut self) -> bool {
        self.blurs.pop().is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDS: Bounds = Bounds {
        width: 200,
        height: 100,
    };
    const MARGIN: f64 = 5.0;

    fn point(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn selector() -> Selector {
        Selector::new(
            BOUNDS,
            vec![Region {
                x: 20,
                y: 20,
                width: 60,
                height: 40,
            }],
        )
    }

    #[test]
    fn dragging_draws_a_selection() {
        let mut selector = selector();
        selector.press(point(10.0, 10.0), MARGIN);
        selector.drag(point(50.0, 30.0));
        selector.release(point(50.0, 30.0));
        assert_eq!(
            selector.selection(),
            Some(Region {
                x: 10,
                y: 10,
                width: 40,
                height: 20
            })
        );
        assert!(selector.shows_actions());
        assert!(!selector.wants_loupe());
    }

    #[test]
    fn a_click_picks_the_window_under_the_pointer() {
        let mut selector = selector();
        selector.press(point(30.0, 30.0), MARGIN);
        selector.release(point(30.0, 30.0));
        assert_eq!(
            selector.selection(),
            Some(Region {
                x: 20,
                y: 20,
                width: 60,
                height: 40
            })
        );
    }

    #[test]
    fn a_click_outside_windows_clears_the_selection() {
        let mut selector = selector();
        selector.press(point(150.0, 90.0), MARGIN);
        selector.release(point(150.0, 90.0));
        assert_eq!(selector.selection(), None);
        assert_eq!(
            selector.export_region(),
            Region {
                x: 0,
                y: 0,
                width: 200,
                height: 100
            }
        );
    }

    #[test]
    fn dragging_inside_moves_the_selection() {
        let mut selector = selector();
        selector.press(point(10.0, 10.0), MARGIN);
        selector.drag(point(50.0, 30.0));
        selector.release(point(50.0, 30.0));
        selector.press(point(30.0, 20.0), MARGIN);
        selector.drag(point(40.0, 25.0));
        selector.release(point(40.0, 25.0));
        assert_eq!(
            selector.selection(),
            Some(Region {
                x: 20,
                y: 15,
                width: 40,
                height: 20
            })
        );
    }

    #[test]
    fn blurring_keeps_drawn_areas_and_scans_each_zone_once() {
        let mut selector = selector();
        selector.press(point(10.0, 10.0), MARGIN);
        selector.drag(point(90.0, 60.0));
        selector.release(point(90.0, 60.0));
        assert!(selector.toggle_blurring().is_some());
        selector.press(point(20.0, 20.0), MARGIN);
        selector.drag(point(40.0, 30.0));
        assert!(selector.release(point(40.0, 30.0)));
        assert_eq!(
            selector.blurs(),
            &[Region {
                x: 20,
                y: 20,
                width: 20,
                height: 10
            }]
        );
        assert!(selector.toggle_blurring().is_none());
        assert!(selector.toggle_blurring().is_none());
        assert!(selector.remove_last_blur());
    }

    #[test]
    fn hovering_highlights_windows_until_something_is_selected() {
        let mut selector = selector();
        assert!(selector.hover(point(30.0, 30.0)));
        assert!(!selector.hover(point(31.0, 30.0)));
        assert_eq!(
            selector.highlighted(),
            Some(Region {
                x: 20,
                y: 20,
                width: 60,
                height: 40
            })
        );
    }
}
