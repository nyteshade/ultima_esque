//! The weather as it is drawn: the cloud layer and the shadows it throws, rain, snow and
//! blown dust, the bolt of a strike, the rainbow, the aurora, shooting stars and chimney
//! smoke. When each shows, where and how strongly is answered by `rules::weather` (and
//! `rules::interiors::smoke_puffs`); this only draws it, in the one picture pass
//! (`scene/draw.rs`).
//!
//! - `scene_weather.rs`: [`SceneWeather`], what a frame shows of the weather, with its parts
//!   `cloud_sky.rs` ([`CloudSky`]), `scene_falling.rs` ([`SceneFalling`]), `scene_bolt.rs`
//!   ([`SceneBolt`]) and `scene_smoke.rs` ([`SceneSmoke`], [`SmokePuff`]).
//! - `cloud_map.rs`: `CloudMap`, the painted cloud map on the GPU, which the frame's group
//!   carries for the layer and every shadow; `cloud_map_place.rs`: [`cloud_map_place`] and
//!   [`cloud_map_per_meter`], where it is read for a point on the ground.
//! - `weather_renderer.rs`: `WeatherRenderer`, every pipeline below and the order they are
//!   drawn in; `weather_group.rs` and `weather_values.rs`: `WeatherGroup` and
//!   `WeatherValues`, what they are told each frame, declared in `weather.wgsl`;
//!   `weather_pipeline.rs`: `weather_pipeline`, how each is built.
//! - `cloud_renderer.rs` and `clouds.wgsl`: `CloudRenderer`, the layer.
//! - `precipitation_renderer.rs` and `precipitation.wgsl`: `PrecipitationRenderer`;
//!   `drop_instance.rs`: [`DropInstance`], one drop.
//! - `bolt_renderer.rs` and `bolt.wgsl`: `BoltRenderer`; `bolt_corners.rs`:
//!   [`bolt_corners`], its two ribbons.
//! - `bow_renderer.rs` and `bow.wgsl`: `BowRenderer`, the rainbow.
//! - `aurora_renderer.rs` and `aurora.wgsl`: `AuroraRenderer`; `aurora_vertex.rs`:
//!   [`AuroraVertex`], its curtains; `aurora_rays.rs`: [`aurora_ray_texels`], their rays.
//! - `meteor_renderer.rs` and `meteor.wgsl`: `MeteorRenderer`, a shooting star.
//! - `smoke_renderer.rs` and `smoke.wgsl`: `SmokeRenderer`; `puff_instance.rs`:
//!   [`PuffInstance`], one puff.
//! - `wet_constants.rs`: `wet_constants`, how rain darkens the ground and the roofs and
//!   gives them a sheen, for their shaders.

mod aurora_rays;
mod aurora_renderer;
mod aurora_vertex;
mod bolt_corners;
mod bolt_renderer;
mod bow_renderer;
mod cloud_map;
mod cloud_map_place;
mod cloud_renderer;
mod cloud_sky;
mod drop_instance;
mod meteor_renderer;
mod precipitation_renderer;
mod puff_instance;
mod scene_bolt;
mod scene_falling;
mod scene_smoke;
mod scene_weather;
mod smoke_renderer;
mod weather_group;
mod weather_pipeline;
mod weather_renderer;
mod weather_values;
mod wet_constants;

pub use aurora_rays::aurora_ray_texels;
pub use aurora_vertex::AuroraVertex;
pub use bolt_corners::bolt_corners;
pub(crate) use cloud_map::CloudMap;
pub use cloud_map_place::{cloud_map_per_meter, cloud_map_place};
pub use cloud_sky::CloudSky;
pub use drop_instance::DropInstance;
pub use puff_instance::PuffInstance;
pub use scene_bolt::SceneBolt;
pub use scene_falling::SceneFalling;
pub use scene_smoke::{SceneSmoke, SmokePuff};
pub use scene_weather::SceneWeather;
pub(crate) use weather_renderer::WeatherRenderer;
pub(crate) use wet_constants::wet_constants;
