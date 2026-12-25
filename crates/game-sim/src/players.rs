use game_data::Balance;

use crate::loadout::factor;
use crate::targets::Force;
use crate::world::{Event, MAX_PLAYERS, Member, World};
use crate::{
    Armed, Arms, Loadout, Puddle, Tally, Town, Urn, Vec2, arms, blasts, gadgets, people, swings,
};

/// What one player wants to do in one tick.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "one for each button, held or not"
)]
pub struct Input {
    pub movement: Vec2,
    /// Where to aim. Without a direction, the pensioner looks where they walk.
    pub aim: Vec2,
    pub fire: bool,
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
    fn sanitized(self) -> Self {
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
    /// Indexes into the upgrades of the balance data. Lost at death until the urn is found.
    pub upgrades: Vec<usize>,
    /// Follows from the weapon and the upgrades.
    pub loadout: Loadout,
    /// Index into the weapons of the balance data. The heirs keep it.
    pub weapon: usize,
    /// Every weapon that fires on its own, in the order they were found.
    pub armed: Vec<Armed>,
    /// From 0 (still) to 1 (fires).
    pub spin: f32,
    pub firing: bool,
    pub interacting: bool,
    /// The button went down in this tick.
    pub(crate) pressed: bool,
    pub protection: f32,
    pub dash_left: f32,
    pub dash_cooldown: f32,
    dash_direction: Vec2,
    shot_delay: f32,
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
        let loadout = Loadout::new(balance, balance.weapons.get(weapon)?, &effects);
        Some(Self {
            armed: vec![Armed {
                weapon,
                level: 1,
                evolved: false,
            }],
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
            weapon,
            spin: 0.0,
            firing: false,
            interacting: false,
            pressed: false,
            protection: balance.pensioner.arrival_protection_seconds,
            dash_left: 0.0,
            dash_cooldown: 0.0,
            dash_direction: Vec2::ZERO,
            shot_delay: 0.0,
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

    /// Adds upgrades. More health arrives filled.
    pub(crate) fn equip(&mut self, balance: &Balance, upgrades: &[usize]) {
        self.upgrades.extend_from_slice(upgrades);
        self.refresh(balance);
    }

    /// Swaps the weapon. It starts cold.
    pub(crate) fn arm(&mut self, balance: &Balance, weapon: usize) {
        self.weapon = weapon;
        self.spin = 0.0;
        self.refresh(balance);
    }

    /// What came back can be thrown again at once.
    pub(crate) const fn reload(&mut self) {
        self.shot_delay = 0.0;
    }

    fn refresh(&mut self, balance: &Balance) {
        let Some(weapon) = balance.weapons.get(self.weapon) else {
            return;
        };
        let effects: Vec<_> =
            people::effects(balance, self.character, &self.perks, &self.upgrades).collect();
        let loadout = Loadout::new(balance, weapon, &effects);
        if self.stubborn.is_none() {
            self.health += (loadout.health - self.loadout.health).max(0.0);
        }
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
            weapon: self.weapon,
            perks: self.perks.clone(),
            upgrades: self.upgrades.clone(),
            gadget: self.arms.gadget,
        }
    }

    fn arrive(&mut self, balance: &Balance, position: Vec2) {
        if let Some(heir) = Self::new(balance, &self.member(), position) {
            *self = Self {
                aim: self.aim,
                tally: std::mem::take(&mut self.tally),
                returns: self.returns,
                ..heir
            };
        }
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
            let factor = if self.firing {
                stats.firing_speed_factor
            } else {
                1.0
            };
            let wanted = input.movement * (self.loadout.speed * factor);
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

    /// Spins the weapon up or down and says whether it is time for a shot.
    fn pull_trigger(&mut self, balance: &Balance, trigger: bool, seconds: f32) -> bool {
        let combo = &balance.upgrades.combo;
        let quick = seconds * self.arms.pace(&self.loadout.tricks, combo);
        let weapon = &self.loadout.weapon;
        if weapon.charge_seconds > 0.0 {
            self.firing = trigger;
            self.spin = self.arms.charge;
            self.shot_delay = (self.shot_delay - quick).max(0.0);
            if self.shot_delay > 0.0 {
                return false;
            }
            let least = balance.mechanics.charge_least_percent / 100.0; // not-balance: percent
            let step = quick / weapon.charge_seconds;
            let shoots = self.arms.charge_up(trigger, least, step);
            if shoots {
                self.shot_delay = weapon.shots_per_second.recip();
            }
            return shoots;
        }
        self.arms.power = 1.0;
        let change = seconds / weapon.spin_up_seconds;
        self.spin = if trigger {
            (self.spin + change).min(1.0)
        } else {
            (self.spin - change).max(0.0)
        };
        self.firing = trigger && self.spin >= 1.0;
        self.shot_delay = (self.shot_delay - quick).max(-quick);
        let shoots = self.firing && self.shot_delay <= 0.0;
        if shoots {
            self.shot_delay += weapon.shots_per_second.recip();
        }
        shoots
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
                damage: rules.arrival_blast_damage * power,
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
        bullets,
        rng,
        events,
        ..
    } = world;
    let combo = &balance.upgrades.combo;
    let mut swinging = Vec::new();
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
        player.pressed = input.interact && !player.interacting;
        player.interacting = input.interact;
        if let Some(aim) = input.aim.direction().or_else(|| input.movement.direction()) {
            player.aim = aim;
        }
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
        if player.pull_trigger(balance, input.fire && !input.interact, seconds) {
            events.push(Event::Shot { player: index });
            if player.loadout.weapon.arc_degrees > 0.0 {
                swinging.push(index);
            } else {
                bullets.extend(player.shoot(balance, index, town, rng));
            }
        }
    }
    for puddle in spills {
        puddle.pour(world);
    }
    for index in throwing {
        gadgets::throw(world, index);
    }
    for index in swinging {
        swings::swing(world, index);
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

/// Buries the dead. Their upgrades stay behind in an urn.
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
        let kept = usize::from(habit.kept_upgrades).min(player.upgrades.len());
        let upgrades = player.upgrades.split_off(kept);
        if !upgrades.is_empty() {
            world.urns.push(Urn {
                position: player.position,
                owner: index,
                upgrades,
            });
        }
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
