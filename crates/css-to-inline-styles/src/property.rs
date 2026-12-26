//! A CSS declaration (`Property`) and the processor that splits a
//! declaration block into them.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles src/Css/Property/Property.php src/Css/Property/Processor.php

use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use symfony_css_selector::node::Specificity;

use crate::php::{self, Pattern};

/// One declaration: `name: value;`, with the specificity of the rule it
/// came from (`None` for an inline `style` attribute).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Property {
    name: Vec<u8>,
    value: Vec<u8>,
    original_specificity: Option<Specificity>,
}

impl Property {
    /// `new Property($name, $value, $specificity)`.
    pub fn new(
        name: impl Into<Vec<u8>>,
        value: impl Into<Vec<u8>>,
        specificity: Option<Specificity>,
    ) -> Self {
        Self {
            name: name.into(),
            value: value.into(),
            original_specificity: specificity,
        }
    }

    /// `getName()`.
    pub fn name(&self) -> &[u8] {
        &self.name
    }

    /// `getValue()`.
    pub fn value(&self) -> &[u8] {
        &self.value
    }

    /// `getOriginalSpecificity()`.
    pub const fn original_specificity(&self) -> Option<&Specificity> {
        self.original_specificity.as_ref()
    }

    /// `isImportant()`: the value contains `!important` in any case.
    pub fn is_important(&self) -> bool {
        php::contains_ignore_ascii_case(&self.value, b"!important")
    }

    /// `toString()`: `name: value;`.
    pub fn to_bytes(&self) -> Vec<u8> {
        [&self.name[..], b": ", &self.value, b";"].concat()
    }
}

static COMMENT: Pattern = LazyLock::new(|| Pcre::new(br"|/\*.*?\*/|").ok());
static SPACES: Pattern = LazyLock::new(|| Pcre::new(br"/\s\s+/").ok());

/// `Css\Property\Processor`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Processor;

#[expect(
    clippy::unused_self,
    reason = "upstream's instance methods; the processors hold no state"
)]
impl Processor {
    /// `new Processor()`.
    pub const fn new() -> Self {
        Self
    }

    /// `splitIntoSeparateProperties()`: the declarations of a block,
    /// trimmed; one that starts with `base64,` is joined back to the one
    /// before it (the `;` of a data URI).
    pub fn split_into_separate_properties(self, properties_string: &[u8]) -> Vec<Vec<u8>> {
        let properties_string = cleanup(properties_string);
        let mut properties: Vec<Vec<u8>> = php::explode(b';', &properties_string)
            .into_iter()
            .map(<[u8]>::to_vec)
            .collect();
        let mut keys_to_remove = Vec::new();
        for i in 0..properties.len() {
            properties[i] = php::trim(&properties[i]).to_vec();
            if let Some(next) = properties.get(i + 1)
                && php::trim(next).starts_with(b"base64,")
            {
                let next = php::trim(next).to_vec();
                properties[i].push(b';');
                properties[i].extend_from_slice(&next);
                keys_to_remove.push(i + 1);
            }
        }
        properties
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !keys_to_remove.contains(i))
            .map(|(_, p)| p)
            .collect()
    }

    /// `convertToObject()`: `None` without a `:` or with an empty value.
    pub fn convert_to_object(
        self,
        property: &[u8],
        specificity: Option<&Specificity>,
    ) -> Option<Property> {
        let colon = property.iter().position(|&b| b == b':')?;
        let name = php::trim(&property[..colon]);
        let value = php::trim(&property[colon + 1..]);
        if value.is_empty() {
            return None;
        }
        Some(Property::new(name, value, specificity.copied()))
    }

    /// `convertArrayToObjects()`: the declarations that convert.
    pub fn convert_array_to_objects<P: AsRef<[u8]>>(
        self,
        properties: &[P],
        specificity: Option<&Specificity>,
    ) -> Vec<Property> {
        properties
            .iter()
            .filter_map(|p| self.convert_to_object(p.as_ref(), specificity))
            .collect()
    }

    /// `buildPropertiesString()`: the declarations joined by spaces.
    pub fn build_properties_string(self, properties: &[Property]) -> Vec<u8> {
        properties
            .iter()
            .map(Property::to_bytes)
            .collect::<Vec<_>>()
            .join(&b' ')
    }
}

/// `cleanup()`: line breaks dropped, tabs as spaces, `"` as `'`, comments
/// dropped, runs of whitespace as one space, trimmed, trailing `;`s
/// dropped.
fn cleanup(string: &[u8]) -> Vec<u8> {
    let string = php::replace_bytes(string, b"\r\n", b"");
    let string = php::replace_bytes(&string, b"\t", b" ");
    let string = php::replace_bytes(&string, b"\"", b"'");
    let string = php::preg_replace(&COMMENT, b"", &string);
    let string = php::preg_replace(&SPACES, b" ", &string);
    php::rtrim_byte(php::trim(&string), b';').to_vec()
}
