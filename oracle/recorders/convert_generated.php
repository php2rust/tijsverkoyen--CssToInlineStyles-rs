<?php
// CssToInlineStyles::convert() on generated pages and style sheets, for
// crates/css-to-inline-styles/tests/generated_test.rs. The generator has a
// fixed seed.
//
// Output: a JSON list of {html, css, result}, one case per line. A string
// that is not UTF-8 is {"hex": ...}.
//
//   convert_generated.php [COUNT] [SEED]
declare(strict_types=1);

spl_autoload_register(function (string $class): void {
    foreach ([
        'TijsVerkoyen\\CssToInlineStyles\\' => '/../../upstream/tijsverkoyen/css-to-inline-styles/src/',
        'Symfony\\Component\\CssSelector\\' => '/../../upstream/symfony/css-selector/',
    ] as $prefix => $dir) {
        if (str_starts_with($class, $prefix)) {
            require __DIR__ . $dir . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
        }
    }
});

use TijsVerkoyen\CssToInlineStyles\CssToInlineStyles;

mt_srand((int) ($argv[2] ?? 1026));

function pick(array $list)
{
    return $list[mt_rand(0, count($list) - 1)];
}

function chance(int $percent): bool
{
    return mt_rand(1, 100) <= $percent;
}

const TAGS = ['p', 'p', 'div', 'div', 'span', 'a', 'ul', 'li', 'li', 'table', 'tr', 'td', 'h1', 'h2', 'em', 'b', 'img', 'br', 'form', 'input', 'option', 'custom-el', 'o:p', 'section'];
const CLASSES = ['a', 'b', 'c', 'box', 'x-y', 'é', 'A', '_u', '1n'];
const STYLES = ['color: green', 'color:green;', 'COLOR: green', 'margin: 0; color: blue', 'color: red !important', 'nonsense', '', ';;', 'background: url(data:image/png;base64,iVBO=); top: 0', "font-family: 'A B'", '/* c */ left: 0', 'a:b:c', '1: 2', 'color: a; color: b'];
const NAMES = ['color', 'color', 'color', 'margin', 'margin', 'background', 'COLOR', 'font-family', '1', '--v', '*zoom', ''];
const VALUES = ['red', 'blue', '0', '1px  2px', 'red !important', 'red !IMPORTANT', 'blue ! important', '', 'url(http://x/y.png)', 'url("a;b.png")', 'url(data:image/png;base64,iVBORw0KGgo=)', '"Times New Roman"', "'a'", 'é', "\xff", 'a:b', '/* c */ red', "red\n", "\\9", 'expression(a}b)'];

function element(int $depth): string
{
    if ($depth <= 0 || chance(20)) {
        return pick(['text', ' ', 'é', "\n", '&amp;', '<!-- c -->', '']);
    }
    $tag = pick(TAGS);
    $attributes = '';
    if (chance(45)) {
        $attributes .= ' class="' . pick(CLASSES) . (chance(30) ? pick([' ', '  ', "\t"]) . pick(CLASSES) : '') . '"';
    }
    if (chance(15)) {
        $attributes .= ' id="' . pick(['i', 'j', 'main']) . '"';
    }
    if (chance(20)) {
        $attributes .= ' style="' . pick(STYLES) . '"';
    }
    if (chance(20)) {
        $attributes .= pick([' lang="en"', ' lang="en-US"', ' href="http://a.test/x.pdf"', ' data-x="1"', ' data-x', ' title="a b"', ' checked', ' disabled', ' selected', ' type="hidden"', ' hreflang="en-GB"']);
    }
    $children = '';
    for ($i = mt_rand(0, 4); $i > 0; $i--) {
        $children .= element($depth - 1);
    }
    return "<$tag$attributes>$children" . (chance(95) ? "</$tag>" : '');
}

function compound(int $depth = 1): string
{
    $out = chance(60) ? pick([...TAGS, '*', 'P', 'html', 'body', 'a|p', '*|p', '|p']) : '';
    for ($i = mt_rand('' === $out ? 1 : 0, 2); $i > 0; $i--) {
        $out .= pick([
            fn () => '.' . pick(CLASSES),
            fn () => '.' . pick(CLASSES),
            fn () => '#' . pick(['i', 'j', 'main', 'é']),
            fn () => '[' . pick(['class', 'data-x', 'href', 'lang', 'title', 'CHECKED', 'x|y']) . pick(['', '=a', '="1"', '^=http', '$=".pdf"', '*="a b"', '~=b', '|=en', '!=a', "='a'", '=""', '^=""']) . ']',
            fn () => ':' . pick(['first-child', 'last-child', 'only-child', 'first-of-type', 'last-of-type', 'only-of-type', 'empty', 'root', 'link', 'checked', 'disabled', 'enabled', 'selected', 'hover', 'visited', 'active', 'focus', 'target', 'indeterminate', 'FIRST-CHILD', 'unknown', 'scope']),
            fn () => ':nth-' . pick(['child', 'last-child', 'of-type', 'last-of-type']) . '(' . pick(['1', '2', 'odd', 'even', '2n', '2n+1', '-n+3', 'n', '3n-1', '0', '-2n+4', ' 2n + 1 ', '+3', 'n+2', 'x', '']) . ')',
            fn () => ':' . pick(['lang(en)', 'lang(fr)', 'contains("text")', 'contains(e)', 'lang("en")']),
            fn () => pick(['::before', ':after', ':first-line', '::selection', ':first-letter', '::x']),
            fn () => $depth > 0 ? ':' . pick(['not', 'is', 'where', 'has', 'matches']) . '(' . compound($depth - 1) . (chance(20) ? ' ' . compound(0) : '') . ')' : '.a',
        ])();
    }
    return $out;
}

function selector(): string
{
    $out = compound();
    while (chance(35)) {
        $out .= pick([' ', ' ', ' > ', '>', ' + ', ' ~ ', '  ', "\t", '+', ' || ']) . compound();
    }
    if (chance(3)) {
        $out .= pick(['@', '(', ')', '[', '#', '.', '&', '"', '\\', '>', '\\31 ']);
    }
    return $out;
}

function css(): string
{
    $out = '';
    for ($i = mt_rand(0, 5); $i > 0; $i--) {
        $out .= pick(['', '', '', '', '/* c */', '@charset "UTF-8";', '@import url(x.css);', "@media screen { p { color: blue; } }\n", '@media x { a { b: c } d { e: f } }', '@font-face { src: url(x.woff); }', '}', '<!-- ', '-->', "/* a\nb */"]);
        $out .= selector() . (chance(25) ? pick([',', ', ', " ,\n"]) . selector() : '') . pick([' {', '{', "\n{\n"]);
        for ($j = mt_rand(0, 4); $j > 0; $j--) {
            $out .= pick(['', ' ', "\n  ", "\t"]) . pick(NAMES) . pick([':', ': ', ' : ', '']) . pick(VALUES) . pick([';', ';', ';', ';;', ' ;', '']);
        }
        $out .= pick(['}', '}', '}', "}\n", ' } ', '}}', '']);
    }
    return $out;
}

function page(): string
{
    $body = '';
    for ($i = mt_rand(1, 4); $i > 0; $i--) {
        $body .= element(mt_rand(1, 5));
    }
    $style = chance(30) ? pick(['<style>', '<style type="text/css">', '<STYLE>', '<style >']) . css() . pick(['</style>', '</STYLE>', '']) : '';
    return pick([
        fn () => $style . $body,
        fn () => $body . $style,
        fn () => pick(['<!DOCTYPE html>', '<!doctype html>', '', '<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd">']) . "<html" . pick(['', ' lang="en"', ' class="a"']) . "><head><title>é</title>$style</head><body" . pick(['', ' class="b"']) . ">$body</body></html>",
        fn () => "<!-- $style -->$body",
    ])();
}

function encode(?string $text): string|array|null
{
    return null === $text || mb_check_encoding($text, 'UTF-8') ? $text : ['hex' => bin2hex($text)];
}

$converter = new CssToInlineStyles();
$out = [];
for ($i = (int) ($argv[1] ?? 400); $i > 0; $i--) {
    $html = page();
    $css = chance(90) ? css() : null;
    try {
        $case = ['html' => encode($html), 'css' => encode($css), 'result' => encode($converter->convert($html, $css))];
    } catch (Throwable $e) {
        $case = ['html' => encode($html), 'css' => encode($css), 'error' => $e::class . ': ' . $e->getMessage()];
    }
    $out[] = json_encode($case, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
}
echo "[\n", implode(",\n", $out), "\n]\n";
