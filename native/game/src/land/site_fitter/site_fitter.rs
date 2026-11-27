//! Standing the things of one landmark on its ground, each only where the ground takes it.

use std::f64::consts::TAU;
use std::sync::Arc;

use models::{BuildingPlan, Collider, DOOR_APPROACH, Vec3};

use super::super::footing::{DRY_ABOVE_SEA, Footing, Unfit, footing, grown, outline_of};
use super::super::footing_report::FootingReport;
use super::super::ground::Ground;
use super::super::standing::Standing;
use super::super::subject::Subject;

/// The least gap left between two buildings, in metres: a way between them for a walker
/// (0.84 m wide) with a little to spare. Same value as `WAY_BETWEEN` in
/// `models/src/site/site_builder.rs`.
const WAY_BETWEEN: f64 = 1.0;

/// How far a building may be moved from where its layout put it to find ground that
/// takes it, in metres, and the steps the search goes out by: eight rings of eight
/// compass points, 3 m apart (a third of a house), out to three house-widths. Further
/// off it would no longer be in the street it was laid out on.
const MOVE: (f64, f64) = (3.0, 24.0);

/// Compass points tried on each ring of that search.
const MOVE_POINTS: u32 = 8;

/// The ground kept clear before a door: its width and how far beyond where someone
/// stands before going in it reaches, in metres. Same values as `DOOR_WIDTH_KEPT` and
/// `DOOR_GROUND` in site_builder.rs.
const APRON: (f64, f64) = (4.0, 1.5);

/// The most the ground may fall under a yard thing, in metres: it is stood on the
/// lowest ground under it, so this is how deep its uphill side may be sunk. Half a metre
/// is knee high: more would bury a well's wall or a stall's counter.
const YARD_MOST_FALL: f64 = 0.5;

/// How far round a building its ground is kept clear of the world's trees and rocks, in
/// metres: the eaves' overhang and room to walk round it.
const CLEAR_ROUND: f64 = 1.5;

/// Stands the things of one landmark on the ground. Places are given in the landmark's
/// own space (metres east and south of its middle, before its turn) and kept in the
/// map's.
pub(in crate::land) struct SiteFitter<'fit, 'world> {
  /// The ground.
  pub(super) ground: &'fit Ground<'world>,
  /// The landmark's middle on the map, in metres east and south.
  origin: (f64, f64),
  /// How the landmark is turned about the vertical, in radians.
  pub(super) turn: f64,
  /// The name every building's model name starts with.
  name: String,
  /// Half the size of the ground a moved building must stay within, along the
  /// landmark's own x and z; `None` for a building with no wall round it.
  within: Option<(f64, f64)>,
  /// Everything standing so far.
  pub(in crate::land) standings: Vec<Standing>,
  /// The outline of every building standing so far, on the map.
  buildings: Vec<Collider>,
  /// The ground before every door, kept clear.
  aprons: Vec<Collider>,
  /// The paved ways, kept clear of buildings.
  pub(super) streets: Vec<Collider>,
  /// The ground taken by everything else.
  pub(super) others: Vec<Collider>,
  /// The figures so far.
  pub(in crate::land) report: FootingReport,
}

impl<'fit, 'world> SiteFitter<'fit, 'world> {
  /// A fitter for the landmark whose middle is at `origin` (metres on the map), turned
  /// by `turn`. `name` starts the name of each of its buildings' models.
  pub(in crate::land) fn new(
    ground: &'fit Ground<'world>,
    origin: (f64, f64),
    turn: f64,
    name: String,
  ) -> Self {
    Self {
      ground,
      origin,
      turn,
      name,
      within: None,
      standings: Vec::new(),
      buildings: Vec::new(),
      aprons: Vec::new(),
      streets: Vec::new(),
      others: Vec::new(),
      report: FootingReport::default(),
    }
  }

  /// Where a place of the landmark's own space is on the map.
  pub(super) fn on_map(&self, x: f64, z: f64) -> (f64, f64) {
    let turned = Vec3::new(x, 0.0, z).turned_y(self.turn);

    (self.origin.0 + turned.x, self.origin.1 + turned.z)
  }

  /// The ground before the doors of a building standing at a place on the map.
  fn aprons_of(plan: &BuildingPlan, x: f64, z: f64, turn: f64) -> Vec<Collider> {
    plan
      .entrances()
      .filter_map(|opening| plan.opening_frame(opening))
      .map(|frame| {
        let reach = DOOR_APPROACH + APRON.1;
        let middle = frame.origin + frame.z * (reach / 2.0);

        Collider {
          turn: frame.z.x.atan2(frame.z.z),
          ..Collider::rect(middle.x, middle.z, APRON.0 / 2.0, reach / 2.0, 0.0)
        }
        .placed(turn, Vec3::new(x, 0.0, z))
      })
      .collect()
  }

  /// How a building would meet the ground at a place in the landmark's space, if the
  /// ground takes it and, for a building that may be moved, the place is free.
  fn try_building(
    &self,
    plan: &BuildingPlan,
    x: f64,
    z: f64,
    turn: f64,
    movable: bool,
  ) -> Result<Footing, Unfit> {
    let (map_x, map_z) = self.on_map(x, z);
    let found = footing(self.ground, plan, map_x, map_z, turn + self.turn)?;

    // A gatehouse stands in its gateway and a tower on its corner whatever is there.
    if !movable {
      return Ok(found);
    }

    let outline = grown(
      &outline_of(plan, map_x, map_z, turn + self.turn),
      WAY_BETWEEN / 2.0,
    );
    let aprons = Self::aprons_of(plan, map_x, map_z, turn + self.turn);
    let taken = self
      .buildings
      .iter()
      .chain(&self.aprons)
      .chain(&self.streets)
      .chain(&self.others)
      .any(|other| outline.intrudes(other, 0.0))
      || aprons.iter().any(|apron| {
        self
          .buildings
          .iter()
          .chain(&self.others)
          .any(|other| apron.intrudes(other, 0.0))
      });

    // Taken ground is refused as ground a door cannot be reached on.
    if taken { Err(Unfit::Door) } else { Ok(found) }
  }

  /// True when a building would stand at a place in the landmark's space: the ground
  /// takes it and nothing has taken the ground.
  pub(in crate::land) fn fits(&self, plan: &BuildingPlan, x: f64, z: f64, turn: f64) -> bool {
    self.try_building(plan, x, z, turn, true).is_ok()
  }

  /// Stands a building where its layout put it, or, if `movable`, at the nearest place
  /// within [`MOVE`] whose ground takes it and that is free. Says whether it stands.
  pub(in crate::land) fn building(
    &mut self,
    plan: &Arc<BuildingPlan>,
    x: f64,
    z: f64,
    turn: f64,
    movable: bool,
  ) -> bool {
    self.report.wished += 1;

    let (map_x, map_z) = self.on_map(x, z);
    let wished = self
      .ground
      .span(&outline_of(plan, map_x, map_z, turn + self.turn));

    self.report.worst_fall_wished = self.report.worst_fall_wished.max(wished.fall());

    let mut found = match self.try_building(plan, x, z, turn, movable) {
      Ok(found) => Some((found, x, z)),
      Err(why) => {
        match why {
          Unfit::Wet => self.report.wet += 1,
          Unfit::Steep(_) => self.report.steep += 1,
          Unfit::Door => self.report.door += 1,
        }

        None
      }
    };
    let (half_x, half_z) = plan.footprint.half_extent();
    let reach = half_x.max(half_z);
    let mut ring = 1.0;

    while found.is_none() && movable && ring * MOVE.0 <= MOVE.1 {
      for point in 0..MOVE_POINTS {
        let bearing = f64::from(point) / f64::from(MOVE_POINTS) * TAU;
        let by = Vec3::new(0.0, 0.0, ring * MOVE.0).turned_y(bearing);
        let (to_x, to_z) = (x + by.x, z + by.z);
        let inside = self.within.is_none_or(|(half_width, half_depth)| {
          to_x.abs() + reach < half_width && to_z.abs() + reach < half_depth
        });

        if inside && let Ok(footing) = self.try_building(plan, to_x, to_z, turn, movable) {
          found = Some((footing, to_x, to_z));
          self.report.moved += 1;

          break;
        }
      }

      ring += 1.0;
    }

    let Some((found, x, z)) = found else {
      return false;
    };
    let (map_x, map_z) = self.on_map(x, z);
    let turn = turn + self.turn;
    let at = |subject| Standing::upright(subject, map_x, found.base, map_z, turn);

    self.report.stood += 1;
    self.report.worst_fall_stood = self.report.worst_fall_stood.max(found.span.fall());
    self.report.sum_fall_stood += found.span.fall();
    self.standings.push(at(Subject::Building {
      plan: Arc::clone(plan),
      name: format!("{}/{}", self.name, self.standings.len()),
    }));

    if let Some(plinth) = found.plinth {
      self.report.plinths += 1;
      self.report.deepest_plinth = self.report.deepest_plinth.max(plinth.depth);
      self.standings.push(at(Subject::Plinth(plinth)));
    }

    for flight in &found.flights {
      let face = Vec3::new(flight.x, 0.0, flight.z).turned_y(turn);

      self.report.flights += 1;
      self.report.most_steps = self.report.most_steps.max(flight.steps.steps);
      self.standings.push(Standing::upright(
        Subject::Steps(flight.steps),
        map_x + face.x,
        found.base,
        map_z + face.z,
        flight.turn + turn,
      ));
    }

    self.buildings.push(outline_of(plan, map_x, map_z, turn));
    self
      .aprons
      .extend(Self::aprons_of(plan, map_x, map_z, turn));
    true
  }

  /// Stands a yard thing, a tree or a monument on the lowest ground under it, if that
  /// ground is dry, falls no more than [`YARD_MOST_FALL`] across it, and no building or
  /// door's ground has taken it. Says whether it stands.
  pub(in crate::land) fn thing(&mut self, subject: Subject, x: f64, z: f64, turn: f64) -> bool {
    self.report.others.0 += 1;

    let Some(outline) = subject.outline() else {
      return false;
    };
    let (map_x, map_z) = self.on_map(x, z);
    let outline = outline.placed(turn + self.turn, Vec3::new(map_x, 0.0, map_z));
    let span = self.ground.span(&outline);
    let free = !self
      .buildings
      .iter()
      .chain(&self.aprons)
      .any(|other| outline.intrudes(other, 0.0));

    if !free || span.low < self.ground.sea() + DRY_ABOVE_SEA || span.fall() > YARD_MOST_FALL {
      return false;
    }

    self.report.others.1 += 1;
    self.others.push(outline);
    self.standings.push(Standing::upright(
      subject,
      map_x,
      span.low,
      map_z,
      turn + self.turn,
    ));
    true
  }

  /// Stands a thing that must stand wherever its landmark is, on the lowest ground under
  /// it: a shrine, a standing stone, a pier at the water's height (`height` given).
  pub(in crate::land) fn landmark(
    &mut self,
    subject: Subject,
    x: f64,
    z: f64,
    turn: f64,
    height: Option<f64>,
  ) {
    let (map_x, map_z) = self.on_map(x, z);
    let outline = subject
      .outline()
      .map(|outline| outline.placed(turn + self.turn, Vec3::new(map_x, 0.0, map_z)));
    let y = height.unwrap_or_else(|| {
      outline.map_or_else(
        || self.ground.height(map_x, map_z),
        |outline| self.ground.span(&outline).low,
      )
    });

    self.report.others.0 += 1;
    self.report.others.1 += 1;
    self.others.extend(outline);
    self.standings.push(Standing::upright(
      subject,
      map_x,
      y,
      map_z,
      turn + self.turn,
    ));
  }

  /// Moves the fitter to another middle and turn: a landmark's mill and its harbour are
  /// laid out about places of their own.
  pub(in crate::land) fn about(
    &mut self,
    origin: (f64, f64),
    turn: f64,
    within: Option<(f64, f64)>,
  ) {
    self.origin = origin;
    self.turn = turn;
    self.within = within;
  }

  /// Every piece of ground the landmark has taken, on the map: its buildings with the
  /// ground round them, the ground before their doors, its paved ways and everything
  /// else that stands.
  pub(in crate::land) fn claims(&self) -> Vec<Collider> {
    self
      .buildings
      .iter()
      .map(|outline| grown(outline, CLEAR_ROUND))
      .chain(self.aprons.iter().copied())
      .chain(self.streets.iter().copied())
      .chain(self.others.iter().copied())
      .collect()
  }
}
