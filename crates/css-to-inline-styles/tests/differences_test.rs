//! The behaviour in `docs/differences.md` that no other test fixes.
//!
//! Upstream: none

use php2rs_tijsverkoyen_css_to_inline_styles::CssToInlineStyles;

fn is_red(selector: &str) -> bool {
    let css = format!("{selector} {{ color: red; }}");
    let html = CssToInlineStyles::new()
        .convert(b"<p class=\"a\">x</p>", Some(css.as_bytes()))
        .unwrap();
    String::from_utf8(html).unwrap().contains("color: red;")
}

/// PHP inlines the rule for 300 classes too.
#[test]
fn a_selector_with_too_many_conditions_is_ignored() {
    assert!(is_red(&format!("p{}", ".a".repeat(20))));
    assert!(!is_red(&format!("p{}", ".a".repeat(60))));
}
