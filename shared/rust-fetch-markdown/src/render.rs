//! From a [`Document`] to Markdown.

use memchr::memmem;

use crate::characters::{
    COLLAPSIBLE, after_line_end, after_line_feed, is_line_end, is_space, leading_escape,
};
use crate::document::{Document, Kind, Node};
use crate::element::{Element, Tag};
use crate::options::{
    BulletListMarker, CodeBlockStyle, EmDelimiter, Fence, HeadingStyle, LinkReferenceStyle,
    LinkStyle, Options, StrongDelimiter,
};
use crate::output::{Mark, Output, Skip};
use crate::reference::decode;

/// As many spaces as the longest marker of a list item takes: a number of 20 digits.
const SPACES: &str = "                        ";

/// The longest line under a heading. The line is as long as the heading, so without an end to it
/// headings inside of each other would double in length with every level.
const MAX_UNDERLINE: usize = 1_000;

/// Writes a document as Markdown.
pub fn render(document: &Document<'_>, options: &Options<'_>) -> String {
    let mut renderer = Renderer {
        document,
        options,
        output: Output::with_capacity(document.text.len().saturating_mul(2)),
        line_break: format!("{}\n", options.br),
        thematic_break: format!("\n\n{}\n\n", options.hr),
        references: Vec::new(),
    };
    if let Some(root) = document.node(0) {
        renderer.children(0, root, Tag::Plain, false);
    }
    if !renderer.references.is_empty() {
        let references = renderer.references.join("\n");
        renderer.output.piece(&format!("\n\n{references}\n\n"));
    }
    renderer.output.finish()
}

/// Where a node stands among the others.
#[derive(Clone, Copy)]
struct Place<'d> {
    /// The element it is in.
    parent: &'d Node,
    /// What that element is.
    parent_tag: Tag,
    /// The sibling before it.
    previous: Option<&'d Node>,
    /// The sibling after it.
    next: Option<&'d Node>,
    /// How many of the siblings before it are elements.
    position: usize,
    /// Whether it is somewhere inside of a `code`.
    in_code: bool,
}

/// The white space an element in the flow of the text starts and ends with. Markdown does not take
/// it inside of a delimiter (`** bold **`), so it is written on the outside.
#[derive(Clone, Copy)]
struct Flank<'d> {
    leading: &'d str,
    trailing: &'d str,
}

impl Flank<'_> {
    const fn is_empty(self) -> bool {
        self.leading.is_empty() && self.trailing.is_empty()
    }
}

struct Renderer<'d> {
    document: &'d Document<'d>,
    options: &'d Options<'d>,
    output: Output,
    line_break: String,
    thematic_break: String,
    /// The addresses of the links that are written at the end of the document.
    references: Vec<String>,
}

impl<'d> Renderer<'d> {
    /// Writes everything inside of an element.
    fn children(&mut self, index: usize, parent: &'d Node, parent_tag: Tag, in_code: bool) {
        let document = self.document;
        let sibling = |at: usize| if at < parent.end { document.node(at) } else { None };

        let mut previous = None;
        let mut position: usize = 0;
        let mut index = index.saturating_add(1);
        while let Some(node) = sibling(index) {
            match node.kind {
                Kind::Text => self.text(node, in_code),
                Kind::Element(element) => {
                    let next = sibling(node.end);
                    let place = Place { parent, parent_tag, previous, next, position, in_code };
                    self.element(index, node, element, place);
                    position = position.saturating_add(1);
                }
            }
            previous = Some(node);
            index = node.end;
        }
    }

    /// Writes a piece of text.
    fn text(&mut self, node: &Node, in_code: bool) {
        let text = self.document.text_of(node);
        let escape = if in_code { None } else { leading_escape(text) };
        if let Some((before, after)) = escape.and_then(|at| text.split_at_checked(at)) {
            self.output.begin(0);
            self.output.push(before);
            self.output.push("\\");
            self.output.end(after);
        } else {
            self.output.piece(text);
        }
    }

    /// Writes an element.
    fn element(&mut self, index: usize, node: &'d Node, element: Element, place: Place<'d>) {
        if element.is_removed() {
            self.output.newlines(0);
        } else if self.is_blank(node, element) {
            self.output.newlines(if element.block { 2 } else { 0 });
        } else {
            match element.tag {
                Tag::Heading(level) => self.heading(index, node, level, place),
                Tag::Quote => self.quote(index, node, place),
                Tag::BulletList | Tag::NumberedList => self.list(index, node, element.tag, place),
                Tag::Item => self.item(index, node, place),
                Tag::Preformatted => self.preformatted(index, node, place),
                Tag::ThematicBreak => self.output.piece(&self.thematic_break),
                Tag::LineBreak => self.output.piece(&self.line_break),
                Tag::Image => self.image(node),
                _ if element.block => self.block(index, node, element.tag, place, 2, 2),
                _ => self.inline(index, node, element, place),
            }
        }
    }

    /// Whether an element has nothing to show for itself.
    fn is_blank(&self, node: &Node, element: Element) -> bool {
        !element.void
            && !element.kept_empty
            && !node.holds_content
            && self.document.text_of(node).chars().all(is_space)
    }

    /// Writes an element that is its content, on lines of its own.
    fn block(
        &mut self,
        index: usize,
        node: &'d Node,
        tag: Tag,
        place: Place<'d>,
        leading: usize,
        trailing: usize,
    ) {
        let mark = self.output.open(leading);
        self.children(index, node, tag, place.in_code || tag == Tag::Code);
        self.output.close(mark, trailing);
    }

    fn heading(&mut self, index: usize, node: &'d Node, level: u8, place: Place<'d>) {
        let tag = Tag::Heading(level);
        if self.options.heading_style == HeadingStyle::Setext && level <= 2 {
            let mark = self.output.mark();
            let start = self.output.enter(Skip::Nothing);
            self.children(index, node, tag, place.in_code);
            self.output.leave();
            let content = self.output.since(start).to_owned();
            self.output.rewind(mark);
            // As long as the text is for JavaScript, which counts in UTF-16.
            let length = content.encode_utf16().take(MAX_UNDERLINE).count();
            let line = if level == 1 { "=" } else { "-" }.repeat(length);
            self.output.piece(&format!("\n\n{content}\n{line}\n\n"));
            return;
        }
        self.output.begin(2);
        self.output.push("######".get(..usize::from(level)).unwrap_or_default());
        self.output.push(" ");
        self.output.enter(Skip::Nothing);
        self.children(index, node, tag, place.in_code);
        self.output.end_with_newlines(2);
    }

    fn quote(&mut self, index: usize, node: &'d Node, place: Place<'d>) {
        self.output.begin(2);
        self.output.push("> ");
        let start = self.output.enter(Skip::Newlines);
        self.children(index, node, Tag::Quote, place.in_code);
        self.output.leave_lines();
        self.output.prefix_lines(start, after_line_end, "> ");
        self.output.end_with_newlines(2);
    }

    fn list(&mut self, index: usize, node: &'d Node, tag: Tag, place: Place<'d>) {
        // A list that ends the item it is in follows the text of the item without a blank line.
        let ends_item = place.parent_tag == Tag::Item && self.is_last_element(node, place.parent);
        let (leading, trailing) = if ends_item { (1, 0) } else { (2, 2) };
        self.block(index, node, tag, place, leading, trailing);
    }

    /// Whether no element comes after a node in its parent.
    fn is_last_element(&self, node: &Node, parent: &Node) -> bool {
        let mut index = node.end;
        while index < parent.end {
            match self.document.node(index) {
                Some(Node { kind: Kind::Text, end, .. }) => index = *end,
                _ => return false,
            }
        }
        true
    }

    fn item(&mut self, index: usize, node: &'d Node, place: Place<'d>) {
        self.output.begin(0);
        let width = if place.parent_tag == Tag::NumberedList {
            let start = self.document.attributes_of(place.parent).start;
            let start = start.map(decode).and_then(|start| integer(&start)).unwrap_or(1);
            let position = i64::try_from(place.position).unwrap_or(i64::MAX);
            let marker = format!("{}.  ", start.saturating_add(position));
            self.output.push(&marker);
            marker.len()
        } else {
            let marker = match self.options.bullet_list_marker {
                BulletListMarker::Asterisk => "*   ",
                BulletListMarker::Hyphen => "-   ",
                BulletListMarker::Plus => "+   ",
            };
            self.output.push(marker);
            marker.len()
        };
        let indent = SPACES.get(..width).unwrap_or(SPACES);

        let start = self.output.enter(Skip::Newlines);
        self.children(index, node, Tag::Item, place.in_code);
        let ends_with_newline = self.output.leave_lines();
        self.output.prefix_lines(start, after_line_feed, indent);
        if ends_with_newline {
            self.output.push("\n");
            self.output.push(indent);
        }
        self.output.end_with_newlines(usize::from(place.next.is_some()));
    }

    fn preformatted(&mut self, index: usize, node: &'d Node, place: Place<'d>) {
        let first = index.saturating_add(1);
        let code = if first < node.end { self.document.node(first) } else { None };
        let Some(code) = code.filter(|code| is_tag(code, Tag::Code)) else {
            self.block(index, node, Tag::Preformatted, place, 2, 2);
            return;
        };
        if self.options.link_style == LinkStyle::Referenced {
            // The links in the code are not written, but they are counted.
            let mark = self.output.mark();
            self.children(index, node, Tag::Preformatted, place.in_code);
            self.output.rewind(mark);
        }

        let text = self.document.text_of(code);
        match self.options.code_block_style {
            CodeBlockStyle::Indented => {
                let text = text.replace('\n', "\n    ");
                self.output.piece(&format!("\n\n    {text}\n\n"));
            }
            CodeBlockStyle::Fenced => {
                let class = self.document.attributes_of(code).class.map(decode);
                let fence = fence(text, self.options.fence);
                self.output.begin(2);
                self.output.push(&fence);
                self.output.push(class.as_deref().map_or_default(language));
                self.output.push("\n");
                self.output.push(text.strip_suffix('\n').unwrap_or(text));
                self.output.push("\n");
                self.output.push(&fence);
                self.output.end_with_newlines(2);
            }
        }
    }

    fn image(&mut self, node: &Node) {
        let attributes = self.document.attributes_of(node);
        let source = attributes.src.map_or_default(decode);
        if source.is_empty() {
            self.output.newlines(0);
            return;
        }
        self.output.begin(0);
        self.output.push("![");
        self.output.push(&one_line(attributes.alt));
        self.output.push("](");
        self.output.push(&source);
        let title = one_line(attributes.title);
        if !title.is_empty() {
            self.output.push(" \"");
            self.output.push(&title);
            self.output.push("\"");
        }
        self.output.push(")");
    }

    /// Writes an element in the flow of the text.
    fn inline(&mut self, index: usize, node: &'d Node, element: Element, place: Place<'d>) {
        let flank = self.flank(node, element, place);
        let href = self.document.attributes_of(node).href;
        let tag = match element.tag {
            Tag::Link if href.is_none() => Tag::Plain,
            tag => tag,
        };
        if tag == Tag::Plain && flank.is_empty() {
            self.block(index, node, tag, place, 0, 0);
            return;
        }

        let mark = self.output.mark();
        let leading = flank.leading.trim_start_matches('\n');
        self.output.begin(flank.leading.len().saturating_sub(leading.len()));
        self.output.push(leading);
        let opening = self.output.mark();
        let delimiter = match tag {
            Tag::Emphasis => match self.options.em_delimiter {
                EmDelimiter::Underscore => "_",
                EmDelimiter::Asterisk => "*",
            },
            Tag::Strong => match self.options.strong_delimiter {
                StrongDelimiter::Asterisks => "**",
                StrongDelimiter::Underscores => "__",
            },
            Tag::Code => "`",
            Tag::Link => "[",
            _ => "",
        };
        self.output.push(delimiter);

        let start = self.output.enter(if flank.is_empty() { Skip::Nothing } else { Skip::Space });
        self.children(index, node, tag, place.in_code || tag == Tag::Code);
        if flank.is_empty() {
            self.output.leave();
        } else {
            self.output.leave_trimmed(start);
        }

        let content = self.output.since(start);
        let is_nothing = match tag {
            Tag::Link => false,
            Tag::Emphasis | Tag::Strong => content.chars().all(is_space),
            _ => content.is_empty(),
        };
        if is_nothing {
            self.output.rewind(mark);
            self.output.piece(&[flank.leading, flank.trailing].concat());
            return;
        }
        match tag {
            Tag::Link => self.end_link(start, node),
            Tag::Code => self.end_code(start, opening),
            _ => self.output.push(delimiter),
        }
        self.output.end(flank.trailing);
    }

    /// The white space around the content of an element that goes on the outside. A space is left
    /// out where the text next to the element has one already.
    fn flank(&self, node: &Node, element: Element, place: Place<'_>) -> Flank<'d> {
        if self.options.preformatted_code && (place.in_code || element.tag == Tag::Code) {
            return Flank { leading: "", trailing: "" };
        }
        let text = self.document.text_of(node);
        let after = text.trim_start_matches(is_space);
        let leading = text.get(..text.len().saturating_sub(after.len())).unwrap_or_default();
        let trailing = after.get(after.trim_end_matches(is_space).len()..).unwrap_or_default();

        let ends_with_space = |text: &str| text.ends_with(' ');
        let starts_with_space = |text: &str| text.starts_with(' ');
        Flank {
            leading: if leading.starts_with(COLLAPSIBLE)
                && self.is_flanked(place.previous, ends_with_space)
            {
                leading.trim_start_matches(COLLAPSIBLE)
            } else {
                leading
            },
            trailing: if trailing.ends_with(COLLAPSIBLE)
                && self.is_flanked(place.next, starts_with_space)
            {
                trailing.trim_end_matches(COLLAPSIBLE)
            } else {
                trailing
            },
        }
    }

    /// Whether the text of a sibling has a space next to the element.
    fn is_flanked(&self, sibling: Option<&Node>, has_space: fn(&str) -> bool) -> bool {
        sibling.is_some_and(|sibling| {
            let is_text = match sibling.kind {
                Kind::Text => true,
                Kind::Element(Element { tag: Tag::Code, .. }) => !self.options.preformatted_code,
                Kind::Element(element) => !element.block,
            };
            is_text && has_space(self.document.text_of(sibling))
        })
    }

    /// Ends a link whose text starts at an offset.
    fn end_link(&mut self, start: usize, node: &Node) {
        let attributes = self.document.attributes_of(node);
        let href = attributes.href.map_or_default(decode);
        let title = one_line(attributes.title);
        if self.options.link_style == LinkStyle::Inlined {
            self.output.push("](");
            for part in href.split_inclusive(['(', ')']) {
                let before = part.trim_end_matches(['(', ')']);
                self.output.push(before);
                if let Some(parenthesis) = part.strip_prefix(before).filter(|end| !end.is_empty()) {
                    self.output.push("\\");
                    self.output.push(parenthesis);
                }
            }
            if !title.is_empty() {
                self.output.push(" \"");
                self.output.push(&title.replace('"', "\\\""));
                self.output.push("\"");
            }
            self.output.push(")");
            return;
        }

        let title = if title.is_empty() { String::new() } else { format!(" \"{title}\"") };
        let (label, end) = match self.options.link_reference_style {
            LinkReferenceStyle::Full => {
                let number = self.references.len().saturating_add(1).to_string();
                let end = format!("][{number}]");
                (number, end)
            }
            LinkReferenceStyle::Collapsed => (self.output.since(start).to_owned(), "][]".into()),
            LinkReferenceStyle::Shortcut => (self.output.since(start).to_owned(), "]".into()),
        };
        self.references.push(format!("[{label}]: {href}{title}"));
        self.output.push(&end);
    }

    /// Ends inline code whose text starts at an offset. `opening` is where its backtick is.
    fn end_code(&mut self, start: usize, opening: Mark) {
        let code = self.output.since(start);
        let is_padded = code.starts_with(' ') && code.ends_with(' ');
        if !is_padded && !code.contains(['`', '\n', '\r']) {
            self.output.push("`");
            return;
        }
        let code = code.replace("\r\n", " ").replace(['\r', '\n'], " ");
        // A run of backticks ends at one just as long, so the delimiter is one that is not in there.
        let runs = code.as_bytes().split(|byte| *byte != b'`').map(<[u8]>::len);
        let mut runs: Vec<usize> = runs.filter(|length| *length > 0).collect();
        runs.sort_unstable();
        runs.dedup();
        let missing = (1..).zip(&runs).find(|(length, run)| length != *run);
        let length = missing.map_or_else(|| runs.len().saturating_add(1), |(length, _)| length);
        let delimiter = "`".repeat(length);
        // Markdown takes one space off both ends of code that has them, and that is not all spaces.
        let is_all_spaces = code.bytes().all(|byte| byte == b' ');
        let takes_space = code.starts_with(' ') && code.ends_with(' ') && !is_all_spaces;
        let space =
            if takes_space || code.starts_with('`') || code.ends_with('`') { " " } else { "" };
        self.output.rewind(opening);
        self.output.push(&format!("{delimiter}{space}{code}{space}{delimiter}"));
    }
}

/// Whether a node is an element of a kind.
fn is_tag(node: &Node, tag: Tag) -> bool {
    matches!(node.kind, Kind::Element(element) if element.tag == tag)
}

/// The fence for a code block: longer than any that starts a line of the code.
fn fence(code: &str, fence: Fence) -> String {
    let (mark, shortest) = match fence {
        Fence::Backticks => ('`', "```"),
        Fence::Tildes => ('~', "~~~"),
    };
    let mut length = shortest.len();
    if memmem::find(code.as_bytes(), shortest.as_bytes()).is_some() {
        for line in code.split(is_line_end) {
            let run = line.len().saturating_sub(line.trim_start_matches(mark).len());
            if run >= length {
                length = run.saturating_add(1);
            }
        }
    }
    mark.to_string().repeat(length)
}

/// The language a class names: `js` for `language-js`.
fn language(class: &str) -> &str {
    class
        .split("language-")
        .skip(1)
        .filter_map(|after| after.split(is_space).next())
        .find(|language| !language.is_empty())
        .unwrap_or_default()
}

/// The value of an attribute with the white space after a new line, and further new lines, left out.
fn one_line(value: Option<&str>) -> String {
    let value = value.map_or_default(decode);
    let mut lines = value.split('\n');
    let mut text = lines.next().unwrap_or_default().to_owned();
    let mut ended = false;
    for line in lines {
        if !ended {
            text.push('\n');
            ended = true;
        }
        let line = line.trim_start_matches(is_space);
        if !line.is_empty() {
            text.push_str(line);
            ended = false;
        }
    }
    text
}

/// The whole number a text starts with, as HTML reads one: `None` when it does not start with any.
fn integer(text: &str) -> Option<i64> {
    let text = text.trim_start_matches(|character: char| character.is_ascii_whitespace());
    let digits = text.strip_prefix(['-', '+']).unwrap_or(text);
    let digits = digits.get(..digits.bytes().take_while(u8::is_ascii_digit).count())?;
    let number = digits.parse::<i64>().ok()?;
    Some(if text.starts_with('-') { number.saturating_neg() } else { number })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fence_is_longer_than_those_in_the_code() {
        assert_eq!(fence("code", Fence::Backticks), "```");
        assert_eq!(fence("```\ncode\n```", Fence::Backticks), "````");
        assert_eq!(fence("~~~~~", Fence::Tildes), "~~~~~~");
        assert_eq!(fence("a ```", Fence::Backticks), "```");
        assert_eq!(fence("```", Fence::Tildes), "~~~");
    }

    #[test]
    fn a_language_is_named_by_a_class() {
        assert_eq!(language("language-js"), "js");
        assert_eq!(language("hljs language-ts foo"), "ts");
        assert_eq!(language("language- language-rust"), "rust");
        assert_eq!(language("js"), "");
    }

    #[test]
    fn an_attribute_keeps_one_new_line_of_many() {
        assert_eq!(one_line(None), "");
        assert_eq!(one_line(Some("hello world")), "hello world");
        assert_eq!(one_line(Some("hello\n  world")), "hello\nworld");
        assert_eq!(one_line(Some("hello\n\n\n  world")), "hello\nworld");
        assert_eq!(one_line(Some("a  \n b \n \n")), "a  \nb \n");
    }

    #[test]
    fn integers_are_read_like_html_does() {
        assert_eq!(integer("5"), Some(5));
        assert_eq!(integer(" -3"), Some(-3));
        assert_eq!(integer("+7."), Some(7));
        assert_eq!(integer("abc"), None);
        assert_eq!(integer(""), None);
        assert_eq!(integer("99999999999999999999"), None);
    }
}
