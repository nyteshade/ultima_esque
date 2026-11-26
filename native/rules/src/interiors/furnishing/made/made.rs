//! What an item of a plan is and what it was made with.

use crate::interiors::furnishing::Person;
use crate::interiors::furnishing::yard::BuildingLook;

/// Which builder made an item of a plan, and with what: the kinds are the files of
/// `renderer/interiors/furniture/` and `renderer/interiors/yard/`, and the figures what each
/// builder there is called with, the defaults filled in. This is the plan data a model of
/// the item is built from; lengths are in meters and colours `#rrggbb`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Made {
  /// A stone altar with a glowing crystal floating over it.
  Altar {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of the crystal and of its light.
    glow: &'static str,
  },
  /// A banner hanging high on a wall. It blocks no one.
  Banner {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of the cloth.
    color: &'static str,
  },
  /// A barrel.
  Barrel {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A bed with a blanket and pillow, its head toward -z.
  Bed {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of the blanket.
    blanket: &'static str,
  },
  /// A bench.
  Bench {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Length along x, in meters.
    w: f64,
  },
  /// A scatter of old bones and a skull. It blocks no one.
  Bones {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A boulder.
  Boulder {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Radius, in meters.
    radius: f64,
  },
  /// A brazier: a small bowl of coals on an iron stand.
  Brazier {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A building in an open-air place.
  Building {
    /// Its middle, in meters.
    x: f64,
    /// Its middle, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
    /// Depth along z, in meters.
    d: f64,
    /// Height of the eaves, in meters.
    h: f64,
    /// What it is like and where its door leads.
    look: BuildingLook,
  },
  /// A lit candle on a holder. It stands on whatever is at the height given, and blocks no one.
  Candle {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Height of the surface it stands on, in meters; a table top is 0.9.
    y: f64,
  },
  /// A handcart.
  Cart {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Which way it is turned, in radians.
    turn: f64,
  },
  /// A cat asleep on the floor, small enough to step over.
  Cat {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of its coat.
    fur: &'static str,
  },
  /// A treasure chest with a gilded lid, which glows: what waits at the bottom of a dungeon.
  Chest {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A serving counter: a long panelled front under a broad top.
  Counter {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Length along x, in meters.
    w: f64,
  },
  /// A crate.
  Crate {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Length of each side, in meters.
    size: f64,
  },
  /// A length of fence running along x.
  Fence {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Length, in meters.
    length: f64,
  },
  /// A fountain in a round basin.
  Fountain {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A haystack.
  Haystack {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A hearth against the back wall, with a fire in it.
  Hearth {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
  },
  /// A clipped hedge.
  Hedge {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
    /// Depth along z, in meters.
    d: f64,
  },
  /// A street lamp: a lantern on a post. Its glass glows after dark and it lights the ground
  /// around it.
  Lamp {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A cluster of softly glowing mushrooms. It blocks no one.
  Mushrooms {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of the caps and of their light.
    glow: &'static str,
  },
  /// A stretch of paving stones. Nothing grows on it.
  Paving {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
    /// Depth along z, in meters.
    d: f64,
    /// Colour of the stones.
    color: &'static str,
  },
  /// A stone pillar.
  Pillar {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Height, in meters.
    height: f64,
    /// Radius of the shaft, in meters.
    radius: f64,
  },
  /// A kitchen garden in rows. Nothing else grows on it.
  Plot {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
    /// Depth along z, in meters.
    d: f64,
  },
  /// A rack of spears standing against the north wall, with shields leaning at its foot. `z` is
  /// the wall face.
  Rack {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A rug. It lies flat and blocks no one.
  Rug {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
    /// Depth along z, in meters.
    d: f64,
    /// Colour of the rug.
    color: &'static str,
  },
  /// A torch in an iron bracket on a wall.
  Sconce {
    /// Where the bracket meets the wall, in meters.
    x: f64,
    /// Where the bracket meets the wall, in meters.
    z: f64,
    /// Which way the wall faces, in radians.
    turn: f64,
    /// False for a torch that casts no light.
    lit: bool,
  },
  /// A stone seat.
  Seat {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// True for a seat running along z.
    turned: bool,
  },
  /// A set of shelves against a wall.
  Shelves {
    /// Where its back meets the wall, in meters.
    x: f64,
    /// Where its back meets the wall, in meters.
    z: f64,
    /// Which way the wall faces, in radians.
    turn: f64,
  },
  /// A stalagmite.
  Stalagmite {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Height, in meters.
    height: f64,
  },
  /// A market stall under an awning, its counter heaped with goods.
  Stall {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of the awning.
    awning: &'static str,
  },
  /// A statue on a plinth.
  Statue {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A three-legged stool.
  Stool {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A table: a top on four legs.
  Table {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Width along x, in meters.
    w: f64,
    /// Depth along z, in meters.
    d: f64,
  },
  /// A place laid at a table: a tankard, and sometimes a wooden plate with bread on it. It blocks
  /// no one.
  Tableware {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// True to set a plate beside the tankard.
    meal: bool,
    /// Height of the surface it stands on, in meters; a table top is 0.9.
    y: f64,
  },
  /// A high-backed throne on a step.
  Throne {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Colour of the cloth on its back.
    color: &'static str,
  },
  /// A stone tomb with a heavy lid.
  Tomb {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A tree: a trunk and limbs under a crown of leaf clusters.
  Tree {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Height, in meters.
    height: f64,
    /// Any number, 0–1, to make this tree differ from the next.
    vary: f64,
  },
  /// A line of washing between two posts, running along x.
  Washing {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
    /// Length of the line, in meters.
    span: f64,
  },
  /// A well.
  Well {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// A stack of split logs.
  Woodpile {
    /// Where it stands, in meters.
    x: f64,
    /// Where it stands, in meters.
    z: f64,
  },
  /// Someone who lives or works in the place.
  Person(Person),
}
