> [!IMPORTANT]
> **This is `teloxide-jiff`, an unofficial fork of [teloxide](https://github.com/teloxide/teloxide).**
> It is not affiliated with or endorsed by the teloxide maintainers.
>
> What is different from upstream:
>
> - **`jiff` instead of `chrono`.** Every date in the public API is a `jiff::Timestamp`, and
>   `Seconds::signed_duration()` returns a `jiff::SignedDuration`. `chrono` is not in the
>   dependency tree.
> - **Removed:** the dialogues subsystem (`dispatching::dialogue`, all storages and serializers)
>   and the Cargo features `native-tls`, `nightly`, `redis-storage`, `sqlite-storage-*`,
>   `postgres-storage-*`, `bincode-serializer`, `cbor-serializer`. TLS is `rustls` only, and the
>   fork builds on stable Rust.
> - **Added Bot API** on top of upstream's 9.2: disabled inline buttons (`DisabledButton`) and
>   `force_reply` in `InlineKeyboardMarkup` and `KeyboardMarkup` (Bot API 10.3); quizzes with
>   several correct answers, `correct_option_ids` (Bot API 9.6); `sendMessageDraft` with
>   `can_stop`/`keep_on_stop` and the `MessageGenerationStopped` update (Bot API 9.5–10.3); the
>   Rich Messages: the `RichText*`, `RichBlock*` and `InputRichBlock*` types,
>   `Message::rich_message`, `sendRichMessage`, `sendRichMessageDraft` and editing a message
>   into a rich one with `editMessageText` (Bot API 10.1–10.5); HTML widgets: `Widget`,
>   `sendWidget`, `sendSharedWidget`, widget queries and their answers, editing widget data
>   (Bot API 10.4).
>
> Forked from upstream commit
> [`85a3a62bcd5c893d20ded768f6a0e0205e16f6d9`](https://github.com/teloxide/teloxide/commit/85a3a62bcd5c893d20ded768f6a0e0205e16f6d9)
> (`master`, 115 commits after `v0.17.0`). Crate names and versions are unchanged, so
> `use teloxide::...` keeps working.
>
> The fork is **not published on crates.io**. Depend on it by git tag:
>
> ```toml
> [dependencies]
> teloxide = { git = "https://github.com/vectorlime/teloxide-jiff", tag = "jiff-1", default-features = false, features = ["macros", "rustls", "ctrlc_handler"] }
> ```
>
> See [MIGRATION.md](MIGRATION.md) for every public API change relative to teloxide 0.17.0 and
> [CHANGELOG_FORK.md](CHANGELOG_FORK.md) for the fork's own history. The original README follows.

<div align="center">
  <img src="https://github.com/teloxide/teloxide/blob/master/media/teloxide-logo.png?raw=true" width="250"/>
  <h1><code>teloxide</code></h1>
  <a href="https://core.telegram.org/bots/api">
    <img src="https://img.shields.io/badge/API%20coverage-Up%20to%209.2%20(inclusively)-green.svg">
  </a>
  <a href="https://t.me/teloxide">
    <img src="https://img.shields.io/badge/support-t.me%2Fteloxide-blueviolet">
  </a>

  A full-featured framework that empowers you to easily build [Telegram bots](https://telegram.org/blog/bot-revolution) using [Rust](https://www.rust-lang.org/). It handles all the difficult stuff so you can focus only on your business logic.
</div>

## Highlights

 - **Declarative design.** `teloxide` is based upon [`dptree`], a functional [chain of responsibility] pattern that allows you to express pipelines of message processing in a highly declarative and extensible style.

[`dptree`]: https://github.com/teloxide/dptree
[chain of responsibility]: https://en.wikipedia.org/wiki/Chain-of-responsibility_pattern

 - **Feature-rich.** You can use both long polling and webhooks, configure an underlying HTTPS client, set a custom URL of a Telegram API server, do graceful shutdown, and much more.

 - **Strongly typed commands.** Define bot commands as an `enum` and `teloxide` will parse them automatically — just like JSON structures in [`serde-json`] and command-line arguments in [`structopt`].

[`structopt`]: https://github.com/TeXitoi/structopt
[`serde-json`]: https://github.com/serde-rs/json

## Setting up your environment

 1. [Download Rust](http://rustup.rs/).
 2. Create a new bot using [@Botfather](https://t.me/botfather) to get a token in the format `123456789:blablabla`.
 3. Initialise the `TELOXIDE_TOKEN` environmental variable to your token:
```bash
# Unix-like
$ export TELOXIDE_TOKEN=<Your token here>

# Windows command line
$ set TELOXIDE_TOKEN=<Your token here>

# Windows PowerShell
$ $env:TELOXIDE_TOKEN=<Your token here>
```

 4. Make sure that your Rust compiler is up to date (`teloxide` currently requires rustc at least version 1.85):
```bash
# If you're using stable
$ rustup update stable
$ rustup override set stable
```

 5. Run `cargo new my_bot`, enter the directory and put these lines into your `Cargo.toml`:
```toml
[dependencies]
teloxide = { version = "0.17.0", features = ["macros"] }
log = "0.4"
tokio = { version =  "1.39", features = ["rt-multi-thread", "macros"] }
```

_Note: if there is functionality in master that is not released yet, you can pull the Git repository as follows:_

```toml
teloxide = { git = "https://github.com/teloxide/teloxide.git", features = ["macros"] }
```

## API overview

### The dices bot

This bot replies with a dice to each received message:


```rust,no_run
use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    log::info!("Starting throw dice bot...");

    let bot = Bot::from_env();

    teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        bot.send_dice(msg.chat.id).await?;
        Ok(())
    })
    .await;
}
```

<div align="center">
    <img src="https://github.com/teloxide/teloxide/blob/master/media/throw-dice.gif?raw=true" width="420" />
</div>

### Commands

Commands are strongly typed and defined declaratively, similar to how we define CLI using [structopt] and JSON structures in [serde-json]. The following bot accepts these commands:

 - `/username <your username>`
 - `/usernameandage <your username> <your age>`
 - `/help`

[structopt]: https://docs.rs/structopt/0.3.9/structopt/
[serde-json]: https://github.com/serde-rs/json


```rust,no_run
use teloxide::{prelude::*, utils::command::BotCommands};

#[tokio::main]
async fn main() {
    log::info!("Starting command bot...");

    let bot = Bot::from_env();

    Command::repl(bot, answer).await;
}

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase", description = "These commands are supported:")]
enum Command {
    #[command(description = "display this text.")]
    Help,
    #[command(description = "handle a username.")]
    Username(String),
    #[command(description = "handle a username and an age.", parse_with = "split")]
    UsernameAndAge { username: String, age: u8 },
}

async fn answer(bot: Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Help => bot.send_message(msg.chat.id, Command::descriptions().to_string()).await?,
        Command::Username(username) => {
            bot.send_message(msg.chat.id, format!("Your username is @{username}.")).await?
        }
        Command::UsernameAndAge { username, age } => {
            bot.send_message(msg.chat.id, format!("Your username is @{username} and age is {age}."))
                .await?
        }
    };

    Ok(())
}
```

<div align="center">
    <img src="https://github.com/teloxide/teloxide/blob/master/media/command.gif?raw=true" width="420" />
</div>

## Testing

The community has made a crate called [`teloxide_tests`](https://github.com/LasterAlex/teloxide_tests) for testing `teloxide` bots.

[See some testing examples >>](https://github.com/LasterAlex/teloxide_tests/tree/master/examples)

## Tutorials

 - [_`dptree` starter guide with teloxide_](https://github.com/teloxide/teloxide/blob/master/DPTREE_GUIDE.md)
 - [_"Migrating my family finance bot from Python to Rust (teloxide) because I am tired of exceptions (part 1)"_](https://web.archive.org/web/20230130112018/https://trkohler.com/posts/i-migrated-my-family-finance-bot-from-python-to-rust-because-i-am-tired-of-exceptions/) by Troy Köhler.
 - [_"Migrating my family finance bot from Python to Rust (teloxide) [part 2]"_](https://web.archive.org/web/20240529200929/https://trkohler.com/posts/migrating-my-family-finance-bot-from-python-to-rust-teloxide-part-2/) by Troy Köhler.

## FAQ

**Q: Where I can ask questions?**

A:

 - [Issues] is a good place for well-formed questions about the library design, enhancements, and bug reports.
 - [GitHub Discussions] is a place where you can ask us for help in a less formal manner.
 - If you need quick help in real-time, you should ask a question in [our official Telegram group].

[Issues]: https://github.com/teloxide/teloxide/issues
[our official Telegram group]: https://t.me/teloxide
[GitHub Discussions]: https://github.com/teloxide/teloxide/discussions

**Q: Do you support the Telegram API for clients?**

A: No, only the bots API.

**Q: Can I use webhooks?**

A: You can! `teloxide` has a built-in support for webhooks in `dispatching::update_listeners::webhooks` module.

**Q: Where can I find a WebApp example?**

A: Check out [@TheAwiteb]'s [WebApp `teloxide` example].

[@TheAwiteb]: https://github.com/TheAwiteb
[WebApp `teloxide` example]: https://gist.github.com/TheAwiteb/8d809b34b619b01e64453bb31dbd8bf4

## Community bots

Feel free to propose your own bot to our collection!

 - [`raine/tgreddit`](https://github.com/raine/tgreddit) — A bot that sends the top posts of your favorite subreddits to Telegram.
 - [`magnickolas/remindee-bot`](https://github.com/magnickolas/remindee-bot) — Telegram bot for managing reminders.
 - [`WaffleLapkin/crate_upd_bot`](https://github.com/WaffleLapkin/crate_upd_bot) — A bot that notifies about crate updates.
 - [`mattrighetti/GroupActivityBot`](https://github.com/mattrighetti/group-activity-bot-rs) — Telegram bot that keeps track of user activity in groups.
 - [`alenpaul2001/AurSearchBot`](https://gitlab.com/alenpaul2001/aursearchbot) — Telegram bot for searching in Arch User Repository (AUR).
 - [`ArtHome12/vzmuinebot`](https://github.com/ArtHome12/vzmuinebot) — Telegram bot for food menu navigate.
 - [`studiedlist/EddieBot`](https://gitlab.com/studiedlist/eddie-bot) — Chatting bot with several entertainment features.
 - [`modos189/tg_blackbox_bot`](https://gitlab.com/modos189/tg_blackbox_bot) — Anonymous feedback for your Telegram project.
 - [`0xNima/spacecraft`](https://github.com/0xNima/spacecraft) — Yet another telegram bot to downloading Twitter spaces.
 - [`0xNima/Twideo`](https://github.com/0xNima/Twideo) — Simple Telegram Bot for downloading videos from Twitter via their links.
 - [`mattrighetti/libgen-bot-rs`](https://github.com/mattrighetti/libgen-bot-rs) — Telegram bot to interface with libgen.
 - [`zamazan4ik/npaperbot-telegram`](https://github.com/zamazan4ik/npaperbot-telegram) — Telegram bot for searching via C++ proposals.
 - [`studentenherz/dlebot`](https://github.com/studentenherz/dlebot) — A bot to query definitions of words from the Spanish Language Dictionary.
 - [`fr0staman/fr0staman_bot`](https://github.com/fr0staman/fr0staman_bot) — Feature rich Telegram game-like bot with pigs 🐽.
 - [`franciscofigueira/transferBot`](https://github.com/franciscofigueira/transferBot) — Telegram bot that notifies of crypto token transfers.

See [2500+ other public repositories using `teloxide` >>](https://github.com/teloxide/teloxide/network/dependents)

## Contributing

See [`CONRIBUTING.md`](CONTRIBUTING.md).
