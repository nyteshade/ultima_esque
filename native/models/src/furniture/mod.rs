//! Furniture: every piece a model at true scale, one per file, with the space it takes
//! up as plain data so a room can be laid out before anything is built.

mod across;
mod bedding;
mod chapel;
mod craft;
mod extent;
mod fit;
mod flame;
mod form;
mod hall;
mod home;
mod joinery;
mod kit;
mod kitchen;
mod palette;
mod piece;
mod piece_extent;
mod piece_model;
mod piece_name;
mod smithy;
mod stable;
mod stonework;
mod store;
mod tavern;
mod wares;

pub use extent::{Extent, Standing};
pub use piece::Piece;
