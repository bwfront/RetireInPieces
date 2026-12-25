use game_data::Balance;

use crate::loadout::factor;
use crate::targets::Force;
use crate::world::{Event, MAX_PLAYERS, Member, World};
use crate::{
    Armed, Arms, Card, Gun, Loadout, Puddle, Tally, Town, Vec2, arms, blasts, gadgets, people,
};

/// What one player wants to do in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one for each button, held or not"
)]
pub struct Input {
    pub movement: Vec2,
    /// Where to aim the first weapon. Without a direction, it finds somebody on its own.
    pub aim: Vec2,
    pub dash: bool,
    /// Held while planting, opening, or calling.
    pub interact: bool,
    /// Throws the gadget.
    pub gadget: bool,
    /// The card to pick while the world waits.
    pub pick: Option<u8>,
    /// Swaps the cards while the world waits.
    pub reroll: bool,
}

impl Input {
    /// Inputs may come from other computers, so nothing in them is trusted.
    pub(crate) fn sanitized(self) -> Self {
        let usable = |v: Vec2| {
            if v.length().is_finite() {
                v
            } else {
                Vec2::ZERO
            }
        };
        Self {
            movement: usable(self.movement).limited(1.0),
            aim: usable(self.aim),
            ..self
        }
    }
}

/// Whether someone is in the fight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Life {
    Alive,
    /// The next pensioner arrives in this many seconds.
    Waiting(f32),
    /// Nobody is left for this player.
    Out,
}

#[derive(Debug, Clone)]
pub struct Player {
    pub position: Vec2,
    pub velocity: Vec2,
    /// Always has length 1.
    pub aim: Vec2,
    pub health: f32,
    pub life: Life,
    /// How many pensioners this player has used up so far.
    pub generation: u32,
    /// Index into the characters of the balance data. It runs in the family.
    pub character: usize,
    /// Indexes into the perks of the balance data, once per level.
    pub perks: Vec<usize>,
    /// What this player did on this trip.
    pub tally: Tally,
    /// Indexes into the upgrades of the balance data, once per level. The heirs keep them.
    pub upgrades: Vec<usize>,
    /// Follows from the weapons and the upgrades.
    pub loadout: Loadout,
    /// Every weapon that fires on its own, in the order they were found. The first one is in the
    /// hands. The heirs keep them.
    pub armed: Vec<Armed>,
    /// What each of them is doing.
    pub guns: Vec<Gun>,
    /// The first weapon, from 0 (still) to 1 (fires).
    pub spin: f32,
    pub firing: bool,
    pub interacting: bool,
    pub protection: f32,
    pub dash_left: f32,
    pub dash_cooldown: f32,
    dash_direction: Vec2,
    /// Leaf blowers push people around. Lasts one tick.
    pub(crate) wind: Vec2,
    /// The gadget, and everything that builds up in a fight.
    pub arms: Arms,
    /// Deaths left on this trip after which the same pensioner gets up again.
    pub returns: u8,
    /// Where the same pensioner gets up again instead of sending an heir.
    pub(crate) grave: Option<Vec2>,
    /// Already dead, but fights on for this many seconds.
    pub stubborn: Option<f32>,
    /// IDs of the enemies this dash already hit.
    pub(crate) rammed: Vec<u32>,
    /// How often the player may still swap cards, and whether the button is still down.
    pub(crate) rerolls: u8,
    pub(crate) swapping: bool,
}

impl Player {
    pub(crate) fn new(balance: &Balance, member: &Member, position: Vec2) -> Option<Self> {
        let Member {
            character,
            weapon,
            ref perks,
            ref upgrades,
            generation,
            gadget,
        } = *member;
        let effects: Vec<_> = people::effects(balance, character, perks, upgrades).collect();
        let armed = vec![Armed::new(weapon)];
        let loadout = Loadout::new(balance, &armed, &effects)?;
        Some(Self {
            armed,
            guns: vec![Gun::default()],
            rerolls: balance
                .growth
                .cards
                .rerolls
                .saturating_add(loadout.habit.rerolls),
            swapping: false,
            position,
            velocity: Vec2::ZERO,
            aim: Vec2::AHEAD,
            health: loadout.health,
            life: Life::Alive,
            generation,
            character,
            perks: perks.clone(),
            tally: Tally::default(),
            upgrades: upgrades.clone(),
            returns: loadout.habit.free_returns,
            loadout,
            spin: 0.0,
            firing: false,
            interacting: false,
            protection: balance.pensioner.arrival_protection_seconds,
            dash_left: 0.0,
            dash_cooldown: 0.0,
            dash_direction: Vec2::ZERO,
            wind: Vec2::ZERO,
            arms: Arms::new(gadget),
            grave: None,
            stubborn: None,
            rammed: Vec::new(),
        })
    }

    pub fn is_alive(&self) -> bool {
        self.life == Life::Alive
    }

    /// Adds upgrades. For tests.
    #[cfg(test)]
    pub(crate) fn equip(&mut self, balance: &Balance, upgrades: &[usize]) {
        self.upgrades.extend_from_slice(upgrades);
        self.refresh(balance);
    }

    /// Has these weapons and nothing else. For tests.
    #[cfg(test)]
    pub(crate) fn arm(&mut self, balance: &Balance, armed: &[Armed]) {
        self.armed = armed.to_vec();
        self.refresh(balance);
    }

    /// Index of the weapon in the hands.
    pub fn weapon(&self) -> usize {
        self.armed.first().map_or(0, |armed| armed.weapon)
    }

    /// Which level this upgrade has. 0 for none.
    pub fn level_of(&self, upgrade: usize) -> u8 {
        let own = self.upgrades.iter().filter(|own| **own == upgrade);
        u8::try_from(own.count()).unwrap_or(u8::MAX)
    }

    /// Everything a card says about the player happens.
    pub(crate) fn take(&mut self, balance: &Balance, card: Card) {
        match card {
            Card::Weapon(weapon) => self.armed.push(Armed::new(weapon)),
            Card::WeaponLevel(weapon, level) => {
                for armed in self.armed.iter_mut().filter(|own| own.weapon == weapon) {
                    armed.level = level;
                }
            }
            Card::Evolution(weapon) => {
                for armed in self.armed.iter_mut().filter(|own| own.weapon == weapon) {
                    armed.evolved = true;
                }
            }
            Card::Upgrade(upgrade, level) => {
                let missing = level.saturating_sub(self.level_of(upgrade));
                self.upgrades.extend((0..missing).map(|_| upgrade));
                self.tally.upgrades += 1;
            }
            Card::Heal => self.heal(balance.growth.cards.heal),
            // The team keeps them.
            Card::Bottles(_) => {}
        }
        self.refresh(balance);
    }

    fn refresh(&mut self, balance: &Balance) {
        let effects: Vec<_> =
            people::effects(balance, self.character, &self.perks, &self.upgrades).collect();
        let Some(loadout) = Loadout::new(balance, &self.armed, &effects) else {
            return;
        };
        // More health arrives filled.
        if self.stubborn.is_none() {
            self.health += (loadout.health - self.loadout.health).max(0.0);
        }
        self.guns.resize_with(self.armed.len(), Gun::default);
        self.loadout = loadout;
    }

    pub(crate) fn heal(&mut self, amount: f32) {
        if self.is_alive() && self.stubborn.is_none() {
            let amount = amount * factor(self.loadout.habit.healing_percent);
            self.health = (self.health + amount).min(self.loadout.health);
        }
    }

    /// What is left for the next one who arrives.
    pub(crate) fn member(&self) -> Member {
        let same = self.is_alive() || self.grave.is_some();
        Member {
            generation: self.generation + u32::from(!same),
            character: self.character,
            weapon: self.weapon(),
            perks: self.perks.clone(),
            upgrades: self.upgrades.clone(),
            gadget: self.arms.gadget,
        }
    }

    /// The next one takes over everything, or the same one gets up again.
    fn arrive(&mut self, balance: &Balance, position: Vec2) {
        self.generation = self.member().generation;
        self.position = position;
        self.velocity = Vec2::ZERO;
        self.health = self.loadout.health;
        self.life = Life::Alive;
        self.protection = balance.pensioner.arrival_protection_seconds;
        self.dash_left = 0.0;
        self.dash_cooldown = 0.0;
        self.grave = None;
        self.arms = Arms::new(self.arms.gadget);
    }

    /// Returns whether a dash started and whether one ended.
    fn walk(&mut self, balance: &Balance, town: &Town, input: Input, seconds: f32) -> (bool, bool) {
        let stats = &balance.pensioner;
        self.dash_cooldown = (self.dash_cooldown - seconds).max(0.0);
        let dashed = input.dash && self.dash_cooldown <= 0.0;
        if dashed {
            self.dash_direction = input.movement.direction().unwrap_or(self.aim);
            self.dash_left = stats.dash_seconds;
            self.dash_cooldown = self.loadout.dash_cooldown;
            self.rammed.clear();
            self.tally.dashes += 1;
        }
        let mut ended = false;
        if self.dash_left > 0.0 {
            self.dash_left -= seconds;
            ended = self.dash_left <= 0.0;
            self.velocity = self.dash_direction * stats.dash_speed;
        } else {
            let wanted = input.movement * self.loadout.speed;
            self.velocity = self.velocity.approach(wanted, stats.acceleration * seconds);
        }
        let push = if self.dash_left > 0.0 {
            Vec2::ZERO
        } else {
            self.wind
        };
        self.wind = Vec2::ZERO;
        let target = self.position + (self.velocity + push) * seconds;
        let target = town.keep_free(target, stats.radius);
        self.tally.meters += target.distance(self.position);
        self.position = target;
        (dashed, ended)
    }
}

/// Players line up next to each other.
pub(crate) fn start_position(balance: &Balance, town: &Town, index: usize, count: usize) -> Vec2 {
    let slot = |value: usize| u8::try_from(value.min(MAX_PLAYERS)).map_or(0.0, f32::from);
    let shift = (slot(count) - 1.0).mul_add(-0.5, slot(index));
    let gap = balance.pensioner.radius.mul_add(2.0, 0.5);
    town.start() + Vec2::new(shift * gap, 0.0)
}

/// The next pensioner joins a teammate, or gets off the taxi a little away from the grave.
fn arrival(world: &World, index: usize) -> Vec2 {
    let dead = world.players.get(index);
    let radius = world.balance.pensioner.radius;
    if let Some(grave) = dead.and_then(|player| player.grave) {
        return world.town.keep_free(grave, radius);
    }
    let grave = dead.map_or(Vec2::ZERO, |player| player.position);
    let friend = world
        .players
        .iter()
        .filter(|player| player.is_alive())
        .map(|player| player.position)
        .min_by(|a, b| a.distance(grave).total_cmp(&b.distance(grave)));
    if let Some(friend) = friend {
        return world
            .town
            .keep_free(friend + Vec2::new(radius * 2.0, 0.0), radius);
    }
    let home = (world.town.start() - grave)
        .direction()
        .unwrap_or(Vec2::AHEAD);
    let eighth = std::f32::consts::FRAC_PI_4;
    // The closest direction to home from which the grave can be reached.
    [0.0, 1.0, -1.0, 2.0, -2.0]
        .into_iter()
        .map(|turn| grave + home.rotated(turn * eighth) * world.balance.rules.respawn_distance)
        .find(|point| !world.town.is_blocked(*point, 1.0))
        .unwrap_or_else(|| world.town.keep_free(grave, radius))
}

fn arrive(world: &mut World, seconds: f32) {
    for index in 0..world.players.len() {
        let Some(Life::Waiting(left)) = world.players.get(index).map(|player| player.life) else {
            continue;
        };
        let position = arrival(world, index);
        let growth = factor(world.stage().health_percent);
        let Some(player) = world.players.get_mut(index) else {
            continue;
        };
        if left > seconds {
            player.life = Life::Waiting(left - seconds);
        } else {
            player.arrive(&world.balance, position);
            world.events.push(Event::PlayerArrived { player: index });
            let rules = &world.balance.rules;
            let power = factor(player.loadout.habit.arrival_blast_percent);
            let blast = blasts::Blast {
                position,
                radius: rules.arrival_blast_radius * power.sqrt(),
                // It has to make room later on, too.
                damage: rules.arrival_blast_damage * power * growth,
                owner: Some(index),
            };
            blast.hit(&mut world.enemies, &mut world.events);
        }
    }
}

pub(crate) fn step(world: &mut World, inputs: &[Input], seconds: f32) {
    arrive(world, seconds);
    let World {
        balance,
        town,
        players,
        enemies,
        events,
        ..
    } = world;
    let combo = &balance.upgrades.combo;
    let mut throwing = Vec::new();
    let mut spills = Vec::new();
    for (index, player) in players.iter_mut().enumerate() {
        if !player.is_alive() {
            continue;
        }
        let input = inputs.get(index).copied().unwrap_or_default().sanitized();
        player.protection = (player.protection - seconds).max(0.0);
        player.heal(player.loadout.regeneration * seconds);
        player.stubborn = player.stubborn.map(|left| left - seconds);
        player.interacting = input.interact;
        let ahead = input.movement.direction().filter(|_| !player.firing);
        player.aim = input.aim.direction().or(ahead).unwrap_or(player.aim);
        let (dashed, ended) = player.walk(balance, town, input, seconds);
        if let Some(gadget) = balance.gadgets.get(player.arms.gadget) {
            player.arms.rest(&player.loadout.tricks, gadget, seconds);
        }
        if input.gadget && player.arms.stock > 0 {
            throwing.push(index);
        }
        if dashed {
            player.arms.haste = combo.haste_seconds;
            events.push(Event::Dashed { player: index });
        }
        let gap = player.position.distance(player.arms.spilled);
        if player.dash_left > 0.0
            && player.loadout.tricks.dash_puddle > 0.0
            && gap > combo.dash_puddle_radius * 0.5
        {
            player.arms.spilled = player.position;
            let force = Force {
                owner: index,
                weapon: None,
                critical: false,
                damage: player.loadout.tricks.dash_puddle,
                knockback: 0.0,
                glue: player.loadout.glue,
                burn: player.loadout.weapon.burn_damage,
                stun: 0.0,
                mean: player.loadout.tricks.mean,
            };
            let radius = combo.dash_puddle_radius;
            let puddle = Puddle::new(player.position, radius, force);
            spills.push(puddle.lasting(combo.dash_puddle_seconds));
        }
        if player.arms.snapped {
            player.arms.snapped = false;
            player.arms.temper = combo.hurt_blast_cooldown;
            let damage = player.loadout.tricks.hurt_blast;
            let blast = arms::outburst(player, index, combo.hurt_blast_radius, damage);
            blast.hit(enemies, events);
            for enemy in enemies.iter_mut() {
                let offset = enemy.position - blast.position;
                if offset.length() < blast.radius {
                    enemy.velocity += offset.limited(1.0) * combo.hurt_blast_push;
                }
            }
        }
        if ended && player.loadout.dash_blast {
            let upgrades = &balance.upgrades;
            let blast = blasts::Blast {
                position: player.position,
                radius: upgrades.dash_blast_radius * player.loadout.blast_factor.sqrt(),
                damage: upgrades.dash_blast_damage * player.loadout.blast_factor,
                owner: Some(index),
            };
            blast.hit(enemies, events);
        }
    }
    for puddle in spills {
        puddle.pour(world);
    }
    for index in throwing {
        gadgets::throw(world, index);
    }
}

/// Damages a player and reports it. Dashing and new pensioners are protected.
pub(crate) fn hurt(player: &mut Player, index: usize, damage: f32, events: &mut Vec<Event>) {
    let safe = player.protection > 0.0 || player.dash_left > 0.0 || player.stubborn.is_some();
    if player.is_alive() && !safe {
        let damage = damage * player.loadout.toughness;
        player.health -= damage;
        player.tally.damage_taken += damage;
        events.push(Event::PlayerHurt { player: index });
        if player.loadout.tricks.hurt_blast > 0.0 && player.arms.temper <= 0.0 {
            player.arms.snapped = true;
            player.arms.temper = f32::MAX;
        }
    }
}

/// Buries the dead.
pub(crate) fn bury(world: &mut World) {
    let mut farewells = Vec::new();
    for (index, player) in world.players.iter_mut().enumerate() {
        if !player.is_alive() || player.health > 0.0 {
            continue;
        }
        let combo = &world.balance.upgrades.combo;
        let refusal = player.stubborn.is_none().then_some(());
        if let Some(blast) = refusal.and_then(|()| arms::refuse(player, index, combo)) {
            world.events.push(Event::Refused { player: index });
            farewells.push(blast);
            continue;
        }
        player.health = 0.0;
        let habit = &player.loadout.habit;
        match player.stubborn {
            None if habit.stubborn_seconds > 0.0 => {
                player.stubborn = Some(habit.stubborn_seconds);
                world.events.push(Event::LastStand { player: index });
                continue;
            }
            Some(left) if left > 0.0 => continue,
            _ => player.stubborn = None,
        }
        player.firing = false;
        player.interacting = false;
        player.spin = 0.0;
        player.velocity = Vec2::ZERO;
        player.grave = (player.returns > 0).then_some(player.position);
        let wait = world.balance.rules.respawn_seconds / factor(habit.respawn_percent);
        player.life = if player.grave.is_some() {
            player.returns -= 1;
            Life::Waiting(wait)
        } else if world.reserves > 0 {
            world.reserves -= 1;
            Life::Waiting(wait)
        } else {
            Life::Out
        };
        player.tally.die();
        world.score.bottles += u32::from(habit.death_bottles);
        world.score.deaths += 1;
        world.score.pension_saved += world.balance.rules.pension_saved;
        world.events.push(Event::PlayerDied {
            player: index,
            position: player.position,
        });
        if player.loadout.farewell {
            let upgrades = &world.balance.upgrades;
            farewells.push(blasts::Blast {
                position: player.position,
                radius: upgrades.farewell_radius * player.loadout.blast_factor.sqrt(),
                damage: upgrades.farewell_damage * player.loadout.blast_factor,
                owner: Some(index),
            });
        }
    }
    for blast in farewells {
        blast.hit(&mut world.enemies, &mut world.events);
    }
}

/// More pensioners for the team. Players without one get theirs first.
pub(crate) fn recruit(world: &mut World, count: u32) {
    world.reserves += count;
    for player in &mut world.players {
        if player.life == Life::Out && world.reserves > 0 {
            world.reserves -= 1;
            player.life = Life::Waiting(world.balance.rules.respawn_seconds);
        }
    }
}

impl World {
    /// Where the next pensioner of this player will land, as long as one is on the way. It may
    /// still move with the teammate they join.
    pub fn landing_place(&self, index: usize) -> Option<Vec2> {
        let player = self.players.get(index)?;
        matches!(player.life, Life::Waiting(_)).then(|| arrival(self, index))
    }
}
