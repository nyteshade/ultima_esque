//! One solid piece of the figure.

use super::joint::Joint;
use super::material::Material;
use super::shape::Shape;

/// One solid piece of the figure: a `Mesh` in character.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
  /// The joint it hangs from and moves with.
  pub joint: Joint,
  /// Its form.
  pub shape: Shape,
  /// Where its middle is, in meters from the joint: x to the figure's +x side, y up, z the
  /// way the figure faces.
  pub position: [f64; 3],
  /// How far it is turned about its own vertical axis, in radians.
  pub turn_y: f64,
  /// What it is made of.
  pub material: Material,
}
