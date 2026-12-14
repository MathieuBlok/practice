//! Twitch: one target at a time. The centre target comes first; after it, one random outer target
//! (8 compass directions x 3 rings = 24, all equally likely); after that, the centre again, and so on.
//! Ring distances are measured centre to centre: ring r is r x (100 + 40) = r x 140 units from the middle,
//! so there are exactly 40 units between the edges of neighbouring targets in a line.

use std::f64::consts::PI;

use crate::geometry::{Point, Target, FIELD_SIZE, TARGET_DIAMETER};
use crate::mode::GameMode;
use crate::rng::Rng;

pub const RING_GAP: f64 = 40.0;
pub const RINGS: u8 = 3;
pub const DIRECTIONS: u8 = 8;
pub const OUTER_TARGETS: u8 = RINGS * DIRECTIONS; // 24
pub const CENTER_ID: u8 = 0;

pub struct Twitch {
    /// None = the centre target is visible; Some(id) = this outer target (1..=24) is visible.
    current: Option<u8>,
}

impl Twitch {
    pub fn new() -> Twitch {
        Twitch { current: None }
    }

    /// Outer ids: 1 + (ring - 1) * 8 + dir, with ring 1..=3 and dir 0..8 (0 = north, clockwise).
    pub fn outer_id(ring: u8, dir: u8) -> u8 {
        1 + (ring - 1) * DIRECTIONS + dir
    }

    pub fn target_for(id: u8) -> Target {
        let center = Point::new(FIELD_SIZE / 2.0, FIELD_SIZE / 2.0);
        if id == CENTER_ID {
            return Target { id, pos: center, ring: None, dir: None };
        }
        let index = id - 1;
        let ring = index / DIRECTIONS + 1;
        let dir = index % DIRECTIONS;
        let angle = dir as f64 * PI / 4.0;
        let radius = ring as f64 * (TARGET_DIAMETER + RING_GAP);
        let pos = Point::new(center.x + radius * angle.sin(), center.y - radius * angle.cos());
        Target { id, pos, ring: Some(ring), dir: Some(dir) }
    }
}

impl Default for Twitch {
    fn default() -> Twitch {
        Twitch::new()
    }
}

impl GameMode for Twitch {
    fn targets(&self) -> Vec<Target> {
        let id = self.current.unwrap_or(CENTER_ID);
        vec![Twitch::target_for(id)]
    }

    fn on_hit(&mut self, id: u8, rng: &mut Rng) -> bool {
        if id == CENTER_ID {
            self.current = Some(1 + rng.below(OUTER_TARGETS as u32) as u8);
            false // the centre never counts as a target
        } else {
            self.current = None;
            true
        }
    }

    fn clock_starts_on_first_hit(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{distance, TARGET_RADIUS};

    fn all_targets() -> Vec<Target> {
        (0..=OUTER_TARGETS).map(Twitch::target_for).collect()
    }

    #[test]
    fn rings_are_spaced_by_diameter_plus_gap_with_40_between_edges() {
        let center = Twitch::target_for(CENTER_ID).pos;
        for dir in 0..DIRECTIONS {
            let mut previous = 0.0;
            for ring in 1..=RINGS {
                let d = distance(center, Twitch::target_for(Twitch::outer_id(ring, dir)).pos);
                assert!((d - ring as f64 * (TARGET_DIAMETER + RING_GAP)).abs() < 1e-9);
                assert!((d - previous - TARGET_DIAMETER - RING_GAP).abs() < 1e-9);
                previous = d;
            }
        }
    }

    #[test]
    fn north_is_up_and_east_is_right() {
        let north = Twitch::target_for(Twitch::outer_id(1, 0)).pos;
        let east = Twitch::target_for(Twitch::outer_id(1, 2)).pos;
        let step = TARGET_DIAMETER + RING_GAP;
        assert!((north.x - 500.0).abs() < 1e-9 && (north.y - (500.0 - step)).abs() < 1e-9);
        assert!((east.x - (500.0 + step)).abs() < 1e-9 && (east.y - 500.0).abs() < 1e-9);
    }

    #[test]
    fn no_overlap_and_everything_inside_the_field() {
        let targets = all_targets();
        assert_eq!(targets.len(), 25);
        for (i, a) in targets.iter().enumerate() {
            assert!(a.pos.x - TARGET_RADIUS >= 0.0 && a.pos.x + TARGET_RADIUS <= FIELD_SIZE);
            assert!(a.pos.y - TARGET_RADIUS >= 0.0 && a.pos.y + TARGET_RADIUS <= FIELD_SIZE);
            for b in targets.iter().skip(i + 1) {
                assert!(distance(a.pos, b.pos) >= TARGET_DIAMETER, "targets {} and {} overlap", a.id, b.id);
            }
        }
    }

    #[test]
    fn sequence_alternates_centre_and_outer() {
        let mut rng = Rng::new(5);
        let mut twitch = Twitch::new();
        for _ in 0..100 {
            let t = twitch.targets();
            assert_eq!(t.len(), 1);
            assert_eq!(t[0].id, CENTER_ID);
            assert!(!twitch.on_hit(CENTER_ID, &mut rng));
            let outer = twitch.targets();
            assert_eq!(outer.len(), 1);
            assert!(outer[0].id >= 1 && outer[0].id <= OUTER_TARGETS);
            assert!(twitch.on_hit(outer[0].id, &mut rng));
        }
    }

    #[test]
    fn all_24_outer_targets_are_equally_likely_and_repeats_happen() {
        let mut rng = Rng::new(31337);
        let mut twitch = Twitch::new();
        let mut counts = [0u32; OUTER_TARGETS as usize];
        let mut repeats = 0;
        let mut last = 0u8;
        for _ in 0..240_000 {
            twitch.on_hit(CENTER_ID, &mut rng);
            let id = twitch.targets()[0].id;
            counts[(id - 1) as usize] += 1;
            if id == last {
                repeats += 1;
            }
            last = id;
            twitch.on_hit(id, &mut rng);
        }
        for c in counts {
            assert!((c as i64 - 10_000).abs() < 500, "bucket count {c} is too far from 10000");
        }
        assert!(repeats > 0, "the same target twice in a row must be possible");
    }
}
