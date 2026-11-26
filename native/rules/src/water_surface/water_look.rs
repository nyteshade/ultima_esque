//! The figures of the water's colour. Mirrors the constants of the same names in
//! `renderer/water-surface.js`, which `renderer/water.js` builds its material from. The
//! native water shader takes them from here (rule 17 of the guidelines); what it does
//! with them runs on the GPU in both versions, so only the figures are held to the
//! JavaScript by a fixture.

/// How rough ice is to light, 0–1. Same value as `ICE_ROUGHNESS`.
pub const ICE_ROUGHNESS: f64 = 0.9;

/// Colour of sea ice, in linear red, green and blue. Same values as `ICE_COLOR`.
pub const ICE_COLOR: [f64; 3] = [0.66, 0.7, 0.75];

/// Seen at a glancing angle the water takes this share of the sky's colour. Same value as
/// `SKY_SHARE`.
pub const SKY_SHARE: f64 = 0.75;

/// How sharply that comes on toward the horizon: the power the glancing angle is raised
/// to. Same value as `GLANCE_POWER`.
pub const GLANCE_POWER: f64 = 3.0;

/// Looked at straight down, the water is this much clearer than its terrain's opacity
/// says. Same value as `CLEARER_STRAIGHT_DOWN`.
pub const CLEARER_STRAIGHT_DOWN: f64 = 0.1;

/// Toward the horizon the water is this opaque. Same value as `OPACITY_AT_A_GLANCE`.
pub const OPACITY_AT_A_GLANCE: f64 = 0.97;

/// Colour of water in a world whose water terrain names none, as red, green and blue
/// bytes. Same value as `DEFAULT_COLOR` (`#1f6a94`).
pub const DEFAULT_COLOR: [u8; 3] = [0x1f, 0x6a, 0x94];

/// Opacity of water in a world whose water terrain names none. Same value as
/// `DEFAULT_OPACITY`.
pub const DEFAULT_OPACITY: f64 = 0.8;
