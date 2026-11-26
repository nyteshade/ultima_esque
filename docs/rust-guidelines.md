# Rust guidelines for `native/`

The owner's existing rules, carried over to Rust. Each rule keeps its reason; if a rule and
its reason ever pull apart, follow the reason and say so. Rules marked **Extension** are not
in the sources: each names the rule it extends. "Sources" at the end maps every number.

## 1. The deliverable is the rule, not the instance

1. **Ship the reusable logic** (the formula, the single decision point) "with every constant
   named and its derivation stated". Tuned values, site-specific removals and per-call-site
   caveats "encode the instance instead of the rule", so the next case re-breaks it.
2. **No magic numbers.** Every figure is a `const` with a `///` line giving what it means,
   its unit and its basis. If the answer to "why 70?" is "it looked right", the design is not
   finished. A figure carried from the JS says so: `/// Same value as ICE_FROM in sea-ice.js.`
   Where two places must agree (Rust and WGSL, Rust and JS), the comment names the other one.
3. **Safe at every call site.** A function, type or shader that needs a "don't use this
   for X" note is not done. Put the condition in the type or the signature.
4. **A defect is a family.** When one port, cast or pass is wrong, sweep every place of the
   same shape in the same change.
5. **Do not route around the architecture.** If a special case, a copied function or a flag
   would meet the task where a type is missing, stop, name the proper fix and do that one:
   "the cost for working around it is usually higher than fixing it right in the first
   place." Speed is not the metric: if the right design needs a day, say so and take it.

## 2. Files and modules

File size is a capability constraint, not a style preference: a small model fails on a huge
file, and every reader pays to read the whole file to find one thing. Optimize for finding
ONE thing, not for a line count.

6. **One primary type per file, named for the type**: `ChunkMesh` lives in `chunk_mesh.rs`
   with its inherent `impl`. A file of free functions is one rule, named for the rule and
   for its JS original (`shared/wrap.mjs` → `wrap.rs`, `nearestWrappedDelta` →
   `nearest_wrapped_delta`), so a reader can find the pair. Exceptions, as in the source: a
   type used only in that file, and a type so tied to its host that parting them hides the
   relationship (an error enum beside the one loader that returns it).
7. **One unit of a repeated concept per file, even when there are hundreds**: one model,
   one render pass, one rule, one WGSL shader. The file name is the index.
8. **`lib.rs` and `mod.rs` hold only `//!` docs, `mod` lines and `pub use` by name.** They are
   the index, so nothing is found by opening them. No glob re-exports: a name must be
   traceable to its file.
9. **Sibling types → an area folder**, base file stays put: `terrain/mod.rs` lists
   `terrain/chunk_mesh.rs` and `terrain/ground_colors.rs`.
10. **One type grown past one file → a folder named for the type, base file moves in**:
    `chunk_mesh/chunk_mesh.rs` holds the struct; `chunk_mesh/build.rs` and
    `chunk_mesh/upload.rs` each hold one further `impl ChunkMesh` block; `chunk_mesh/mod.rs`
    is the index (rule 8). `allow-private-module-inception` in `clippy.toml` permits this
    only while the folder module is private: the parent writes `mod chunk_mesh;` and
    `pub use chunk_mesh::ChunkMesh;`, never `pub mod chunk_mesh;`, or Clippy's
    `module_inception` fires.
11. **Four hundred lines is the alarm**, counted with tests and comments, for `.rs` and
    `.wgsl`: "where a file has plainly stopped being one thing". Split by job, not to get
    under the number. A file that truly cannot shrink says at its top what it is and why it
    stays whole (see `renderer/main.js`), and is listed by name with that reason in the guard.
12. **Don't trust a recorded floor.** A note saying a file "cannot shrink" or a cast "is
    safe" is a measurement someone took once. Measure again before believing it.

## 3. Visibility

13. **Widen from evidence, not precaution.** Start private. `pub(crate)` when another file
    in the crate names the item in code (comments and strings don't count); `pub` when
    another crate does. `unreachable_pub` and `dead_code` report what was widened for nothing.
14. **Check the crate for a name collision** before widening or re-exporting a type.

## 4. Moving code (a mechanical split)

15. **A green build is not proof.** `dead_code` is silent for `pub` items and for anything
    behind `cfg`, so a dropped helper can vanish unseen. Before writing, reassemble: every
    non-blank line of the original appears exactly once across the remainder and its new
    siblings, and the only new text is `use`, `mod` and `pub use` lines, `impl` wrappers and
    visibility widenings. Then diff the declared items (`fn`, `struct`, `enum`, `trait`,
    `const`, `static`, `type`, `impl`, `macro_rules!`) before against after.

## 5. Boundaries between crates

16. **Dependencies run one way: `world` ← `rules` ← `render` ← `game`.** A crate may depend
    only on crates to its left, and lists one only once its code names it (rule 13 applied
    to manifests). `world` and `rules`
    never name wgpu, winit or a window: the rules must outlive this renderer (Unreal is
    next). Only `world` knows the world-file format; nothing native reads the tile table or
    the catalog, as nothing in `renderer/` does.
17. **A rule both the picture and the simulation need is one function both call**, as
    `hedgesAt` serves drawing and collision. A shader that must repeat it takes the
    constants from the Rust `const`s rather than retyping them, by one of two routes: a
    value that can change while the program runs travels in a uniform; a fixed one is
    written into the shader text as a WGSL `const` line generated from the Rust `const`
    when the shader module is built. A number literal in a `.wgsl` file that also exists
    in Rust is a defect. This means figures with a meaning (a distance, a colour, a rate);
    the structural `0.0`, `1.0` and `0.5` of ordinary arithmetic are not constants.

## 6. The checks, and the config that turns them on

Every JS module starts `// @ts-check` and a test fails if one does not. Rust always
type-checks, so the same hole is a crate that skips the workspace lints, or an `#[allow]`.

18. **Every crate's `Cargo.toml` has `[lints]` / `workspace = true`**, and no file carries
    `#![allow(...)]`. A single exception is `#[expect(lint, reason = "...")]` on the smallest
    item: it fails once it is no longer needed, and the reason is the "say why" the JS has.
19. **A lint is turned on with its reason in a comment beside it**, as `eslint.config.js`
    does. When a class of mistake bites once, add the lint that catches the class.

In `native/Cargo.toml`, every lint below is set to `"warn"` (the checklist commands make
warnings fail); the two groups are written `{ level = "warn", priority = -1 }`.

- `[workspace.lints.rust]`: groups `unused` (the twin of `no-unused-vars` and, through
  `unused_mut`, of `prefer-const`) and `nonstandard_style` (naming); `missing_docs` (every
  public item says what it is, as the JSDoc does); `unreachable_pub` (rule 13);
  `unsafe_code` (rule 26).
- `[workspace.lints.clippy]`, documentation: `missing_docs_in_private_items` (private
  constants and helpers are documented too), `missing_errors_doc`, `missing_panics_doc`.
- Opt-outs and indexes: `allow_attributes`, `allow_attributes_without_reason` (rule 18),
  `wildcard_imports` (rule 8), `undocumented_unsafe_blocks` (rule 26).
- Failure: `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro`
  (rule 25).
- Numbers: `cast_possible_truncation`, `cast_possible_wrap`, `cast_sign_loss`,
  `cast_precision_loss` (every lossy `as` is looked at), `cast_lossless` (use `From` where
  nothing is lost), `lossy_float_literal`, `iter_over_hash_type` (rules 21–23).
- `native/clippy.toml`: `allow-private-module-inception = true`, and
  `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests`, all `true`.
  These three cover only `#[test]` functions and `#[cfg(test)]` modules, not a helper
  function in `tests/`. So each `mod` line in a test crate's `main.rs` carries
  `#[cfg(test)]` (always true there), with a comment saying why.
- `native/rustfmt.toml`: `edition = "2024"`, `max_width = 100`, `tab_spaces = 2`,
  `newline_style = "Unix"` (the JS is 100 columns wide with a two-space indent).
- Do not turn on `clippy::nursery` as a group: its `suboptimal_flops` asks for `mul_add`,
  which breaks rule 22.

20. **A guard test for what no lint covers**, the twin of `tests/imports.test.mjs`, at
    `native/world/tests/house_rules.rs`. It walks `native/` (skipping `target/`) and fails,
    listing the offenders, if any `.rs` or `.wgsl` file is over 400 lines or any crate
    manifest lacks `[lints]` / `workspace = true`. Like the JS one, it also asserts how many
    files it checked, so a guard that walks nothing cannot pass.

Kept by hand, since stable rustfmt has no setting for it: a blank line before `return`, `if`,
`for`, `while`, `loop` and `match` unless it opens the block. `else` stays on the brace's
line (`control_brace_style` is nightly-only).

## 7. Matching the JS exactly

**Extension** of the plan's "must give the same answers" and of rule 1: each translation
below is written once, in one documented module in `world`, and never retyped at a call site.

21. **A JS number is `f64`.** Ported rules compute in `f64`. Use `f32` only where the JS
    holds a `Float32Array` (heights), widening with `f64::from` on read. An integer the JS
    treats as 32-bit is `i32` or `u32` with `wrapping_*` arithmetic (`Math.imul` is
    `i32::wrapping_mul`; `>>>` is a `u32` shift).
22. **Same operations in the same order.** No `mul_add`, no reordering of sums, no `powi`
    for a written-out product. `+ - * /`, `%`, `sqrt`, `floor`, `ceil`, `trunc` and `abs`
    then agree bit for bit.
23. **These differ, and a plain translation is wrong:**

    | JS | Rust trap |
    |---|---|
    | `x \| 0`, `x >>> 0` | `x as i32` saturates (`3e9 as i32` is `2147483647`; JS gives `-1294967296`) |
    | `Math.round(x)` | `f64::round` rounds halves away from zero (`-2.5` → `-3`; JS gives `-2`) |
    | `Math.min`, `Math.max` | `f64::min`/`max` drop a NaN; JS returns NaN |
    | `Map`, `Set`, object keys | insertion order in JS; `HashMap` order is random. Use `Vec` or `BTreeMap` |
    | `sin`, `cos`, `pow`, `exp` | not promised identical between V8 and Rust's math library (measured: `sin` and `cos` differ in about 4% of inputs, by 1 ULP) |
    | `Math.hypot` | `f64::hypot` differs from V8 in about a third of inputs; use `js_number::hypot`, which follows V8's steps |

24. **Fixtures compare exactly** (`f64::to_bits`, or `assert_eq!` on integers). If a
    transcendental makes that impossible, report it; the fix is one named tolerance constant
    with its derivation in the fixture reader, never an epsilon chosen per test. A rule
    that uses a transcendental but is bit-identical over its fixture stays exact, with a
    comment naming the close comparison to switch to if another platform's math library
    breaks it.

## 8. Failure, unsafe, features, dependencies

25. **Extension** of rule 3 and of how the JS loaders fail. No `unwrap`, `expect` or `panic!`
    outside tests: a rule is a total function, and anything that reads data returns `Result`
    with one error enum per crate. The message names the offending value and what was
    expected, as the JS does (`Tile 12 uses terrain "x", missing from the catalog`).
    A world file of an unknown format or version is refused, naming what was found and what
    this build reads; a version is never guessed.
    The lints cannot see three ways a GPU program still panics, so these are kept by hand:
    - **wgpu reports a validation error to the device's uncaptured-error handler, and the
      default handler panics.** Every `wgpu::Device` gets `on_uncaptured_error` installed
      at creation, by the one function that creates devices; the handler records the error
      and the frame loop returns it. No device is made any other way.
    - **winit's callbacks return `()`.** The application stores the first error it meets,
      calls `event_loop.exit()`, and `main` returns that error after `run_app`. An error is
      never dropped or logged in place of being returned.
    - **Some wgpu calls panic on misuse instead of reporting** (a slice range outside its
      buffer, reading a buffer that is not mapped). Each such call sits in one safe wrapper
      that checks the condition first and returns the crate's error (rule 3).
    - **A thing the platform may lack is not an error.** Where a platform has no cursor grab
      or no timestamp queries, the function returns that fact as a value, the program runs
      without it, and says so once. Only what the program cannot run without is fatal.
    Slice indexing (`a[i]`) panics too. Index only where the bound is established in the
    same function; otherwise use `get` and return the error.
26. **Extension** of rule 18. `unsafe` is an opt-out from checking: none in `world` or
    `rules`. Elsewhere only where an API demands it, behind `#[expect(unsafe_code, reason)]`
    with a `// SAFETY:` comment, wrapped in one safe function (rule 3). `unsafe_code` stays
    at `"warn"`, never `"forbid"`: a forbidden lint cannot be expected, so the one reasoned
    exception would become impossible. In wgpu 30 the calls that need `unsafe` are the
    pipeline cache, `LoadOp::DontCare`, experimental features, a surface from a raw handle,
    trusted or passthrough shaders, and hal interop; nothing in phases 0–3 needs them.
27. **Extension** of rule 18. Code behind a Cargo feature or `cfg(target_os)` is unchecked
    unless that configuration is built. Add no feature without a need; if one exists, the
    checklist commands gain `--all-features`. Keep platform `cfg` out of `world` and `rules`.
28. **Extension** of the JS side's two runtime dependencies and of the plan. Each dependency
    is listed once, in `[workspace.dependencies]`, with a comment saying what it is for. Read
    the current docs for the version in `Cargo.lock` before coding against it, not memory.

## 9. Comments, names, tests

29. **Doc comments say what the thing does in the world, in plain words, with units and
    ranges** ("in tiles", "0–24", "0 at the equator, 1 at a pole"), and when to use it.
    They do not restate the code. Names are whole words (`nearest_wrapped_delta`, `tilled`).
30. **A rule lives in a plain module so it can be tested without a GPU**, as the JS rules
    load under Node. If logic in `render` or `game` grows a rule, move it to `rules`.
31. **Tests go in the crate's `tests/` folder and use the public API**, named as a sentence
    (`nearest_wrapped_delta_picks_the_nearest_copy`). An in-file `#[cfg(test)]` module is only
    for a private helper, and counts toward the file's lines. A test that sweeps (every
    fixture, every file) asserts how much it swept. The JS tests stay as they are.
    A test helper lives in the test crate that uses it. When a second crate needs the same
    helper (the fixture readers, once `rules` has its first port), it moves to one
    dev-only workspace crate that both list under `[dev-dependencies]`; it is not copied.
    That crate is a library, so the `allow-*-in-tests` settings do not reach it: where a
    helper must stop a test by panicking, its `impl` block carries one
    `#[expect(..., reason)]` (rule 18). In a move (rule 15) such an attribute counts as
    allowed new text, as does a path comment corrected for the new location.
32. **No step counts as done unseen**: look (screenshot), measure (bench), compare (browser).
    A GPU pass time is read only after that pass has finished on the GPU: resolving the
    timestamp query in the same command buffer read the end time as 0 in a quarter to a
    half of passes on Apple silicon. A timestamp of 0 means "not recorded" and is left out
    of the figures, with the count of those left out printed beside them.

## Before calling work done

Run from `native/`:

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace` (includes the guard test and every JS fixture)
- [ ] `npm test` and `npm run lint` from the root still pass, if anything outside `native/` changed
- [ ] Each new file holds one thing and is named for it; `mod.rs`/`lib.rs` are indexes only
- [ ] Every new number is a documented `const`; every `#[expect]` has a reason
- [ ] Nothing was widened without a caller in another file; moved code was proven lossless (rule 15)
- [ ] No JS-to-Rust number translation was retyped outside its one module (rules 21–24)
- [ ] Anything that draws was looked at, benched and compared (rule 32)

## Sources

| Rules | Source |
|---|---|
| 1–5 | Fina, `global` partition, resume guideline "Cure the cause, never dodge the symptom" (quotes are the owner's) |
| 6, 7, 9, 10, 12–15 | `/Users/brie/.claude/CLAUDE.md`, "Source File Organization" and its two subsections |
| 8 | CLAUDE.md "the filename becomes the index"; `renderer/models/*/index.js`; the mechanism is an extension |
| 11 | `tests/imports.test.mjs` (400 lines); CLAUDE.md "say so at the top of the file"; `renderer/main.js` header |
| 16, 17 | `README.md` "Three rules keep the pieces separate"; `docs/native-renderer-plan.md` crate table; `renderer/hedge-rule.js`, `renderer/sea-ice.js` |
| 18, 20 | `tests/imports.test.mjs` (`// @ts-check` guard); Fina `ultima_3d` milestone "Round 186: guard test for type-check headers and file size" |
| 19, lint and rustfmt settings | `eslint.config.js`; Fina `ultima_3d` note tagged gotcha/lint; plan "Tooling: cargo fmt, cargo clippy -- -D warnings, cargo test" |
| 21–24, 26–28 | Extension (of the plan's "What gets ported, with proof" and phase 0, `package.json`, rules 1 and 18) |
| 25 | Extension; `shared/world-loader.mjs`, `tools/precompute/classify.mjs`; Fina `global` decision "Generic data-evolution doctrine" (rules 4 and 5) |
| 29 | JSDoc in `shared/wrap.mjs`, `renderer/tide-height.js`, `renderer/whereabouts.js`; `README.md` "Units" |
| 30, 31 | `tests/*.test.mjs`; `renderer/hedge-rule.js` header; Fina `ultima_3d` milestones "rules moved to plain modules and tested" |
| 32 | `docs/native-renderer-plan.md` "How each step is checked" |
| Corrections of 2026-11-25 to rules 10, 16, 17, 25, 26, 31, 32 and the `clippy.toml` note | Found while building phase 0 and the wgpu 30 probe kept in `docs/reference/wgpu-probe/` |
