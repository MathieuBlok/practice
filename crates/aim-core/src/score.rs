//! Score = targets per second x accuracy x 1000.
//! Example: 120 targets in 60 s with 120 hits out of 130 clicks -> 2.0 x 0.923 x 1000 = 1846.

/// Share of clicks that were hits (0.0 when nothing was clicked).
pub fn accuracy(hits: u32, clicks: u32) -> f64 {
    if clicks == 0 {
        0.0
    } else {
        hits as f64 / clicks as f64
    }
}

pub fn score(targets_hit: u32, duration_secs: f64, accuracy: f64) -> u32 {
    if duration_secs <= 0.0 {
        return 0;
    }
    (targets_hit as f64 / duration_secs * accuracy * 1000.0).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accuracy_basics() {
        assert_eq!(accuracy(0, 0), 0.0);
        assert_eq!(accuracy(10, 10), 1.0);
        assert!((accuracy(9, 10) - 0.9).abs() < 1e-12);
    }

    #[test]
    fn score_examples() {
        assert_eq!(score(120, 60.0, accuracy(120, 130)), 1846);
        assert_eq!(score(25, 25.0, 1.0), 1000);
        assert_eq!(score(0, 30.0, 1.0), 0);
        assert_eq!(score(10, 0.0, 1.0), 0);
    }
}
