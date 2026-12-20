# teloxide-jiff

Unofficial fork of [teloxide](https://github.com/teloxide/teloxide) (MIT) that
uses `jiff` instead of `chrono` and adds Bot API features upstream has not
reached. Forked from upstream commit `85a3a62bcd5c893d20ded768f6a0e0205e16f6d9`
(the current base hash is also in `README.md`). Not published on crates.io;
consumers depend on git tags `jiff-N`.

## Minimal divergence from upstream

The fork is upstream's code edited in place: same folders, same crate names
and versions, no separate "our code" folder. Parts the owner does not need are
deleted (see "Removed on purpose"); everything that is kept stays as close to
upstream as possible. Upstream fixes are merged by hand, so every extra changed
line is a future conflict.

- Change only what the task needs. Do not rename, reorder, reformat or
  "improve" unrelated code.
- Keep upstream's `rustfmt.toml`. Format with
  `rustup run nightly-2025-06-12 cargo fmt --all` (the toolchain upstream's
  config and codegen expect); it must touch only the lines you changed.
- Do not introduce new lints for the whole code base. Your changes must not add
  warnings.
- Keep `LICENSE` and upstream copyright lines.
- All text in the repository is English.

## Forbidden

- `chrono`, `chrono-tz`, OpenSSL (`openssl*`, `native-tls`), `bincode` anywhere
  in the dependency tree.
- Exceptions in `deny.toml` (`ignore`, relaxed bans, new licenses) without the
  owner's consent.
- Silencing warnings (`#[allow]`, `#[expect]`, `_` prefixes for quiet).
- Mass reformatting.
- Stubs: `todo!()`, `unimplemented!()`, fake returns.

## Removed on purpose

Do not bring any of this back, including when merging upstream:

- the dialogues subsystem (`dispatching::dialogue`, storages, serializers,
  `HandlerExt::enter_dialogue`) and the `sqlx`/`deadpool-redis` dependencies;
- Cargo features `native-tls`, `nightly`, `bincode-serializer`,
  `cbor-serializer` and all `*-storage-*` features;
- dependencies `aquamarine` and `pretty_env_logger` (they pull unmaintained
  crates);
- all examples (`crates/*/examples/`) and `media/`;
- CI and upstream housekeeping: `.github/`, `triagebot.toml`,
  `.devcontainer/`, `.mailmap`, `.cargo/config.toml`, `Justfile`,
  `RELEASE_PROCEDURE.md`, `CODE_STYLE.md`, `MIGRATION_GUIDE.md`,
  `DPTREE_GUIDE.md`, `crates/teloxide/README.md`;
- crates.io and docs.rs metadata in the manifests, and the matching badges in
  the READMEs.

`CHANGELOG_FORK.md` has the full list.

## Checks

The repository has no CI: these checks run only locally. Run all of them
before reporting work as done (the `check` skill does this):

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

`macros,rustls,ctrlc_handler,webhooks-axum` without default features is the
reference feature set that must always build and pass. Both `cargo tree`
commands must print `warning: nothing to print.`

Codegen tests call `rustup run nightly-2025-06-12 rustfmt`; that toolchain must
be installed. Everything else builds on stable.

Known upstream warnings (not ours, leave them): `package.homepage` is redundant
(three manifests).

`schemars` is a dev-dependency of `teloxide-core` pinned to `=1.0.4`: with 1.1+
upstream's `codegen::schema_check::rust_types_check_tests` fail.

## Git

- Commit and push only when the owner asks.
- Conventional Commits, in English, without assistant signatures or
  `Co-Authored-By` lines.
- The fork's branch is `main`. `upstream/master` is the original repository:
  fetch from it, never push to it.
- No `--force`, no `--no-verify`.

## Where things are

- `MIGRATION.md` — public API changes relative to teloxide 0.17.0. Update it
  with every breaking change.
- `CHANGELOG_FORK.md` — the fork's changelog. Upstream changelogs are left
  untouched.
- `CONTRIBUTING.md` — upstream's guide, including how Bot API methods and types
  are added ("Making a TBA update", "Adding a new TBA method"). It still
  mentions things the fork deleted (`CODE_STYLE.md`, `Justfile`, DevPod, the
  `nightly` feature, `@teloxidebot`); ignore those parts. In the parts that
  still apply, read it with these corrections:
  - examples use `chrono` (`DateTime<Utc>`); the fork uses `jiff`;
  - `cargo test --features "full nightly"` and `just test` do not work here;
    use the commands from "Checks";
  - `MIGRATION_GUIDE.md` is `MIGRATION.md` here, and the fork's changes go to
    `CHANGELOG_FORK.md`, not to upstream changelogs;
  - the schema is `crates/teloxide-core/schema.ron`, not
    `crates/teloxide-core/src/schema.ron`;
  - "Step 9" of "Making a TBA update" is not needed: `teloxide` always depends
    on `teloxide-core` and `teloxide-macros` by path.
- `README.md` — the fork's notice (differences, base commit, how to depend on
  a tag) is at the very top; upstream's README follows.
