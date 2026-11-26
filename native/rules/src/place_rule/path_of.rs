//! The way here, for the HUD. Mirrors `pathOf` in `renderer/place-rule.js`.

/// What stands between the names of nested places: "town › cottage". Same value as
/// `PATH_BETWEEN` in place-rule.js.
pub const PATH_BETWEEN: &str = " › ";

/// The way here for the HUD, such as "town › cottage": the names of the places walked
/// through, outermost first, then the name of the place the avatar is in, if any. Empty
/// out in the world.
pub fn path_of(titles: &[&str], title: Option<&str>) -> String {
  let mut names = titles.to_vec();

  names.push(title.unwrap_or(""));

  names.join(PATH_BETWEEN)
}
