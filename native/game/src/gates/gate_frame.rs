//! What one frame shows of a crossing between gates.

/// What a frame shows of the avatar's dealings with the gates. The default is a frame with
/// no avatar, or one far from every waystone: nothing faded and nothing said.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GateFrame {
  /// How far the picture is faded to the dark a crossing passes through, 0 clear to 1 dark
  /// (`GateTravelStep::dark`).
  pub dark: f64,
  /// What the HUD says of the gate at hand, or nothing (`GateTravelStep::notice`).
  pub notice: String,
}
