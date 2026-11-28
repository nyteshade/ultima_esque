//! Living things: people, four-footed animals and the small creatures, each a mesh hung
//! on bones that a renderer turns by the pose the rules give; and the rigid things life
//! brings with it, a ship and a camp.
//!
//! - `life_kind.rs`: [`LifeKind`], every kind there is; `species.rs`: [`Species`].
//! - `life_model.rs`: [`LifeModel`], a kind at every step of detail with its bones;
//!   `life_rung.rs`: [`LifeRung`]; `life_mesh.rs`: [`LifeMesh`]; `life_vertex.rs`:
//!   [`LifeVertex`]; `bone.rs`: [`Bone`]; `rest_offsets.rs`: [`rest_offsets`].
//! - `hung.rs`: [`Hung`], what a part hangs on; `dye.rs`: [`Dye`]; `piece.rs`: [`LifePiece`].
//! - `sculpt.rs`: the forms living things are shaped from.
//! - `person/`, `quadruped/`, `small/`: the builders. A person's hand is `person`'s
//!   [`Hand`], built by [`hand`].
//! - `cog.rs`: [`Cog`], a ship; `camp.rs`: [`Camp`], a camp for the night.

mod bone;
mod camp;
mod cog;
mod dye;
mod hung;
mod life_kind;
mod life_mesh;
mod life_model;
mod life_piece;
mod life_rung;
mod life_vertex;
mod person;
mod quadruped;
mod rest_offsets;
mod sculpt;
mod small;
mod species;

pub use bone::Bone;
pub use camp::Camp;
pub use cog::Cog;
pub use dye::Dye;
pub use hung::Hung;
pub use life_kind::LifeKind;
pub use life_mesh::LifeMesh;
pub use life_model::LifeModel;
pub use life_piece::LifePiece;
pub use life_rung::LifeRung;
pub use life_vertex::LifeVertex;
pub use person::{
  CHIN, EYE_COLOURS, EyeColour, EyeFit, HAIR_COLOURS, HairColour, HairStyle, HeadMeasure,
  MAN_CHEST, MAN_CHEST_DEPTH, MAN_HEAD, MAN_HEIGHT, MAN_HIPS, MAN_SHOULDERS, MAN_WAIST, NECK,
  SKIN_TONES, SkinTone, WOMAN_CHEST, WOMAN_CHEST_DEPTH, WOMAN_HEAD, WOMAN_HEIGHT, WOMAN_HIPS,
  WOMAN_SHOULDERS, WOMAN_WAIST, eye_colour_of, eye_fit, hair_colour_of, head_of_style, head_only,
  head_skull, skin_tone_of, skull_distance,
};
pub use person::{Hand, HandGrip, HandSize, Handle, hand};
pub use quadruped::lying_drop;
pub use rest_offsets::rest_offsets;
pub use species::Species;
