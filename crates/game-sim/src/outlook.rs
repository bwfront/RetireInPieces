//! Why someone should play again: what is new, how far everything is, and what unlocks the rest.

use game_data::Balance;

use crate::{Advance, Article, Profile, Run, Source, Ware};

/// Parts of the home of a player where something new can wait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Topic {
    Characters,
    Weapons,
    Upgrades,
    Perks,
    Assignments,
    Rank,
}

/// Who or what unlocks a weapon, an upgrade, or a character, unless it is only for sale.
pub fn way_to(balance: &Balance, id: &str) -> Option<Source> {
    let mut ways = sources(balance);
    ways.find(|(_, unlock, _)| *unlock == Some(id))
        .map(|(source, _, _)| source)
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

    /// Names of everything the player has or could have now, but has not looked at yet.
    pub fn news(&self, balance: &Balance, topic: Topic) -> Vec<String> {
        let ware = match topic {
            Topic::Characters => Ware::Character,
            Topic::Weapons => Ware::Weapon,
            Topic::Upgrades => Ware::Upgrade,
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
mod tests {
    use std::error::Error;

    use game_data::Balance;

    use super::{Topic, way_to};
    use crate::{Input, Profile, Run, Setup, Source, Vec2, Vote, Ware};

    #[test]
    fn news_are_only_new_once() -> Result<(), Box<dyn Error>> {
        let balance = Balance::builtin()?;
        let mut profile = Profile::default();
        assert!(profile.news(&balance, Topic::Perks).is_empty());
        let cheapest = balance.perks.list.first().ok_or("no perks")?;
        let price = cheapest.levels.first().ok_or("no level")?.price;
        profile.bottles = price;
        let first = format!("{}:1", cheapest.id);
        assert!(profile.news(&balance, Topic::Perks).contains(&first));
        profile.look_at(&balance, Topic::Perks);
        assert!(profile.news(&balance, Topic::Perks).is_empty());
        // The next level is something else.
        profile.bottles = price;
        profile.buy(&balance, Ware::Perk, &cheapest.id)?;
        profile.bottles = u32::MAX;
        let second = format!("{}:2", cheapest.id);
        assert!(profile.news(&balance, Topic::Perks).contains(&second));
        assert!(!profile.news(&balance, Topic::Perks).contains(&first));
        Ok(())
    }

    #[test]
    fn whoever_is_earned_is_news_and_says_how() -> Result<(), Box<dyn Error>> {
        let balance = Balance::builtin()?;
        let mut profile = Profile::default();
        for character in balance.characters.iter().filter(|item| item.earned) {
            assert!(way_to(&balance, &character.id).is_some());
        }
        let officer = way_to(&balance, "officer").ok_or("nobody unlocks him")?;
        assert!(matches!(officer, Source::Rank { .. }));
        assert!(!profile.has_done(&balance, &officer));
        profile.experience = u32::MAX;
        assert!(profile.has_done(&balance, &officer));
        let news = profile.news(&balance, Topic::Characters);
        assert_eq!(news, ["officer"]);
        assert_eq!(profile.news(&balance, Topic::Rank).len(), 1);
        assert!(profile.ways_to_slots(&balance).is_empty());
        let fresh = Profile::default();
        let slots = fresh.slots(&balance) + fresh.ways_to_slots(&balance).len();
        assert_eq!(slots, balance.perks.most_slots);
        Ok(())
    }

    #[test]
    fn a_run_shows_how_far_it_is_before_it_ends() -> Result<(), Box<dyn Error>> {
        let balance = Balance::builtin()?;
        let mut profile = Profile::default();
        profile.refresh(&balance);
        let mut run = Run::new(balance.clone(), 1, &[Setup::default()], 0, &[])?;
        assert!(profile.so_far(&balance, &run, 0).is_empty());
        run.vote(0, Vote::Go { place: 0, level: 0 })?;
        let walk = Input {
            movement: Vec2::AHEAD,
            ..Input::default()
        };
        for _ in 0..300 {
            run.step(&[walk]);
        }
        let before = profile.clone();
        let meters = profile.so_far(&balance, &run, 0).into_iter();
        let meters = meters.filter(|advance| advance.id == "long_walk");
        assert!(meters.map(|advance| advance.after).sum::<u32>() > 1);
        assert_eq!(profile, before);
        assert!(run.ending().is_none() && run.world().is_some());
        Ok(())
    }
}
