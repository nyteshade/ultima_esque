//! Settlements' density and what each kind of place must hold.

use models::{BuildingKind, Site, SiteKind, SiteThing, YardItem};

use crate::building_plans::CLIMATES;
use crate::site_ground::{Boxes, Ground, SITE_SEEDS, every_site};

/// The least share of the ground inside a town's wall that is under roofs. Surveys of
/// small medieval walled towns give 30 to 50 % once their plots had filled. A town laid
/// out here has one quarter built up to that (three rows of houses on plots with no
/// more yard than a doorstep) and keeps the other as it was granted (a burgage 5 to
/// 6 m wide and 25 m deep carries a house of 60 m², under half of it); with the market
/// place, the churchyard and the 4 m lane inside the wall that comes to 27 to 30 %.
/// The smallest building there is to put behind a house (a shed, 5 by 4 m) is as wide
/// as a plot, so the yards hold coops, sties and beds, not back ranges.
const TOWN_ROOFED_LEAST: f64 = 0.26;

/// The most of it that may be: above half, there are no yards left to speak of.
const TOWN_ROOFED_MOST: f64 = 0.5;

/// The fewest homes a town has. At Monpazier's own plot (8 by 24 m, 192 m²) the
/// 1.06 hectares inside this wall, less a third for streets, market, church and the
/// lane inside the wall, hold 36; the sparsest town swept has 32.
const TOWN_DWELLINGS_LEAST: usize = 31;

/// The least share of each side of a town's way from the cross street to the
/// gatehouse (the market's side, then the main street's) that is house front: a
/// continuous row, broken only by an alley or two, the mouth of a lane (3 m and the
/// strip each side of it) and the ends of the rows.
const FRONTAGE_LEAST: f64 = 0.7;

/// How near a street's edge a building's wall must be to front it, in metres: the
/// eavesdrip strip (0.6 m) and a hand.
const FRONTS_WITHIN: f64 = 1.0;

/// The least and greatest share of a village's ground under roofs, and the fewest and
/// most cottages: a village is mostly croft and green, and holds five to nine
/// households on its 0.4 hectares (a toft and croft of 400 to 600 m² each).
const VILLAGE: ((f64, f64), (usize, usize)) = ((0.08, 0.25), (5, 9));

/// The least share of a keep's bailey and of a citadel's wards under roofs: a castle's
/// ward is built up round its edge and open in the middle.
const CASTLE_ROOFED_LEAST: (f64, f64) = (0.25, 0.15);

/// How many buildings of `kind` a settlement has.
fn count(site: &Site, kind: BuildingKind) -> usize {
  site
    .buildings()
    .filter(|(plan, _)| plan.kind == kind)
    .count()
}

/// How many yard things of a settlement `wanted` picks out.
fn yard_count(site: &Site, wanted: impl Fn(&YardItem) -> bool) -> usize {
  site
    .parts
    .iter()
    .filter(|part| matches!(&part.thing, SiteThing::Yard(item) if wanted(item)))
    .count()
}

/// The paved ways of a settlement that lie on its middle line, each as (half width,
/// north end, south end), and the south edge of its cross street: the paving more
/// than three quarters as wide as the place.
fn middle_ways(site: &Site) -> (Vec<(f64, f64, f64)>, f64) {
  let mut ways = Vec::new();
  let mut cross = -site.depth / 2.0;

  for part in &site.parts {
    if let SiteThing::Yard(YardItem::Paving { width, depth, .. }) = part.thing {
      if width > site.width * 0.75 {
        cross = part.z + depth / 2.0;
      } else if part.x.abs() < 1e-6 {
        ways.push((width / 2.0, part.z - depth / 2.0, part.z + depth / 2.0));
      }
    }
  }

  (ways, cross)
}

/// The share of one side of a town's way from its cross street to its gatehouse that
/// is house front: first the market's side, then the main street's.
fn frontage(site: &Site, boxes: &mut Boxes, side: f64) -> f64 {
  let (ways, cross) = middle_ways(site);
  let gate = site
    .buildings()
    .filter(|(plan, _)| plan.kind == BuildingKind::Gatehouse)
    .map(|(plan, part)| part.z - plan.footprint.half_extent().1)
    .fold(site.depth / 2.0, f64::min);
  let stood = boxes.stood(site);
  let mut fronts: Vec<(f64, f64)> = Vec::new();

  for (half_width, north, south) in ways {
    let (from, to) = (north.max(cross), south.min(gate));

    fronts.extend(
      stood
        .iter()
        .filter(|stood| stood.plan.is_some() && !stood.is_wall_work())
        .filter_map(|stood| match stood.ground {
          Ground::Rect(west, east, north, south) => {
            let near = if side > 0.0 { west } else { -east };

            ((near - half_width).abs() <= FRONTS_WITHIN && south > from && north < to)
              .then_some((north.max(from), south.min(to)))
          }
          Ground::Round(..) => None,
        }),
    );
  }

  fronts.sort_by(|a, b| a.0.total_cmp(&b.0));

  let (mut covered, mut reached) = (0.0, cross);

  for (from, to) in fronts {
    covered += (to - from.max(reached)).max(0.0);
    reached = reached.max(to);
  }

  covered / (gate - cross)
}

#[test]
fn a_town_is_densely_built_with_continuous_rows_along_its_main_street() {
  let mut boxes = Boxes::default();
  let mut towns = 0;
  let (mut least_share, mut least_homes, mut least_front) = (1.0_f64, usize::MAX, 1.0_f64);

  for (name, site) in every_site() {
    if site.kind != SiteKind::Town {
      continue;
    }

    let share = site.roofed_share();
    let fronts = frontage(site, &mut boxes, -1.0).min(frontage(site, &mut boxes, 1.0));

    least_share = least_share.min(share);
    least_homes = least_homes.min(site.dwellings());
    least_front = least_front.min(fronts);
    assert!(
      (TOWN_ROOFED_LEAST..=TOWN_ROOFED_MOST).contains(&share),
      "{name}: {:.1} % of the ground inside its wall is under roofs",
      share * 100.0
    );
    assert!(
      site.dwellings() >= TOWN_DWELLINGS_LEAST,
      "{name}: {} homes",
      site.dwellings()
    );
    assert!(
      fronts >= FRONTAGE_LEAST,
      "{name}: {:.0} % of a side of its market and main street is house front",
      fronts * 100.0
    );
    towns += 1;
  }

  assert_eq!(towns, SITE_SEEDS.len() * CLIMATES.len(), "towns measured");
  // The thresholds are not slack: the sparsest town swept is near them.
  assert!(
    least_share < TOWN_ROOFED_LEAST + 0.03
      && least_homes < TOWN_DWELLINGS_LEAST + 4
      && least_front < FRONTAGE_LEAST + 0.1,
    "least roofed {least_share:.3}, fewest homes {least_homes}, least frontage {least_front:.2}"
  );
}

#[test]
fn every_kind_of_settlement_holds_what_such_a_place_has() {
  let mut swept = 0;

  for (name, site) in every_site() {
    let has = |kind| count(site, kind);
    let share = site.roofed_share();

    match site.kind {
      SiteKind::Town => {
        assert_eq!(
          (
            has(BuildingKind::CommonHall),
            has(BuildingKind::Chapel),
            has(BuildingKind::Inn),
            has(BuildingKind::Stable),
            has(BuildingKind::Smithy),
            has(BuildingKind::Gatehouse)
          ),
          (1, 1, 1, 1, 1, 1),
          "{name}: hall, church, inn, stable, smithy, gatehouse"
        );
        assert!(has(BuildingKind::RowHouse) >= 20, "{name}: row houses");
        assert!(has(BuildingKind::WallTower) >= 9, "{name}: towers");
        let water = |item: &YardItem| {
          matches!(
            item,
            YardItem::Well | YardItem::Fountain | YardItem::Cistern | YardItem::Pump
          )
        };
        let beds = |item: &YardItem| {
          matches!(
            item,
            YardItem::Plot { .. } | YardItem::CabbageBed | YardItem::LeekBed | YardItem::BeanRows
          )
        };

        assert!(
          yard_count(site, |item| matches!(item, YardItem::Stall { .. })) >= 3
            && yard_count(site, water) >= 3
            && yard_count(site, beds) >= 6
            && yard_count(site, |item| matches!(item, YardItem::Paling { .. })) >= 30,
          "{name}: stalls, water, garden beds and paling fences"
        );
        assert_eq!(
          yard_count(site, |item| matches!(item, YardItem::MarketCross)),
          1,
          "{name}: a market cross"
        );
        assert!(
          yard_count(site, |item| matches!(item, YardItem::WallStair { .. })) >= 4
            && yard_count(site, |item| matches!(item, YardItem::HangingSign { .. })) >= 3,
          "{name}: stairs up to the wall-walk, and shop signs"
        );
      }
      SiteKind::Village => {
        let (roofed, homes) = VILLAGE;

        assert!(
          (homes.0..=homes.1).contains(&has(BuildingKind::Cottage)),
          "{name}: {} cottages",
          has(BuildingKind::Cottage)
        );
        assert!(
          (roofed.0..=roofed.1).contains(&share),
          "{name}: {:.1} % under roofs",
          share * 100.0
        );
        assert!(
          yard_count(site, |item| matches!(item, YardItem::Well)) == 1,
          "{name}: a well on the green"
        );
      }
      SiteKind::Keep => {
        for kind in [
          BuildingKind::KeepTower,
          BuildingKind::GreatHall,
          BuildingKind::Storehouse,
          BuildingKind::Chapel,
          BuildingKind::Barracks,
          BuildingKind::Stable,
          BuildingKind::Smithy,
          BuildingKind::Gatehouse,
        ] {
          assert_eq!(has(kind), 1, "{name}: {}", kind.name());
        }

        assert!(has(BuildingKind::WallTower) >= 6, "{name}: towers");
        assert!(
          yard_count(site, |item| matches!(item, YardItem::WallStair { .. })) >= 1
            && yard_count(site, |item| {
              matches!(
                item,
                YardItem::Quintain | YardItem::Pell | YardItem::ArcheryButt
              )
            }) >= 3
            && yard_count(site, |item| matches!(item, YardItem::Well)) == 1,
          "{name}: a stair to the wall-walk, a practice yard and a well"
        );
        assert!(share >= CASTLE_ROOFED_LEAST.0, "{name}: {share:.2} roofed");
      }
      SiteKind::Citadel => {
        let walls = site
          .parts
          .iter()
          .filter(|part| matches!(part.thing, SiteThing::Wall(_)))
          .count();
        let throne = site
          .buildings()
          .find(|(plan, _)| plan.kind == BuildingKind::ThroneHall);

        assert_eq!(walls, 2, "{name}: an inner ward inside the outer");
        assert_eq!(has(BuildingKind::Gatehouse), 2, "{name}: gatehouses");
        // The throne hall stands on the line of the two gates, its door toward them.
        assert!(
          throne.is_some_and(|(_, part)| part.x.abs() < 1e-6 && part.turn == 0.0 && part.z < 0.0),
          "{name}: the throne hall is not on the gates' line"
        );

        for (kind, fewest) in [
          (BuildingKind::GreatHall, 1),
          (BuildingKind::Chapel, 1),
          (BuildingKind::Barracks, 2),
          (BuildingKind::Stable, 2),
          (BuildingKind::Smithy, 1),
          (BuildingKind::Storehouse, 1),
          (BuildingKind::WallTower, 14),
        ] {
          assert!(has(kind) >= fewest, "{name}: {} {}", has(kind), kind.name());
        }

        assert!(share >= CASTLE_ROOFED_LEAST.1, "{name}: {share:.2} roofed");
      }
      SiteKind::Harbour => {
        let boats = site
          .parts
          .iter()
          .filter(|part| {
            matches!(
              part.thing,
              SiteThing::Monument(models::Monument::RowingBoat)
            )
          })
          .count();

        assert!(boats >= 2 && site.buildings().count() >= 2, "{name}");
      }
    }

    swept += 1;
  }

  assert_eq!(swept, crate::site_ground::SITES_SWEPT, "settlements swept");
}
