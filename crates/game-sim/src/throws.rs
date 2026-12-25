use crate::bullets::contact;
use crate::world::{Event, World};
use crate::{Vec2, players};

/// A phone on its way to a pensioner. "Grandpa, it's me."
#[derive(Debug, Clone)]
pub struct Throw {
    pub position: Vec2,
    pub velocity: Vec2,
    pub radius: f32,
    pub(crate) range_left: f32,
    pub(crate) damage: f32,
}

pub(crate) fn step(world: &mut World, seconds: f32) {
    let World {
        balance,
        town,
        throws,
        players,
        events,
        ..
    } = world;
    throws.retain_mut(|throw| {
        let path = throw.velocity * seconds;
        let reach = throw.radius + balance.pensioner.radius;
        let hit = players.iter_mut().enumerate().find(|(_, player)| {
            // Dashing pensioners slip through below.
            player.is_alive()
                && player.dash_left <= 0.0
                && contact(throw.position, path, player.position, reach).is_some()
        });
        if let Some((index, player)) = hit {
            players::hurt(player, index, throw.damage, events);
            events.push(Event::Hit {
                position: throw.position,
            });
            return false;
        }
        throw.position += path;
        throw.range_left -= path.length();
        throw.range_left > 0.0 && !town.is_blocked(throw.position, throw.radius)
    });
}
