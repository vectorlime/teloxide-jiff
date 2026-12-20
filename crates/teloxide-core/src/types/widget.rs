use derive_more::derive::From;
use serde::{Deserialize, Serialize};

use crate::types::{Chat, ChatType, MessageId, User};

/// This object describes an HTML widget.
///
/// [The official docs](https://core.telegram.org/bots/api#widget).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct Widget {
    /// Unique identifier of the shared widget, which can be used to send the
    /// widget again using the method [`SendSharedWidget`]; omitted if the
    /// widget isn't shared
    ///
    /// [`SendSharedWidget`]: crate::payloads::SendSharedWidget
    pub id: Option<String>,

    /// Width of the widget in logical pixels; omitted if the widget must
    /// occupy the whole width of the message bubble
    pub width: Option<u32>,

    /// Height of the widget in logical pixels; omitted if the height of the
    /// widget isn't fixed
    pub height: Option<u32>,

    /// HTML code of the widget
    pub html: String,

    /// Public data of the widget, which is available wherever the widget is
    /// shown. All messages with a shared widget have the same public data.
    pub public_data: Option<String>,

    /// Data of the widget, which is specific to the message
    pub chat_data: Option<String>,
}

/// Unique identifier of a query from a widget.
#[derive(
    Default,
    Clone,
    Debug,
    derive_more::Display,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    From
)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(transparent)]
#[from(&'static str, String)]
pub struct WidgetQueryId(pub String);

/// This object represents an incoming query from a widget in a message sent by
/// the bot or via the bot. Use [`AnswerWidgetQuery`] to answer the query. Each
/// user can send at most 5 queries per 5 seconds to the bot from all its
/// widgets.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquery).
///
/// [`AnswerWidgetQuery`]: crate::payloads::AnswerWidgetQuery
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQuery {
    /// Unique identifier for this query
    pub id: WidgetQueryId,

    /// Sender
    pub from: User,

    /// Chat with the message containing the widget; omitted if the widget is
    /// in an inline message
    pub chat: Option<Chat>,

    /// Identifier of the message containing the widget; omitted if the widget
    /// is in an inline message
    #[serde(default, with = "crate::types::option_msg_id_as_int")]
    #[cfg_attr(test, schemars(with = "Option<i32>"))]
    pub message_id: Option<MessageId>,

    /// Identifier of the inline message containing the widget
    pub inline_message_id: Option<String>,

    /// Global identifier, uniquely corresponding to the chat to which the
    /// message with the widget was sent
    pub chat_instance: String,

    /// For widgets in inline messages, type of the chat to which the message
    /// was sent
    pub chat_type: Option<ChatType>,

    /// Type of the query
    #[serde(rename = "type")]
    pub kind: WidgetQueryType,

    /// Data of the query, 1-64 bytes
    pub data: String,

    /// Unique identifier of the shared widget, which sent the query; omitted
    /// if the widget isn't shared
    pub widget_id: Option<String>,
}

/// This object represents an incoming query from a forwarded message with a
/// shared widget created by the bot. Use [`AnswerWidgetQuery`] to answer the
/// query. Each user can send at most 5 queries per 5 seconds to the bot from
/// all its widgets.
///
/// [The official docs](https://core.telegram.org/bots/api#sharedwidgetquery).
///
/// [`AnswerWidgetQuery`]: crate::payloads::AnswerWidgetQuery
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct SharedWidgetQuery {
    /// Unique identifier for this query
    pub id: WidgetQueryId,

    /// Sender
    pub from: User,

    /// Type of the query
    #[serde(rename = "type")]
    pub kind: WidgetQueryType,

    /// Data of the query, 1-64 bytes
    pub data: String,

    /// Unique identifier of the shared widget, which sent the query
    pub widget_id: String,
}

/// This object describes the type of a query from a widget.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytype).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum WidgetQueryType {
    Data(WidgetQueryTypeData),
    SignData(WidgetQueryTypeSignData),
    SentTransaction(WidgetQueryTypeSentTransaction),
}

/// The query contains data for the bot.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytypedata).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeData {}

/// The query contains data signed by a TON wallet of the user who sent the
/// query. The data is signed for the domain `bot<bot_id>`, where `<bot_id>` is
/// the identifier of the bot.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytypesigndata).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeSignData {
    /// The wallet that signed the data
    pub wallet: WidgetQueryWallet,

    /// JSON-serialized signed data
    pub sign_data: String,
}

/// The query notifies the bot about a transaction sent from a TON wallet of
/// the user who sent the query.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerytypesenttransaction).
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryTypeSentTransaction {
    /// The wallet from which the transaction was sent
    pub wallet: WidgetQueryWallet,

    /// Value of `msg_hash` of the transaction
    pub msg_hash: String,
}

/// This object describes a TON wallet of the user, which is used in a query
/// from a widget.
///
/// [The official docs](https://core.telegram.org/bots/api#widgetquerywallet).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct WidgetQueryWallet {
    /// Address of the wallet
    pub address: String,

    /// Balance of the wallet, in the smallest units of the cryptocurrency, as
    /// a decimal number
    pub amount: String,

    /// Hex-encoded public key of the wallet; omitted if unknown
    pub public_key: Option<String>,

    /// Base64-encoded serialized StateInit of the wallet contract; omitted if
    /// and only if `public_key` is omitted
    pub state_init: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ChatId, Message, Update, UpdateKind, UserId};

    /// Parses `json` as `T` and checks that serializing it back gives the
    /// same JSON, i.e. that no field was lost.
    fn roundtrip<T>(json: &str) -> T
    where
        T: serde::de::DeserializeOwned + Serialize,
    {
        let value: T = serde_json::from_str(json).unwrap();
        let expected: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(&value).unwrap(), expected);
        value
    }

    #[test]
    fn widget() {
        let widget: Widget = roundtrip(
            r#"{"id": "w1", "width": 320, "height": 200, "html": "<b>Hi</b>", "public_data": "p", "chat_data": "c"}"#,
        );

        assert_eq!(widget.id.as_deref(), Some("w1"));
        assert_eq!((widget.width, widget.height), (Some(320), Some(200)));
        assert_eq!(widget.html, "<b>Hi</b>");
    }

    #[test]
    fn widget_minimal() {
        let widget: Widget = roundtrip(r#"{"html": "<p></p>"}"#);

        assert_eq!(widget.id, None);
        assert_eq!(widget.public_data, None);
    }

    #[test]
    fn widget_query_wallet() {
        let wallet: WidgetQueryWallet = roundtrip(
            r#"{"address": "UQBv", "amount": "1500000000", "public_key": "ab12", "state_init": "te6c"}"#,
        );
        assert_eq!(wallet.amount, "1500000000");

        let wallet: WidgetQueryWallet = roundtrip(r#"{"address": "UQBv", "amount": "0"}"#);
        assert_eq!(wallet.public_key, None);
    }

    #[test]
    fn widget_query_type_data() {
        let kind: WidgetQueryType = roundtrip(r#"{"type": "data"}"#);
        assert_eq!(kind, WidgetQueryType::Data(WidgetQueryTypeData {}));
    }

    #[test]
    fn widget_query_type_sign_data() {
        let kind: WidgetQueryType = roundtrip(
            r#"{"type": "sign_data", "wallet": {"address": "UQBv", "amount": "1"}, "sign_data": "{\"x\":1}"}"#,
        );
        let WidgetQueryType::SignData(sign) = kind else { panic!("Expected `SignData`") };

        assert_eq!(sign.wallet.address, "UQBv");
        assert_eq!(sign.sign_data, r#"{"x":1}"#);
    }

    #[test]
    fn widget_query_type_sent_transaction() {
        let kind: WidgetQueryType = roundtrip(
            r#"{"type": "sent_transaction", "wallet": {"address": "UQBv", "amount": "1"}, "msg_hash": "abc"}"#,
        );
        let WidgetQueryType::SentTransaction(sent) = kind else {
            panic!("Expected `SentTransaction`")
        };

        assert_eq!(sent.msg_hash, "abc");
    }

    #[test]
    fn widget_query_in_a_chat() {
        let query: WidgetQuery = roundtrip(
            r#"{
                "id": "q1",
                "from": {"id": 109998024, "is_bot": false, "first_name": "Laster"},
                "chat": {"id": 109998024, "first_name": "Laster", "last_name": "Alex", "username": "laster_alex", "type": "private"},
                "message_id": 42,
                "chat_instance": "-123",
                "type": {"type": "data"},
                "data": "vote:1",
                "widget_id": "w1"
            }"#,
        );

        assert_eq!(query.id, WidgetQueryId("q1".to_owned()));
        assert_eq!(query.from.id, UserId(109998024));
        assert_eq!(query.chat.unwrap().id, ChatId(109998024));
        assert_eq!(query.message_id, Some(MessageId(42)));
        assert_eq!(query.inline_message_id, None);
        assert_eq!(query.data, "vote:1");
        assert_eq!(query.widget_id.as_deref(), Some("w1"));
    }

    #[test]
    fn widget_query_in_an_inline_message() {
        let query: WidgetQuery = roundtrip(
            r#"{
                "id": "q2",
                "from": {"id": 109998024, "is_bot": false, "first_name": "Laster"},
                "inline_message_id": "inline-1",
                "chat_instance": "-123",
                "chat_type": "supergroup",
                "type": {"type": "data"},
                "data": "x"
            }"#,
        );

        assert_eq!(query.chat, None);
        assert_eq!(query.message_id, None);
        assert_eq!(query.inline_message_id.as_deref(), Some("inline-1"));
        assert_eq!(query.chat_type, Some(ChatType::Supergroup));
        assert_eq!(query.widget_id, None);
    }

    #[test]
    fn shared_widget_query() {
        let query: SharedWidgetQuery = roundtrip(
            r#"{
                "id": "q3",
                "from": {"id": 109998024, "is_bot": false, "first_name": "Laster"},
                "type": {"type": "sent_transaction", "wallet": {"address": "UQBv", "amount": "1"}, "msg_hash": "abc"},
                "data": "paid",
                "widget_id": "w1"
            }"#,
        );

        assert_eq!(query.widget_id, "w1");
        assert!(matches!(query.kind, WidgetQueryType::SentTransaction(_)));
    }

    #[test]
    fn update_with_widget_query() {
        let json = r#"{
            "update_id": 573255269,
            "widget_query": {
                "id": "q1",
                "from": {"id": 109998024, "is_bot": false, "first_name": "Laster"},
                "chat": {"id": -1001, "title": "Group", "type": "supergroup"},
                "message_id": 7,
                "chat_instance": "-123",
                "type": {"type": "data"},
                "data": "vote:1"
            }
        }"#;
        let update: Update = serde_json::from_str(json).unwrap();

        assert!(matches!(update.kind, UpdateKind::WidgetQuery(_)));
        assert_eq!(update.from().map(|user| user.id), Some(UserId(109998024)));
        assert_eq!(update.chat().map(|chat| chat.id), Some(ChatId(-1001)));

        let serialized = serde_json::to_string(&update).unwrap();
        assert!(serialized.contains(r#""widget_query":{"#));
        assert_eq!(serde_json::from_str::<Update>(&serialized).unwrap(), update);
    }

    #[test]
    fn update_with_shared_widget_query() {
        let json = r#"{
            "update_id": 573255270,
            "shared_widget_query": {
                "id": "q3",
                "from": {"id": 109998024, "is_bot": false, "first_name": "Laster"},
                "type": {"type": "data"},
                "data": "x",
                "widget_id": "w1"
            }
        }"#;
        let update: Update = serde_json::from_str(json).unwrap();

        assert!(matches!(update.kind, UpdateKind::SharedWidgetQuery(_)));
        assert_eq!(update.from().map(|user| user.id), Some(UserId(109998024)));
        assert!(update.chat().is_none());

        let serialized = serde_json::to_string(&update).unwrap();
        assert_eq!(serde_json::from_str::<Update>(&serialized).unwrap(), update);
    }

    #[test]
    fn message_with_widget() {
        let json = r#"{
            "message_id": 42,
            "date": 1767225600,
            "chat": {"id": 109998024, "first_name": "Laster", "type": "private"},
            "from": {"id": 5000000001, "is_bot": true, "first_name": "Bot"},
            "widget": {"id": "w1", "html": "<b>Hi</b>", "chat_data": "c"},
            "caption": "Look",
            "caption_entities": [{"type": "bold", "offset": 0, "length": 4}],
            "show_caption_above_media": true
        }"#;
        let message: Message = serde_json::from_str(json).unwrap();

        assert_eq!(message.widget().unwrap().id.as_deref(), Some("w1"));
        assert_eq!(message.caption(), Some("Look"));
        assert_eq!(message.caption_entities().map(<[_]>::len), Some(1));
        assert!(message.show_caption_above_media());
        assert_eq!(message.text(), None);

        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(value["widget"]["html"], "<b>Hi</b>");
        assert_eq!(value["caption"], "Look");
    }

    #[test]
    fn widget_requests_serialize() {
        use crate::{
            payloads::{
                AnswerWidgetQuery, AnswerWidgetQuerySetters, EditMessageWidgetData,
                EditMessageWidgetDataInline, EditMessageWidgetDataInlineSetters,
                EditMessageWidgetDataSetters, EditSharedWidgetData, EditSharedWidgetDataSetters,
                SendSharedWidget, SendSharedWidgetSetters, SendWidget, SendWidgetSetters,
            },
            types::ParseMode,
        };

        let send = SendWidget::new(ChatId(1), "<b>Hi</b>")
            .width(320_u32)
            .height(200_u32)
            .public_data("p")
            .chat_data("c")
            .caption("Look")
            .parse_mode(ParseMode::Html)
            .allow_queries(true)
            .is_shared(true);
        assert_eq!(
            serde_json::to_value(&send).unwrap(),
            serde_json::json!({
                "chat_id": 1, "html": "<b>Hi</b>", "width": 320, "height": 200,
                "public_data": "p", "chat_data": "c", "caption": "Look",
                "parse_mode": "HTML", "allow_queries": true, "is_shared": true
            })
        );

        let shared = SendSharedWidget::new(ChatId(1), "w1").chat_data("c");
        assert_eq!(
            serde_json::to_value(&shared).unwrap(),
            serde_json::json!({"chat_id": 1, "widget_id": "w1", "chat_data": "c"})
        );

        let answer = AnswerWidgetQuery::new(WidgetQueryId::from("q1")).data("ok");
        assert_eq!(
            serde_json::to_value(&answer).unwrap(),
            serde_json::json!({"widget_query_id": "q1", "data": "ok"})
        );

        let edit =
            EditMessageWidgetData::new(ChatId(1), MessageId(42)).public_data("").chat_data("c");
        assert_eq!(
            serde_json::to_value(&edit).unwrap(),
            serde_json::json!({"chat_id": 1, "message_id": 42, "public_data": "", "chat_data": "c"})
        );

        let edit_inline = EditMessageWidgetDataInline::new("inline-1").chat_data("c");
        assert_eq!(
            serde_json::to_value(&edit_inline).unwrap(),
            serde_json::json!({"inline_message_id": "inline-1", "chat_data": "c"})
        );

        let edit_shared = EditSharedWidgetData::new("w1", "p").cache_time(60_u32);
        assert_eq!(
            serde_json::to_value(&edit_shared).unwrap(),
            serde_json::json!({"widget_id": "w1", "public_data": "p", "cache_time": 60})
        );
    }
}
