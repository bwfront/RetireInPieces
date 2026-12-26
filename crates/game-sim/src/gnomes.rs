use crate::Vec2;
use crate::world::World;

/// Where the garden gnomes of a player are right now.
pub fn gnome_places(world: &World, player: usize) -> Vec<Vec2> {
    let Some(player) = world.players.get(player).filter(|player| player.is_alive()) else {
        return Vec::new();
    };
    let upgrades = &world.balance.upgrades;
    let count = f32::from(player.loadout.gnomes);
    let turned = world.elapsed * upgrades.gnome_turns_per_second;
    (0..player.loadout.gnomes)
        .map(|index| {
            let turn = f32::from(index) / count + turned;
            let offset = Vec2::AHEAD.rotated(turn * std::f32::consts::TAU);
            player.position + offset * upgrades.gnome_distance
        })
        .collect()
}

/// Gnomes bump into enemies.
pub(crate) fn step(world: &mut World) {
    for index in 0..world.players.len() {
        let places = gnome_places(world, index);
        let upgrades = &world.balance.upgrades;
        for place in places {
            for enemy in &mut world.enemies {
                let radius = world.balance.enemies.get(enemy.kind);
                let radius = radius.map_or(0.0, |stats| stats.radius * enemy.size);
                let reach = radius + upgrades.gnome_radius;
                if enemy.gnome_delay <= 0.0 && enemy.position.distance(place) < reach {
                    enemy.gnome_delay = upgrades.gnome_cooldown;
                    enemy.hurt(upgrades.gnome_damage, Some(index));
                }
            }
        }
    }
}
