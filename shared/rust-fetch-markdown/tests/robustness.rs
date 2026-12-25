//! No document takes the converter down, makes it slow or makes it use much of the stack.

use std::hint::black_box;
use std::thread;
use std::time::{Duration, Instant};

use fetch_markdown::{CodeBlockStyle, HeadingStyle, LinkStyle, Options, convert};

/// Options that take the other way at every fork in the code.
fn other_options() -> Options<'static> {
    Options {
        heading_style: HeadingStyle::Setext,
        code_block_style: CodeBlockStyle::Indented,
        link_style: LinkStyle::Referenced,
        preformatted_code: true,
        ..Options::default()
    }
}

#[test]
fn any_text_is_a_document() {
    let markup = r#"< > </ /> <! <!-- --> <? = " ' & ; &# # x a p li ol ul pre code script style b em
        h1 br img blockquote href src start 9 ` * ~~~ . \ é 日本 😀 <p> </p> <li> <pre><code>"#;
    let mut pieces: Vec<&str> = markup.split_whitespace().collect();
    pieces.extend([" ", "\n", "\t", "\u{a0}", "\u{2028}", "\u{feff}"]);
    // Numbers that look random and are the same on every run (`xorshift64`).
    let mut state = 1_u64;
    let mut below = |end: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state >> 32).unwrap() % end
    };
    for _ in 0..20_000 {
        let length = below(40);
        let html: String = (0..length).map(|_| pieces[below(pieces.len())]).collect();
        for options in [Options::default(), other_options()] {
            let markdown = convert(&html, &options);
            assert!(!markdown.starts_with('\n') && !markdown.ends_with('\n'), "{html:?}");
        }
    }
}

#[test]
fn deep_nesting_fits_on_a_small_stack() {
    let nested = || {
        for tag in ["div", "b", "a href=x", "ul><li", "ol><li", "blockquote", "h1", "code", "pre"] {
            let html = format!("{}x", format!("<{tag}>").repeat(100_000));
            for options in [Options::default(), other_options()] {
                assert!(convert(&html, &options).contains('x'), "{tag}");
            }
        }
    };
    // Node.js gives a worker thread four megabytes, and Windows a process one.
    thread::Builder::new().stack_size(1 << 20).spawn(nested).unwrap().join().unwrap();
}

#[test]
fn time_grows_with_the_document_and_no_faster() {
    let unclosed = [
        "<p",
        "<p ",
        "<p a=\"",
        "<!--",
        "<!",
        "</",
        "<script>",
        "<style>",
        "<",
        "&",
        "&#",
        "`",
        "<b>",
        "<b> ",
        "</b>",
        "<li>",
        "<ol>",
        "<br>",
        " <b> </b>",
        "<code>`",
        "<a href=x>",
        "\n",
        "<pre><code>```\n",
        "<p>1",
        "#",
        "~",
        "<blockquote>",
    ];
    for piece in unclosed {
        let html = piece.repeat(200_000 / piece.len());
        for options in [Options::default(), other_options()] {
            let start = Instant::now();
            black_box(convert(&html, &options));
            let elapsed = start.elapsed();
            // It takes milliseconds; going over the document once per element would take minutes.
            assert!(elapsed < Duration::from_secs(10), "{piece:?}: {elapsed:?}");
        }
    }
}
