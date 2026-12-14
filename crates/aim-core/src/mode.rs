use crate::geometry::Target;
use crate::rng::Rng;

/// What every game mode must provide. A new mode = a new struct implementing this + one line in `Session::new`.
pub trait GameMode {
    /// The targets that are visible right now.
    fn targets(&self) -> Vec<Target>;

    /// A visible target was hit: the mode moves on (spawns, swaps, ...).
    /// Returns true when this hit counts as one of the round's "targets" (used for the score and for count rounds).
    fn on_hit(&mut self, id: u8, rng: &mut Rng) -> bool;

    /// Twitch starts its clock on the first hit of the centre target; Grid is started explicitly by the caller.
    fn clock_starts_on_first_hit(&self) -> bool;
}
