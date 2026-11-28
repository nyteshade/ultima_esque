//! A person, hung on the bones of the ported figure.
//!
//! - `person.rs`: [`person`] and [`person_bones`], the mesh and its bones.
//! - `parts.rs`: the bones by name and the paints the parts share.
//! - `head.rs`: the skull, the face, the eyes, the ears and the hair.
//! - `head_measure.rs`: how big a head is and where its features sit.
//! - `head_shape.rs`: the skull and the face as one surface, pushed by landmarks.
//! - `hair.rs`: the hair styles, as locks grown from a hairline.
//! - `complexion.rs`: the skin tones, hair colours and eye colours people are.
//! - `trunk.rs`: the tunic over chest and hips, the belt, the neck, the shoulders.
//! - `limbs.rs`: legs, boots and arms.
//! - `hand.rs`: [`Hand`], a palm, four fingers and a thumb, at rest or closed on a handle;
//!   `hand_shape.rs` and `palm.rs`: the pieces it is made of.
//! - `wear.rs`: a gown's skirt, the cloak, a hood, hats, an apron, long hair, a beard, a
//!   helm.
//! - `carried.rs`: a traveller's kit, a hoe, a lantern, a rod, a spear.

mod carried;
mod complexion;
mod hair;
mod hand;
mod hand_shape;
mod head;
mod head_measure;
mod head_shape;
mod limbs;
mod palm;
mod parts;
mod person;
mod trunk;
mod wear;

pub use complexion::{
  EYE_COLOURS, EyeColour, HAIR_COLOURS, HairColour, SKIN_TONES, SkinTone, eye_colour_of,
  hair_colour_of, skin_tone_of,
};
pub use hair::HairStyle;
pub use hand::{Hand, HandGrip, HandSize, Handle, hand};
pub use head::{head_of_style, head_only, head_skull};
pub use head_measure::HeadMeasure;
pub(crate) use person::{person, person_bones};
