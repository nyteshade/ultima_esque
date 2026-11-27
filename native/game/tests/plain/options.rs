//! Reading the command line.

use std::path::PathBuf;

use game::{GameError, Mode, Options, USAGE, ViewKind, WeatherOptions};
use rules::weather::WeatherKind;

/// Parses a command line written as one string of space-separated arguments.
fn parse(line: &str) -> Result<Options, GameError> {
  Options::from_arguments(line.split_whitespace().map(str::to_owned))
}

/// Every flag the parser knows. Each must be explained by `--help`.
const FLAGS: [&str; 33] = [
  "--frame-log",
  "--dive",
  "--orbit",
  "--view",
  "--zoom",
  "--walk",
  "--run",
  "--flying",
  "--help",
  "--screenshot",
  "--bench",
  "--in-window",
  "--world",
  "--at",
  "--height",
  "--yaw",
  "--pitch",
  "--hour",
  "--weather",
  "--weather-then",
  "--weather-seconds",
  "--weather-hold",
  "--no-weather",
  "--size",
  "--windowed",
  "--no-vsync",
  "--frames",
  "--seconds",
  "--sound",
  "--no-sound",
  "--volume",
  "--render-sound",
  "--inside",
];

#[test]
fn no_arguments_means_walk_in_borderless_fullscreen_with_vsync_at_ten_in_clear_weather() {
  let options = parse("").unwrap();

  assert_eq!(options.mode, Mode::Play);
  assert!(!options.windowed);
  assert!(options.vsync);
  assert_eq!(options.at, None);
  assert_eq!(options.size, None);
  assert_eq!(options.frames, None);
  assert_eq!(options.hour.to_bits(), 10.0_f64.to_bits());
  assert_eq!(options.weather, WeatherOptions::default());
  assert_eq!(options.weather.start, WeatherKind::Clear);
  assert!(options.weather.drawn && !options.weather.hold && options.weather.then.is_none());
  assert!(options.world.ends_with("build/worlds/meridian"));
}

#[test]
fn a_screenshot_command_reads_every_part_of_the_view() {
  let options = parse(
    "--screenshot out.png --at 88.5,104 --hour 17.5 --weather storm --height 120 --yaw 135 \
     --pitch -25 --size 800x600",
  )
  .unwrap();

  assert_eq!(options.mode, Mode::Screenshot(PathBuf::from("out.png")));
  assert_eq!(options.at, Some((88.5, 104.0)));
  assert_eq!(options.hour.to_bits(), 17.5_f64.to_bits());
  assert_eq!(options.weather.start, WeatherKind::Storm);
  assert_eq!(options.height_meters.to_bits(), 120.0_f64.to_bits());
  assert_eq!(options.yaw_degrees, Some(135.0));
  assert_eq!(options.pitch_degrees, Some(-25.0));
  assert_eq!(options.view, None);
  assert_eq!(options.size, Some((800, 600)));
}

#[test]
fn a_bench_runs_with_no_window_unless_asked_into_one() {
  let unattended = parse("--bench route.json").unwrap();
  let on_screen =
    parse("--bench route.json --in-window --no-vsync --windowed --frames 90").unwrap();

  assert_eq!(
    unattended.mode,
    Mode::Bench {
      route: PathBuf::from("route.json"),
      in_window: false,
      part_by_part: false
    }
  );
  assert_eq!(
    on_screen.mode,
    Mode::Bench {
      route: PathBuf::from("route.json"),
      in_window: true,
      part_by_part: false
    }
  );
  assert_eq!(
    parse("--bench route.json --pass-costs").unwrap().mode,
    Mode::Bench {
      route: PathBuf::from("route.json"),
      in_window: false,
      part_by_part: true
    }
  );
  assert!(parse("--bench route.json --pass-costs --in-window").is_err());
  assert!(!on_screen.vsync);
  assert!(on_screen.windowed);
  assert_eq!(on_screen.frames, Some(90));
  assert_eq!(on_screen.seconds, None);
  assert_eq!(parse("--seconds 2.5").unwrap().seconds, Some(2.5));
}

#[test]
fn a_frame_log_goes_with_a_bench_that_has_no_window_and_with_nothing_else() {
  let logged = parse("--bench route.json --frame-log frames.tsv").unwrap();

  assert_eq!(logged.frame_log, Some(PathBuf::from("frames.tsv")));
  assert_eq!(parse("--bench route.json").unwrap().frame_log, None);

  for line in [
    "--frame-log frames.tsv",
    "--screenshot out.png --frame-log frames.tsv",
    "--bench route.json --in-window --frame-log frames.tsv",
  ] {
    assert!(
      matches!(parse(line), Err(GameError::Argument(message)) if message.contains("--frame-log")),
      "{line} was accepted"
    );
  }
}

#[test]
fn every_weather_of_the_browser_version_is_accepted_by_name() {
  let names = ["clear", "cloudy", "rain", "storm", "fog"];

  for (name, kind) in names.iter().zip(WeatherKind::ALL) {
    assert_eq!(*name, kind.name());
    assert_eq!(
      parse(&format!("--weather {name}")).unwrap().weather.start,
      kind
    );
  }

  assert_eq!(WeatherKind::ALL.len(), names.len());
}

#[test]
fn the_weather_can_be_set_turning_run_ahead_held_and_left_undrawn() {
  let options =
    parse("--weather rain --weather-then clear --weather-seconds 25 --weather-hold --no-weather")
      .unwrap();

  assert_eq!(options.weather.start, WeatherKind::Rain);
  assert_eq!(options.weather.then, Some(WeatherKind::Clear));
  assert_eq!(options.weather.seconds.to_bits(), 25.0_f64.to_bits());
  assert!(options.weather.hold && !options.weather.drawn);
}

#[test]
fn help_wins_over_everything_and_explains_every_flag_and_default() {
  let defaults = parse("").unwrap();

  assert_eq!(parse("--bench r.json --help").unwrap().mode, Mode::Help);
  assert_eq!(parse("-h").unwrap().mode, Mode::Help);

  for flag in FLAGS {
    assert!(USAGE.contains(flag), "--help does not mention {flag}");
    assert!(
      !matches!(parse(flag), Err(GameError::Argument(message)) if message.contains("is not an option")),
      "{flag} is in the usage text but the parser does not know it"
    );
  }

  // The defaults the text quotes are the ones the parser uses.
  assert!(USAGE.contains(&format!(
    "above the ground or the sea. Default {}.",
    defaults.height_meters
  )));
  assert!(USAGE.contains(&format!("time of day, 0 to 24. Default {}.", defaults.hour)));
  // The view's own defaults are not in the options: each view has its own (see the tests
  // of the free camera and of the player), and nothing is set until a flag sets it.
  assert_eq!(
    (
      defaults.view,
      defaults.yaw_degrees,
      defaults.pitch_degrees,
      defaults.zoom_tiles
    ),
    (None, None, None, None)
  );
  assert!(USAGE.contains("Default: third in the window, fly for a screenshot."));
  assert!(USAGE.contains("Default 11, the middle zoom."));
  assert!(USAGE.contains("--weather W     the weather the run begins in, settled"));
  assert!(USAGE.contains("Default clear."));
}

#[test]
fn what_cannot_be_understood_is_refused_naming_the_argument_and_what_it_expects() {
  let refused = [
    ("--fast", "--fast is not an option"),
    ("--hour", "--hour is followed by nothing"),
    ("--hour 25", "--hour 25, expected an hour from 0 to 24"),
    ("--hour -1", "--hour -1"),
    ("--hour noon", "--hour noon"),
    ("--hour NaN", "--hour NaN"),
    (
      "--weather hail",
      "--weather hail, expected clear, cloudy, rain, storm or fog",
    ),
    (
      "--weather-then sleet",
      "--weather-then sleet, expected clear, cloudy, rain, storm or fog",
    ),
    (
      "--weather-seconds 4000",
      "--weather-seconds 4000, expected a number of seconds, 0 to 3600",
    ),
    ("--weather-seconds -1", "--weather-seconds -1"),
    ("--at 12", "--at 12, expected two numbers of tiles as X,Y"),
    ("--at 12,x", "--at 12,x"),
    ("--at inf,3", "--at inf,3"),
    ("--pitch 90", "--pitch 90, expected degrees from -89 to 89"),
    ("--height tall", "--height tall"),
    ("--yaw inf", "--yaw inf"),
    ("--size 800", "--size 800, expected a size in pixels as WxH"),
    ("--size 0x600", "--size 0x600"),
    ("--size -8x600", "--size -8x600"),
    (
      "--frames 0",
      "--frames 0, expected a whole number of frames",
    ),
    ("--frames 1.5", "--frames 1.5"),
    (
      "--seconds -2",
      "--seconds -2, expected a number of seconds, 0 or more",
    ),
    ("--screenshot", "--screenshot is followed by nothing"),
    (
      "--screenshot a.png --bench r.json",
      "--screenshot and --bench together",
    ),
    ("--in-window", "--in-window without --bench"),
    ("--view above", "--view above, expected third, first or fly"),
    (
      "--zoom 0",
      "--zoom 0, expected a view width in tiles, above 0",
    ),
    (
      "--walk -1",
      "--walk -1, expected a number of seconds, 0 or more",
    ),
    ("--walk 1e9", "--walk 1e9"),
    (
      "--dive -0.5",
      "--dive -0.5, expected a number of seconds, 0 or more",
    ),
  ];
  let mut checked = 0;

  for (line, expected) in refused {
    let error = parse(line).unwrap_err();

    assert!(
      matches!(&error, GameError::Argument(message) if message.contains(expected)),
      "{line}: {error}"
    );
    checked += 1;
  }

  assert_eq!(checked, 30);
}

#[test]
fn a_picture_of_the_avatar_reads_its_view_zoom_and_what_it_does_first() {
  let options =
    parse("--screenshot a.png --view third --zoom 2.5 --walk 1.25 --run --flying").unwrap();

  assert_eq!(options.view, Some(ViewKind::Third));
  assert_eq!(options.zoom_tiles, Some(2.5));
  assert_eq!(options.walk_seconds.to_bits(), 1.25_f64.to_bits());
  assert!(options.run && options.flying);
  assert_eq!(options.orbit_degrees.to_bits(), 0.0_f64.to_bits());
  assert_eq!(
    parse("--orbit -90").unwrap().orbit_degrees.to_bits(),
    (-90.0_f64).to_bits()
  );
  // Nobody dives unless asked to.
  assert_eq!(options.dive_seconds.to_bits(), 0.0_f64.to_bits());
  assert_eq!(
    parse("--dive 1.5").unwrap().dive_seconds.to_bits(),
    1.5_f64.to_bits()
  );
  assert_eq!(parse("--view first").unwrap().view, Some(ViewKind::First));
  assert_eq!(parse("--view fly").unwrap().view, Some(ViewKind::Fly));
  assert_eq!(ViewKind::NAMES.len(), 3);
}

#[test]
fn the_rate_frames_are_held_to_is_the_monitor_s_unless_one_is_asked() {
  // Nothing asked: the window reads its monitor and a bench takes the built-in panel's.
  assert_eq!(parse("").unwrap().target_hertz, None);
  assert_eq!(parse("--target-hz 60").unwrap().target_hertz, Some(60.0));
  assert_eq!(
    parse("--bench r.json --target-hz 59.94")
      .unwrap()
      .target_hertz,
    Some(59.94)
  );

  for refused in [
    "--target-hz 0",
    "--target-hz -60",
    "--target-hz fast",
    "--target-hz",
  ] {
    assert!(
      matches!(parse(refused), Err(GameError::Argument(message)) if message.contains("--target-hz")),
      "{refused}"
    );
  }
}
