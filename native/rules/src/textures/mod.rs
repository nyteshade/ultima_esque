//! The textures the water and the shore are drawn with, texel by texel. Mirrors the
//! painters of `renderer/textures/noise-textures.js`.
//!
//! - `painted.rs`: [`painted`], every texel of a square texture, as the JavaScript's
//!   `paintTexture` fills its canvas.
//! - `water_normal.rs`: [`water_normal_pixel`], the small waves' tilt.
//! - `ground_detail.rs`: [`ground_detail_pixel`], the ground's grain.
//! - `cloud_shade.rs`: [`cloud_shade_pixel`], the map of broken cloud, which the sea ice
//!   breaks into floes by and the seabed's net of light is made from.
//! - `byte.rs`: `byte_of` and `whole_byte`, a brightness as the byte a canvas stores,
//!   which the cloud map of `weather::cloud_pattern` is cast by too.

mod byte;
mod cloud_shade;
mod ground_detail;
mod painted;
mod water_normal;

pub(crate) use byte::{BYTE_MAX, byte_of, whole_byte};
pub use cloud_shade::{CLOUD_SHADE_TEXELS, cloud_shade_pixel};
pub use ground_detail::{GROUND_DETAIL_BASE, GROUND_DETAIL_TEXELS, ground_detail_pixel};
pub use painted::painted;
pub use water_normal::{WATER_NORMAL_TEXELS, water_normal_pixel};
