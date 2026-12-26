//! tests/Css/Rule/RuleTest.php: names, inputs and assertions are
//! PHPUnit's.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles tests/Css/Rule/RuleTest.php

use php2rs_tijsverkoyen_css_to_inline_styles::Specificity;
use php2rs_tijsverkoyen_css_to_inline_styles::property::Property;
use php2rs_tijsverkoyen_css_to_inline_styles::rule::Rule;

#[test]
fn testGetters() {
    let property = Property::new("padding", "5px", None);
    let specificity = Specificity::new(0, 0, 0);

    let rule = Rule::new("a", vec![property.clone()], specificity, 1);

    assert_eq!(rule.selector(), b"a");
    assert_eq!(rule.properties(), [property]);
    assert_eq!(rule.specificity(), &specificity);
    assert_eq!(rule.order(), 1);
}
