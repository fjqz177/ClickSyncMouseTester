//! Source-level checks for the localization invariants.
//!
//! A test rather than a lint: it needs no nightly tooling, and it fails with
//! `file:line` so the fix is mechanical. The rules it enforces are the reason
//! `cargo test` is enough to know nothing was forgotten.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Files that hold non-UI Chinese on purpose. Every entry needs a reason,
/// because an exemption is the only way to opt out of the rule.
const EXEMPT: &[(&str, &str)] = &[
    (
        "ui/navigation.rs",
        "vendor aliases matched against OS device names, never painted",
    ),
    (
        "ui/design.rs",
        "font shaping sample asserted against resolved glyph ids",
    ),
    (
        "i18n.rs",
        "unit tests of the primitives themselves use sample strings",
    ),
];

fn crate_sources() -> Vec<(String, String)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let relative = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((relative, text));
            }
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    out.sort();
    out
}

fn is_cjk(ch: char) -> bool {
    matches!(ch as u32,
        0x2e80..=0x2eff        // radicals
        | 0x3000..=0x303f      // CJK punctuation
        | 0x3400..=0x4dbf      // extension A
        | 0x4e00..=0x9fff      // unified ideographs
        | 0xf900..=0xfaff      // compatibility ideographs
        | 0xff00..=0xffef) // fullwidth forms
}

fn has_cjk(text: &str) -> bool {
    text.chars().any(is_cjk)
}

fn line_of(source: &str, offset: usize) -> usize {
    source[..offset]
        .bytes()
        .filter(|byte| *byte == b'\n')
        .count()
        + 1
}

/// Byte range of the string literal body starting at `start` (the opening
/// quote). Escapes stay as written; only the presence of CJK matters here.
fn quoted(bytes: &[u8], start: usize) -> (usize, usize) {
    let mut i = start + 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return (start + 1, i),
            _ => i += 1,
        }
    }
    (start + 1, bytes.len())
}

fn char_literal_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    if bytes.get(i) == Some(&b'\\') {
        i += 2;
        while i < bytes.len() && bytes[i] != b'\'' {
            i += 1;
        }
        return i + 1;
    }
    // Multi-byte characters span up to four bytes; a lifetime has no closing
    // quote and falls through to the single-byte skip.
    let limit = (start + 6).min(bytes.len());
    while i < limit && bytes[i] != b'\'' {
        i += 1;
    }
    if i < bytes.len() && bytes[i] == b'\'' {
        i + 1
    } else {
        start + 1
    }
}

/// String literal bodies with their start offsets, comments excluded.
fn literals(source: &str) -> Vec<(usize, &str)> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    i += 1;
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'*') => {
                let mut depth = 1;
                i += 2;
                while i < bytes.len() && depth > 0 {
                    if bytes[i] == b'/' && bytes.get(i + 1) == Some(&b'*') {
                        depth += 1;
                        i += 2;
                    } else if bytes[i] == b'*' && bytes.get(i + 1) == Some(&b'/') {
                        depth -= 1;
                        i += 2;
                    } else {
                        i += 1;
                    }
                }
            }
            b'"' => {
                let (start, end) = quoted(bytes, i);
                out.push((start, &source[start..end]));
                i = end + 1;
            }
            b'\'' => i = char_literal_end(bytes, i),
            b'r' if raw_prefix(bytes, i) => {
                let mut hashes = 0;
                let mut j = i + 1;
                while bytes.get(j) == Some(&b'#') {
                    hashes += 1;
                    j += 1;
                }
                if bytes.get(j) != Some(&b'"') {
                    i += 1;
                    continue;
                }
                let start = j + 1;
                let mut end = start;
                loop {
                    if end >= bytes.len() {
                        break;
                    }
                    if bytes[end] == b'"'
                        && bytes.get(end + 1..end + 1 + hashes) == Some(&vec![b'#'; hashes][..])
                    {
                        break;
                    }
                    end += 1;
                }
                out.push((start, &source[start..end]));
                i = end + 1 + hashes;
            }
            _ => i += 1,
        }
    }
    out
}

/// `r"…"` / `r#"…"#` are raw literals; `r` inside an identifier is not.
fn raw_prefix(bytes: &[u8], i: usize) -> bool {
    let previous = i.checked_sub(1).and_then(|j| bytes.get(j));
    if previous.is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_') {
        return false;
    }
    bytes.get(i + 1) == Some(&b'"') || bytes.get(i + 1) == Some(&b'#')
}

/// The two halves of every `loc(a, b)` in a strings module.
fn loc_pairs(source: &str) -> Vec<(usize, &str, &str)> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(found) = source[cursor..].find("loc(") {
        let at = cursor + found;
        cursor = at + 4;
        let previous = at.checked_sub(1).and_then(|index| bytes.get(index));
        if previous.is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte == b'_') {
            continue;
        }
        let mut i = at + 4;
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if bytes.get(i) != Some(&b'"') {
            continue;
        }
        let (first_start, first_end) = quoted(bytes, i);
        i = first_end + 1;
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if bytes.get(i) != Some(&b',') {
            continue;
        }
        i += 1;
        while i < bytes.len() && (bytes[i] as char).is_whitespace() {
            i += 1;
        }
        if bytes.get(i) != Some(&b'"') {
            continue;
        }
        let (second_start, second_end) = quoted(bytes, i);
        out.push((
            at,
            &source[first_start..first_end],
            &source[second_start..second_end],
        ));
        cursor = second_end + 1;
    }
    out
}

fn is_strings_module(path: &str) -> bool {
    path.starts_with("i18n/strings/")
}

#[test]
fn only_the_strings_tree_holds_chinese() {
    let mut violations = Vec::new();
    for (path, source) in crate_sources() {
        if is_strings_module(&path) || EXEMPT.iter().any(|(exempt, _)| *exempt == path) {
            continue;
        }
        for (offset, literal) in literals(&source) {
            if has_cjk(literal) {
                violations.push(format!(
                    "{}:{}: {}",
                    path,
                    line_of(&source, offset),
                    literal
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "{} user-visible literal(s) live outside i18n/strings/. Move each one into the matching \
         strings module and reference it as `S::page::NAME`:\n{}",
        violations.len(),
        violations.join("\n")
    );
}

#[test]
fn strings_read_chinese_first_and_carry_both_halves() {
    let mut violations = Vec::new();
    for (path, source) in crate_sources() {
        if !is_strings_module(&path) {
            continue;
        }
        for (offset, zh, en) in loc_pairs(&source) {
            let line = line_of(&source, offset);
            if zh.is_empty() || en.is_empty() {
                violations.push(format!("{path}:{line}: empty half in loc({zh:?}, {en:?})"));
            }
            if has_cjk(zh) ^ has_cjk(en) && !has_cjk(zh) {
                violations.push(format!(
                    "{path}:{line}: Chinese must come first in loc({zh:?}, {en:?})"
                ));
            }
            if has_cjk(en) && zh != en {
                violations.push(format!("{path}:{line}: English half contains CJK: {en:?}"));
            }
        }
    }
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

#[test]
fn no_string_is_translated_two_ways() {
    let mut seen: HashMap<&str, (&str, &str)> = HashMap::new();
    let mut violations = Vec::new();
    let sources = crate_sources();
    for (path, source) in &sources {
        if !is_strings_module(path) {
            continue;
        }
        for (offset, zh, en) in loc_pairs(source) {
            if let Some((first_en, first_path)) = seen.get(zh)
                && *first_en != en
            {
                violations.push(format!(
                    "{}:{}: {zh:?} already translated as {first_en:?} in {first_path}",
                    path,
                    line_of(source, offset),
                ));
            } else {
                seen.insert(zh, (en, path.as_str()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "one Chinese phrase has two English readings:\n{}",
        violations.join("\n")
    );
}

/// The other direction: two translations should not both claim the same English
/// phrase, because then one of them reads as a typo of the other.
#[test]
fn one_english_phrase_has_one_chinese_reading() {
    let mut seen: HashMap<&str, (&str, &str)> = HashMap::new();
    let mut violations = Vec::new();
    for (path, source) in &crate_sources() {
        if !is_strings_module(path) {
            continue;
        }
        for (offset, zh, en) in loc_pairs(source) {
            if let Some((first_zh, first_path)) = seen.get(en)
                && *first_zh != zh
            {
                violations.push(format!(
                    "{}:{}: {en:?} already reads {first_zh:?} in {first_path}",
                    path,
                    line_of(source, offset),
                ));
            } else {
                seen.insert(en, (zh, path.as_str()));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "one English phrase has two Chinese readings:\n{}",
        violations.join("\n")
    );
}

/// An exempt file may keep non-UI Chinese, but it may not become a home for
/// user-visible strings, because the paint-rule check skips it entirely.
#[test]
fn exempt_files_define_no_strings() {
    let mut violations = Vec::new();
    for (path, source) in crate_sources() {
        // The primitives' own tests legitimately build sample strings.
        if !path.starts_with("ui/") || !EXEMPT.iter().any(|(exempt, _)| *exempt == path) {
            continue;
        }
        for (offset, zh, _) in loc_pairs(&source) {
            violations.push(format!(
                "{}:{}: {zh:?} in an exempt file",
                path,
                line_of(&source, offset)
            ));
        }
    }
    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

/// A literal that carries `\\` renders as a visible backslash. That is how a
/// mechanical re-escaping of an existing string looks, so it fails here.
#[test]
fn strings_are_not_doubly_escaped() {
    let mut violations = Vec::new();
    for (path, source) in crate_sources() {
        if !is_strings_module(&path) {
            continue;
        }
        for (offset, literal) in literals(&source) {
            if literal.contains("\\\\") {
                violations.push(format!(
                    "{}:{}: double-escaped literal {literal:?}",
                    path,
                    line_of(&source, offset)
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "these strings would paint a literal backslash:\n{}",
        violations.join("\n")
    );
}

/// Two surfaces that show the same phrase must read the same constant, or the
/// wording drifts apart one edit at a time.
#[test]
fn one_phrase_lives_in_one_module() {
    use std::collections::HashMap;
    let mut owners: HashMap<(&str, &str), String> = HashMap::new();
    let mut violations = Vec::new();
    let sources = crate_sources();
    for (path, source) in &sources {
        if !is_strings_module(path) {
            continue;
        }
        let module = path
            .trim_start_matches("i18n/strings/")
            .trim_end_matches(".rs")
            .to_owned();
        for (offset, zh, en) in loc_pairs(source) {
            match owners.get(&(zh, en)) {
                Some(first) if *first != module => violations.push(format!(
                    "{}:{}: {:?} already lives in {first}",
                    path,
                    line_of(source, offset),
                    zh
                )),
                Some(_) => {}
                None => {
                    owners.insert((zh, en), module.clone());
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "the same phrase is defined in two modules; move it to `shared`:\n{}",
        violations.join("\n")
    );
}

#[test]
fn exemptions_are_still_needed() {
    let sources = crate_sources();
    let stale: Vec<_> = EXEMPT
        .iter()
        .filter(|(exempt, _)| {
            sources
                .iter()
                .find(|(path, _)| path == exempt)
                .is_some_and(|(_, source)| {
                    !literals(source).iter().any(|(_, literal)| has_cjk(literal))
                })
        })
        .map(|(exempt, _)| *exempt)
        .collect();
    assert!(
        stale.is_empty(),
        "these files no longer need an exemption: {stale:?}"
    );
}
