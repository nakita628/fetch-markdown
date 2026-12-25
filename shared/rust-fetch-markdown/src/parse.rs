//! From HTML to a [`Document`], in one pass from front to back.

use memchr::memchr;
use memchr::memmem;

use crate::characters::{COLLAPSIBLE, is_collapsible, is_markup, is_space};
use crate::document::{Attributes, Document, Kind, Node};
use crate::element::{Element, Tag};
use crate::reference;

/// How deep elements nest. Chrome stops at the same depth: a document that goes deeper is broken or
/// hostile, and every level of a list or a quote is written again on each line inside of it.
const MAX_DEPTH: usize = 512;

/// Reads a document.
pub fn parse(html: &str, preformatted_code: bool) -> Document<'_> {
    let mut parser = Parser {
        rest: html,
        comment_end: memmem::Finder::new("-->"),
        end_tag: memmem::Finder::new("</"),
        missing_end_tags: Vec::new(),
        builder: Builder::new(html.len(), preformatted_code),
    };
    while let Some(byte) = parser.rest.as_bytes().first() {
        if *byte == b'<' {
            parser.markup();
        } else {
            parser.text();
        }
    }
    parser.builder.finish()
}

/// What is left of the document, and what has been made of the rest.
struct Parser<'a> {
    rest: &'a str,
    comment_end: memmem::Finder<'static>,
    end_tag: memmem::Finder<'static>,
    /// The end tags that are known not to come up any more.
    missing_end_tags: Vec<&'static str>,
    builder: Builder<'a>,
}

impl<'a> Parser<'a> {
    /// Moves on by a number of bytes, and hands out what they were. Everything that is left when
    /// there is no number.
    fn take(&mut self, length: Option<usize>) -> &'a str {
        let (taken, rest) =
            length.and_then(|at| self.rest.split_at_checked(at)).unwrap_or((self.rest, ""));
        self.rest = rest;
        taken
    }

    /// Moves past the next `end`, and hands out what stood before it.
    fn take_past(&mut self, end: u8) -> &'a str {
        let taken = self.take(memchr(end, self.rest.as_bytes()));
        self.skip(1);
        taken
    }

    fn skip(&mut self, length: usize) {
        self.rest = self.rest.get(length..).unwrap_or_default();
    }

    fn skip_space(&mut self) {
        self.rest = self.rest.trim_start_matches(is_space);
    }

    /// Reads what a `<` opens.
    fn markup(&mut self) {
        match self.rest.as_bytes().get(1) {
            Some(b'/') => {
                let tag = self.take_past(b'>');
                let name = tag.strip_prefix("</").unwrap_or_default();
                self.builder.close(name.trim_matches(is_space));
            }
            Some(byte) if byte.is_ascii_alphabetic() => self.open(),
            Some(b'!' | b'?') => {
                if let Some(comment) = self.rest.strip_prefix("<!--") {
                    self.rest = comment;
                    self.take(self.comment_end.find(comment.as_bytes()));
                    self.skip(3);
                } else {
                    self.take_past(b'>');
                }
            }
            // `a < b`: the sign itself.
            _ => self.text(),
        }
    }

    /// Reads text up to the next `<`. The first character is text whatever it is.
    fn text(&mut self) {
        let next = self.rest.as_bytes().get(1..).and_then(|rest| memchr(b'<', rest));
        let text = self.take(next.map(|at| at.saturating_add(1)));
        self.builder.text(text);
    }

    /// Reads a start tag, and the content after it when that is not HTML.
    fn open(&mut self) {
        self.skip(1);
        let is_name = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
        let name = self.take(self.rest.bytes().position(|byte| !is_name(byte)));
        let element = Element::named(name);
        let attributes = self.attributes(element.tag);
        self.builder.open(name, element, attributes);
        if let Some(end_tag) = element.raw_text_end() {
            self.raw_text(end_tag);
        }
    }

    /// Reads the attributes of a start tag, up to and past its end.
    fn attributes(&mut self, tag: Tag) -> Option<Attributes<'a>> {
        if !matches!(tag, Tag::Link | Tag::Image | Tag::Code | Tag::NumberedList) {
            while self.attribute().is_some() {}
            return None;
        }
        let mut attributes = Attributes::default();
        while let Some((name, value)) = self.attribute() {
            let attribute = match name.len() {
                3 if name.eq_ignore_ascii_case("alt") => &mut attributes.alt,
                3 if name.eq_ignore_ascii_case("src") => &mut attributes.src,
                4 if name.eq_ignore_ascii_case("href") => &mut attributes.href,
                5 if name.eq_ignore_ascii_case("class") => &mut attributes.class,
                5 if name.eq_ignore_ascii_case("start") => &mut attributes.start,
                5 if name.eq_ignore_ascii_case("title") => &mut attributes.title,
                _ => continue,
            };
            *attribute = Some(value);
        }
        Some(attributes)
    }

    /// Reads the next attribute: its name and its value. `None` past the end of the tag.
    fn attribute(&mut self) -> Option<(&'a str, &'a str)> {
        loop {
            self.skip_space();
            match self.rest.as_bytes().first()? {
                b'>' => {
                    self.skip(1);
                    return None;
                }
                b'/' if self.rest.starts_with("/>") => {
                    self.skip(2);
                    return None;
                }
                // Neither starts a name.
                b'/' | b'=' => self.skip(1),
                _ => break,
            }
        }
        let ends_name = |character| matches!(character, '=' | '/' | '>') || is_space(character);
        let name = self.take(self.rest.find(ends_name));
        self.skip_space();
        if !self.rest.starts_with('=') {
            return Some((name, ""));
        }
        self.skip(1);
        self.skip_space();
        let value = match self.rest.as_bytes().first() {
            Some(&quote @ (b'"' | b'\'')) => {
                self.skip(1);
                self.take_past(quote)
            }
            _ => self.take(self.rest.find(|character| character == '>' || is_space(character))),
        };
        Some((name, value))
    }

    /// Reads content that is not HTML up to its end tag. Where there is none, it is HTML after all.
    fn raw_text(&mut self, end_tag: &'static str) {
        if self.missing_end_tags.contains(&end_tag) {
            return;
        }
        let ends = |at: &usize| {
            self.rest
                .get(*at..at.saturating_add(end_tag.len()))
                .is_some_and(|tag| tag.eq_ignore_ascii_case(end_tag))
        };
        let Some(end) = self.end_tag.find_iter(self.rest.as_bytes()).find(ends) else {
            self.missing_end_tags.push(end_tag);
            return;
        };
        let text = self.take(Some(end));
        self.skip(end_tag.len());
        self.builder.raw_text(text);
        self.builder.close_last();
    }
}

/// An element whose end tag has not come up yet.
struct Open<'a> {
    name: &'a str,
    element: Element,
    node: usize,
}

/// What the line being written has on it so far, which decides whether a space may follow.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    /// Nothing: a space is dropped.
    Empty,
    /// Text, which the text of the document ends with: a space is dropped after another one.
    Text,
    /// Something that is not text, an image for one: a space stays.
    Object,
}

/// A document being put together, with its white space collapsed on the way.
///
/// A run of white space is one space, and none at all where a line starts or ends, or after a space
/// that is there already. That takes looking one piece of text back, over the elements between.
struct Builder<'a> {
    document: Document<'a>,
    open: Vec<Open<'a>>,
    /// How many elements are open past [`MAX_DEPTH`].
    too_deep: usize,
    preformatted_code: bool,
    /// How many of the open elements are `code`.
    code: usize,
    /// How many of the open elements keep white space as it is.
    preserving: usize,
    /// The last node is a piece of text that more text still belongs to.
    in_text: bool,
    line: Line,
}

impl<'a> Builder<'a> {
    /// `length` is that of the HTML, from which the size of the document is guessed.
    fn new(length: usize, preformatted_code: bool) -> Self {
        let mut document = Document {
            nodes: Vec::with_capacity(length / 32),
            text: String::with_capacity(length / 2),
            attributes: Vec::new(),
        };
        document.nodes.push(Node::new(Kind::Element(Element::UNKNOWN), 0));
        Self {
            document,
            open: Vec::with_capacity(32),
            too_deep: 0,
            preformatted_code,
            code: 0,
            preserving: 0,
            in_text: false,
            line: Line::Empty,
        }
    }

    /// Whether an element keeps the white space inside of it.
    fn preserves(&self, element: Element) -> bool {
        element.tag == Tag::Preformatted || (self.preformatted_code && element.tag == Tag::Code)
    }

    /// What the start or the end of an element does to the white space next to it.
    fn boundary(&mut self, element: Element) {
        self.in_text = false;
        if self.preserving > 0 {
            return;
        }
        if element.block || element.tag == Tag::LineBreak {
            self.end_line();
            self.line = Line::Empty;
        } else if element.void || self.preserves(element) {
            self.line = Line::Object;
        }
    }

    /// Takes back the space the line ends with.
    fn end_line(&mut self) {
        if self.line != Line::Text || !self.document.text.ends_with(' ') {
            return;
        }
        self.document.text.pop();
        // The elements that opened after the space open where it was.
        let end = self.document.text.len();
        for node in self.document.nodes.iter_mut().rev().take_while(|node| node.text > end) {
            node.text = end;
        }
    }

    /// Adds a node, and hands out where it is.
    fn add(&mut self, kind: Kind) -> usize {
        let index = self.document.nodes.len();
        let mut node = Node::new(kind, self.document.text.len());
        node.end = index.saturating_add(1);
        self.document.nodes.push(node);
        index
    }

    /// Marks the innermost open element as one with content.
    fn hold_content(&mut self) {
        let parent = self.open.last().map_or(0, |open| open.node);
        if let Some(parent) = self.document.nodes.get_mut(parent) {
            parent.holds_content = true;
        }
    }

    /// Opens an element.
    fn open(&mut self, name: &'a str, element: Element, attributes: Option<Attributes<'a>>) {
        self.boundary(element);
        let node = self.add(Kind::Element(element));
        if let Some(attributes) = attributes {
            if let Some(node) = self.document.nodes.get_mut(node) {
                node.attributes = self.document.attributes.len();
            }
            self.document.attributes.push(attributes);
        }
        if element.void {
            self.hold_content();
        } else if self.open.len() < MAX_DEPTH {
            self.code = self.code.saturating_add(usize::from(element.tag == Tag::Code));
            self.preserving = self.preserving.saturating_add(usize::from(self.preserves(element)));
            self.open.push(Open { name, element, node });
        } else {
            // It stays empty, and what it has in it comes after it.
            self.too_deep = self.too_deep.saturating_add(1);
        }
    }

    /// Closes the innermost open element with a name, and all that is open inside of it.
    fn close(&mut self, name: &str) {
        if self.too_deep > 0 {
            self.too_deep = self.too_deep.saturating_sub(1);
            let element = Element::named(name);
            self.boundary(element);
            self.add(Kind::Element(element));
            return;
        }
        let is_named = |open: &Open<'_>| open.name.eq_ignore_ascii_case(name);
        if let Some(depth) = self.open.iter().rposition(is_named) {
            while self.open.len() > depth {
                self.close_last();
            }
        }
    }

    /// Closes the innermost open element.
    fn close_last(&mut self) {
        if self.too_deep > 0 {
            self.too_deep = self.too_deep.saturating_sub(1);
            return;
        }
        let Some(Open { element, node, .. }) = self.open.pop() else {
            return;
        };
        self.code = self.code.saturating_sub(usize::from(element.tag == Tag::Code));
        self.preserving = self.preserving.saturating_sub(usize::from(self.preserves(element)));
        self.boundary(element);

        let end = self.document.nodes.len();
        let Some(node) = self.document.nodes.get_mut(node) else {
            return;
        };
        node.end = end;
        if node.holds_content || element.kept_empty {
            self.hold_content();
        }
    }

    /// Adds text as it is written in the document.
    fn text(&mut self, text: &str) {
        let mut rest = text;
        while !rest.is_empty() {
            let special = self.find_special(rest).unwrap_or(rest.len());
            let (plain, after) = rest.split_at_checked(special).unwrap_or((rest, ""));
            self.push(plain);
            let Some(byte) = after.as_bytes().first() else {
                return;
            };
            rest = if *byte == b'&' {
                if let Some((character, after)) = reference::decode_first(after) {
                    self.character(character);
                    after
                } else {
                    self.push("&");
                    after.get(1..).unwrap_or_default()
                }
            } else if is_collapsible(*byte) {
                self.space();
                after.trim_start_matches(COLLAPSIBLE)
            } else {
                let (markup, after) = after.split_at_checked(1).unwrap_or((after, ""));
                self.push("\\");
                self.push(markup);
                after
            };
        }
    }

    /// The first byte that is not just copied: a reference, white space there may be too much of,
    /// or a character that means something to Markdown.
    fn find_special(&self, text: &str) -> Option<usize> {
        let collapses = self.preserving == 0;
        let escapes = self.code == 0;
        // A single space between two words is just copied.
        let mut after_space = true;
        text.bytes().position(|byte| match byte {
            b'&' => true,
            b' ' => collapses && std::mem::replace(&mut after_space, true),
            b'\t' | b'\r' | b'\n' => collapses,
            _ => {
                after_space = false;
                escapes && is_markup(byte)
            }
        })
    }

    /// Adds the character a reference stands for.
    fn character(&mut self, character: char) {
        if self.preserving == 0 && COLLAPSIBLE.contains(&character) {
            self.space();
            return;
        }
        if self.code == 0 && u8::try_from(character).is_ok_and(is_markup) {
            self.push("\\");
        }
        self.push(character.encode_utf8(&mut [0; 4]));
    }

    /// Adds the space a run of white space collapses into, unless there is one already.
    fn space(&mut self) {
        let is_dropped = match self.line {
            Line::Empty => true,
            Line::Text => self.document.text.ends_with(' '),
            Line::Object => false,
        };
        if !is_dropped {
            self.push(" ");
        }
    }

    /// Adds text as it is.
    fn push(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        if !self.in_text {
            self.add(Kind::Text);
            self.in_text = true;
            if self.preserving == 0 {
                self.line = Line::Text;
            }
        }
        self.document.text.push_str(text);
    }

    /// Adds content that is not HTML. None of it is written, except in a code block, which repeats
    /// all of its text. Elsewhere only the white space it starts and ends with makes a difference,
    /// so a single letter stands for the rest.
    fn raw_text(&mut self, text: &str) {
        if self.preserving > 0 {
            self.push(text);
            return;
        }
        let after = text.trim_start_matches(is_space);
        self.text(text.strip_suffix(after).unwrap_or_default());
        if !after.is_empty() {
            self.push("x");
            let before = after.trim_end_matches(is_space);
            self.text(after.strip_prefix(before).unwrap_or_default());
        }
    }

    /// The document, with every element closed.
    fn finish(mut self) -> Document<'a> {
        while !self.open.is_empty() {
            self.close_last();
        }
        self.end_line();
        let end = self.document.nodes.len();
        if let Some(root) = self.document.nodes.first_mut() {
            root.end = end;
        }
        self.document
    }
}
