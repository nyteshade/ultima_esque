//! A person, hung on the bones of the ported figure.
//!
//! - `person.rs`: [`person`] and [`person_bones`], the mesh and its bones.
//! - `parts.rs`: the bones by name and the paints the parts share.
//! - `head.rs`: the skull, the face, the eyes, the ears and the hair.
//! - `head_measure.rs`: how big a head is and where its features sit.
//! - `head_shape.rs`: the skull and the face as one surface, pushed by landmarks.
//! - `hair.rs`: the hair styles, each as a mass grown from its own hairline;
//! - `hair_shell.rs`: the closed shell of that mass, with the grooves in it;
//! - `hair_fall.rs`: the hair that falls past the head, and the coif's knot.
//! - `complexion.rs`: the skin tones, hair colours and eye colours people are.
//! - `body.rs`: the body as one skin, lofted round the bones and blended at the joints.
//! - `loft.rs`: rings of points round a bone, joined into one surface.
//! - `outline.rs`: where a garment over the shoulders reaches, and where its top edge runs.
//! - `skin_outline.rs`: where the body's own skin is, which a collar round the neck is built to.
//! - `trunk.rs`: the tunic over chest and hips, and the belt.
//! - `limbs.rs`: hose, boots and sleeves.
//! - `hand.rs`: [`Hand`], a palm, four fingers and a thumb, at rest or closed on a handle;
//!   `hand_shape.rs` and `palm.rs`: the pieces it is made of.
//! - `wear.rs`: a gown's skirt and the cloak, the two that hang and fall in folds.
//! - `worn.rs`: a hood, hats, an apron, a beard, a helm.
//! - `carried.rs`: a traveller's kit, a hoe, a lantern, a rod, a spear.

mod body;
mod brow;
mod carried;
mod complexion;
mod eye_shape;
mod face_grid;
mod face_paint;
mod hair;
mod hair_fall;
mod hair_shell;
mod hand;
mod hand_shape;
mod head;
mod head_landmarks;
mod head_measure;
mod head_shape;
mod limbs;
mod loft;
mod outline;
mod palm;
mod parts;
mod person;
mod skin_outline;
mod trunk;
mod wear;
mod worn;

pub use body::{
  CHIN, MAN_CHEST, MAN_CHEST_DEPTH, MAN_HEAD, MAN_HEIGHT, MAN_HIPS, MAN_SHOULDERS, MAN_WAIST, NECK,
  WOMAN_CHEST, WOMAN_CHEST_DEPTH, WOMAN_HEAD, WOMAN_HEIGHT, WOMAN_HIPS, WOMAN_SHOULDERS,
  WOMAN_WAIST,
};
pub use complexion::{
  EYE_COLOURS, EyeColour, HAIR_COLOURS, HairColour, SKIN_TONES, SkinTone, eye_colour_of,
  hair_colour_of, skin_tone_of,
};
pub use eye_shape::{EyeFit, eye_fit};
pub use hair::HairStyle;
pub use hand::{Hand, HandGrip, HandSize, Handle, hand};
pub use head::{head_of_style, head_only, head_skull};
pub use head_measure::HeadMeasure;
pub use head_shape::skull_distance;
pub(crate) use person::{person, person_bones};
