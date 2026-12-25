//! Who goes to war: characters, and the care plan with everything they get for good.

use serde::Deserialize;

use crate::gear::Upgrade;
use crate::model::{DataError, invalid, not_negative, positive, unique};

/// Rules of its own that something brings along. What it does not mention stays the same.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Habit {
    /// Random upgrades at the start of a run.
    pub start_upgrades: u8,
    /// Choices of weapons at the start of a run.
    pub start_weapon_offers: u8,
    /// More pensioners for the team at the start of a run.
    pub reserves: u8,
    /// More upgrades to choose from in every offer.
    pub extra_choices: u8,
    /// How often per trip the team may swap an offer for another one.
    pub rerolls: u8,
    /// Every offer also has a crate with this many deposit bottles.
    pub crate_bottles: u16,
    /// Upgrades that go straight to the heir instead of into the urn.
    pub kept_upgrades: u8,
    /// Deaths per trip after which the same pensioner gets up again.
    pub free_returns: u8,
    /// Deposit bottles for dying.
    pub death_bottles: u16,
    /// How long someone fights on after their death.
    pub stubborn_seconds: f32,
    /// Bigger and stronger blast when the next pensioner arrives.
    pub arrival_blast_percent: f32,
    /// The next pensioner comes sooner.
    pub respawn_percent: f32,
    /// The bus comes sooner.
    pub bus_percent: f32,
    /// Planting, opening, and calling go faster.
    pub use_percent: f32,
    /// More health from everything that heals.
    pub healing_percent: f32,
    /// Health per second for everyone close by, the owner included.
    pub aura_heal: f32,
    /// More damage to enemies that are close.
    pub close_damage_percent: f32,
    /// More damage while standing still.
    pub steady_damage_percent: f32,
    /// Damage to everyone in the way of a dash.
    pub dash_damage: f32,
    /// The pigeon aims at enemies instead.
    pub pigeon_friend: bool,
    /// More pension points from everything on the ground.
    pub points_percent: f32,
    /// Points fly over from further away.
    pub magnet_percent: f32,
    /// Better cards.
    pub luck_percent: f32,
    /// Projectiles fly faster.
    pub bullet_speed_percent: f32,
    /// More deposit bottles from every run.
    pub bottles_percent: f32,
}

impl Habit {
    /// Two habits at once.
    #[must_use]
    pub fn and(&self, other: &Self) -> Self {
        Self {
            start_upgrades: self.start_upgrades.saturating_add(other.start_upgrades),
            start_weapon_offers: self
                .start_weapon_offers
                .saturating_add(other.start_weapon_offers),
            reserves: self.reserves.saturating_add(other.reserves),
            extra_choices: self.extra_choices.saturating_add(other.extra_choices),
            rerolls: self.rerolls.saturating_add(other.rerolls),
            crate_bottles: self.crate_bottles.saturating_add(other.crate_bottles),
            kept_upgrades: self.kept_upgrades.saturating_add(other.kept_upgrades),
            free_returns: self.free_returns.saturating_add(other.free_returns),
            death_bottles: self.death_bottles.saturating_add(other.death_bottles),
            stubborn_seconds: self.stubborn_seconds + other.stubborn_seconds,
            arrival_blast_percent: self.arrival_blast_percent + other.arrival_blast_percent,
            respawn_percent: self.respawn_percent + other.respawn_percent,
            bus_percent: self.bus_percent + other.bus_percent,
            use_percent: self.use_percent + other.use_percent,
            healing_percent: self.healing_percent + other.healing_percent,
            aura_heal: self.aura_heal + other.aura_heal,
            close_damage_percent: self.close_damage_percent + other.close_damage_percent,
            steady_damage_percent: self.steady_damage_percent + other.steady_damage_percent,
            dash_damage: self.dash_damage + other.dash_damage,
            pigeon_friend: self.pigeon_friend || other.pigeon_friend,
            points_percent: self.points_percent + other.points_percent,
            magnet_percent: self.magnet_percent + other.magnet_percent,
            luck_percent: self.luck_percent + other.luck_percent,
            bullet_speed_percent: self.bullet_speed_percent + other.bullet_speed_percent,
            bottles_percent: self.bottles_percent + other.bottles_percent,
        }
    }

    /// Everything with an amount, by the name that texts use as a placeholder.
    fn numbers(&self) -> [(&'static str, f32); 24] {
        [
            ("start_upgrades", self.start_upgrades.into()),
            ("start_weapon_offers", self.start_weapon_offers.into()),
            ("reserves", self.reserves.into()),
            ("extra_choices", self.extra_choices.into()),
            ("rerolls", self.rerolls.into()),
            ("crate_bottles", self.crate_bottles.into()),
            ("kept_upgrades", self.kept_upgrades.into()),
            ("free_returns", self.free_returns.into()),
            ("death_bottles", self.death_bottles.into()),
            ("stubborn_seconds", self.stubborn_seconds),
            ("arrival_blast_percent", self.arrival_blast_percent),
            ("respawn_percent", self.respawn_percent),
            ("bus_percent", self.bus_percent),
            ("use_percent", self.use_percent),
            ("healing_percent", self.healing_percent),
            ("aura_heal", self.aura_heal),
            ("close_damage_percent", self.close_damage_percent),
            ("steady_damage_percent", self.steady_damage_percent),
            ("dash_damage", self.dash_damage),
            ("points_percent", self.points_percent),
            ("magnet_percent", self.magnet_percent),
            ("luck_percent", self.luck_percent),
            ("bullet_speed_percent", self.bullet_speed_percent),
            ("bottles_percent", self.bottles_percent),
        ]
    }

    pub(crate) fn validate(&self, file: &'static str) -> Result<(), DataError> {
        not_negative(file, &self.numbers())
    }
}

impl Upgrade {
    /// Every amount this changes, by the name that texts use as a placeholder. Texts say what gets
    /// better or worse, so there are no signs.
    pub fn numbers(&self) -> Vec<(&'static str, f32)> {
        self.numbers_of(1)
    }

    /// The same for something that somebody has several times. Effects add up.
    pub fn numbers_of(&self, count: u8) -> Vec<(&'static str, f32)> {
        // Without `..`, so that nobody forgets a new field.
        let Self {
            id: _,
            price: _,
            weight: _,
            most: _,
            damage_percent,
            wounded_damage_percent,
            fire_rate_percent,
            knockback_percent,
            speed_percent,
            dash_cooldown_percent,
            armor_percent,
            blast_percent,
            health,
            regeneration,
            kill_heal,
            slow_percent,
            burn_damage,
            pierce,
            extra_bullets,
            explode_percent,
            critical_chance,
            gnomes,
            dash_blast: _,
            farewell: _,
            rarity: _,
            bounces,
            homing_degrees,
            chain_percent,
            split,
            rear_shots,
            size_percent,
            helpless_damage_percent,
            dash_haste_percent,
            kill_blast_percent,
            fire_spread_percent,
            frenzy_kills,
            dash_puddle_damage,
            hurt_blast_damage,
            extra_lives,
            gadget_cooldown_percent,
            extra_gadgets,
            habit,
        } = self;
        [
            ("damage_percent", *damage_percent),
            ("wounded_damage_percent", *wounded_damage_percent),
            ("fire_rate_percent", *fire_rate_percent),
            ("knockback_percent", *knockback_percent),
            ("speed_percent", *speed_percent),
            ("dash_cooldown_percent", *dash_cooldown_percent),
            ("armor_percent", *armor_percent),
            ("blast_percent", *blast_percent),
            ("health", *health),
            ("regeneration", *regeneration),
            ("kill_heal", *kill_heal),
            ("slow_percent", *slow_percent),
            ("burn_damage", *burn_damage),
            ("pierce", (*pierce).into()),
            ("extra_bullets", (*extra_bullets).into()),
            ("explode_percent", (*explode_percent).into()),
            ("critical_chance", (*critical_chance).into()),
            ("gnomes", (*gnomes).into()),
            ("bounces", (*bounces).into()),
            ("homing_degrees", *homing_degrees),
            ("chain_percent", (*chain_percent).into()),
            ("split", (*split).into()),
            ("rear_shots", (*rear_shots).into()),
            ("size_percent", *size_percent),
            ("helpless_damage_percent", *helpless_damage_percent),
            ("dash_haste_percent", *dash_haste_percent),
            ("kill_blast_percent", (*kill_blast_percent).into()),
            ("fire_spread_percent", (*fire_spread_percent).into()),
            ("frenzy_kills", (*frenzy_kills).into()),
            ("dash_puddle_damage", *dash_puddle_damage),
            ("hurt_blast_damage", *hurt_blast_damage),
            ("extra_lives", (*extra_lives).into()),
            ("gadget_cooldown_percent", *gadget_cooldown_percent),
            ("extra_gadgets", (*extra_gadgets).into()),
        ]
        .into_iter()
        .chain(habit.numbers())
        .filter(|(_, amount)| *amount != 0.0)
        .map(|(name, amount)| {
            let amount = amount * f32::from(count);
            // -100 is half as much, so 50 percent less.
            let share = if amount < 0.0 && name.ends_with("percent") {
                amount / (amount / 100.0 - 1.0)
            } else {
                amount.abs()
            };
            (name, share)
        })
        .collect()
    }

    /// Checks an effect that is not something to find in a crate.
    fn validate_effect(&self, file: &'static str, owner: &str) -> Result<(), DataError> {
        if !self.id.is_empty() || self.price > 0 || self.weight > 0 {
            return Err(invalid(
                file,
                format!("{owner}: an effect has no id, price, or weight"),
            ));
        }
        if self.numbers().iter().any(|(_, amount)| !amount.is_finite()) {
            return Err(invalid(file, format!("{owner}: amounts must be numbers")));
        }
        self.habit.validate(file)
    }
}

/// Someone to play. The heirs look and fight just like them; it runs in the family.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    pub id: String,
    /// Deposit bottles that unlock them. 0 without `earned` is always available.
    #[serde(default)]
    pub price: u32,
    /// Only an assignment or a rank unlocks them.
    #[serde(default)]
    pub earned: bool,
    /// ID of their own weapon. Without one, they get the one from `pensioner.toml`.
    pub weapon: Option<String>,
    /// How they differ from the pensioner in `pensioner.toml`.
    #[serde(default)]
    pub effect: Upgrade,
}

impl Character {
    pub const fn is_free(&self) -> bool {
        self.price == 0 && !self.earned
    }
}

/// The care plan: things a player buys once and then has on every run.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Perks {
    /// Upgrades and weapons in one offer, at most.
    pub most_choices: usize,
    /// "Close" for `close_damage_percent`.
    pub close_distance: f32,
    /// Whoever is slower than this stands still for `steady_damage_percent`.
    pub steady_speed: f32,
    /// How far `aura_heal` reaches.
    pub aura_radius: f32,
    /// How close a dash with `dash_damage` has to pass, and how hard it pushes.
    pub dash_reach: f32,
    pub dash_push: f32,
    #[serde(rename = "perk")]
    pub list: Vec<Perk>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Perk {
    pub id: String,
    /// The number of the rank that opens it, counted from 1. 0 is open from the start.
    #[serde(default)]
    pub rank: usize,
    /// How often it can be bought.
    #[serde(default = "once")]
    pub levels: u8,
    /// Deposit bottles for the first level.
    pub price: u32,
    /// How much more every level costs than the one before.
    #[serde(default)]
    pub growth_percent: u32,
    /// What every level adds.
    pub effect: Upgrade,
}

const fn once() -> u8 {
    1
}

/// Prices end in 0 or 5.
const COIN: u32 = 5;

impl Perk {
    /// Something special that is bought only once.
    pub const fn is_special(&self) -> bool {
        self.levels == 1
    }

    /// Deposit bottles for the next level, when so many are bought already.
    pub fn price_after(&self, bought: u8) -> Option<u32> {
        let grown = (0..bought).fold(self.price, |price, _| {
            price.saturating_add(price.saturating_mul(self.growth_percent) / 100)
        });
        (bought < self.levels).then(|| grown.next_multiple_of(COIN))
    }
}

pub(crate) fn validate_characters(
    characters: &[Character],
    has_weapon: impl Fn(&str) -> bool,
) -> Result<(), DataError> {
    let file = "characters.toml";
    unique(file, characters.iter().map(|item| item.id.as_str()))?;
    if !characters.first().is_some_and(Character::is_free) {
        return Err(invalid(file, "the first character must be free"));
    }
    for character in characters {
        let id = &character.id;
        character.effect.validate_effect(file, id)?;
        if let Some(weapon) = &character.weapon
            && !has_weapon(weapon)
        {
            return Err(invalid(file, format!("{id}: unknown weapon {weapon}")));
        }
        if character.price > 0 && character.earned {
            return Err(invalid(file, format!("{id} is either bought or earned")));
        }
    }
    Ok(())
}

impl Perks {
    pub(crate) fn validate(&self) -> Result<(), DataError> {
        let file = "perks.toml";
        positive(
            file,
            &[
                ("close_distance", self.close_distance),
                ("steady_speed", self.steady_speed),
                ("aura_radius", self.aura_radius),
                ("dash_reach", self.dash_reach),
                ("dash_push", self.dash_push),
            ],
        )?;
        unique(file, self.list.iter().map(|perk| perk.id.as_str()))?;
        for perk in &self.list {
            perk.effect.validate_effect(file, &perk.id)?;
            if perk.levels == 0 || perk.price == 0 || perk.effect == Upgrade::default() {
                return Err(invalid(
                    file,
                    format!("{} has no level, no price, or no effect", perk.id),
                ));
            }
        }
        Ok(())
    }
}
