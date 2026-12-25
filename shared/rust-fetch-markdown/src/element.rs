//! What the converter knows about each HTML element.

/// What Markdown makes of an element.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    /// Nothing of its own: only its content is written.
    Plain,
    /// `h1` to `h6`
    Heading(u8),
    /// `blockquote`
    Quote,
    /// `ul`
    BulletList,
    /// `ol`
    NumberedList,
    /// `li`
    Item,
    /// `pre`
    Preformatted,
    /// `code`
    Code,
    /// `hr`
    ThematicBreak,
    /// `br`
    LineBreak,
    /// `a`
    Link,
    /// `img`
    Image,
    /// `em` and `i`
    Emphasis,
    /// `strong` and `b`
    Strong,
    /// `script`, whose content is not HTML
    Script,
    /// `style`, whose content is not HTML
    Style,
    /// `noscript`
    NoScript,
}

/// An element: what it is, and how it behaves in the text around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Element {
    /// What Markdown makes of it.
    pub tag: Tag,
    /// It stands on lines of its own.
    pub block: bool,
    /// It has no content and no end tag.
    pub void: bool,
    /// It is kept even with nothing in it.
    pub kept_empty: bool,
}

impl Element {
    /// An element in the flow of the text that nothing is known about.
    pub const UNKNOWN: Self = Self::inline(Tag::Plain);

    const fn inline(tag: Tag) -> Self {
        Self { tag, block: false, void: false, kept_empty: false }
    }

    const fn block(tag: Tag) -> Self {
        Self { block: true, ..Self::inline(tag) }
    }

    const fn void(self) -> Self {
        Self { void: true, ..self }
    }

    const fn kept_empty(self) -> Self {
        Self { kept_empty: true, ..self }
    }

    /// The element with a name, in any case.
    pub fn named(name: &str) -> Self {
        // No name that means anything is longer than `blockquote` and `figcaption`.
        let mut buffer = [0_u8; 10];
        let Some(lower) = buffer.get_mut(..name.len()) else {
            return Self::UNKNOWN;
        };
        lower.copy_from_slice(name.as_bytes());
        lower.make_ascii_lowercase();

        match &*lower {
            b"a" => Self::inline(Tag::Link).kept_empty(),
            b"b" | b"strong" => Self::inline(Tag::Strong),
            b"i" | b"em" => Self::inline(Tag::Emphasis),
            b"code" => Self::inline(Tag::Code),
            b"br" => Self::inline(Tag::LineBreak).void(),
            b"img" => Self::inline(Tag::Image).void(),
            b"h1" => Self::block(Tag::Heading(1)),
            b"h2" => Self::block(Tag::Heading(2)),
            b"h3" => Self::block(Tag::Heading(3)),
            b"h4" => Self::block(Tag::Heading(4)),
            b"h5" => Self::block(Tag::Heading(5)),
            b"h6" => Self::block(Tag::Heading(6)),
            b"hr" => Self::block(Tag::ThematicBreak).void(),
            b"li" => Self::block(Tag::Item),
            b"ol" => Self::block(Tag::NumberedList),
            b"ul" => Self::block(Tag::BulletList),
            b"pre" => Self::block(Tag::Preformatted),
            b"blockquote" => Self::block(Tag::Quote),
            b"script" => Self::inline(Tag::Script).kept_empty(),
            b"style" => Self::inline(Tag::Style),
            b"noscript" => Self::block(Tag::NoScript),
            b"audio" | b"table" | b"tbody" | b"td" | b"tfoot" | b"th" | b"thead" => {
                Self::block(Tag::Plain).kept_empty()
            }
            b"iframe" | b"video" => Self::inline(Tag::Plain).kept_empty(),
            b"address" | b"article" | b"aside" | b"body" | b"canvas" | b"center" | b"dd"
            | b"dir" | b"div" | b"dl" | b"dt" | b"fieldset" | b"figcaption" | b"figure"
            | b"footer" | b"form" | b"frameset" | b"header" | b"hgroup" | b"html" | b"isindex"
            | b"main" | b"menu" | b"nav" | b"noframes" | b"output" | b"p" | b"section" | b"tr" => {
                Self::block(Tag::Plain)
            }
            b"area" | b"base" | b"col" | b"command" | b"embed" | b"input" | b"keygen" | b"link"
            | b"meta" | b"param" | b"source" | b"track" | b"wbr" => Self::inline(Tag::Plain).void(),
            _ => Self::UNKNOWN,
        }
    }

    /// Whether nothing of the element is written, its content included.
    pub const fn is_removed(self) -> bool {
        matches!(self.tag, Tag::Script | Tag::Style | Tag::NoScript)
    }

    /// The end tag that alone ends the element, when its content is not HTML.
    pub const fn raw_text_end(self) -> Option<&'static str> {
        match self.tag {
            Tag::Script => Some("</script>"),
            Tag::Style => Some("</style>"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_read_in_any_case() {
        assert_eq!(Element::named("BlockQuote").tag, Tag::Quote);
        assert_eq!(Element::named("H3"), Element::named("h3"));
    }

    #[test]
    fn other_names_are_inline() {
        for name in ["span", "my-element", "figcaptions", "a-name-longer-than-any", ""] {
            assert_eq!(Element::named(name), Element::UNKNOWN, "{name:?}");
        }
    }
}
