# integration-cleanup

Remove the stale stub comment and the `#[allow(dead_code)]` on `env_or_container_router`.

## Why
The comment says the function awaits the `test-env-kanidm` task. That task merged and the autodiscovered
proxy tests (`app/tests/proxy_*/mod.rs`) call the function. `proxy::integration` is only compiled under
`cfg(all(test, feature = "testcontainer"))`, and the tests use the function there, so the allow is no longer needed.

## Change
In `app/src/proxy/integration.rs`, immediately above `pub(super) async fn env_or_container_router`:
- delete the two-line comment starting `// Stub awaiting the` and the line `#[allow(dead_code)]`.

Nothing else: no reformatting, no other edits, no new tests (existing proxy tests are the callers).

## Fallback
If `cargo check --tests --features testcontainer` then prints a new `dead_code` warning for
`env_or_container_router`, restore `#[allow(dead_code)]` with an accurate one-line comment (no mention of
the stub or of the task), and say so in the commit message.

## Acceptance
- `cargo check --tests --features testcontainer` and plain `cargo check` show no new warnings.
- clippy gate passes; diff touches only that function's preceding lines.

## Where to look
- `show env_or_container_router`
- `outline app/src/proxy/integration.rs`
- callers: `grep env_or_container_router app/tests`
- module gate: `app/src/proxy/mod.rs` (`mod integration;`)
