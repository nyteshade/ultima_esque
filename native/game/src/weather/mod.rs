//! The weather of a run: the one state every way of drawing a frame steps, and what each
//! frame draws of it.
//!
//! - `weather_run.rs`: [`WeatherRun`], the rules' weather and everything it brings, stepped
//!   frame by frame; `weather_scene.rs`: what a frame draws of it (`WeatherRun::scene`);
//!   `strike.rs`: `Strike`, the bolt of the last strike and where it fell.
//! - `weather_now.rs`: [`WeatherNow`], what the light and the haze read of it.
//! - `chimney_smoke.rs`: [`ChimneySmoke`], the smoke of the chimneys near the camera;
//!   `hearth_smoke.rs`: [`HearthSmoke`], the smoke of the fires inside the rooms near it;
//!   `hearth_puff.rs`: [`hearth_puff_at`], where one puff of a hearth's smoke is.
//! - `weather_frame.rs`: [`weather_frame`], one frame's weather and light, with
//!   `smoke_frame`, the smoke's part of it, which a picture runs again once its view is
//!   built, and [`weather_ahead`], the weather run on before the first frame; `weather_times.rs`:
//!   [`WeatherTimes`], how long each part of that step took.

mod chimney_smoke;
mod hearth_puff;
mod hearth_smoke;
mod strike;
mod weather_frame;
mod weather_now;
mod weather_run;
mod weather_scene;
mod weather_times;

pub use chimney_smoke::ChimneySmoke;
pub use hearth_puff::{HEARTH_PUFFS, HEARTH_RISE, HearthPuff, hearth_puff_at};
pub use hearth_smoke::HearthSmoke;
pub(crate) use weather_frame::smoke_frame;
pub use weather_frame::{weather_ahead, weather_frame};
pub use weather_now::WeatherNow;
pub use weather_run::WeatherRun;
pub use weather_times::WeatherTimes;
