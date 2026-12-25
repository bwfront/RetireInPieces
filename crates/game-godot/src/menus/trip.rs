//! Between the trips: where to go next, and on which care level.

use game_data::Balance;
use game_sim::{Destination, Run, Vote};
use godot::prelude::*;

use super::{Command, Cue, Desk, Page, Reason, Screen, Step, hint};
use crate::cards::{Act, Card, Cards};
use crate::texts::fill;
use crate::ui::nav::Nav;
use crate::ui::sheet::Sheet;
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font};

/// Whoever still holds the button from the last menu must not leave by accident.
const READY_SECONDS: f32 = 0.3;

pub(crate) struct Trip {
    sheet: Sheet,
    cards: Cards,
    /// One per card. `None` goes home.
    places: Vec<Option<usize>>,
    hint: IconText,
    age: f32,
}

/// What stands on the card of a destination.
fn describe(root: &Gd<Node3D>, run: &Run, destination: Destination, level: usize) -> GString {
    let plan = &run.balance().run;
    let mut lines = Vec::new();
    if let Some(reward) = plan.rewards.get(destination.reward) {
        let goods = root.tr(&format!("reward.{}", reward.id)).to_string();
        lines.push(fill(&root.tr("menu.reward"), "reward", &goods).to_string());
    }
    let bottles = run.bottles(destination, level).to_string();
    lines.push(fill(&root.tr("menu.bottles"), "n", &bottles).to_string());
    let condition = destination.condition;
    if let Some(condition) = condition.and_then(|index| plan.conditions.get(index)) {
        let effect = root.tr(&format!("condition.{}.text", condition.id));
        lines.extend([String::new(), effect.to_string()]);
    }
    GString::from(lines.join("\n").as_str())
}

/// "Level 4: Retire at 67"
pub(crate) fn level_name(root: &Gd<Node3D>, balance: &Balance, level: usize) -> GString {
    let id = balance.run.care_levels.get(level).map(|level| &level.id);
    let name = id.map(|id| root.tr(&format!("level.{id}")).to_string());
    let text = fill(&root.tr("menu.level"), "n", &(level + 1).to_string());
    fill(&text, "name", &name.unwrap_or_default())
}

/// Shows what the care level changes.
fn show_level(root: &Gd<Node3D>, run: &Run, cards: &mut Cards) {
    let level = cards.level();
    for (index, destination) in run.destinations().iter().enumerate() {
        cards.set_text(index, &describe(root, run, *destination, level));
    }
    let levels = &run.balance().run.care_levels;
    let Some(care) = levels.get(level) else {
        return;
    };
    let mut lines = vec![root.tr(&format!("level.{}.text", care.id)).to_string()];
    let mut notes = Vec::new();
    if care.offers > 0 {
        let offers = care.offers.to_string();
        notes.push(fill(&root.tr("menu.level_offers"), "n", &offers).to_string());
    }
    if level + 1 == run.open_levels() && run.open_levels() < levels.len() {
        let next = (level + 2).to_string();
        notes.push(fill(&root.tr("menu.level_opens"), "n", &next).to_string());
    }
    lines.push(notes.join("  "));
    let text = GString::from(lines.join("\n").trim_end());
    cards.describe_level(&level_name(root, run.balance(), level), &text);
}

/// Where every card leads, and what stands on it.
fn brochures(root: &Gd<Node3D>, run: &Run) -> (Vec<Option<usize>>, Vec<Card>) {
    let mut places = Vec::new();
    let mut content = Vec::new();
    for (index, destination) in run.destinations().iter().enumerate() {
        let district = run.balance().town.districts.get(destination.district);
        let name = district.map(|district| root.tr(&format!("district.{}", district.id)));
        let conditions = &run.balance().run.conditions;
        let condition = destination.condition;
        let condition = condition.and_then(|index| conditions.get(index));
        let objective = run.balance().objectives.get(destination.objective);
        let task = objective.map(|objective| root.tr(&format!("task.{}", objective.id)));
        places.push(Some(index));
        content.push(Card {
            title: name.unwrap_or_default(),
            task: task.unwrap_or_default(),
            text: GString::new(),
            stamp: condition.map(|own| root.tr(&format!("condition.{}", own.id))),
        });
    }
    if run.trips() > 0 {
        let bottles = run.team().score.bottles.to_string();
        places.push(None);
        content.push(Card {
            title: root.tr("menu.go_home"),
            task: GString::new(),
            text: fill(&root.tr("menu.go_home.text"), "n", &bottles),
            stamp: None,
        });
    }
    (places, content)
}

impl Trip {
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.62, Vector2::new(140.0, 0.0));
        let mut title = theme::label(Font::Slab, 56, theme::GOLD);
        theme::center(&mut title);
        theme::outline(&mut title, 14);
        let area = theme::rect(60.0, 34.0, 1800.0, 100.0);
        theme::place(&mut sheet.page, &title, area);
        let mut places = Vec::new();
        let mut content = Vec::new();
        if let Some(run) = desk.run {
            (places, content) = brochures(root, run);
            let text = root.tr("menu.choose_destination");
            let text = fill(&text, "n", &(run.trips() + 1).to_string());
            let trips = run.balance().run.missions.to_string();
            title.set_text(&fill(&text, "all", &trips));
        }
        let dial = desk.run.map_or((0, 0, 0), |run| {
            let levels = run.balance().run.care_levels.len();
            (levels, run.open_levels(), desk.progress.level())
        });
        let mut cards = Cards::new(&mut sheet.page, &content, cursor, dial);
        if let Some(run) = desk.run {
            show_level(root, run, &mut cards);
        }
        let slip = theme::rect(34.0, 118.0, 440.0, 256.0);
        super::orders::slip(&mut sheet.page, desk, slip, false);
        let hint = hint(&mut sheet.page);
        Self {
            sheet,
            cards,
            places,
            hint,
            age: 0.0,
        }
    }
}

impl Screen for Trip {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_trip"), desk.device);
        self.age += nav.seconds;
        if nav.back || nav.pause {
            // Before the first trip, there is nothing to lose.
            let fresh = desk.run.is_none_or(|run| run.trips() == 0);
            return if fresh && nav.back {
                desk.cue = Some(Cue::Back);
                Step::Go(Command::ToTitle)
            } else {
                Step::Open(Page::Pause(Reason::Asked))
            };
        }
        let act = self.cards.update(nav);
        let level = self.cards.level();
        // Coming back from the pause menu must not forget the level.
        if desk.progress.level() != level {
            desk.progress.change(|profile| profile.level = Some(level));
        }
        match act {
            Some(Act::Chose(index)) if self.age > READY_SECONDS => {
                let place = self.places.get(index).copied();
                return place.map_or(Step::Stay, |place| {
                    let vote = place.map_or(Vote::GoHome, |place| Vote::Go { place, level });
                    Step::Go(Command::Vote(vote))
                });
            }
            Some(Act::Moved) => {
                desk.cue = Some(Cue::Move);
                if let Some(run) = desk.run {
                    show_level(desk.root, run, &mut self.cards);
                }
            }
            _ => {}
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.cards.selected()
    }
}
