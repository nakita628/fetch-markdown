//! What each kind of element becomes, and what becomes of HTML that is not quite HTML.

use fetch_markdown::{
    BulletListMarker, CodeBlockStyle, EmDelimiter, Fence, HeadingStyle, LinkReferenceStyle,
    LinkStyle, Options, StrongDelimiter, convert,
};

/// Checks what a document becomes by default.
#[track_caller]
fn check(html: &str, markdown: &str) {
    check_with(html, &Options::default(), markdown);
}

/// Checks what a document becomes with some options.
#[track_caller]
fn check_with(html: &str, options: &Options<'_>, markdown: &str) {
    assert_eq!(convert(html, options), markdown, "{html}");
}

#[test]
fn nothing() {
    check("", "");
    check("<div>   </div>", "");
}

#[test]
fn plain_text() {
    check("Hello world", "Hello world");
}

#[test]
fn paragraphs() {
    check("<p>Hello</p>", "Hello");
    check("<p>Hello</p><p>World</p>", "Hello\n\nWorld");
    check("<p>a</p>\n\n\n<p>b</p>\n", "a\n\nb");
}

#[test]
fn white_space() {
    check("<p>\n  a\n  b  <b> c </b>  d\n</p>", "a b **c** d");
    check("a <br> b", "a  \nb");
    check("a <img src=i> b", "a ![](i) b");
    check("<span>a </span> b", "a b");
}

#[test]
fn headings() {
    for (level, marker) in ["#", "##", "###", "####", "#####", "######"].iter().enumerate() {
        let level = level + 1;
        check(&format!("<h{level}>Title</h{level}>"), &format!("{marker} Title"));
    }
}

#[test]
fn underlined_headings() {
    let options = Options { heading_style: HeadingStyle::Setext, ..Options::default() };
    check_with("<h1>Title</h1>", &options, "Title\n=====");
    check_with("<h2>Subtitle</h2>", &options, "Subtitle\n--------");
    check_with("<h3>H3</h3>", &options, "### H3");
    // As many as JavaScript counts characters.
    check_with("<h1>日本 😀</h1>", &options, "日本 😀\n=====");
}

#[test]
fn emphasis() {
    check("<em>italic</em>", "_italic_");
    check("<i>italic</i>", "_italic_");
    check("<strong>bold</strong>", "**bold**");
    check("<b>bold</b>", "**bold**");
    check(
        "<p>This is <strong>bold and <em>italic</em></strong> text</p>",
        "This is **bold and _italic_** text",
    );

    let options = Options {
        em_delimiter: EmDelimiter::Asterisk,
        strong_delimiter: StrongDelimiter::Underscores,
        ..Options::default()
    };
    check_with("<em>italic</em> <b>bold</b>", &options, "*italic* __bold__");
}

#[test]
fn white_space_goes_outside_of_the_delimiters() {
    check("a<b> b </b>c", "a **b** c");
    check("<b>　太字　</b>の次", "　**太字**　の次");
    check("<p>a<strong>  </strong>b</p>", "ab");
    check("<p>a<em>  </em>b</p>", "ab");
}

#[test]
fn inline_code() {
    check("<code>foo</code>", "`foo`");
    check("<code>a`b</code>", "``a`b``");
    check("<code>`a`` b</code>", "``` `a`` b ```");
    check("<code>a * b_c</code>", "`a * b_c`");
    check("a <code> b </code> c", "a `b` c");

    let options = Options { preformatted_code: true, ..Options::default() };
    check_with("a <code> b  c </code> d", &options, "a `  b  c  ` d");
}

#[test]
fn code_blocks() {
    check("<pre><code>const x = 1</code></pre>", "```\nconst x = 1\n```");
    check("<pre><code class=\"language-js\">a\n  b\n</code></pre>", "```js\na\n  b\n```");
    check("<pre><code>```\ncode\n```</code></pre>", "````\n```\ncode\n```\n````");
    check("<pre><code>a <b>*</b> &lt;c></code></pre>", "```\na * <c>\n```");

    let options = Options { fence: Fence::Tildes, ..Options::default() };
    check_with("<pre><code>code</code></pre>", &options, "~~~\ncode\n~~~");

    let options = Options { code_block_style: CodeBlockStyle::Indented, ..Options::default() };
    check_with("<pre><code>a\nb</code></pre>", &options, "    a\n    b");
}

#[test]
fn links() {
    check("<a href=\"https://example.com\">Link</a>", "[Link](https://example.com)");
    check("<a href=\"/x\" title=\"The &quot;x&quot;\">Link</a>", "[Link](/x \"The \\\"x\\\"\")");
    check("<a href=\"/Foo_(bar)\">Link</a>", "[Link](/Foo_\\(bar\\))");
    check("<a name=\"here\">Not one</a>", "Not one");
}

#[test]
fn links_with_their_addresses_at_the_end() {
    let html = "<p><a href=\"url1\">A</a> and <a href=\"url2\" title=t>B</a></p>";
    let options = |link_reference_style| Options {
        link_style: LinkStyle::Referenced,
        link_reference_style,
        ..Options::default()
    };
    check_with(
        html,
        &options(LinkReferenceStyle::Full),
        "[A][1] and [B][2]\n\n[1]: url1\n[2]: url2 \"t\"",
    );
    check_with(
        html,
        &options(LinkReferenceStyle::Collapsed),
        "[A][] and [B][]\n\n[A]: url1\n[B]: url2 \"t\"",
    );
    check_with(
        html,
        &options(LinkReferenceStyle::Shortcut),
        "[A] and [B]\n\n[A]: url1\n[B]: url2 \"t\"",
    );
}

#[test]
fn images() {
    check("<img src=\"img.png\" alt=\"Alt text\">", "![Alt text](img.png)");
    check("<img src=\"img.png\" alt=\"Alt\" title=\"Title\">", "![Alt](img.png \"Title\")");
    check("<img alt=\"alt\">", "");
}

#[test]
fn lists() {
    check("<ul><li>One</li><li>Two</li></ul>", "*   One\n*   Two");
    check("<ol><li>One</li><li>Two</li></ol>", "1.  One\n2.  Two");
    check("<ol start=\"5\"><li>a</li><li>b</li></ol>", "5.  a\n6.  b");
    check(
        "<ul><li>One<ul><li>Nested</li></ul></li><li>Two</li></ul>",
        "*   One\n    *   Nested\n*   Two",
    );
    check("<ol start=99><li><p>a</p><p>b</p></li></ol>", "99.  a\n     \n     b");

    for (marker, item) in [(BulletListMarker::Hyphen, "-   a"), (BulletListMarker::Plus, "+   a")] {
        let options = Options { bullet_list_marker: marker, ..Options::default() };
        check_with("<ul><li>a</li></ul>", &options, item);
    }
}

#[test]
fn quotes() {
    check("<blockquote>Quote</blockquote>", "> Quote");
    check("<blockquote><p>a</p><p>b</p></blockquote>", "> a\n> \n> b");
    check("<blockquote><blockquote>deep</blockquote></blockquote>", "> > deep");
}

#[test]
fn breaks() {
    check("Line one<br>Line two", "Line one  \nLine two");
    check("a<hr>b", "a\n\n* * *\n\nb");

    let options = Options { br: "\\", hr: "---", ..Options::default() };
    check_with("a<br>b<hr>", &options, "a\\\nb\n\n---");
}

#[test]
fn what_is_not_content_is_left_out() {
    check("<p>Hello</p><script>if (a < b) alert('</p>')</script><p>World</p>", "Hello\n\nWorld");
    check("<p>a</p><style>.x > .y {}</style><p>b</p>", "a\n\nb");
    check("<p>a</p><noscript>no</noscript><p>b</p>", "a\n\nb");
    check("<!DOCTYPE html><!-- <p>no</p> -->a<?php b ?>c", "ac");
}

#[test]
fn text_is_not_read_as_markdown() {
    check("<p>Price: $10 * 2 = $20</p>", "Price: $10 \\* 2 = $20");
    check("<p>[a](b) `c` _d_ e\\f</p>", "\\[a\\](b) \\`c\\` \\_d\\_ e\\\\f");
    check("<p>1. a</p><p># b</p><p>- c</p>", "1\\. a\n\n\\# b\n\n\\- c");
    check("&amp; &lt; &gt; &quot; &#42;", "& < > \" \\*");
}

#[test]
fn tags_in_disarray() {
    check("<p>a<b>b</p>c", "a**b**\n\nc");
    check("a</b></p>b", "ab");
    check("<DIV>a</div\n><P>b", "a\n\nb");
    check("<a href=/x>a</a><a href='b'c>b", "[a](/x)[b](b)");
}

#[test]
fn a_sign_that_opens_nothing_is_text() {
    check("1 < 2 && 3 > 2", "1 < 2 && 3 > 2");
    check("a<3", "a<3");
    check("<", "<");
    check("<b>a</b", "**a**");
    check("a</", "a");
}

#[test]
fn references_to_no_character() {
    check("&#x110000; &#99999999; &#xD800;", "\u{fffd} \u{fffd} \u{fffd}");
    check("&constructor; &toString;", "&constructor; &toString;");
}

#[test]
fn a_list_that_starts_at_no_number_starts_at_one() {
    check("<ol start=\"a\"><li>a</li><li>b</li></ol>", "1.  a\n2.  b");
}
