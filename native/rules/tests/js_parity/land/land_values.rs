//! What the tests of the things on the land share: how a fixture's values are read as a
//! chunk, a manifest or a prop record, and how an answer is written as the JavaScript
//! value it stands for.

use fixture_support::JsValue;
use rules::FigureLook;
use rules::chunk_place::ChunkPlace;
use rules::color::{Rgb, hex_text};
use world::js_number::to_int32;
use world::{Manifest, PropRecord};

/// A chunk's column or row out of a fixture.
pub(crate) fn chunk(value: &JsValue) -> i32 {
  let number = value.number();
  let whole = to_int32(number);

  assert!(f64::from(whole) == number, "{number} is no chunk");

  whole
}

/// The made-up world's manifest cut into chunks of `chunk_tiles` tiles, with tiles of
/// `tile_size_meters` meters, as two values of a fixture case give them.
pub(crate) fn cut(
  manifest: &Manifest,
  chunk_tiles: &JsValue,
  tile_size_meters: &JsValue,
) -> Manifest {
  Manifest {
    chunk_tiles: chunk_tiles.count(),
    tile_size_meters: tile_size_meters.number(),
    ..manifest.clone()
  }
}

/// The manifest with one terrain's ID changed to a name no rule knows.
pub(crate) fn without_terrain(manifest: &Manifest, id: &str) -> Manifest {
  let mut changed = manifest.clone();

  for terrain in &mut changed.terrains {
    if terrain.id == id {
      "nothing".clone_into(&mut terrain.id);
    }
  }

  changed
}

/// A prop record with the place, turn, size and tint a fixture case gives, in the order
/// `localX, localZ, rotation, scale, tint`.
pub(crate) fn record(values: &[JsValue]) -> PropRecord {
  PropRecord {
    model: 0,
    local_x: values[0].number(),
    local_z: values[1].number(),
    rotation: values[2].number(),
    scale: values[3].number(),
    tint: values[4].number(),
  }
}

/// A place in a chunk, as `{ x, y, z }`.
pub(crate) fn place(place: ChunkPlace) -> JsValue {
  JsValue::object([
    ("x", place.x.into()),
    ("y", place.y.into()),
    ("z", place.z.into()),
  ])
}

/// A place in a chunk, or `null`.
pub(crate) fn place_or_null(found: Option<ChunkPlace>) -> JsValue {
  found.map_or(JsValue::Null, place)
}

/// Three channels as a list.
pub(crate) fn rgb(color: Rgb) -> JsValue {
  color.into_iter().map(JsValue::from).collect()
}

/// A colour as the `#rrggbb` text the JavaScript holds.
pub(crate) fn hex(color: [u8; 3]) -> JsValue {
  hex_text(color).as_str().into()
}

/// A figure's look as the object `createCharacter` is given, with only the entries the
/// look sets.
pub(crate) fn look(look: &FigureLook) -> JsValue {
  let mut entries = vec![
    ("tunic", hex(look.tunic)),
    ("hose", hex(look.hose)),
    ("cloak", hex(look.cloak)),
    ("hat", look.hat.id().into()),
  ];

  if let Some(hair) = look.hair {
    entries.push(("hair", hex(hair)));
  }

  if let Some(girth) = look.girth {
    entries.push(("girth", girth.into()));
  }

  named(entries)
}

/// An object with these entries, however many.
pub(crate) fn named(entries: Vec<(&'static str, JsValue)>) -> JsValue {
  JsValue::Object(
    entries
      .into_iter()
      .map(|(key, value)| (key.to_owned(), value))
      .collect(),
  )
}

/// A list of numbers.
pub(crate) fn numbers(values: &[f64]) -> JsValue {
  values.iter().copied().map(JsValue::from).collect()
}

/// A place in a list, as JavaScript holds the number.
pub(crate) fn position(at: usize) -> JsValue {
  u32::try_from(at).expect("a short list").into()
}

/// A place in a list, or `null` for nothing found.
pub(crate) fn position_or_null(found: Option<usize>) -> JsValue {
  found.map_or(JsValue::Null, position)
}
