//! Why someone should play again: what is new, how far everything is, and what unlocks the rest.

use game_data::{Balance, Character, Gadget, Weapon};

use crate::people;
use crate::{Advance, Armed, Article, Loadout, Profile, Run, Source, Ware};

/// Parts of the home of a player where something new can wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    Characters,
    Weapons,
    Upgrades,
    Perks,
    Assignments,
    Rank,
    Gadgets,
}

/// Who or what unlocks a weapon, a gadget, an upgrade, or a character, unless it is only for sale.
pub fn way_to(balance: &Balance, id: &str) -> Option<Source> {
    let mut ways = sources(balance);
    ways.find(|(_, unlock, _)| *unlock == Some(id))
        .map(|(source, _, _)| source)
}

/// What a fresh pensioner can do. `None` when one of the IDs does not exist.
pub fn loadout(balance: &Balance, character: &str, weapon: &str) -> Option<Loadout> {
    let mut characters = balance.characters.iter();
    let character = characters.position(|item| item.id == character)?;
    let mut weapons = balance.weapons.iter();
    let weapon = weapons.position(|item| item.id == weapon)?;
    let effects: Vec<_> = people::effects(balance, character, &[], &[]).collect();
    Loadout::new(balance, &[Armed::new(weapon)], &effects)
}

/// Everything that rewards the player: ranks and then assignments, with what they unlock and whether
/// they bring a slot.
fn sources(balance: &Balance) -> impl Iterator<Item = (Source, Option<&str>, bool)> {
    let ranks = balance.career.ranks.iter().enumerate();
    let ranks = ranks.map(|(index, rank)| {
        let source = Source::Rank {
            id: rank.id.clone(),
            number: index + 1,
        };
        (source, rank.unlock.as_deref(), rank.slot)
    });
    let steps = balance.assignments.list.iter().flat_map(|assignment| {
        let steps = assignment.steps.iter().enumerate();
        steps.map(|(index, step)| {
            let source = Source::Assignment {
                id: assignment.id.clone(),
                step: index,
            };
            (source, step.unlock.as_deref(), step.slot)
        })
    });
    ranks.chain(steps)
}

impl Profile {
    /// Who goes on the next run, and with which weapon.
    pub fn on_duty<'a>(&self, balance: &'a Balance) -> Option<(&'a Character, &'a Weapon)> {
        let setup = self.setup(balance);
        let mut characters = balance.characters.iter();
        let chosen = characters.find(|item| item.id == setup.character);
        let character = chosen.or_else(|| balance.characters.first())?;
        let own = character.weapon.as_ref();
        let own = own.unwrap_or(&balance.pensioner.weapon);
        let weapon = balance
            .weapon(&setup.weapon)
            .or_else(|| balance.weapon(own))?;
        Some((character, weapon))
    }

    /// What they carry in their pocket on the next run.
    pub fn pocketed<'a>(&self, balance: &'a Balance) -> Option<&'a Gadget> {
        let setup = self.setup(balance);
        let id = setup.start_gadget(balance);
        balance.gadgets.iter().find(|gadget| gadget.id == id)
    }

    /// ID of the text on the grave.
    pub fn grave_text<'a>(&self, balance: &'a Balance) -> Option<&'a str> {
        let known = self.epitaphs(balance);
        let chosen = known.iter().find(|id| **id == self.epitaph);
        chosen.or_else(|| known.first()).copied()
    }

    /// Whether this rank or this step of an assignment is behind the player.
    pub fn has_done(&self, balance: &Balance, source: &Source) -> bool {
        match source {
            Source::Rank { number, .. } => *number <= self.rank(balance).0,
            Source::Assignment { id, step } => *step < self.standing(id).steps,
        }
    }

    /// What opens the slots in the care plan that are still closed, one after the other.
    pub fn ways_to_slots(&self, balance: &Balance) -> Vec<Source> {
        sources(balance)
            .filter(|(source, _, slot)| *slot && !self.has_done(balance, source))
            .map(|(source, _, _)| source)
            .collect()
    }

    /// Everything the player could pay for right now, the cheapest first.
    pub fn affordable(&self, balance: &Balance) -> Vec<Article> {
        let mut articles = self.articles(balance);
        articles.retain(|article| article.is_open && article.price <= self.bottles);
        articles
    }

    /// What to spend the bottles on: the best thing the player can pay for, or else the one that is
    /// closest.
    pub fn temptation(&self, balance: &Balance) -> Option<Article> {
        let best = self.affordable(balance).pop();
        best.or_else(|| {
            let mut open = self.articles(balance).into_iter();
            open.find(|article| article.is_open)
        })
    }

    /// Names of everything the player has or could have now, but has not looked at yet.
    pub fn news(&self, balance: &Balance, topic: Topic) -> Vec<String> {
        let ware = match topic {
            Topic::Characters => Ware::Character,
            Topic::Weapons => Ware::Weapon,
            Topic::Upgrades => Ware::Upgrade,
            Topic::Gadgets => Ware::Gadget,
            Topic::Perks => Ware::Perk,
            Topic::Assignments => return self.unseen(self.active.iter().cloned()),
            Topic::Rank => {
                let (number, ..) = self.rank(balance);
                return self.unseen((number > 1).then(|| format!("rank:{number}")).into_iter());
            }
        };
        let for_sale = self.affordable(balance).into_iter();
        let for_sale = for_sale
            .filter(|article| article.ware == ware)
            .map(|article| match article.ware {
                Ware::Perk => format!("{}:{}", article.id, article.level),
                _ => article.id,
            });
        let unlocked = self.unlocked(balance).into_iter().filter(|id| match ware {
            Ware::Character => balance.characters.iter().any(|item| item.id == *id),
            Ware::Weapon => balance.weapon(id).is_some(),
            Ware::Upgrade => balance.upgrades.list.iter().any(|item| item.id == *id),
            Ware::Gadget => balance.gadgets.iter().any(|item| item.id == *id),
            Ware::Perk => false,
        });
        self.unseen(for_sale.chain(unlocked))
    }

    fn unseen(&self, names: impl Iterator<Item = String>) -> Vec<String> {
        names.filter(|name| !self.seen.contains(name)).collect()
    }

    /// The player has looked at everything new there.
    pub fn look_at(&mut self, balance: &Balance, topic: Topic) {
        let news = self.news(balance, topic);
        self.seen.extend(news);
    }

    /// How far a run that is still going has brought the assignments, if it ended now.
    pub fn so_far(&self, balance: &Balance, run: &Run, player: usize) -> Vec<Advance> {
        self.clone()
            .finish_run(balance, &run.interrupted(), player)
            .advances
    }
}

#[cfg(test)]
mod tests;
