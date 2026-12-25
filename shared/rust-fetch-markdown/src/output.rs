//! Markdown as it is written: pieces put together so that blank lines never pile up.

use crate::characters::is_space;

/// The most new lines between two pieces: one blank line.
const MAX_NEWLINES: usize = 2;

/// What is left out at the start of a piece's content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Skip {
    /// Nothing is.
    #[default]
    Nothing,
    /// New lines are.
    Newlines,
    /// All white space is.
    Space,
}

/// The new lines that are not written yet, because how many there will be takes knowing what comes
/// next.
///
/// Every piece starts and ends with some number of new lines. Where two pieces meet the larger of
/// the two numbers counts, and never more than [`MAX_NEWLINES`]. Inside of a piece new lines add up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pending {
    /// The new lines what is written ends with.
    trailing: usize,
    /// The new lines at the start of the pieces that are open and have nothing written in them yet.
    leading: usize,
    /// What is left out of what comes next.
    skip: Skip,
}

/// A place in the output to go back to.
#[derive(Clone, Copy, Debug)]
pub struct Mark {
    length: usize,
    pending: Pending,
}

/// The Markdown so far.
#[derive(Debug, Default)]
pub struct Output {
    markdown: String,
    pending: Pending,
    /// Room to copy lines to while they are indented.
    lines: String,
}

impl Output {
    /// An output with room for a number of bytes. New lines at its start are left out.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            markdown: String::with_capacity(capacity),
            pending: Pending { skip: Skip::Newlines, ..Pending::default() },
            lines: String::new(),
        }
    }

    /// Where the output is now.
    pub const fn mark(&self) -> Mark {
        Mark { length: self.markdown.len(), pending: self.pending }
    }

    /// Takes back everything written since a mark.
    pub fn rewind(&mut self, mark: Mark) {
        self.markdown.truncate(mark.length);
        self.pending = mark.pending;
    }

    /// Writes a piece that is complete.
    pub fn piece(&mut self, piece: &str) {
        let piece = match self.pending.skip {
            Skip::Space => piece.trim_start_matches(is_space),
            Skip::Nothing | Skip::Newlines => piece,
        };
        let text = piece.trim_start_matches('\n');
        let newlines = piece.len().saturating_sub(text.len());
        if text.is_empty() {
            self.newlines(newlines);
        } else {
            self.begin(newlines);
            self.end(text);
        }
    }

    /// Writes a piece of nothing but new lines, or of nothing at all.
    pub fn newlines(&mut self, count: usize) {
        let Pending { trailing, leading, .. } = self.pending;
        self.pending.trailing = trailing.max(leading.saturating_add(count)).min(MAX_NEWLINES);
    }

    /// Begins a piece with a number of new lines and then text, which [`Self::push`] adds.
    pub fn begin(&mut self, newlines: usize) {
        self.newlines(newlines);
        if self.pending.skip == Skip::Nothing {
            self.push_newlines();
        }
        self.pending.trailing = 0;
        self.pending.leading = 0;
    }

    /// Writes the new lines that are pending.
    fn push_newlines(&mut self) {
        for _ in 0..self.pending.trailing {
            self.markdown.push('\n');
        }
        self.pending.trailing = 0;
    }

    /// Adds text to the piece that has begun.
    pub fn push(&mut self, text: &str) {
        let text = match self.pending.skip {
            Skip::Space => text.trim_start_matches(is_space),
            Skip::Nothing | Skip::Newlines => text,
        };
        if !text.is_empty() {
            self.pending.skip = Skip::Nothing;
            self.markdown.push_str(text);
        }
    }

    /// Ends the piece that has begun with some last text.
    pub fn end(&mut self, text: &str) {
        let body = text.trim_end_matches('\n');
        self.push(body);
        self.pending.trailing = text.len().saturating_sub(body.len());
    }

    /// Ends the piece that has begun with a number of new lines, on top of those it ends with.
    pub const fn end_with_newlines(&mut self, count: usize) {
        self.pending.trailing = self.pending.trailing.saturating_add(count);
    }

    /// Opens a piece that is a number of new lines and then all that is written until
    /// [`Self::close`].
    pub const fn open(&mut self, newlines: usize) -> Mark {
        let mark = self.mark();
        self.pending.leading = self.pending.leading.saturating_add(newlines);
        mark
    }

    /// Closes a piece with a number of new lines.
    pub fn close(&mut self, mark: Mark, newlines: usize) {
        if self.markdown.len() == mark.length {
            // Nothing was written, so all of it is new lines.
            self.newlines(newlines);
            self.pending.leading = mark.pending.leading;
        } else {
            self.end_with_newlines(newlines);
        }
    }

    /// Starts content that is put together on its own, inside of the piece that has begun. Hands
    /// out where it starts.
    pub fn enter(&mut self, skip: Skip) -> usize {
        self.pending = Pending { skip, ..Pending::default() };
        self.markdown.len()
    }

    /// Ends content that was started with [`Self::enter`], without the white space at its end.
    pub fn leave_trimmed(&mut self, start: usize) {
        let end = self.markdown.trim_end_matches(is_space).len().max(start);
        self.markdown.truncate(end);
        self.pending = Pending::default();
    }

    /// Ends content that was started with [`Self::enter`], new lines at its end included.
    pub fn leave(&mut self) {
        self.push_newlines();
        self.pending = Pending::default();
    }

    /// Ends content that was started with [`Self::enter`], without the new lines at its end. Hands
    /// out whether there were any.
    pub fn leave_lines(&mut self) -> bool {
        let newlines = self.pending.trailing > 0;
        self.pending = Pending::default();
        newlines
    }

    /// What has been written from an offset on.
    pub fn since(&self, start: usize) -> &str {
        self.markdown.get(start..).unwrap_or_default()
    }

    /// Writes `prefix` at the start of every line but the first from an offset on. `line_end` finds
    /// the first place in a text that a line starts at.
    pub fn prefix_lines(
        &mut self,
        start: usize,
        line_end: fn(&[u8]) -> Option<usize>,
        prefix: &str,
    ) {
        if line_end(self.since(start).as_bytes()).is_none() {
            return;
        }
        let mut lines = std::mem::take(&mut self.lines);
        lines.clear();
        lines.push_str(self.since(start));
        self.markdown.truncate(start);
        let mut rest = lines.as_str();
        while let Some((line, after)) =
            line_end(rest.as_bytes()).and_then(|end| rest.split_at_checked(end))
        {
            self.markdown.push_str(line);
            self.markdown.push_str(prefix);
            rest = after;
        }
        self.markdown.push_str(rest);
        self.lines = lines;
    }

    /// The Markdown, without the empty lines around it.
    pub fn finish(mut self) -> String {
        let end = self.markdown.trim_end_matches(is_space).len();
        self.markdown.truncate(end);
        let text = self.markdown.trim_start_matches(['\t', '\r', '\n']).len();
        if text < end { self.markdown.split_off(end.saturating_sub(text)) } else { self.markdown }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::characters::after_line_feed;

    fn joined(pieces: &[&str]) -> String {
        let mut output = Output::with_capacity(0);
        output.piece("|");
        for piece in pieces {
            output.piece(piece);
        }
        output.piece("|");
        output.finish()
    }

    #[test]
    fn the_larger_number_of_new_lines_counts() {
        assert_eq!(joined(&["a", "b"]), "|ab|");
        assert_eq!(joined(&["a\n", "b"]), "|a\nb|");
        assert_eq!(joined(&["a\n", "\nb"]), "|a\nb|");
        assert_eq!(joined(&["a\n", "\n\nb"]), "|a\n\nb|");
        assert_eq!(joined(&["\n\na\n\n", "\n\nb\n\n"]), "|\n\na\n\nb\n\n|");
    }

    #[test]
    fn never_more_than_one_blank_line() {
        assert_eq!(joined(&["a\n\n\n\n", "\n\n\nb"]), "|a\n\nb|");
        assert_eq!(joined(&["a", "\n\n\n", "\n", "", "b"]), "|a\n\nb|");
    }

    #[test]
    fn new_lines_add_up_inside_of_a_piece() {
        let mut output = Output::with_capacity(0);
        output.piece("|");
        let outer = output.open(1);
        let inner = output.open(1);
        output.piece("a");
        output.close(inner, 1);
        output.close(outer, 1);
        output.piece("b");
        assert_eq!(output.finish(), "|\n\na\n\nb");
    }

    #[test]
    fn an_empty_piece_leaves_what_is_around_it_alone() {
        let mut output = Output::with_capacity(0);
        output.piece("a");
        let outer = output.open(1);
        let inner = output.open(0);
        output.close(inner, 0);
        output.close(outer, 0);
        output.piece("b");
        assert_eq!(output.finish(), "a\nb");
    }

    #[test]
    fn a_piece_can_be_taken_back() {
        let mut output = Output::with_capacity(0);
        output.piece("a\n");
        let mark = output.mark();
        output.begin(2);
        output.push("**");
        output.rewind(mark);
        output.piece("b");
        assert_eq!(output.finish(), "a\nb");
    }

    #[test]
    fn prefixes_every_line_but_the_first() {
        let mut output = Output::with_capacity(0);
        output.piece("> ");
        let start = output.enter(Skip::Newlines);
        output.piece("\n\na\nb\n\nc\n\n");
        assert!(output.leave_lines());
        output.prefix_lines(start, after_line_feed, "> ");
        assert_eq!(output.finish(), "> a\n> b\n> \n> c");
    }

    #[test]
    fn leaves_out_the_empty_lines_around_the_markdown() {
        let mut output = Output::with_capacity(0);
        output.piece("\n\n\t\r\n  a \u{3000}\n\n");
        assert_eq!(output.finish(), "  a");
    }
}
