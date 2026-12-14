//! The play field is 1000 x 1000 "logical" units; the window scales it. Targets are circles of 100 units.

pub const FIELD_SIZE: f64 = 1000.0;
pub const TARGET_DIAMETER: f64 = 100.0;
pub const TARGET_RADIUS: f64 = TARGET_DIAMETER / 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Point {
        Point { x, y }
    }
}

pub fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// A visible target. `ring` (1..=3) and `dir` (0..8, 0 = north, clockwise) are only set for Twitch outer targets.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Target {
    pub id: u8,
    pub pos: Point,
    pub ring: Option<u8>,
    pub dir: Option<u8>,
}

impl Target {
    pub fn contains(&self, p: Point) -> bool {
        distance(self.pos, p) <= TARGET_RADIUS
    }
}
