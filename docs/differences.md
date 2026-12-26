# Differences from PHP

This is the complete list of the known differences between
`php2rs-tijsverkoyen-css-to-inline-styles` and `tijsverkoyen/css-to-inline-styles` 2.4.0. Each one has its reason, and the test
that fixes the behaviour of the port.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). The recorded data in `crates/*/tests/data` gives the same
results as PHP. In the review, 30,000 more generated pages with style sheets were compared with
PHP on libxml2 2.9.14; they are not in the repository. They gave no difference that is not in
this list.
Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | The HTML parser and serializer are those of the installed libxml2. Version 2.13 and later repair and write some HTML in another way. | They are always those of libxml2 2.9.14. | A port has one set of rules. | `convert.rs` |
| 2 | Methods throw a `ValueError` or a `RuntimeException`. | They return `Err` with the enum `Error`, which has the same message and gives the PHP class name with `php_class()`. | Rust has no exceptions. | `convert.rs::convert_matches_php` |
| 3 | A selector can have any number of conditions. | A rule is ignored when its selector has more than about 30 conditions for one element (for example 30 classes). | The XPath engine (the crate `xpath-eval`) has a limit for nested expressions. | `differences_test.rs::a_selector_with_too_many_conditions_is_ignored` |
| 4 | `DOMXPath::query()` gives a warning for a selector with an unknown namespace prefix, and the rule is ignored. | The rule is ignored without a warning. | The port gives no PHP warnings. | `convert.rs::generated_pages_match_php` |
| 5 | `inlineCssOnElement()` and `getInlineStyles()` take a `DOMElement`. | They take a `Document` and the number of a node in it. | A Rust node does not know its document. | `css_to_inline_styles_test.rs::testApplyBasicStylesOnElement` |
| 6 | A program can extend the class and replace the protected methods `createDomDocumentFromHtml()`, `getHtmlFromDocument()` and `inline()`. | These functions are private. | Rust has no inheritance. | None |
