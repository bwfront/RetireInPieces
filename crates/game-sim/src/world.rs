use std::collections::VecDeque;
use std::fmt::{self, Write};
use std::hash::{DefaultHasher, Hasher};

use game_data::{Balance, DataError, Habit, SpotKind};

use crate::droppings::{self, Pigeon};
use crate::horde::{self, Timeline};
use crate::layout::Layout;
use crate::math::Rng;
use crate::{
    Bag, Bullet, Draft, Dropping, Enemy, Input, Item, Mission, Offer, Parcel, Player, Point, Prop,
    Puddle, Routes, Setup, TeamLevel, Throw, Town, Urn, Vec2, Vehicle, auras, bullets, cards,
    elites, enemies, gadgets, gnomes, guns, loot, mission, parcels, people, players, points,
    puddles, tally, throws, twist,
};

pub const MAX_PLAYERS: usize = 6; // not-balance: the game supports 1 to 6 players
/// Often enough that nobody notices, rarely enough to be cheap.
const ROUTE_SECONDS: f32 = 0.25; // not-balance: search effort
/// How much more often the enemies of a district come.
const LOCALS: f32 = 3.0; // not-balance: "typical for here", the number of enemies stays the same

/// Something the presentation wants to show or play. Lives for one tick.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Shot {
        player: usize,
        /// Index into the weapons of the balance data.
        weapon: usize,
        direction: Vec2,
    },
    Dashed {
        player: usize,
    },
    PlayerHurt {
        player: usize,
    },
    PlayerDied {
        player: usize,
        position: Vec2,
    },
    PlayerArrived {
        player: usize,
    },
    Hit {
        position: Vec2,
    },
    EnemyDied {
        id: u32,
        kind: usize,
        /// Index into the elites of the balance data.
        elite: Option<usize>,
        position: Vec2,
        velocity: Vec2,
    },
    Blast {
        position: Vec2,
        radius: f32,
    },
    DroppingLanded {
        position: Vec2,
        radius: f32,
    },
    PigeonCame,
    /// An enemy threw something.
    Thrown {
        position: Vec2,
    },
    OfferDropped {
        position: Vec2,
    },
    ItemTaken {
        player: usize,
        item: Item,
    },
    UrnTaken {
        player: usize,
    },
    PillsTaken {
        player: usize,
    },
    /// Someone finished what can be done at a place.
    SpotUsed {
        kind: SpotKind,
        position: Vec2,
    },
    /// Someone waited long enough.
    QueueOver {
        position: Vec2,
    },
    SiteExploded {
        position: Vec2,
    },
    /// The last site is dealt with.
    JobDone,
    BusArrived,
    /// The bus left without anyone.
    BusLeft,
    /// A shot that armor stopped.
    ArmorHit {
        position: Vec2,
    },
    /// An enemy starts to take aim.
    WindUp {
        kind: usize,
        position: Vec2,
    },
    /// An enemy ran into a wall.
    Crashed {
        kind: usize,
        position: Vec2,
    },
    /// You were not at home.
    ParcelLanded {
        position: Vec2,
    },
    /// It explodes in a moment.
    ParcelBeeped {
        position: Vec2,
    },
    BagTaken {
        player: usize,
        bottles: u32,
    },
    /// Something happens, as an index into the episodes of the balance data.
    EpisodeBegan {
        episode: usize,
    },
    /// It leaves a chest behind.
    GiantDied {
        position: Vec2,
    },
    ChestOpened {
        player: usize,
        position: Vec2,
    },
    FinaleBegan,
    FinaleWon,
    /// The team reached a level. The cards come next.
    LevelUp {
        level: u32,
    },
    /// The world goes on after everyone has picked a card.
    CardsPicked,
    /// A player collected pension points.
    PointTaken {
        player: usize,
        worth: u32,
    },
    /// Everything on the ground comes to the players now.
    MagnetTaken {
        player: usize,
    },
    /// A weapon became its super version.
    Evolved {
        player: usize,
        weapon: usize,
    },
    /// All the damage one enemy took in this tick.
    Wounded {
        position: Vec2,
        amount: f32,
        critical: bool,
    },
    /// A weapon hit an enemy.
    Struck {
        /// Index into the weapons of the balance data.
        weapon: usize,
        position: Vec2,
        direction: Vec2,
        critical: bool,
    },
    /// A projectile exploded.
    Splash {
        weapon: usize,
        position: Vec2,
        radius: f32,
    },
    /// Lightning jumped from one enemy to another.
    Zapped {
        from: Vec2,
        to: Vec2,
    },
    /// A projectile sticks where it ended.
    Stuck {
        weapon: usize,
        position: Vec2,
        direction: Vec2,
    },
    /// Someone caught what came back.
    Caught {
        player: usize,
    },
    /// Someone hit a phone back.
    Batted {
        position: Vec2,
    },
    GadgetUsed {
        player: usize,
        /// Index into the gadgets of the balance data.
        gadget: usize,
    },
    GadgetBurst {
        gadget: usize,
        position: Vec2,
        radius: f32,
    },
    FireSpread {
        position: Vec2,
        radius: f32,
    },
    /// Bingo! The weapon goes wild.
    Frenzy {
        player: usize,
    },
    /// Someone should have died, but did not feel like it.
    Refused {
        player: usize,
    },
    /// Someone is dead but fights on for a moment.
    LastStand {
        player: usize,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Score {
    pub kills: u32,
    pub deaths: u32,
    /// Euros. The state is very happy with you.
    pub pension_saved: u64,
    /// Deposit bottles. They belong to the pensioners.
    pub bottles: u32,
}

/// One player between two trips.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Member {
    /// How many pensioners this player has used up so far.
    pub generation: u32,
    /// Index into the characters of the balance data.
    pub character: usize,
    /// Indexes into the perks of the balance data, once per level.
    pub perks: Vec<usize>,
    /// Index into the weapons of the balance data.
    pub weapon: usize,
    /// Indexes into the upgrades of the balance data.
    pub upgrades: Vec<usize>,
    /// Index into the gadgets of the balance data.
    pub gadget: usize,
}

impl Member {
    pub(crate) fn habit(&self, balance: &Balance) -> Habit {
        let effects = people::effects(balance, self.character, &self.perks, &self.upgrades);
        people::habit(effects)
    }
}

/// Everything that stays from one trip to the next.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Team {
    pub members: Vec<Member>,
    /// Pensioners the team may still use up.
    pub reserves: u32,
    pub score: Score,
}

impl Team {
    pub(crate) fn new(balance: &Balance, setups: &[Setup]) -> Result<Self, StartError> {
        if !(1..=MAX_PLAYERS).contains(&setups.len()) {
            return Err(StartError::PlayerCount(setups.len()));
        }
        let members = setups.iter().map(|setup| setup.member(balance));
        let members: Vec<Member> = members.collect::<Result<_, _>>()?;
        let extra = u32::try_from(setups.len() - 1).unwrap_or_default();
        let mission = &balance.mission;
        let family = members.iter().map(|member| member.habit(balance).reserves);
        let family: u32 = family.map(u32::from).sum();
        Ok(Self {
            members,
            reserves: mission.reserves + mission.reserves_per_extra_player * extra + family,
            score: Score::default(),
        })
    }
}

/// Where to go and what to do there, as indexes into the balance data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Trip {
    pub district: usize,
    pub objective: usize,
    /// Rewards that are drafted right at the start.
    pub offers: u32,
    pub weapon_offers: u32,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("a run needs 1 to {MAX_PLAYERS} players, not {0}")]
    PlayerCount(usize),
    #[error("unknown character, weapon, gadget, perk, district, or objective")]
    Unknown,
    #[error(transparent)]
    Data(#[from] DataError),
}

#[derive(Debug, Clone)]
pub struct World {
    pub(crate) balance: Balance,
    pub(crate) tick: u64,
    /// Seconds since the start.
    pub(crate) elapsed: f32,
    pub(crate) rng: Rng,
    pub(crate) players: Vec<Player>,
    pub(crate) enemies: Vec<Enemy>,
    pub(crate) bullets: Vec<Bullet>,
    pub(crate) droppings: Vec<Dropping>,
    pub(crate) throws: Vec<Throw>,
    pub(crate) parcels: Vec<Parcel>,
    pub(crate) bags: Vec<Bag>,
    pub(crate) pigeon: Pigeon,
    pub(crate) town: Town,
    pub(crate) routes: Routes,
    /// Seconds until the routes are searched again.
    pub(crate) routes_delay: f32,
    pub(crate) horde: Timeline,
    /// What giants left behind.
    pub(crate) chests: Vec<Vec2>,
    pub(crate) mission: Mission,
    pub(crate) offers: Vec<Offer>,
    pub(crate) urns: Vec<Urn>,
    pub(crate) pills: Vec<Vec2>,
    /// Pensioners the team may still use up.
    pub(crate) reserves: u32,
    pub(crate) score: Score,
    pub(crate) events: Vec<Event>,
    pub(crate) next_id: u32,
    pub(crate) puddles: Vec<Puddle>,
    /// Gadgets in use, and what they called.
    pub(crate) props: Vec<Prop>,
    pub(crate) vehicles: Vec<Vehicle>,
    pub(crate) level: TeamLevel,
    pub(crate) points: Vec<Point>,
    pub(crate) draft: Option<Draft>,
    /// Drafts that come next: the levels they are for, or `None` for a reward.
    pub(crate) due: VecDeque<Option<u32>>,
    pub(crate) magnets: Vec<Vec2>,
    /// Seconds until the next enemy leaves a magnet or medicine behind.
    pub(crate) magnet_delay: f32,
    pub(crate) pills_delay: f32,
    /// Parts of points that are not enough for a whole one yet.
    pub(crate) earned: f32,
}

impl World {
    /// Starts a single trip of a fresh team to the first district with the first objective.
    ///
    /// # Errors
    /// When the balance data is invalid or the number of players is not supported.
    pub fn new(balance: Balance, seed: u64, player_count: usize) -> Result<Self, StartError> {
        // Never more setups than needed to notice that there are too many.
        let setups = vec![Setup::default(); player_count.min(MAX_PLAYERS + 1)];
        Self::starring(balance, seed, &setups)
    }

    /// The same for a team of certain people.
    ///
    /// # Errors
    /// Like [`World::new`], and when one of them does not exist.
    pub fn starring(balance: Balance, seed: u64, setups: &[Setup]) -> Result<Self, StartError> {
        balance.validate()?;
        let team = Team::new(&balance, setups)?;
        Self::enter(balance, seed, &team, Trip::default())
    }

    /// Starts a trip.
    ///
    /// # Errors
    /// When the trip or a weapon does not exist in the balance data.
    pub fn enter(balance: Balance, seed: u64, team: &Team, trip: Trip) -> Result<Self, StartError> {
        let mut rng = Rng::new(seed);
        let plan = &balance.town;
        let district = plan.districts.get(trip.district);
        let district = district.ok_or(StartError::Unknown)?;
        let objective = balance.objectives.get(trip.objective);
        let objective = objective.ok_or(StartError::Unknown)?.clone();
        let target = plan
            .structures
            .iter()
            .position(|item| item.id == objective.structure && item.spot == Some(SpotKind::Target))
            .ok_or(StartError::Unknown)?;
        let layout = Layout::new(plan, district, (target, objective.sites), &mut rng);
        let town = Town::new(plan, layout, &mut rng);
        let locals = district.locals.clone();
        let mut balance = balance;
        twist::prefer(&mut balance.horde, &locals, LOCALS);
        let horde = Timeline::new(&balance, &mut rng);
        let count = team.members.len();
        let players = team
            .members
            .iter()
            .enumerate()
            .map(|(index, member)| {
                let position = players::start_position(&balance, &town, index, count);
                Player::new(&balance, member, position)
            })
            .collect::<Option<Vec<_>>>()
            .ok_or(StartError::Unknown)?;
        // What the team brings along is drafted before the first step.
        let gifts = trip.offers.saturating_add(trip.weapon_offers);
        let due = (0..gifts).map(|_| None).collect();
        let world = Self {
            tick: 0,
            elapsed: 0.0,
            rng,
            players,
            enemies: Vec::new(),
            bullets: Vec::new(),
            droppings: Vec::new(),
            throws: Vec::new(),
            parcels: Vec::new(),
            bags: Vec::new(),
            pigeon: Pigeon::new(balance.droppings.first_visit),
            routes: Routes::new(&town),
            routes_delay: 0.0,
            horde,
            chests: Vec::new(),
            mission: Mission::new(&balance, objective, &town),
            offers: Vec::new(),
            urns: Vec::new(),
            pills: Vec::new(),
            reserves: team.reserves,
            town,
            score: team.score,
            events: Vec::new(),
            next_id: 0,
            puddles: Vec::new(),
            props: Vec::new(),
            vehicles: Vec::new(),
            level: points::level(&balance, 1, 0, count),
            points: Vec::new(),
            draft: None,
            due,
            magnets: Vec::new(),
            magnet_delay: balance.growth.points.magnet_seconds,
            pills_delay: balance.growth.points.pills_seconds,
            earned: 0.0,
            balance,
        };
        Ok(world)
    }

    /// Everyone who gets on the bus, with everything they own. Urns come along.
    pub fn team(&self) -> Team {
        let members = self.players.iter().enumerate().map(|(index, player)| {
            let own = self.urns.iter().filter(|urn| urn.owner == index);
            let inherited = own.flat_map(|urn| &urn.upgrades);
            let mut member = player.member();
            member.upgrades.extend(inherited);
            member
        });
        Team {
            members: members.collect(),
            reserves: self.reserves,
            score: self.score,
        }
    }

    /// Finds the ways to the players again, a few times per second.
    fn update_routes(&mut self, seconds: f32) {
        self.routes_delay -= seconds;
        if self.routes_delay <= 0.0 {
            self.routes_delay += ROUTE_SECONDS;
            let alive = self.players.iter().filter(|player| player.is_alive());
            self.routes.update(alive.map(|player| player.position));
        }
    }

    /// Advances the run by one tick. Players without an input stand still. After the end, nothing
    /// happens anymore.
    pub fn step(&mut self, inputs: &[Input]) {
        let seconds = self.seconds_per_tick();
        self.events.clear();
        if self.mission.outcome.is_some() {
            return;
        }
        self.tick += 1;
        if cards::step(self, inputs, seconds) {
            return;
        }
        self.elapsed += seconds;
        horde::step(self, seconds);
        players::step(self, inputs, seconds);
        guns::step(self, inputs, seconds);
        people::step(self, seconds);
        self.update_routes(seconds);
        bullets::step(self, seconds);
        gnomes::step(self);
        parcels::step(self, seconds);
        auras::step(self, seconds);
        puddles::step(self, seconds);
        gadgets::step(self, seconds);
        enemies::step(self, seconds);
        throws::step(self, seconds);
        elites::step(self);
        gadgets::hold_back(self, seconds);
        droppings::step(self, seconds);
        loot::step(self);
        points::step(self, seconds);
        mission::step(self, seconds);
        tally::step(self);
        enemies::bury(self);
        players::bury(self);
        mission::check_loss(self);
    }

    pub const fn seconds_per_tick(&self) -> f32 {
        self.balance.rules.tick_rate.recip()
    }

    pub const fn team_level(&self) -> TeamLevel {
        self.level
    }

    /// Pension points on the ground.
    pub fn points(&self) -> &[Point] {
        &self.points
    }

    /// Magnets on the ground.
    pub fn magnets(&self) -> &[Vec2] {
        &self.magnets
    }

    /// While this is there, the world stands still and waits for [`Input::pick`].
    pub const fn draft(&self) -> Option<&Draft> {
        self.draft.as_ref()
    }

    pub const fn balance(&self) -> &Balance {
        &self.balance
    }

    pub fn players(&self) -> &[Player] {
        &self.players
    }

    pub fn enemies(&self) -> &[Enemy] {
        &self.enemies
    }

    pub fn bullets(&self) -> &[Bullet] {
        &self.bullets
    }

    pub fn droppings(&self) -> &[Dropping] {
        &self.droppings
    }

    /// What happened in the last tick.
    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub const fn score(&self) -> Score {
        self.score
    }

    pub const fn town(&self) -> &Town {
        &self.town
    }

    pub const fn mission(&self) -> &Mission {
        &self.mission
    }

    pub fn throws(&self) -> &[Throw] {
        &self.throws
    }

    /// Everything that was sent to a place and has not exploded yet.
    pub fn parcels(&self) -> &[Parcel] {
        &self.parcels
    }

    /// Bags of deposit bottles from special enemies.
    pub fn bags(&self) -> &[Bag] {
        &self.bags
    }

    pub fn puddles(&self) -> &[Puddle] {
        &self.puddles
    }

    /// Gadgets that fly or lie around.
    pub fn props(&self) -> &[Prop] {
        &self.props
    }

    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }

    pub fn offers(&self) -> &[Offer] {
        &self.offers
    }

    /// Where medicine lies around.
    pub fn pills(&self) -> &[Vec2] {
        &self.pills
    }

    pub fn urns(&self) -> &[Urn] {
        &self.urns
    }

    /// Pensioners the team may still use up.
    pub const fn reserves(&self) -> u32 {
        self.reserves
    }

    pub const fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub(crate) const fn minutes(&self) -> f32 {
        self.elapsed / 60.0 // not-balance: seconds per minute
    }

    /// A number that differs as soon as anything in the world differs. It covers every field,
    /// because it reads the debug output.
    ///
    /// # Errors
    /// Never in practice: writing into a hash cannot fail.
    pub fn fingerprint(&self) -> Result<u64, fmt::Error> {
        struct Sink(DefaultHasher);
        impl Write for Sink {
            fn write_str(&mut self, text: &str) -> fmt::Result {
                self.0.write(text.as_bytes());
                Ok(())
            }
        }
        let mut sink = Sink(DefaultHasher::new());
        write!(sink, "{self:?}")?;
        Ok(sink.0.finish())
    }
}
