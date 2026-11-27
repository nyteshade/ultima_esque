//! Settlements: towns, villages, a keep's bailey, a citadel's court and a harbour, each a
//! layout of buildings, walls, yard things and trees at true scale.
//!
//! - `site.rs` is the settlement itself, `site_measures.rs` what can be measured of one
//!   and `site_outdoors.rs` what a walker meets in one; `site_kind.rs` names the kinds; `curtain_wall.rs` is the wall round one.
//! - `site_builder.rs` lays a settlement out a thing at a time by the rules of what may
//!   stand where; `claim.rs` and `patch.rs` are the ground a thing takes, which
//!   `yard_ground.rs` writes down for everything that has no plan.
//! - `lot.rs` and `facing.rs` are a piece of ground with a front on a street; `row.rs`
//!   lays a row of houses along one, `backyard.rs` fills the yard behind each and
//!   `boundary.rs` fences it; `planting.rs` says what grows where and `tread.rs` wears
//!   the ground of a yard.
//! - `defences.rs` walls a place in. `town.rs` with `town_civic.rs`, `churchyard.rs`,
//!   `inn_ground.rs`, `town_rows.rs` and `town_market.rs` is the town; `village.rs`, `keep.rs`,
//!   `citadel.rs` and `harbour.rs` the others.

mod apron;
mod backyard;
mod boundary;
mod churchyard;
mod citadel;
mod citadel_yards;
mod claim;
mod curtain_wall;
mod defences;
mod facing;
mod harbour;
mod inn_ground;
mod keep;
mod lot;
mod outline;
mod patch;
mod planting;
mod range;
mod row;
mod site;
mod site_builder;
mod site_kind;
mod site_measures;
mod site_outdoors;
mod toft;
mod town;
mod town_civic;
mod town_market;
mod town_rows;
mod tread;
mod village;
mod yard_ground;

pub use curtain_wall::CurtainWall;
pub use site::{Site, SitePart, SiteThing};
pub use site_kind::SiteKind;
