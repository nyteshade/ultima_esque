//! The text on screen: what the readout says and that the font can draw all of it.

use std::collections::BTreeSet;

use game::{FrameSummary, GameHud, HELP_TEXT, HudFacts, building_words, room_path};
use models::{BuildingKind, RoomUse};
use render::{PanelCorner, PanelStyle, glyph_bits};
use rules::avatar::Notice;
use rules::hud::{WRITE_EVERY_MS, mode_text};
use rules::place_rule::PATH_BETWEEN;
use rules::waystone_gates::{GATE_MONTH, GateSky, NearestGate, gate_notice, gate_rings};
use rules::weather::{DRY_WIND, WeatherKind};

use super::meridian::meridian;

/// Every purpose a room can have.
const ROOM_USES: [RoomUse; 30] = [
  RoomUse::Living,
  RoomUse::Bedroom,
  RoomUse::TapRoom,
  RoomUse::CommonHall,
  RoomUse::Dormitory,
  RoomUse::Shop,
  RoomUse::Store,
  RoomUse::Sanctum,
  RoomUse::GreatHall,
  RoomUse::ThroneHall,
  RoomUse::MillRoom,
  RoomUse::TowerFloor,
  RoomUse::LampRoom,
  RoomUse::Stable,
  RoomUse::GuardRoom,
  RoomUse::Kitchen,
  RoomUse::Garret,
  RoomUse::Barn,
  RoomUse::Forge,
  RoomUse::Granary,
  RoomUse::Corridor,
  RoomUse::Chamber,
  RoomUse::Workroom,
  RoomUse::Buttery,
  RoomUse::Pantry,
  RoomUse::Nave,
  RoomUse::Vestry,
  RoomUse::Antechamber,
  RoomUse::HayLoft,
  RoomUse::WindlassRoom,
];

/// Names of the graphics APIs the readout's frame line can end with (`Gpu::backend_name`).
const BACKENDS: [&str; 6] = [
  "Metal",
  "Vulkan",
  "DirectX 12",
  "OpenGL",
  "WebGPU",
  "no GPU",
];

/// The avatar standing still on foot at a place, in tiles, out of doors.
fn standing_at(x_tiles: f64, y_tiles: f64) -> HudFacts {
  HudFacts {
    x_tiles,
    y_tiles,
    altitude_meters: 0.0,
    speed_tiles: 0.0,
    flying: false,
    submerged: false,
    swimming: false,
    notice: "",
    view_width_tiles: 11.0,
    room: None,
    at_mouth: false,
  }
}

#[test]
fn the_font_draws_every_character_the_readout_and_its_notices_can_hold() {
  let world = meridian();
  let manifest = &world.manifest;
  let mut texts: Vec<String> = vec![HELP_TEXT.to_owned(), PATH_BETWEEN.to_owned()];

  texts.extend(
    manifest
      .landmarks
      .iter()
      .map(|landmark| landmark.name.clone()),
  );
  texts.extend(manifest.terrains.iter().map(|terrain| terrain.id.clone()));
  texts.extend(WeatherKind::ALL.map(|kind| kind.name().to_owned()));
  texts.push(DRY_WIND.to_owned());
  texts.extend(BACKENDS.map(str::to_owned));
  texts.extend(
    [Notice::None, Notice::CannotLandHere, Notice::TooSteep].map(|notice| notice.text().to_owned()),
  );

  for flags in 0..8_u8 {
    texts.push(mode_text(flags & 1 == 1, flags & 2 == 2, flags & 4 == 4).to_owned());
  }

  for kind in BuildingKind::ALL {
    texts.push(building_words(kind));

    for purpose in ROOM_USES {
      texts.push(room_path(kind, Some(purpose)));
    }
  }

  // What the gate at every waystone says at every hour of every night of the moon's month.
  let rings = gate_rings(&manifest.landmarks, GATE_MONTH);
  let mut notices = BTreeSet::new();

  for stone in 0..rings.stones.len() {
    for day in 0..8_u32 {
      for hour in 0..24_u32 {
        let (hour, days) = (f64::from(hour), f64::from(day));

        notices.insert(gate_notice(
          &rings,
          Some(NearestGate { stone, meters: 0.0 }),
          &GateSky::at(hour, days),
          hour,
        ));
      }
    }
  }

  // Each kind of notice the gates give: leads to a stone, opens within the hour, in some
  // hours; and the waystones with no ring, if any.
  assert!(
    notices
      .iter()
      .any(|notice| notice.starts_with("The gate leads to"))
  );
  assert!(
    notices
      .iter()
      .any(|notice| notice.ends_with("within the hour"))
  );
  assert!(notices.iter().any(|notice| notice.ends_with(" hours")));
  texts.extend(notices);

  // The readout itself, written by the rule at places all over the map, a flight, an
  // indoor room, a notice, a prompt, and the steadiness line.
  let mut hud = GameHud::new(world.as_ref(), "Metal");

  for (index, landmark) in manifest.landmarks.iter().enumerate() {
    let mut facts = standing_at(landmark.x, landmark.y);

    facts.flying = index % 2 == 0;
    facts.notice = Notice::TooSteep.text();
    facts.room = (index % 3 == 0).then(|| room_path(BuildingKind::Inn, Some(RoomUse::TapRoom)));
    hud
      .write_now(
        world.as_ref(),
        16.7,
        &facts,
        "rain",
        21.5,
        "The gate leads to x",
      )
      .unwrap();
    texts.extend(hud.readout().iter().cloned());
  }

  texts.push(
    FrameSummary {
      frames: 60,
      mean_milliseconds: 16.7,
      worst_milliseconds: 33.4,
      target_hertz: 60.0,
      missed: 1,
    }
    .overlay_line(),
  );

  let characters: BTreeSet<char> = texts.iter().flat_map(|text| text.chars()).collect();
  let lacking: Vec<char> = characters
    .iter()
    .copied()
    .filter(|character| glyph_bits(*character).is_none())
    .collect();

  assert!(lacking.is_empty(), "no glyph for {lacking:?}");
  // Letters of both cases, the digits, and the HUD's marks.
  assert!(
    characters.len() > 60,
    "only {} characters checked",
    characters.len()
  );
  assert!(characters.contains(&'·') && characters.contains(&'›'));
}

#[test]
fn the_readout_says_what_the_browser_version_says_line_for_line() {
  let world = meridian();
  let landmark = &world.manifest.landmarks[0];
  let mut hud = GameHud::new(world.as_ref(), "Metal");
  let facts = standing_at(landmark.x, landmark.y);

  // Nothing is written until frames add up to the rule's 200 ms.
  assert!(
    !hud
      .frame(
        world.as_ref(),
        WRITE_EVERY_MS / 2.0,
        &facts,
        "clear",
        9.25,
        ""
      )
      .unwrap()
  );
  assert!(hud.readout().is_empty());
  assert!(
    hud
      .frame(
        world.as_ref(),
        WRITE_EVERY_MS / 2.0,
        &facts,
        "clear",
        9.25,
        ""
      )
      .unwrap()
  );

  let lines = hud.readout();

  // Standing at the landmark it is named alone, then the rule's seven lines and the frame.
  assert_eq!(lines[0], landmark.name);
  assert!(lines[1].starts_with("tile     "), "{lines:?}");
  assert!(lines[2].starts_with("terrain  "));
  assert_eq!(lines[3], "speed    0.0 tiles/s");
  assert_eq!(lines[4], "mode     on foot");
  assert_eq!(lines[5], "view     11 tiles wide");
  assert_eq!(lines[6], "weather  clear");
  assert_eq!(lines[7], "time     09:15");
  assert!(lines[8].starts_with("frame    ") && lines[8].ends_with(" · Metal"));
  // And the nearest way down into a dungeon, how far and which way.
  assert!(
    lines[9].starts_with("way down ") && lines[9].contains(" tiles "),
    "{lines:?}"
  );
  assert_eq!(lines.len(), 10);

  // A notice from the gates comes after a blank line, and indoors the place is the room.
  let mut inside = facts.clone();

  inside.room = Some(room_path(BuildingKind::Inn, Some(RoomUse::TapRoom)));
  hud
    .write_now(
      world.as_ref(),
      10.0,
      &facts,
      "clear",
      22.0,
      "The gate leads to Somewhere tonight",
    )
    .unwrap();
  assert_eq!(hud.readout()[hud.readout().len() - 2], "");
  assert_eq!(
    hud.readout().last().unwrap(),
    "The gate leads to Somewhere tonight"
  );
  hud
    .write_now(world.as_ref(), 10.0, &inside, "clear", 22.0, "")
    .unwrap();
  assert_eq!(hud.readout()[1], "inside   inn › tap room");
}

#[test]
fn the_panels_stand_where_the_browser_version_puts_them_and_h_hides_them_all() {
  let world = meridian();
  let landmark = &world.manifest.landmarks[0];
  let mut hud = GameHud::new(world.as_ref(), "Metal");

  // Before anything is written only the help line has words.
  assert!(hud.panels()[0].lines.is_empty());
  hud
    .write_now(
      world.as_ref(),
      8.0,
      &standing_at(landmark.x, landmark.y),
      "clear",
      12.0,
      "",
    )
    .unwrap();
  hud.set_steadiness("60 Hz · 0 of 60 missed · worst 16.9 ms".to_owned());

  let panels = hud.panels();

  assert_eq!(panels.len(), 3);
  assert_eq!(
    (panels[0].corner, panels[0].style),
    (PanelCorner::TopLeft, PanelStyle::Readout)
  );
  assert_eq!(
    (panels[1].corner, panels[1].style),
    (PanelCorner::BottomLeft, PanelStyle::Help)
  );
  assert_eq!(panels[1].lines, [HELP_TEXT]);
  assert_eq!(panels[2].corner, PanelCorner::TopRight);

  hud.toggle();
  assert!(hud.panels().is_empty());
  hud.toggle();
  assert_eq!(hud.panels(), panels);
}
