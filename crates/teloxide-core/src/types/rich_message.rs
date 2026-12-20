use serde::{Deserialize, Serialize};

use crate::types::{
    Animation, Audio, Document, Location, PhotoSize, RichMessageButton, RichText, Video, Voice,
};

/// Rich formatted message.
///
/// [The official docs](https://core.telegram.org/bots/api#richmessage).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichMessage {
    /// Content of the message
    pub blocks: Vec<RichBlock>,

    /// `true`, if the rich message must be shown right-to-left
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_rtl: bool,
}

/// This object represents a block in a rich formatted message.
///
/// [The official docs](https://core.telegram.org/bots/api#richblock).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
pub enum RichBlock {
    #[serde(rename = "paragraph")]
    Paragraph(RichBlockParagraph),
    #[serde(rename = "heading")]
    SectionHeading(RichBlockSectionHeading),
    #[serde(rename = "pre")]
    Preformatted(RichBlockPreformatted),
    #[serde(rename = "footer")]
    Footer(RichBlockFooter),
    #[serde(rename = "divider")]
    Divider(RichBlockDivider),
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression(RichBlockMathematicalExpression),
    #[serde(rename = "anchor")]
    Anchor(RichBlockAnchor),
    #[serde(rename = "list")]
    List(RichBlockList),
    #[serde(rename = "blockquote")]
    BlockQuotation(RichBlockBlockQuotation),
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockQuotation(RichBlockExpandableBlockQuotation),
    #[serde(rename = "pullquote")]
    PullQuotation(RichBlockPullQuotation),
    #[serde(rename = "collage")]
    Collage(RichBlockCollage),
    #[serde(rename = "slideshow")]
    Slideshow(RichBlockSlideshow),
    #[serde(rename = "table")]
    Table(RichBlockTable),
    #[serde(rename = "details")]
    Details(RichBlockDetails),
    #[serde(rename = "map")]
    Map(RichBlockMap),
    #[serde(rename = "buttons")]
    Buttons(RichBlockButtons),
    #[serde(rename = "animation")]
    Animation(RichBlockAnimation),
    #[serde(rename = "audio")]
    Audio(RichBlockAudio),
    #[serde(rename = "document")]
    Document(RichBlockDocument),
    #[serde(rename = "photo")]
    Photo(RichBlockPhoto),
    #[serde(rename = "video")]
    Video(RichBlockVideo),
    #[serde(rename = "voice_note")]
    VoiceNote(RichBlockVoiceNote),
    #[serde(rename = "thinking")]
    Thinking(RichBlockThinking),
}

/// Horizontal alignment of a table cell content or of buttons.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichBlockAlign {
    Left,
    Center,
    Right,
}

/// Vertical alignment of a table cell content.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "snake_case")]
pub enum RichBlockVerticalAlign {
    Top,
    Middle,
    Bottom,
}

/// Type of the item label in an ordered list.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub enum RichBlockListItemLabelType {
    /// Lowercase letters
    #[serde(rename = "a")]
    LowercaseLetters,

    /// Uppercase letters
    #[serde(rename = "A")]
    UppercaseLetters,

    /// Lowercase Roman numerals
    #[serde(rename = "i")]
    LowercaseRoman,

    /// Uppercase Roman numerals
    #[serde(rename = "I")]
    UppercaseRoman,

    /// Decimal numbers
    #[serde(rename = "1")]
    Decimal,
}

/// Caption of a rich formatted block.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockcaption).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockCaption {
    /// Block caption
    pub text: RichText,

    /// Block credit which corresponds to the HTML tag <cite>
    pub credit: Option<RichText>,
}

/// Cell in a table.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocktablecell).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockTableCell {
    /// Text in the cell. If omitted, then the cell is invisible.
    pub text: Option<RichText>,

    /// True, if the cell is a header cell
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_header: bool,

    /// The number of columns the cell spans if it is bigger than 1
    pub colspan: Option<u32>,

    /// The number of rows the cell spans if it is bigger than 1
    pub rowspan: Option<u32>,

    /// Horizontal cell content alignment. Currently, must be one of “left”,
    /// “center”, or “right”.
    pub align: RichBlockAlign,

    /// Vertical cell content alignment. Currently, must be one of “top”,
    /// “middle”, or “bottom”.
    pub valign: RichBlockVerticalAlign,
}

/// An item of a list.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocklistitem).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockListItem {
    /// Label of the item
    pub label: String,

    /// The content of the item
    pub blocks: Vec<RichBlock>,

    /// True, if the item has a checkbox
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,

    /// True, if the item has a checked checkbox
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_checked: bool,

    /// For ordered lists, the numeric value of the item label
    pub value: Option<i32>,

    /// For ordered lists, the type of the item label; must be one of “a” for
    /// lowercase letters, “A” for uppercase letters, “i” for lowercase Roman
    /// numerals, “I” for uppercase Roman numerals, or “1” for decimal numbers
    #[serde(rename = "type")]
    pub label_type: Option<RichBlockListItemLabelType>,
}

/// A text paragraph, corresponding to the HTML tag <p>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockparagraph).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockParagraph {
    /// Text of the block
    pub text: RichText,
}

/// A section heading, corresponding to the HTML tags <h1>, <h2>, <h3>, <h4>,
/// <h5>, or <h6>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocksectionheading).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockSectionHeading {
    /// Text of the block
    pub text: RichText,

    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    pub size: u8,
}

/// A preformatted text block, corresponding to the nested HTML tags <pre> and
/// <code>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockpreformatted).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockPreformatted {
    /// Text of the block
    pub text: RichText,

    /// The programming language of the text
    pub language: Option<String>,
}

/// A footer, corresponding to the HTML tag <footer>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockfooter).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockFooter {
    /// Text of the block
    pub text: RichText,
}

/// A divider, corresponding to the HTML tag <hr/>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockdivider).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockDivider {}

/// A block with a mathematical expression in LaTeX format, corresponding to the
/// custom HTML tag <tg-math-block>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockmathematicalexpression).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockMathematicalExpression {
    /// The mathematical expression in LaTeX format
    pub expression: String,
}

/// A block with an anchor, corresponding to the HTML tag <a> with the attribute
/// name.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockanchor).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockAnchor {
    /// The name of the anchor
    pub name: String,
}

/// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple
/// nested tags <li>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocklist).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockList {
    /// Items of the list
    pub items: Vec<RichBlockListItem>,
}

/// A block quotation, corresponding to the HTML tag <blockquote>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockBlockQuotation {
    /// Content of the block
    pub blocks: Vec<RichBlock>,

    /// Credit of the block
    pub credit: Option<RichText>,
}

/// A block quotation, corresponding to the HTML tag <blockquote> with the
/// custom attribute "expandable".
///
/// [The official docs](https://core.telegram.org/bots/api#richblockexpandableblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockExpandableBlockQuotation {
    /// Content of the block
    pub blocks: Vec<RichBlock>,

    /// Credit of the block
    pub credit: Option<RichText>,
}

/// A quotation with centered text, loosely corresponding to the HTML tag
/// <aside>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockpullquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockPullQuotation {
    /// Text of the block
    pub text: RichText,

    /// Credit of the block
    pub credit: Option<RichText>,
}

/// A collage, corresponding to the custom HTML tag <tg-collage>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockcollage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockCollage {
    /// Elements of the collage
    pub blocks: Vec<RichBlock>,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A slideshow, corresponding to the custom HTML tag <tg-slideshow>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockslideshow).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockSlideshow {
    /// Elements of the slideshow
    pub blocks: Vec<RichBlock>,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A table, corresponding to the HTML tag <table>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblocktable).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockTable {
    /// Cells of the table
    pub cells: Vec<Vec<RichBlockTableCell>>,

    /// True, if the table has borders
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bordered: bool,

    /// True, if the table is striped
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_striped: bool,

    /// True, if table cells have smaller indents
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_compact: bool,

    /// Caption of the table
    pub caption: Option<RichText>,
}

/// An expandable block for details disclosure, corresponding to the HTML tag
/// <details>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockdetails).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockDetails {
    /// Always shown summary of the block
    pub summary: RichText,

    /// Content of the block
    pub blocks: Vec<RichBlock>,

    /// True, if the content of the block is visible by default
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}

/// A block with a map, corresponding to the custom HTML tag <tg-map>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockmap).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockMap {
    /// Location of the center of the map
    pub location: Location,

    /// Map zoom level
    pub zoom: u8,

    /// Expected width of the map
    pub width: u32,

    /// Expected height of the map
    pub height: u32,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block containing a list of buttons that are shown in one row,
/// corresponding to the custom HTML tag <tg-button-row>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockbuttons).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockButtons {
    /// The buttons
    pub buttons: Vec<RichMessageButton>,

    /// Horizontal alignment of the buttons. Currently, must be one of “left”,
    /// “center”, or “right”.
    pub align: Option<RichBlockAlign>,
}

/// A block with an animation, corresponding to the HTML tag <video>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockanimation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockAnimation {
    /// The animation
    pub animation: Animation,

    /// True, if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block with a music file, corresponding to the HTML tag <audio>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockaudio).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockAudio {
    /// The audio
    pub audio: Audio,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block with a general file, corresponding to the custom HTML tag
/// <tg-document>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockdocument).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockDocument {
    /// The document
    pub document: Document,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block with a photo, corresponding to the HTML tag <img>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockphoto).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockPhoto {
    /// Available sizes of the photo
    pub photo: Vec<PhotoSize>,

    /// True, if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block with a video, corresponding to the HTML tag <video>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockvideo).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockVideo {
    /// The video
    pub video: Video,

    /// True, if the media preview is covered by a spoiler animation
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_spoiler: bool,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block with a voice note, corresponding to the HTML tag <audio>.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockvoicenote).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockVoiceNote {
    /// The voice note
    pub voice_note: Voice,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

/// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag
/// <tg-thinking>. The block may be used only in sendRichMessageDraft;
/// therefore, it can't be received in messages. See
/// https://t.me/addemoji/AIActions for examples of custom emoji that are
/// recommended for usage in the block.
///
/// [The official docs](https://core.telegram.org/bots/api#richblockthinking).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct RichBlockThinking {
    /// Text of the block. See https://t.me/addemoji/AIActions for examples of
    /// custom emoji that are recommended for usage in the block.
    pub text: RichText,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses `json` as a [`RichBlock`] and checks that serializing it back
    /// gives the same JSON, i.e. that no field was lost.
    fn roundtrip(json: &str) -> RichBlock {
        let block: RichBlock = serde_json::from_str(json).unwrap();
        let expected: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(&block).unwrap(), expected);
        block
    }

    #[test]
    fn rich_message() {
        let json = r#"{"blocks": [{"type": "heading", "text": "Title", "size": 1}, {"type": "paragraph", "text": "Body"}], "is_rtl": true}"#;
        let message: RichMessage = serde_json::from_str(json).unwrap();

        assert_eq!(message.blocks.len(), 2);
        assert!(message.is_rtl);
        assert_eq!(
            serde_json::to_value(&message).unwrap(),
            serde_json::from_str::<serde_json::Value>(json).unwrap()
        );
    }

    #[test]
    fn rich_message_is_rtl_is_optional() {
        let json = r#"{"blocks": []}"#;
        let message: RichMessage = serde_json::from_str(json).unwrap();

        assert!(!message.is_rtl);
        assert_eq!(serde_json::to_string(&message).unwrap(), r#"{"blocks":[]}"#);
    }

    #[test]
    fn unknown_block_type_is_an_error() {
        serde_json::from_str::<RichBlock>(r#"{"type": "marquee", "text": "x"}"#).unwrap_err();
    }

    #[test]
    fn list_item_label_types() {
        for (json, expected) in [
            (r#""a""#, RichBlockListItemLabelType::LowercaseLetters),
            (r#""A""#, RichBlockListItemLabelType::UppercaseLetters),
            (r#""i""#, RichBlockListItemLabelType::LowercaseRoman),
            (r#""I""#, RichBlockListItemLabelType::UppercaseRoman),
            (r#""1""#, RichBlockListItemLabelType::Decimal),
        ] {
            assert_eq!(serde_json::from_str::<RichBlockListItemLabelType>(json).unwrap(), expected);
            assert_eq!(serde_json::to_string(&expected).unwrap(), json);
        }
    }

    #[test]
    fn paragraph() {
        let json =
            r#"{"type": "paragraph", "text": ["Hello, ", {"type": "bold", "text": "world"}]}"#;
        let RichBlock::Paragraph(value) = roundtrip(json) else { panic!("Expected `Paragraph`") };

        assert!(matches!(value.text, RichText::Sequence(items) if items.len() == 2));
    }

    #[test]
    fn section_heading() {
        let json = r#"{"type": "heading", "text": "Title", "size": 2}"#;
        let RichBlock::SectionHeading(value) = roundtrip(json) else {
            panic!("Expected `SectionHeading`")
        };

        assert_eq!(value.size, 2);
    }

    #[test]
    fn preformatted() {
        let json = r#"{"type": "pre", "text": "fn main() {}", "language": "rust"}"#;
        let RichBlock::Preformatted(value) = roundtrip(json) else {
            panic!("Expected `Preformatted`")
        };

        assert_eq!(value.language.as_deref(), Some("rust"));
    }

    #[test]
    fn footer() {
        let json = r#"{"type": "footer", "text": "The end"}"#;
        let RichBlock::Footer(value) = roundtrip(json) else { panic!("Expected `Footer`") };

        assert_eq!(value.text, RichText::from("The end"));
    }

    #[test]
    fn divider() {
        let json = r#"{"type": "divider"}"#;
        let RichBlock::Divider(value) = roundtrip(json) else { panic!("Expected `Divider`") };

        assert_eq!(value, RichBlockDivider {});
    }

    #[test]
    fn mathematical_expression() {
        let json = r#"{"type": "mathematical_expression", "expression": "a^2 + b^2 = c^2"}"#;
        let RichBlock::MathematicalExpression(value) = roundtrip(json) else {
            panic!("Expected `MathematicalExpression`")
        };

        assert_eq!(value.expression, "a^2 + b^2 = c^2");
    }

    #[test]
    fn anchor() {
        let json = r#"{"type": "anchor", "name": "chapter-1"}"#;
        let RichBlock::Anchor(value) = roundtrip(json) else { panic!("Expected `Anchor`") };

        assert_eq!(value.name, "chapter-1");
    }

    #[test]
    fn list() {
        let json = r#"{"type": "list", "items": [{"label": "1.", "blocks": [{"type": "paragraph", "text": "first"}], "value": 1, "type": "1"}, {"label": "", "blocks": [], "has_checkbox": true, "is_checked": true}]}"#;
        let RichBlock::List(value) = roundtrip(json) else { panic!("Expected `List`") };

        assert_eq!(value.items.len(), 2);
        assert_eq!(value.items[0].value, Some(1));
        assert_eq!(value.items[0].label_type, Some(RichBlockListItemLabelType::Decimal));
        assert!(!value.items[0].has_checkbox);
        assert!(value.items[1].has_checkbox && value.items[1].is_checked);
        assert_eq!(value.items[1].label_type, None);
    }

    #[test]
    fn block_quotation() {
        let json = r#"{"type": "blockquote", "blocks": [{"type": "paragraph", "text": "quote"}], "credit": "Author"}"#;
        let RichBlock::BlockQuotation(value) = roundtrip(json) else {
            panic!("Expected `BlockQuotation`")
        };

        assert_eq!(value.blocks.len(), 1);
        assert_eq!(value.credit, Some(RichText::from("Author")));
    }

    #[test]
    fn expandable_block_quotation() {
        let json = r#"{"type": "expandable_blockquote", "blocks": [{"type": "paragraph", "text": "long quote"}]}"#;
        let RichBlock::ExpandableBlockQuotation(value) = roundtrip(json) else {
            panic!("Expected `ExpandableBlockQuotation`")
        };

        assert_eq!(value.blocks.len(), 1);
        assert_eq!(value.credit, None);
    }

    #[test]
    fn pull_quotation() {
        let json = r#"{"type": "pullquote", "text": "centered", "credit": "Author"}"#;
        let RichBlock::PullQuotation(value) = roundtrip(json) else {
            panic!("Expected `PullQuotation`")
        };

        assert_eq!(value.text, RichText::from("centered"));
        assert_eq!(value.credit, Some(RichText::from("Author")));
    }

    #[test]
    fn collage() {
        let json = r#"{"type": "collage", "blocks": [{"type": "photo", "photo": [{"file_id": "p1", "file_unique_id": "pu1", "file_size": 1024, "width": 90, "height": 60}]}], "caption": {"text": "Collage", "credit": "Photographer"}}"#;
        let RichBlock::Collage(value) = roundtrip(json) else { panic!("Expected `Collage`") };

        assert!(matches!(value.blocks[0], RichBlock::Photo(_)));
        let caption = value.caption.unwrap();
        assert_eq!(caption.text, RichText::from("Collage"));
        assert_eq!(caption.credit, Some(RichText::from("Photographer")));
    }

    #[test]
    fn slideshow() {
        let json = r#"{"type": "slideshow", "blocks": [{"type": "photo", "photo": [{"file_id": "p1", "file_unique_id": "pu1", "file_size": 1024, "width": 90, "height": 60}]}], "caption": {"text": "Slides"}}"#;
        let RichBlock::Slideshow(value) = roundtrip(json) else { panic!("Expected `Slideshow`") };

        assert_eq!(value.blocks.len(), 1);
        assert_eq!(value.caption.unwrap().credit, None);
    }

    #[test]
    fn table() {
        let json = r#"{"type": "table", "cells": [[{"text": "Name", "is_header": true, "colspan": 2, "align": "center", "valign": "middle"}], [{"align": "left", "valign": "top"}, {"text": "x", "rowspan": 3, "align": "right", "valign": "bottom"}]], "is_bordered": true, "is_striped": true, "is_compact": true, "caption": "Table 1"}"#;
        let RichBlock::Table(value) = roundtrip(json) else { panic!("Expected `Table`") };

        assert!(value.is_bordered && value.is_striped && value.is_compact);
        assert_eq!(value.caption, Some(RichText::from("Table 1")));
        let header = &value.cells[0][0];
        assert!(header.is_header);
        assert_eq!(header.colspan, Some(2));
        assert_eq!(header.align, RichBlockAlign::Center);
        assert_eq!(header.valign, RichBlockVerticalAlign::Middle);
        assert_eq!(value.cells[1][0].text, None);
        assert_eq!(value.cells[1][1].rowspan, Some(3));
        assert_eq!(value.cells[1][1].valign, RichBlockVerticalAlign::Bottom);
    }

    #[test]
    fn details() {
        let json = r#"{"type": "details", "summary": "More", "blocks": [{"type": "divider"}], "is_open": true}"#;
        let RichBlock::Details(value) = roundtrip(json) else { panic!("Expected `Details`") };

        assert_eq!(value.summary, RichText::from("More"));
        assert!(value.is_open);
        assert!(matches!(value.blocks[0], RichBlock::Divider(_)));
    }

    #[test]
    fn map() {
        let json = r#"{"type": "map", "location": {"latitude": 51.5, "longitude": -0.25}, "zoom": 12, "width": 600, "height": 400, "caption": {"text": "London"}}"#;
        let RichBlock::Map(value) = roundtrip(json) else { panic!("Expected `Map`") };

        assert_eq!(value.location.latitude, 51.5);
        assert_eq!((value.zoom, value.width, value.height), (12, 600, 400));
        assert!(value.caption.is_some());
    }

    #[test]
    fn buttons() {
        let json = r#"{"type": "buttons", "buttons": [{"text": "Yes", "callback_data": "yes"}, {"text": "No", "style": "danger", "callback_data": "no"}], "align": "center"}"#;
        let RichBlock::Buttons(value) = roundtrip(json) else { panic!("Expected `Buttons`") };

        assert_eq!(value.buttons.len(), 2);
        assert_eq!(value.align, Some(RichBlockAlign::Center));
    }

    #[test]
    fn animation() {
        let json = r#"{"type": "animation", "animation": {"file_id": "a1", "file_unique_id": "au1", "file_size": 2048, "width": 320, "height": 240, "duration": 3, "mime_type": "video/mp4"}, "has_spoiler": true, "caption": {"text": "GIF"}}"#;
        let RichBlock::Animation(value) = roundtrip(json) else { panic!("Expected `Animation`") };

        assert_eq!(value.animation.width, 320);
        assert!(value.has_spoiler);
        assert!(value.caption.is_some());
    }

    #[test]
    fn audio() {
        let json = r#"{"type": "audio", "audio": {"file_id": "m1", "file_unique_id": "mu1", "file_size": 4096, "duration": 180, "mime_type": "audio/mpeg"}, "caption": {"text": "Song"}}"#;
        let RichBlock::Audio(value) = roundtrip(json) else { panic!("Expected `Audio`") };

        assert_eq!(value.audio.duration.seconds(), 180);
        assert!(value.caption.is_some());
    }

    #[test]
    fn document() {
        let json = r#"{"type": "document", "document": {"file_id": "d1", "file_unique_id": "du1", "file_size": 512, "mime_type": "application/pdf"}, "caption": {"text": "File"}}"#;
        let RichBlock::Document(value) = roundtrip(json) else { panic!("Expected `Document`") };

        assert_eq!(value.document.file.unique_id.0, "du1");
        assert!(value.caption.is_some());
    }

    #[test]
    fn photo() {
        let json = r#"{"type": "photo", "photo": [{"file_id": "p1", "file_unique_id": "pu1", "file_size": 1024, "width": 90, "height": 60}], "has_spoiler": true, "caption": {"text": "Photo"}}"#;
        let RichBlock::Photo(value) = roundtrip(json) else { panic!("Expected `Photo`") };

        assert_eq!(value.photo[0].width, 90);
        assert!(value.has_spoiler);
        assert!(value.caption.is_some());
    }

    #[test]
    fn video() {
        let json = r#"{"type": "video", "video": {"file_id": "v1", "file_unique_id": "vu1", "file_size": 8192, "width": 640, "height": 360, "duration": 10, "mime_type": "video/mp4"}, "caption": {"text": "Video"}}"#;
        let RichBlock::Video(value) = roundtrip(json) else { panic!("Expected `Video`") };

        assert_eq!(value.video.width, 640);
        assert!(!value.has_spoiler);
        assert!(value.caption.is_some());
    }

    #[test]
    fn voice_note() {
        let json = r#"{"type": "voice_note", "voice_note": {"file_id": "o1", "file_unique_id": "ou1", "file_size": 256, "duration": 5, "mime_type": "audio/ogg"}, "caption": {"text": "Voice"}}"#;
        let RichBlock::VoiceNote(value) = roundtrip(json) else { panic!("Expected `VoiceNote`") };

        assert_eq!(value.voice_note.duration.seconds(), 5);
        assert!(value.caption.is_some());
    }

    #[test]
    fn thinking() {
        let json = r#"{"type": "thinking", "text": "Thinking…"}"#;
        let RichBlock::Thinking(value) = roundtrip(json) else { panic!("Expected `Thinking`") };

        assert_eq!(value.text, RichText::from("Thinking…"));
    }

    #[test]
    fn message_with_rich_message() {
        use crate::types::{MediaKind, Message, MessageKind};

        let json = r#"
        {
            "message_id": 42,
            "date": 1767225600,
            "chat": {"id": 109998024, "first_name": "Laster", "type": "private"},
            "from": {"id": 5000000001, "is_bot": true, "first_name": "Bot"},
            "rich_message": {
                "blocks": [
                    {"type": "heading", "text": "Report", "size": 1},
                    {"type": "paragraph", "text": ["Done in ", {"type": "bold", "text": "3s"}]}
                ]
            }
        }
        "#;
        let message: Message = serde_json::from_str(json).unwrap();

        let rich_message = message.rich_message().unwrap();
        assert_eq!(rich_message.blocks.len(), 2);
        assert!(matches!(rich_message.blocks[0], RichBlock::SectionHeading(_)));
        assert_eq!(message.text(), None);

        let MessageKind::Common(common) = &message.kind else { panic!("Expected `Common`") };
        assert!(matches!(common.media_kind, MediaKind::RichMessage(_)));

        let value = serde_json::to_value(&message).unwrap();
        assert_eq!(value["rich_message"]["blocks"][0]["size"], 1);
    }
}
