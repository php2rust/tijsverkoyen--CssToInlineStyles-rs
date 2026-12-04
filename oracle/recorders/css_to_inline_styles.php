<?php
// CssToInlineStyles::convert() on edge cases: selectors (each XPath that
// symfony/css-selector writes, evaluated by libxml), HTML that libxml
// repairs, CSS the processors clean up, the cascade, and encodings.
//
// Output: a JSON list of {name, html, css, result | error}; a string that
// is not UTF-8 is written as {"hex": "..."}.

spl_autoload_register(function (string $class): void {
    foreach ([
        'TijsVerkoyen\\CssToInlineStyles\\' => '/work/upstream/tijsverkoyen/css-to-inline-styles/src/',
        'Symfony\\Component\\CssSelector\\' => '/work/upstream/symfony/css-selector/',
    ] as $prefix => $dir) {
        if (str_starts_with($class, $prefix)) {
            require $dir . str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
        }
    }
});

use TijsVerkoyen\CssToInlineStyles\CssToInlineStyles;

function enc(?string $s): string|array|null
{
    if ($s === null || mb_check_encoding($s, 'UTF-8')) {
        return $s;
    }
    return ['hex' => bin2hex($s)];
}

$page = '<!DOCTYPE html><html lang="en"><head><title>T</title></head><body>'
    . '<div id="main" class="box wide" data-x="1">'
    . '<h1 class="title">Title</h1>'
    . '<p class="intro first">One <a href="http://example.com/a.pdf" hreflang="en-US">link</a> <em>em</em></p>'
    . '<p>Two</p><p class="last">Three <span></span></p>'
    . '<ul><li>a</li><li class="odd">b</li><li>c</li><li lang="fr">d</li></ul>'
    . '<form><input type="checkbox" checked><input type="text" disabled><option selected>o</option></form>'
    . '<table><tr><td>1</td><td>2</td></tr></table>'
    . '</div><p>Outside</p></body></html>';

$selectors = [
    '*', 'div', 'DIV', 'div p', 'div > p', 'h1 + p', 'h1 ~ p', 'p + p', '#main', 'div#main',
    '.box', '.box.wide', 'p.intro', '.intro.first', '[data-x]', '[data-x="1"]', '[class~=wide]',
    '[hreflang|=en]', '[href^=http]', '[href$=".pdf"]', '[href*=example]', 'p:first-child',
    'p:last-child', 'li:nth-child(2n+1)', 'li:nth-child(odd)', 'li:nth-child(even)', 'li:nth-child(2)',
    'li:nth-last-child(1)', 'p:nth-of-type(2)', 'p:nth-last-of-type(1)', 'p:first-of-type',
    'p:last-of-type', 'em:only-child', 'span:only-of-type', 'span:empty', 'p:not(.intro)',
    'input:checked', 'input:disabled', 'input:enabled', 'option:selected', 'a:link', ':root',
    'li:lang(fr)', 'html:lang(en)', 'p:hover', 'p::before', 'p:first-line', 'td:nth-child(2)',
    'tr td', 'tbody > tr', 'body > p', 'ul li:first-child', ':is(h1, em)', ':where(h1)',
    'div :not(p)', 'p:has(a)', '', 'p,', 'p&@*$%&', '#', '.1a', 'p[', 'a[href="http://example.com/a.pdf"]',
];

$cases = [];
foreach ($selectors as $selector) {
    $cases['selector ' . $selector] = [$page, $selector . ' { color: red; }'];
}

$cases += [
    // The cascade.
    'later rule wins' => ['<p>x</p>', 'p { color: red; } p { color: blue; }'],
    'class beats element' => ['<p class="a">x</p>', '.a { color: red; } p { color: blue; }'],
    'id beats class' => ['<p class="a" id="b">x</p>', '#b { color: red; } .a { color: blue; }'],
    'important beats specificity' => ['<p class="a">x</p>', 'p { color: red !important; } .a { color: blue; }'],
    'IMPORTANT in capitals' => ['<p class="a">x</p>', 'p { color: red !IMPORTANT; } .a { color: blue; }'],
    'two importants' => ['<p class="a">x</p>', '.a { color: red !important; } p { color: blue !important; }'],
    'inline style kept' => ['<p style="color: green">x</p>', 'p { color: red; margin: 0 }'],
    'inline style with comment' => ['<p style="color: green; /* c */ margin: 1px;">x</p>', 'p { padding: 0 }'],
    'inline style duplicate' => ['<p style="color: green; color: blue">x</p>', 'p { margin: 0 }'],
    'inline style uppercase attribute' => ['<p STYLE="color: green">x</p>', 'p { margin: 0 }'],
    'inline style without value' => ['<p style>x</p>', 'p { margin: 0 }'],
    'inline style without declarations' => ['<p style="nonsense">x</p>', 'p { margin: 0 }'],
    'property moved to the end' => ['<p class="a">x</p>', 'p { color: red; margin: 0; } .a { color: blue; }'],
    'selector list' => ['<h1>a</h1><h2>b</h2>', 'h1, h2 { color: red; }'],
    'selector list order' => ['<h1 class="x">a</h1>', 'h1, .x { color: red; } h1 { color: blue; }'],
    'style tag then css' => ['<style>p { color: red; }</style><p>x</p>', 'p { color: blue; }'],
    'css then style tag order' => ['<style>p { color: red; } p { margin: 1px; }</style><p>x</p>', 'p { margin: 2px; }'],
    'style tag only' => ['<style>p { color: red; }</style><p>x</p>', null],
    'style tag in body' => ['<p>x</p><style type="text/css">p { color: red; }</style>', null],
    'style tag in comment' => ['<!-- <style>p { color: red; }</style> --><p>x</p>', null],
    'style tag uppercase' => ['<STYLE>p { color: red; }</STYLE><p>x</p>', null],
    'stylesheet tag' => ['<stylesheet>p { color: red; }</stylesheet><p>x</p>', null],
    'two style tags' => ['<style>p { color: red; }</style><style>p { margin: 0; }</style><p>x</p>', null],
    // CSS cleanup.
    'charset' => ['<p>x</p>', '@charset "UTF-8"; p { color: red; }'],
    'media' => ['<p>x</p>', '@media screen { p { color: blue; } } p { color: red; }'],
    'media nested braces' => ['<p>x</p>', '@media print { p { color: blue; } a { b: c; } } p { color: red; }'],
    'font-face' => ['<p>x</p>', '@font-face { font-family: X; src: url(x.woff); } p { color: red; }'],
    'import' => ['<p>x</p>', '@import url(x.css); p { color: red; }'],
    'comments' => ['<p>x</p>', '/* a */ p /* b */ { color: /* c */ red; }'],
    'double quotes' => ['<p>x</p>', 'p { font-family: "Times New Roman"; }'],
    'single quotes' => ['<p>x</p>', "p { font-family: 'Times New Roman'; }"],
    'url with quotes' => ['<p>x</p>', 'p { background: url("a;b.png"); }'],
    'base64' => ['<p>x</p>', 'p { background: url(data:image/png;base64,iVBORw0KGgo=); color: red; }'],
    'empty value' => ['<p>x</p>', 'p { color: ; margin: 0; }'],
    'no colon' => ['<p>x</p>', 'p { color; margin: 0; }'],
    'colon in value' => ['<p>x</p>', 'p { background: url(http://x/y.png); }'],
    'no semicolon' => ['<p>x</p>', 'p { color: red }'],
    'many semicolons' => ['<p>x</p>', 'p { color: red;;; margin: 0;; }'],
    'empty rule' => ['<p>x</p>', 'p {}'],
    'stray brace' => ['<p>x</p>', '} p { color: red; }'],
    'missing brace' => ['<p>x</p>', 'p { color: red;'],
    'two open braces' => ['<p>x</p>', 'p { color: red; { margin: 0; }'],
    'tabs and newlines' => ['<p>x</p>', "p\t{\r\n\tcolor:\tred;\n}"],
    'whitespace runs' => ['<p>x</p>', "p    {   color:    red   ; }"],
    'uppercase property' => ['<p>x</p>', 'p { COLOR: red; }'],
    'empty css' => ['<p>x</p>', ''],
    'whitespace css' => ['<p>x</p>', "  \n "],
    // HTML that libxml repairs or keeps.
    'text only' => ['hello', 'p { color: red; }'],
    'fragment' => ['<div><p>x</div>', 'p { color: red; }'],
    'html4 doctype' => ['<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01//EN" "http://www.w3.org/TR/html4/strict.dtd"><html><body><p>x</p></body></html>', 'p { color: red; }'],
    'xhtml doctype' => ['<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.0 Transitional//EN" "http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd"><html xmlns="http://www.w3.org/1999/xhtml"><body><p>x</p></body></html>', 'p { color: red; }'],
    'lowercase doctype' => ['<!doctype html><p>x</p>', 'p { color: red; }'],
    'doctype with comment' => ['<!DOCTYPE html><!-- c --><html><body><p>x</p></body></html>', 'p { color: red; }'],
    'comment after html' => ['<html><body><p>x</p></body></html><!-- after -->', 'p { color: red; }'],
    'comment only' => ['<!-- c -->', 'p { color: red; }'],
    'whitespace only' => ['   ', 'p { color: red; }'],
    'empty html' => ['', 'p { color: red; }'],
    'script' => ['<script>var a = "<p>";</script><p>x</p>', 'p { color: red; } script { display: none; }'],
    'table' => ['<table><tr><td>a</td></tr></table>', 'tbody { color: red; } td { margin: 0; }'],
    'implied body' => ['<p>a<p>b', 'p { color: red; } body { margin: 0; }'],
    'attribute without value' => ['<input disabled>', 'input { color: red; }'],
    'entities' => ['<p title="a &amp; b">&copy; &lt; &#233;</p>', '[title="a & b"] { color: red; }'],
    'non-ASCII class' => ['<p class="café">x</p>', '.café { color: red; }'],
    'non-ASCII value' => ['<p>x</p>', 'p { font-family: Ünïcödé; }'],
    'non-ASCII text' => ['<p>Žluťoučký kůň</p>', 'p { color: red; }'],
    'invalid UTF-8 text' => ["<p>a\xFFb</p>", 'p { color: red; }'],
    'invalid UTF-8 css' => ['<p>x</p>', "p { font-family: a\xFFb; }"],
    'meta charset' => ['<html><head><meta charset="iso-8859-1"></head><body><p>é</p></body></html>', 'p { color: red; }'],
    'meta http-equiv' => ['<html><head><meta http-equiv="Content-Type" content="text/html; charset=utf-8"></head><body><p>é</p></body></html>', 'p { color: red; }'],
    'xml declaration' => ['<?xml version="1.0" encoding="UTF-8"?><html><body><p>x</p></body></html>', 'p { color: red; }'],
    'processing instruction' => ['<?php echo 1; ?><p>x</p>', 'p { color: red; }'],
    'uppercase tags' => ['<DIV><P CLASS="A">x</P></DIV>', 'div p.A { color: red; } .a { margin: 0; }'],
    'nested formatting' => ['<p><b><i>x</b></i></p>', 'i { color: red; } b i { margin: 0; }'],
    'unknown tag' => ['<custom-el>x</custom-el>', 'custom-el { color: red; }'],
    'namespaced tag' => ['<o:p>x</o:p>', 'p { color: red; }'],
    'svg' => ['<svg><circle r="1"/></svg>', 'circle { fill: red; }'],
    'formatOutput blocks' => ['<div><p>a</p><ul><li>b</li></ul></div><span>c</span>', 'li { color: red; }'],
    'pre' => ["<pre>  a\n  b</pre>", 'pre { color: red; }'],
    'textarea' => ["<textarea>\n x</textarea>", 'textarea { color: red; }'],
];

$converter = new CssToInlineStyles();
$out = [];
foreach ($cases as $name => [$html, $css]) {
    $entry = ['name' => $name, 'html' => enc($html), 'css' => enc($css)];
    try {
        $entry['result'] = enc($converter->convert($html, $css));
    } catch (\Throwable $e) {
        $entry['error'] = get_class($e) . ': ' . $e->getMessage();
    }
    $out[] = $entry;
}
echo json_encode($out, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
