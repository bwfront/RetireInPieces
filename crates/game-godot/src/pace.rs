//! How fast time goes: a heavy hit stops the game for a moment, and it takes off again after a
//! team level.

use game_sim::Event;

/// How much of the effects still moves while the world waits.
const SLOWEST: f32 = 0.06;
/// How long the way into the slow motion takes, and the way out.
const SLOW_SECONDS: f32 = 0.25;
const FAST_SECONDS: f32 = 0.35;
/// The game goes on at this speed at first.
const START: f32 = 0.3;
/// Hits stop the game for so long at most, and only so often.
const MOST_STOP: f32 = 0.09;
const STOP_AGAIN: f32 = 0.35;

pub(crate) struct Pace {
    /// Seconds without any movement.
    stop: f32,
    /// Seconds until the next hit may stop the game.
    rest: f32,
    /// 1 is the usual speed.
    flow: f32,
}

impl Pace {
    pub(crate) const fn new() -> Self {
        Self {
            stop: 0.0,
            rest: 0.0,
            flow: 1.0,
        }
    }

    /// Big things take a moment to sink in.
    pub(crate) fn react(&mut self, events: &[Event]) {
        for event in events {
            match event {
                Event::Evolved { .. }
                | Event::SiteExploded { .. }
                | Event::GiantDied { .. }
                | Event::FinaleWon => self.hit(MOST_STOP),
                Event::PlayerDied { .. } => self.hit(0.07),
                _ => {}
            }
        }
    }

    /// Something heavy has happened.
    const fn hit(&mut self, seconds: f32) {
        if self.rest <= 0.0 {
            self.stop = seconds.min(MOST_STOP);
            self.rest = STOP_AGAIN;
        }
    }

    /// How many seconds pass in the simulation, and in everything that only looks good. `waits` is
    /// whether the simulation stands still, because somebody has to pick a card.
    pub(crate) fn pass(&mut self, passed: f32, waits: bool) -> (f32, f32) {
        self.rest -= passed;
        if waits {
            self.stop = 0.0;
            self.flow = (self.flow - passed / SLOW_SECONDS).max(SLOWEST);
            return (passed, passed * self.flow);
        }
        if self.stop > 0.0 {
            self.stop -= passed;
            return (0.0, 0.0);
        }
        if self.flow < 1.0 {
            self.flow = (self.flow.max(START) + passed / FAST_SECONDS).min(1.0);
        }
        (passed * self.flow, passed * self.flow)
    }
}

#[cfg(test)]
mod tests {
    use super::Pace;

    #[test]
    fn the_world_waits_for_cards_and_takes_off_again() {
        let mut pace = Pace::new();
        for _ in 0..60 {
            let (world, show) = pace.pass(0.02, true);
            // The simulation counts the seconds of the draft itself.
            assert!((world - 0.02).abs() < 1.0e-6 && show > 0.0);
        }
        let (first, _) = pace.pass(0.02, false);
        assert!(first < 0.01);
        for _ in 0..60 {
            pace.pass(0.02, false);
        }
        assert!((pace.pass(0.02, false).0 - 0.02).abs() < 1.0e-6);
    }

    #[test]
    fn many_hits_do_not_stop_the_game_for_good() {
        let mut pace = Pace::new();
        let mut world = 0.0;
        for _ in 0..200 {
            pace.hit(1.0);
            world += pace.pass(0.01, false).0;
        }
        assert!(world > 1.2 && world < 1.9, "{world}");
    }
}
