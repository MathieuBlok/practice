//! aim-core: the game logic of the aim trainers.
//!
//! It knows nothing about windows, mouse devices or drawing. The caller (the native game window)
//! feeds it clicks and timestamps and asks which targets are visible. That keeps the logic easy to test
//! and lets every module (Grid, Twitch, future ones) share the same rules for rounds, accuracy and score.

pub mod config;
pub mod geometry;
pub mod grid;
pub mod mode;
pub mod rng;
pub mod score;
pub mod session;
pub mod twitch;

pub use config::{EndCondition, ModeKind};
pub use geometry::{Point, Target, FIELD_SIZE, TARGET_DIAMETER, TARGET_RADIUS};
pub use mode::GameMode;
pub use rng::Rng;
pub use session::{ClickResult, HitRecord, RoundResult, Session};
