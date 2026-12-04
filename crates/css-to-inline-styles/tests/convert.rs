//! `CssToInlineStyles::convert()` on the recorder's edge cases, against
//! what PHP 8.4.27 on libxml2 2.9.14 gave (`data/convert.json`,
//! `scripts/record.sh`).
//!
//! Upstream: none

use std::str;

use php2rust_css_to_inline_styles::CssToInlineStyles;
use serde_json::Value;

/// A recorded string: JSON text, or `{"hex": ...}` for bytes that are
/// not UTF-8.
fn bytes(value: &Value) -> Option<Vec<u8>> {
    match value {
        Value::Null => None,
        Value::String(s) => Some(s.clone().into_bytes()),
        Value::Object(o) => {
            let hex = o["hex"].as_str().unwrap().as_bytes();
            Some(
                hex.chunks(2)
                    .map(|p| u8::from_str_radix(str::from_utf8(p).unwrap(), 16).unwrap())
                    .collect(),
            )
        }
        _ => panic!("not a recorded string: {value}"),
    }
}

/// Cases this port refuses (README, "Not supported"): PHP writes CSS bytes
/// that are not UTF-8 into the `style` attribute as they are, which
/// php2rust-dom-html's `String` values cannot hold.
const REFUSED: &[&str] = &["invalid UTF-8 css"];

#[test]
fn convert_matches_php() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("data/convert.json")).unwrap();
    let converter = CssToInlineStyles::new();
    let mut failures = Vec::new();
    for case in &cases {
        let name = case["name"].as_str().unwrap();
        let html = bytes(&case["html"]).unwrap();
        let css = bytes(&case["css"]);
        let got = match converter.convert(&html, css.as_deref()) {
            Ok(out) => Ok(out),
            Err(e) => Err(e
                .php_class()
                .map_or_else(|| format!("refused: {e}"), |class| format!("{class}: {e}"))),
        };
        let expected = case.get("result").map_or_else(
            || Err(case["error"].as_str().unwrap().to_owned()),
            |r| Ok(bytes(r).unwrap()),
        );
        if REFUSED.contains(&name) {
            assert!(
                matches!(&got, Err(e) if e.starts_with("refused: ")),
                "{name} is no longer refused: {got:?}"
            );
            continue;
        }
        if got != expected {
            failures.push(format!(
                "{name}:\n  php:  {:?}\n  rust: {:?}",
                expected.as_ref().map(|b| String::from_utf8_lossy(b)),
                got.as_ref().map(|b| String::from_utf8_lossy(b)),
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {} cases differ:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}
