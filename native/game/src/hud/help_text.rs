//! The help line: what each key does in this program.

/// The keys and what they do, as the browser version's `#help` line in
/// `renderer/index.html` lists its own, in its words where the key is the same. The keys
/// the browser version has and this program does not yet answer (E, T, G, M) are left out;
/// V, the mouse held by a click and Escape are this program's own (`window/controls`,
/// `window/mouse`).
pub const HELP_TEXT: &str = "WASD / arrows: move · Shift: run / boost · Space twice: fly · \
                             Ctrl: land · C: dive · F: first person · V: free camera · \
                             H: hide text · mouse: orbit · scroll: zoom · \
                             1 / 2 / 3: near / middle / far · click: hold the mouse · \
                             Esc: let it go, twice: quit";
