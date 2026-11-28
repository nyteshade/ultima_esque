//! What a frame of life holds, for a screenshot's or a bench's report.

use std::collections::BTreeMap;

use render::Lamp;

use super::life_run::LifeRun;

impl LifeRun<'_> {
  /// What this frame holds, for a screenshot's report: how many of each kind of living
  /// thing, and where the nearest of each is from `from` (metres east, up and south), in
  /// tiles.
  #[must_use]
  pub fn describe(&self, from: [f64; 3]) -> String {
    let tile = self.world.manifest.tile_size_meters;
    let mut kinds: BTreeMap<&'static str, (u32, f64, [f64; 2])> = BTreeMap::new();

    for thing in &self.living {
      let away = (thing.at[0] - from[0]).hypot(thing.at[2] - from[2]);
      let entry = kinds
        .entry(thing.kind.name())
        .or_insert((0, f64::INFINITY, [0.0; 2]));

      entry.0 += 1;

      if away < entry.1 {
        entry.1 = away;
        entry.2 = [thing.at[0] / tile, thing.at[2] / tile];
      }
    }

    let kinds: Vec<String> = kinds
      .iter()
      .map(|(name, (count, away, [x, y]))| {
        format!("{count} {name} (nearest {away:.0} m off, at {x:.1},{y:.1})")
      })
      .collect();

    let fire = self
      .lamps
      .iter()
      .min_by(|a, b| {
        let away = |lamp: &Lamp| (lamp.at[0] - from[0]).hypot(lamp.at[2] - from[2]);

        away(a).total_cmp(&away(b))
      })
      .map_or_else(String::new, |lamp| {
        format!(
          ", the nearest at {:.1},{:.1}",
          lamp.at[0] / tile,
          lamp.at[2] / tile
        )
      });

    format!(
      "life: {}; {} ships and camps; {} campfires{fire}",
      if kinds.is_empty() {
        "nothing alive in sight".to_owned()
      } else {
        kinds.join(", ")
      },
      self.loose.len(),
      self.lamps.len()
    )
  }

  /// How many living things this frame holds, for a bench's report.
  #[must_use]
  pub fn count(&self) -> u32 {
    u32::try_from(self.living.len()).unwrap_or(u32::MAX)
  }
}
