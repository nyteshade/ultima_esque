//! What the tests of plans share: building an item from a call the fixture recorded,
//! and writing an item's or a plan's facts in the shape the fixtures hold.

use super::support::{kept, maybe_number, object, point, read_climate};
use fixture_support::JsValue;
use rules::interiors::furnishing::furniture::{
  Habits, altar, banner, barrel, bed, bench, bones, boulder, brazier, candle, cat, chest, counter,
  crate_of, hearth, mushrooms, person, pillar, rack, rug, sconce, shelves, stalagmite, stool,
  table, tableware, throne, tomb,
};
use rules::interiors::furnishing::yard::{
  BuildingLook, building, cart, fence, fountain, haystack, hedge, lamp, paving, plot, seat, stall,
  statue, tree, washing, well, woodpile,
};
use rules::interiors::furnishing::{Collider, Door, Item, Palette, Patch, Person};
use rules::interiors::rooms::plan_for;
use rules::interiors::{PlaceKind, RoomPlan};
use std::collections::BTreeMap;

/// An entry of an object the fixture holds, or `None` where it holds none by that name.
fn entry<'a>(value: Option<&'a JsValue>, name: &str) -> Option<&'a JsValue> {
  match value {
    Some(JsValue::Object(entries)) => entries.get(name),
    _ => None,
  }
}

/// A colour or a name the fixture may leave out.
fn maybe_text(value: Option<&JsValue>) -> Option<&'static str> {
  value.filter(|value| !value.is_missing()).map(kept)
}

/// A flag the fixture may leave out.
fn maybe_flag(value: Option<&JsValue>) -> Option<bool> {
  value
    .filter(|value| !value.is_missing())
    .map(JsValue::boolean)
}

/// A pair of numbers the fixture holds as `{ x, z }` or as a list of two.
fn maybe_pair(value: Option<&JsValue>) -> Option<(f64, f64)> {
  match value? {
    JsValue::List(pair) => Some((pair[0].number(), pair[1].number())),
    other => Some((other.field("x").number(), other.field("z").number())),
  }
}

/// Builds the item a recorded call made: `call` is `[builder's name, its arguments]`, as
/// the plan wrote them, with an argument the plan left out missing here too.
pub(super) fn built_from(call: &JsValue) -> Item {
  let args = call.list()[1].list();
  let (x, z) = (args[0].number(), args[1].number());
  let number = |index: usize| args[index].number();
  let or_default = |index: usize| maybe_number(args.get(index));
  let color = |index: usize| maybe_text(args.get(index));

  match call.list()[0].text() {
    "altar" => altar(x, z, color(2)),
    "banner" => banner(x, z, color(2)),
    "barrel" => barrel(x, z),
    "bed" => bed(x, z, color(2)),
    "bench" => bench(x, z, or_default(2)),
    "bones" => bones(x, z),
    "boulder" => boulder(x, z, or_default(2)),
    "brazier" => brazier(x, z),
    "candle" => candle(x, z, or_default(2)),
    "cat" => cat(x, z, color(2)),
    "chest" => chest(x, z),
    "counter" => counter(x, z, or_default(2)),
    "crate" => crate_of(x, z, or_default(2)),
    "hearth" => hearth(x, z, or_default(2)),
    "mushrooms" => mushrooms(x, z, color(2)),
    "person" => {
      let (looks, habits) = (args.get(3), args.get(5));
      let palette = Palette {
        tunic: maybe_text(entry(looks, "tunic")),
        hose: maybe_text(entry(looks, "hose")),
        cloak: maybe_text(entry(looks, "cloak")),
        hair: maybe_text(entry(looks, "hair")),
        skin: maybe_text(entry(looks, "skin")),
        hat: maybe_text(entry(looks, "hat")),
        skirt: maybe_flag(entry(looks, "skirt")),
        girth: maybe_number(entry(looks, "girth")),
        height: maybe_number(entry(looks, "height")),
      };
      let habits = Habits {
        bed: maybe_pair(entry(habits, "bed")),
        hours: maybe_pair(entry(habits, "hours")),
        trade: maybe_text(entry(habits, "trade")),
      };

      person(x, z, number(2), palette, or_default(4), habits)
    }
    "pillar" => pillar(x, z, or_default(2), or_default(3)),
    "rack" => rack(x, z),
    "rug" => rug(x, z, number(2), number(3), color(4)),
    "sconce" => sconce(x, z, number(2), maybe_flag(args.get(3))),
    "shelves" => shelves(x, z, number(2)),
    "stalagmite" => stalagmite(x, z, or_default(2)),
    "stool" => stool(x, z),
    "table" => table(x, z, or_default(2), or_default(3)),
    "tableware" => tableware(x, z, maybe_flag(args.get(2)), or_default(3)),
    "throne" => throne(x, z, color(2)),
    "tomb" => tomb(x, z),
    "building" => {
      let given = args.get(5);
      let look = BuildingLook {
        to: entry(given, "to").map(|to| PlaceKind::named(to.text()).unwrap()),
        label: maybe_text(entry(given, "label")),
        wall: maybe_text(entry(given, "wall")),
        roof: maybe_text(entry(given, "roof")),
        timber: maybe_flag(entry(given, "timber")),
        flat: maybe_flag(entry(given, "flat")),
        sign: maybe_text(entry(given, "sign")),
      };

      building(x, z, number(2), number(3), number(4), look)
    }
    "cart" => cart(x, z, or_default(2)),
    "fence" => fence(x, z, or_default(2)),
    "fountain" => fountain(x, z),
    "haystack" => haystack(x, z),
    "hedge" => hedge(x, z, number(2), number(3)),
    "lamp" => lamp(x, z),
    "paving" => paving(x, z, number(2), number(3), color(4)),
    "plot" => plot(x, z, number(2), number(3)),
    "seat" => seat(x, z, maybe_flag(args.get(2))),
    "stall" => stall(x, z, color(2)),
    "statue" => statue(x, z),
    "tree" => tree(x, z, or_default(2), or_default(3)),
    "washing" => washing(x, z, or_default(2)),
    "well" => well(x, z),
    "woodpile" => woodpile(x, z),
    other => panic!("no builder is called {other}"),
  }
}

/// A collider as `{ x, z, hw, hd }`, with `h` where it has one.
fn collider_value(collider: Collider) -> JsValue {
  object(vec![
    ("x", Some(collider.x.into())),
    ("z", Some(collider.z.into())),
    ("hw", Some(collider.hw.into())),
    ("hd", Some(collider.hd.into())),
    ("h", collider.h.map(JsValue::from)),
  ])
}

/// Paved ground as `{ x, z, hw, hd }`.
fn patch_value(patch: Patch) -> JsValue {
  JsValue::object([
    ("x", patch.x.into()),
    ("z", patch.z.into()),
    ("hw", patch.hw.into()),
    ("hd", patch.hd.into()),
  ])
}

/// A door as the JavaScript holds one, its key written as text.
pub(super) fn door_value(door: &Door) -> JsValue {
  JsValue::object([
    ("x", door.x.into()),
    ("z", door.z.into()),
    ("r", door.r.into()),
    (
      "to",
      door
        .to
        .map_or(JsValue::Null, |key| key.text().as_str().into()),
    ),
    ("label", door.label.as_str().into()),
  ])
}

/// A person as `person` in person.js makes one: only what the plan gave is there.
fn person_value(person: Person) -> JsValue {
  let looks = person.palette;
  let text = |value: Option<&'static str>| value.map(JsValue::from);
  let pair = |(x, z): (f64, f64)| JsValue::object([("x", x.into()), ("z", z.into())]);

  object(vec![
    ("x", Some(person.x.into())),
    ("z", Some(person.z.into())),
    ("turn", Some(person.turn.into())),
    (
      "palette",
      Some(object(vec![
        ("tunic", text(looks.tunic)),
        ("hose", text(looks.hose)),
        ("cloak", text(looks.cloak)),
        ("hair", text(looks.hair)),
        ("skin", text(looks.skin)),
        ("hat", text(looks.hat)),
        ("skirt", looks.skirt.map(JsValue::from)),
        ("girth", looks.girth.map(JsValue::from)),
        ("height", looks.height.map(JsValue::from)),
      ])),
    ),
    ("seat", person.seat.map(JsValue::from)),
    ("bed", person.bed.map(pair)),
    (
      "hours",
      person
        .hours
        .map(|(from, to)| [from, to].into_iter().map(JsValue::from).collect()),
    ),
    ("trade", text(person.trade)),
  ])
}

/// The facts of an item, as `itemFacts` in `tools/fixtures/plan-facts.mjs` reads them.
pub(super) fn item_value(item: &Item) -> JsValue {
  object(vec![
    ("kind", Some(item.made.kind().into())),
    ("collider", item.collider.map(collider_value)),
    (
      "light",
      item.light.map(|light| {
        JsValue::object([
          ("x", light.x.into()),
          ("y", light.y.into()),
          ("z", light.z.into()),
          ("color", light.color.into()),
          ("power", light.power.into()),
        ])
      }),
    ),
    ("lamp", item.lamp.map(point)),
    ("paved", item.paved.map(patch_value)),
    ("smoke", item.smoke.map(point)),
    ("door", item.door.as_ref().map(door_value)),
    ("person", item.person.map(person_value)),
  ])
}

/// The facts of a plan, as `planFacts` in `tools/fixtures/plan-facts.mjs` reads them.
pub(super) fn plan_value(plan: &RoomPlan) -> JsValue {
  JsValue::Object(BTreeMap::from(
    [
      ("title", plan.title.into()),
      ("outdoor", plan.outdoor.into()),
      ("w", plan.w.into()),
      ("d", plan.d.into()),
      ("h", plan.h.into()),
      ("wall", plan.wall.into()),
      ("floor", plan.floor.into()),
      ("planks", plan.planks.into()),
      ("bare", plan.bare.into()),
      ("cold", plan.cold.into()),
      ("livestock", plan.livestock.into()),
      ("items", plan.items.iter().map(item_value).collect()),
    ]
    .map(|(key, value): (&str, JsValue)| (key.to_owned(), value)),
  ))
}

/// The plan of the place a fixture names by `[kind, seed, climate]`.
pub(super) fn plan_of(args: &[JsValue]) -> RoomPlan {
  plan_for(
    PlaceKind::named(args[0].text()).unwrap(),
    args[1].count(),
    read_climate(&args[2]),
  )
}
