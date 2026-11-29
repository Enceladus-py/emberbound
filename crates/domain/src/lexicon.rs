//! Player-facing language: which language the text is in, and the
//! language-aware casing the UI needs to draw it. The lexicon of names and UI
//! words joins this module as it lands.

/// A language the game's text can be shown in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Lang {
    #[default]
    En,
    Tr,
}

/// `text` in capitals, by the rules of `lang`.
///
/// Turkish has two letters i: dotted `i` capitalises to `İ` and dotless `ı`
/// to `I`, where `str::to_uppercase` would turn both into `I`.
pub fn upper(lang: Lang, text: &str) -> String {
    match lang {
        Lang::En => text.to_uppercase(),
        Lang::Tr => {
            let mut out = String::with_capacity(text.len());
            for c in text.chars() {
                match c {
                    'i' => out.push('İ'),
                    c => out.extend(c.to_uppercase()),
                }
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turkish_keeps_the_dot_on_its_capitals() {
        assert_eq!(upper(Lang::Tr, "ışık"), "IŞIK");
        assert_eq!(upper(Lang::Tr, "evren"), "EVREN");
        assert_eq!(upper(Lang::Tr, "ilik"), "İLİK");
        assert_eq!(upper(Lang::Tr, "çğöşü"), "ÇĞÖŞÜ");
    }

    #[test]
    fn capitals_and_other_characters_pass_through() {
        assert_eq!(upper(Lang::Tr, "İstanbul, Iğdır 72/100!"), "İSTANBUL, IĞDIR 72/100!");
    }

    #[test]
    fn english_uses_the_usual_rules() {
        assert_eq!(upper(Lang::En, "dragon fire"), "DRAGON FIRE");
        assert_eq!(upper(Lang::En, "ilik"), "ILIK");
    }
}
