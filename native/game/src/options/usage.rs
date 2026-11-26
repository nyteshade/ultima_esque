//! The text `--help` prints.

/// How to run the program. Printed by `--help`.
pub const USAGE: &str = "\
overland native, phase 4: the ground of a world, its sea and rivers and the avatar that walks
and swims it, under the sun, the moon and the stars, in a window or as a picture.

  game [options]                       walk the world in a window
  game --screenshot OUT.png [options]  draw one frame with no window and write it as a PNG
  game --bench ROUTE.json [options]    follow a fixed route and print CPU and GPU frame times

In the window, behind the avatar: the mouse orbits the camera and the wheel zooms; W A S D or
the arrows walk, Shift runs; in the sea the avatar swims, C dives and Space rises; Space twice
takes off, Ctrl lands, and in flight Shift boosts; 1 2 3 are the near, middle and far zoom;
F looks through the avatar's eyes and back; V changes to the free camera and back; Escape
quits. With the free camera: the mouse looks, W A S D fly, Space rises, C sinks, Shift boosts.
Top left, each second: the mean frame time in milliseconds; the frame rate; then the target
rate (the monitor's), how many frames missed a refresh in that second and the worst frame in
milliseconds. The same is logged. A steady picture misses none.

The water: the sea's surface rides a slow swell on the tide, clear looked down into and the
colour of the sky toward the horizon, with the sun's or the moon's glint on its small waves;
foam laps up and down the beaches and a net of light plays on the bed of the shallows; toward
the map's north and south edges the sea carries ice, which bears the avatar's weight. A
swimmer leaves rings on the surface and a diver breathes out bubbles; a camera below the
surface sees the world from under the sea.

The view (a bench takes its own from the route):
  --view V        third (behind the avatar), first (through its eyes) or fly (the free
                  camera, with no avatar). Default: third in the window, fly for a screenshot.
  --at X,Y        where the avatar or the free camera is, in tiles. Default: beside the
                  world's first landmark for the avatar, over it for the free camera.
  --yaw DEG       compass bearing the view looks along: 0 north, 90 east. Default: 0 for the
                  free camera; for the avatar the browser version's start, about -34.
  --pitch DEG     tilt of the view, -89 to 89; negative looks down. Default -10 for the free
                  camera and about -32 behind the avatar, where the camera sits no lower than
                  7 degrees above it and rises to see over hills; level through its eyes.
  --zoom TILES    how many tiles the view behind the avatar spans. Default 11, the middle zoom.
  --height M      meters the free camera is above the ground or the sea. Default 30. Below 0
                  over the sea puts it under the surface.

The avatar in a screenshot (the avatar first stands for two seconds, so that it and the
camera come to rest: afloat if it was set down in the sea):
  --walk S        then hold W for S seconds, in steps of 1/120 s, before the picture.
  --run           hold Shift as well.
  --dive S        then hold C for S seconds: an avatar afloat goes under, 2.4 m a second
                  down to the seabed, and breathes out bubbles.
  --flying        take off before anything else.
  --orbit DEG     last, swing the camera DEG degrees round the avatar, clockwise seen from
                  above, as a drag of the mouse would: 90 shows a walker from its left side.

When:
  --hour H        time of day, 0 to 24. Default 10. It sets where the sun and the moon stand,
                  the moon's phase, the light's colour and strength, the shadows, the sky's
                  colours, the stars, the haze, the morning mist (thickest at 6.4) and the
                  tide: high water, 14 cm above mean sea level, at 1.5 and 13.5, and low
                  water, 14 cm below it, at 7.5 and 19.5. In the window the day then runs on,
                  a day in 24 minutes; a screenshot and a bench hold the hour still.
  --weather W     clear, cloudy, rain, storm or fog. Default clear. Checked but not drawn
                  yet: weather comes in phase 6.

What stands on the land (trees, rocks and everything else with a model; each is drawn at
one of four levels of detail by its size on screen, dissolving from one to the next):
  --quality Q     the models' triangle budget, above 0 and at most 16: 1 is the stock one, 2
                  about twice the triangles of every model. Default 1.
  --detail D      how far off each level of detail is kept, 0.25 to 4: 1 changes level where
                  the models were built to change (30, 120 and 480 m in a picture 2234
                  pixels high through 60 degrees; further in a larger picture), 2 at twice
                  the distance. Or `auto`: steered by frame time, down when a frame's work
                  passes four fifths of the time the target rate gives it and back up when
                  it is under two thirds, so the picture is as detailed as the machine draws
                  at a steady rate. Default: auto in the window; 1 for a screenshot and a
                  bench, whose frames are then the same every run.
  --bare          leave everything that stands on the land out, and the grass, flowers and
                  crops that grow on it: the bare ground, to compare costs against.
  --no-grass      leave only the grass, the flowers and the crops out. They grow round the
                  avatar (round the free camera when there is none): every clump out to
                  64 m, a quarter of them, drawn wider, on out to 256 m, thinning and
                  shrinking away with distance; they sway in the wind and are trodden down
                  where the avatar stands.
  --model NAME    with --screenshot: one model of the catalog alone on the ground at --at,
                  such as prop/broadleaf_a, with a camera that holds all of it. A name the
                  catalog does not have lists the names it has.
  --level N       with --model: the level of detail to draw it at, 0 (near) to 3 (horizon).
                  Default: chosen by its size on screen.
  --turn DEG      with --model: turn it on its turntable, clockwise seen from above.
  --landmark NAME with --screenshot: stand before the landmark of that name and look at it
                  (a town, village, keep or citadel from outside its gate; a shrine, cave,
                  ruin, standing stone or waystone from a few paces): it sets --at and --yaw
                  where they are not given. Every landmark stands at true scale with the mill,
                  harbour and lighthouse the rules give it. A name is matched whole without
                  regard to case, or by its start if only one begins so; one that matches
                  none lists them. `--landmark list` draws nothing and prints every
                  landmark with how its buildings were fitted to their ground.

The picture:
  --size WxH      size in pixels. Default 1920x1080 for a screenshot, 3456x2234 for a bench
                  with no window, and the system's choice for --windowed. Ignored in
                  fullscreen, which uses the display's own size.
  --windowed      an ordinary window instead of borderless fullscreen.
  --no-vsync      present frames as soon as they are drawn instead of waiting for the display.
  --frames N      stop by itself after N frames (window and bench).
  --frame-log F   with --bench and no window: write one line per frame to the file F (frame
                  number, when it began by the system's clock and by the steady clock, CPU ms,
                  whole-frame ms, GPU ms of each pass, when the GPU began and ended the frame
                  by its own clock, chunks uploaded, chunks drawn, triangles), to find which
                  frames ran long and why. tools/gpu-watch/ sets them beside what else was on
                  the GPU.
  --target-hz N   the refresh rate frame times are held to, in place of the default. The
                  default is the monitor's own rate: in the window, that of the monitor the
                  window is on, read again whenever the window moves or the display's mode
                  changes; for a bench with no window, that of the main display. If no
                  display says its rate, 120 Hz stands in and the output says so. A frame
                  has 1000 / N ms. Every run prints the target and where it came from, and
                  a bench also counts, for comparison, the frames over 60 Hz and 120 Hz when
                  they are not the target. With vsync on the display still paces the
                  window: N above the monitor's rate cannot be met, each frame lasting a
                  whole refresh, so every frame counts as missed; N below it counts only
                  the frames that would stutter at N. Add --no-vsync to measure against a
                  rate the monitor does not have.
  --seconds S     stop the window by itself after S seconds, even if no frame could be shown
                  (a hidden window or a sleeping display shows none).
  --in-window     with --bench: follow the route in the real window instead of with no window.

Other:
  --world DIR     the world folder to read. Default: build/worlds/meridian of this checkout.
  --help          print this text.
";
