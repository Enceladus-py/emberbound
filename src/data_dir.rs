//! Reading tuning tables from a directory of edited data files, for
//! `sim --data` and the native hot reload.

use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;

use emberbound_domain::tuning::{self, Tables};

/// The tuning tables in `dir`: each file found there (`bestiary.ron`, ...)
/// replaces the shipped table, the others stay as shipped. Fails if `dir`
/// holds none of them, or one that cannot be read, parsed or validated.
pub fn read_tables(dir: &Path) -> Result<Tables, String> {
    if !dir.is_dir() {
        return Err(format!("{}: not a directory", dir.display()));
    }
    let mut found = HashMap::new();
    for file in tuning::FILES {
        let path = dir.join(file);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                found.insert(file, text);
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("{}: {error}", path.display())),
        }
    }
    if found.is_empty() {
        return Err(format!("{}: none of {} found", dir.display(), tuning::FILES.join(", ")));
    }
    Tables::with_files(|file| found.remove(file)).map_err(|error| format!("{}/{error}", dir.display()))
}

/// When each data file in `dir` was last modified (`None` if missing), in
/// the order of [`tuning::FILES`].
pub fn stamps(dir: &Path) -> Vec<Option<SystemTime>> {
    tuning::FILES
        .iter()
        .map(|file| std::fs::metadata(dir.join(file)).and_then(|meta| meta.modified()).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shipped_directory_reads_as_the_shipped_tables() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/data");
        assert_eq!(read_tables(&dir), Ok(Tables::shipped()));
        assert!(stamps(&dir).iter().all(Option::is_some));
    }

    #[test]
    fn an_empty_or_missing_directory_is_refused() {
        let missing = std::env::temp_dir().join("emberbound-no-such-dir");
        assert!(read_tables(&missing).unwrap_err().contains("not a directory"));
        let empty = std::env::temp_dir().join(format!("emberbound-empty-{}", std::process::id()));
        std::fs::create_dir_all(&empty).unwrap();
        assert!(read_tables(&empty).unwrap_err().contains("none of"));
        std::fs::remove_dir_all(&empty).unwrap();
    }
}
