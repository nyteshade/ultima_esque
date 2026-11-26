//! Draws the frame a command line describes, for the tests to measure.

use game::{GameError, Options, Picture, picture};
use render::RenderError;

/// The frame `game --screenshot` would write for `arguments` (the options after the output
/// path), or `None` on a machine with no GPU to draw it, which is said on standard error.
pub(crate) fn drawn(arguments: &[&str]) -> Option<Picture> {
  let options = Options::from_arguments(
    ["--screenshot", "unwritten.png"]
      .into_iter()
      .chain(arguments.iter().copied())
      .map(str::to_owned),
  )
  .unwrap();

  match picture(&options) {
    Ok(picture) => Some(picture),
    Err(GameError::Render(RenderError::NoAdapter(_))) => {
      eprintln!("no GPU on this machine: nothing drawn, nothing judged");

      None
    }
    Err(other) => panic!("{other}"),
  }
}

/// How bright each pixel of `picture` is: its red, green and blue added, 0–765, row by row.
pub(crate) fn brightness(picture: &Picture) -> Vec<Vec<u32>> {
  (0..picture.height)
    .map(|down| {
      (0..picture.width)
        .map(|across| {
          picture
            .color_at(across, down)
            .unwrap()
            .into_iter()
            .map(u32::from)
            .sum()
        })
        .collect()
    })
    .collect()
}
