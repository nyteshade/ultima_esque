//! What fitting one landmark's buildings to the ground came to, in figures.

/// The figures of fitting one landmark's buildings to its ground: how many were wished
/// for, how many stand, and what the ground under them was like. Falls and depths are
/// metres.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FootingReport {
  /// Buildings the layout asked for.
  pub wished: usize,
  /// Buildings that stand.
  pub stood: usize,
  /// Of those, how many stand somewhere other than where the layout put them.
  pub moved: usize,
  /// Places refused for being too near the sea or under it, the first place of each
  /// building only.
  pub wet: usize,
  /// Places refused for falling too far.
  pub steep: usize,
  /// Places refused for a door with no way to it.
  pub door: usize,
  /// The greatest fall of the ground under any outline where the layout put it.
  pub worst_fall_wished: f64,
  /// The greatest fall under any building where it stands.
  pub worst_fall_stood: f64,
  /// The sum of the falls under the buildings that stand, for their mean.
  pub sum_fall_stood: f64,
  /// Buildings that stand on a plinth.
  pub plinths: usize,
  /// The deepest plinth.
  pub deepest_plinth: f64,
  /// Doors that have a flight of steps.
  pub flights: usize,
  /// The most steps any flight has.
  pub most_steps: u32,
  /// Stretches of wall the layout asked for, and how many stand.
  pub wall_stretches: (usize, usize),
  /// Other things (yard things, trees, paving slabs) asked for, and how many stand.
  pub others: (usize, usize),
}

impl FootingReport {
  /// The mean fall of the ground under the buildings that stand, in metres; 0 with none.
  #[must_use]
  pub fn mean_fall_stood(&self) -> f64 {
    if self.stood == 0 {
      0.0
    } else {
      // A landmark has a few dozen buildings at most.
      self.sum_fall_stood / f64::from(u32::try_from(self.stood).unwrap_or(u32::MAX))
    }
  }

  /// The figures as one line of a table, after the landmark's name.
  #[must_use]
  pub fn line(&self) -> String {
    format!(
      "buildings {}/{} stand ({} moved; first place refused: {} wet, {} steep, {} door); fall \
       under an outline as laid out up to {:.2} m, as built mean {:.2} m and up to {:.2} m; {} \
       plinths to {:.1} m; {} flights of up to {} steps; wall {}/{}; other things {}/{}",
      self.stood,
      self.wished,
      self.moved,
      self.wet,
      self.steep,
      self.door,
      self.worst_fall_wished,
      self.mean_fall_stood(),
      self.worst_fall_stood,
      self.plinths,
      self.deepest_plinth,
      self.flights,
      self.most_steps,
      self.wall_stretches.1,
      self.wall_stretches.0,
      self.others.1,
      self.others.0,
    )
  }
}
