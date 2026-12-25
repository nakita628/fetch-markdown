//! An HTML document as the renderer reads it.

use crate::element::Element;

/// The attributes Markdown has a use for, as they are written in the document.
#[derive(Clone, Copy, Debug, Default)]
pub struct Attributes<'a> {
    pub alt: Option<&'a str>,
    pub class: Option<&'a str>,
    pub href: Option<&'a str>,
    pub src: Option<&'a str>,
    pub start: Option<&'a str>,
    pub title: Option<&'a str>,
}

/// What a node is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Element(Element),
}

/// Where the attributes of a node are when it has none.
pub const NO_ATTRIBUTES: usize = usize::MAX;

/// A piece of text or an element.
#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub kind: Kind,
    /// The node after its last descendant: its next sibling, where there is one.
    pub end: usize,
    /// Where its text starts in the text of the document.
    pub text: usize,
    /// Where its attributes are, or [`NO_ATTRIBUTES`].
    pub attributes: usize,
    /// Whether an element below it counts as content without any text: an image, a table, a link.
    pub holds_content: bool,
}

impl Node {
    /// A node whose text starts at an offset, with nothing in it so far.
    pub const fn new(kind: Kind, text: usize) -> Self {
        Self { kind, end: 0, text, attributes: NO_ATTRIBUTES, holds_content: false }
    }
}

/// A document, flat: its nodes in the order they open, and all of its text in one string.
///
/// The descendants of a node are the nodes between it and its `end`, and its text is the text
/// between where it starts and where the node at its `end` does. Neither has to be gathered.
#[derive(Debug, Default)]
pub struct Document<'a> {
    /// The first node is the root, which stands for the document itself.
    pub nodes: Vec<Node>,
    /// The text, white space collapsed. Outside of code it is escaped for Markdown already,
    /// but for what [`crate::characters::leading_escape`] looks at.
    pub text: String,
    pub attributes: Vec<Attributes<'a>>,
}

impl<'a> Document<'a> {
    /// The node with an index.
    pub fn node(&self, index: usize) -> Option<&Node> {
        self.nodes.get(index)
    }

    /// The text of a node and of everything below it.
    pub fn text_of(&self, node: &Node) -> &str {
        let end = self.nodes.get(node.end).map_or(self.text.len(), |next| next.text);
        self.text.get(node.text..end).unwrap_or_default()
    }

    /// The attributes of a node.
    pub fn attributes_of(&self, node: &Node) -> Attributes<'a> {
        self.attributes.get(node.attributes).copied().unwrap_or_default()
    }
}
