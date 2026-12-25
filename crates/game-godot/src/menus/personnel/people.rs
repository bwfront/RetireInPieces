//! The pensioners: who they are, what they can do, and what they cannot do anymore.

use game_data::{Balance, Character};
use game_sim::{Source, Ware, way_to};
use godot::classes::Control;
use godot::prelude::*;

use super::{Desk, Done, Layout, PAPER, Page, SHELF, Set};
use crate::menus::tiles::{Look, Tile, buy, missing, price};
use crate::stats::traits;
use crate::texts::{condition, fill, fill_amounts};
use crate::ui::many;
use crate::ui::meter::Meter;
use crate::ui::theme::{self, Font};
use crate::ui::words::Words;

const CELL: Vector2 = Vector2::new(252.0, 226.0);
const LEFT: f32 = 34.0;
const WIDTH: f32 = LEFT.mul_add(-2.0, PAPER.size.x);

pub(super) struct People;

fn at(desk: &Desk<'_>, index: usize) -> Option<(Character, Look)> {
    let profile = desk.progress.profile();
    let characters = profile.characters(desk.balance);
    let (character, owned) = characters.get(index)?;
    let duty = profile.on_duty(desk.balance);
    let chosen = duty.is_some_and(|(own, _)| own.id == character.id);
    let look = if chosen {
        Look::Chosen
    } else if *owned {
        Look::Owned
    } else if character.earned {
        Look::Locked
    } else if character.price <= profile.bottles {
        Look::Affordable
    } else {
        Look::TooExpensive
    };
    Some(((*character).clone(), look))
}

/// The weapon somebody brings from home.
fn own_weapon<'a>(balance: &'a Balance, character: &'a Character) -> &'a str {
    let own = character.weapon.as_ref();
    own.unwrap_or(&balance.pensioner.weapon)
}

/// Strengths with a plus, and the weakness in the last line with a minus.
fn strengths(sheet: &mut Gd<Control>, text: &GString, top: f32) {
    let text = text.to_string();
    let (good, bad) = text.rsplit_once('\n').unwrap_or((text.as_str(), ""));
    let good = good.replace('\n', " ");
    let mut top = top;
    for (sign, color, line, height) in [
        ("+", theme::GREEN, good.as_str(), 98.0),
        ("–", theme::RED, bad, 62.0),
    ] {
        let area = theme::rect(LEFT, top - 6.0, 34.0, 44.0);
        Words::line(sheet, (Font::Slab, 40, color), area).with(&GString::from(sign));
        let area = theme::rect(LEFT + 42.0, top, WIDTH - 42.0, height);
        Words::new(sheet, (Font::Text, 28, color.darkened(0.25)), area).with(&GString::from(line));
        top += height + 4.0;
    }
}

/// Bars that compare somebody to an ordinary pensioner.
fn compare(root: &Gd<Node3D>, sheet: &mut Gd<Control>, desk: &Desk<'_>, character: &Character) {
    let traits = traits(desk.balance, character);
    let wide = WIDTH * 0.5;
    for (index, own) in traits.into_iter().flatten().enumerate() {
        let left = many(index % 2).mul_add(wide + 12.0, LEFT);
        let top = many(index / 2).mul_add(52.0, 376.0);
        let area = theme::rect(left, top, wide - 12.0, 26.0);
        Words::line(sheet, (Font::Text, 21, theme::INK), area).with(&root.tr(own.key));
        let color = if own.share < 0.46 {
            theme::RED
        } else if own.share > 0.54 {
            theme::GREEN
        } else {
            theme::FADED_INK
        };
        let area = theme::rect(left, top + 27.0, wide - 12.0, 15.0);
        Meter::new(sheet, area, color).set(own.share, own.best);
        // Where ordinary people are.
        let line = theme::panel(&theme::surface(theme::INK, 0));
        let middle = area.center().x - 1.5;
        theme::place(sheet, &line, theme::rect(middle, top + 24.0, 3.0, 21.0));
    }
}

/// How far the assignment is that brings somebody.
fn progress(sheet: &mut Gd<Control>, desk: &Desk<'_>, source: &Source) {
    let profile = desk.progress.profile();
    let (count, goal) = match source {
        Source::Assignment { id, step } => {
            let mut list = desk.balance.assignments.list.iter();
            let steps = list.find(|item| item.id == *id).map(|item| &item.steps);
            let goal = steps.and_then(|steps| steps.get(*step));
            let goal = goal.map_or(1, |step| step.goal);
            (profile.standing(id).count, goal)
        }
        Source::Rank { number, .. } => {
            let ranks = &desk.balance.career.ranks;
            let rank = number.checked_sub(1).and_then(|index| ranks.get(index));
            (profile.experience, rank.map_or(1, |rank| rank.experience))
        }
    };
    let area = theme::rect(LEFT, 640.0, WIDTH, 24.0);
    let share = crate::menus::share(count, goal);
    Meter::new(sheet, area, theme::ORANGE).set(share, share);
    let text = format!("{} / {goal}", count.min(goal));
    let area = theme::rect(LEFT, 668.0, WIDTH, 34.0);
    Words::line(sheet, (Font::Typewriter, 22, theme::INK), area)
        .centered()
        .with(&GString::from(text.as_str()));
}

impl Page for People {
    fn layout(&self) -> Layout {
        Layout {
            area: SHELF,
            cell: CELL,
            gap: 14.0,
        }
    }

    fn fill(&mut self, set: &mut Set, desk: &Desk<'_>) {
        let root = desk.root;
        let news = set.news.clone();
        set.grid.fill(desk.balance.characters.len(), |cell, index| {
            let Some((character, look)) = at(desk, index) else {
                return theme::PAPER;
            };
            let tile = Tile {
                kind: "character",
                id: &character.id,
                title: root.tr(&format!("character.{}", character.id)),
                tag: match look {
                    Look::Chosen => root.tr("personnel.on_duty"),
                    Look::Owned => root.tr("personnel.ready"),
                    Look::Locked => root.tr("price.earned"),
                    Look::Affordable | Look::TooExpensive => price(root, character.price),
                },
                look,
                strip: None,
                is_new: news.contains(&character.id),
            };
            tile.paint(cell, CELL)
        });
    }

    fn describe(&mut self, set: &mut Set, desk: &Desk<'_>, hit: bool) {
        let root = desk.root;
        let Some((character, look)) = at(desk, set.grid.selected()) else {
            return;
        };
        let id = &character.id;
        let own = own_weapon(desk.balance, &character);
        let duty = desk.progress.profile().on_duty(desk.balance);
        let carried = duty.filter(|(chosen, _)| chosen.id == *id);
        let weapon = carried.map_or(own, |(_, weapon)| weapon.id.as_str());
        set.podium.show(id, weapon);
        let mut sheet = set.dossier.clear();
        let area = theme::rect(LEFT, 14.0, WIDTH, 60.0);
        Words::line(&mut sheet, (Font::Slab, 38, theme::RED), area)
            .with(&root.tr(&format!("character.{id}")));
        let area = theme::rect(LEFT, 78.0, WIDTH, 88.0);
        Words::new(&mut sheet, (Font::Typewriter, 22, theme::FADED_INK), area)
            .with(&root.tr(&format!("character.{id}.text")));
        theme::rule(&mut sheet, LEFT, 176.0, WIDTH);
        let numbers = character.effect.numbers();
        let effect = fill_amounts(&root.tr(&format!("character.{id}.effect")), &numbers);
        strengths(&mut sheet, &effect, 190.0);
        theme::rule(&mut sheet, LEFT, 364.0, WIDTH);
        compare(root, &mut sheet, desk, &character);
        let name = root.tr(&format!("weapon.{weapon}")).to_string();
        let area = theme::rect(LEFT, 484.0, WIDTH, 40.0);
        Words::line(&mut sheet, (Font::Text, 25, theme::INK), area).with(&fill(
            &root.tr("personnel.brings"),
            "weapon",
            &name,
        ));
        theme::rule(&mut sheet, LEFT, 530.0, WIDTH);
        let area = theme::rect(LEFT, 538.0, WIDTH, 96.0);
        let mut note = |text: &GString, color| {
            Words::new(&mut sheet, (Font::Text, 27, color), area)
                .level()
                .with(text);
        };
        let bottles = desk.progress.profile().bottles;
        match look {
            Look::Chosen | Look::Owned => {}
            Look::Affordable => note(&root.tr("personnel.hire.text"), theme::INK),
            Look::TooExpensive => {
                let short = character.price.saturating_sub(bottles);
                note(&missing(root, short), theme::RED);
            }
            Look::Locked => {
                if let Some(source) = way_to(desk.balance, id) {
                    note(&condition(root, desk.balance, &source), theme::INK);
                    progress(&mut sheet, desk, &source);
                }
            }
        }
        if look == Look::Chosen {
            let area = theme::rect(150.0, 584.0, WIDTH - 210.0, 96.0);
            let text = root.tr("personnel.on_duty");
            let mut stamp = theme::stamp(&mut sheet, &text, 44, theme::GREEN, area);
            if hit {
                theme::slam(&mut stamp);
            }
        }
        set.dossier.offer(
            match look {
                Look::Owned => Some(root.tr("personnel.send")),
                Look::Affordable => Some(buy(root, "personnel.hire", character.price)),
                _ => None,
            },
            None,
        );
    }

    fn confirm(&mut self, index: usize, desk: &mut Desk<'_>) -> Done {
        let Some((character, look)) = at(desk, index) else {
            return Done::Refused;
        };
        let (balance, id) = (desk.balance, &character.id);
        let done = desk.progress.change(|profile| {
            if look == Look::Affordable {
                profile.buy(balance, Ware::Character, id)?;
            }
            profile.choose_character(balance, id)
        });
        match (done, look) {
            (Ok(()), Look::Affordable) => Done::Bought,
            (Ok(()), Look::Owned) => Done::Chosen,
            _ => Done::Refused,
        }
    }

    fn favorite(&self, desk: &Desk<'_>) -> usize {
        let duty = desk.progress.profile().on_duty(desk.balance);
        let mut characters = desk.balance.characters.iter();
        let chosen = characters.position(|item| duty.is_some_and(|(own, _)| own.id == item.id));
        chosen.unwrap_or(0)
    }
}
