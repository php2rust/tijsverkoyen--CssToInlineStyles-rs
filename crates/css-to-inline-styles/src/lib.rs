//! A port of tijsverkoyen/css-to-inline-styles: the rules of a style
//! sheet and of the HTML's `<style>` elements written into the `style`
//! attributes of the elements they select.
//!
//! The HTML is loaded and saved as PHP's `DOMDocument::loadHTML()` and
//! `saveHTML()` do on libxml2 2.9.14 (php2rust-dom-html), the selectors are
//! translated by symfony-css-selector and the XPath is evaluated by the
//! xpath-eval crate ([`xpath`]).
//!
//! Upstream: tijsverkoyen/css-to-inline-styles src/CssToInlineStyles.php

pub mod css;
mod php;
pub mod property;
pub mod rule;
mod xpath;

use std::{error, fmt};

pub use php_dom_html;
use php_dom_html::{Attribute, Document, LoadError, NodeId};
use symfony_css_selector::CssSelectorConverter;
pub use symfony_css_selector::node::Specificity;

use crate::css::Processor;
use crate::property::{Processor as PropertyProcessor, Property};
use crate::rule::{Processor as RuleProcessor, Rule};

/// What PHP throws, and what this port does not do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// `''` as the HTML: `DOMDocument::loadHTML()`'s `ValueError`.
    EmptyHtml,
    /// The HTML has no element: `RuntimeException`.
    EmptyDocument,
    /// `preg_match_all()` failed on a selector: `RuntimeException`.
    Specificity,
    /// The HTML holds a construct php2rust-dom-html does not load as
    /// libxml would.
    UnsupportedHtml,
    /// A `style` attribute would get bytes that are not UTF-8, which
    /// php2rust-dom-html's tree cannot hold.
    NonUtf8Style,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::EmptyHtml => LoadError::MESSAGE,
            Self::EmptyDocument => "Failed to get HTML from empty document.",
            Self::Specificity => "Failed to calculate specificity based on selector.",
            Self::UnsupportedHtml => "this HTML is not supported by php2rust-dom-html",
            Self::NonUtf8Style => "a style attribute that is not UTF-8 is not supported",
        })
    }
}

impl Error {
    /// The class PHP throws, for the errors PHP throws.
    pub const fn php_class(self) -> Option<&'static str> {
        match self {
            Self::EmptyHtml => Some("ValueError"),
            Self::EmptyDocument | Self::Specificity => Some("RuntimeException"),
            Self::UnsupportedHtml | Self::NonUtf8Style => None,
        }
    }
}

impl error::Error for Error {}

/// `CssToInlineStyles`.
pub struct CssToInlineStyles {
    css_converter: CssSelectorConverter,
}

impl Default for CssToInlineStyles {
    fn default() -> Self {
        Self::new()
    }
}

impl CssToInlineStyles {
    /// `new CssToInlineStyles()`.
    pub fn new() -> Self {
        Self {
            css_converter: CssSelectorConverter::new(true),
        }
    }

    /// `convert($html, $css)`: the rules of the `<style>` elements, then
    /// those of `css`, inlined; the doctype (`<!doctype html>` for HTML5),
    /// a newline, and the document element as `saveHTML()` writes it
    /// with `formatOutput`.
    ///
    /// # Errors
    ///
    /// See [`Error`].
    pub fn convert(&self, html: &[u8], css: Option<&[u8]>) -> Result<Vec<u8>, Error> {
        let mut document = create_dom_document_from_html(html)?;
        let processor = Processor::new();

        // get all styles from the style-tags
        let mut rules =
            processor.get_rules(&processor.get_css_from_style_tags(html), Vec::new())?;

        if let Some(css) = css {
            rules = processor.get_rules(css, rules)?;
        }

        self.inline(&mut document, rules)?;

        get_html_from_document(&mut document)
    }

    /// `inlineCssOnElement($element, $properties)`: the element's `style`
    /// set to `properties` (the last of each name, in the position of its
    /// first) not already in it, followed by its own declarations; nothing
    /// changes for no properties.
    ///
    /// # Errors
    ///
    /// [`Error::NonUtf8Style`].
    pub fn inline_css_on_element(
        &self,
        document: &mut Document,
        element: NodeId,
        properties: &[Property],
    ) -> Result<(), Error> {
        if properties.is_empty() {
            return Ok(());
        }

        let mut inline_properties = Vec::new();
        for property in self.get_inline_styles(document, element) {
            set_by_name(&mut inline_properties, property);
        }

        let mut css_properties = Vec::new();
        for property in properties {
            if !inline_properties
                .iter()
                .any(|p| p.name() == property.name())
            {
                set_by_name(&mut css_properties, property.clone());
            }
        }

        let rules: Vec<Vec<u8>> = css_properties
            .iter()
            .chain(&inline_properties)
            .map(Property::to_bytes)
            .collect();
        let style = String::from_utf8(rules.join(&b' ')).map_err(|_| Error::NonUtf8Style)?;
        document.set_attribute(
            element,
            Attribute {
                name: "style".to_owned(),
                value: Some(style),
            },
        );
        Ok(())
    }

    /// `getInlineStyles($element)`: the declarations of its `style`
    /// attribute.
    #[expect(clippy::unused_self, reason = "upstream's instance method")]
    pub fn get_inline_styles(&self, document: &Document, element: NodeId) -> Vec<Property> {
        let processor = PropertyProcessor::new();
        let style = document
            .attribute(element, "style")
            .map_or("", Attribute::value);
        processor.convert_array_to_objects(
            &processor.split_into_separate_properties(style.as_bytes()),
            None,
        )
    }

    /// `inline()`: the rules by specificity, then order; each element
    /// selected gets the declarations that win, then they are inlined in
    /// the order the elements were first selected.
    fn inline(&self, document: &mut Document, mut rules: Vec<Rule>) -> Result<(), Error> {
        if rules.is_empty() {
            return Ok(());
        }

        // SplObjectStorage: the elements in the order they were added.
        let mut property_storage: Vec<(NodeId, Vec<Property>)> = Vec::new();

        rules.sort_by(RuleProcessor::sort_on_specificity);

        for rule in &rules {
            let Ok(expression) = self.css_converter.to_xpath(rule.selector()) else {
                continue;
            };

            let Some(elements) = xpath::query_elements(document, &expression) else {
                continue;
            };

            for element in elements {
                if let Some((_, applied)) = property_storage.iter_mut().find(|(e, _)| *e == element)
                {
                    calculate_properties_to_be_applied(rule.properties(), applied);
                } else {
                    let mut applied = Vec::new();
                    calculate_properties_to_be_applied(rule.properties(), &mut applied);
                    property_storage.push((element, applied));
                }
            }
        }

        for (element, properties) in &property_storage {
            self.inline_css_on_element(document, *element, properties)?;
        }
        Ok(())
    }
}

/// `$array[$property->getName()] = $property`: replaced in place, or
/// added at the end.
fn set_by_name(properties: &mut Vec<Property>, property: Property) {
    if let Some(existing) = properties.iter_mut().find(|p| p.name() == property.name()) {
        *existing = property;
    } else {
        properties.push(property);
    }
}

/// `createDomDocumentFromHtml()`: `loadHTML()` of the HTML with every
/// character above U+007F as a character reference.
fn create_dom_document_from_html(html: &[u8]) -> Result<Document, Error> {
    php_dom_html::load_html(&php::encode_numeric_entities(html)).map_err(|e| match e {
        LoadError::Empty => Error::EmptyHtml,
        LoadError::Refused => Error::UnsupportedHtml,
    })
}

/// `getHtmlFromDocument()`.
fn get_html_from_document(document: &mut Document) -> Result<Vec<u8>, Error> {
    // retrieve the document element
    // we do it this way to preserve the utf-8 encoding
    let html_element = document.document_element().ok_or(Error::EmptyDocument)?;

    let html = php_dom_html::save_html_node(document, html_element, true);
    let html = php::trim(&html);

    // retrieve the doctype
    document.remove_child(0, html_element);
    let doctype = php_dom_html::save_html(document, true).unwrap_or_default();
    let mut doctype = php::trim(&doctype).to_vec();

    // if it is the html5 doctype convert it to lowercase
    if doctype == b"<!DOCTYPE html>" {
        doctype.make_ascii_lowercase();
    }

    Ok([&doctype[..], b"\n", html].concat())
}

/// `calculatePropertiesToBeApplied()`: each property replaces one of the
/// same name unless that one is `!important` and it is not; an
/// `!important` one replaces one that is not; otherwise the one of equal
/// or higher specificity wins. A replaced property moves to the end.
fn calculate_properties_to_be_applied(properties: &[Property], css_properties: &mut Vec<Property>) {
    for property in properties {
        let Some(i) = css_properties
            .iter()
            .position(|p| p.name() == property.name())
        else {
            css_properties.push(property.clone());
            continue;
        };
        let existing = &css_properties[i];

        //skip check to overrule if existing property is important and current is not
        if existing.is_important() && !property.is_important() {
            continue;
        }

        //overrule if current property is important and existing is not, else check specificity
        let overrule = (!existing.is_important() && property.is_important())
            || match (
                existing.original_specificity(),
                property.original_specificity(),
            ) {
                (Some(a), Some(b)) => a.compare_to(b) <= 0,
                // Properties created for parsed CSS always have their
                // associated specificity.
                _ => false,
            };

        if overrule {
            css_properties.remove(i);
            css_properties.push(property.clone());
        }
    }
}
