use game_data::{Balance, Rarity, Upgrade};

use crate::Vec2;
use crate::director::player_factor;
use crate::loadout::factor;
use crate::math::Rng;
use crate::world::{Event, World};

/// Distance between the choices, so nobody takes two at once.
const GAP: f32 = 3.6; // not-balance: must exceed the pickup radius
/// Upgrades and weapons in an offer, as long as nothing in the care plan changes it.
const CHOICES: usize = 3; // not-balance: as many as fit on the screen
/// How many gaps to look around for a place where all choices fit in a row.
const SEARCH: i16 = 4; // not-balance: search effort

/// Upgrades on the ground. Everyone may take one of them.
#[derive(Debug, Clone)]
pub struct Offer {
    pub choices: Vec<Choice>,
    /// Which players already took theirs.
    pub taken: Vec<bool>,
    /// Seconds until it can be taken, so nobody grabs one by accident.
    pub(crate) fresh: f32,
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

/// What lies in an offer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Goods {
    Upgrades,
    Weapons,
    /// Upgrades and maybe a weapon.
    Mixed,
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

/// Gadgets that not everyone carries already, every one at most once.
fn pick_gadgets(world: &mut World, count: usize) -> Vec<Item> {
    let carried = |gadget: usize| {
        let mut players = world.players.iter();
        players.all(|player| player.arms.gadget == gadget)
    };
    let mut lots: Vec<usize> = (0..world.balance.gadgets.len())
        .filter(|gadget| !carried(*gadget))
        .collect();
    let mut found = Vec::new();
    while let Some(gadget) = world.rng.pick(&lots).filter(|_| found.len() < count) {
        lots.retain(|other| *other != gadget);
        found.push(Item::Gadget(gadget));
    }
    found
}

/// Weapons that not everyone carries already, every one at most once.
fn pick_weapons(world: &mut World, count: usize) -> Vec<Item> {
    let carried = |weapon: usize| world.players.iter().all(|player| player.weapon == weapon);
    let mut lots: Vec<usize> = (0..world.balance.weapons.len())
        .filter(|weapon| !carried(*weapon))
        .collect();
    let mut found = Vec::new();
    while let Some(weapon) = world.rng.pick(&lots).filter(|_| found.len() < count) {
        lots.retain(|other| *other != weapon);
        found.push(Item::Weapon(weapon));
    }
    found
}

/// The closest place for a tidy row, away from walls and other choices.
fn find_row(world: &World, center: Vec2, places: &[Vec2]) -> Vec2 {
    let steps = -SEARCH..=SEARCH;
    let around = steps
        .clone()
        .flat_map(|x| steps.clone().map(move |y| (x, y)));
    let fits = |row: &Vec2| {
        places.iter().all(|shift| {
            let place = *row + *shift;
            let mut others = world.offers.iter().flat_map(|offer| &offer.choices);
            !world.town.is_blocked(place, 1.0)
                && world.town.is_clear(center, place, 0.5)
                && others.all(|other| other.position.distance(place) >= GAP)
        })
    };
    around
        .map(|(x, y)| center + Vec2::new(f32::from(x), f32::from(y)) * (GAP * 0.5))
        .filter(fits)
        .min_by(|a, b| a.distance(center).total_cmp(&b.distance(center)))
        .unwrap_or(center)
}

/// Places next to each other, around the middle.
fn row(count: usize, y: f32) -> impl Iterator<Item = Vec2> {
    let slot = |value: usize| u8::try_from(value).map_or(0.0, f32::from);
    let middle = slot(count.saturating_sub(1)) * 0.5;
    (0..count).map(move |index| Vec2::new((slot(index) - middle) * GAP, y))
}

/// What the care plan of the team adds to every offer.
fn extras(world: &World) -> Vec<Item> {
    let habits = world.players.iter().map(|player| &player.loadout.habit);
    let bottles = habits.map(|habit| habit.crate_bottles).max().unwrap_or(0);
    let bottles = (bottles > 0).then_some(Item::Bottles(bottles.into()));
    let reroll = (world.rerolls > 0).then_some(Item::Reroll);
    bottles.into_iter().chain(reroll).collect()
}

/// Swaps everything for something else of the same kind, as far as there is anything.
fn reroll(world: &mut World, index: usize) {
    let Some(offer) = world.offers.get(index) else {
        return;
    };
    let old: Vec<Item> = offer.choices.iter().map(|choice| choice.item).collect();
    let mut upgrades = pick_upgrades(&world.balance, &mut world.rng, usize::MAX);
    let mut weapons = pick_weapons(world, usize::MAX);
    let mut gadgets = pick_gadgets(world, usize::MAX);
    for items in [&mut upgrades, &mut weapons, &mut gadgets] {
        items.retain(|item| !old.contains(item));
    }
    let (mut upgrades, mut weapons) = (upgrades.into_iter(), weapons.into_iter());
    let mut gadgets = gadgets.into_iter();
    world.rerolls = world.rerolls.saturating_sub(1);
    if let Some(offer) = world.offers.get_mut(index) {
        for choice in &mut offer.choices {
            let fresh = match choice.item {
                Item::Upgrade(_) => upgrades.next(),
                Item::Weapon(_) => weapons.next(),
                Item::Gadget(_) => gadgets.next(),
                Item::Bottles(_) | Item::Reroll => None,
            };
            choice.item = fresh.unwrap_or(choice.item);
        }
        offer.fresh = world.balance.mission.loot.read_seconds;
    }
    if world.rerolls == 0 {
        for offer in &mut world.offers {
            offer.choices.retain(|choice| choice.item != Item::Reroll);
        }
    }
}

pub(crate) fn drop_offer(world: &mut World, center: Vec2, goods: Goods) {
    let habits = world.players.iter().map(|player| &player.loadout.habit);
    let more = habits.map(|habit| habit.extra_choices).max().unwrap_or(0);
    let most = world.balance.perks.most_choices;
    let count = (CHOICES + usize::from(more)).min(most.max(CHOICES));
    let armed = world.rng.percent(world.balance.mission.loot.weapon_percent);
    let mut items = match goods {
        // Something for the pocket is always among them.
        Goods::Weapons => {
            let gadgets = pick_gadgets(world, 1);
            let mut items = pick_weapons(world, count - gadgets.len());
            items.extend(gadgets);
            items
        }
        Goods::Mixed if armed => {
            let gadget_percent = world.balance.mission.loot.gadget_percent;
            if world.rng.percent(gadget_percent) {
                pick_gadgets(world, 1)
            } else {
                pick_weapons(world, 1)
            }
        }
        Goods::Mixed | Goods::Upgrades => Vec::new(),
    };
    if goods != Goods::Weapons {
        let left = count - items.len();
        items.extend(pick_upgrades(&world.balance, &mut world.rng, left));
    }
    let extras = extras(world);
    // The extras lie in a second row in front.
    let places: Vec<Vec2> = row(count, 0.0).chain(row(extras.len(), -GAP)).collect();
    let center = find_row(world, world.town.keep_free(center, 1.0), &places);
    let extras = row(extras.len(), -GAP).zip(extras);
    let choices = row(count, 0.0)
        .zip(items)
        .chain(extras)
        .map(|(shift, item)| Choice {
            position: world.town.keep_free(center + shift, 1.0),
            item,
        })
        .collect();
    world.offers.push(Offer {
        choices,
        taken: vec![false; world.players.len()],
        fresh: world.balance.mission.loot.read_seconds,
    });
    world.events.push(Event::OfferDropped { position: center });
}

/// Upgrades drop after some kills, and dangerous enemies count more. Bigger teams kill more and need
/// more.
pub(crate) fn count_kill(world: &mut World, position: Vec2, threat: f32) {
    let chance = world.balance.mission.loot.pills_percent * threat;
    if world.rng.chance(chance) {
        world.pills.push(position);
    }
    world.kills_until_drop -= threat;
    if world.kills_until_drop <= 0.0 {
        world.drop_price *= factor(world.balance.mission.drop_growth_percent);
        world.kills_until_drop += world.drop_price;
        drop_offer(world, position, Goods::Upgrades);
    }
}

pub(crate) fn kills_per_drop(balance: &Balance, players: usize) -> f32 {
    balance.mission.kills_per_drop * player_factor(balance, players)
}

/// Players take an upgrade with a new press of the button, and pick up everything else by walking over it.
pub(crate) fn step(world: &mut World, seconds: f32) {
    let World {
        balance,
        players,
        offers,
        urns,
        pills,
        events,
        score,
        ..
    } = world;
    let mut rerolled = None;
    let reach = balance.mission.pickup_radius;
    for offer in offers.iter_mut() {
        offer.fresh = (offer.fresh - seconds).max(0.0);
    }
    for (index, player) in players.iter_mut().enumerate() {
        if !player.is_alive() {
            continue;
        }
        let ready = offers.iter_mut().enumerate();
        for (number, offer) in ready.filter(|(_, offer)| offer.fresh <= 0.0) {
            let choice = offer.within(index, player.position, reach).copied();
            if let Some(choice) = choice.filter(|_| player.pressed) {
                if let Some(taken) = offer.taken.get_mut(index) {
                    *taken = choice.item != Item::Reroll;
                }
                match choice.item {
                    Item::Upgrade(upgrade) => {
                        player.equip(balance, &[upgrade]);
                        player.tally.upgrades += 1;
                    }
                    Item::Weapon(weapon) => player.arm(balance, weapon),
                    Item::Gadget(gadget) => player.arms.pocket(gadget),
                    Item::Bottles(bottles) => score.bottles += bottles,
                    Item::Reroll => rerolled = Some(number),
                }
                events.push(Event::ItemTaken {
                    player: index,
                    item: choice.item,
                });
            }
        }
        urns.retain(|urn| {
            let taken = urn.owner == index && urn.position.distance(player.position) < reach;
            if taken {
                player.equip(balance, &urn.upgrades);
                player.tally.urns += 1;
                events.push(Event::UrnTaken { player: index });
            }
            !taken
        });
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
    if let Some(number) = rerolled {
        reroll(world, number);
    }
    world.offers.retain(|offer| offer.taken.contains(&false));
}
