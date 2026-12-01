//! The text `--help` prints.

/// How to run the program. Printed by `--help`.
pub const USAGE: &str = "\
overland native, phase 4: the ground of a world, its sea and rivers and the avatar that walks
and swims it, under the sun, the moon and the stars, in a window or as a picture.

  game [options]                       walk the world in a window
  game --screenshot OUT.png [options]  draw one frame with no window and write it as a PNG
  game --bench ROUTE.json [options]    follow a fixed route and print CPU and GPU frame times
  game --render-sound OUT.wav [options] run the sound with no device and write it as a WAV file

In the window, behind the avatar: the mouse orbits the camera and the wheel zooms; W A S D or
the arrows walk, Shift runs; in the sea the avatar swims, C dives and Space rises; Space twice
takes off, Ctrl lands, and in flight Shift boosts; 1 2 3 are the near, middle and far zoom;
F looks through the avatar's eyes and back; V changes to the free camera and back; E goes
through the door or down the cave at hand, or speaks to whoever is near; T turns the weather
to its next kind, G moves the clock on two hours and M mutes the sound. With the
free camera: the mouse looks, W A S D fly, Space rises, C sinks, Shift boosts.
The mouse: while the window has the keyboard the game holds the mouse, with the cursor
hidden at the window's centre. Escape lets it go and shows the cursor, and the world runs
on; a click in the window takes it back, and Escape again quits. Another window coming to
the front lets it go as well, and coming back takes it again unless Escape had let it go.
The mouse buttons do nothing else yet. A bench in the window has no use for the mouse, and
there Escape quits at once.
Top left, each second: the mean frame time in milliseconds; the frame rate; then the target
rate (the monitor's), how many frames missed a refresh in that second and the worst frame in
milliseconds. The same is logged. A steady picture misses none.

The water: the sea's surface rides a slow swell on the tide, clear looked down into and the
colour of the sky toward the horizon, with the sun's or the moon's glint on its small waves;
foam laps up and down the beaches and a net of light plays on the bed of the shallows; toward
the map's north and south edges the sea carries ice, which bears the avatar's weight. A
swimmer leaves rings on the surface and a diver breathes out bubbles; a camera below the
surface sees the world from under the sea.

The gates: by night, while the moon is up and the sun down, an oval of light stands in the
ring of every waystone, silver under a full moon and violet under a new one. An avatar that
walks into one is carried to another waystone: the picture fades to dark and back, and it is
set down beside the far stone. Which stone a gate leads to changes with the night of the
moon's eight-day month. Near a waystone the readout and the log say where its gate leads or
when it opens. A screenshot at a night --hour shows them; --walk can walk the avatar through
one.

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
  --weather W     the weather the run begins in, settled: clear, cloudy, rain, storm or
                  fog. Default clear. It sets the cloud and the shadows the clouds throw
                  as they drift downwind, the light and the haze and how far the eye sees,
                  rain (snow in cold country: toward the poles and on high ground), wet
                  ground, lightning in a storm, and the wind in the leaves, the grass, the
                  sea, the rain and the chimney smoke. In the window the weather then
                  changes by itself after two and a half to five minutes, easing from one
                  kind to the next over about nine seconds, as the browser version's does;
                  a screenshot is of the moment it begins, and a bench steps it with the
                  route. A rainbow stands opposite a low sun as rain clears, the aurora
                  hangs in clear polar nights, shooting stars cross clear night skies.
  --weather-then K  the weather is already turning from W into K as the run begins: with
                  --weather rain --weather-then clear --weather-seconds 25, rain is still
                  in the air as the sun comes out, and a low sun stands a rainbow.
  --weather-seconds S  the weather has already run S seconds (0 to 3600) when the run
                  begins: in a storm the first strike comes at 6 s, its bolt showing for
                  half a second; on a clear night the first shooting star crosses at 8 s,
                  for three quarters of a second.
  --weather-hold  the weather stays as --weather leaves it and never changes by itself.
  --no-weather    draw none of the weather: no cloud or shadow of cloud, nothing falling,
                  no bolt, bow, aurora, shooting star or smoke, and dry ground; the light
                  and the haze are still the weather's. To measure what drawing it costs.

What stands on the land (trees, rocks and everything else with a model; each is drawn at
one of four levels of detail by its size on screen, dissolving from one to the next):
  --quality Q     the models' triangle budget, above 0 and at most 16: 1 is the stock one, 2
                  about twice the triangles of every model. Default: 2 in the window; 1 for
                  a screenshot and a bench, whose pictures and times are then the same every
                  run.
  --detail D      how far off each level of detail is kept, 0.25 to 4 (`auto` steers it no
                  lower than 0.5): 1 changes level where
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
  --below         with --landmark a cave or ruins: look round the first level of the
                  dungeon under it, its torches lit and its bats and rats about.

The picture:
  --size WxH      size in pixels. Default 1920x1080 for a screenshot, 3456x2234 for a bench
                  with no window, and the system's choice for --windowed. Ignored in
                  fullscreen, which uses the display's own size.
  --render-scale S  the share of the screen's size, along each side, the picture is drawn
                  at before it is brought up to the screen's size, 0.33 to 1. Default: 1
                  for a screenshot and a bench; in the window, at most 0.85, or less where
                  a 4K panel's 3840x2160 pixels hold fewer (a 4K display driven at
                  6400x3600 is drawn at 0.6).
  --windowed      an ordinary window instead of borderless fullscreen.
  --hud           with --screenshot: draw the text on screen over the picture as the window
                  shows it (the readout top left, the help line bottom left), sized for the
                  built-in Retina panel. The window always shows it; H hides it there.
  --no-vsync      present frames as soon as they are drawn instead of waiting for the display.
  --frames N      stop by itself after N frames (window and bench).
  --pass-costs    with --bench and no window: hand the GPU each part of every frame alone and
                  wait for it before the next, so each part's time is its own and not shared
                  with the part it overlapped. The frames are slower; for measuring.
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

The sound: wind and its gusts, rain and its patter on the ground or a roof, surf within
earshot of the sea, the rumble under it, thunder after each strike of lightning, footsteps
by the ground underfoot (grass, earth, sand, snow, stone, boards, water), birds by day and the
dawn chorus, crickets and in the marsh frogs by night, and a hearth's roar and crackle inside
a building. All of it is made as it plays, from the browser version's rules; nothing is
recorded. It plays through the system's default output device at that device's own rate;
with no device, or one that refuses, the game runs silent and says so. A device lost while
playing is tried again every two seconds. The log says which device opened, and at the end
how the audio thread kept up.
  --no-sound      play no sound in the window.
  --sound         play sound in a bench in the window, which is silent otherwise. A
                  screenshot and a bench with no window never play any.
  --volume V      how loud, 0 to 1 of full. Default 1.
  --render-sound OUT.wav
                  instead of a window, run the sound for --seconds (default 12) with no device
                  and write it as 16-bit stereo at 48 kHz, then print what was heard, its peak
                  and RMS level and its level in four bands of frequency, and the time the
                  mixing took. The avatar is set down at --at (or before --landmark), takes
                  off with --flying and stands two seconds before the sound starts; then it
                  walks along --yaw for the first --walk seconds of it (--run runs) and holds
                  the dive key for the --dive seconds after. The hour stands still; the weather
                  settles to --weather first, as for a screenshot.
  --inside KIND   with --render-sound or --screenshot (--view third or first): set the avatar
                  down in the largest ground-floor room of the nearest building of that kind
                  to --at, such as cottage, inn or barracks.

Other:
  --world DIR     the world folder to read. Default: build/worlds/meridian of this checkout.
  --help          print this text.
";
