use std::error::Error;

use game_data::Balance;
use game_sim::{Event, World};

use crate::watch;

#[test]
fn diary() -> Result<(), Box<dyn Error>> {
    std::thread::scope(|scope| {
        for seed in 0..8 {
            scope.spawn(move || {
                let mut out = String::new();
                let mut world = World::new(Balance::builtin().unwrap(), seed, 1).unwrap();
                let (mut minute, mut first, mut lost, mut least) = (0, 0.0, 0.0, f32::MAX);
                let started = std::time::Instant::now();
                let mut health = 100.0;
                watch(&mut world, 60 * 60 * 40, |world| {
                    for event in world.events() {
                        if let Event::LevelUp { level: 2 } = event { first = world.elapsed(); }
                    }
                    let player = &world.players()[0];
                    lost += (health - player.health).max(0.0_f32);
                    health = player.health;
                    least = least.min(health / player.loadout.health);
                    let now = (world.elapsed() / 60.0) as u32;
                    if now > minute {
                        minute = now;
                        out += &format!("{seed} m{minute} L{} kills {} alive {} deaths {} lost {lost:.0} least {least:.2} armed {:?} ups {}\n", world.team_level().number, world.score().kills, world.enemies().len(), world.score().deaths,
                            player.armed.iter().map(|a| format!("{}{}{}", world.balance().weapons[a.weapon].id.chars().take(5).collect::<String>(), a.level, if a.evolved {"!"} else {""})).collect::<Vec<_>>().join(","), player.upgrades.len());
                        lost = 0.0; least = f32::MAX;
                    }
                });
                out += &format!("{seed} END {:?} at {:.1} min, first level {first:.0}s, real {:?}\n", world.mission().outcome, world.elapsed()/60.0, started.elapsed());
                println!("{out}");
            });
        }
    });
    Ok(())
}
