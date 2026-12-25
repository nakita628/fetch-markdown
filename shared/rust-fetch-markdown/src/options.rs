//! How the Markdown is written where Markdown leaves a choice.

/// How a heading is marked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeadingStyle {
    /// `# Heading`
    #[default]
    Atx,
    /// The first two levels underlined with `=` and `-`; the rest as [`HeadingStyle::Atx`].
    Setext,
}

/// What an item of an unordered list starts with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BulletListMarker {
    /// `*`
    #[default]
    Asterisk,
    /// `-`
    Hyphen,
    /// `+`
    Plus,
}

/// How a code block is set apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockStyle {
    /// Between two fences, with the language after the first.
    #[default]
    Fenced,
    /// Indented by four spaces.
    Indented,
}

/// What a fence is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fence {
    /// A run of backticks
    #[default]
    Backticks,
    /// `~~~`
    Tildes,
}

/// What stands on both sides of emphasised text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EmDelimiter {
    /// `_`
    #[default]
    Underscore,
    /// `*`
    Asterisk,
}

/// What stands on both sides of strongly emphasised text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StrongDelimiter {
    /// `**`
    #[default]
    Asterisks,
    /// `__`
    Underscores,
}

/// Where the address of a link is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkStyle {
    /// Right after its text.
    #[default]
    Inlined,
    /// In a list at the end of the document.
    Referenced,
}

/// How a link points to its address in the list at the end of the document.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkReferenceStyle {
    /// `[text][1]`
    #[default]
    Full,
    /// `[text][]`
    Collapsed,
    /// `[text]`
    Shortcut,
}

/// How the Markdown is written where Markdown leaves a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options<'a> {
    /// How a heading is marked.
    pub heading_style: HeadingStyle,
    /// What a thematic break is written as.
    pub hr: &'a str,
    /// What an item of an unordered list starts with.
    pub bullet_list_marker: BulletListMarker,
    /// How a code block is set apart.
    pub code_block_style: CodeBlockStyle,
    /// What a fence is made of.
    pub fence: Fence,
    /// What stands on both sides of emphasised text.
    pub em_delimiter: EmDelimiter,
    /// What stands on both sides of strongly emphasised text.
    pub strong_delimiter: StrongDelimiter,
    /// Where the address of a link is written.
    pub link_style: LinkStyle,
    /// How a link points to its address when that is written at the end of the document.
    pub link_reference_style: LinkReferenceStyle,
    /// What a line break is written as, before the new line itself.
    pub br: &'a str,
    /// Whether the white space of inline code is kept as it is.
    pub preformatted_code: bool,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Self {
            heading_style: HeadingStyle::default(),
            hr: "* * *",
            bullet_list_marker: BulletListMarker::default(),
            code_block_style: CodeBlockStyle::default(),
            fence: Fence::default(),
            em_delimiter: EmDelimiter::default(),
            strong_delimiter: StrongDelimiter::default(),
            link_style: LinkStyle::default(),
            link_reference_style: LinkReferenceStyle::default(),
            br: "  ",
            preformatted_code: false,
        }
    }
}
