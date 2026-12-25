//! The town behind the main menu: a pensioner holds the road, and the next one follows.

use game_data::Balance;
use game_sim::{Event, Input, StartError, Vec2, World};
use godot::prelude::*;

use crate::space::ground;
use crate::stage::Stage;

/// Nobody counts the volunteers for the poster.
const VOLUNTEERS: u32 = 1_000_000;
/// Enemies come out of the picture and not from behind the camera.
const FRONT_DEGREES: f32 = 70.0;
/// They come at once and in crowds: nobody looks at a menu for long.
const FIRST_DELAY: f32 = 0.2;
const CROWD: f32 = 4.0;
/// How far the pensioner shoots, and strays from the middle of the road.
const SIGHT: f32 = 26.0;
const STRAY: f32 = 0.6;
const MOST_STEPS_PER_FRAME: u8 = 4;
/// Where the camera stands and looks, relative to the start of the town.
const FROM: Vector3 = Vector3::new(-2.6, 1.7, 7.4);
const TO: Vector3 = Vector3::new(-4.6, 6.4, -30.0);

pub(crate) struct Backdrop {
    pub(crate) world: World,
    /// Pensioners who have died so far.
    pub(crate) used_up: u32,
    ahead: f32,
    age: f32,
}

/// Stands in the road and fires at whatever is closest.
fn hold_the_road(world: &World, home: Vec2) -> Input {
    let Some(player) = world.players().first() else {
        return Input::default();
    };
    let here = player.position;
    let enemies = world.enemies().iter().filter(|enemy| enemy.awake);
    let closest = enemies
        .map(|enemy| enemy.position - here)
        .min_by(|a, b| a.length().total_cmp(&b.length()));
    let target = closest.filter(|way| way.length() < SIGHT);
    let back = home - here;
    let stray = back.length() > STRAY;
    Input {
        movement: if stray {
            back * back.length().recip()
        } else {
            Vec2::ZERO
        },
        aim: target.unwrap_or(Vec2::AHEAD),
        fire: target.is_some(),
        dash: false,
        interact: false,
        gadget: false,
    }
}

impl Backdrop {
    pub(crate) fn new(mut balance: Balance, seed: u64) -> Result<Self, StartError> {
        balance.mission.reserves = VOLUNTEERS;
        balance.director.spawn_arc_degrees = FRONT_DEGREES;
        balance.director.first_delay = FIRST_DELAY;
        balance.director.rate *= CROWD;
        // Nobody is there to pick anything up.
        balance.mission.kills_per_drop = f32::MAX;
        Ok(Self {
            world: World::new(balance, seed, 1)?,
            used_up: 0,
            ahead: 0.0,
            age: 0.0,
        })
    }

    /// Lets time pass in the town and shows it.
    pub(crate) fn update(&mut self, stage: &mut Stage, seconds: f32) {
        let step = self.world.seconds_per_tick();
        self.age += seconds;
        self.ahead = (self.ahead + seconds).min(step * f32::from(MOST_STEPS_PER_FRAME));
        for _ in 0..MOST_STEPS_PER_FRAME {
            if self.ahead < step {
                break;
            }
            self.ahead -= step;
            let input = hold_the_road(&self.world, self.world.town().start());
            self.world.step(&[input]);
            stage.advance(&self.world);
            let died = |event: &&Event| matches!(event, Event::PlayerDied { .. });
            let died = self.world.events().iter().filter(died).count();
            self.used_up += u32::try_from(died).unwrap_or(0);
        }
        stage.draw(&self.world, 0, self.ahead / step, seconds);
    }

    /// The view from the side of the road, with a slow sway.
    pub(crate) fn view(&self) -> Transform3D {
        let start = ground(self.world.town().start(), 0.0);
        let sway = Vector3::new(
            (self.age * 0.17).sin() * 0.5,
            (self.age * 0.23).sin() * 0.16,
            (self.age * 0.11).sin() * 0.6,
        );
        let place = Transform3D::new(Basis::IDENTITY, start + FROM + sway);
        place.looking_at(start + TO)
    }
}

#[cfg(test)]
mod tests {
    use game_data::Balance;

    use super::{Backdrop, hold_the_road};

    #[test]
    fn the_road_is_held_forever() -> Result<(), Box<dyn std::error::Error>> {
        let mut backdrop = Backdrop::new(Balance::builtin()?, 5)?;
        let home = backdrop.world.town().start();
        let mut fired = false;
        for _ in 0..60 * 120 {
            let input = hold_the_road(&backdrop.world, home);
            fired |= input.fire;
            backdrop.world.step(&[input]);
            assert!(backdrop.world.mission().outcome.is_none());
        }
        assert!(fired && backdrop.world.score().kills > 0);
        Ok(())
    }
}
