//! The things a place's plan is made of: what each is, what it was made with, and the
//! plain facts the place goes by (what blocks the way, what gives light, which door leads
//! where, who stands there). Mirrors the `Item` of `renderer/interiors/furniture/common.js`
//! and the builders in `furniture/` and `yard/`, without their painted parts.

mod collider;
mod door;
pub mod furniture;
mod item;
mod item_light;
mod made;
mod palette;
mod patch;
mod person;
mod point;
pub mod yard;

pub use collider::Collider;
pub use door::Door;
pub use item::Item;
pub use item_light::ItemLight;
pub use made::Made;
pub use palette::Palette;
pub use patch::Patch;
pub use person::Person;
pub use point::Point;
