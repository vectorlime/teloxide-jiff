---
name: check
description: Run the full set of checks for this fork (tests for both feature sets, chrono absence, cargo deny). Use before reporting any change as done.
---

# check

Goal: 0 errors and 0 new warnings. Run from the workspace root, in this order,
and do not stop at the first failure — collect everything.

```sh
cargo check --workspace --all-targets --no-default-features --features macros,rustls,ctrlc_handler,webhooks-axum
cargo check --workspace --all-targets --all-features
cargo test --workspace --no-default-features --features macros,rustls,ctrlc_handler,webhooks-axum
cargo test --workspace --all-features
cargo tree --workspace --no-default-features --features macros,rustls,ctrlc_handler,webhooks-axum -i chrono
cargo tree --workspace --all-features -i chrono
cargo deny --no-default-features --features macros,rustls,ctrlc_handler,webhooks-axum check advisories bans licenses sources
cargo deny --all-features check advisories bans licenses sources
rustup run nightly-2025-06-12 cargo fmt --all -- --check
```

Run each command as written, one per call: they are allowed without a
permission prompt only in this exact form.

How to read the results:

- `cargo tree -i chrono` must fail with ``package ID specification `chrono` did
  not match any packages`` (exit code 101): `chrono` is not even in
  `Cargo.lock`. `warning: nothing to print.` means `chrono` is back in
  `Cargo.lock` through some optional feature; any tree means it is back in the
  build. Both must be fixed.
- `cargo deny` must end with `advisories ok, bans ok, licenses ok, sources ok`.
  Its own notes `no-license-field` (for `vecrem`) and
  `license-exception-not-encountered` (when `throttle` is off) are expected.
  A rejected license means a new dependency brought a license that is not in
  `deny.toml`: do not add it yourself, report it to the owner. If an
  advisory cannot be fixed by updating a dependency, do not add an exception to
  `deny.toml`: report what it is and what it risks to the owner.
- There are no known compiler or cargo warnings. Any warning is new and must be
  fixed, not silenced.
- Codegen tests need `rustup toolchain install nightly-2025-06-12 --component rustfmt`.

Report honestly: paste the actual `test result:` lines and the `cargo deny`
verdicts, and say what was not run.
