//! The integration tests, one binary (Cargo.toml `autotests = false`).
//!
//! Upstream: none

#![allow(
    non_snake_case,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::literal_string_with_formatting_args
)]

mod convert;
mod css_processor_test;
mod css_to_inline_styles_test;
mod differences_test;
mod property_processor_test;
mod property_test;
mod rule_processor_test;
mod rule_test;

/// PHP's `trim()`.
fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// PHP's `strip_tags()` for the documents these tests convert: each tag,
/// doctype and comment from its `<` to the next `>` removed.
fn strip_tags(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for c in html.chars() {
        match (in_tag, c) {
            (false, '<') => in_tag = true,
            (true, '>') => in_tag = false,
            (false, c) => out.push(c),
            (true, _) => {}
        }
    }
    out
}
