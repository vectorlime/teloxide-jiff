---
name: upstream-sync
description: Manually merge new upstream teloxide commits (upstream/master) into the fork's main branch. Run only when the owner explicitly asks.
---

# upstream-sync

Run only on the owner's explicit request. Do not commit the merge or push
without the owner's confirmation.

## Steps

1. Start clean: `git status` shows no uncommitted changes, branch is `main`.
2. `git fetch upstream`
3. See what is coming: `git log --oneline main..upstream/master` and
   `git diff main...upstream/master --stat`. Tell the owner what upstream
   changed (new Bot API version, dependency bumps, breaking changes).
4. `git merge --no-commit upstream/master` (asks for permission).
5. Resolve conflicts (see below). Never resolve by taking upstream's side
   wholesale in files the fork changed.
6. Re-apply the fork's rules to code upstream added (see "After the merge").
7. Run the `check` skill. All of it must pass.
8. Update the base hash in `README.md` and `CLAUDE.md` to the new
   `upstream/master` commit, add an entry to `CHANGELOG_FORK.md`, and add
   upstream's breaking changes to `MIGRATION.md`.
9. Show the owner the result and wait for the request to commit.

## Typical conflicts

- **`Cargo.lock`** — do not merge by hand. Take either side, then run
  `cargo update` and re-check `cargo deny`.
- **`crates/*/Cargo.toml`** — upstream touches the features and dependencies the
  fork removed or replaced: `chrono`, `native-tls`, `nightly`, `bincode`,
  `serde_cbor`, `aquamarine`, `sqlx`, `deadpool-redis` and all `*-storage-*`
  features; `schemars` is a dev-dependency pinned to `=1.0.4` without the
  `chrono04` feature. Keep the fork's side and add only upstream's
  unrelated changes. Keep `publish = false`. The `documentation` keys and the
  `[package.metadata.docs.rs]`, `[package.metadata.release]`,
  `[workspace.metadata.release]` and `[[example]]` sections stay removed.
- **`use chrono::{DateTime, Utc};` vs `use jiff::Timestamp;`** — in
  `crates/teloxide-core/src/types/*.rs` and `src/payloads/*.rs`. Keep `jiff`.
- **Dialogues** — the fork removed the whole subsystem:
  `crates/teloxide/src/dispatching/dialogue.rs` and `dialogue/`, the examples
  `dialogue`, `purchase`, `deep_linking`, `db_remember`, the tests
  `redis.rs`, `sqlite.rs`, `postgres.rs`, `HandlerExt::enter_dialogue`, and
  the dialogue-based text in `src/dispatching.rs` and `README.md`. On
  "deleted by us / modified by them" keep the deletion. Upstream code that
  starts using dialogues elsewhere must be adapted or dropped.
- **Deleted files** — these stay deleted; on "deleted by us / modified by
  them" keep the deletion: the whole `.github/` folder (workflows, templates,
  `dependabot.yml`), `triagebot.toml`, `.devcontainer/`,
  `.mailmap`, `.cargo/config.toml`, `Justfile`, `RELEASE_PROCEDURE.md`,
  `CODE_STYLE.md`, `MIGRATION_GUIDE.md`, `DPTREE_GUIDE.md`,
  `crates/teloxide/README.md`, `crates/*/examples/`, and `media/`
  (tests in `crates/teloxide-core/src/serde_multipart/mod.rs` read `Cargo.toml`
  instead of the images; point new upstream tests at it too). New
  upstream examples are not taken, and the `pretty_env_logger` dev-dependency
  must not come back.
- **`rust-toolchain.toml`** — stays on `stable`. If upstream bumps its nightly,
  update the toolchain name in `crates/teloxide-core/src/codegen.rs` (upstream
  does it), in `CLAUDE.md` and the `check` skill.
- **`README.md`** — the fork's notice stays at the very top. The logo, the
  docs.rs, crates.io, CI, DevPod and support chat badges, the nightly setup
  lines, the sections "Dialogues management", "Testing", "Community bots" and
  "Contributing", the question about where to ask questions and links to
  local examples stay removed; the dependency lines point to the fork.
- **`CONTRIBUTING.md`** — only the Bot API part is kept, with the fork's
  header. Take upstream's changes to that part, drop the rest.
- **Manifests** — `repository` points to the fork and there is no `homepage`.
- **`lib.rs` of both crates** — the `html_logo_url` attributes stay removed.

## After the merge: places where upstream re-introduces chrono

A clean merge can still bring `chrono` back in new code. Search and convert:

```sh
grep -rnE "chrono|DateTime<Utc>|from_timestamp\(|\.timestamp\(\)|chrono_duration" crates --include='*.rs'
grep -rnE "nightly|native-tls|nativetls|bincode|cbor|sqlx|redis|dialogue" crates --include='*.rs' --include='*.toml'
```

| Upstream | Fork |
|----------|------|
| `use chrono::{DateTime, Utc};` | `use jiff::Timestamp;` |
| `DateTime<Utc>` | `Timestamp` |
| `DateTime::from_timestamp(x, 0).unwrap()` | `Timestamp::from_second(x).unwrap()` |
| `DateTime::from_timestamp(x, 0)` (an `Option`) | `Timestamp::from_second(x).ok()` |
| `dt.timestamp()` | `dt.as_second()` |
| `chrono::Duration` | `jiff::SignedDuration` |

New date fields in types deriving `schemars::JsonSchema` need
`#[cfg_attr(test, schemars(with = "i64"))]` (or `"Option<i64>"`), because
`schemars` has no `jiff` 1.x support. The payload code generator
(`crates/teloxide-core/src/payloads/codegen.rs`, `src/codegen/schema.rs`)
already emits `jiff::Timestamp`.

Format only what you touched: `rustup run nightly-2025-06-12 cargo fmt --all`.

## Final verification

```sh
cargo tree --workspace --all-features -i chrono      # nothing to print
cargo deny --all-features check advisories bans licenses sources
cargo deny --no-default-features --features macros,rustls,ctrlc_handler,webhooks-axum check advisories bans licenses sources
```

If a new upstream optional feature pulls `chrono`, OpenSSL or a crate with a
RustSec advisory, do not remove it silently and do not add an exception: show
the owner the list and the options.
