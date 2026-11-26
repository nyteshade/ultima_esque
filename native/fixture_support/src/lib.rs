//! Reads the fixture files and compares answers bit for bit, or within one stated
//! tolerance for the rules that call sine and cosine. Only tests use this crate.

mod closeness;
mod fixture;
mod fixture_case;
mod grids;
mod js_value;
mod paths;

pub use fixture::Fixture;
pub use grids::Grids;
pub use js_value::JsValue;
pub use paths::repository_root;
