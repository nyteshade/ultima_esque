//! The frame's list of lamps keeps the lamps that light the way ahead of the lit windows,
//! and the nearest of each.

use render::{Lamp, MOST_LAMPS, MOST_OUTDOOR_LAMPS};

/// A lamp out of doors at `east` meters, `window` or not.
fn lamp(east: f64, window: bool) -> Lamp {
  Lamp {
    at: [east, 1.0, 0.0],
    color: [1.0; 3],
    power: 1.0,
    reach: 6.0,
    decay: 2.0,
    radius: 0.1,
    flame: [0.0; 2],
    room: None,
    facing: None,
    window,
  }
}

/// The lamps the list keeps, in the order it keeps them: the rule `LightList::write` sorts
/// by, without a GPU to write them to.
fn kept(lamps: &[Lamp]) -> Vec<Lamp> {
  let (outdoors, indoors): (Vec<&Lamp>, Vec<&Lamp>) =
    lamps.iter().partition(|lamp| lamp.room.is_none());
  let (windows, way): (Vec<&Lamp>, Vec<&Lamp>) = outdoors.into_iter().partition(|lamp| lamp.window);
  let mut kept: Vec<Lamp> = way.into_iter().take(MOST_OUTDOOR_LAMPS).copied().collect();
  let left = MOST_OUTDOOR_LAMPS - kept.len();

  kept.extend(windows.into_iter().take(left).copied());
  let left = MOST_LAMPS - kept.len();

  kept.extend(indoors.into_iter().take(left).copied());
  kept.sort_by_key(|lamp| (lamp.room.unwrap_or(usize::MAX), lamp.window));

  kept
}

#[test]
fn a_full_street_keeps_every_street_lamp_and_drops_the_farthest_windows() {
  // A busy square: more lit windows than the street's share of the list holds, and a few
  // street lamps behind them.
  let mut lamps: Vec<Lamp> = (0..MOST_LAMPS)
    .map(|at| lamp(f64::from(u32::try_from(at).unwrap()) * 0.1, true))
    .collect();

  lamps.extend((0..8).map(|at| lamp(100.0 + f64::from(at), false)));

  let kept = kept(&lamps);

  assert_eq!(
    kept.iter().filter(|lamp| !lamp.window).count(),
    8,
    "every street lamp is kept"
  );
  assert_eq!(
    kept.iter().filter(|lamp| lamp.window).count(),
    MOST_OUTDOOR_LAMPS - 8,
    "the windows fill what the street lamps leave of the street's share"
  );
  // The windows kept are the nearest: the farthest of them is the one at the list's edge.
  let farthest = kept
    .iter()
    .filter(|lamp| lamp.window)
    .map(|lamp| lamp.at[0])
    .fold(0.0_f64, f64::max);

  assert!(
    farthest < 100.0,
    "a window {farthest} m off was kept ahead of a nearer one"
  );
}

#[test]
fn the_windows_come_after_the_lamps_that_light_the_way() {
  let lamps = [lamp(0.0, true), lamp(1.0, false), lamp(2.0, true)];
  let kept = kept(&lamps);

  assert_eq!(kept.len(), 3);
  assert!(!kept[0].window, "a street lamp comes first");
  assert!(kept[1].window && kept[2].window, "the windows come last");
}

#[test]
fn a_room_the_street_cannot_see_never_crowds_the_streets_own_light_out() {
  // A town square at night: more room lamps than the list holds, and the street's own
  // lamps and windows behind them.
  let mut lamps: Vec<Lamp> = (0..MOST_LAMPS)
    .map(|at| Lamp {
      room: Some(at % 8),
      ..lamp(f64::from(u32::try_from(at).unwrap()) * 0.1, false)
    })
    .collect();

  lamps.push(lamp(1.0, false));
  lamps.push(lamp(2.0, true));

  let kept = kept(&lamps);

  assert_eq!(
    kept.len(),
    MOST_LAMPS,
    "the rooms fill what the street leaves"
  );
  assert!(
    kept.iter().any(|lamp| lamp.room.is_none() && !lamp.window),
    "the street lamp was crowded out by the rooms"
  );
  assert!(
    kept.iter().any(|lamp| lamp.window),
    "the lit window was crowded out by the rooms"
  );
}

#[test]
fn a_list_of_windows_alone_keeps_the_nearest_of_them() {
  let lamps: Vec<Lamp> = (0..MOST_LAMPS + 10)
    .map(|at| lamp(f64::from(u32::try_from(at).unwrap()), true))
    .collect();
  let kept = kept(&lamps);

  assert_eq!(kept.len(), MOST_OUTDOOR_LAMPS);
  let nearest = f64::from(u32::try_from(MOST_OUTDOOR_LAMPS).unwrap());

  assert_eq!(kept.len(), MOST_OUTDOOR_LAMPS);
  assert!(
    kept.iter().all(|lamp| lamp.at[0] < nearest),
    "a window past the nearest {MOST_OUTDOOR_LAMPS} was kept"
  );
}
