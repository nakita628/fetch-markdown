//! HTML to Markdown.
//!
//! [`convert`] reads a document and writes the Markdown for it. `tests/convert.rs` has what each
//! kind of element becomes. The tests of the npm package notice every other change, on documents
//! made up at random whose Markdown is recorded.
//!
//! The work is split in two. `parse` reads the HTML once, front to back, into a flat
//! `document`: the elements in document order, and their text in one buffer with its white space
//! collapsed. `render` then walks the elements once and writes the Markdown into a single string.
//!
//! ```
//! use fetch_markdown::{Options, convert};
//!
//! let markdown = convert("<h1>Title</h1><p>Some <b>bold</b> text", &Options::default());
//! assert_eq!(markdown, "# Title\n\nSome **bold** text");
//! ```

mod characters;
mod document;
mod element;
mod options;
mod output;
mod parse;
mod reference;
mod render;

pub use options::{
    BulletListMarker, CodeBlockStyle, EmDelimiter, Fence, HeadingStyle, LinkReferenceStyle,
    LinkStyle, Options, StrongDelimiter,
};

/// The Markdown for an HTML document.
#[must_use]
pub fn convert(html: &str, options: &Options<'_>) -> String {
    let document = parse::parse(html, options.preformatted_code);
    render::render(&document, options)
}
