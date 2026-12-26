//! tests/Css/Property/ProcessorTest.php: names, inputs and assertions are
//! PHPUnit's.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles tests/Css/Property/ProcessorTest.php

use php2rs_tijsverkoyen_css_to_inline_styles::property::{Processor, Property};

const BASE64: &str = "R0lGODlhEAAQAMQAAORHHOVSKudfOulrSOp3WOyDZu6QdvCchPGolfO0o/XBs/fNwfjZ0frl3/zy7////wAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACH5BAkAABAALAAAAAAQABAAAAVVICSOZGlCQAosJ6mu7fiyZeKqNKToQGDsM8hBADgUXoGAiqhSvp5QAnQKGIgUhwFUYLCVDFCrKUE1lBavAViFIDlTImbKC5Gm2hB0SlBCBMQiB0UjIQA7";

#[test]
fn testMostBasicProperty() {
    assert_eq!(
        Processor::new().split_into_separate_properties(b"padding: 0;"),
        [b"padding: 0".to_vec()]
    );
}

#[test]
fn testInvalidProperty() {
    assert_eq!(Processor::new().convert_to_object(b"foo:", None), None);
}

#[test]
fn testBase64ContainsSemiColon() {
    let properties_string = format!(
        "            background:\n                url(data:image/gif;base64,{BASE64})\n                no-repeat\n                left center;\n            padding: 5px 0 5px 25px;"
    );

    assert_eq!(
        Processor::new().split_into_separate_properties(properties_string.as_bytes()),
        [
            format!("background: url(data:image/gif;base64,{BASE64}) no-repeat left center")
                .into_bytes(),
            b"padding: 5px 0 5px 25px".to_vec(),
        ]
    );
}

#[test]
fn testBuildingPropertiesString() {
    let properties = [
        Property::new("padding", "5px", None),
        Property::new("display", "block", None),
    ];

    assert_eq!(
        Processor::new().build_properties_string(&properties),
        b"padding: 5px; display: block;"
    );
}

#[test]
fn testFaultyProperties() {
    assert_eq!(Processor::new().convert_to_object(b"foo", None), None);
    assert_eq!(Processor::new().convert_to_object(b"foo:", None), None);
}
