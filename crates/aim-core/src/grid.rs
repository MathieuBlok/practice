//! Grid: a 4 x 4 grid with always 3 visible targets. After a hit a new target appears on a random empty cell
//! (never the cell that was just hit, so a new target never appears under the cursor).

use crate::geometry::{Point, Target, FIELD_SIZE};
use crate::mode::GameMode;
use crate::rng::Rng;

pub const COLUMNS: u8 = 4;
pub const CELLS: u8 = COLUMNS * COLUMNS;
pub const VISIBLE: usize = 3;

pub struct Grid {
    visible: Vec<u8>,
}

impl Grid {
    pub fn new(rng: &mut Rng) -> Grid {
        let mut visible: Vec<u8> = Vec::new();
        while visible.len() < VISIBLE {
            let cell = rng.below(CELLS as u32) as u8;
            if !visible.contains(&cell) {
                visible.push(cell);
            }
        }
        Grid { visible }
    }

    /// Centre of a cell. Cells are numbered row by row: 0 = top left, 15 = bottom right.
    pub fn cell_pos(cell: u8) -> Point {
        let size = FIELD_SIZE / COLUMNS as f64;
        let col = (cell % COLUMNS) as f64;
        let row = (cell / COLUMNS) as f64;
        Point::new((col + 0.5) * size, (row + 0.5) * size)
    }

    fn target(cell: u8) -> Target {
        Target { id: cell, pos: Grid::cell_pos(cell), ring: None, dir: None }
    }
}

impl GameMode for Grid {
    fn targets(&self) -> Vec<Target> {
        self.visible.iter().map(|&cell| Grid::target(cell)).collect()
    }

    fn on_hit(&mut self, id: u8, rng: &mut Rng) -> bool {
        if let Some(index) = self.visible.iter().position(|&cell| cell == id) {
            self.visible.remove(index);
            let candidates: Vec<u8> = (0..CELLS)
                .filter(|cell| *cell != id && !self.visible.contains(cell))
                .collect();
            let pick = candidates[rng.below(candidates.len() as u32) as usize];
            self.visible.push(pick);
        }
        true
    }

    fn clock_starts_on_first_hit(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{distance, TARGET_DIAMETER, TARGET_RADIUS};

    #[test]
    fn cells_are_evenly_spaced_and_inside_the_field() {
        let points: Vec<Point> = (0..CELLS).map(Grid::cell_pos).collect();
        assert_eq!(points[0], Point::new(125.0, 125.0));
        assert_eq!(points[15], Point::new(875.0, 875.0));
        for (i, a) in points.iter().enumerate() {
            assert!(a.x - TARGET_RADIUS >= 0.0 && a.x + TARGET_RADIUS <= FIELD_SIZE);
            assert!(a.y - TARGET_RADIUS >= 0.0 && a.y + TARGET_RADIUS <= FIELD_SIZE);
            for b in points.iter().skip(i + 1) {
                assert!(distance(*a, *b) >= 250.0 - 1e-9);
                assert!(distance(*a, *b) - TARGET_DIAMETER >= 250.0 - TARGET_DIAMETER - 1e-9);
            }
        }
    }

    #[test]
    fn always_three_distinct_targets_and_hit_cell_is_never_reused_immediately() {
        let mut rng = Rng::new(99);
        let mut grid = Grid::new(&mut rng);
        let mut seen = [false; CELLS as usize];
        for _ in 0..20_000 {
            let before = grid.targets();
            assert_eq!(before.len(), VISIBLE);
            let hit_id = before[rng.below(VISIBLE as u32) as usize].id;
            assert!(grid.on_hit(hit_id, &mut rng));
            let after = grid.targets();
            assert_eq!(after.len(), VISIBLE);
            for (i, a) in after.iter().enumerate() {
                seen[a.id as usize] = true;
                assert!(a.id != hit_id, "the hit cell must stay empty");
                for b in after.iter().skip(i + 1) {
                    assert!(a.id != b.id, "two targets on the same cell");
                }
            }
            for old in before.iter().filter(|t| t.id != hit_id) {
                assert!(after.iter().any(|a| a.id == old.id), "an untouched target disappeared");
            }
        }
        assert!(seen.iter().all(|&s| s), "every cell should be used eventually");
    }
}
