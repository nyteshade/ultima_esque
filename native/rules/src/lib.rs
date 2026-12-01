//! Ports of the plain rule modules in `renderer/`: where things stand, who stands about,
//! what the place is like and what people say. No GPU and no window.
//!
//! Each file names the JavaScript module it mirrors and uses the same number types and
//! the same order of operations, taking every JavaScript-only number behaviour from
//! `world::js_number`. The tests in `tests/js_parity/` hold each port to the answers its
//! original gives, from fixtures written by `tools/fixtures/`: bit for bit, except the
//! rules that call sine or cosine, which are held to one stated tolerance.
//!
//! Besides the ten rules of phase 0 there is what the avatar needs (phase 2): `collision`
//! and `avatar` (where it can stand and how it moves), `character` (the jointed figure
//! and its pose), `camera_rig` (the camera that follows it), and the two rules the
//! picture is lit and coloured by, `daylight` and `ground_color`, with `color`, the
//! arithmetic three.js does on colours.
//!
//! Phase 3 adds what the light and the sky follow: `day_clock` (the 24-minute day),
//! `lighting` (the sun's and the sky's light and the ground the shadows cover),
//! `atmosphere` (what the weather does to both, and the colour of the haze), `sky` (the
//! dome, the stars and what shows when), `moon` (its face at a phase), `fog` (how far the
//! haze lets the eye see) and `post` (the figures of the last steps of a frame). `fog` and
//! `post` mirror JavaScript that only runs in a page or on the GPU, so they have no
//! fixture.
//!
//! Phase 4 adds the water and the cold: `map_repeat` (sizes that fit a wrapping map a
//! whole number of times, which every pattern laid over the world is given), `sea_ice`
//! fitted by it, `water_surface` (the swell, the tide riding under it, the grid the
//! surface is drawn as and what the weather does to it), `shore` (the figures of the
//! foam, the damp sand and the seabed's light), `underwater` (the view from below the
//! surface), `textures` (the wave, grain and floe maps, texel by texel), `ripple_rings`,
//! `swimmer_rings` and `bubble_stream` (the marks a swimmer leaves). All have fixtures;
//! what the shaders do with `shore`'s and `water_surface`'s colour figures runs on the
//! GPU in both versions, so only the figures are held.
//!
//! Phase 5 adds the things on the land, each mirroring a plain module the browser's chunk
//! builders now call: `chunk_place` (where a place is inside the chunk that draws it),
//! `prop_instances` and `far_stand_ins` (how a prop record stands and what stands in for
//! a tree from afar), `models` (what a model number or name stands for, and the glass
//! that glows after dark), `hedge_runs`, `signpost_sites`, `chunk_fixture_sites`
//! (landmarks, chimneys, mills, bridges), `harbour_fittings`, `farmhand_work`,
//! `out_of_doors` and `frame_step` (who is out and how the frame's time is taken),
//! `place_rule` (entrances, doors, people and the way back out), `grass`, `footprints`,
//! `falling_leaves`, `dust_puffs` and `lantern`. `waystone_gates` and `gate_crossing` are
//! the gates that stand at the waystones by night.
//!
//! Phase 6 is `weather` and `wet_ground` (how wet rain leaves the ground); phase 7 is `people`, `wildlife`, `outdoor_life`, `breath`, the
//! newer rules of `interiors`, `hud` and `keys`; phase 8 is `audio`. Each folder's
//! `mod.rs` lists what it holds.
//! `facing` (which way a thing faces that is going somewhere) and `dry_ground` (ground
//! the sea never reaches) are each one rule that people and wildlife both call.
//!
//! To add a rule: write `tools/fixtures/cases/<name>.cases.mjs`, run `npm run fixtures`,
//! port the module here and add a test that reads `native/fixtures/<name>.json`.

pub mod atmosphere;
pub mod audio;
pub mod avatar;
pub mod breath;
mod bubble_stream;
mod bystanders;
mod camera_rig;
pub mod character;
pub mod chunk_fixture_sites;
pub mod chunk_place;
mod collision;
pub mod color;
pub mod day_clock;
pub mod daylight;
pub mod dry_ground;
pub mod dust_puffs;
pub mod facing;
pub mod falling_leaves;
pub mod far_stand_ins;
pub mod farmhand_work;
mod figure_look;
pub mod fog;
pub mod footprints;
pub mod frame_step;
pub mod gate_crossing;
pub mod grass;
mod ground_color;
pub mod harbour_fittings;
pub mod harbour_site;
pub mod hedge_rule;
pub mod hedge_runs;
pub mod hud;
pub mod interiors;
pub mod keys;
pub mod lamp_light;
pub mod lantern;
pub mod lighting;
pub mod map_repeat;
pub mod mill_site;
pub mod models;
pub mod moon;
pub mod out_of_doors;
pub mod outdoor_life;
pub mod people;
pub mod place_rule;
pub mod post;
pub mod prop_instances;
mod ripple_rings;
mod rules_error;
pub mod sea_ice;
pub mod shore;
pub mod signpost_sites;
pub mod sky;
mod spot;
mod swimmer_rings;
mod terrain_id_at;
mod terrain_index;
pub mod textures;
pub mod tide_height;
pub mod underwater;
pub mod water_surface;
pub mod waystone_gates;
pub mod weather;
pub mod wet_ground;
pub mod whereabouts;
pub mod wildlife;

pub use bubble_stream::{
  BUBBLE_COLOR, BUBBLE_COUNT, BUBBLE_OPACITY, BUBBLE_ROUGHNESS, BubbleStream, ShownBubble,
};
pub use bystanders::{
  Bystander, Bystanders, Scarecrow, Trade, angler_of, farmhands_of, lightkeeper_of, miller_of,
  scarecrow_of,
};
pub use camera_rig::{
  CameraRig, CameraView, FIELD_OF_VIEW_DEGREES, Look, WIDEST_KEPT_FROM, ZOOM_FAR_TILES,
  ZOOM_MIDDLE_TILES, ZOOM_NEAR_TILES, field_of_view_radians, half_height_tangent,
};
pub use collision::{Collision, Footing, PropColliders, SIDESTEPS, Surface};
pub use figure_look::{FigureLook, Hat};
pub use ground_color::{GroundCover, GroundMade, GroundPalette, ground_color};
pub use ripple_rings::{
  RING_BAND, RING_COUNT, RING_LIFE, RING_LIFT, RING_SIDES, RippleRings, ShownRing, ring_glow,
  ring_radius,
};
pub use rules_error::RulesError;
pub use spot::Spot;
pub use swimmer_rings::{
  MOVING_FROM, SPLASH_SIZES, STROKE_SIZE, STROKES_MOVING, STROKES_TREADING, Swimmer, SwimmerRings,
  TREADING_SIZE, WADING_FROM, is_wading,
};
