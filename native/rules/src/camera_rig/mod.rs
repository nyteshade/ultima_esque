//! The camera that follows the avatar: behind it in third person, orbiting and zooming,
//! or through its eyes. Mirrors `createCameraRig` in `renderer/camera.js`.
//!
//! - `camera_rig.rs`: [`CameraRig`], the rig's state, its zoom and its two views.
//! - `update.rs`: `CameraRig::update`, one frame of following.
//! - `look.rs`: [`Look`], the pointer drag and scroll of one frame.
//! - `camera_view.rs`: [`CameraView`], where the camera is and what it looks at.
//!
//! Rooms are not here: `setEnvironment`, which shuts the camera inside a building, comes
//! with interiors in phase 7.

mod camera_rig;
mod camera_view;
mod look;
mod update;
mod view_field;

pub use camera_rig::{CameraRig, ZOOM_FAR_TILES, ZOOM_MIDDLE_TILES, ZOOM_NEAR_TILES};
pub use camera_view::CameraView;
pub use look::Look;
pub use view_field::{
  FIELD_OF_VIEW_DEGREES, WIDEST_KEPT_FROM, field_of_view_radians, half_height_tangent,
};
