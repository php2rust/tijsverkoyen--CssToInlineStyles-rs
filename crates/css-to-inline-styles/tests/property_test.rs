//! tests/Css/Property/PropertyTest.php: names, inputs and assertions are
//! PHPUnit's.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles tests/Css/Property/PropertyTest.php

use php2rs_tijsverkoyen_css_to_inline_styles::property::Property;

#[test]
fn testGetters() {
    let property = Property::new("padding", "5px", None);

    assert_eq!(property.name(), b"padding");
    assert_eq!(property.value(), b"5px");
}

#[test]
fn testSimplePropertyToString() {
    let property = Property::new("padding", "5px", None);

    assert_eq!(property.to_bytes(), b"padding: 5px;");
}

#[test]
fn testIfImportantIsDetected() {
    let property = Property::new("padding", "5px !important", None);
    assert!(property.is_important());

    let property = Property::new("padding", "5px", None);
    assert!(!property.is_important());
}
