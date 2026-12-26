//! A CSS rule for one selector (`Rule`) and the processor that splits a
//! style sheet into them and computes their specificity.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles src/Css/Rule/Rule.php src/Css/Rule/Processor.php

use std::cmp::Ordering;
use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;
use symfony_css_selector::node::Specificity;

use crate::Error;
use crate::php::{self, Pattern};
use crate::property::{Processor as PropertyProcessor, Property};

/// One selector with its declarations, its specificity and the position
/// of its rule in the style sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    selector: Vec<u8>,
    properties: Vec<Property>,
    specificity: Specificity,
    order: i64,
}

impl Rule {
    /// `new Rule($selector, $properties, $specificity, $order)`.
    pub fn new(
        selector: impl Into<Vec<u8>>,
        properties: Vec<Property>,
        specificity: Specificity,
        order: i64,
    ) -> Self {
        Self {
            selector: selector.into(),
            properties,
            specificity,
            order,
        }
    }

    /// `getSelector()`.
    pub fn selector(&self) -> &[u8] {
        &self.selector
    }

    /// `getProperties()`.
    pub fn properties(&self) -> &[Property] {
        &self.properties
    }

    /// `getSpecificity()`.
    pub const fn specificity(&self) -> &Specificity {
        &self.specificity
    }

    /// `getOrder()`.
    pub const fn order(&self) -> i64 {
        self.order
    }
}

static COMMENT: Pattern = LazyLock::new(|| Pcre::new(br"|/\*.*?\*/|").ok());
static SPACES: Pattern = LazyLock::new(|| Pcre::new(br"/\s\s+/").ok());
static ID: Pattern = LazyLock::new(|| Pcre::new(br"/  \#/ix").ok());
static CLASS_ATTRIBUTE_PSEUDO_CLASS: Pattern = LazyLock::new(|| {
    Pcre::new(
        br"/  (\.[\w]+)                     # classes
                        |
                        \[(\w+)                       # attributes
                        |
                        (\:(                          # pseudo classes
                          link|visited|active
                          |hover|focus
                          |lang
                          |target
                          |enabled|disabled|checked|indeterminate
                          |root
                          |nth-child|nth-last-child|nth-of-type|nth-last-of-type
                          |first-child|last-child|first-of-type|last-of-type
                          |only-child|only-of-type
                          |empty|contains
                        ))/ix",
    )
    .ok()
});
static TYPE_PSEUDO_ELEMENT: Pattern = LazyLock::new(|| {
    Pcre::new(
        br"/  ((^|[\s\+\>\~]+)[\w]+       # elements
                        |
                        \:{1,2}(                    # pseudo-elements
                          after|before
                          |first-letter|first-line
                          |selection
                        )
                      )/ix",
    )
    .ok()
});

/// `Css\Rule\Processor`.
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

    /// `splitIntoSeparateRules()`: the style sheet cut at each `}`.
    pub fn split_into_separate_rules(self, rules_string: &[u8]) -> Vec<Vec<u8>> {
        php::explode(b'}', &cleanup(rules_string))
            .into_iter()
            .map(<[u8]>::to_vec)
            .collect()
    }

    /// `convertToObjects()`: one rule per selector of `selectors {
    /// declarations`; none without a `{`.
    ///
    /// # Errors
    ///
    /// [`Error::Specificity`] where `preg_match_all()` fails.
    pub fn convert_to_objects(self, rule: &[u8], original_order: i64) -> Result<Vec<Rule>, Error> {
        let rule = cleanup(rule);
        let chunks = php::explode(b'{', &rule);
        let Some(&declarations) = chunks.get(1) else {
            return Ok(Vec::new());
        };
        let properties_processor = PropertyProcessor::new();
        let properties = properties_processor.split_into_separate_properties(declarations);
        php::explode(b',', php::trim(chunks[0]))
            .into_iter()
            .map(|selector| {
                let selector = php::trim(selector);
                let specificity = self.calculate_specificity_based_on_a_selector(selector)?;
                Ok(Rule::new(
                    selector,
                    properties_processor.convert_array_to_objects(&properties, Some(&specificity)),
                    specificity,
                    original_order,
                ))
            })
            .collect()
    }

    /// `calculateSpecificityBasedOnASelector()`: ids, then classes,
    /// attributes and pseudo-classes, then elements and pseudo-elements,
    /// counted with `premailer/css_parser`'s patterns.
    ///
    /// # Errors
    ///
    /// [`Error::Specificity`] where `preg_match_all()` fails.
    pub fn calculate_specificity_based_on_a_selector(
        self,
        selector: &[u8],
    ) -> Result<Specificity, Error> {
        let count = |pattern: &Pattern| {
            php::preg_match_all(pattern, selector, 0)
                .and_then(|m| i64::try_from(m.len()).ok())
                .ok_or(Error::Specificity)
        };
        let ids = count(&ID)?;
        let classes = count(&CLASS_ATTRIBUTE_PSEUDO_CLASS)?;
        let types = count(&TYPE_PSEUDO_ELEMENT)?;
        Ok(Specificity::new(ids, classes, types))
    }

    /// `convertArrayToObjects()`: `objects` followed by the rules of each
    /// string, numbered from 1.
    ///
    /// # Errors
    ///
    /// [`Error::Specificity`] where `preg_match_all()` fails.
    pub fn convert_array_to_objects<R: AsRef<[u8]>>(
        self,
        rules: &[R],
        mut objects: Vec<Rule>,
    ) -> Result<Vec<Rule>, Error> {
        for (order, rule) in (1..).zip(rules) {
            objects.extend(self.convert_to_objects(rule.as_ref(), order)?);
        }
        Ok(objects)
    }

    /// `sortOnSpecificity()`: by specificity, then by order.
    pub fn sort_on_specificity(e1: &Rule, e2: &Rule) -> Ordering {
        e1.specificity
            .compare_to(&e2.specificity)
            .cmp(&0)
            .then(e1.order.cmp(&e2.order))
    }
}

/// `cleanup()`: as the property processor's, with trailing `}`s dropped.
fn cleanup(string: &[u8]) -> Vec<u8> {
    let string = php::replace_bytes(string, b"\r\n", b"");
    let string = php::replace_bytes(&string, b"\t", b" ");
    let string = php::replace_bytes(&string, b"\"", b"'");
    let string = php::preg_replace(&COMMENT, b"", &string);
    let string = php::preg_replace(&SPACES, b" ", &string);
    php::rtrim_byte(php::trim(&string), b'}').to_vec()
}
