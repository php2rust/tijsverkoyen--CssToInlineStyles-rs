//! tests/CssToInlineStylesTest.php: names, inputs and expected strings are
//! PHPUnit's.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles tests/CssToInlineStylesTest.php

use php2rust_css_to_inline_styles::CssToInlineStyles;
use php2rust_css_to_inline_styles::php_dom_html::{self, Attribute, Document, Kind};
use php2rust_css_to_inline_styles::property::Property;

use crate::{strip_tags, trim};

fn css_to_inline_styles() -> CssToInlineStyles {
    CssToInlineStyles::new()
}

/// `$document->createElement($name, $value)` on a new `DOMDocument`.
fn create_element(name: &str, value: &str) -> (Document, usize) {
    let mut document = Document::new();
    let element = document.create(Kind::Element {
        name: name.to_owned(),
        attributes: Vec::new(),
    });
    document.append_text(element, value);
    (document, element)
}

/// `appendChild()` to the document, then `trim($document->saveHTML())`.
fn save(mut document: Document, element: usize) -> String {
    document.append(0, element);
    let html = php_dom_html::save_html(&document, false).unwrap();
    trim(&String::from_utf8(html).unwrap()).to_owned()
}

#[test]
fn testNoXMLHeaderPresent() {
    let html = css_to_inline_styles()
        .convert(
            b"<!DOCTYPE html><html><body><p>foo</p></body></html>",
            Some(b""),
        )
        .unwrap();
    assert!(!html.windows(5).any(|w| w == b"<?xml"));
}

#[test]
fn testApplyNoStylesOnElement() {
    let (mut document, element) = create_element("a", "foo");
    css_to_inline_styles()
        .inline_css_on_element(&mut document, element, &[])
        .unwrap();

    assert_eq!(save(document, element), "<a>foo</a>");
}

#[test]
fn testApplyBasicStylesOnElement() {
    let (mut document, element) = create_element("a", "foo");
    css_to_inline_styles()
        .inline_css_on_element(
            &mut document,
            element,
            &[Property::new("padding", "5px", None)],
        )
        .unwrap();

    assert_eq!(
        save(document, element),
        r#"<a style="padding: 5px;">foo</a>"#
    );
}

#[test]
fn testApplyBasicStylesOnElementWithInlineStyles() {
    let (mut document, element) = create_element("a", "foo");
    document.set_attribute(
        element,
        Attribute {
            name: "style".to_owned(),
            value: Some("color: green; border: 1px;".to_owned()),
        },
    );
    css_to_inline_styles()
        .inline_css_on_element(
            &mut document,
            element,
            &[
                Property::new("border-bottom", "5px", None),
                Property::new("border", "2px", None),
            ],
        )
        .unwrap();

    assert_eq!(
        save(document, element),
        r#"<a style="border-bottom: 5px; color: green; border: 1px;">foo</a>"#
    );
}

#[test]
fn testBasicRealHTMLExample() {
    let html = b"<!doctype html><html><head><style>body{color:blue}</style></head><body><p>foo</p></body></html>";
    let css = b"p { color: red; }";
    let expected = r#"<!doctype html>
<html>
<head><style>body{color:blue}</style></head>
<body style="color: blue;"><p style="color: red;">foo</p></body>
</html>"#;

    assert_eq!(
        String::from_utf8(css_to_inline_styles().convert(html, Some(css)).unwrap()).unwrap(),
        expected
    );
}

#[test]
fn testSimpleElementSelector() {
    assert_correct_conversion(
        r#"<div style="display: none;"></div>"#,
        "<div></div>",
        Some("div { display: none; }"),
    );
}

#[test]
fn testSimpleCssSelector() {
    assert_correct_conversion(
        r#"<a class="test-class" style="background-color: #aaa; text-decoration: none;">nodeContent</a>"#,
        r#"<a class="test-class">nodeContent</a>"#,
        Some(".test-class { background-color: #aaa; text-decoration: none; }"),
    );
}

#[test]
fn testSimpleIdSelector() {
    assert_correct_conversion(
        r#"<div id="div1" style="border: 1px solid red;"></div>"#,
        r#"<div id="div1">"#,
        Some("#div1 { border: 1px solid red; }"),
    );
}

#[test]
fn testInlineStylesBlock() {
    let html = r#"<html>
<head>
    <style type="text/css">
      a {
        padding: 10px;
        margin: 0;
      }
    </style>
</head>
<body>
    <a></a>
</body>
</html>"#;
    assert_correct_conversion(r#"<a style="padding: 10px; margin: 0;"></a>"#, html, None);
}

#[test]
fn testSpecificity() {
    let html = r#"<a class="one" id="ONE" style="padding: 100px;">
  <img class="two" id="TWO" style="padding-top: 30px;">
</a>"#;
    let css = "a.one  {
  border-bottom: 2px;
  height: 20px;
}

a {
  border: 1px solid red;
  padding: 10px;
  margin: 20px;
  width: 10px !important;
  height: 10px;
}

.one {
  padding: 15px;
  width: 20px !important;
  height: 5px;
}

#ONE {
  margin: 10px;
  width: 30px;
}

img {
  padding: 0;
}

a img {
  border: none;
}

img {
  border: 2px solid green;
  padding-bottom: 20px;
}

img {
  padding: 0;
}";
    let expected = r#"<a class="one" id="ONE" style="border: 1px solid red; width: 20px !important; border-bottom: 2px; height: 20px; margin: 10px; padding: 100px;">
  <img class="two" id="TWO" style="padding-bottom: 20px; padding: 0; border: none; padding-top: 30px;">
</a>"#;
    assert_correct_conversion(expected, html, Some(css));
}

#[test]
fn testEqualSpecificity() {
    assert_correct_conversion(
        r#"<div class="one" style="display: inline;"></div>"#,
        r#"<div class="one"></div>"#,
        Some(
            " .one { display: inline; } a > strong {} a {} a {} a {} a {} a {} a {}a {} img { display: block; }",
        ),
    );
}

#[test]
fn testInvalidSelector() {
    let html = "<p></p>";
    assert_correct_conversion(html, html, Some(" p&@*$%& { display: inline; }"));
}

/// `trim(strip_tags($this->cssToInlineStyles->convert($text)))`.
fn convert_text(text: &str) -> String {
    let html = css_to_inline_styles()
        .convert(text.as_bytes(), None)
        .unwrap();
    trim(&strip_tags(&String::from_utf8(html).unwrap())).to_owned()
}

#[test]
fn testHtmlEncoding() {
    let text = "Žluťoučký kůň pije pivo nebo jak to je dál";
    assert_eq!(convert_text(text), text);
}

#[test]
fn testSpecialCharacters() {
    let text = "1 &lt; 2";
    assert_eq!(convert_text(text), text);
}

#[test]
fn testSpecialCharactersExplicit() {
    let text = "&amp;lt;script&amp;&gt;";
    assert_eq!(convert_text(text), text);
}

#[test]
fn testSelfClosingTags() {
    assert_correct_conversion("<br>", "<br>", Some(""));
}

#[test]
fn testConversionAsciiRegular() {
    assert_correct_conversion("<p>~</p>", "~", Some(""));
}

#[test]
fn testConversionAsciiDelete() {
    assert_correct_conversion("<p>\u{007F}</p>", "\u{007F}", Some(""));
}

#[test]
fn testConversionLowestCodepoint() {
    assert_correct_conversion("<p>\u{0080}</p>", "\u{0080}", Some(""));
}

#[test]
fn testConversionHighestCodepoint() {
    assert_correct_conversion("<p>\u{10FFFF}</p>", "\u{10FFFF}", Some(""));
}

#[test]
fn testMB4character() {
    assert_correct_conversion("<p>🇳🇱</p>", "🇳🇱", Some(""));
}

fn assert_correct_conversion(expected: &str, html: &str, css: Option<&str>) {
    let converted = css_to_inline_styles()
        .convert(html.as_bytes(), css.map(str::as_bytes))
        .unwrap();
    assert_eq!(
        get_body_content(&String::from_utf8(converted).unwrap()).as_deref(),
        Some(expected)
    );
}

/// `preg_match('|<body>(.*)</body>|ims', $html, $matches)`: the trimmed
/// text between the first `<body>` and the last `</body>`, ASCII case
/// ignored.
fn get_body_content(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<body>")? + "<body>".len();
    let end = lower.rfind("</body>")?;
    (start <= end).then(|| trim(&html[start..end]).to_owned())
}
