use serde::{Deserialize, Serialize};

use crate::types::{Chat, ThreadId};

/// This object describes an update about a user stopping message generation.
///
/// [The official docs](https://core.telegram.org/bots/api#messagegenerationstopped).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct MessageGenerationStopped {
    /// Chat in which the message is generated
    pub chat: Chat,

    /// Unique identifier of the message thread in which the message is
    /// generated
    #[serde(rename = "message_thread_id")]
    pub thread_id: Option<ThreadId>,

    /// Unique identifier of the message draft which was stopped
    pub draft_id: i64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{ChatId, MessageId};

    #[test]
    fn deserialize() {
        let data = r#"
        {
            "chat": {
                "id": 109998024,
                "first_name": "Laster",
                "last_name": "Alex",
                "username": "laster_alex",
                "type": "private"
            },
            "message_thread_id": 42,
            "draft_id": 7
        }
        "#;
        let stopped: MessageGenerationStopped = serde_json::from_str(data).unwrap();

        assert_eq!(stopped.chat.id, ChatId(109998024));
        assert_eq!(stopped.thread_id, Some(ThreadId(MessageId(42))));
        assert_eq!(stopped.draft_id, 7);
    }

    #[test]
    fn deserialize_without_thread() {
        let data = r#"
        {
            "chat": {"id": 109998024, "first_name": "Laster", "type": "private"},
            "draft_id": -1
        }
        "#;
        let stopped: MessageGenerationStopped = serde_json::from_str(data).unwrap();

        assert_eq!(stopped.thread_id, None);
        assert_eq!(stopped.draft_id, -1);

        let json = serde_json::to_value(&stopped).unwrap();
        assert!(json.get("message_thread_id").is_none());
        assert_eq!(json["draft_id"], -1);
    }

    #[test]
    fn send_message_draft_serializes() {
        use crate::{
            payloads::{SendMessageDraft, SendMessageDraftSetters},
            types::ParseMode,
        };

        let payload = SendMessageDraft::new(ChatId(109998024), 7)
            .message_thread_id(ThreadId(MessageId(42)))
            .text("Thinking about <b>it</b>")
            .parse_mode(ParseMode::Html)
            .can_stop(true)
            .keep_on_stop(true);

        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "chat_id": 109998024,
                "message_thread_id": 42,
                "draft_id": 7,
                "text": "Thinking about <b>it</b>",
                "parse_mode": "HTML",
                "can_stop": true,
                "keep_on_stop": true
            })
        );
    }

    #[test]
    fn send_message_draft_serializes_required_only() {
        use crate::payloads::SendMessageDraft;

        let json = serde_json::to_value(SendMessageDraft::new(ChatId(1), 2)).unwrap();
        assert_eq!(json, serde_json::json!({"chat_id": 1, "draft_id": 2}));
    }
}
