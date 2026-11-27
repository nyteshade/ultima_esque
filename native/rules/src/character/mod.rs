//! The jointed figure: what it is made of and how its limbs move. Mirrors
//! `renderer/character/character.js`, and the traveller's kit from `renderer/avatar.js`.
//!
//! - `figure.rs`: [`Figure`], the joints and parts of the traveller.
//! - `joint.rs`: [`Joint`], a hinge of the figure, and [`JOINTS`], all of them.
//! - `part.rs`: [`Part`], one solid piece hung from a joint.
//! - `shape.rs`: [`Shape`], the form of a part.
//! - `material.rs`: [`Material`], what a part is made of.
//! - `stance.rs`: [`Stance`], what the figure is doing.
//! - `gait.rs`: [`Gait`], what a figure carries from one frame to the next.
//! - `figure_pose.rs`: [`FigurePose`], the angle of every joint for one frame.
//! - `animate.rs`: [`animate`], the rule that moves the limbs.
//! - `seated_at.rs`: [`seated_at`], how high a sitter is put.

mod animate;
mod figure;
mod figure_pose;
mod gait;
mod joint;
mod material;
mod part;
mod seated_at;
mod shape;
mod stance;

pub use animate::animate;
pub use figure::Figure;
pub use figure_pose::FigurePose;
pub use gait::Gait;
pub use joint::{JOINTS, Joint};
pub use material::Material;
pub use part::Part;
pub use seated_at::seated_at;
pub use shape::Shape;
pub use stance::Stance;
