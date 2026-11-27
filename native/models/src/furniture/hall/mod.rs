//! The furniture of halls, chapels, crypts, caves, mills and lighthouses, one piece per
//! file.

mod altar;
mod banner;
mod bones;
mod boulder;
mod brazier;
mod candle_stand;
mod chandelier;
mod coat_pegs;
mod dais;
mod high_table;
mod lantern;
mod millstones;
mod mushrooms;
mod pillar;
mod rack;
mod sconce;
mod stalagmite;
mod tapestry;
mod throne;
mod tomb;

pub(super) use altar::altar;
pub(super) use banner::banner;
pub(super) use bones::bones;
pub(super) use boulder::boulder;
pub(super) use brazier::brazier;
pub(super) use candle_stand::{candle_stand, candle_stand_extent};
pub(super) use chandelier::{chandelier, chandelier_extent};
pub(super) use coat_pegs::{coat_pegs, coat_pegs_extent};
pub(super) use dais::{dais, dais_extent};
pub(super) use high_table::{high_table, high_table_extent};
pub(super) use lantern::lantern;
pub(super) use millstones::millstones;
pub(super) use mushrooms::mushrooms;
pub(super) use pillar::pillar;
pub(super) use rack::rack;
pub(super) use sconce::sconce;
pub(super) use stalagmite::stalagmite;
pub(super) use tapestry::{tapestry, tapestry_extent};
pub(super) use throne::throne;
pub(super) use tomb::{tomb, tomb_extent};
