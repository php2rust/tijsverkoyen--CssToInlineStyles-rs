//! tests/Css/Rule/ProcessorTest.php: names, inputs and assertions are
//! PHPUnit's.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles tests/Css/Rule/ProcessorTest.php

use php2rs_tijsverkoyen_css_to_inline_styles::Specificity;
use php2rs_tijsverkoyen_css_to_inline_styles::rule::Processor;

/// The assertions on `convertToObjects($css, 1)` of one rule.
fn assert_rule(css: &str, selector: &str, properties: &[(&str, &str)]) {
    let rules = Processor::new()
        .convert_to_objects(css.as_bytes(), 1)
        .unwrap();

    assert_eq!(rules.len(), 1);
    assert_eq!(rules[0].selector(), selector.as_bytes());
    assert_eq!(rules[0].properties().len(), properties.len());
    for (property, (name, value)) in rules[0].properties().iter().zip(properties) {
        assert_eq!(property.name(), name.as_bytes());
        assert_eq!(property.value(), value.as_bytes());
    }
    assert_eq!(rules[0].order(), 1);
}

#[test]
fn testMostBasicRule() {
    let css = "            a {
                padding: 5px;
                display: block;
            }";
    assert_rule(css, "a", &[("padding", "5px"), ("display", "block")]);
}

#[test]
fn testMaintainOrderOfProperties() {
    let css = "            div {
                width: 200px;
                _width: 211px;
            }";
    assert_rule(css, "div", &[("width", "200px"), ("_width", "211px")]);
}

fn specificity(selector: &str) -> Specificity {
    Processor::new()
        .calculate_specificity_based_on_a_selector(selector.as_bytes())
        .unwrap()
}

#[test]
fn testSingleIdSelector() {
    assert_eq!(specificity("#foo"), Specificity::new(1, 0, 0));
}

#[test]
fn testSingleClassSelector() {
    assert_eq!(specificity(".foo"), Specificity::new(0, 1, 0));
}

#[test]
fn testSingleElementSelector() {
    assert_eq!(specificity("a"), Specificity::new(0, 0, 1));
}
