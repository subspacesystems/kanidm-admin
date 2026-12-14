# proxy-test-autodiscovery: generate the proxy test module list from `app/tests/proxy_*/`

## Goal
Today every feature that has a proxy test adds a `#[cfg(..., fork_test = "<dir>")] #[path = ...] mod ..._integration;`
block to `app/src/proxy/mod.rs`. Make `build.rs` generate that list instead, so adding `app/tests/proxy_<dir>/mod.rs`
is all a feature needs and `proxy/mod.rs` never changes again. The tests in `app/tests/proxy_test_modules.rs` (already
written, do not edit) must pass; every existing proxy test module must still compile and run under
`--features testcontainer` with unchanged test paths.

## Requirements
### `app/build.rs`
- Replace `emit_test_module_cfgs` with a function (e.g. `write_proxy_test_modules`) that scans `<manifest>/tests/` for
  directories named `proxy_*` containing a `mod.rs`, sorted by directory name.
- Write `$OUT_DIR/proxy_test_modules.rs` with, for each directory, exactly:

  ```
  #[cfg(all(test, feature = "testcontainer"))]
  #[path = "<absolute path to tests/<dir>/mod.rs>"]
  mod <name>_integration;
  ```

  `<name>` is the directory name without the `proxy_` prefix (`proxy_env` -> `env_integration`,
  `proxy_sa_reset_gidnumber` -> `sa_reset_gidnumber_integration`). Write the path with `{:?}` so it is an escaped string
  literal, on one line (`#[path = "..."]`). Paths must be absolute: a relative `#[path]` inside an `include!`d file does
  not resolve against `src/proxy`. Confirm that by building before settling on it.
- Always write the file (empty if `tests/` is missing or has no matches), so `include!` always compiles. Panic with a
  clear message if writing fails, like the rest of the script.
- Keep it called before the `APP_SKIP_FRONTEND_BUILD` early return, and keep `emit_rerun_if_changed(manifest_dir,
  "tests")` so a new directory re-runs the script.
- Remove the `fork_test` cfg and its `rustc-check-cfg` line. `grep -rn fork_test` first: only `build.rs`,
  `proxy/mod.rs` and `tests/README.md` use it.

### `app/src/proxy/mod.rs`
- Delete the 14 `fork_test` blocks and their comments (everything after `mod integration;`).
- Keep `#[cfg(all(test, feature = "testcontainer"))] mod integration;` and the `pub mod` lines as they are.
- Add, at module level, a short comment and
  `include!(concat!(env!("OUT_DIR"), "/proxy_test_modules.rs"));`. Do NOT wrap it in an inline `mod`: the test files
  use `super::integration::...`, which must keep resolving.

### `app/tests/README.md`
- Rewrite for the new rule: each `tests/proxy_<name>/mod.rs` is a unit-test module of the app crate, generated into
  `proxy::<name>_integration` by `build.rs`; adding the directory is enough, nothing in `src/` to edit; helpers come
  from `super::integration`. No mention of `fork_test`. Keep it short and keep the file (it keeps `tests/` present).

### Rules
- Format like the code around it; do not run rustfmt or touch other code. Do not edit any `tests/proxy_*/mod.rs`.
- No new dependencies.

## Acceptance
- `run-tests -p app --features testcontainer proxy_test_modules` passes (the four tests in
  `app/tests/proxy_test_modules.rs`).
- The existing proxy test modules still build and keep their paths (e.g. `proxy::env_integration::...`); the full oracle
  runs them against the run's Kanidm.

## Where to look
- `emit_test_module_cfgs`, `emit_rerun_if_changed`, `main` in `app/build.rs`.
- `app/src/proxy/mod.rs` (the blocks to delete, `mod integration;`), `app/src/proxy/integration.rs` (helpers the test
  modules reach as `super::integration`).
- `app/tests/proxy_env/mod.rs` (header comment about `super::integration`), `app/tests/README.md`.
- `app/Cargo.toml`: feature `testcontainer`.
