//! Writes or checks `metadata/site-footprints.json`, the one table of how much ground
//! each site covers. Worldgen and the precompute step read the table; this measures it
//! from the models, so the world cannot be sited for a settlement of another size than
//! the one that is drawn.
//!
//! ```sh
//! cargo run -p models --example site_footprints                      # print the table
//! cargo run -p models --example site_footprints -- --write ../metadata/site-footprints.json
//! cargo run -p models --example site_footprints -- --check ../metadata/site-footprints.json
//! ```

mod table;

use std::error::Error;
use std::fs;
use std::io::Write as _;

use table::{Unmeasured, table_text};

fn main() -> Result<(), Box<dyn Error>> {
  let arguments: Vec<String> = std::env::args().skip(1).collect();
  let text = table_text()?;

  match arguments.as_slice() {
    [] => std::io::stdout().write_all(text.as_bytes())?,
    [flag, path] if flag == "--write" => {
      fs::write(path, &text)?;
      writeln!(std::io::stdout(), "wrote {path}")?;
    }
    [flag, path] if flag == "--check" => {
      if fs::read_to_string(path)? != text {
        return Err(Box::new(Unmeasured(format!(
          "{path} is not what the models measure now: write it again with --write, then site \
           the world again (npm run worldgen, npm run build:world)"
        ))));
      }

      writeln!(std::io::stdout(), "{path} matches the models")?;
    }
    _ => {
      return Err(Box::new(Unmeasured(
        "usage: site_footprints [--write <path> | --check <path>]".to_owned(),
      )));
    }
  }

  Ok(())
}
