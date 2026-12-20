# Migrating from teloxide 0.17.0 to teloxide-jiff

This document lists every public API change between the released
`teloxide` 0.17.0 (`teloxide-core` 0.13.0, `teloxide-macros` 0.10.0) and this
fork. It has two parts:

1. [Changes made by the fork](#1-changes-made-by-the-fork)
2. [Changes that upstream `master` accumulated after 0.17.0](#2-changes-in-upstream-master-after-0170)

Upstream's own guide for older versions is
[MIGRATION_GUIDE.md](https://github.com/teloxide/teloxide/blob/master/MIGRATION_GUIDE.md)
in the upstream repository.

## 0. Depending on the fork

The fork is not on crates.io. Crate names and versions are the same as
upstream, so only the dependency line changes:

```diff
-teloxide = { version = "0.17", default-features = false, features = ["macros", "rustls", "ctrlc_handler", "webhooks-axum"] }
+teloxide = { git = "https://github.com/vectorlime/teloxide-jiff", tag = "jiff-1", default-features = false, features = ["macros", "rustls", "ctrlc_handler", "webhooks-axum"] }
```

Add `jiff` to your own `Cargo.toml` if your code names date types:

```toml
jiff = "1"
```

The fork enables only the `std` feature of `jiff`. Time zone support
(`jiff::ZonedDateTime`, the system time zone database) comes from `jiff`'s default
features, which your own `jiff = "1"` line turns on.

## 1. Changes made by the fork

### 1.1 Dates: `chrono::DateTime<Utc>` → `jiff::Timestamp`

Every date in the public API changed type. Parsing and serialization are
unchanged: the same JSON produces the same instant, and values serialize to the
same Unix-time integers.

Fields:

| Type | Field | New type |
|------|-------|----------|
| `Message` | `date` | `Timestamp` |
| `MessageCommon` | `edit_date` | `Option<Timestamp>` |
| `MessageOrigin::{User, HiddenUser, Chat, Channel}` | `date` | `Timestamp` |
| `BusinessConnection` | `date` | `Timestamp` |
| `ChatBoost` | `add_date`, `expiration_date` | `Timestamp` |
| `ChatBoostRemoved` | `remove_date` | `Timestamp` |
| `ChatFullInfo` | `emoji_status_expiration_date` | `Option<Timestamp>` |
| `ChatInviteLink` | `expire_date` | `Option<Timestamp>` |
| `ChatJoinRequest` | `date` | `Timestamp` |
| `ChatMemberUpdated` | `date` | `Timestamp` |
| `ChecklistTask` | `completion_date` | `Option<Timestamp>` |
| `Giveaway`, `GiveawayWinners` | `winners_selection_date` | `Timestamp` |
| `MessageReactionUpdated`, `MessageReactionCountUpdated` | `date` | `Timestamp` |
| `OwnedGiftRegular`, `OwnedGiftUnique` | `send_date` | `Timestamp` |
| `OwnedGiftUnique`, `UniqueGiftInfo` | `next_transfer_date` | `Option<Timestamp>` |
| `PassportFile` | `date` | `Timestamp` |
| `Poll` | `close_date` | `Option<Timestamp>` |
| `PreparedInlineMessage` | `expiration_date` | `Timestamp` |
| `RevenueWithdrawalStateSucceeded` | `date` | `Timestamp` |
| `StarTransaction` | `date` | `Timestamp` |
| `SuccessfulPayment` | `subscription_expiration_date` | `Option<Timestamp>` |
| `SuggestedPostApproved` | `send_date` | `Timestamp` |
| `SuggestedPostInfo`, `SuggestedPostParameters` | `send_date` | `Option<Timestamp>` |
| `VideoChatScheduled` | `start_date` | `Timestamp` |
| `WebhookInfo` | `last_error_date`, `last_synchronization_error_date` | `Option<Timestamp>` |
| `UntilDate` | variant `Date(..)` | `Date(Timestamp)` |

Methods:

| Method | New signature |
|--------|---------------|
| `Message::forward_date()` | `-> Option<Timestamp>` |
| `Message::edit_date()` | `-> Option<&Timestamp>` |
| `MessageOrigin::date()` | `-> Timestamp` |

Request setters (each takes `impl Into<Timestamp>`):

| Request | Setter |
|---------|--------|
| `ban_chat_member`, `kick_chat_member`, `restrict_chat_member` | `until_date` |
| `create_chat_invite_link`, `edit_chat_invite_link` | `expire_date` |
| `send_poll` | `close_date` |
| `set_user_emoji_status` | `emoji_status_expiration_date` |
| `approve_suggested_post` | `send_date` |

How to rewrite typical code:

| chrono | jiff |
|--------|------|
| `chrono::DateTime<chrono::Utc>` | `jiff::Timestamp` |
| `Utc::now()` | `Timestamp::now()` |
| `DateTime::from_timestamp(secs, 0)` (an `Option`) | `Timestamp::from_second(secs)` (a `Result`) |
| `dt.timestamp()` | `ts.as_second()` |
| `chrono::Duration::hours(1)` / `try_hours(1)` | `jiff::SignedDuration::from_hours(1)` |
| `chrono::Duration::minutes(5)` | `jiff::SignedDuration::from_mins(5)` |
| `chrono::Duration::seconds(30)` | `jiff::SignedDuration::from_secs(30)` |
| `dt + duration`, `dt - duration` | `ts + duration`, `ts - duration` (same operators) |
| `dt2 - dt1` (a `chrono::Duration`) | `ts2.duration_since(ts1)` (a `SignedDuration`) |
| `dt.format("%Y-%m-%d %H:%M")` | `ts.strftime("%Y-%m-%d %H:%M")` |
| `dt.with_timezone(&tz)` | `ts.in_tz("Europe/Berlin")?` (a `jiff::ZonedDateTime`) |

```diff
-use chrono::Duration;
+use jiff::SignedDuration;

 bot.restrict_chat_member(chat_id, user_id, ChatPermissions::empty())
-    .until_date(msg.date + Duration::hours(1))
+    .until_date(msg.date + SignedDuration::from_hours(1))
     .await?;
```

Behaviour differences to be aware of:

- **Supported range.** `jiff::Timestamp` covers years -9999 to 9999
  (`-377705023201..=253402207200` seconds). `chrono` accepted timestamps up to
  about the year 262142. A timestamp outside the `jiff` range is now a
  deserialization error; before it was an error only outside the `chrono` range.
  Telegram does not send such values.
- **Display and Debug output** differ: `2019-09-08T07:20:21Z` instead of
  `2019-09-08 07:20:21 UTC`. Do not parse log output.
- **Sub-second precision.** Telegram dates are whole seconds. If you build a
  `Timestamp` with a fractional part yourself, it is serialized with
  `as_second()`, which truncates toward zero; `chrono`'s `timestamp()` rounded
  toward negative infinity. The results differ only for dates before 1970 with
  a fractional part.
- `UntilDate` still maps `0` to `UntilDate::Forever`, and a `Message` with
  `date == 0` still deserializes as `MaybeInaccessibleMessage::Inaccessible`.
- An `until_date` above `i64::MAX` is now a deserialization error. Upstream
  wrapped such a value into a negative date.

### 1.2 `Seconds::chrono_duration()` → `Seconds::signed_duration()`

```diff
-let d: chrono::Duration = seconds.chrono_duration();
+let d: jiff::SignedDuration = seconds.signed_duration();
```

`Seconds::duration()` (returning `std::time::Duration`) is unchanged.

### 1.3 Removed Cargo features

| Removed feature | Crate | What to use instead |
|-----------------|-------|---------------------|
| `native-tls` | `teloxide`, `teloxide-core` | `rustls` (now the default) or `rustls-native-roots` |
| `nightly` | `teloxide`, `teloxide-core` | Nothing. The fork builds on stable; request futures are boxed, as they were without `nightly` |
| `redis-storage` | `teloxide` | Nothing, see [1.4](#14-dialogues-are-removed) |
| `sqlite-storage-nativetls`, `sqlite-storage-rustls` | `teloxide` | Nothing, see [1.4](#14-dialogues-are-removed) |
| `postgres-storage-nativetls`, `postgres-storage-rustls` | `teloxide` | Nothing, see [1.4](#14-dialogues-are-removed) |
| `bincode-serializer`, `cbor-serializer` | `teloxide` | Nothing, see [1.4](#14-dialogues-are-removed) |

Consequences:

- `default` is now `["rustls", "ctrlc_handler"]` instead of
  `["native-tls", "ctrlc_handler"]`. A dependency line with default features
  switches TLS backend without any edit.
- `full` no longer includes TLS-specific or removed features.
- `rustls` uses the `aws-lc-rs` crypto provider (the default of `reqwest`
  0.13). Building it needs a C compiler.

### 1.4 Dialogues are removed

The whole dialogues subsystem is gone:

- the `teloxide::dispatching::dialogue` module: `Dialogue`, `Storage`,
  `InMemStorage`, `ErasedStorage`, `TraceStorage`, `RedisStorage`,
  `SqliteStorage`, `PostgresStorage`, their error types, `GetChatId`,
  `dialogue::enter` and `serializer::{Json, Cbor, Bincode}`;
- `HandlerExt::enter_dialogue`;
- `Dialogue` from `teloxide::prelude`;
- the dependencies `sqlx` and `deadpool-redis`.

There is no replacement inside the fork. Keep conversation state in your own
storage and pass it to handlers with `DispatcherBuilder::dependencies`. Code
that does not mention `Dialogue`, `enter_dialogue` or a `*Storage` type is not
affected.

### 1.5 New Bot API (beyond upstream)

**Bot API 10.3: disabled buttons and `force_reply`.**

- `InlineKeyboardButtonKind` has a new variant `Disabled(DisabledButton)`. An
  exhaustive `match` on the enum needs a new arm. Create such a button with
  `InlineKeyboardButton::disabled("text")`.
- `InlineKeyboardMarkup` and `KeyboardMarkup` have a new field
  `force_reply: bool`. Code that builds them with a struct literal must add
  it; `InlineKeyboardMarkup::new`, `KeyboardMarkup::new`, `default()` and the
  builder methods are unaffected. Set it with `.force_reply()`.

```diff
-InlineKeyboardMarkup { inline_keyboard: rows }
+InlineKeyboardMarkup { inline_keyboard: rows, force_reply: false }
```

**Bot API 9.6: quizzes with multiple correct answers.**

- `Poll::correct_option_id: Option<u8>` is replaced by
  `Poll::correct_option_ids: Option<Vec<u8>>`.
- The `correct_option_id` setter of `send_poll` is replaced by
  `correct_option_ids`, which takes any iterator of `u8`. Telegram no longer
  accepts the old parameter name.
- `allows_multiple_answers(true)` may now be combined with a quiz.

```diff
 bot.send_poll(chat_id, question, options)
     .type_(PollType::Quiz)
-    .correct_option_id(1)
+    .correct_option_ids([1])
     .await?;

-let correct: Option<u8> = poll.correct_option_id;
+let correct: Option<u8> = poll.correct_option_ids.as_ref().and_then(|ids| ids.first().copied());
```

**Bot API 9.5–10.3: message drafts.**

- New method `send_message_draft(chat_id, draft_id)` with the setters
  `message_thread_id`, `text`, `parse_mode`, `entities`, `can_stop` and
  `keep_on_stop`. No action needed.
- `UpdateKind` has a new variant
  `StoppedMessageGeneration(MessageGenerationStopped)` and `AllowedUpdate` has
  a new variant `StoppedMessageGeneration`. Exhaustive `match`es on these
  enums need a new arm. In a dispatcher use
  `Update::filter_stopped_message_generation()`.
- A custom `Requester` implementation (your own bot adaptor) must implement
  `send_message_draft`.

**Bot API 10.1–10.5: Rich Messages (in progress).**

- New types, no action needed: `RichText`, `RichTextKind`, the 27 `RichText*`
  structs, `RichMessageButton`, `RichMessageButtonKind`,
  `RichMessageButtonStyle`, `RichMessage`, `RichBlock`, the 24 `RichBlock*`
  structs and their helper types.
- `MediaKind` has a new variant `RichMessage(MediaRichMessage)`. An exhaustive
  `match` on `MediaKind` needs a new arm. Read the content with
  `msg.rich_message()`; in a dispatcher use `Message::filter_rich_message()`.
  A rich message has no `text`, so `msg.text()` returns `None` for it.
- New methods `send_rich_message(chat_id, rich_message)` and
  `send_rich_message_draft(chat_id, draft_id, rich_message)`. Build the
  content with `InputRichMessage::blocks(..)`, `::html(..)` or
  `::markdown(..)`. No action needed, except that a custom `Requester`
  implementation (your own bot adaptor) must implement the two methods.
- `edit_message_text` and `edit_message_text_inline` take
  `impl Into<TextOrRichMessage>` instead of `impl Into<String>` as the new
  content. Everything that converts into a `String` still works unchanged, so
  calls with a text need no edits; pass an `InputRichMessage` to edit a message
  into a rich one:

  ```rust,ignore
  bot.edit_message_text(chat_id, message_id, "plain text").await?;
  bot.edit_message_text(chat_id, message_id, InputRichMessage::html("<p>rich</p>")).await?;
  ```

  What does change: the `text` field of the `EditMessageText` and
  `EditMessageTextInline` payloads is a `TextOrRichMessage` (was `String`),
  these two payloads no longer implement `PartialEq`, `Eq` and `Hash`, and a
  custom `Requester` implementation must use the new bound. New files cannot
  be uploaded through `edit_message_text`: use files that are already on
  Telegram servers (`InputFile::file_id`).

**Bot API 10.4: widgets.**

- New methods, no action needed: `send_widget(chat_id, html)`,
  `send_shared_widget(chat_id, widget_id)`,
  `answer_widget_query(widget_query_id)`,
  `edit_message_widget_data(chat_id, message_id)`,
  `edit_message_widget_data_inline(inline_message_id)` and
  `edit_shared_widget_data(widget_id, public_data)`. A custom `Requester`
  implementation must implement them.
- New enum variants; exhaustive `match`es need new arms:
  `UpdateKind::WidgetQuery`, `UpdateKind::SharedWidgetQuery`,
  `AllowedUpdate::WidgetQuery`, `AllowedUpdate::SharedWidgetQuery`,
  `MediaKind::Widget` and `ExternalReplyInfoKind::Widget`.
- In a dispatcher use `Update::filter_widget_query()`,
  `Update::filter_shared_widget_query()` and `Message::filter_widget()`; read a
  widget of a message with `msg.widget()`.
- `WidgetQueryTypeData` does not have the `wallet_card` field of the Bot API
  (the TON wallet card types are not in the fork); the field is ignored when
  an update is parsed.

### 1.6 Not published

All three crates have `publish = false`.

## 2. Changes in upstream `master` after 0.17.0

These are in the fork because it is based on upstream commit
`85a3a62bcd5c893d20ded768f6a0e0205e16f6d9`, 115 commits after `v0.17.0`.

### 2.1 Breaking

**`reqwest` 0.12 → 0.13.** `reqwest` is part of the public API
(`Bot::with_client`, `teloxide::net::default_reqwest_settings`,
`RequestError::Network`). If your crate depends on `reqwest` directly, bump it
to 0.13.

**Bot API 9.2: `ChatFullInfoPublicKind::Supergroup` is boxed.**

```diff
-ChatFullInfoPublicKind::Supergroup(supergroup)
+ChatFullInfoPublicKind::Supergroup(Box::new(supergroup))
```

Pattern matching on the variant keeps working through auto-deref; constructing
it needs the `Box`.

**Schema check fixes** (types corrected to match the Bot API):

| Item | Before | Now |
|------|--------|-----|
| `delete_chat_photo` return type | `String` | `True` |
| `upload_sticker_file` return type | `FileMeta` | `File` |
| `get_game_high_scores` return type | `True` | `Vec<GameHighScore>` |
| `create_invoice_link`: `photo_size`, `photo_width`, `photo_height` | `String` | `u32` |
| `ChatFullInfo::accent_color_id` | `Option<u8>` | `u8` |
| `PaidMediaPhoto::photo` | `PhotoSize` | `Vec<PhotoSize>` |
| `StickerKind::Regular::premium_animation`, `Sticker::premium_animation()` | `Option<FileMeta>` | `Option<File>` |
| `VideoChatParticipantsInvited::users` | `Option<Vec<User>>` | `Vec<User>` |

`BusinessMessagesDeleted::message_ids`, `EncryptedPassportElement` and
`EncryptedPassportElementKind` now deserialize correctly; their Rust types did
not change.

**New fields in existing structs (Bot API 9.2).** Code that builds these
structs with a struct literal must add the new fields:

- `Message`: `direct_messages_topic`, `is_paid_post`, `suggested_post_info`
- `MessageCommon`: `reply_to_checklist_task_id`
- `ReplyParameters`: `checklist_task_id`
- `Gift`, `UniqueGift`: `publisher_chat`
- `PublicChatSupergroup`, `ChatFullInfoPublicSupergroup`: `is_direct_messages`
- `ChatFullInfoPublicSupergroup`: `parent_chat`
- `Administrator`, `ChatAdministratorRights`: `can_manage_direct_messages`

**New enum variants.** Exhaustive `match`es need new arms:

- `ApiError`: `MessageToEditHasNoText`, `ParticipantIdInvalid`,
  `ChatAdminRequired`
- `MessageKind`: `SuggestedPostApproved`, `SuggestedPostApprovalFailed`,
  `SuggestedPostDeclined`, `SuggestedPostPaid`, `SuggestedPostRefunded`

**`BotCommands` derive: separators are no longer ignored.**

- `separator` can now be set on each command variant.
- `command_separator` on a command variant is a compile-time error (it used to
  be silently ignored).
- `separator` without `parse_with = "split"`, on the enum or on a variant, is a
  compile-time error.

**Dependency bumps visible in the API:** `derive_more` 2.0.1, `rand` 0.9.

### 2.2 Added (no action needed)

- Bot API 9.2: `approve_suggested_post` and `decline_suggested_post` methods;
  `DirectMessagesTopic`, `TopicId`, `SuggestedPostParameters` and the suggested
  post service message types; `direct_messages_topic_id` and
  `suggested_post_parameters` parameters on the `send_*`, `copy_message(s)` and
  `forward_message(s)` methods; `message_thread_id` on `send_paid_media`;
  `can_manage_direct_messages` on `promote_chat_member`.
- `MessageFilterExt`: `filter_suggested_post_approved`,
  `filter_suggested_post_approval_failed`, `filter_suggested_post_declined`,
  `filter_suggested_post_paid`, `filter_suggested_post_refunded`.
- `teloxide::net::download` can read files from a local Bot API server.

### 2.3 Fixed

- `markdown::user_mention_or_link` escapes `@` mentions.
- No unreachable-code warnings for infallible command arguments on Rust 1.100.
