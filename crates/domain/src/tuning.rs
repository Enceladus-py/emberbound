//! Tuning data: the tables of numbers that live in `assets/data/` rather
//! than in code. Every build embeds the shipped files; tools can swap in
//! edited copies (`sim --data <dir>`) to try values without a rebuild.

use crate::bestiary::{Bestiary, TuningError};

/// Every tuning table the game reads.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Tables {
    pub bestiary: Bestiary,
}

/// The file names in a data directory, one per table.
pub const FILES: [&str; 1] = ["bestiary.ron"];

impl Tables {
    /// The tables every build ships with.
    pub fn shipped() -> Self {
        Self::default()
    }

    /// The shipped tables, with each file that `read` finds (by a name in
    /// [`FILES`]) read in its place. Fails on the first file that does not
    /// parse or validate, naming it.
    pub fn with_files(mut read: impl FnMut(&str) -> Option<String>) -> Result<Self, TuningError> {
        let mut tables = Self::shipped();
        if let Some(text) = read("bestiary.ron") {
            tables.bestiary = Bestiary::from_ron(&text).map_err(|error| named("bestiary.ron", error))?;
        }
        Ok(tables)
    }
}

fn named(file: &str, error: TuningError) -> TuningError {
    TuningError(format!("{file}: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bestiary::{MonsterKind, SHIPPED_BESTIARY};

    #[test]
    fn missing_files_keep_the_shipped_table() {
        assert_eq!(Tables::with_files(|_| None), Ok(Tables::shipped()));
    }

    #[test]
    fn a_file_replaces_its_table() {
        let edited = SHIPPED_BESTIARY.replacen("max_health: 18.0", "max_health: 99.0", 1);
        let tables = Tables::with_files(|file| (file == "bestiary.ron").then(|| edited.clone())).unwrap();
        assert_eq!(tables.bestiary.monster(MonsterKind::Slime, 1.0).max_health, 99.0);
    }

    #[test]
    fn a_bad_file_is_named_in_the_error() {
        let error = Tables::with_files(|_| Some("(".into())).unwrap_err();
        assert!(error.0.starts_with("bestiary.ron: "), "{error}");
    }
}
