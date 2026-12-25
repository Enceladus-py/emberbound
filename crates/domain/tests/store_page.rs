//! The store page's texts (`docs/store/`) keep to the stores' limits.

use std::path::Path;

/// Characters at most: Google Play's name, short and full description.
const LIMITS: [(&str, usize); 3] = [("title.txt", 30), ("short.txt", 80), ("full.txt", 4000)];
/// Bytes at most of the App Store's keywords.
const KEYWORDS: usize = 100;

#[test]
fn the_texts_fit_the_stores() {
    let store = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/store");
    for language in ["en-US", "tr-TR"] {
        let read = |file: &str| {
            let path = store.join(language).join(file);
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            text.trim_end().replace("\r\n", "\n")
        };
        for (file, most) in LIMITS {
            let long = read(file).chars().count();
            assert!((1..=most).contains(&long), "{language}/{file}: {long} characters, at most {most}");
        }
        let keywords = read("keywords.txt");
        assert!(keywords.len() <= KEYWORDS, "{language}: {} bytes of keywords", keywords.len());
        assert!(
            keywords.split(',').all(|word| word.chars().count() > 2 && word == word.trim()),
            "{keywords}"
        );
    }
}
