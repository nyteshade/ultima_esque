//! A person, hung on the bones of the ported figure.
//!
//! - `person.rs`: [`person`] and [`person_bones`], the mesh and its bones.
//! - `parts.rs`: the bones by name and the paints the parts share.
//! - `head.rs`: the skull, the face and the hair.
//! - `trunk.rs`: the tunic over chest and hips, the belt, the neck, the shoulders.
//! - `limbs.rs`: legs, boots, arms and hands.
//! - `wear.rs`: a gown's skirt, the cloak, a hood, hats, an apron, long hair, a beard, a
//!   helm.
//! - `carried.rs`: a traveller's kit, a hoe, a lantern, a rod, a spear.

mod carried;
mod head;
mod limbs;
mod parts;
mod person;
mod trunk;
mod wear;

pub(crate) use person::{person, person_bones};
