//! The best moment of the game: a new team level, and three cards to choose from.
//!
//! The simulation waits as long as `World::draft` is there. This screen shows the cards, and
//! [`Drafting::update`] says what the player wants. [`words`] decides what stands on a card,
//! [`card`] how it moves, and [`looks`] has the light around it.

mod card;
mod looks;
mod words;

use game_sim::{Card, Draft, World};
use godot::classes::{ColorRect, Control, Input};
use godot::prelude::*;

use self::card::{CardView, Fate, SIZE};
use self::looks::{Light, Looks};
pub(crate) use self::words::GOLD;
use crate::device::Device;
use crate::texts::fill;
use crate::ui::gallery::Gallery;
use crate::ui::many;
use crate::ui::nav::{Nav, cycle};
use crate::ui::sheet::{PAGE, Sheet};
use crate::ui::text::IconText;
use crate::ui::theme::{self, Font, rect};
use crate::ui::words::Words;

/// Nobody takes a card by accident: the button that was just used for dashing takes them, too.
const GUARD_SECONDS: f32 = 0.4;
/// How long the cards need to disappear.
const OUT_SECONDS: f32 = 0.24;
/// The room for all cards.
const WIDTH: f32 = 1840.0;
const PITCH: f32 = 476.0;
const TOP: f32 = 236.0;
/// The keys for the cards, as registered in `controls.rs`.
pub(crate) const KEYS: [&str; 4] = ["card_1", "card_2", "card_3", "card_4"];

/// What the player wants from the simulation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Answer {
    pub(crate) pick: Option<u8>,
    pub(crate) reroll: bool,
}

/// What this screen sounds like.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DraftCue {
    Move,
    /// A card, and whether it is a super weapon.
    Pick(bool),
    Swap,
    Refuse,
}

/// How many players have picked and how much time is left.
struct Others {
    text: Words,
    time: Gd<Control>,
    width: f32,
}

struct Board {
    sheet: Sheet,
    cards: Vec<CardView>,
    /// What the views show.
    dealt: Vec<Card>,
    level: u32,
    selected: usize,
    rays: (Gd<ColorRect>, Light),
    title: Gd<Control>,
    hint: IconText,
    others: Option<Others>,
    age: f32,
    picked: Option<usize>,
    /// Seconds since the pick.
    gone: f32,
}

pub(crate) struct Drafting {
    looks: Looks,
    board: Option<Board>,
    /// The cards of the last draft on their way out.
    old: Option<Board>,
    /// What was asked for and did not arrive in the simulation yet.
    answer: Answer,
}

/// Where the cards are on the page.
fn places(count: usize) -> Vec<(u8, Rect2)> {
    let pitch = PITCH.min(WIDTH / many(count.max(1)));
    let first = (many(count) - 1.0).mul_add(-pitch * 0.5, PAGE.x * 0.5);
    let places = (0_u8..).take(count).map(|index| {
        let middle = f32::from(index).mul_add(pitch, first);
        let place = Vector2::new(SIZE.x.mul_add(-0.5, middle), TOP);
        (index, Rect2::new(place, SIZE))
    });
    places.collect()
}

impl Board {
    fn new(
        root: &Gd<Node3D>,
        looks: &Looks,
        gallery: &Gallery,
        (world, local): (&World, usize),
        draft: &Draft,
    ) -> Self {
        let mut sheet = Sheet::new(root, 0.6, Vector2::ZERO);
        let page = &mut sheet.page;
        let hand = draft.hands.get(local);
        let dealt = hand.map_or_default(|hand| hand.cards.clone());
        let is_super = dealt.iter().any(|card| matches!(card, Card::Evolution(_)));
        let tint = if is_super || draft.is_bonus {
            GOLD
        } else {
            theme::ORANGE
        };
        let rays = looks.rays(page, tint);
        let mut title = Control::new_alloc();
        let area = rect(160.0, 26.0, 1600.0, 150.0);
        theme::place(page, &title, area);
        title.set_pivot_offset(area.size * 0.5);
        let text = if is_super {
            root.tr("draft.title_super")
        } else if draft.is_bonus {
            root.tr("draft.title_bonus")
        } else {
            fill(&root.tr("draft.title"), "n", &draft.level.to_string())
        };
        let look = (Font::Slab, 104, theme::GOLD);
        Words::line(&mut title, look, Rect2::new(Vector2::ZERO, area.size))
            .centered()
            .outlined(26)
            .set(&text);
        let hint = rect(60.0, 978.0, 1800.0, 60.0);
        let mut hint = IconText::new(page, 32, theme::PAPER, hint);
        theme::outline_rich(hint.label(), 9);
        let others = (draft.hands.len() > 1).then(|| Others::new(page));
        let mut board = Self {
            sheet,
            cards: Vec::new(),
            selected: 0,
            dealt: Vec::new(),
            level: draft.level,
            rays,
            title,
            hint,
            others,
            age: 0.0,
            picked: None,
            gone: 0.0,
        };
        board.deal(root, looks, gallery, (world, local), &dealt);
        board
    }

    fn deal(
        &mut self,
        root: &Gd<Node3D>,
        looks: &Looks,
        gallery: &Gallery,
        (world, local): (&World, usize),
        cards: &[Card],
    ) {
        for card in &mut self.cards {
            card.remove();
        }
        self.cards.clear();
        self.dealt = cards.to_vec();
        let Some(player) = world.players().get(local) else {
            return;
        };
        for (place, card) in places(cards.len()).into_iter().zip(cards) {
            if let Some(face) = words::face(root, world.balance(), player, *card) {
                let page = &mut self.sheet.page;
                self.cards
                    .push(CardView::new(page, looks, gallery, &face, place));
            }
        }
        // A super weapon comes first, otherwise the one in the middle is the closest to the others.
        let best = cards
            .iter()
            .position(|card| matches!(card, Card::Evolution(_)));
        self.selected = best.unwrap_or(cards.len() / 2);
    }

    fn shows(&self, level: u32, cards: &[Card]) -> bool {
        self.level == level && self.dealt == cards
    }

    /// The card under the mouse.
    fn pointed(&self, mouse: Vector2) -> Option<usize> {
        let point = mouse - self.sheet.page.get_global_position();
        self.cards
            .iter()
            .position(|card| card.area().contains_point(point))
    }

    /// Returns the card that the player takes.
    fn choose(&mut self, nav: &Nav) -> (Option<usize>, bool) {
        let before = self.selected;
        self.selected = cycle(self.selected, nav.x, self.cards.len());
        let pointed = self.pointed(nav.mouse);
        if let Some(index) = pointed.filter(|_| nav.mouse_moved || nav.click) {
            self.selected = index;
        }
        let input = Input::singleton();
        let mut keys = KEYS.iter().take(self.cards.len());
        let key = keys.position(|key| input.is_action_just_pressed(*key));
        if let Some(index) = key {
            self.selected = index;
        }
        let wants = nav.confirm || key.is_some() || (nav.click && pointed.is_some());
        let taken = wants && self.age > GUARD_SECONDS && !self.cards.is_empty();
        (
            taken.then_some(self.selected),
            before != self.selected && !taken,
        )
    }

    fn draw(&mut self, seconds: f32, device: Device) {
        self.age += seconds;
        if self.picked.is_some() {
            self.gone += seconds;
        }
        for (index, card) in self.cards.iter_mut().enumerate() {
            let fate = match self.picked {
                None => Fate::Waiting,
                Some(picked) if picked == index => Fate::Taken,
                Some(_) => Fate::Left,
            };
            card.show_key(device == Device::Keyboard && self.picked.is_none());
            card.update(seconds, self.selected == index, fate);
        }
        // The title falls onto the screen.
        let fall = (1.0 - self.age / 0.16).max(0.0);
        let pulse = (self.age * 6.0).sin().mul_add(0.012, 1.0);
        self.title
            .set_scale(Vector2::splat(fall.mul_add(1.6, pulse)));
        let left = (1.0 - self.gone / OUT_SECONDS).max(0.0);
        let shown = (1.0 - fall).min(left);
        self.title
            .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, shown));
        self.hint
            .label()
            .set_modulate(Color::from_rgba(1.0, 1.0, 1.0, shown));
        let burst = (1.0 - self.age / 0.45).max(0.0);
        let (_, light) = &mut self.rays;
        light.set("burst", burst * burst);
        light.set("power", burst.mul_add(0.8, 0.42) * left);
    }

    fn write(&mut self, draft: &Draft, (world, local): (&World, usize), device: Device) {
        let page = &self.sheet.page;
        let left = draft.hands.get(local).map_or(0, |hand| hand.rerolls);
        let text = if left > 0 {
            fill(&page.tr("draft.hint_swap"), "n", &left.to_string())
        } else {
            page.tr("draft.hint")
        };
        self.hint.set(&text, device);
        if let Some(others) = &mut self.others {
            others.show(draft, world.balance().growth.cards.pick_seconds);
        }
    }
}

impl Others {
    fn new(page: &mut Gd<Control>) -> Self {
        let width = 520.0;
        let frame = rect(700.0, 194.0, width, 14.0);
        theme::place(page, &theme::panel(&theme::surface(theme::INK, 7)), frame);
        let time = theme::panel(&theme::surface(theme::GOLD, 7)).upcast::<Control>();
        theme::place(page, &time, frame);
        let look = (Font::Text, 28, theme::PAPER);
        let text = Words::line(page, look, rect(1240.0, 176.0, 560.0, 50.0)).outlined(8);
        Self { text, time, width }
    }

    /// `all` is how many seconds everybody had at first.
    fn show(&mut self, draft: &Draft, all: f32) {
        let picked = draft.hands.iter().filter(|hand| hand.picked.is_some());
        let text = self.time.tr("draft.others");
        let text = fill(&text, "n", &picked.count().to_string());
        self.text
            .set(&fill(&text, "all", &draft.hands.len().to_string()));
        let share = (draft.left / all).clamp(0.0, 1.0);
        self.time.set_size(Vector2::new(self.width * share, 14.0));
    }
}

impl Drafting {
    pub(crate) fn new() -> Self {
        Self {
            looks: Looks::new(),
            board: None,
            old: None,
            answer: Answer::default(),
        }
    }

    /// Nothing is left on the screen, for example because the run is over.
    pub(crate) fn clear(&mut self) {
        self.board = None;
        self.old = None;
        self.answer = Answer::default();
    }

    /// What the simulation has to know in its next step.
    pub(crate) const fn answer(&self) -> Answer {
        self.answer
    }

    /// Call after a simulation step has used the answer.
    pub(crate) const fn used(&mut self) {
        self.answer = Answer {
            pick: None,
            reroll: false,
        };
    }

    /// Shows the cards and listens to the player.
    pub(crate) fn update(
        &mut self,
        root: &Gd<Node3D>,
        gallery: &Gallery,
        (world, local): (&World, usize),
        nav: &Nav,
        device: Device,
    ) -> Option<DraftCue> {
        let seconds = nav.seconds;
        if let Some(old) = &mut self.old {
            old.draw(seconds, device);
            if old.gone > OUT_SECONDS {
                self.old = None;
            }
        }
        let Some(draft) = world.draft() else {
            self.put_away();
            return None;
        };
        let hand = draft.hands.get(local)?;
        let is_next = self.board.as_ref().is_some_and(|board| {
            let is_same = board.shows(draft.level, &hand.cards);
            !is_same && board.picked.is_some() && self.answer.pick.is_none()
        });
        if is_next {
            self.put_away();
        }
        let mut cue = None;
        let looks = &self.looks;
        let board = self
            .board
            .get_or_insert_with(|| Board::new(root, looks, gallery, (world, local), draft));
        if board.picked.is_none() && board.dealt != hand.cards {
            board.deal(root, looks, gallery, (world, local), &hand.cards);
            cue = Some(DraftCue::Swap);
        }
        board.write(draft, (world, local), device);
        if board.gone > OUT_SECONDS && hand.picked.is_none() && self.answer.pick.is_none() {
            // The simulation was not ready for the pick yet.
            self.answer.pick = board.picked.and_then(|index| u8::try_from(index).ok());
        }
        if board.picked.is_none() && draft.fresh <= 0.0 {
            let (taken, has_moved) = board.choose(nav);
            if let Some(index) = taken {
                board.picked = Some(index);
                self.answer.pick = u8::try_from(index).ok();
                let is_super = matches!(board.dealt.get(index), Some(Card::Evolution(_)));
                cue = Some(DraftCue::Pick(is_super));
            } else if nav.extra && board.age > GUARD_SECONDS {
                self.answer.reroll = hand.rerolls > 0;
                if hand.rerolls == 0 {
                    cue = Some(DraftCue::Refuse);
                }
            } else if has_moved {
                cue = Some(DraftCue::Move);
            }
        }
        board.draw(seconds, device);
        cue
    }

    fn put_away(&mut self) {
        if let Some(mut board) = self.board.take() {
            // Time ran out, and the simulation has picked.
            board.picked = board.picked.or(Some(board.selected));
            self.old = Some(board);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{PAGE, SIZE, places};

    #[test]
    fn any_number_of_cards_fits_on_the_screen() {
        for count in 1..=4 {
            let places = places(count);
            assert_eq!(places.len(), count);
            for pair in places.windows(2) {
                if let [(_, left), (_, right)] = pair {
                    assert!(left.end().x < right.position.x);
                }
            }
            let ends = places.first().zip(places.last());
            let (first, last) = ends.map_or((0.0, 0.0), |(first, last)| {
                (first.1.position.x, PAGE.x - last.1.end().x)
            });
            assert!((first - last).abs() < 0.1 && first > 0.0, "{count}");
            assert!(places.iter().all(|(_, area)| area.size == SIZE));
        }
    }
}
