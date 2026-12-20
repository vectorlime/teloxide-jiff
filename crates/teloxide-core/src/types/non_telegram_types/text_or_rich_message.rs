use serde::Serialize;

use crate::types::InputRichMessage;

/// New content of an edited message: either a text or a rich message.
///
/// The Bot API has two mutually exclusive parameters for this, `text` and
/// `rich_message`. Anything that converts into a `String` becomes
/// [`TextOrRichMessage::Text`], so a plain text can be passed as is.
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum TextOrRichMessage {
    /// New text of the message, 1-4096 characters after entities parsing.
    Text(String),

    /// New rich content of the message. Direct upload of new files and explicit
    /// upload of files by a URL aren't supported when an inline message is
    /// edited.
    RichMessage(InputRichMessage),
}

impl<T> From<T> for TextOrRichMessage
where
    T: Into<String>,
{
    fn from(text: T) -> Self {
        Self::Text(text.into())
    }
}

impl From<InputRichMessage> for TextOrRichMessage {
    fn from(rich_message: InputRichMessage) -> Self {
        Self::RichMessage(rich_message)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;

    use super::*;
    use crate::{
        payloads::{EditMessageText, EditMessageTextInline, EditMessageTextSetters},
        types::{ChatId, InputRichBlock, InputRichBlockParagraph, MessageId, ParseMode},
    };

    fn rich_message() -> InputRichMessage {
        InputRichMessage::blocks([InputRichBlock::from(InputRichBlockParagraph::new("Hello"))])
    }

    #[test]
    fn anything_string_like_is_a_text() {
        let owned = String::from("c");

        for content in [
            TextOrRichMessage::from("a"),
            TextOrRichMessage::from(String::from("b")),
            TextOrRichMessage::from(&owned),
            TextOrRichMessage::from(Cow::Borrowed("d")),
        ] {
            assert!(matches!(content, TextOrRichMessage::Text(_)));
        }

        assert!(matches!(
            TextOrRichMessage::from(rich_message()),
            TextOrRichMessage::RichMessage(_)
        ));
    }

    #[test]
    fn edit_message_text_with_text() {
        let payload =
            EditMessageText::new(ChatId(1), MessageId(2), "new text").parse_mode(ParseMode::Html);

        assert_eq!(
            serde_json::to_value(&payload).unwrap(),
            serde_json::json!({
                "chat_id": 1,
                "message_id": 2,
                "text": "new text",
                "parse_mode": "HTML"
            })
        );
    }

    #[test]
    fn edit_message_text_with_rich_message() {
        let payload = EditMessageText::new(ChatId(1), MessageId(2), rich_message());

        assert_eq!(
            serde_json::to_value(&payload).unwrap(),
            serde_json::json!({
                "chat_id": 1,
                "message_id": 2,
                "rich_message": {"blocks": [{"type": "paragraph", "text": "Hello"}]}
            })
        );
    }

    #[test]
    fn edit_message_text_setter_replaces_content() {
        let payload = EditMessageText::new(ChatId(1), MessageId(2), "old").text(rich_message());
        let json = serde_json::to_value(&payload).unwrap();

        assert!(json.get("text").is_none());
        assert!(json.get("rich_message").is_some());
    }

    #[test]
    fn edit_message_text_inline() {
        let text = EditMessageTextInline::new("inline-id", "new text");
        assert_eq!(
            serde_json::to_value(&text).unwrap(),
            serde_json::json!({"inline_message_id": "inline-id", "text": "new text"})
        );

        let rich = EditMessageTextInline::new("inline-id", rich_message());
        assert_eq!(
            serde_json::to_value(&rich).unwrap(),
            serde_json::json!({
                "inline_message_id": "inline-id",
                "rich_message": {"blocks": [{"type": "paragraph", "text": "Hello"}]}
            })
        );
    }
}
