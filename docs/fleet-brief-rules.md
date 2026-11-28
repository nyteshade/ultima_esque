# Rules for Fina fleet jobs in this project

Every fleet brief points here. Follow all of it.

RULES FOR THIS JOB (all firm)
- Set-up in your worktree first: `npm ci`, then `npm run build:world` (about 30 s). It makes the world that the tests read. Do not use any folder outside your worktree.
- Your sandbox has NO GPU: you cannot run the game, take screenshots or run frame-time benches. Do not try. Check your work with tests, and with small tests or examples that print numbers. The orchestrator takes pictures after merging.
- While editing, check with `cargo check` (or your LSP). Run the full checks ONCE at the end. From native/: `cargo fmt --all -- --check`, `nice -n 15 cargo clippy --workspace --all-targets -j 4 -- -D warnings`, `nice -n 15 cargo test --workspace -j 4`. From the root: `npm test`, `npm run lint`, `npm run fixtures:check`. If two rules parity tests fail only because build/fixtures/*.json is missing, run `npm run fixtures` and run them again.
- Never loosen a test to make it pass. If a test measures something your change truly alters (for example, a count of trees near a route), report it: the test, the old value, the new measured value, and why it changed. Then set the new limit at about two-thirds of the measured value, with a one-line comment giving the measured value. List every such change in your report.
- If your change breaks a test, and the proper fix is in code your change affects (for example, a far detail level that no longer matches the near one), make that fix. Hand work back with a failing test only if the fix needs a choice only the owner can make, and then say so first in your report.
- Before you write "not committed" or "untracked" about any file, check it with `git show --stat HEAD`.
- If a rule exists in both JavaScript (renderer/) and Rust (native/rules/), change both, keep them equal, and regenerate fixtures (`npm run fixtures`). `npm run fixtures:check` must pass.
- Files of 400 lines or fewer (native/world/tests/house_rules.rs checks this). Raise `FEWEST_SOURCES` there by one per file you add, with a word in its comment. One primary type per file, named for it.
- Every number that is a choice about the world is a named const with a `///` comment in plain words, giving what it is and its unit. Read docs/rust-guidelines.md, rules 10, 16 and 17.
- Comments in plain words: short sentences, no jargon.
- Before you commit, run `git status --short`. Commit ONLY the source files you meant to change. Never commit build/, target*/, node_modules/, logs or scratch files. If `git status` shows over 100 files, stop and find out why.
- Do not delete files you did not create, except where the task says so.

REPORT, in plain words:
- what you changed, with files and line ranges;
- every number changed (old → new) and why, with your source for real-world figures;
- every test limit you changed (old → measured → new);
- every check, with pass and fail counts;
- what you could not do.
Do not claim a check passed unless you ran it.
