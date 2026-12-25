//! Who goes to war next, with which weapon and gadget, and what will stand on the grave.

mod graves;
mod people;
mod rack;

use game_sim::Topic;
use godot::classes::Control;
use godot::prelude::*;

use super::{Cue, Desk, Screen, Step, hint};
use crate::ui::dossier::Dossier;
use crate::ui::grid::{self, Grid, Layout};
use crate::ui::header::Header;
use crate::ui::nav::Nav;
use crate::ui::podium::Podium;
use crate::ui::sheet::Sheet;
use crate::ui::tabs::Tabs;
use crate::ui::text::IconText;
use crate::ui::theme;

/// The columns of the screen: what there is, how it looks, and everything about it.
const SHELF: Rect2 = Rect2::new(Vector2::new(96.0, 254.0), Vector2::new(518.0, 716.0));
const STAND: Rect2 = Rect2::new(Vector2::new(626.0, 236.0), Vector2::new(574.0, 760.0));
const PAPER: Rect2 = Rect2::new(Vector2::new(1212.0, 250.0), Vector2::new(612.0, 736.0));

/// The pages, with what can be new there.
const PAGES: [(&str, Option<Topic>); 4] = [
    ("personnel.people", Some(Topic::Characters)),
    ("personnel.rack", Some(Topic::Weapons)),
    ("personnel.pocket", Some(Topic::Gadgets)),
    ("personnel.graves", None),
];

/// What a page does when its selection is confirmed.
enum Done {
    /// Something has changed.
    Bought,
    Chosen,
    Refused,
}

/// Everything on the screen that the pages share.
struct Set {
    grid: Grid,
    podium: Podium,
    dossier: Dossier,
    /// What the player has not seen before this visit.
    news: Vec<String>,
}

trait Page {
    fn layout(&self) -> Layout;

    /// Paints all cells.
    fn fill(&mut self, set: &mut Set, desk: &Desk<'_>);

    /// Shows everything about the selected cell. A new stamp hits the paper.
    fn describe(&mut self, set: &mut Set, desk: &Desk<'_>, hit: bool);

    fn confirm(&mut self, index: usize, desk: &mut Desk<'_>) -> Done;

    /// What to select at first.
    fn favorite(&self, desk: &Desk<'_>) -> usize;
}

pub(crate) struct Personnel {
    sheet: Sheet,
    header: Header,
    tabs: Tabs,
    page: Box<dyn Page>,
    /// Holds everything below the tabs.
    floor: Gd<Control>,
    set: Set,
    hint: IconText,
    /// Whether the news on this page still count as unseen.
    unseen: bool,
}

fn news(desk: &Desk<'_>, topic: Option<Topic>) -> Vec<String> {
    let profile = desk.progress.profile();
    topic.map_or_else(Vec::new, |topic| profile.news(desk.balance, topic))
}

/// Builds a page of the screen.
fn build(
    sheet: &mut Sheet,
    desk: &Desk<'_>,
    index: usize,
    selected: Option<usize>,
) -> (Box<dyn Page>, Gd<Control>, Set) {
    let mut page: Box<dyn Page> = match index {
        0 => Box::new(people::People),
        1 => Box::new(rack::Rack::weapons(desk)),
        2 => Box::new(rack::Rack::gadgets(desk)),
        _ => Box::new(graves::Graves::new(&mut sheet.page)),
    };
    let mut floor = Control::new_alloc();
    theme::place(&mut sheet.page, &floor, Rect2::default());
    let duty = desk.progress.profile().on_duty(desk.balance);
    let who = duty.map_or(("", ""), |(character, weapon)| {
        (character.id.as_str(), weapon.id.as_str())
    });
    let topic = PAGES.get(index).and_then(|(_, topic)| *topic);
    let mut set = Set {
        podium: Podium::new(&mut floor, STAND, who),
        grid: Grid::new(&mut floor, page.layout()),
        dossier: Dossier::new(&mut floor, PAPER),
        news: news(desk, topic),
    };
    set.grid
        .select(selected.unwrap_or_else(|| page.favorite(desk)));
    page.fill(&mut set, desk);
    page.describe(&mut set, desk, false);
    (page, floor, set)
}

impl Personnel {
    /// `cursor` is the open page, and then what is selected there.
    pub(crate) fn new(desk: &Desk<'_>, cursor: usize) -> Self {
        let root = desk.root;
        let mut sheet = Sheet::new(root, 0.7, Vector2::new(0.0, 70.0));
        let header = Header::new(
            &mut sheet,
            &root.tr("personnel.title"),
            &root.tr("personnel.text"),
            desk.progress.profile().bottles,
        );
        let titles = PAGES.map(|(key, topic)| (root.tr(key), !news(desk, topic).is_empty()));
        let open = cursor % PAGES.len();
        let tabs = Tabs::new(&mut sheet.page, &titles, open);
        let selected = (cursor / PAGES.len()).checked_sub(1);
        let (page, floor, set) = build(&mut sheet, desk, open, selected);
        let hint = hint(&mut sheet.page);
        Self {
            sheet,
            header,
            tabs,
            page,
            floor,
            set,
            hint,
            unseen: true,
        }
    }

    fn act(&mut self, desk: &mut Desk<'_>) -> Cue {
        let cue = match self.page.confirm(self.set.grid.selected(), desk) {
            Done::Bought => Cue::Buy,
            Done::Chosen => Cue::Accept,
            Done::Refused => return Cue::Refuse,
        };
        self.set.podium.celebrate();
        self.header.pay(desk.progress.profile().bottles);
        self.page.fill(&mut self.set, desk);
        self.page.describe(&mut self.set, desk, true);
        cue
    }
}

impl Screen for Personnel {
    fn update(&mut self, desk: &mut Desk<'_>, nav: &Nav) -> Step {
        self.hint
            .set(&self.sheet.page.tr("menu.controls_personnel"), desk.device);
        self.header.update(nav.seconds);
        if nav.back {
            return Step::Back;
        }
        if std::mem::take(&mut self.unseen)
            && let Some((_, Some(topic))) = PAGES.get(self.tabs.open())
        {
            let (balance, topic) = (desk.balance, *topic);
            desk.progress
                .change(|profile| profile.look_at(balance, topic));
        }
        if self.tabs.update(nav) {
            self.floor.queue_free();
            let open = self.tabs.open();
            (self.page, self.floor, self.set) = build(&mut self.sheet, desk, open, None);
            self.unseen = true;
            desk.cue = Some(Cue::Move);
            return Step::Stay;
        }
        self.set.podium.update(nav);
        let (chosen, _) = self.set.dossier.update(nav, desk.device);
        let act = self.set.grid.update(nav);
        if act == Some(grid::Act::Moved) {
            self.page.describe(&mut self.set, desk, false);
            desk.cue = Some(Cue::Move);
        } else if chosen || act == Some(grid::Act::Chose) {
            desk.cue = Some(self.act(desk));
        }
        Step::Stay
    }

    fn cursor(&self) -> usize {
        self.tabs.open() + PAGES.len() * (self.set.grid.selected() + 1)
    }
}
