//! Who goes on a run and what they bring along: characters and perks.

use game_data::{Balance, Habit, Upgrade};

use crate::bullets::contact;
use crate::loadout::factor;
use crate::world::{Member, StartError, World};

/// What one player picked before the run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Setup {
    /// ID of the character. Empty for the first one.
    pub character: String,
    /// ID of the weapon to start with. Empty for the character's own.
    pub weapon: String,
    /// ID of the gadget to start with. Empty for the one from the ministry.
    pub gadget: String,
    /// IDs from the care plan. A perk on level 3 is in it three times.
    pub perks: Vec<String>,
}

impl Setup {
    fn character(&self, balance: &Balance) -> Option<usize> {
        if self.character.is_empty() {
            return (!balance.characters.is_empty()).then_some(0);
        }
        let mut characters = balance.characters.iter();
        characters.position(|character| character.id == self.character)
    }

    /// ID of the weapon to start with.
    pub fn start_weapon<'a>(&'a self, balance: &'a Balance) -> &'a str {
        let character = self.character(balance);
        let character = character.and_then(|index| balance.characters.get(index));
        let own = character.and_then(|character| character.weapon.as_deref());
        if self.weapon.is_empty() {
            own.unwrap_or(&balance.pensioner.weapon)
        } else {
            &self.weapon
        }
    }

    /// ID of the gadget to start with.
    pub fn start_gadget<'a>(&'a self, balance: &'a Balance) -> &'a str {
        if self.gadget.is_empty() {
            &balance.pensioner.gadget
        } else {
            &self.gadget
        }
    }

    pub(crate) fn member(&self, balance: &Balance) -> Result<Member, StartError> {
        let start = self.start_weapon(balance);
        let mut weapons = balance.weapons.iter();
        let pocket = self.start_gadget(balance);
        let mut gadgets = balance.gadgets.iter();
        let perks = self.perks.iter().map(|id| {
            let mut perks = balance.perks.list.iter();
            perks.position(|perk| perk.id == *id)
        });
        let perks: Option<Vec<usize>> = perks.collect();
        let mut perks = perks.ok_or(StartError::Unknown)?;
        perks.sort_unstable();
        let mut different = perks.clone();
        different.dedup();
        if different.len() > balance.perks.most_slots {
            return Err(StartError::PerkCount(different.len()));
        }
        Ok(Member {
            character: self.character(balance).ok_or(StartError::Unknown)?,
            weapon: weapons
                .position(|weapon| weapon.id == start)
                .ok_or(StartError::Unknown)?,
            gadget: gadgets
                .position(|gadget| gadget.id == pocket)
                .ok_or(StartError::Unknown)?,
            perks,
            ..Member::default()
        })
    }
}

/// Everything that changes a pensioner: who they are, their care plan, and what they found.
pub(crate) fn effects<'a>(
    balance: &'a Balance,
    character: usize,
    perks: &'a [usize],
    upgrades: &'a [usize],
) -> impl Iterator<Item = &'a Upgrade> {
    let nature = balance.characters.get(character);
    let list = &balance.perks.list;
    let care = list.iter().enumerate().filter_map(|(index, perk)| {
        let level = perks.iter().filter(|own| **own == index).count();
        let level = level.min(perk.levels.len()).checked_sub(1)?;
        Some(&perk.levels.get(level)?.effect)
    });
    let found = upgrades.iter();
    nature
        .map(|character| &character.effect)
        .into_iter()
        .chain(care)
        .chain(found.filter_map(|index| balance.upgrades.list.get(*index)))
}

/// All rules of their own together.
pub(crate) fn habit<'a>(effects: impl Iterator<Item = &'a Upgrade>) -> Habit {
    effects.fold(Habit::default(), |all, effect| all.and(&effect.habit))
}

/// Everyone who can heal others does, and dashes hit whoever is in the way.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let rules = &world.balance.perks;
    let healers: Vec<_> = world
        .players
        .iter()
        .filter(|player| player.is_alive() && player.loadout.habit.aura_heal > 0.0)
        .map(|player| (player.position, player.loadout.habit.aura_heal))
        .collect();
    for (position, amount) in healers {
        for player in &mut world.players {
            if player.position.distance(position) < rules.aura_radius {
                player.heal(amount * seconds);
            }
        }
    }
    for (index, player) in world.players.iter_mut().enumerate() {
        let damage = player.loadout.habit.dash_damage;
        if damage <= 0.0 || player.dash_left <= 0.0 || !player.is_alive() {
            continue;
        }
        let path = player.velocity * seconds;
        for enemy in &mut world.enemies {
            let radius = world.balance.enemies.get(enemy.kind);
            let radius = radius.map_or(0.0, |stats| stats.radius);
            let reach = radius + world.balance.pensioner.radius + rules.dash_reach;
            let start = player.position - path;
            let touched = contact(start, path, enemy.position, reach).is_some();
            if touched && !player.rammed.contains(&enemy.id) {
                player.rammed.push(enemy.id);
                enemy.hurt(damage, Some(index));
                let away = (enemy.position - player.position).direction();
                enemy.velocity += away.unwrap_or(player.aim) * rules.dash_push;
            }
        }
    }
}

/// The best of the team counts, so nobody has to do everything on their own.
pub(crate) fn best(world: &World, percent: fn(&Habit) -> f32) -> f32 {
    let players = world.players.iter();
    let most = players.map(|player| percent(&player.loadout.habit));
    factor(most.fold(0.0, f32::max))
}

#[cfg(test)]
mod tests;
