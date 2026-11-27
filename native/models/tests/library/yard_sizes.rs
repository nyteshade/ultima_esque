//! Tests that the things of a yard are the size of the real things.

use models::{Detail, Lod, Modelled, YardItem};

/// The height each named yard thing must stand to, in metres, with its basis: least
/// and most.
const HEIGHTS: [(&str, f64, f64); 30] = [
  // A trough a sheep drinks over; a horse trough's rim at a horse's chest.
  ("trough", 0.35, 0.5),
  ("horse-trough", 0.7, 0.85),
  // An upping stock brings the foot level with a stirrup.
  ("mounting-block", 0.7, 0.9),
  // A horse is tied at its withers' height or a little under.
  ("hitching-rail", 1.0, 1.3),
  ("hand-cart", 0.8, 1.4),
  ("wheelbarrow", 0.5, 0.8),
  // Field and churchyard walls: 4 ft to 4 ft 6 in.
  ("boundary-wall", 1.2, 1.4),
  ("flagpole", 6.0, 9.0),
  // A sheep hurdle is 3 ft 6 in, on stakes a foot taller; a garden paling 4 ft.
  ("hurdle", 1.0, 1.4),
  ("paling", 1.1, 1.3),
  ("field-gate", 1.2, 1.6),
  // Headroom of over 2 m under a lych gate's ties, a 45 degree roof over.
  ("lych-gate", 3.2, 4.2),
  // A chopping block is knee high; the axe's helve stands above it.
  ("chopping-block", 0.9, 1.3),
  ("sawhorse", 0.8, 1.1),
  ("stocks", 1.1, 1.4),
  ("notice-board", 2.1, 2.5),
  // A cask of 36 gallons is 0.84 m; one laid across three stands twice that.
  ("barrels", 1.3, 1.6),
  ("sacks", 0.8, 1.0),
  // A round rick of five tons: 18 ft to its point.
  ("hay-rick", 5.0, 6.0),
  ("hay-rack", 1.2, 1.5),
  ("market-cross", 4.5, 6.0),
  ("pump", 1.5, 1.8),
  ("cistern", 0.9, 1.4),
  ("beehive", 0.8, 1.0),
  ("hen-coop", 1.2, 1.5),
  ("pig-sty", 1.5, 1.9),
  ("dovecote", 4.2, 5.0),
  ("cresset", 2.3, 2.7),
  // A quintain's arm turns at the height of a couched lance; a pell is a man's height.
  ("quintain", 2.4, 2.8),
  ("pell", 1.8, 1.95),
];

#[test]
fn yard_things_stand_as_high_as_the_real_things() {
  let mut checked = 0;

  for (name, least, most) in HEIGHTS {
    let item = YardItem::SAMPLES
      .into_iter()
      .find(|item| item.name() == name)
      .unwrap_or_else(|| panic!("no yard thing is called {name}"));
    let bounds = item
      .model(Detail::stock(Lod::Near))
      .bounds()
      .expect("a model with corners");

    assert!(
      bounds.max[1] >= least && bounds.max[1] <= most,
      "{name} stands {:.2} m, not {least} to {most}",
      bounds.max[1]
    );
    checked += 1;
  }

  assert_eq!(checked, 30, "yard things measured");
}

#[test]
fn things_built_to_a_length_or_a_height_are_as_long_or_as_high_as_asked() {
  let size = |item: YardItem| {
    item
      .model(Detail::stock(Lod::Near))
      .bounds()
      .expect("a model with corners")
      .size()
  };
  let mut checked = 0;

  for length in [3.0, 7.5, 12.0] {
    for item in [
      YardItem::BoundaryWall { length },
      YardItem::Hurdle { length },
      YardItem::Paling { length },
      YardItem::Kennel { length },
    ] {
      let [long, ..] = size(item);

      assert!(
        (long - length).abs() < 0.12,
        "{} asked for {length} m is {long:.2} m long",
        item.name()
      );
      checked += 1;
    }

    let [_, tall, _] = size(YardItem::Ladder { height: length });
    let [run, climbed, _] = size(YardItem::WallStair {
      height: length,
      width: 1.2,
    });

    assert!(
      (tall - length).abs() < 0.1,
      "a {length} m ladder reaches {tall:.2} m"
    );
    // The stair climbs to the height asked, under a breast-high parapet, at a pitch
    // a man can run up: between 30 and 40 degrees.
    assert!(
      (climbed - length - 0.95).abs() < 0.1,
      "a {length} m stair stands {climbed:.2} m"
    );
    assert!(
      length / run > 0.55 && length / run < 0.85,
      "a {length} m stair runs {run:.2} m"
    );
    checked += 6;
  }

  assert_eq!(checked, 30, "sizes measured");
}
