---
name: add-api
description: Add a Telegram Bot API method or type to the fork the way upstream adds them - the full list of places to touch, where to take descriptions from, and which tests to write.
---

# add-api

## Source of truth

Read the object and method descriptions at
<https://core.telegram.org/bots/api> and the version notes at
<https://core.telegram.org/bots/api-changelog>. Do not write fields from
memory. Upstream's own walkthrough is in `CONTRIBUTING.md` ("Making a TBA
update" and "Adding a new TBA method"); follow it where this file is silent.

Add things exactly like their neighbours: same derives, same attribute order,
same doc-comment style. Each breaking change goes to `MIGRATION.md`, each
addition to `CHANGELOG_FORK.md`.

## Adding a type

Example: `SuggestedPostParameters`
(`crates/teloxide-core/src/types/suggested_post_parameters.rs`).

1. New file `crates/teloxide-core/src/types/<snake_name>.rs`.
2. `mod` and `pub use` lines in `crates/teloxide-core/src/types.rs`
   (alphabetical).
3. Derives as in neighbours, including
   `#[cfg_attr(test, derive(schemars::JsonSchema))]`.
4. `#[serde_with::skip_serializing_none]` when the type has optional fields.
5. Dates are `jiff::Timestamp` with
   `#[serde(with = "crate::types::serde_date_from_unix_timestamp")]` (or
   `serde_opt_date_from_unix_timestamp` plus `#[serde(default)]`) and
   `#[cfg_attr(test, schemars(with = "i64"))]` / `"Option<i64>"`.
6. If the type is a new field of an existing type (`Message`, `Update`, ...),
   add it there too, plus getters/filters where neighbours have them
   (`MessageKind` getters in `types/message.rs`, `UpdateKind` and
   `AllowedUpdate` for new update kinds, `MessageFilterExt` /
   `UpdateFilterExt` in `crates/teloxide/src/dispatching/filter_ext.rs`).
7. The schema check compares Rust types with
   `crates/teloxide-core/custom_v2.json`
   (`src/codegen/schema_check/`). A type that the JSON does not know about
   needs the JSON updated or an entry in the check's exceptions, as upstream
   does it.

## Adding a method

Example: `approveSuggestedPost`. It is registered in these places:

1. `crates/teloxide-core/schema.ron` — the method description, in the same
   position as in the official docs. This is the source for code generation.
2. `crates/teloxide-core/src/codegen/patch.rs` — only if the schema cannot
   express something (for example a date parameter:
   `("approve_suggested_post", "send_date")`).
3. `crates/teloxide-core/src/payloads/approve_suggested_post.rs` — generated.
4. `crates/teloxide-core/src/payloads.rs` — `mod` and `pub use` (generated).
5. `crates/teloxide-core/src/payloads/setters.rs` — `...Setters as _`
   (generated).
6. `crates/teloxide-core/src/requests/requester.rs` — the associated type and
   method in the `Requester` trait, and the name in the `forward_all!` list
   (generated).
7. `crates/teloxide-core/src/local_macros.rs` — a
   `(@method approve_suggested_post ...)` arm in `requester_forward!`
   (generated).
8. `crates/teloxide-core/src/bot/api.rs` — the real implementation for `Bot`
   (`JsonRequest` or `MultipartRequest`). Written by hand.
9. `crates/teloxide-core/src/adaptors/erased.rs` — three places: the forward
   list, the `ErasableRequester` trait method, and its impl.
10. `crates/teloxide-core/src/adaptors/cache_me.rs`
11. `crates/teloxide-core/src/adaptors/trace.rs`
12. `crates/teloxide-core/src/adaptors/parse_mode.rs`
13. `crates/teloxide-core/src/adaptors/throttle/requester_impl.rs` — in the
    plain forward list, or in the throttled list if the method sends a message
    to a chat.

Generated files are produced by the codegen tests: edit `schema.ron`, then run
`cargo test -p teloxide-core --all-features codegen` and keep what they
write (commit only when the owner asks). They need `rustfmt` from `nightly-2025-06-12`.

To find every place for a comparable method:

```sh
grep -rn "approve_suggested_post\|ApproveSuggestedPost" crates --include='*.rs' --include='*.ron'
```

Methods that edit messages come in pairs (`edit_message_text` and
`edit_message_text_inline`) with a `sibling` field in `schema.ron`.

## Tests

- For every new type: a test that deserializes the JSON example of the object
  (taken from the docs or a real update) and compares it with the expected
  value, in a `#[cfg(test)] mod tests` at the bottom of the type's file.
- For new `Update` kinds: a full update JSON in `types/update.rs` tests.
- For changed serialization (renamed or replaced fields): a round-trip test.
- Then run the `check` skill.
