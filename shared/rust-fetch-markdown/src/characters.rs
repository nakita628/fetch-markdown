//! What counts as white space, and which characters mean something to Markdown.

use memchr::{memchr, memchr3_iter};

/// Whether JavaScript calls a character white space (`\s`, `String.prototype.trim`). Unicode's own
/// idea of it, [`char::is_whitespace`], has the next line character in and the byte order mark out.
pub const fn is_space(character: char) -> bool {
    matches!(
        character,
        '\t'..='\r'
            | ' '
            | '\u{a0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200a}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202f}'
            | '\u{205f}'
            | '\u{3000}'
            | '\u{feff}'
    )
}

/// The white space HTML collapses into a single space.
pub const COLLAPSIBLE: [char; 4] = [' ', '\t', '\r', '\n'];

/// Whether HTML collapses a run of this byte into a single space.
pub const fn is_collapsible(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

/// Whether Markdown gives the byte a meaning wherever it stands, so that text has to escape it.
pub const fn is_markup(byte: u8) -> bool {
    matches!(byte, b'\\' | b'*' | b'`' | b'[' | b']' | b'_')
}

/// Whether a line ends at the character, for JavaScript's `^` and `$`.
pub const fn is_line_end(character: char) -> bool {
    matches!(character, '\n' | '\r' | '\u{2028}' | '\u{2029}')
}

/// Where the first line of `text` that ends with a line feed ends.
pub fn after_line_feed(text: &[u8]) -> Option<usize> {
    memchr(b'\n', text).map(|at| at.saturating_add(1))
}

/// Where the first line of `text` ends, by any character [`is_line_end`] knows.
pub fn after_line_end(text: &[u8]) -> Option<usize> {
    // The two line separators of Unicode are three bytes, of which the first is much used.
    memchr3_iter(b'\n', b'\r', 0xe2, text).find_map(|at| match text.get(at..)? {
        [b'\n' | b'\r', ..] => Some(at.saturating_add(1)),
        [0xe2, 0x80, 0xa8 | 0xa9, ..] => Some(at.saturating_add(3)),
        _ => None,
    })
}

/// Where a backslash has to go for the start of `text` not to be read as Markdown: a list item, a
/// heading, a quote, a fence or an underline. [`is_markup`] is not looked at.
pub fn leading_escape(text: &str) -> Option<usize> {
    let opens = match text.as_bytes().first()? {
        b'-' | b'=' | b'>' => true,
        b'+' => text.starts_with("+ "),
        b'~' => text.starts_with("~~~"),
        b'#' => {
            let after = text.trim_start_matches('#');
            after.starts_with(' ') && text.len().saturating_sub(after.len()) <= 6
        }
        b'0'..=b'9' => {
            let after = text.trim_start_matches(|character: char| character.is_ascii_digit());
            return after.starts_with(". ").then(|| text.len().saturating_sub(after.len()));
        }
        _ => false,
    };
    opens.then_some(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `text` with the backslash [`leading_escape`] asks for.
    fn escaped(text: &str) -> String {
        let mut escaped = text.to_owned();
        if let Some(at) = leading_escape(text) {
            escaped.insert(at, '\\');
        }
        escaped
    }

    #[test]
    fn white_space_is_what_javascript_says() {
        assert!("\t\n\u{b}\u{c}\r \u{a0}\u{3000}\u{feff}".chars().all(is_space));
        assert!(!is_space('\u{85}'));
        assert!(!is_space('\u{200b}'));
    }

    #[test]
    fn lines_end_where_javascript_says() {
        assert_eq!(after_line_end(b"ab"), None);
        assert_eq!(after_line_end(b"a\r\nb"), Some(2));
        assert_eq!(after_line_end("…\u{2028}b".as_bytes()), Some(6));
        assert_eq!(after_line_feed(b"a\r\nb"), Some(3));
    }

    #[test]
    fn escapes_what_opens_a_block() {
        assert_eq!(escaped("- item"), "\\- item");
        assert_eq!(escaped("-"), "\\-");
        assert_eq!(escaped("+ item"), "\\+ item");
        assert_eq!(escaped("==="), "\\===");
        assert_eq!(escaped("# heading"), "\\# heading");
        assert_eq!(escaped("###### heading"), "\\###### heading");
        assert_eq!(escaped("~~~"), "\\~~~");
        assert_eq!(escaped("> quote"), "\\> quote");
        assert_eq!(escaped("1. item"), "1\\. item");
        assert_eq!(escaped("2026. item"), "2026\\. item");
    }

    #[test]
    fn leaves_what_opens_nothing() {
        for text in
            ["", "+noSpace", "#noSpace", "####### seven", "~~", "1.5", "1.", "a - b", " - b"]
        {
            assert_eq!(leading_escape(text), None, "{text:?}");
        }
    }
}
