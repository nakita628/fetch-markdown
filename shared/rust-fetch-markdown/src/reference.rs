//! Character references: `&amp;`, `&#38;` and `&#x26;`.

use std::borrow::Cow;

use memchr::memchr;

/// The names that are read; any other reference is left as it was written.
fn named(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "copy" => '©',
        "reg" => '®',
        "mdash" => '—',
        "ndash" => '–',
        "laquo" => '«',
        "raquo" => '»',
        "hellip" => '…',
        "trade" => '™',
        _ => return None,
    })
}

/// The character with a number, or the replacement character where there is none: past the end of
/// Unicode, or half of a surrogate pair.
fn numbered(digits: &str, radix: u32) -> char {
    u32::from_str_radix(digits, radix)
        .ok()
        .and_then(char::from_u32)
        .unwrap_or(char::REPLACEMENT_CHARACTER)
}

/// The character the reference at the start of `text` stands for, and what follows it. `None` when
/// `text` does not start with a reference, or with one that is not known.
pub fn decode_first(text: &str) -> Option<(char, &str)> {
    let body = text.strip_prefix('&')?;
    let is_name = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'#';
    let end = body.bytes().position(|byte| !is_name(byte))?;
    let (name, rest) = body.split_at_checked(end)?;
    let rest = rest.strip_prefix(';')?;

    let character = if let Some(number) = name.strip_prefix('#') {
        let hexadecimal = number.strip_prefix('x');
        let digits = hexadecimal.unwrap_or(number);
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        if hexadecimal.is_some() {
            numbered(digits, 16)
        } else {
            // The number is what `parseInt` makes of it: it ends at the first digit past nine.
            let end = digits.bytes().position(|byte| !byte.is_ascii_digit());
            let decimal = digits.get(..end.unwrap_or(digits.len()))?;
            if decimal.is_empty() {
                return None;
            }
            numbered(decimal, 10)
        }
    } else {
        named(name)?
    };
    Some((character, rest))
}

/// The value of an attribute with its character references read.
pub fn decode(value: &str) -> Cow<'_, str> {
    if memchr(b'&', value.as_bytes()).is_none() {
        return Cow::Borrowed(value);
    }
    let mut decoded = String::with_capacity(value.len());
    let mut rest = value;
    while let Some((before, reference)) =
        memchr(b'&', rest.as_bytes()).and_then(|at| rest.split_at_checked(at))
    {
        decoded.push_str(before);
        if let Some((character, after)) = decode_first(reference) {
            decoded.push(character);
            rest = after;
        } else {
            decoded.push('&');
            rest = reference.strip_prefix('&').unwrap_or_default();
        }
    }
    decoded.push_str(rest);
    Cow::Owned(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_named_references() {
        assert_eq!(decode("&amp;"), "&");
        assert_eq!(decode("&lt;div&gt;"), "<div>");
        assert_eq!(decode("&quot;hello&apos;"), "\"hello'");
        assert_eq!(decode("hello&nbsp;world"), "hello\u{a0}world");
        assert_eq!(decode("&copy; &reg; &trade;"), "© ® ™");
        assert_eq!(decode("&mdash; &ndash;"), "— –");
        assert_eq!(decode("&laquo;text&raquo;"), "«text»");
        assert_eq!(decode("wait&hellip;"), "wait…");
        assert_eq!(decode("&lt;a href=&quot;url&quot;&gt;"), "<a href=\"url\">");
    }

    #[test]
    fn reads_numbered_references() {
        assert_eq!(decode("&#65;"), "A");
        assert_eq!(decode("&#x41;"), "A");
        assert_eq!(decode("&#x1F600;"), "\u{1f600}");
        assert_eq!(decode("&#65f;"), "A");
    }

    #[test]
    fn replaces_numbers_that_are_no_character() {
        for reference in ["&#x110000;", "&#99999999999999999999;", "&#xD800;"] {
            assert_eq!(decode(reference), "\u{fffd}", "{reference}");
        }
    }

    #[test]
    fn leaves_everything_else() {
        for text in [
            "",
            "hello world",
            "a & b",
            "&",
            "&&",
            "&amp",
            "&;",
            "&#;",
            "&#x;",
            "&#abc;",
            "&unknown;",
            "&#X41;",
            "&constructor;",
            "&toString;",
            "&frac12;",
            "&日本;",
        ] {
            assert_eq!(decode(text), text);
        }
    }
}
