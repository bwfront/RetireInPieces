//! The whole game simulation, without graphics, I/O, clocks, or threads.
//!
//! [`World::step`] advances everything by one tick. The same balance, seed, and inputs always give
//! the same run. Positions are in meters around the middle of the map: x points east, y north.

mod aim;
mod arms;
mod blasts;
mod bullets;
mod cards;
mod director;
mod draft;
mod droppings;
mod enemies;
mod gadgets;
mod gnomes;
mod grid;
mod guns;
mod impact;
mod layout;
mod loadout;
mod loot;
mod math;
mod mission;
mod orders;
mod outlook;
mod people;
mod players;
mod points;
mod profile;
mod puddles;
mod routes;
mod run;
mod swings;
mod tally;
mod targets;
#[cfg(test)]
mod tests;
mod throws;
mod town;
mod twist;
mod volley;
mod world;

pub use arms::Arms;
pub use bullets::Bullet;
pub use draft::{Armed, Card, Draft, Hand, Point, TeamLevel};
pub use droppings::Dropping;
pub use enemies::Enemy;
pub use gadgets::{Prop, Vehicle, gadget_progress};
pub use gnomes::gnome_places;
pub use guns::Gun;
pub use loadout::Loadout;
pub use loot::{Choice, Item, Offer, Urn};
pub use math::Vec2;
pub use mission::{Bus, Mission, Outcome, Spot, Stage};
pub use orders::Payslip;
pub use outlook::{Topic, loadout, way_to};
pub use people::Setup;
pub use players::{Input, Life, Player};
pub use profile::{
    Advance, Article, Award, Earnings, Profile, Record, Records, Refusal, Source, Standing, Ware,
};
pub use puddles::Puddle;
pub use routes::Routes;
pub use run::{Ending, Place, Run};
pub use tally::{Carried, Deeds, Kills, Past, Tally};
pub use throws::Throw;
pub use town::{Tile, Town};
pub use twist::twisted;
pub use world::{Event, MAX_PLAYERS, Member, Score, StartError, Team, Trip, World};
