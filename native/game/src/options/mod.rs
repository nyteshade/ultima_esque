//! What the command line asked for.
//!
//! - `options.rs`: [`Options`], every choice, and the parser.
//! - `land_options.rs`: [`LandOptions`], the choices about what stands on the land.
//! - `mode.rs`: [`Mode`], which of the program's jobs to do.
//! - `weather.rs`: [`Weather`], the kinds of weather `--weather` accepts.
//! - `view_kind.rs`: [`ViewKind`], the cameras `--view` accepts.
//! - `usage.rs`: [`USAGE`], the text `--help` prints.

mod land_options;
mod mode;
mod options;
mod usage;
mod view_kind;
mod weather;

pub use land_options::{DetailChoice, LandOptions};
pub use mode::Mode;
pub(crate) use options::DEFAULT_FLY_PITCH_DEGREES;
pub use options::Options;
pub use usage::USAGE;
pub use view_kind::ViewKind;
pub use weather::Weather;
