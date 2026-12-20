# Fork changelog

Changes made by `teloxide-jiff` on top of upstream teloxide. Upstream's own
history stays in [CHANGELOG.md](CHANGELOG.md) and the per-crate changelogs.
Releases are git tags of the form `jiff-N`.

## unreleased

### Changed

- `serde_with` is used without default features (only `macros`), so `chrono` is no longer in `Cargo.lock`; `prefix_giveaway_message_id` is written by hand instead of `serde_with::with_prefix!`

## jiff-1 - 2026-12-21

Based on upstream `85a3a62bcd5c893d20ded768f6a0e0205e16f6d9`.

### Changed

- Dates in the public API are `jiff::Timestamp` instead of `chrono::DateTime<Utc>` [**BC**]
- `Seconds::chrono_duration()` is replaced by `Seconds::signed_duration()`, which returns `jiff::SignedDuration` [**BC**]
- The default TLS feature is `rustls` [**BC**]
- `Cargo.lock` is refreshed; all crates are `publish = false`
- `repository` in the manifests points to the fork; dependency lines in the READMEs point to the fork
- `schemars` is a dev-dependency of `teloxide-core`, pinned to `=1.0.4`

### Fixed

- `UntilDate` rejects timestamps above `i64::MAX` instead of wrapping them into negative dates

### Removed

- `chrono` from the dependencies of all crates
- `aquamarine` dependency (pulled the unmaintained `proc-macro-error2`); the polling diagram in the docs is now a plain code block
- The dialogues subsystem: the `dispatching::dialogue` module (`Dialogue`, `Storage`, `InMemStorage`, `ErasedStorage`, `TraceStorage`, `RedisStorage`, `SqliteStorage`, `PostgresStorage`, `GetChatId`, `serializer::{Json, Cbor, Bincode}`), `HandlerExt::enter_dialogue`, and `Dialogue` in the prelude [**BC**]
- Cargo features `native-tls`, `nightly`, `redis-storage`, `sqlite-storage-nativetls`, `sqlite-storage-rustls`, `postgres-storage-nativetls`, `postgres-storage-rustls`, `bincode-serializer`, `cbor-serializer` [**BC**]
- Dependencies `sqlx`, `deadpool-redis`, `serde_cbor`, `bincode`
- All examples of `teloxide` and `teloxide-core`, and the storage tests
- crates.io and docs.rs metadata in the manifests and the matching README badges
- Dev-dependency `pretty_env_logger` (pulled the unmaintained `humantime`)
- Upstream's logo and links to upstream's support chat, issues and discussions from the READMEs and the generated docs; the README sections "Testing", "Community bots" and "Contributing"; the non-API parts of `CONTRIBUTING.md`
- Upstream housekeeping files: the `.github/` folder (workflows, issue and PR templates, `dependabot.yml`), `triagebot.toml`, `.devcontainer/`, `.mailmap`, `.cargo/config.toml`, `Justfile`, `RELEASE_PROCEDURE.md`, `CODE_STYLE.md`, `MIGRATION_GUIDE.md`, `DPTREE_GUIDE.md`, `crates/teloxide/README.md`, and `media/` (the multipart tests now read `Cargo.toml` instead of the images)

### Added

- Bot API 10.4, widgets:
  - `Widget`, `WidgetQuery`, `SharedWidgetQuery`, `WidgetQueryId`, `WidgetQueryType` with `WidgetQueryTypeData`, `WidgetQueryTypeSignData`, `WidgetQueryTypeSentTransaction`, and `WidgetQueryWallet`
  - methods `send_widget`, `send_shared_widget`, `answer_widget_query`, `edit_message_widget_data`, `edit_message_widget_data_inline`, `edit_shared_widget_data`
  - `MediaKind::Widget(MediaWidget)`, `ExternalReplyInfoKind::Widget`, the `Message::widget` getter and the `Message::filter_widget` filter [**BC**]
  - `UpdateKind::WidgetQuery`, `UpdateKind::SharedWidgetQuery`, the matching `AllowedUpdate` variants and the `Update::filter_widget_query` and `Update::filter_shared_widget_query` filters [**BC**]
- Bot API 10.1–10.5, Rich Messages, part 3 — sending:
  - `InputRichMessage` (from blocks, HTML or Markdown), `InputRichMessageMedia`, `InputRichMedia`, the `InputRichBlock` enum, the 24 `InputRichBlock*` structs and `InputRichBlockListItem`
  - `InputMediaVoiceNote`
  - `send_rich_message` (uploads files from nested blocks) and `send_rich_message_draft` methods
  - `edit_message_text` and `edit_message_text_inline` accept `TextOrRichMessage`: a text as before, or an `InputRichMessage` [**BC**]
- Bot API 10.1–10.5, Rich Messages, part 2 — received messages:
  - `RichMessage`, the `RichBlock` enum and the 24 `RichBlock*` structs, `RichBlockCaption`, `RichBlockListItem`, `RichBlockTableCell`, `RichBlockAlign`, `RichBlockVerticalAlign`, `RichBlockListItemLabelType`
  - `MediaKind::RichMessage(MediaRichMessage)`, the `Message::rich_message` getter and the `Message::filter_rich_message` filter [**BC**]
- Bot API 10.1–10.5, Rich Messages, part 1 — rich text:
  - `RichText` (plain text, a sequence or a formatted kind), `RichTextKind` and the 27 `RichText*` structs
  - `RichMessageButton`, `RichMessageButtonKind`, `RichMessageButtonStyle`
- Bot API 9.5–10.3, message drafts:
  - `send_message_draft` method with the `can_stop` and `keep_on_stop` parameters
  - `MessageGenerationStopped` struct, `UpdateKind::StoppedMessageGeneration`, `AllowedUpdate::StoppedMessageGeneration` and the `Update::filter_stopped_message_generation` filter [**BC**]
- Bot API 9.6, quizzes with multiple correct answers:
  - `Poll::correct_option_ids` replaces `Poll::correct_option_id` [**BC**]
  - the `correct_option_ids` parameter of `send_poll` replaces `correct_option_id` [**BC**]
- Bot API 10.3, reply markup:
  - `DisabledButton` struct, `InlineKeyboardButtonKind::Disabled` variant and `InlineKeyboardButton::disabled` constructor [**BC**]
  - `force_reply` field and setter in `InlineKeyboardMarkup` and `KeyboardMarkup` [**BC**]
- `deny.toml` for `cargo deny` (RustSec advisories, banned crates and dependency licenses)
