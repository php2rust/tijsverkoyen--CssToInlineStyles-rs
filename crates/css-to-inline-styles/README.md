<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-tijsverkoyen-css-to-inline-styles

A port of [tijsverkoyen/css-to-inline-styles](https://github.com/tijsverkoyen/CssToInlineStyles)
v2.4.0 (`f0292ccf`): the rules of a style sheet, and of the HTML's
`<style>` elements, written into the `style` attributes of the elements
they select. BSD 3-Clause; upstream copyright Tijs Verkoyen. Unofficial,
not affiliated with or endorsed by its authors.

```rust
use php2rs_tijsverkoyen_css_to_inline_styles::CssToInlineStyles;

let html = CssToInlineStyles::new()
    .convert(b"<p>foo</p>", Some(b"p { color: red; }"))
    .unwrap();
assert!(html.ends_with(b"<body><p style=\"color: red;\">foo</p></body></html>"));
```

| Contract | Source | Evidence |
|---|---|---|
| `CssToInlineStyles`: `convert()` (HTML loaded after `mb_encode_numericentity()`, the rules of the `<style>` elements then those of `$css`, sorted by specificity then order, the winning declarations by `!important` and specificity, the doctype and `saveHTML($documentElement)` with `formatOutput`), `inlineCssOnElement()`, `getInlineStyles()`; `ValueError` for `''`, `RuntimeException` for a document without an element | `src/CssToInlineStyles.php` | `tests/css_to_inline_styles_test.rs`; `tests/convert.rs` |
| `Css\Processor`: `getRules()` (`@charset`, `@media` and comments removed), `getCssFromStyleTags()` | `src/Css/Processor.php` | `tests/css_processor_test.rs`; `tests/convert.rs` |
| `Css\Rule\Processor` and `Rule`: rules split at `}`, one rule per selector, premailer's specificity patterns, `sortOnSpecificity()` | `src/Css/Rule/` | `tests/rule_processor_test.rs`, `tests/rule_test.rs` |
| `Css\Property\Processor` and `Property`: declarations split at `;` (a `base64,` data URI kept whole), `!important`, `toString()` | `src/Css/Property/` | `tests/property_processor_test.rs`, `tests/property_test.rs` |

`tests/data/convert.json` holds what PHP 8.4.27 on libxml2 2.9.14 gave
for 142 `convert()` calls (`scripts/record.sh`): 64 selectors over one page
(every XPath construct symfony/css-selector writes, and selectors it
rejects), the cascade, the CSS clean-up, and HTML that libxml repairs or
keeps (doctypes, comments, scripts, tables, entities, encodings). All
match, CSS bytes that are not UTF-8 included (`dom_html` keeps
attribute values as bytes, as libxml does). `tests/data/convert_generated.json` holds 400
generated pages with generated style sheets.

## Dependencies

- **`dom_html`** (php2rs-compatibility-tools: `DOMDocument::loadHTML()`,
  `saveHTML()`, `saveHTML($node)`, `removeChild()`).
- **symfony-css-selector** (symfony-rs): `CssSelectorConverter::toXPath()`
  and `Specificity`.
- **`regex`** (php2rs-compatibility-tools): the `preg_*` patterns.
- **xpath-eval**: `DOMXPath::query()`, see below.

## XPath

`DOMXPath::query()` runs libxml's XPath 1.0 engine on the libxml tree.
The port needs an XPath 1.0 evaluator over `dom_html`'s tree, for
the expressions symfony/css-selector writes (`descendant-or-self::`,
`following-sibling::`, `contains(concat(' ', normalize-space(@class), ' '),
...)`, `count(preceding-sibling::*)`, `lang()`, `starts-with()`, `name()`).

| Crate | Approach | Verdict |
|---|---|---|
| [xpath-eval](https://crates.io/crates/xpath-eval) 0.4 (MIT, no dependencies) | XPath 1.0 (the whole core function library) over a `Node` trait the caller implements on its own tree | **Chosen.** A small trait (`kind`, `parent`, `children`, `attributes`, `expanded_name`, `string_value`, `document_order`) over `dom_html`'s tree (`src/xpath.rs`); all 64 recorded selectors give libxml's elements. |
| [servo-xpath](https://crates.io/crates/servo-xpath) 0.8 (MPL-2.0) | Servo's XPath 1.0 over `Dom`/`Node`/`Element`/`Document`/`Attribute` traits | Works on a caller's tree too, but the traits follow Servo's DOM (markup5ever names, a script context) and it brings servo-malloc-size-of and markup5ever. |
| compatibility-tools' `dom` (`xpath.rs`) | The location paths Symfony's XML loaders use, over its own XML tree | Too small: no functions or other axes, and an XML tree, not the HTML one. |
| sxd-xpath, xee-xpath, oxml, anyxml, xrust | Each over its own document type (xee-xpath: XPath 3.1 on xot) | The HTML tree would have to be copied into another tree, and sxd-xpath has had no release since 2018. |

## Differences

See [docs/differences.md](https://github.com/php2rust/tijsverkoyen--CssToInlineStyles-rs/blob/main/docs/differences.md).
