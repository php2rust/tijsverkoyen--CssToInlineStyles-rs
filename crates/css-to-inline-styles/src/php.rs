//! The PHP string and PCRE functions the package calls, on byte strings.
//!
//! Upstream: none

use std::sync::LazyLock;

use php2rs_compatibility_tools::regex::Pcre;

/// A constant `preg_*` pattern, compiled once; `None` if it did not
/// compile, which the callers treat as PHP treats a failed `preg_*` call.
pub type Pattern = LazyLock<Option<Pcre>>;

/// `preg_replace($pattern, $replacement, $subject) ?? $subject`.
pub fn preg_replace(pattern: &Pattern, replacement: &[u8], subject: &[u8]) -> Vec<u8> {
    pattern
        .as_ref()
        .and_then(|re| re.replace(subject, replacement).ok())
        .unwrap_or_else(|| subject.to_vec())
}

/// `preg_match_all($pattern, $subject, $matches)`: group `group` of each
/// match (`''` when it did not take part), or `None` where PHP returns
/// `false`.
pub fn preg_match_all(pattern: &Pattern, subject: &[u8], group: usize) -> Option<Vec<Vec<u8>>> {
    let re = pattern.as_ref()?;
    let mut matches = Vec::new();
    let mut offset = 0;
    while offset <= subject.len() {
        let Some(groups) = re.captures_from(subject, offset).ok()? else {
            break;
        };
        let (start, end) = groups[0]?;
        matches.push(
            groups
                .get(group)
                .copied()
                .flatten()
                .map_or_else(Vec::new, |(s, e)| subject[s..e].to_vec()),
        );
        // No pattern of this package matches the empty string; step over
        // one byte if one ever did, so the loop ends.
        offset = if end == start { end + 1 } else { end };
    }
    Some(matches)
}

/// `str_replace($search, $replace, $subject)` for one-byte searches.
pub fn replace_bytes(subject: &[u8], search: &[u8], replace: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(subject.len());
    for &b in subject {
        if search.contains(&b) {
            out.extend_from_slice(replace);
        } else {
            out.push(b);
        }
    }
    out
}

/// The bytes PHP's `trim()` removes by default.
const fn is_trimmed(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r' | b'\0' | b'\x0B')
}

/// `trim($s)`.
pub fn trim(s: &[u8]) -> &[u8] {
    let start = s.iter().position(|&b| !is_trimmed(b)).unwrap_or(s.len());
    let end = s
        .iter()
        .rposition(|&b| !is_trimmed(b))
        .map_or(start, |i| i + 1);
    &s[start..end]
}

/// `rtrim($s, $c)` for one character.
pub fn rtrim_byte(s: &[u8], c: u8) -> &[u8] {
    let end = s.iter().rposition(|&b| b != c).map_or(0, |i| i + 1);
    &s[..end]
}

/// `explode($separator, $s)` for a one-byte separator.
pub fn explode(separator: u8, s: &[u8]) -> Vec<&[u8]> {
    s.split(|&b| b == separator).collect()
}

/// `stripos($haystack, $needle) !== false`.
pub fn contains_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    needle.is_empty()
        || haystack
            .windows(needle.len())
            .any(|w| w.eq_ignore_ascii_case(needle))
}

/// `mb_encode_numericentity($html, [0x80, 0x10FFFF, 0, 0x1FFFFF],
/// 'UTF-8')`: every character above U+007F as `&#N;`; each invalid UTF-8
/// sequence (a maximal subpart, as mbstring reads them) as `?`.
pub fn encode_numeric_entities(source: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(source.len());
    for chunk in source.utf8_chunks() {
        for c in chunk.valid().chars() {
            if c.is_ascii() {
                out.extend_from_slice(c.encode_utf8(&mut [0; 4]).as_bytes());
            } else {
                out.extend_from_slice(format!("&#{};", u32::from(c)).as_bytes());
            }
        }
        if !chunk.invalid().is_empty() {
            out.push(b'?');
        }
    }
    out
}
