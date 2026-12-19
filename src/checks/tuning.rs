//! Tuning numbers are data (`assets/data/*.ron`), not `const`s in the
//! gameplay crates (#176). This check reads the gameplay crates' source and
//! fails on a numeric `const` outside a `#[cfg(test)]` item unless
//! `docs/tuning-allowlist.txt` lists it as cosmetic, engine plumbing or a
//! fixed rule.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The crates whose numbers would change how a run plays.
const GAMEPLAY_CRATES: [&str; 4] = ["crates/core", "crates/world", "crates/combat", "crates/monsters"];
/// The checked-in allow-list, one `path NAME category: reason` a line.
const ALLOWLIST: &str = "docs/tuning-allowlist.txt";
/// Why a number may stay in code.
const CATEGORIES: [&str; 3] = ["cosmetic", "engine", "rule"];
/// Types that always hold a number.
const NUMERIC: [&str; 14] =
    ["f32", "f64", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];

/// A `const` item found in the source: its name, type and initializer.
#[derive(Debug, PartialEq)]
struct ConstItem {
    name: String,
    ty: String,
    value: String,
}

impl ConstItem {
    /// Whether it holds a number: a numeric type, or any other type but
    /// text, a flag or a colour whose value is built from number literals
    /// (a tuple, an array, a `Vec2`, a `Duration`, a struct of numbers).
    fn is_numeric(&self) -> bool {
        let ty = self.ty.trim();
        if NUMERIC.contains(&ty) {
            return true;
        }
        let skipped = ["str", "bool", "char", "Color"];
        if skipped.iter().any(|word| has_word(ty, word)) {
            return false;
        }
        has_number_literal(&self.value)
    }
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether `word` stands in `text` as a whole word.
fn has_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        let before = text[..at].chars().next_back().is_none_or(|c| !is_ident(c));
        let after = text[at + word.len()..].chars().next().is_none_or(|c| !is_ident(c));
        before && after
    })
}

/// Whether `text` holds a number literal (a digit that does not end a name
/// such as `Vec2` or `u32`).
fn has_number_literal(text: &str) -> bool {
    let mut previous = ' ';
    for c in text.chars() {
        if c.is_ascii_digit() && !is_ident(previous) {
            return true;
        }
        previous = c;
    }
    false
}

/// The source with comments blanked and the insides of string and char
/// literals blanked, so braces and words in them count for nothing. Line
/// breaks are kept.
fn blank_comments_and_literals(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut out = String::with_capacity(source.len());
    let blank = |c: char| if c == '\n' { '\n' } else { ' ' };
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied().unwrap_or(' ');
        let previous = if i == 0 { ' ' } else { chars[i - 1] };
        if c == '/' && next == '/' {
            while i < chars.len() && chars[i] != '\n' {
                out.push(' ');
                i += 1;
            }
        } else if c == '/' && next == '*' {
            let mut depth = 0;
            while i < chars.len() {
                if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
                    depth += 1;
                    out.push_str("  ");
                    i += 2;
                } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
                    depth -= 1;
                    out.push_str("  ");
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    out.push(blank(chars[i]));
                    i += 1;
                }
            }
        } else if c == 'r' && (next == '"' || next == '#') && !is_ident(previous) {
            // A raw string: r"..." or r#"..."#.
            let mut j = i + 1;
            while chars.get(j) == Some(&'#') {
                j += 1;
            }
            if chars.get(j) != Some(&'"') {
                out.push(c);
                i += 1;
                continue;
            }
            let hashes = j - i - 1;
            out.extend(&chars[i..=j]);
            i = j + 1;
            while i < chars.len() {
                let closes = chars[i] == '"' && (1..=hashes).all(|k| chars.get(i + k) == Some(&'#'));
                if closes {
                    out.extend(&chars[i..=i + hashes]);
                    i += hashes + 1;
                    break;
                }
                out.push(blank(chars[i]));
                i += 1;
            }
        } else if c == '"' {
            out.push('"');
            i += 1;
            while i < chars.len() && chars[i] != '"' {
                let escaped = chars[i] == '\\';
                out.push(blank(chars[i]));
                i += 1;
                if escaped && i < chars.len() {
                    out.push(blank(chars[i]));
                    i += 1;
                }
            }
            out.push('"');
            i += 1;
        } else if c == '\'' && (next == '\\' || chars.get(i + 2) == Some(&'\'')) {
            // A char literal ('x', '\n', '{'); otherwise a lifetime.
            out.push('\'');
            i += 1;
            while i < chars.len() && chars[i] != '\'' {
                let escaped = chars[i] == '\\';
                out.push(' ');
                i += 1;
                if escaped && i < chars.len() {
                    out.push(' ');
                    i += 1;
                }
            }
            out.push('\'');
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// Where the item starting at byte `from` ends: after a `;` outside any
/// bracket, or after the `}` closing its first top-level block.
fn item_end(text: &str, from: usize) -> usize {
    let mut depth = 0i32;
    for (offset, c) in text[from..].char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' => depth -= 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return from + offset + 1;
                }
            }
            ';' if depth == 0 => return from + offset + 1,
            _ => {}
        }
    }
    text.len()
}

/// The blanked source with every `#[cfg(test)]` item blanked too.
fn without_test_items(text: &str) -> String {
    let mut text = text.to_string();
    let attribute = "#[cfg(test)]";
    let mut from = 0;
    while let Some(found) = text[from..].find(attribute) {
        let start = from + found;
        let end = item_end(&text, start + attribute.len());
        let blanked: String = text[start..end].chars().map(|c| if c == '\n' { '\n' } else { ' ' }).collect();
        text.replace_range(start..end, &blanked);
        from = end;
    }
    text
}

/// Where a const's type, starting `text`, ends at its `=`; `None` for a
/// const generic parameter (`<const N: usize>`), whose list goes on or ends
/// first.
fn type_end(text: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut previous = ' ';
    for (at, c) in text.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' if previous == '-' => {}
            '>' | ')' | ']' => {
                depth -= 1;
                if depth < 0 {
                    return None;
                }
            }
            ',' if depth == 0 => return None,
            ';' | '{' | '}' if depth == 0 => return None,
            '=' if depth == 0 => return Some(at),
            _ => {}
        }
        previous = c;
    }
    None
}

/// Every `const NAME: Type = value;` item in `source`, outside tests.
fn const_items(source: &str) -> Vec<ConstItem> {
    let text = without_test_items(&blank_comments_and_literals(source));
    let mut items = Vec::new();
    for (at, _) in text.match_indices("const") {
        let before = text[..at].chars().next_back().is_none_or(|c| !is_ident(c));
        let rest = &text[at + "const".len()..];
        if !before || !rest.starts_with(char::is_whitespace) {
            continue;
        }
        let rest = rest.trim_start();
        let name: String = rest.chars().take_while(|c| is_ident(*c)).collect();
        if name.is_empty() || name == "fn" || name == "unsafe" {
            continue;
        }
        let rest = rest[name.len()..].trim_start();
        let Some(rest) = rest.strip_prefix(':') else { continue };
        let Some(equals) = type_end(rest) else { continue };
        let ty = &rest[..equals];
        let value_from = equals + 1;
        let value_end = item_end(rest, value_from);
        let value = rest[value_from..value_end].trim_end_matches(';').trim();
        items.push(ConstItem { name, ty: ty.trim().to_string(), value: value.to_string() });
    }
    items
}

fn rust_files(dir: &Path, files: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|error| panic!("{}: {error}", dir.display()))
        .map(|entry| entry.expect("a directory entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
}

/// `path NAME` of every numeric const in the gameplay crates.
fn numeric_consts(root: &Path) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for krate in GAMEPLAY_CRATES {
        let mut files = Vec::new();
        rust_files(&root.join(krate).join("src"), &mut files);
        for file in files {
            let source = std::fs::read_to_string(&file).expect("a source file");
            let path = file.strip_prefix(root).expect("under the root").to_string_lossy().replace('\\', "/");
            for item in const_items(&source).into_iter().filter(ConstItem::is_numeric) {
                found.insert(format!("{path} {}", item.name));
            }
        }
    }
    found
}

/// The allow-list's entries (`path NAME`), or what is wrong with a line.
fn allowlist(text: &str) -> Result<BTreeSet<String>, String> {
    let mut entries = BTreeSet::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.splitn(3, char::is_whitespace);
        let (Some(path), Some(name), Some(why)) = (words.next(), words.next(), words.next()) else {
            return Err(format!("line {}: expected `path NAME category: reason`, got {line:?}", index + 1));
        };
        let (category, reason) = why.trim().split_once(':').unwrap_or((why.trim(), ""));
        if !CATEGORIES.contains(&category) || reason.trim().is_empty() {
            return Err(format!(
                "line {}: {path} {name} needs a category ({}) and a reason, as `category: reason`",
                index + 1,
                CATEGORIES.join(", ")
            ));
        }
        if !entries.insert(format!("{path} {name}")) {
            return Err(format!("line {}: {path} {name} is listed twice", index + 1));
        }
    }
    Ok(entries)
}

/// A gameplay number belongs in `assets/data/*.ron`, read through
/// `Res<Tuning>`, so it can be tuned without a rebuild and is checked on
/// load. Only looks, engine plumbing and fixed rules may stay `const`s, and
/// each is listed, with its reason, in `docs/tuning-allowlist.txt`.
#[test]
fn gameplay_crates_gain_no_tuning_consts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join(ALLOWLIST)).expect("docs/tuning-allowlist.txt");
    let allowed = allowlist(&text).unwrap_or_else(|error| panic!("{ALLOWLIST}: {error}"));
    let found = numeric_consts(root);
    let new: Vec<&String> = found.difference(&allowed).collect();
    let gone: Vec<&String> = allowed.difference(&found).collect();
    let mut problems = String::new();
    if !new.is_empty() {
        problems.push_str(
            "These numeric consts in gameplay crates are not on the allow-list. Move each number to \
             assets/data/*.ron (read it from `Res<Tuning>`, with the old value as its default), or, \
             if it is cosmetic or engine plumbing that never changes how a run plays, add it to \
             docs/tuning-allowlist.txt as `path NAME category: reason`:\n",
        );
        for entry in new {
            problems.push_str(&format!("  {entry}\n"));
        }
    }
    if !gone.is_empty() {
        problems.push_str(
            "These allow-list entries no longer exist; take them out of docs/tuning-allowlist.txt:\n",
        );
        for entry in gone {
            problems.push_str(&format!("  {entry}\n"));
        }
    }
    assert!(problems.is_empty(), "{problems}");
}

#[test]
fn the_scanner_finds_numeric_consts_outside_tests_only() {
    let source = r##"
        // const IN_COMMENT: f32 = 1.0;
        /* const IN_BLOCK: f32 = 1.0; /* nested */ */
        const SPEED: f32 = 3.0;
        pub(crate) const SPREAD: (f32, f32) = (6.0, 24.0);
        const OFFSET: Vec2 = Vec2::new(6.0, 3.0);
        const DERIVED: f32 = TILE_SIZE * HALF;
        const NAME: &str = "const IN_STRING: f32 = 1.0; {";
        const RAW: &str = r#"}"#;
        const BRACE: char = '{';
        const TINT: Color = Color::srgb(0.86, 0.9, 0.96);
        const LOOK: Look = Look { sprite: SpriteId::Tree };
        const ON: bool = true;
        const fn helper() -> u32 { 1 }
        fn generic<'a, const N: usize>(x: &'a str) -> usize { N }
        impl Shield {
            pub const SIDELESS: f32 = 3.0;
        }
        #[cfg(test)]
        const TEST_ONLY: f32 = 1.0;
        #[cfg(test)]
        mod tests {
            const DT: f32 = 0.05;
            fn f() { let s = "}"; }
        }
        const AFTER: u32 = 5;
    "##;
    let numeric: Vec<String> =
        const_items(source).into_iter().filter(ConstItem::is_numeric).map(|item| item.name).collect();
    assert_eq!(numeric, ["SPEED", "SPREAD", "OFFSET", "DERIVED", "SIDELESS", "AFTER"]);
}

#[test]
fn allowlist_lines_need_a_category_and_a_reason() {
    let ok = allowlist("# looks\ncrates/a.rs FPS cosmetic: animation rate\n\n");
    assert_eq!(ok, Ok(BTreeSet::from(["crates/a.rs FPS".to_string()])));
    assert!(allowlist("crates/a.rs FPS").unwrap_err().contains("expected"));
    assert!(allowlist("crates/a.rs FPS tasty: why").unwrap_err().contains("needs a category"));
    assert!(allowlist("crates/a.rs FPS cosmetic").unwrap_err().contains("needs a category"));
    let twice = "crates/a.rs FPS cosmetic: a\ncrates/a.rs FPS cosmetic: b";
    assert!(allowlist(twice).unwrap_err().contains("twice"));
}
