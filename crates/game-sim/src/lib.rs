//! The whole game simulation, without graphics, I/O, clocks, or threads.
//!
//! [`World::step`] advances everything by one tick. The same balance, seed, and inputs always give
//! the same run. Positions are in meters around the middle of the map: x points east, y north.

mod arms;
mod blasts;
mod bullets;
mod director;
mod droppings;
mod enemies;
mod gadgets;
mod gnomes;
mod grid;
mod impact;
mod layout;
mod loadout;
mod loot;
mod math;
mod mission;
mod players;
mod puddles;
mod routes;
mod run;
mod swings;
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
pub use droppings::Dropping;
pub use enemies::Enemy;
pub use gadgets::{Prop, Vehicle, gadget_progress};
pub use gnomes::gnome_places;
pub use loadout::Loadout;
pub use loot::{Choice, Item, Offer, Urn};
pub use math::Vec2;
pub use mission::{Bus, Mission, Outcome, Spot, Stage};
pub use players::{Input, Life, Player};
pub use puddles::Puddle;
pub use routes::Routes;
pub use run::{Destination, Ending, Run, Vote};
pub use throws::Throw;
pub use town::{Tile, Town};
pub use world::{Event, MAX_PLAYERS, Member, Score, StartError, Team, Trip, World};
