//! The furniture of the spinner and the weaver, one piece per file.

mod loom;
mod spinning_wheel;

pub(super) use loom::{loom, loom_extent};
pub(super) use spinning_wheel::{spinning_wheel, spinning_wheel_extent};
