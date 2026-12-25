//! Which cards every player gets on a new team level, and what happens when they pick one.

use game_data::{Balance, Rarity};

use crate::loadout::factor;
use crate::math::Rng;
use crate::world::{Event, World};
use crate::{Armed, Card, Draft, Hand, Input, Player};

/// Levels a weapon gains from a card that is a reward.
const BONUS_LEVELS: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    WeaponLevel,
    Weapon,
    Upgrade,
}

/// Everything that decides which cards a player can get.
struct Dealer<'a> {
    balance: &'a Balance,
    player: &'a Player,
    is_bonus: bool,
}

/// Picks one of these by their weights.
fn draw<T: Copy>(rng: &mut Rng, lots: &[(T, u32)]) -> Option<T> {
    let all: u32 = lots.iter().map(|(_, weight)| *weight).sum();
    let mut left = u32::try_from(rng.next() % u64::from(all.max(1))).ok()?;
    lots.iter().find_map(|(item, weight)| {
        let here = left < *weight;
        left = left.saturating_sub(*weight);
        here.then_some(*item)
    })
}

/// A weight and this many percent more.
const fn more(weight: u32, percent: u32) -> u32 {
    weight * (100 + percent) / 100 // not-balance: percent
}

impl Dealer<'_> {
    /// Whether this upgrade turns one of the weapons into its super version.
    fn is_needed(&self, id: &str) -> bool {
        let weapons = self.player.armed.iter().filter(|own| !own.evolved);
        let mut weapons = weapons.filter_map(|own| self.balance.weapons.get(own.weapon));
        weapons.any(|weapon| weapon.evolution.as_ref().is_some_and(|new| new.needs == id))
    }

    fn can_evolve(&self, armed: Armed) -> bool {
        let Some(weapon) = self.balance.weapons.get(armed.weapon) else {
            return false;
        };
        let Some(evolution) = weapon.evolution.as_ref() else {
            return false;
        };
        let mut own = self.player.upgrades.iter();
        !armed.evolved
            && armed.level >= weapon.highest_level()
            && own.any(|index| {
                let upgrade = self.balance.upgrades.list.get(*index);
                upgrade.is_some_and(|upgrade| upgrade.id == evolution.needs)
            })
    }

    fn weapon_levels(&self) -> Vec<(Card, u32)> {
        let steps = if self.is_bonus { BONUS_LEVELS } else { 1 };
        let own = self.player.armed.iter();
        own.filter_map(|own| {
            let highest = self.balance.weapons.get(own.weapon)?.highest_level();
            let next = own.level.saturating_add(steps).min(highest);
            (own.level < highest).then_some((Card::WeaponLevel(own.weapon, next), 1))
        })
        .collect()
    }

    fn weapons(&self) -> Vec<(Card, u32)> {
        if self.player.armed.len() >= self.balance.growth.most_weapons {
            return Vec::new();
        }
        let is_new = |weapon: &usize| self.player.armed.iter().all(|own| own.weapon != *weapon);
        let new = (0..self.balance.weapons.len()).filter(is_new);
        new.map(|weapon| (Card::Weapon(weapon), 1)).collect()
    }

    /// Upgrades of this rarity that the player can still take.
    fn upgrades(&self, rarity: Rarity) -> Vec<(Card, u32)> {
        let mut kinds = self.player.upgrades.clone();
        kinds.sort_unstable();
        kinds.dedup();
        let is_full = kinds.len() >= self.balance.growth.most_upgrades;
        let upgrades = &self.balance.upgrades;
        let list = upgrades.list.iter().enumerate();
        list.filter(|(_, upgrade)| upgrade.rarity == rarity)
            .filter_map(|(index, upgrade)| {
                let level = self.player.level_of(index);
                let is_open = level < upgrades.highest_level(upgrade) && (level > 0 || !is_full);
                let wanted = level > 0 || self.is_needed(&upgrade.id);
                let extra = if wanted {
                    self.balance.growth.cards.wanted_percent
                } else {
                    0
                };
                let weight = more(upgrade.weight, extra);
                is_open.then_some((Card::Upgrade(index, level + 1), weight))
            })
            .collect()
    }

    fn draw_upgrade(&self, rng: &mut Rng, dealt: &[Card]) -> Option<Card> {
        let luck = factor(self.player.loadout.habit.luck_percent);
        let luck = crate::tally::whole(luck * 100.0); // not-balance: percent
        let mut rarities = Vec::new();
        for (rarity, weight) in self.balance.upgrades.rarity.weights() {
            let mut lots = self.upgrades(rarity);
            lots.retain(|(card, _)| !dealt.contains(card));
            let weight = match rarity {
                // Rewards are something special.
                Rarity::Common if self.is_bonus => 1,
                Rarity::Common => weight * 100, // not-balance: percent
                Rarity::Rare | Rarity::Legendary => weight * luck,
            };
            if !lots.is_empty() {
                rarities.push((lots, weight));
            }
        }
        let places: Vec<(usize, u32)> = rarities
            .iter()
            .enumerate()
            .map(|(place, (_, weight))| (place, *weight))
            .collect();
        let place = draw(rng, &places)?;
        draw(rng, &rarities.get(place)?.0)
    }

    fn draw_kind(&self, rng: &mut Rng, kind: Kind, dealt: &[Card]) -> Option<Card> {
        let mut lots = match kind {
            Kind::WeaponLevel => self.weapon_levels(),
            Kind::Weapon => self.weapons(),
            Kind::Upgrade => return self.draw_upgrade(rng, dealt),
        };
        lots.retain(|(card, _)| !dealt.contains(card));
        draw(rng, &lots)
    }

    /// Cards for one player. The ones in `old` only come again when nothing else is left.
    fn deal(&self, rng: &mut Rng, old: &[Card]) -> Vec<Card> {
        let rules = &self.balance.growth.cards;
        let extra = usize::from(self.player.loadout.habit.extra_choices);
        let most = self.balance.perks.most_choices.max(rules.count);
        let count = (rules.count + extra).min(most);
        let ready = self
            .player
            .armed
            .iter()
            .filter(|own| self.can_evolve(**own));
        let mut cards: Vec<Card> = ready
            .map(|own| Card::Evolution(own.weapon))
            .take(count)
            .collect();
        let mut dealt: Vec<Card> = old.to_vec();
        if self.player.armed.len() < rules.weapons_wanted && cards.len() < count {
            cards.extend(self.draw_kind(rng, Kind::Weapon, &dealt));
        }
        dealt.extend(&cards);
        let all = [
            (Kind::WeaponLevel, rules.weapon_level),
            (Kind::Weapon, rules.weapon),
            (Kind::Upgrade, rules.upgrade),
        ];
        let mut kinds = all.to_vec();
        while cards.len() < count {
            let Some(kind) = draw(rng, &kinds) else {
                if dealt.len() == cards.len() {
                    break;
                }
                // Everything new is gone.
                dealt.clone_from(&cards);
                kinds = all.to_vec();
                continue;
            };
            if let Some(card) = self.draw_kind(rng, kind, &dealt) {
                cards.push(card);
                dealt.push(card);
            } else {
                kinds.retain(|(other, _)| *other != kind);
            }
        }
        let rest = [Card::Heal, Card::Bottles(rules.bottles)];
        let missing = count.saturating_sub(cards.len());
        cards.extend(rest.into_iter().take(missing));
        cards
    }

    /// How much a card helps, for whoever does not decide in time.
    fn worth(&self, card: Card) -> u32 {
        let few = self.player.armed.len() < self.balance.growth.cards.weapons_wanted;
        match card {
            Card::Evolution(_) => 100,    // not-balance: an order, not an amount
            Card::Weapon(_) if few => 80, // not-balance: see above
            Card::WeaponLevel(_, level) => 60 + u32::from(level), // not-balance: see above
            Card::Weapon(_) => 58,        // not-balance: see above
            Card::Upgrade(index, level) => {
                let upgrade = self.balance.upgrades.list.get(index);
                let needed = upgrade.is_some_and(|upgrade| self.is_needed(&upgrade.id));
                let rarity = upgrade.map_or(Rarity::Common, |upgrade| upgrade.rarity);
                match rarity {
                    _ if needed && level == 1 => 70, // not-balance: see above
                    Rarity::Legendary => 65,         // not-balance: see above
                    Rarity::Rare => 59,              // not-balance: see above
                    Rarity::Common => 40,            // not-balance: see above
                }
            }
            Card::Heal => 2,
            Card::Bottles(_) => 1,
        }
    }

    fn advice(&self, cards: &[Card]) -> usize {
        let cards = cards.iter().enumerate().rev();
        let best = cards.max_by_key(|(_, card)| self.worth(**card));
        best.map_or(0, |(place, _)| place)
    }
}

fn open(world: &mut World, reward: Option<u32>) -> Draft {
    let rules = &world.balance.growth.cards;
    let is_bonus = reward.is_none();
    let mut hands = Vec::new();
    for player in &world.players {
        let dealer = Dealer {
            balance: &world.balance,
            player,
            is_bonus,
        };
        hands.push(Hand {
            cards: dealer.deal(&mut world.rng, &[]),
            picked: None,
            rerolls: player.rerolls,
        });
    }
    if let Some(level) = reward {
        world.events.push(Event::LevelUp { level });
    }
    Draft {
        level: reward.unwrap_or(world.level.number),
        left: rules.pick_seconds,
        hands,
        is_bonus,
        fresh: rules.read_seconds,
    }
}

/// Everyone gets what they picked.
fn hand_out(world: &mut World, draft: &Draft) {
    let rules = &world.balance.growth.cards;
    for (index, (player, hand)) in world.players.iter_mut().zip(&draft.hands).enumerate() {
        let card = hand.picked.and_then(|place| hand.cards.get(place));
        let Some(card) = card.copied() else {
            continue;
        };
        player.take(&world.balance, card);
        player.protection = player.protection.max(rules.protection_seconds);
        match card {
            Card::Bottles(bottles) => world.score.bottles += bottles,
            Card::Evolution(weapon) => world.events.push(Event::Evolved {
                player: index,
                weapon,
            }),
            _ => {}
        }
    }
}

/// Handles the cards. Says whether the world waits for them.
pub(crate) fn step(world: &mut World, inputs: &[Input], seconds: f32) -> bool {
    if world.draft.is_none() {
        let Some(reward) = world.due.pop_front() else {
            return false;
        };
        world.draft = Some(open(world, reward));
    }
    let Some(mut draft) = world.draft.take() else {
        return false;
    };
    draft.fresh = (draft.fresh - seconds).max(0.0);
    if world.players.len() > 1 {
        draft.left = (draft.left - seconds).max(0.0);
    }
    for (index, hand) in draft.hands.iter_mut().enumerate() {
        let input = inputs.get(index).copied().unwrap_or_default();
        let Some(player) = world.players.get_mut(index) else {
            continue;
        };
        let swaps = input.reroll && !player.swapping && hand.rerolls > 0;
        player.swapping = input.reroll;
        if hand.picked.is_some() || draft.fresh > 0.0 {
            continue;
        }
        if swaps {
            player.rerolls = player.rerolls.saturating_sub(1);
        }
        let dealer = Dealer {
            balance: &world.balance,
            player,
            is_bonus: draft.is_bonus,
        };
        if swaps {
            hand.cards = dealer.deal(&mut world.rng, &hand.cards);
            hand.rerolls = dealer.player.rerolls;
            continue;
        }
        let pick = input.pick.map(usize::from);
        hand.picked = pick.filter(|pick| *pick < hand.cards.len());
        if hand.picked.is_none() && draft.left <= 0.0 {
            hand.picked = Some(dealer.advice(&hand.cards));
        }
    }
    if draft.hands.iter().any(|hand| hand.picked.is_none()) {
        world.draft = Some(draft);
        return true;
    }
    hand_out(world, &draft);
    if let Some(reward) = world.due.pop_front() {
        world.draft = Some(open(world, reward));
    } else {
        world.events.push(Event::CardsPicked);
    }
    true
}

impl World {
    /// The card that would help this player most.
    pub fn advice(&self, player: usize) -> Option<usize> {
        let hand = self.draft.as_ref()?.hands.get(player)?;
        let dealer = Dealer {
            balance: &self.balance,
            player: self.players.get(player)?,
            is_bonus: false,
        };
        (!hand.cards.is_empty()).then(|| dealer.advice(&hand.cards))
    }
}
