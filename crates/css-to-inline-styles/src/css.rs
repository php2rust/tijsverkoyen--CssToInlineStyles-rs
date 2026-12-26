//! The style sheet processor: the CSS of `<style>` elements, and a style
//! sheet cleaned of `@charset`, `@media` and comments, then cut into rules.
//!
//! Upstream: tijsverkoyen/css-to-inline-styles src/Css/Processor.php

use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;

use crate::Error;
use crate::php::{self, Pattern};
use crate::rule::{Processor as RuleProcessor, Rule};

static HTML_COMMENT: Pattern = LazyLock::new(|| Pcre::new(br"|<!--.*?-->|s").ok());
static STYLE: Pattern = LazyLock::new(|| Pcre::new(br"|<style(?:\s.*)?>(.*)</style>|isU").ok());
static CHARSET: Pattern = LazyLock::new(|| Pcre::new(br#"/@charset "[^"]++";/"#).ok());
static MEDIA: Pattern =
    LazyLock::new(|| Pcre::new(br"/@media [^{]*+{([^{}]++|{[^{}]*+})*+}/").ok());
static COMMENT: Pattern = LazyLock::new(|| Pcre::new(br"|/\*.*?\*/|").ok());
static SPACES: Pattern = LazyLock::new(|| Pcre::new(br"/\s\s++/").ok());

/// `Css\Processor`.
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

    /// `getRules()`: `existing_rules` followed by the rules of `css`.
    ///
    /// # Errors
    ///
    /// [`Error::Specificity`] where `preg_match_all()` fails.
    pub fn get_rules(self, css: &[u8], existing_rules: Vec<Rule>) -> Result<Vec<Rule>, Error> {
        let css = do_cleanup(css);
        let rules_processor = RuleProcessor::new();
        let rules = rules_processor.split_into_separate_rules(&css);
        rules_processor.convert_array_to_objects(&rules, existing_rules)
    }

    /// `getCssFromStyleTags()`: the trimmed content of each `<style>`
    /// element outside HTML comments, each followed by a newline.
    pub fn get_css_from_style_tags(self, html: &[u8]) -> Vec<u8> {
        let html_no_comments = php::preg_replace(&HTML_COMMENT, b"", html);
        let mut css = Vec::new();
        for content in php::preg_match_all(&STYLE, &html_no_comments, 1).unwrap_or_default() {
            css.extend_from_slice(php::trim(&content));
            css.push(b'\n');
        }
        css
    }
}

/// `doCleanup()`.
fn do_cleanup(css: &[u8]) -> Vec<u8> {
    // remove charset
    let css = php::preg_replace(&CHARSET, b"", css);
    // remove media queries
    let css = php::preg_replace(&MEDIA, b"", &css);

    let css = php::replace_bytes(&css, b"\r\n", b"");
    let css = php::replace_bytes(&css, b"\t", b" ");
    let css = php::replace_bytes(&css, b"\"", b"'");
    let css = php::preg_replace(&COMMENT, b"", &css);
    let css = php::preg_replace(&SPACES, b" ", &css);
    php::trim(&css).to_vec()
}
