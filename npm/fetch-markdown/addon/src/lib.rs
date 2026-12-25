//! The converter as an addon for Node.js. `src/core.ts` loads it and has the types.

#![allow(unsafe_code, reason = "`#[napi]` writes the functions Node.js calls, which are unsafe")]

use fetch_markdown::{
    BulletListMarker, CodeBlockStyle, EmDelimiter, Fence, HeadingStyle, LinkReferenceStyle,
    LinkStyle, Options, StrongDelimiter, convert,
};
use napi::bindgen_prelude::{FromNapiValue, Object, Result};
use napi::{Error, JsString, Status};
use napi_derive::napi;

/// The Markdown for an HTML document.
///
/// # Errors
///
/// When an option has a value it does not take.
#[napi(catch_unwind)]
pub fn html_to_markdown(html: JsString<'_>, options: Option<Object<'_>>) -> Result<String> {
    let expected = |_| Error::new(Status::StringExpected, "html: expected a string");
    let html = html.into_utf8().map_err(expected)?;
    let html = html.as_str()?;
    let Some(given) = options else {
        return Ok(convert(html, &Options::default()));
    };
    let hr = option::<String>(&given, "hr")?;
    let br = option::<String>(&given, "br")?;
    let default = Options::default();
    let options = Options {
        heading_style: choice(
            &given,
            "headingStyle",
            &[("atx", HeadingStyle::Atx), ("setext", HeadingStyle::Setext)],
        )?,
        hr: hr.as_deref().unwrap_or(default.hr),
        bullet_list_marker: choice(
            &given,
            "bulletListMarker",
            &[
                ("*", BulletListMarker::Asterisk),
                ("-", BulletListMarker::Hyphen),
                ("+", BulletListMarker::Plus),
            ],
        )?,
        code_block_style: choice(
            &given,
            "codeBlockStyle",
            &[("fenced", CodeBlockStyle::Fenced), ("indented", CodeBlockStyle::Indented)],
        )?,
        fence: choice(&given, "fence", &[("```", Fence::Backticks), ("~~~", Fence::Tildes)])?,
        em_delimiter: choice(
            &given,
            "emDelimiter",
            &[("_", EmDelimiter::Underscore), ("*", EmDelimiter::Asterisk)],
        )?,
        strong_delimiter: choice(
            &given,
            "strongDelimiter",
            &[("**", StrongDelimiter::Asterisks), ("__", StrongDelimiter::Underscores)],
        )?,
        link_style: choice(
            &given,
            "linkStyle",
            &[("inlined", LinkStyle::Inlined), ("referenced", LinkStyle::Referenced)],
        )?,
        link_reference_style: choice(
            &given,
            "linkReferenceStyle",
            &[
                ("full", LinkReferenceStyle::Full),
                ("collapsed", LinkReferenceStyle::Collapsed),
                ("shortcut", LinkReferenceStyle::Shortcut),
            ],
        )?,
        br: br.as_deref().unwrap_or(default.br),
        preformatted_code: option(&given, "preformattedCode")?.unwrap_or_default(),
    };
    Ok(convert(html, &options))
}

/// The value of an option, when it has one.
fn option<T: FromNapiValue>(options: &Object<'_>, name: &str) -> Result<Option<T>> {
    options
        .get(name)
        .map_err(|error| Error::new(Status::InvalidArg, format!("{name}: {}", error.reason)))
}

/// The value of an option that takes one of a few, by the names JavaScript has for them.
fn choice<T: Copy + Default>(options: &Object<'_>, name: &str, choices: &[(&str, T)]) -> Result<T> {
    let Some(value) = option::<String>(options, name)? else {
        return Ok(T::default());
    };
    let chosen = choices.iter().find(|(choice, _)| *choice == value);
    chosen.map(|(_, chosen)| *chosen).ok_or_else(|| {
        let choices: Vec<String> =
            choices.iter().map(|(choice, _)| format!("\"{choice}\"")).collect();
        let reason = format!("{name}: expected {}, got \"{value}\"", choices.join(" or "));
        Error::new(Status::InvalidArg, reason)
    })
}
