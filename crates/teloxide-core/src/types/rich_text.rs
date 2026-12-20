use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::types::{
    CopyTextButton, CustomEmojiId, DisabledButton, LoginUrl, SwitchInlineQueryChosenChat, User,
    WebAppInfo,
};

/// This object represents a rich formatted text.
///
/// It can be a plain text, a sequence of rich texts or one of the formatted
/// kinds from [`RichTextKind`].
///
/// [The official docs](https://core.telegram.org/bots/api#richtext).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(untagged)]
pub enum RichText {
    /// A plain text.
    Plain(String),

    /// Several rich texts that follow each other.
    Sequence(Vec<RichText>),

    /// A formatted text.
    Formatted(Box<RichTextKind>),
}

impl From<String> for RichText {
    fn from(text: String) -> Self {
        Self::Plain(text)
    }
}

impl From<&str> for RichText {
    fn from(text: &str) -> Self {
        Self::Plain(text.to_owned())
    }
}

impl From<Vec<RichText>> for RichText {
    fn from(texts: Vec<RichText>) -> Self {
        Self::Sequence(texts)
    }
}

impl From<RichTextKind> for RichText {
    fn from(kind: RichTextKind) -> Self {
        Self::Formatted(Box::new(kind))
    }
}

/// A formatted [`RichText`].
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum RichTextKind {
    Bold(RichTextBold),
    Italic(RichTextItalic),
    Underline(RichTextUnderline),
    Strikethrough(RichTextStrikethrough),
    Spoiler(RichTextSpoiler),
    DateTime(RichTextDateTime),
    TextMention(RichTextTextMention),
    Subscript(RichTextSubscript),
    Superscript(RichTextSuperscript),
    Marked(RichTextMarked),
    Code(RichTextCode),
    CustomEmoji(RichTextCustomEmoji),
    MathematicalExpression(RichTextMathematicalExpression),
    Url(RichTextUrl),
    EmailAddress(RichTextEmailAddress),
    PhoneNumber(RichTextPhoneNumber),
    BankCardNumber(RichTextBankCardNumber),
    TonAddress(RichTextTonAddress),
    Mention(RichTextMention),
    Hashtag(RichTextHashtag),
    Cashtag(RichTextCashtag),
    BotCommand(RichTextBotCommand),
    Button(RichTextButton),
    Anchor(RichTextAnchor),
    AnchorLink(RichTextAnchorLink),
    Reference(RichTextReference),
    ReferenceLink(RichTextReferenceLink),
}

/// A bold text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbold).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextBold {
    /// The text
    pub text: RichText,
}

/// An italicized text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextitalic).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextItalic {
    /// The text
    pub text: RichText,
}

/// An underlined text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextunderline).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextUnderline {
    /// The text
    pub text: RichText,
}

/// A strikethrough text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextstrikethrough).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextStrikethrough {
    /// The text
    pub text: RichText,
}

/// A text covered by a spoiler.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextspoiler).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextSpoiler {
    /// The text
    pub text: RichText,
}

/// Formatted date and time.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextdatetime).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextDateTime {
    /// The text
    pub text: RichText,

    /// The Unix time associated with the entity
    #[serde(with = "crate::types::serde_date_from_unix_timestamp")]
    #[cfg_attr(test, schemars(with = "i64"))]
    pub unix_time: Timestamp,

    /// The string that defines the formatting of the date and time. See
    /// date-time entity formatting for more details.
    pub date_time_format: String,
}

/// A mention of a Telegram user by their identifier.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexttextmention).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextTextMention {
    /// The text
    pub text: RichText,

    /// The mentioned user
    pub user: User,
}

/// A subscript text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextsubscript).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextSubscript {
    /// The text
    pub text: RichText,
}

/// A superscript text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextsuperscript).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextSuperscript {
    /// The text
    pub text: RichText,
}

/// A marked text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextmarked).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextMarked {
    /// The text
    pub text: RichText,
}

/// A monowidth text.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextcode).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextCode {
    /// The text
    pub text: RichText,
}

/// A custom emoji.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextcustomemoji).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextCustomEmoji {
    /// Unique identifier of the custom emoji. Use getCustomEmojiStickers to get
    /// full information about the sticker.
    pub custom_emoji_id: CustomEmojiId,

    /// Alternative emoji for the custom emoji
    pub alternative_text: String,
}

/// A mathematical expression.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextmathematicalexpression).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextMathematicalExpression {
    /// The expression in LaTeX format
    pub expression: String,
}

/// A text with a link.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexturl).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextUrl {
    /// The text
    pub text: RichText,

    /// URL of the link
    pub url: reqwest::Url,
}

/// A text with an email address.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextemailaddress).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextEmailAddress {
    /// The text
    pub text: RichText,

    /// The email address
    pub email_address: String,
}

/// A text with a phone number.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextphonenumber).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextPhoneNumber {
    /// The text
    pub text: RichText,

    /// The phone number
    pub phone_number: String,
}

/// A text with a bank card number.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbankcardnumber).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextBankCardNumber {
    /// The text
    pub text: RichText,

    /// The bank card number
    pub bank_card_number: String,
}

/// An address in the TON blockchain.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexttonaddress).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextTonAddress {
    /// Text of the address
    pub text: RichText,

    /// The address
    pub address: String,
}

/// A mention by a username.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextmention).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextMention {
    /// The text
    pub text: RichText,

    /// The username
    pub username: String,
}

/// A hashtag.
///
/// [The official docs](https://core.telegram.org/bots/api#richtexthashtag).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextHashtag {
    /// The text
    pub text: RichText,

    /// The hashtag
    pub hashtag: String,
}

/// A cashtag.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextcashtag).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextCashtag {
    /// The text
    pub text: RichText,

    /// The cashtag
    pub cashtag: String,
}

/// A bot command.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbotcommand).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextBotCommand {
    /// The text
    pub text: RichText,

    /// The bot command
    pub bot_command: String,
}

/// A button.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextbutton).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextButton {
    /// The button
    pub button: RichMessageButton,
}

/// An anchor.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextanchor).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextAnchor {
    /// The name of the anchor
    pub name: String,
}

/// A link to an anchor.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextanchorlink).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextAnchorLink {
    /// The link text
    pub text: RichText,

    /// The name of the anchor. If the name is empty, then the link brings the
    /// user back to the top of the message.
    pub anchor_name: String,
}

/// A reference.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextreference).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextReference {
    /// Text of the reference
    pub text: RichText,

    /// The name of the reference
    pub name: String,
}

/// A link to a reference.
///
/// [The official docs](https://core.telegram.org/bots/api#richtextreferencelink).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichTextReferenceLink {
    /// The link text
    pub text: RichText,

    /// The name of the reference
    pub reference_name: String,
}

/// This object represents a button in a [`RichMessage`].
///
/// [The official docs](https://core.telegram.org/bots/api#richmessagebutton).
///
/// [`RichMessage`]: https://core.telegram.org/bots/api#richmessage
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichMessageButton {
    /// Text of the button. May contain only plain text,
    /// [`RichTextCustomEmoji`] and [`RichTextDateTime`] entities.
    pub text: RichText,

    /// Style of the button. Apps may use theme-specific colors for the button
    /// background and text based on the style.
    pub style: Option<RichMessageButtonStyle>,

    #[serde(flatten)]
    pub kind: RichMessageButtonKind,
}

impl RichMessageButton {
    /// Creates a new `RichMessageButton`.
    pub fn new<T>(text: T, kind: RichMessageButtonKind) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into(), style: None, kind }
    }

    /// Sets [`style`].
    ///
    /// [`style`]: RichMessageButton::style
    #[must_use]
    pub fn style(mut self, style: RichMessageButtonStyle) -> Self {
        self.style = Some(style);
        self
    }
}

/// Style of a [`RichMessageButton`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichMessageButtonStyle {
    Danger,
    Success,
    Primary,
    /// The button is shown as a regular link without borders. Allowed only
    /// for callback buttons.
    Link,
}

/// Type of a [`RichMessageButton`].
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichMessageButtonKind {
    /// HTTP or `tg://` URL to be opened when the button is pressed. Links
    /// `tg://user?id=<user_id>` can be used to mention a user by their
    /// identifier without using a username, if this is allowed by their
    /// privacy settings.
    Url(reqwest::Url),

    /// Data to be sent in a callback query to the bot when the button is
    /// pressed, 1-64 bytes
    CallbackData(String),

    /// Description of the Web App that will be launched when the user presses
    /// the button. Available only in private chats between a user and the
    /// bot. Not supported for messages sent on behalf of a business account.
    WebApp(WebAppInfo),

    /// An HTTPS URL used to automatically authorize the user. Not supported
    /// for ephemeral messages.
    LoginUrl(LoginUrl),

    /// If set, pressing the button will prompt the user to select one of their
    /// chats, open that chat and insert the bot's username and the specified
    /// inline query in the input field. May be empty, in which case just the
    /// bot's username will be inserted.
    SwitchInlineQuery(String),

    /// If set, pressing the button will insert the bot's username and the
    /// specified inline query in the current chat's input field. May be
    /// empty, in which case only the bot's username will be inserted.
    SwitchInlineQueryCurrentChat(String),

    /// If set, pressing the button will prompt the user to select one of their
    /// chats of the specified type, open that chat and insert the bot's
    /// username and the specified inline query in the input field.
    SwitchInlineQueryChosenChat(SwitchInlineQueryChosenChat),

    /// A button that copies the specified text to the clipboard
    CopyText(CopyTextButton),

    /// If set, then the button is disabled and does nothing
    Disabled(DisabledButton),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses `json` as a [`RichText`] and checks that serializing it back
    /// gives the same JSON, i.e. that no field was lost.
    fn roundtrip(json: &str) -> RichText {
        let text: RichText = serde_json::from_str(json).unwrap();
        let expected: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(&text).unwrap(), expected);
        text
    }

    fn kind(text: RichText) -> RichTextKind {
        match text {
            RichText::Formatted(kind) => *kind,
            other => panic!("Expected `RichText::Formatted`, got {other:?}"),
        }
    }

    #[test]
    fn plain() {
        assert_eq!(roundtrip(r#""Hello""#), RichText::Plain("Hello".to_owned()));
        assert_eq!(RichText::from("Hello"), RichText::Plain("Hello".to_owned()));
    }

    #[test]
    fn sequence() {
        let text = roundtrip(r#"["a", {"type": "bold", "text": "b"}, ["c", "d"]]"#);
        let RichText::Sequence(items) = text else { panic!("Expected `RichText::Sequence`") };

        assert_eq!(items.len(), 3);
        assert_eq!(items[0], RichText::from("a"));
        assert_eq!(items[1], RichText::from(RichTextKind::Bold(RichTextBold { text: "b".into() })));
        assert_eq!(items[2], RichText::from(vec!["c".into(), "d".into()]));
    }

    #[test]
    fn nested() {
        let json = r#"{"type": "bold", "text": {"type": "italic", "text": ["x", {"type": "code", "text": "y"}]}}"#;
        let RichTextKind::Bold(bold) = kind(roundtrip(json)) else { panic!("Expected `Bold`") };
        let RichTextKind::Italic(italic) = kind(bold.text) else { panic!("Expected `Italic`") };

        assert!(matches!(italic.text, RichText::Sequence(items) if items.len() == 2));
    }

    #[test]
    fn unknown_type_is_an_error() {
        serde_json::from_str::<RichText>(r#"{"type": "blink", "text": "x"}"#).unwrap_err();
        serde_json::from_str::<RichText>("42").unwrap_err();
    }

    #[test]
    fn bold() {
        let json = r#"{"type": "bold", "text": "x"}"#;
        let RichTextKind::Bold(value) = kind(roundtrip(json)) else { panic!("Expected `Bold`") };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn italic() {
        let json = r#"{"type": "italic", "text": "x"}"#;
        let RichTextKind::Italic(value) = kind(roundtrip(json)) else {
            panic!("Expected `Italic`")
        };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn underline() {
        let json = r#"{"type": "underline", "text": "x"}"#;
        let RichTextKind::Underline(value) = kind(roundtrip(json)) else {
            panic!("Expected `Underline`")
        };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn strikethrough() {
        let json = r#"{"type": "strikethrough", "text": "x"}"#;
        let RichTextKind::Strikethrough(value) = kind(roundtrip(json)) else {
            panic!("Expected `Strikethrough`")
        };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn spoiler() {
        let json = r#"{"type": "spoiler", "text": "x"}"#;
        let RichTextKind::Spoiler(value) = kind(roundtrip(json)) else {
            panic!("Expected `Spoiler`")
        };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn date_time() {
        let json = r#"{"type": "date_time", "text": "tomorrow", "unix_time": 1767225600, "date_time_format": "wDT"}"#;
        let RichTextKind::DateTime(value) = kind(roundtrip(json)) else {
            panic!("Expected `DateTime`")
        };

        assert_eq!(value.unix_time, Timestamp::from_second(1767225600).unwrap());
        assert_eq!(value.date_time_format, "wDT");
    }

    #[test]
    fn text_mention() {
        let json = r#"{"type": "text_mention", "text": "Laster", "user": {"id": 109998024, "is_bot": false, "first_name": "Laster"}}"#;
        let RichTextKind::TextMention(value) = kind(roundtrip(json)) else {
            panic!("Expected `TextMention`")
        };

        assert_eq!(value.user.first_name, "Laster");
    }

    #[test]
    fn subscript() {
        let json = r#"{"type": "subscript", "text": "2"}"#;
        let RichTextKind::Subscript(value) = kind(roundtrip(json)) else {
            panic!("Expected `Subscript`")
        };

        assert_eq!(value.text, RichText::from("2"));
    }

    #[test]
    fn superscript() {
        let json = r#"{"type": "superscript", "text": "2"}"#;
        let RichTextKind::Superscript(value) = kind(roundtrip(json)) else {
            panic!("Expected `Superscript`")
        };

        assert_eq!(value.text, RichText::from("2"));
    }

    #[test]
    fn marked() {
        let json = r#"{"type": "marked", "text": "x"}"#;
        let RichTextKind::Marked(value) = kind(roundtrip(json)) else {
            panic!("Expected `Marked`")
        };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn code() {
        let json = r#"{"type": "code", "text": "x"}"#;
        let RichTextKind::Code(value) = kind(roundtrip(json)) else { panic!("Expected `Code`") };

        assert_eq!(value.text, RichText::from("x"));
    }

    #[test]
    fn custom_emoji() {
        let json = r#"{"type": "custom_emoji", "custom_emoji_id": "5368324170671202286", "alternative_text": "👍"}"#;
        let RichTextKind::CustomEmoji(value) = kind(roundtrip(json)) else {
            panic!("Expected `CustomEmoji`")
        };

        assert_eq!(value.custom_emoji_id, CustomEmojiId("5368324170671202286".to_owned()));
    }

    #[test]
    fn mathematical_expression() {
        let json = r#"{"type": "mathematical_expression", "expression": "E = mc^2"}"#;
        let RichTextKind::MathematicalExpression(value) = kind(roundtrip(json)) else {
            panic!("Expected `MathematicalExpression`")
        };

        assert_eq!(value.expression, "E = mc^2");
    }

    #[test]
    fn url() {
        let json = r#"{"type": "url", "text": "site", "url": "https://example.com/"}"#;
        let RichTextKind::Url(value) = kind(roundtrip(json)) else { panic!("Expected `Url`") };

        assert_eq!(value.url.as_str(), "https://example.com/");
    }

    #[test]
    fn email_address() {
        let json = r#"{"type": "email_address", "text": "mail", "email_address": "a@example.com"}"#;
        let RichTextKind::EmailAddress(value) = kind(roundtrip(json)) else {
            panic!("Expected `EmailAddress`")
        };

        assert_eq!(value.text, RichText::from("mail"));
        assert_eq!(value.email_address, "a@example.com");
    }

    #[test]
    fn phone_number() {
        let json = r#"{"type": "phone_number", "text": "call", "phone_number": "+15550100"}"#;
        let RichTextKind::PhoneNumber(value) = kind(roundtrip(json)) else {
            panic!("Expected `PhoneNumber`")
        };

        assert_eq!(value.text, RichText::from("call"));
        assert_eq!(value.phone_number, "+15550100");
    }

    #[test]
    fn bank_card_number() {
        let json = r#"{"type": "bank_card_number", "text": "card", "bank_card_number": "4242424242424242"}"#;
        let RichTextKind::BankCardNumber(value) = kind(roundtrip(json)) else {
            panic!("Expected `BankCardNumber`")
        };

        assert_eq!(value.text, RichText::from("card"));
        assert_eq!(value.bank_card_number, "4242424242424242");
    }

    #[test]
    fn ton_address() {
        let json = r#"{"type": "ton_address", "text": "wallet", "address": "UQBvW8Z5huBkMJYdnfAEM5JqTNkuWX3diqYENkWsIL0XggGG"}"#;
        let RichTextKind::TonAddress(value) = kind(roundtrip(json)) else {
            panic!("Expected `TonAddress`")
        };

        assert_eq!(value.text, RichText::from("wallet"));
        assert_eq!(value.address, "UQBvW8Z5huBkMJYdnfAEM5JqTNkuWX3diqYENkWsIL0XggGG");
    }

    #[test]
    fn mention() {
        let json = r#"{"type": "mention", "text": "@teloxide", "username": "teloxide"}"#;
        let RichTextKind::Mention(value) = kind(roundtrip(json)) else {
            panic!("Expected `Mention`")
        };

        assert_eq!(value.text, RichText::from("@teloxide"));
        assert_eq!(value.username, "teloxide");
    }

    #[test]
    fn hashtag() {
        let json = r#"{"type": "hashtag", "text": "rust", "hashtag": "rust"}"#;
        let RichTextKind::Hashtag(value) = kind(roundtrip(json)) else {
            panic!("Expected `Hashtag`")
        };

        assert_eq!(value.text, RichText::from("rust"));
        assert_eq!(value.hashtag, "rust");
    }

    #[test]
    fn cashtag() {
        let json = r#"{"type": "cashtag", "text": "$TON", "cashtag": "TON"}"#;
        let RichTextKind::Cashtag(value) = kind(roundtrip(json)) else {
            panic!("Expected `Cashtag`")
        };

        assert_eq!(value.text, RichText::from("$TON"));
        assert_eq!(value.cashtag, "TON");
    }

    #[test]
    fn bot_command() {
        let json = r#"{"type": "bot_command", "text": "/start", "bot_command": "/start"}"#;
        let RichTextKind::BotCommand(value) = kind(roundtrip(json)) else {
            panic!("Expected `BotCommand`")
        };

        assert_eq!(value.text, RichText::from("/start"));
        assert_eq!(value.bot_command, "/start");
    }

    #[test]
    fn button() {
        let json = r#"{"type": "button", "button": {"text": "Open", "style": "primary", "callback_data": "open"}}"#;
        let RichTextKind::Button(value) = kind(roundtrip(json)) else {
            panic!("Expected `Button`")
        };

        assert_eq!(value.button.style, Some(RichMessageButtonStyle::Primary));
        assert_eq!(value.button.kind, RichMessageButtonKind::CallbackData("open".to_owned()));
    }

    #[test]
    fn anchor() {
        let json = r#"{"type": "anchor", "name": "top"}"#;
        let RichTextKind::Anchor(value) = kind(roundtrip(json)) else {
            panic!("Expected `Anchor`")
        };

        assert_eq!(value.name, "top");
    }

    #[test]
    fn anchor_link() {
        let json = r#"{"type": "anchor_link", "text": "up", "anchor_name": ""}"#;
        let RichTextKind::AnchorLink(value) = kind(roundtrip(json)) else {
            panic!("Expected `AnchorLink`")
        };

        assert_eq!(value.anchor_name, "");
    }

    #[test]
    fn reference() {
        let json = r#"{"type": "reference", "text": "[1]", "name": "ref1"}"#;
        let RichTextKind::Reference(value) = kind(roundtrip(json)) else {
            panic!("Expected `Reference`")
        };

        assert_eq!(value.text, RichText::from("[1]"));
        assert_eq!(value.name, "ref1");
    }

    #[test]
    fn reference_link() {
        let json = r#"{"type": "reference_link", "text": "see", "reference_name": "ref1"}"#;
        let RichTextKind::ReferenceLink(value) = kind(roundtrip(json)) else {
            panic!("Expected `ReferenceLink`")
        };

        assert_eq!(value.text, RichText::from("see"));
        assert_eq!(value.reference_name, "ref1");
    }

    #[test]
    fn rich_message_button_kinds() {
        for (json, expected) in [
            (
                r#"{"text": "a", "url": "https://example.com/"}"#,
                RichMessageButtonKind::Url("https://example.com/".parse().unwrap()),
            ),
            (
                r#"{"text": "a", "callback_data": "data"}"#,
                RichMessageButtonKind::CallbackData("data".to_owned()),
            ),
            (
                r#"{"text": "a", "web_app": {"url": "https://example.com/"}}"#,
                RichMessageButtonKind::WebApp(WebAppInfo {
                    url: "https://example.com/".parse().unwrap(),
                }),
            ),
            (
                r#"{"text": "a", "switch_inline_query": ""}"#,
                RichMessageButtonKind::SwitchInlineQuery(String::new()),
            ),
            (
                r#"{"text": "a", "switch_inline_query_current_chat": "q"}"#,
                RichMessageButtonKind::SwitchInlineQueryCurrentChat("q".to_owned()),
            ),
            (
                r#"{"text": "a", "copy_text": {"text": "copied"}}"#,
                RichMessageButtonKind::CopyText(CopyTextButton { text: "copied".to_owned() }),
            ),
            (
                r#"{"text": "a", "disabled": {}}"#,
                RichMessageButtonKind::Disabled(DisabledButton {}),
            ),
        ] {
            let button: RichMessageButton = serde_json::from_str(json).unwrap();
            assert_eq!(button, RichMessageButton::new("a", expected));

            let value: serde_json::Value = serde_json::from_str(json).unwrap();
            assert_eq!(serde_json::to_value(&button).unwrap(), value);
        }
    }

    #[test]
    fn rich_message_button_style() {
        let json = r#"{"text": ["Pay ", {"type": "custom_emoji", "custom_emoji_id": "1", "alternative_text": "⭐"}], "style": "link", "callback_data": "pay"}"#;
        let button: RichMessageButton = serde_json::from_str(json).unwrap();

        assert_eq!(button.style, Some(RichMessageButtonStyle::Link));
        assert!(matches!(&button.text, RichText::Sequence(items) if items.len() == 2));
        assert_eq!(
            serde_json::to_value(&button).unwrap(),
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        );
    }
}
