use serde::{Deserialize, Serialize};

/// This object represents a disabled button which does nothing. Currently
/// holds no information.
///
/// [The official docs](https://core.telegram.org/bots/api#disabledbutton)
#[serde_with::skip_serializing_none]
#[derive(Copy, Clone, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct DisabledButton {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserialize() {
        let button: DisabledButton = serde_json::from_str("{}").unwrap();
        assert_eq!(button, DisabledButton {});
    }

    #[test]
    fn serialize() {
        assert_eq!(serde_json::to_string(&DisabledButton {}).unwrap(), "{}");
    }
}
