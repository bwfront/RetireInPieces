use std::error::Error;

use game_data::Balance;

use super::{Topic, loadout, way_to};
use crate::{Input, Place, Profile, Run, Setup, Source, Vec2, Ware};

#[test]
fn news_are_only_new_once() -> Result<(), Box<dyn Error>> {
    let balance = Balance::builtin()?;
    let mut profile = Profile::default();
    assert_eq!(profile.news(&balance, Topic::Perks).len(), 0);
    let cheapest = balance.perks.list.first().ok_or("no perks")?;
    let price = cheapest.price;
    profile.bottles = price;
    let first = format!("{}:1", cheapest.id);
    assert!(profile.news(&balance, Topic::Perks).contains(&first));
    profile.look_at(&balance, Topic::Perks);
    assert_eq!(profile.news(&balance, Topic::Perks).len(), 0);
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
    Ok(())
}

#[test]
fn there_is_always_something_to_save_for() -> Result<(), Box<dyn Error>> {
    let balance = Balance::builtin()?;
    let mut profile = Profile::default();
    let dream = profile.temptation(&balance).ok_or("nothing")?;
    assert!(dream.price > 0);
    profile.bottles = dream.price;
    let bargain = profile.temptation(&balance).ok_or("nothing")?;
    assert_eq!(bargain.price, dream.price);
    profile.bottles = u32::MAX;
    let best = profile.temptation(&balance).ok_or("nothing")?;
    let mut open = profile.articles(&balance).into_iter();
    assert!(open.all(|article| !article.is_open || article.price <= best.price));
    Ok(())
}

#[test]
fn someone_is_always_on_duty() -> Result<(), Box<dyn Error>> {
    let balance = Balance::builtin()?;
    let mut profile = Profile::default();
    let (first, weapon) = profile.on_duty(&balance).ok_or("nobody")?;
    assert_eq!(Some(first), balance.characters.first());
    assert_eq!(weapon.id, balance.pensioner.weapon);
    profile.choose_character(&balance, "grandma")?;
    let (grandma, weapon) = profile.on_duty(&balance).ok_or("nobody")?;
    assert_eq!((&grandma.id[..], &weapon.id[..]), ("grandma", "shotgun"));
    profile.choose_weapon(&balance, "fireworks")?;
    let (_, weapon) = profile.on_duty(&balance).ok_or("nobody")?;
    assert_eq!(weapon.id, "fireworks");
    assert_eq!(profile.grave_text(&balance), Some("standard"));
    let fragile = loadout(&balance, "grandma", "fireworks").ok_or("unknown")?;
    assert!(fragile.health < balance.pensioner.health);
    assert!(loadout(&balance, "nobody", "fireworks").is_none());
    Ok(())
}

#[test]
fn a_run_shows_how_far_it_is_before_it_ends() -> Result<(), Box<dyn Error>> {
    let mut balance = Balance::builtin()?;
    balance.pensioner.health = f32::MAX;
    let mut profile = Profile::default();
    profile.refresh(&balance);
    let mut run = Run::new(
        balance.clone(),
        1,
        &[Setup::default()],
        Place::default(),
        &[],
    )?;
    assert_eq!(profile.so_far(&balance, &run, 0), []);
    let walk = Input {
        movement: Vec2::AHEAD,
        ..Input::default()
    };
    // Shorter runs do not count.
    let ticks = balance.career.pay.least_seconds * 60 + 60;
    let picks = Input {
        pick: Some(0),
        ..Input::default()
    };
    for _ in 0..ticks {
        // Every draft needs a fresh press.
        let is_drafting = run.world().draft().is_some_and(|draft| draft.fresh <= 0.0);
        run.step(&[if is_drafting { picks } else { walk }]);
    }
    let before = profile.clone();
    let meters = profile.so_far(&balance, &run, 0).into_iter();
    let meters = meters.filter(|advance| advance.id == "long_walk");
    assert!(meters.map(|advance| advance.after).sum::<u32>() > 1);
    assert_eq!(profile, before);
    assert!(run.ending().is_none());
    Ok(())
}

#[test]
fn a_gadget_is_news_until_somebody_has_looked_at_it() -> Result<(), Box<dyn Error>> {
    let balance = Balance::builtin()?;
    let mut profile = Profile::default();
    let ministry = profile.pocketed(&balance).ok_or("empty pockets")?;
    assert_eq!(ministry.id, balance.pensioner.gadget);
    let mut gadgets = balance.gadgets.iter();
    let dear = gadgets.find(|gadget| gadget.price > 0).ok_or("all free")?;
    assert!(profile.choose_gadget(&balance, &dear.id).is_err());
    profile.bottles = dear.price;
    assert!(profile.news(&balance, Topic::Gadgets).contains(&dear.id));
    profile.look_at(&balance, Topic::Gadgets);
    profile.buy(&balance, Ware::Gadget, &dear.id)?;
    assert_eq!(profile.news(&balance, Topic::Gadgets), [""; 0]);
    profile.choose_gadget(&balance, &dear.id)?;
    assert_eq!(profile.pocketed(&balance), Some(dear));
    Ok(())
}
