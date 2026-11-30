//! The lit windows of the buildings round the camera, as lamps out of doors.

use models::Vec3;
use render::Lamp;
use rules::color::srgb_to_linear;
use rules::interiors::place_light::{LAMP_GLOW, WINDOW_GLOW, window_glow};
use rules::interiors::room_light::{
  WINDOW_LAMP_CLEAR, WINDOW_LAMP_DECAY, WINDOW_LAMP_OUTSIDE, WINDOW_LAMP_POWER, WINDOW_LAMP_REACH,
};

use crate::game_error::GameError;
use crate::land::{Land, Making, Subject};

/// One lit window of the buildings round a place, before the hour gives it a brightness.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ListedWindow {
  /// Where its light hangs: [`WINDOW_LAMP_OUTSIDE`] out from the middle of its glass, in
  /// meters east, above sea level and south on the map.
  pub(super) at: [f64; 3],
  /// How wide the window is, in meters: the radius of its light's source is half of it.
  pub(super) width: f64,
}

/// One building on the map, and how to place a point of its own space.
struct PlacedBuilding {
  /// Its origin on the map, in meters east, above sea level and south.
  origin: Vec3,
  /// How it is turned about the vertical, in radians.
  turn: f64,
}

impl PlacedBuilding {
  /// A point of the building's own space on the map.
  fn placed(&self, at: Vec3) -> [f64; 3] {
    let on_map = at.turned_y(self.turn) + self.origin;

    [on_map.x, on_map.y, on_map.z]
  }
}

/// The lit windows of every building within `reach` meters of (`x`, `z`) on `land`, the
/// nearest first. Only what the chunk builder's threads have built is listed
/// (`Making::OnlyBuilt`); the last part of the answer is false when something was left out
/// for that, to be listed again soon.
///
/// # Errors
///
/// [`GameError::Render`] when a settlement cannot be fitted to its ground.
pub(super) fn listed_windows(
  land: &Land,
  (x, z): (f64, f64),
  reach: f64,
) -> Result<(Vec<ListedWindow>, bool), GameError> {
  let mut windows: Vec<(f64, ListedWindow)> = Vec::new();
  let sites = land.sites_near_by(x, z, reach, Making::OnlyBuilt)?;
  let whole = sites.whole;

  for near in sites.items {
    for stood in &near.site.standings {
      let Subject::Building { plan, .. } = &stood.subject else {
        continue;
      };
      let building = PlacedBuilding {
        origin: Vec3::new(stood.x + near.shift.0, stood.y, stood.z + near.shift.1),
        turn: stood.turn,
      };

      for opening in &plan.openings {
        let Some(glass) = plan.window_glass(opening) else {
          continue;
        };
        // Out from the glass, and never inside the stone: a round tower's glass stands
        // most of a wall's depth in from the outside face.
        let out = WINDOW_LAMP_OUTSIDE.max(glass.face + WINDOW_LAMP_CLEAR);
        let at = building.placed(glass.middle + glass.outward * out);
        let away = (at[0] - x).hypot(at[2] - z);

        if away <= reach {
          windows.push((
            away,
            ListedWindow {
              at,
              width: glass.width,
            },
          ));
        }
      }
    }
  }

  windows.sort_by(|a, b| a.0.total_cmp(&b.0));

  Ok((
    windows.into_iter().map(|(_, window)| window).collect(),
    whole,
  ))
}

/// The light of one lit window at `hour`, from how dark it is, `night`, 0–1: the window's
/// own glow (`window_glow`) scaled to a lamp's strength, and its colour the lamplight's
/// (`LAMP_GLOW`, the colour `frame.lamp` gives every lit pane). `None` while the window
/// does not glow, as at noon.
#[must_use]
pub(super) fn window_lamp(window: &ListedWindow, night: f64, hour: f64) -> Option<Lamp> {
  let glow = window_glow(true, night, hour);

  if glow <= 0.0 {
    return None;
  }

  Some(Lamp {
    at: window.at,
    color: srgb_to_linear(hex(LAMP_GLOW)),
    // The glow at its brightest is `place_light::WINDOW_GLOW`; a window at this hour is
    // that share of it.
    power: WINDOW_LAMP_POWER * glow / WINDOW_GLOW,
    reach: WINDOW_LAMP_REACH,
    decay: WINDOW_LAMP_DECAY,
    // Half the window's width, as a window's light comes from the whole pane.
    radius: window.width / 2.0,
    // A window shows no flame: its light is the glow behind the glass.
    flame: [0.0; 2],
    room: None,
    facing: None,
    window: true,
  })
}

/// The three sRGB bytes of a colour written `#rrggbb`.
fn hex(color: &str) -> [u8; 3] {
  let byte = |at: usize| u8::from_str_radix(&color[at..at + 2], 16).unwrap_or(0);

  [byte(1), byte(3), byte(5)]
}
