//! tests/Css/ProcessorTest.php: names, inputs and assertions are
//! PHPUnit's; `data/test.css` is upstream's `tests/Css/test.css`.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles tests/Css/ProcessorTest.php

use php2rs_tijsverkoyen_css_to_inline_styles::css::Processor;
use php2rs_tijsverkoyen_css_to_inline_styles::rule::Rule;

fn get_rules(css: &str) -> Vec<Rule> {
    Processor::new()
        .get_rules(css.as_bytes(), Vec::new())
        .unwrap()
}

/// The assertions on a stylesheet whose only rule is `a { property:
/// value; ... }`.
fn assert_single_a_rule(rules: &[Rule], properties: &[(&str, &str)]) {
    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].selector(), b"a");
    assert_eq!(rules[0].properties().len(), properties.len());
    for (property, (name, value)) in rules[0].properties().iter().zip(properties) {
        assert_eq!(property.name(), name.as_bytes());
        assert_eq!(property.value(), value.as_bytes());
    }
    assert_eq!(rules[0].order(), 1);
}

#[test]
fn testCssWithOneRule() {
    let css = "            a {
                padding: 5px;
                display: block;
            }";

    assert_single_a_rule(&get_rules(css), &[("padding", "5px"), ("display", "block")]);
}

#[test]
fn testCssWithComments() {
    let css = "a {
    padding: 5px;
    display: block;
}
/* style the titles */
h1 {
    color: rebeccapurple;
}
/* end of title styles */";

    let rules = get_rules(css);

    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].selector(), b"a");
    assert_eq!(rules[0].properties().len(), 2);
    assert_eq!(rules[0].order(), 1);
    assert_eq!(rules[1].selector(), b"h1");
    assert_eq!(rules[1].properties().len(), 1);
    assert_eq!(rules[1].order(), 2);
}

#[test]
fn testCssWithMediaQueries() {
    let css = "@media (max-width: 600px) {
    a {
        color: green;
    }
}

a {
  color: red;
}";

    assert_single_a_rule(&get_rules(css), &[("color", "red")]);
}

#[test]
fn testCssWithBigMediaQueries() {
    let css = include_str!("data/test.css");
    let rules = get_rules(css);

    assert_eq!(rules.len(), 414);
}

#[test]
fn testMakeSureMediaQueriesAreRemoved() {
    for css in [
        "@media tv and (min-width: 700px) and (orientation: landscape) {.foo {display: none;}}",
        "@media (min-width: 700px), handheld and (orientation: landscape) {.foo {display: none;}}",
        "@media not screen and (color), print and (color)",
        "@media screen and (min-aspect-ratio: 1/1) {.foo {display: none;}}",
        "@media screen and (device-aspect-ratio: 16/9), screen and (device-aspect-ratio: 16/10) {.foo {display: none;}}",
    ] {
        assert!(get_rules(css).is_empty(), "{css}");
    }
}

#[test]
fn testCssWithCharset() {
    let css = r#"@charset "UTF-8";
a {
  color: red;
}"#;

    assert_single_a_rule(&get_rules(css), &[("color", "red")]);
}

fn get_css_from_style_tags(html: &str) -> Vec<u8> {
    Processor::new().get_css_from_style_tags(html.as_bytes())
}

#[test]
fn testSimpleStyleTagsInHtml() {
    let html = "                    <html>
    <head>
        <style>
            p { color: #F00; }
        </style>
    </head>
    <body>
        <p>foo</p>
    </body>
    </html>";
    assert_eq!(get_css_from_style_tags(html), b"p { color: #F00; }\n");
}

#[test]
fn testStyleTagsWithAttributeInHtml() {
    let html = r#"                    <html>
    <head>
        <style type="text/css">
            p { color: #F00; }
        </style>
    </head>
    <body>
        <p>foo</p>
    </body>
    </html>"#;
    assert_eq!(get_css_from_style_tags(html), b"p { color: #F00; }\n");
}

#[test]
fn testMultipleStyleTagsInHtml() {
    let html = "                    <html>
    <head>
        <style>
            p { color: #F00; }
        </style>
    </head>
    <body>
        <style>
            p { color: #0F0; }
        </style>
        <p>foo</p>
    </body>
    </html>";
    assert_eq!(
        get_css_from_style_tags(html),
        b"p { color: #F00; }\np { color: #0F0; }\n"
    );
}

#[test]
fn testWeirdTagsInHtml() {
    let html = "                    <html>
    <head>
        <!-- weird tag name starting with style -->
        <stylesheet></stylesheet>
        <style>
            p { color: #F00; }
        </style>
    </head>
    <body>
        <p>foo</p>
    </body>
    </html>";
    assert_eq!(get_css_from_style_tags(html), b"p { color: #F00; }\n");
}

#[test]
fn testStyleTagsInCommentInHtml() {
    let html = "                    <html>
    <head>
        <style>
            p { color: #F00; }
        </style>
<!--
        <style>
            p { color: #0F0; }
        </style>
-->
<!--[if mso]>
        <style>
            p { color: #00F; }
        </style>
<![endif]-->
    </head>
    <body>
        <p>foo</p>
    </body>
    </html>";
    assert_eq!(get_css_from_style_tags(html), b"p { color: #F00; }\n");
}
