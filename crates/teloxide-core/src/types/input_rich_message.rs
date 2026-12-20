use serde::{Serialize, Serializer};

use crate::types::{
    InputFile, InputMediaAnimation, InputMediaAudio, InputMediaDocument, InputMediaPhoto,
    InputMediaVideo, InputMediaVoiceNote, Location, RichBlockAlign, RichBlockCaption,
    RichBlockListItemLabelType, RichBlockTableCell, RichMessageButton, RichText,
};

/// Describes a rich message to be sent.
///
/// Exactly one of the fields `html`, `markdown`, or `blocks` must be used; use
/// [`InputRichMessage::blocks`], [`InputRichMessage::html`] or
/// [`InputRichMessage::markdown`] to create a message.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessage {
    /// Content of the rich message to send described as a list of blocks
    pub blocks: Option<Vec<InputRichBlock>>,

    /// Content of the rich message to send described using HTML formatting.
    /// See [rich message formatting options] for more details. Use the
    /// `media` field to specify the media used in the message.
    ///
    /// [rich message formatting options]: https://core.telegram.org/bots/api#rich-message-formatting-options
    pub html: Option<String>,

    /// Content of the rich message to send described using Markdown
    /// formatting. See [rich message formatting options] for more details.
    /// Use the `media` field to specify the media used in the message.
    ///
    /// [rich message formatting options]: https://core.telegram.org/bots/api#rich-message-formatting-options
    pub markdown: Option<String>,

    /// List of media that are specified in the `markdown` or `html` fields
    /// using `tg://photo?id=`, `tg://video?id=`, `tg://document?id=`, and
    /// `tg://audio?id=` links
    pub media: Option<Vec<InputRichMessageMedia>>,

    /// Pass `true` if the rich message must be shown right-to-left
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_rtl: bool,

    /// Pass `true` to skip automatic detection of entities (e.g., URLs, email
    /// addresses, username mentions, hashtags, cashtags, bot commands, or
    /// phone numbers) in the text
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skip_entity_detection: bool,
}

impl InputRichMessage {
    fn empty() -> Self {
        Self {
            blocks: None,
            html: None,
            markdown: None,
            media: None,
            is_rtl: false,
            skip_entity_detection: false,
        }
    }

    /// Creates a rich message described as a list of blocks.
    pub fn blocks<B>(blocks: B) -> Self
    where
        B: IntoIterator<Item = InputRichBlock>,
    {
        Self { blocks: Some(blocks.into_iter().collect()), ..Self::empty() }
    }

    /// Creates a rich message described using HTML formatting.
    pub fn html<S>(html: S) -> Self
    where
        S: Into<String>,
    {
        Self { html: Some(html.into()), ..Self::empty() }
    }

    /// Creates a rich message described using Markdown formatting.
    pub fn markdown<S>(markdown: S) -> Self
    where
        S: Into<String>,
    {
        Self { markdown: Some(markdown.into()), ..Self::empty() }
    }

    /// Sets [`media`].
    ///
    /// [`media`]: InputRichMessage::media
    #[must_use]
    pub fn media<M>(mut self, media: M) -> Self
    where
        M: IntoIterator<Item = InputRichMessageMedia>,
    {
        self.media = Some(media.into_iter().collect());
        self
    }

    /// Sets [`is_rtl`] to `true`.
    ///
    /// [`is_rtl`]: InputRichMessage::is_rtl
    #[must_use]
    pub fn rtl(mut self) -> Self {
        self.is_rtl = true;
        self
    }

    /// Sets [`skip_entity_detection`] to `true`.
    ///
    /// [`skip_entity_detection`]: InputRichMessage::skip_entity_detection
    #[must_use]
    pub fn skip_entity_detection(mut self) -> Self {
        self.skip_entity_detection = true;
        self
    }

    /// Returns all files in this rich message.
    pub(crate) fn files(&self) -> Vec<&InputFile> {
        let mut files = Vec::new();
        for media in self.media.iter().flatten() {
            media.media.files(&mut files);
        }
        collect_files(self.blocks.as_deref().unwrap_or_default(), &mut files);
        files
    }

    /// Returns all files in this rich message.
    pub(crate) fn files_mut(&mut self) -> Vec<&mut InputFile> {
        let mut files = Vec::new();
        for media in self.media.iter_mut().flatten() {
            media.media.files_mut(&mut files);
        }
        collect_files_mut(self.blocks.as_deref_mut().unwrap_or_default(), &mut files);
        files
    }
}

fn collect_files<'a>(blocks: &'a [InputRichBlock], files: &mut Vec<&'a InputFile>) {
    use InputRichBlock::*;

    for block in blocks {
        match block {
            List(list) => {
                for item in &list.items {
                    collect_files(&item.blocks, files);
                }
            }
            BlockQuotation(b) => collect_files(&b.blocks, files),
            ExpandableBlockQuotation(b) => collect_files(&b.blocks, files),
            Collage(b) => collect_files(&b.blocks, files),
            Slideshow(b) => collect_files(&b.blocks, files),
            Details(b) => collect_files(&b.blocks, files),
            Animation(b) => {
                files.push(&b.animation.media);
                files.extend(&b.animation.thumbnail);
            }
            Audio(b) => {
                files.push(&b.audio.media);
                files.extend(&b.audio.thumbnail);
            }
            Document(b) => {
                files.push(&b.document.media);
                files.extend(&b.document.thumbnail);
            }
            Photo(b) => files.push(&b.photo.media),
            Video(b) => {
                files.push(&b.video.media);
                files.extend(&b.video.thumbnail);
                files.extend(&b.video.cover);
            }
            VoiceNote(b) => files.push(&b.voice_note.media),
            Paragraph(_)
            | SectionHeading(_)
            | Preformatted(_)
            | Footer(_)
            | Divider(_)
            | MathematicalExpression(_)
            | Anchor(_)
            | PullQuotation(_)
            | Table(_)
            | Map(_)
            | Buttons(_)
            | Thinking(_) => {}
        }
    }
}

fn collect_files_mut<'a>(blocks: &'a mut [InputRichBlock], files: &mut Vec<&'a mut InputFile>) {
    use InputRichBlock::*;

    for block in blocks {
        match block {
            List(list) => {
                for item in &mut list.items {
                    collect_files_mut(&mut item.blocks, files);
                }
            }
            BlockQuotation(b) => collect_files_mut(&mut b.blocks, files),
            ExpandableBlockQuotation(b) => collect_files_mut(&mut b.blocks, files),
            Collage(b) => collect_files_mut(&mut b.blocks, files),
            Slideshow(b) => collect_files_mut(&mut b.blocks, files),
            Details(b) => collect_files_mut(&mut b.blocks, files),
            Animation(b) => {
                files.push(&mut b.animation.media);
                files.extend(&mut b.animation.thumbnail);
            }
            Audio(b) => {
                files.push(&mut b.audio.media);
                files.extend(&mut b.audio.thumbnail);
            }
            Document(b) => {
                files.push(&mut b.document.media);
                files.extend(&mut b.document.thumbnail);
            }
            Photo(b) => files.push(&mut b.photo.media),
            Video(b) => {
                files.push(&mut b.video.media);
                files.extend(&mut b.video.thumbnail);
                files.extend(&mut b.video.cover);
            }
            VoiceNote(b) => files.push(&mut b.voice_note.media),
            Paragraph(_)
            | SectionHeading(_)
            | Preformatted(_)
            | Footer(_)
            | Divider(_)
            | MathematicalExpression(_)
            | Anchor(_)
            | PullQuotation(_)
            | Table(_)
            | Map(_)
            | Buttons(_)
            | Thinking(_) => {}
        }
    }
}

/// Serializes an `InputMedia*` struct together with its `type` field, which
/// the struct itself does not have.
fn serialize_tagged<S, T>(tag: &'static str, value: &T, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
    T: Serialize,
{
    #[derive(Serialize)]
    struct Tagged<'a, T> {
        #[serde(rename = "type")]
        tag: &'static str,
        #[serde(flatten)]
        value: &'a T,
    }

    Tagged { tag, value }.serialize(serializer)
}

fn serialize_animation<S>(value: &InputMediaAnimation, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serialize_tagged("animation", value, serializer)
}

fn serialize_audio<S>(value: &InputMediaAudio, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serialize_tagged("audio", value, serializer)
}

fn serialize_document<S>(value: &InputMediaDocument, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serialize_tagged("document", value, serializer)
}

fn serialize_photo<S>(value: &InputMediaPhoto, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serialize_tagged("photo", value, serializer)
}

fn serialize_video<S>(value: &InputMediaVideo, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serialize_tagged("video", value, serializer)
}

fn serialize_voice_note<S>(value: &InputMediaVoiceNote, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serialize_tagged("voice_note", value, serializer)
}

/// Describes a media element embedded in an outgoing rich message.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichmessagemedia).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichMessageMedia {
    /// Unique identifier of the media used in a `tg://photo?id=`,
    /// `tg://video?id=`, `tg://document?id=`, or `tg://audio?id=` link. 1-64
    /// characters, only `A-Z`, `a-z`, `0-9`, `_` and `-` are allowed.
    pub id: String,

    /// The media to be sent. Everything except the media itself and its
    /// properties is ignored.
    pub media: InputRichMedia,
}

impl InputRichMessageMedia {
    /// Creates a new `InputRichMessageMedia`.
    pub fn new<S, M>(id: S, media: M) -> Self
    where
        S: Into<String>,
        M: Into<InputRichMedia>,
    {
        Self { id: id.into(), media: media.into() }
    }
}

/// The media of an [`InputRichMessageMedia`].
#[derive(Clone, Debug, derive_more::From, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
#[serde(rename_all = "snake_case")]
pub enum InputRichMedia {
    Animation(InputMediaAnimation),
    Audio(InputMediaAudio),
    Document(InputMediaDocument),
    Photo(InputMediaPhoto),
    Video(InputMediaVideo),
    VoiceNote(InputMediaVoiceNote),
}

impl InputRichMedia {
    fn files<'a>(&'a self, files: &mut Vec<&'a InputFile>) {
        match self {
            Self::Animation(m) => {
                files.push(&m.media);
                files.extend(&m.thumbnail);
            }
            Self::Audio(m) => {
                files.push(&m.media);
                files.extend(&m.thumbnail);
            }
            Self::Document(m) => {
                files.push(&m.media);
                files.extend(&m.thumbnail);
            }
            Self::Photo(m) => files.push(&m.media),
            Self::Video(m) => {
                files.push(&m.media);
                files.extend(&m.thumbnail);
                files.extend(&m.cover);
            }
            Self::VoiceNote(m) => files.push(&m.media),
        }
    }

    fn files_mut<'a>(&'a mut self, files: &mut Vec<&'a mut InputFile>) {
        match self {
            Self::Animation(m) => {
                files.push(&mut m.media);
                files.extend(&mut m.thumbnail);
            }
            Self::Audio(m) => {
                files.push(&mut m.media);
                files.extend(&mut m.thumbnail);
            }
            Self::Document(m) => {
                files.push(&mut m.media);
                files.extend(&mut m.thumbnail);
            }
            Self::Photo(m) => files.push(&mut m.media),
            Self::Video(m) => {
                files.push(&mut m.media);
                files.extend(&mut m.thumbnail);
                files.extend(&mut m.cover);
            }
            Self::VoiceNote(m) => files.push(&mut m.media),
        }
    }
}

/// This object represents a block in a rich formatted message to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblock).
#[derive(Clone, Debug, derive_more::From, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "type")]
pub enum InputRichBlock {
    #[serde(rename = "paragraph")]
    Paragraph(InputRichBlockParagraph),
    #[serde(rename = "heading")]
    SectionHeading(InputRichBlockSectionHeading),
    #[serde(rename = "pre")]
    Preformatted(InputRichBlockPreformatted),
    #[serde(rename = "footer")]
    Footer(InputRichBlockFooter),
    #[serde(rename = "divider")]
    Divider(InputRichBlockDivider),
    #[serde(rename = "mathematical_expression")]
    MathematicalExpression(InputRichBlockMathematicalExpression),
    #[serde(rename = "anchor")]
    Anchor(InputRichBlockAnchor),
    #[serde(rename = "list")]
    List(InputRichBlockList),
    #[serde(rename = "blockquote")]
    BlockQuotation(InputRichBlockBlockQuotation),
    #[serde(rename = "expandable_blockquote")]
    ExpandableBlockQuotation(InputRichBlockExpandableBlockQuotation),
    #[serde(rename = "pullquote")]
    PullQuotation(InputRichBlockPullQuotation),
    #[serde(rename = "collage")]
    Collage(InputRichBlockCollage),
    #[serde(rename = "slideshow")]
    Slideshow(InputRichBlockSlideshow),
    #[serde(rename = "table")]
    Table(InputRichBlockTable),
    #[serde(rename = "details")]
    Details(InputRichBlockDetails),
    #[serde(rename = "map")]
    Map(InputRichBlockMap),
    #[serde(rename = "buttons")]
    Buttons(InputRichBlockButtons),
    #[serde(rename = "animation")]
    Animation(InputRichBlockAnimation),
    #[serde(rename = "audio")]
    Audio(InputRichBlockAudio),
    #[serde(rename = "document")]
    Document(InputRichBlockDocument),
    #[serde(rename = "photo")]
    Photo(InputRichBlockPhoto),
    #[serde(rename = "video")]
    Video(InputRichBlockVideo),
    #[serde(rename = "voice_note")]
    VoiceNote(InputRichBlockVoiceNote),
    #[serde(rename = "thinking")]
    Thinking(InputRichBlockThinking),
}

/// An item of a list to be sent.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocklistitem).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockListItem {
    /// The content of the item
    pub blocks: Vec<InputRichBlock>,

    /// Pass True if the item has a checkbox
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub has_checkbox: bool,

    /// Pass True if the item has a checked checkbox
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

impl InputRichBlockListItem {
    /// Creates a new `InputRichBlockListItem`.
    pub fn new<T>(blocks: T) -> Self
    where
        T: IntoIterator<Item = InputRichBlock>,
    {
        Self {
            blocks: blocks.into_iter().collect(),
            has_checkbox: false,
            is_checked: false,
            value: None,
            label_type: None,
        }
    }
}

/// A text paragraph, corresponding to the HTML tag <p>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockparagraph).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockParagraph {
    /// Text of the block
    pub text: RichText,
}

impl InputRichBlockParagraph {
    /// Creates a new `InputRichBlockParagraph`.
    pub fn new<T>(text: T) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into() }
    }
}

/// A section heading, corresponding to the HTML tags <h1>, <h2>, <h3>, <h4>,
/// <h5>, or <h6>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocksectionheading).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockSectionHeading {
    /// Text of the block
    pub text: RichText,

    /// Relative size of the text font; 1-6, 1 is the largest, 6 is the smallest
    pub size: u8,
}

impl InputRichBlockSectionHeading {
    /// Creates a new `InputRichBlockSectionHeading`.
    pub fn new<T>(text: T, size: u8) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into(), size }
    }
}

/// A preformatted text block, corresponding to the nested HTML tags <pre> and
/// <code>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockpreformatted).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPreformatted {
    /// Text of the block
    pub text: RichText,

    /// The programming language of the text
    pub language: Option<String>,
}

impl InputRichBlockPreformatted {
    /// Creates a new `InputRichBlockPreformatted`.
    pub fn new<T>(text: T) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into(), language: None }
    }
}

/// A footer, corresponding to the HTML tag <footer>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockfooter).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockFooter {
    /// Text of the block
    pub text: RichText,
}

impl InputRichBlockFooter {
    /// Creates a new `InputRichBlockFooter`.
    pub fn new<T>(text: T) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into() }
    }
}

/// A divider, corresponding to the HTML tag <hr/>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockdivider).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDivider {}

/// A block with a mathematical expression in LaTeX format, corresponding to the
/// custom HTML tag <tg-math-block>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockMathematicalExpression {
    /// The mathematical expression in LaTeX format
    pub expression: String,
}

impl InputRichBlockMathematicalExpression {
    /// Creates a new `InputRichBlockMathematicalExpression`.
    pub fn new<T>(expression: T) -> Self
    where
        T: Into<String>,
    {
        Self { expression: expression.into() }
    }
}

/// A block with an anchor, corresponding to the HTML tag <a> with the attribute
/// name.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockanchor).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAnchor {
    /// The name of the anchor
    pub name: String,
}

impl InputRichBlockAnchor {
    /// Creates a new `InputRichBlockAnchor`.
    pub fn new<T>(name: T) -> Self
    where
        T: Into<String>,
    {
        Self { name: name.into() }
    }
}

/// A list of blocks, corresponding to the HTML tag <ul> or <ol> with multiple
/// nested tags <li>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocklist).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockList {
    /// Items of the list
    pub items: Vec<InputRichBlockListItem>,
}

impl InputRichBlockList {
    /// Creates a new `InputRichBlockList`.
    pub fn new<T>(items: T) -> Self
    where
        T: IntoIterator<Item = InputRichBlockListItem>,
    {
        Self { items: items.into_iter().collect() }
    }
}

/// A block quotation, corresponding to the HTML tag <blockquote>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockBlockQuotation {
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,

    /// Credit of the block
    pub credit: Option<RichText>,
}

impl InputRichBlockBlockQuotation {
    /// Creates a new `InputRichBlockBlockQuotation`.
    pub fn new<T>(blocks: T) -> Self
    where
        T: IntoIterator<Item = InputRichBlock>,
    {
        Self { blocks: blocks.into_iter().collect(), credit: None }
    }
}

/// A block quotation, corresponding to the HTML tag <blockquote> with the
/// custom attribute "expandable".
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockExpandableBlockQuotation {
    /// Content of the block
    pub blocks: Vec<InputRichBlock>,

    /// Credit of the block
    pub credit: Option<RichText>,
}

impl InputRichBlockExpandableBlockQuotation {
    /// Creates a new `InputRichBlockExpandableBlockQuotation`.
    pub fn new<T>(blocks: T) -> Self
    where
        T: IntoIterator<Item = InputRichBlock>,
    {
        Self { blocks: blocks.into_iter().collect(), credit: None }
    }
}

/// A quotation with centered text, loosely corresponding to the HTML tag
/// <aside>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockpullquotation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPullQuotation {
    /// Text of the block
    pub text: RichText,

    /// Credit of the block
    pub credit: Option<RichText>,
}

impl InputRichBlockPullQuotation {
    /// Creates a new `InputRichBlockPullQuotation`.
    pub fn new<T>(text: T) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into(), credit: None }
    }
}

/// A collage, corresponding to the custom HTML tag <tg-collage>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockcollage).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockCollage {
    /// Elements of the collage
    pub blocks: Vec<InputRichBlock>,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockCollage {
    /// Creates a new `InputRichBlockCollage`.
    pub fn new<T>(blocks: T) -> Self
    where
        T: IntoIterator<Item = InputRichBlock>,
    {
        Self { blocks: blocks.into_iter().collect(), caption: None }
    }
}

/// A slideshow, corresponding to the custom HTML tag <tg-slideshow>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockslideshow).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockSlideshow {
    /// Elements of the slideshow
    pub blocks: Vec<InputRichBlock>,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockSlideshow {
    /// Creates a new `InputRichBlockSlideshow`.
    pub fn new<T>(blocks: T) -> Self
    where
        T: IntoIterator<Item = InputRichBlock>,
    {
        Self { blocks: blocks.into_iter().collect(), caption: None }
    }
}

/// A table, corresponding to the HTML tag <table>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblocktable).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockTable {
    /// Cells of the table
    pub cells: Vec<Vec<RichBlockTableCell>>,

    /// Pass True if the table has borders
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_bordered: bool,

    /// Pass True if the table is striped
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_striped: bool,

    /// Pass True if table cells must have smaller indents
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_compact: bool,

    /// Caption of the table
    pub caption: Option<RichText>,
}

impl InputRichBlockTable {
    /// Creates a new `InputRichBlockTable`.
    pub fn new(cells: Vec<Vec<RichBlockTableCell>>) -> Self {
        Self { cells, is_bordered: false, is_striped: false, is_compact: false, caption: None }
    }
}

/// An expandable block for details disclosure, corresponding to the HTML tag
/// <details>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockdetails).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDetails {
    /// Always shown summary of the block
    pub summary: RichText,

    /// Content of the block
    pub blocks: Vec<InputRichBlock>,

    /// Pass True if the content of the block is visible by default
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub is_open: bool,
}

impl InputRichBlockDetails {
    /// Creates a new `InputRichBlockDetails`.
    pub fn new<T, S>(summary: T, blocks: S) -> Self
    where
        T: Into<RichText>,
        S: IntoIterator<Item = InputRichBlock>,
    {
        Self { summary: summary.into(), blocks: blocks.into_iter().collect(), is_open: false }
    }
}

/// A block with a map, corresponding to the custom HTML tag <tg-map>. The map's
/// width and height must not exceed 10000 in total. The width and height ratio
/// must be at most 20.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockmap).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockMap {
    /// Location of the center of the map
    pub location: Location,

    /// Map zoom level; 0-24
    pub zoom: Option<u8>,

    /// Map width; 0-10000
    pub width: Option<u32>,

    /// Map height; 0-10000
    pub height: Option<u32>,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockMap {
    /// Creates a new `InputRichBlockMap`.
    pub fn new(location: Location) -> Self {
        Self { location, zoom: None, width: None, height: None, caption: None }
    }
}

/// A block containing a list of buttons that are shown in one row,
/// corresponding to the custom HTML tag <tg-button-row>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockbuttons).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockButtons {
    /// List of 1-8 buttons to send
    pub buttons: Vec<RichMessageButton>,

    /// Horizontal alignment of the buttons. Currently, must be one of “left”,
    /// “center”, or “right”.
    pub align: Option<RichBlockAlign>,
}

impl InputRichBlockButtons {
    /// Creates a new `InputRichBlockButtons`.
    pub fn new<T>(buttons: T) -> Self
    where
        T: IntoIterator<Item = RichMessageButton>,
    {
        Self { buttons: buttons.into_iter().collect(), align: None }
    }
}

/// A block with an animation, corresponding to the HTML tag <video>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockanimation).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAnimation {
    /// The animation. Caption is ignored.
    #[serde(serialize_with = "serialize_animation")]
    pub animation: InputMediaAnimation,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockAnimation {
    /// Creates a new `InputRichBlockAnimation`.
    pub fn new(animation: InputMediaAnimation) -> Self {
        Self { animation, caption: None }
    }
}

/// A block with a music file, corresponding to the HTML tag <audio>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockaudio).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockAudio {
    /// The audio. Caption is ignored.
    #[serde(serialize_with = "serialize_audio")]
    pub audio: InputMediaAudio,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockAudio {
    /// Creates a new `InputRichBlockAudio`.
    pub fn new(audio: InputMediaAudio) -> Self {
        Self { audio, caption: None }
    }
}

/// A block with a general file, corresponding to the custom HTML tag
/// <tg-document>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockdocument).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockDocument {
    /// The document. Caption is ignored.
    #[serde(serialize_with = "serialize_document")]
    pub document: InputMediaDocument,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockDocument {
    /// Creates a new `InputRichBlockDocument`.
    pub fn new(document: InputMediaDocument) -> Self {
        Self { document, caption: None }
    }
}

/// A block with a photo, corresponding to the HTML tag <img>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockphoto).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockPhoto {
    /// The photo. Caption is ignored.
    #[serde(serialize_with = "serialize_photo")]
    pub photo: InputMediaPhoto,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockPhoto {
    /// Creates a new `InputRichBlockPhoto`.
    pub fn new(photo: InputMediaPhoto) -> Self {
        Self { photo, caption: None }
    }
}

/// A block with a video, corresponding to the HTML tag <video>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockvideo).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockVideo {
    /// The video. Caption is ignored.
    #[serde(serialize_with = "serialize_video")]
    pub video: InputMediaVideo,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockVideo {
    /// Creates a new `InputRichBlockVideo`.
    pub fn new(video: InputMediaVideo) -> Self {
        Self { video, caption: None }
    }
}

/// A block with a voice note, corresponding to the HTML tag <audio>.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockvoicenote).
#[serde_with::skip_serializing_none]
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockVoiceNote {
    /// The voice note. Caption is ignored.
    #[serde(serialize_with = "serialize_voice_note")]
    pub voice_note: InputMediaVoiceNote,

    /// Caption of the block
    pub caption: Option<RichBlockCaption>,
}

impl InputRichBlockVoiceNote {
    /// Creates a new `InputRichBlockVoiceNote`.
    pub fn new(voice_note: InputMediaVoiceNote) -> Self {
        Self { voice_note, caption: None }
    }
}

/// A block with a “Thinking…” placeholder, corresponding to the custom HTML tag
/// <tg-thinking>. The block may be used only in sendRichMessageDraft;
/// therefore, it can't be received in messages. See
/// https://t.me/addemoji/AIActions for examples of custom emoji that are
/// recommended for usage in the block.
///
/// [The official docs](https://core.telegram.org/bots/api#inputrichblockthinking).
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
pub struct InputRichBlockThinking {
    /// Text of the block. See https://t.me/addemoji/AIActions for examples of
    /// custom emoji that are recommended for usage in the block.
    pub text: RichText,
}

impl InputRichBlockThinking {
    /// Creates a new `InputRichBlockThinking`.
    pub fn new<T>(text: T) -> Self
    where
        T: Into<RichText>,
    {
        Self { text: text.into() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{FileId, RichBlockVerticalAlign, RichMessageButtonKind, Seconds};

    fn file(id: &str) -> InputFile {
        InputFile::file_id(FileId(id.to_owned()))
    }

    fn text_block(text: &str) -> InputRichBlock {
        InputRichBlockParagraph::new(text).into()
    }

    fn photo_block(id: &str) -> InputRichBlock {
        InputRichBlockPhoto::new(InputMediaPhoto::new(file(id))).into()
    }

    fn caption(text: &str) -> RichBlockCaption {
        RichBlockCaption { text: text.into(), credit: None }
    }

    /// Checks that `block` is serialized to exactly `json`.
    fn check(block: impl Into<InputRichBlock>, json: &str) {
        let expected: serde_json::Value = serde_json::from_str(json).unwrap();
        assert_eq!(serde_json::to_value(block.into()).unwrap(), expected);
    }

    #[test]
    fn paragraph() {
        let block = InputRichBlockParagraph::new("Hello");
        check(block, r#"{"type": "paragraph", "text": "Hello"}"#);
    }

    #[test]
    fn section_heading() {
        let block = InputRichBlockSectionHeading::new("Title", 2);
        check(block, r#"{"type": "heading", "text": "Title", "size": 2}"#);
    }

    #[test]
    fn preformatted() {
        let block = InputRichBlockPreformatted {
            language: Some("rust".to_owned()),
            ..InputRichBlockPreformatted::new("fn main() {}")
        };
        check(block, r#"{"type": "pre", "text": "fn main() {}", "language": "rust"}"#);
    }

    #[test]
    fn footer() {
        let block = InputRichBlockFooter::new("The end");
        check(block, r#"{"type": "footer", "text": "The end"}"#);
    }

    #[test]
    fn divider() {
        let block = InputRichBlockDivider {};
        check(block, r#"{"type": "divider"}"#);
    }

    #[test]
    fn mathematical_expression() {
        let block = InputRichBlockMathematicalExpression::new("a^2");
        check(block, r#"{"type": "mathematical_expression", "expression": "a^2"}"#);
    }

    #[test]
    fn anchor() {
        let block = InputRichBlockAnchor::new("top");
        check(block, r#"{"type": "anchor", "name": "top"}"#);
    }

    #[test]
    fn list() {
        let block = InputRichBlockList::new([
            InputRichBlockListItem {
                value: Some(3),
                label_type: Some(RichBlockListItemLabelType::UppercaseRoman),
                ..InputRichBlockListItem::new([text_block("first")])
            },
            InputRichBlockListItem {
                has_checkbox: true,
                is_checked: true,
                ..InputRichBlockListItem::new([])
            },
        ]);
        check(
            block,
            r#"{"type": "list", "items": [{"blocks": [{"type": "paragraph", "text": "first"}], "value": 3, "type": "I"}, {"blocks": [], "has_checkbox": true, "is_checked": true}]}"#,
        );
    }

    #[test]
    fn block_quotation() {
        let block = InputRichBlockBlockQuotation {
            credit: Some("Author".into()),
            ..InputRichBlockBlockQuotation::new([text_block("quote")])
        };
        check(
            block,
            r#"{"type": "blockquote", "blocks": [{"type": "paragraph", "text": "quote"}], "credit": "Author"}"#,
        );
    }

    #[test]
    fn expandable_block_quotation() {
        let block = InputRichBlockExpandableBlockQuotation::new([text_block("long")]);
        check(
            block,
            r#"{"type": "expandable_blockquote", "blocks": [{"type": "paragraph", "text": "long"}]}"#,
        );
    }

    #[test]
    fn pull_quotation() {
        let block = InputRichBlockPullQuotation {
            credit: Some("Author".into()),
            ..InputRichBlockPullQuotation::new("centered")
        };
        check(block, r#"{"type": "pullquote", "text": "centered", "credit": "Author"}"#);
    }

    #[test]
    fn collage() {
        let block = InputRichBlockCollage {
            caption: Some(caption("Collage")),
            ..InputRichBlockCollage::new([photo_block("p1")])
        };
        check(
            block,
            r#"{"type": "collage", "blocks": [{"type": "photo", "photo": {"type": "photo", "media": "p1"}}], "caption": {"text": "Collage"}}"#,
        );
    }

    #[test]
    fn slideshow() {
        let block = InputRichBlockSlideshow::new([photo_block("p1"), photo_block("p2")]);
        check(
            block,
            r#"{"type": "slideshow", "blocks": [{"type": "photo", "photo": {"type": "photo", "media": "p1"}}, {"type": "photo", "photo": {"type": "photo", "media": "p2"}}]}"#,
        );
    }

    #[test]
    fn table() {
        let block = InputRichBlockTable {
            is_bordered: true,
            is_striped: true,
            is_compact: true,
            caption: Some("Table 1".into()),
            ..InputRichBlockTable::new(vec![vec![RichBlockTableCell {
                text: Some("Name".into()),
                is_header: true,
                colspan: Some(2),
                rowspan: None,
                align: RichBlockAlign::Center,
                valign: RichBlockVerticalAlign::Middle,
            }]])
        };
        check(
            block,
            r#"{"type": "table", "cells": [[{"text": "Name", "is_header": true, "colspan": 2, "align": "center", "valign": "middle"}]], "is_bordered": true, "is_striped": true, "is_compact": true, "caption": "Table 1"}"#,
        );
    }

    #[test]
    fn details() {
        let block = InputRichBlockDetails {
            is_open: true,
            ..InputRichBlockDetails::new("More", [text_block("hidden")])
        };
        check(
            block,
            r#"{"type": "details", "summary": "More", "blocks": [{"type": "paragraph", "text": "hidden"}], "is_open": true}"#,
        );
    }

    #[test]
    fn map() {
        let block = InputRichBlockMap {
            zoom: Some(12),
            width: Some(600),
            height: Some(400),
            caption: Some(caption("London")),
            ..InputRichBlockMap::new(Location {
                latitude: 51.5,
                longitude: -0.25,
                horizontal_accuracy: None,
                live_period: None,
                heading: None,
                proximity_alert_radius: None,
            })
        };
        check(
            block,
            r#"{"type": "map", "location": {"latitude": 51.5, "longitude": -0.25}, "zoom": 12, "width": 600, "height": 400, "caption": {"text": "London"}}"#,
        );
    }

    #[test]
    fn buttons() {
        let block = InputRichBlockButtons {
            align: Some(RichBlockAlign::Right),
            ..InputRichBlockButtons::new([RichMessageButton::new(
                "Yes",
                RichMessageButtonKind::CallbackData("yes".to_owned()),
            )])
        };
        check(
            block,
            r#"{"type": "buttons", "buttons": [{"text": "Yes", "callback_data": "yes"}], "align": "right"}"#,
        );
    }

    #[test]
    fn animation() {
        let block = InputRichBlockAnimation {
            caption: Some(caption("GIF")),
            ..InputRichBlockAnimation::new(InputMediaAnimation::new(file("a1")).spoiler())
        };
        check(
            block,
            r#"{"type": "animation", "animation": {"type": "animation", "media": "a1", "has_spoiler": true}, "caption": {"text": "GIF"}}"#,
        );
    }

    #[test]
    fn audio() {
        let block = InputRichBlockAudio::new(InputMediaAudio::new(file("m1")).title("Song"));
        check(
            block,
            r#"{"type": "audio", "audio": {"type": "audio", "media": "m1", "title": "Song"}}"#,
        );
    }

    #[test]
    fn document() {
        let block = InputRichBlockDocument::new(InputMediaDocument::new(file("d1")));
        check(block, r#"{"type": "document", "document": {"type": "document", "media": "d1"}}"#);
    }

    #[test]
    fn photo() {
        let block = InputRichBlockPhoto {
            caption: Some(caption("Photo")),
            ..InputRichBlockPhoto::new(InputMediaPhoto::new(file("p1")).spoiler())
        };
        check(
            block,
            r#"{"type": "photo", "photo": {"type": "photo", "media": "p1", "has_spoiler": true}, "caption": {"text": "Photo"}}"#,
        );
    }

    #[test]
    fn video() {
        let block =
            InputRichBlockVideo::new(InputMediaVideo::new(file("v1")).supports_streaming(true));
        check(
            block,
            r#"{"type": "video", "video": {"type": "video", "media": "v1", "supports_streaming": true}}"#,
        );
    }

    #[test]
    fn voice_note() {
        let block = InputRichBlockVoiceNote::new(
            InputMediaVoiceNote::new(file("o1")).duration(Seconds::from_seconds(5)),
        );
        check(
            block,
            r#"{"type": "voice_note", "voice_note": {"type": "voice_note", "media": "o1", "duration": 5}}"#,
        );
    }

    #[test]
    fn thinking() {
        let block = InputRichBlockThinking::new("Thinking…");
        check(block, r#"{"type": "thinking", "text": "Thinking…"}"#);
    }

    #[test]
    fn rich_message_from_blocks() {
        let message = InputRichMessage::blocks([text_block("Hello")]).rtl();

        assert_eq!(
            serde_json::to_value(&message).unwrap(),
            serde_json::json!({
                "blocks": [{"type": "paragraph", "text": "Hello"}],
                "is_rtl": true
            })
        );
    }

    #[test]
    fn rich_message_from_html() {
        let message = InputRichMessage::html("<p>Hello</p>").skip_entity_detection();

        assert_eq!(
            serde_json::to_value(&message).unwrap(),
            serde_json::json!({"html": "<p>Hello</p>", "skip_entity_detection": true})
        );
    }

    #[test]
    fn rich_message_from_markdown_with_media() {
        let message = InputRichMessage::markdown("![photo](tg://photo?id=cat)").media([
            InputRichMessageMedia::new("cat", InputMediaPhoto::new(file("p1"))),
            InputRichMessageMedia::new("voice", InputMediaVoiceNote::new(file("o1"))),
        ]);

        assert_eq!(
            serde_json::to_value(&message).unwrap(),
            serde_json::json!({
                "markdown": "![photo](tg://photo?id=cat)",
                "media": [
                    {"id": "cat", "media": {"type": "photo", "media": "p1"}},
                    {"id": "voice", "media": {"type": "voice_note", "media": "o1"}}
                ]
            })
        );
    }

    #[test]
    fn input_media_voice_note() {
        let media = InputMediaVoiceNote::new(file("o1"))
            .caption("Listen")
            .duration(Seconds::from_seconds(7));

        assert_eq!(
            serde_json::to_value(&media).unwrap(),
            serde_json::json!({"media": "o1", "caption": "Listen", "duration": 7})
        );
    }

    #[test]
    fn files_are_collected_from_nested_blocks() {
        let video = InputMediaVideo::new(file("v1")).thumbnail(file("t1")).cover(file("c1"));
        let mut message = InputRichMessage::blocks([
            text_block("no files"),
            photo_block("p1"),
            InputRichBlockCollage::new([photo_block("p2"), InputRichBlockVideo::new(video).into()])
                .into(),
            InputRichBlockList::new([InputRichBlockListItem::new([InputRichBlockDetails::new(
                "More",
                [InputRichBlockDocument::new(InputMediaDocument::new(file("d1"))).into()],
            )
            .into()])])
            .into(),
        ])
        .media([InputRichMessageMedia::new("a", InputMediaAudio::new(file("m1")))]);

        assert_eq!(message.files().len(), 7);
        assert_eq!(message.files_mut().len(), 7);
        assert!(InputRichMessage::html("<p>x</p>").files().is_empty());
    }

    #[test]
    fn uploaded_files_are_attached_by_the_same_id() {
        let upload = InputFile::memory(&b"picture"[..]);
        let message =
            InputRichMessage::blocks([InputRichBlockSlideshow::new([InputRichBlockPhoto::new(
                InputMediaPhoto::new(upload),
            )
            .into()])
            .into()]);

        let files = message.files();
        assert_eq!(files.len(), 1);
        assert!(files[0].needs_attach());

        let json = serde_json::to_value(&message).unwrap();
        let attached = json["blocks"][0]["blocks"][0]["photo"]["media"].as_str().unwrap();
        assert_eq!(attached, format!("attach://{}", files[0].id()));
    }

    #[test]
    fn send_rich_message_draft_serializes() {
        use crate::{
            payloads::{SendRichMessageDraft, SendRichMessageDraftSetters},
            types::ChatId,
        };

        let rich_message =
            InputRichMessage::blocks([InputRichBlockThinking::new("Thinking…").into()]);
        let payload = SendRichMessageDraft::new(ChatId(1), 2, rich_message).can_stop(true);

        assert_eq!(
            serde_json::to_value(&payload).unwrap(),
            serde_json::json!({
                "chat_id": 1,
                "draft_id": 2,
                "rich_message": {"blocks": [{"type": "thinking", "text": "Thinking…"}]},
                "can_stop": true
            })
        );
    }

    #[test]
    fn send_rich_message_serializes() {
        use crate::{
            payloads::{SendRichMessage, SendRichMessageSetters},
            types::ChatId,
        };

        let payload = SendRichMessage::new(ChatId(1), InputRichMessage::html("<p>Hi</p>"))
            .disable_notification(true);

        assert_eq!(
            serde_json::to_value(&payload).unwrap(),
            serde_json::json!({
                "chat_id": 1,
                "rich_message": {"html": "<p>Hi</p>"},
                "disable_notification": true
            })
        );
    }
}
