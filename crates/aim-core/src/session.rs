//! One round of a game mode: clock, clicks, accuracy, score and the per-hit records.
//!
//! Time is passed in by the caller as seconds from any monotonic clock (for example `Instant` since program start),
//! which makes the logic deterministic and testable, and keeps scores independent of the screen refresh rate.

use serde::{Deserialize, Serialize};

use crate::config::{EndCondition, ModeKind};
use crate::geometry::{Point, Target};
use crate::grid::Grid;
use crate::mode::GameMode;
use crate::rng::Rng;
use crate::score;
use crate::twitch::Twitch;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ClickResult {
    /// The click did not count (round already over, or the clock has not started yet).
    Ignored,
    Miss,
    /// `counted`: the hit counts as a target (a Twitch centre hit does not). `finished`: this hit ended a count round.
    Hit { id: u8, counted: bool, finished: bool },
}

/// One registered hit. `t` is seconds since the start of the round, `since_prev` seconds since the previous hit.
/// For Twitch this gives both legs: centre -> outer (`counted = true`) and outer -> centre (`counted = false`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HitRecord {
    pub t: f64,
    pub since_prev: f64,
    pub target: u8,
    pub ring: Option<u8>,
    pub dir: Option<u8>,
    pub counted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoundResult {
    pub mode: ModeKind,
    pub end: EndCondition,
    pub duration: f64,
    pub targets_hit: u32,
    pub hits: u32,
    pub misses: u32,
    pub accuracy: f64,
    pub score: u32,
    pub avg_seconds_per_target: f64,
    pub records: Vec<HitRecord>,
}

pub struct Session {
    kind: ModeKind,
    end: EndCondition,
    mode: Box<dyn GameMode>,
    rng: Rng,
    started_at: Option<f64>,
    finished_at: Option<f64>,
    hits: u32,
    misses: u32,
    targets_hit: u32,
    last_hit_rel: f64,
    records: Vec<HitRecord>,
}

impl Session {
    pub fn new(kind: ModeKind, end: EndCondition, seed: u64) -> Session {
        let mut rng = Rng::new(seed);
        let mode: Box<dyn GameMode> = match kind {
            ModeKind::Grid => Box::new(Grid::new(&mut rng)),
            ModeKind::Twitch => Box::new(Twitch::new()),
        };
        Session {
            kind,
            end,
            mode,
            rng,
            started_at: None,
            finished_at: None,
            hits: 0,
            misses: 0,
            targets_hit: 0,
            last_hit_rel: 0.0,
            records: Vec::new(),
        }
    }

    /// Start the clock (Grid: call this when the round begins). Twitch ignores it: its clock starts on the first centre hit.
    pub fn start(&mut self, t: f64) {
        if self.mode.clock_starts_on_first_hit() {
            return;
        }
        if self.started_at.is_none() {
            self.started_at = Some(t);
        }
    }

    pub fn targets(&self) -> Vec<Target> {
        self.mode.targets()
    }

    /// Call every frame: ends a timed round when its time is up.
    pub fn update(&mut self, t: f64) {
        if self.finished_at.is_some() {
            return;
        }
        if let (EndCondition::Time { seconds }, Some(start)) = (self.end, self.started_at) {
            let end_time = start + seconds as f64;
            if t >= end_time {
                self.finished_at = Some(end_time);
            }
        }
    }

    pub fn is_started(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn is_finished(&self) -> bool {
        self.finished_at.is_some()
    }

    /// Seconds since the clock started (0 before the start).
    pub fn elapsed(&self, t: f64) -> f64 {
        match self.started_at {
            Some(start) => (t - start).max(0.0),
            None => 0.0,
        }
    }

    /// Seconds left in a timed round (None for count rounds).
    pub fn time_left(&self, t: f64) -> Option<f64> {
        match self.end {
            EndCondition::Time { seconds } => Some((seconds as f64 - self.elapsed(t)).max(0.0)),
            EndCondition::Count { .. } => None,
        }
    }

    pub fn targets_hit(&self) -> u32 {
        self.targets_hit
    }

    pub fn click(&mut self, pos: Point, t: f64) -> ClickResult {
        self.update(t);
        if self.finished_at.is_some() {
            return ClickResult::Ignored;
        }
        if self.started_at.is_none() && !self.mode.clock_starts_on_first_hit() {
            return ClickResult::Ignored;
        }

        let target = match self.mode.targets().into_iter().find(|tg| tg.contains(pos)) {
            Some(tg) => tg,
            None => {
                if self.started_at.is_none() {
                    return ClickResult::Ignored; // Twitch: misses before the first centre hit are not part of the round
                }
                self.misses += 1;
                return ClickResult::Miss;
            }
        };

        let started = *self.started_at.get_or_insert(t);
        let rel = t - started;
        self.hits += 1;
        let counted = self.mode.on_hit(target.id, &mut self.rng);
        if counted {
            self.targets_hit += 1;
        }
        self.records.push(HitRecord {
            t: rel,
            since_prev: rel - self.last_hit_rel,
            target: target.id,
            ring: target.ring,
            dir: target.dir,
            counted,
        });
        self.last_hit_rel = rel;

        if let EndCondition::Count { targets } = self.end {
            if self.targets_hit >= targets {
                self.finished_at = Some(t);
            }
        }
        ClickResult::Hit { id: target.id, counted, finished: self.finished_at.is_some() }
    }

    fn duration(&self) -> f64 {
        match (self.started_at, self.finished_at) {
            (Some(start), Some(end)) => (end - start).max(0.0),
            _ => 0.0,
        }
    }

    /// The result of a finished round (None while the round is still running).
    pub fn result(&self) -> Option<RoundResult> {
        self.finished_at?;
        let duration = self.duration();
        let accuracy = score::accuracy(self.hits, self.hits + self.misses);
        let avg = if self.targets_hit > 0 { duration / self.targets_hit as f64 } else { 0.0 };
        Some(RoundResult {
            mode: self.kind,
            end: self.end,
            duration,
            targets_hit: self.targets_hit,
            hits: self.hits,
            misses: self.misses,
            accuracy,
            score: score::score(self.targets_hit, duration, accuracy),
            avg_seconds_per_target: avg,
            records: self.records.clone(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOWHERE: Point = Point { x: 1.0, y: 1.0 }; // never inside a Grid cell or a Twitch target

    fn hit_first_target(s: &mut Session, t: f64) -> ClickResult {
        let target = s.targets()[0];
        s.click(target.pos, t)
    }

    #[test]
    fn grid_timed_round() {
        let mut s = Session::new(ModeKind::Grid, EndCondition::time(30).unwrap(), 1);
        assert_eq!(s.click(NOWHERE, 0.1), ClickResult::Ignored, "clicks before start do not count");
        s.start(0.0);
        for i in 1..=10 {
            let result = hit_first_target(&mut s, i as f64 * 0.5);
            assert!(matches!(result, ClickResult::Hit { counted: true, finished: false, .. }));
        }
        assert_eq!(s.click(NOWHERE, 6.0), ClickResult::Miss);
        assert!(!s.is_finished());
        assert!(s.result().is_none());
        assert_eq!(s.time_left(10.0), Some(20.0));

        s.update(31.0);
        assert!(s.is_finished());
        assert_eq!(s.click(NOWHERE, 32.0), ClickResult::Ignored, "clicks after the end do not count");

        let r = s.result().unwrap();
        assert_eq!((r.hits, r.misses, r.targets_hit), (10, 1, 10));
        assert!((r.accuracy - 10.0 / 11.0).abs() < 1e-12);
        assert_eq!(r.duration, 30.0);
        assert_eq!(r.score, 303);
        assert_eq!(r.records.len(), 10);
        assert!((r.records[0].since_prev - 0.5).abs() < 1e-9);
    }

    #[test]
    fn grid_count_round_ends_on_the_last_target() {
        let mut s = Session::new(ModeKind::Grid, EndCondition::count(25).unwrap(), 2);
        s.start(0.0);
        for i in 1..=25 {
            let result = hit_first_target(&mut s, i as f64);
            let last = i == 25;
            assert!(matches!(result, ClickResult::Hit { finished, .. } if finished == last));
        }
        assert!(s.is_finished());
        assert_eq!(hit_first_target(&mut s, 26.0), ClickResult::Ignored);
        let r = s.result().unwrap();
        assert_eq!(r.duration, 25.0);
        assert_eq!(r.accuracy, 1.0);
        assert_eq!(r.score, 1000);
        assert_eq!(r.avg_seconds_per_target, 1.0);
    }

    #[test]
    fn twitch_clock_starts_on_the_first_centre_hit() {
        let mut s = Session::new(ModeKind::Twitch, EndCondition::time(60).unwrap(), 3);
        s.start(0.0); // has no effect for Twitch
        assert!(!s.is_started());
        assert_eq!(s.targets().len(), 1);
        assert_eq!(s.targets()[0].id, 0);
        assert_eq!(s.click(NOWHERE, 1.0), ClickResult::Ignored);

        assert!(matches!(hit_first_target(&mut s, 5.0), ClickResult::Hit { id: 0, counted: false, .. }));
        assert!(s.is_started());
        assert!(matches!(hit_first_target(&mut s, 5.4), ClickResult::Hit { counted: true, .. }));
        assert_eq!(s.targets()[0].id, 0, "after an outer target the centre comes back");
        assert_eq!(s.click(NOWHERE, 5.6), ClickResult::Miss);

        s.update(65.0);
        let r = s.result().unwrap();
        assert_eq!((r.hits, r.misses, r.targets_hit), (2, 1, 1));
        assert_eq!(r.duration, 60.0);
        assert!((r.records[1].since_prev - 0.4).abs() < 1e-9);
        assert!(r.records[1].ring.is_some() && r.records[1].dir.is_some());
        assert_eq!(r.records[0].ring, None);
    }

    #[test]
    fn twitch_count_round_counts_only_outer_targets() {
        let mut s = Session::new(ModeKind::Twitch, EndCondition::count(25).unwrap(), 4);
        let mut now = 10.0;
        for i in 1..=25 {
            now += 0.3;
            hit_first_target(&mut s, now); // centre
            now += 0.3;
            let result = hit_first_target(&mut s, now); // outer
            assert!(matches!(result, ClickResult::Hit { counted: true, finished, .. } if finished == (i == 25)));
        }
        let r = s.result().unwrap();
        assert_eq!(r.targets_hit, 25);
        assert_eq!(r.hits, 50);
        assert!((r.duration - (now - 10.3)).abs() < 1e-9, "the clock starts at the first centre hit");
    }

    #[test]
    fn result_survives_a_json_round_trip() {
        let mut s = Session::new(ModeKind::Grid, EndCondition::count(25).unwrap(), 5);
        s.start(0.0);
        for i in 1..=25 {
            hit_first_target(&mut s, i as f64 * 0.8);
        }
        let r = s.result().unwrap();
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("\"mode\":\"grid\""));
        assert!(json.contains("\"type\":\"count\""));
        let back: RoundResult = serde_json::from_str(&json).unwrap();
        assert_eq!(back, r);
    }
}
