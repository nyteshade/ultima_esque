//! The places of a town a walker can stand, and the ways between them.

use std::collections::VecDeque;
use std::sync::Arc;

use rules::Collision;
use world::{World, WorldSampler};

use crate::bench::route_walk::ARRIVAL_TILES;
use crate::game_error::GameError;
use crate::land::{Land, LandSolids, Walker};

/// The grid the walk is found on, in meters between neighbouring places: a stride's
/// third, finer than the narrowest gap between two things a walker passes through.
pub(crate) const STEP_METERS: f64 = 0.5;

/// How much wider than the avatar the walk keeps clear, in meters each side: a hand's
/// breadth more than its shoulders, so that a walk laid along a wall or a stall does not
/// graze it where the avatar sways.
const CLEARANCE_METERS: f64 = 0.3;

/// The eight steps from a place to its neighbours, across and down.
pub(super) const NEIGHBOURS: [(isize, isize); 8] = [
  (-1, 0),
  (1, 0),
  (0, -1),
  (0, 1),
  (-1, -1),
  (1, -1),
  (-1, 1),
  (1, 1),
];

/// The least room a straight stretch of the walk keeps from what is closed, in meters,
/// beyond the clearance the grid was found with: the bench's walker turns no faster than a
/// quarter turn a second (`route_walk`), so it swings wide of a stretch at each turn, and
/// a stretch with this much room either side takes the swing.
const STRETCH_ROOM_METERS: f64 = 1.0;

/// The places of a town a walker can stand, on a grid [`STEP_METERS`] apart.
pub(crate) struct WalkGrid {
  /// Whether each place is open, row by row from the north-west corner.
  pub(super) open: Vec<bool>,
  /// How far each open place is from the nearest closed one, in meters, by steps.
  pub(super) room: Vec<f64>,
  /// How far before a waypoint the bench's walker turns for the next, in meters
  /// (`route_walk::ARRIVAL_TILES`): the corner it cuts.
  pub(super) arrival: f64,
  /// The least room a straight stretch keeps, in meters: [`STRETCH_ROOM_METERS`], or as
  /// much as the way has where it is narrower.
  pub(super) least_room: f64,
  /// Places across and down.
  pub(super) size: (usize, usize),
  /// The north-west corner, in meters east and south.
  pub(super) corner: (f64, f64),
}

impl WalkGrid {
  /// The grid over the town whose middle is `middle` and half extents `half`, in meters.
  pub(crate) fn new(
    world: &Arc<World>,
    land: &Arc<Land>,
    middle: (f64, f64),
    half: (f64, f64),
  ) -> Result<Self, GameError> {
    let tile = world.manifest.tile_size_meters;
    let sampler = WorldSampler::new(world)?;
    // What stops the avatar besides the land's own things: shut ground and hedges, as the
    // walk's avatar meets them (`rules::Collision`).
    let ground_rules = Collision::new(world, &sampler)?;
    let solids = LandSolids::of_land(world, land);
    let walker = Walker {
      radius: Walker::AVATAR.radius + CLEARANCE_METERS,
      ..Walker::AVATAR
    };
    // The town's ground is a few hundred places a side: the counts fit easily.
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a town's width over half a meter, a few hundred"
    )]
    let count = |extent: f64| (2.0 * extent / STEP_METERS).floor() as usize;
    let size = (count(half.0), count(half.1));
    let corner = (middle.0 - half.0, middle.1 - half.1);
    let mut open = Vec::with_capacity(size.0 * size.1);

    for row in 0..size.1 {
      for column in 0..size.0 {
        let (east, south) = Self::at(corner, (column, row));
        let ground = sampler.height_at(east / tile, south / tile) * tile;
        let dry = ground > world.manifest.sea_level * tile;

        open.push(
          dry
            && !ground_rules.blocked(&sampler, east / tile, south / tile)
            && solids.first_hit(east, south, ground, &walker)?.is_none(),
        );
      }
    }

    let mut grid = Self {
      room: Vec::new(),
      open,
      size,
      corner,
      arrival: ARRIVAL_TILES * tile,
      least_room: STRETCH_ROOM_METERS,
    };

    grid.room = grid.room_round();

    Ok(grid)
  }

  /// How far each place is from the nearest closed place, in meters by steps to
  /// neighbours: 0 for a closed place, and the grid's edge counts as closed.
  fn room_round(&self) -> Vec<f64> {
    let (wide, high) = self.size;
    let mut room = vec![f64::INFINITY; self.open.len()];
    let mut queue = VecDeque::new();

    for row in 0..high {
      for column in 0..wide {
        let edge = row == 0 || column == 0 || row + 1 == high || column + 1 == wide;

        if edge || !self.is_open((column, row)) {
          room[row * wide + column] = 0.0;
          queue.push_back((column, row));
        }
      }
    }

    while let Some(at) = queue.pop_front() {
      let here = room[at.1 * wide + at.0];

      for (dx, dz) in NEIGHBOURS {
        let Some(next) = at.0.checked_add_signed(dx).zip(at.1.checked_add_signed(dz)) else {
          continue;
        };

        if next.0 < wide && next.1 < high {
          let step = if dx != 0 && dz != 0 {
            STEP_METERS * std::f64::consts::SQRT_2
          } else {
            STEP_METERS
          };
          let slot = &mut room[next.1 * wide + next.0];

          if here + step < *slot {
            *slot = here + step;
            queue.push_back(next);
          }
        }
      }
    }

    room
  }

  /// Where the place at (`column`, `row`) of a grid from `corner` is, in meters.
  fn at(corner: (f64, f64), (column, row): (usize, usize)) -> (f64, f64) {
    #[expect(clippy::cast_precision_loss, reason = "a few hundred places a side")]
    let (column, row) = (column as f64, row as f64);

    (
      corner.0 + (column + 0.5) * STEP_METERS,
      corner.1 + (row + 0.5) * STEP_METERS,
    )
  }

  /// Where a place is, in meters east and south.
  pub(crate) fn place(&self, at: (usize, usize)) -> (f64, f64) {
    Self::at(self.corner, at)
  }

  /// Whether a place is on the grid and open.
  pub(super) fn is_open(&self, (column, row): (usize, usize)) -> bool {
    column < self.size.0 && row < self.size.1 && self.open[row * self.size.0 + column]
  }

  /// The open place with the most room round it among those whose place in meters
  /// `wanted` takes, or `None` when there is none.
  pub(crate) fn roomiest_where(
    &self,
    wanted: impl Fn((f64, f64)) -> bool,
  ) -> Option<(usize, usize)> {
    (0..self.size.1)
      .flat_map(|row| (0..self.size.0).map(move |column| (column, row)))
      .filter(|at| self.is_open(*at) && wanted(self.place(*at)))
      .max_by(|a, b| {
        self.room[a.1 * self.size.0 + a.0].total_cmp(&self.room[b.1 * self.size.0 + b.0])
      })
  }

  /// Closes every open place no way over open places joins to `from`.
  pub(crate) fn keep_reached_from(&mut self, from: (usize, usize)) {
    let mut reached = vec![false; self.open.len()];
    let mut queue = VecDeque::from([from]);
    let wide = self.size.0;

    if let Some(first) = reached.get_mut(from.1 * wide + from.0) {
      *first = true;
    }

    while let Some(at) = queue.pop_front() {
      for (dx, dz) in NEIGHBOURS {
        let Some(next) = at.0.checked_add_signed(dx).zip(at.1.checked_add_signed(dz)) else {
          continue;
        };

        if self.is_open(next) && !reached[next.1 * wide + next.0] {
          reached[next.1 * wide + next.0] = true;
          queue.push_back(next);
        }
      }
    }

    for (open, reached) in self.open.iter_mut().zip(reached) {
      *open = *open && reached;
    }
  }

  /// The open place within `within` meters of a point with the most room round it, the
  /// nearest of those as roomy, or the nearest open place when none is that near.
  pub(crate) fn roomiest_near(
    &self,
    (east, south): (f64, f64),
    within: f64,
  ) -> Result<(usize, usize), GameError> {
    let away = |at: (usize, usize)| {
      let (x, z) = self.place(at);

      (x - east).hypot(z - south)
    };

    (0..self.size.1)
      .flat_map(|row| (0..self.size.0).map(move |column| (column, row)))
      .filter(|at| self.is_open(*at) && away(*at) <= within)
      .max_by(|a, b| {
        let room = |at: (usize, usize)| self.room[at.1 * self.size.0 + at.0];

        room(*a)
          .total_cmp(&room(*b))
          .then(away(*b).total_cmp(&away(*a)))
      })
      .map_or_else(|| self.nearest_open((east, south)), Ok)
  }

  /// The open place nearest a point, in meters.
  pub(crate) fn nearest_open(
    &self,
    (east, south): (f64, f64),
  ) -> Result<(usize, usize), GameError> {
    (0..self.size.1)
      .flat_map(|row| (0..self.size.0).map(move |column| (column, row)))
      .filter(|at| self.is_open(*at))
      .min_by(|a, b| {
        let away = |at: (usize, usize)| {
          let (x, z) = self.place(at);

          (x - east).hypot(z - south)
        };

        away(*a).total_cmp(&away(*b))
      })
      .ok_or_else(|| GameError::Argument("a town with no open ground".to_owned()))
  }
}
