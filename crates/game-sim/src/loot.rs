use game_data::{Balance, Rarity, Upgrade};

use crate::Vec2;
use crate::math::Rng;
use crate::world::{Event, World};

/// Upgrades on the ground. Everyone may take one of them.
#[derive(Debug, Clone)]
pub struct Offer {
    pub choices: Vec<Choice>,
    /// Which players already took theirs.
    pub taken: Vec<bool>,
}

impl Offer {
    /// The choice a player at this point gets, if they still get one.
    pub fn within(&self, player: usize, point: Vec2, reach: f32) -> Option<&Choice> {
        let distance = |choice: &&Choice| choice.position.distance(point);
        self.choices
            .iter()
            .filter(|choice| self.taken.get(player) == Some(&false) && distance(choice) < reach)
            .min_by(|a, b| distance(a).total_cmp(&distance(b)))
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Choice {
    pub position: Vec2,
    pub item: Item,
}

/// Something to take, as an index into the balance data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Upgrade(usize),
    Weapon(usize),
    Gadget(usize),
    /// Deposit bottles instead of anything useful.
    Bottles(u32),
    /// Swaps everything in this offer. Whoever takes it may still choose.
    Reroll,
}

/// What is left of a pensioner: everything they had found.
#[derive(Debug, Clone)]
pub struct Urn {
    pub position: Vec2,
    pub owner: usize,
    pub upgrades: Vec<usize>,
}

/// Upgrades by rarity and weight, every one at most once.
pub(crate) fn pick_upgrades(balance: &Balance, rng: &mut Rng, count: usize) -> Vec<Item> {
    let list = &balance.upgrades.list;
    let mut found: Vec<usize> = Vec::new();
    while found.len() < count {
        let left = |rarity: Rarity| {
            let of_rarity = move |(_, upgrade): &(usize, &Upgrade)| upgrade.rarity == rarity;
            let new = |(index, _): &(usize, &Upgrade)| !found.contains(index);
            list.iter().enumerate().filter(of_rarity).filter(new)
        };
        let mut rarities = Vec::new();
        for (rarity, weight) in balance.upgrades.rarity.weights() {
            if left(rarity).next().is_some() {
                rarities.extend((0..weight).map(|_| rarity));
            }
        }
        let Some(rarity) = rng.pick(&rarities) else {
            break;
        };
        let lots: Vec<usize> = left(rarity)
            .flat_map(|(index, upgrade)| (0..upgrade.weight).map(move |_| index))
            .collect();
        let Some(upgrade) = rng.pick(&lots) else {
            break;
        };
        found.push(upgrade);
    }
    found.into_iter().map(Item::Upgrade).collect()
}

/// Medicine is picked up by walking over it.
pub(crate) fn step(world: &mut World) {
    let World {
        balance,
        players,
        pills,
        events,
        ..
    } = world;
    let reach = balance.mission.pickup_radius;
    for (index, player) in players.iter_mut().enumerate() {
        if !player.is_alive() {
            continue;
        }
        pills.retain(|pill| {
            let hurt = player.health < player.loadout.health;
            let taken = hurt && pill.distance(player.position) < reach;
            if taken {
                player.heal(balance.mission.loot.pills_heal);
                player.tally.pills += 1;
                events.push(Event::PillsTaken { player: index });
            }
            !taken
        });
    }
}
