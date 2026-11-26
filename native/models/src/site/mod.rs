//! Settlements: towns, villages, a keep's bailey, a citadel's court and a harbour, each a
//! layout of buildings, walls, yard things and trees at true scale.

mod citadel;
mod curtain_wall;
mod harbour;
mod keep;
mod site;
mod site_builder;
mod site_kind;
mod town;
mod village;

pub use curtain_wall::CurtainWall;
pub use site::{Site, SitePart, SiteThing};
pub use site_kind::SiteKind;
