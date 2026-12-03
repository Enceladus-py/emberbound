//! Native hot reload of the tuning data: while the game runs, edits to the
//! files in `assets/data/` replace the [`Tuning`] resource, mid-run too.
//! The web build has no files to watch and keeps the embedded tables.
//!
//! The directory is `EMBERBOUND_DATA` if set, else `assets/data` under the
//! working directory or the source tree the game was built from. Files are
//! polled twice a second. A file that does not parse or validate is
//! reported and the tables in use are kept, so a half-saved edit is
//! harmless. Owners of run state built from the tuning adopt the new tables
//! when [`TuningReloaded`] arrives.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use bevy::prelude::*;
use emberbound_core::{Tuning, TuningReloaded};

use crate::data_dir::{read_tables, stamps};

/// How often the data files are checked for changes.
const POLL_EVERY: Duration = Duration::from_millis(500);

pub(crate) struct HotReloadPlugin;

impl Plugin for HotReloadPlugin {
    fn build(&self, app: &mut App) {
        let Some(dir) = data_dir() else {
            return;
        };
        info!("Hot reloading tuning data from {}", dir.display());
        app.insert_resource(DataWatch::new(dir, POLL_EVERY)).add_systems(Update, reload_tuning);
    }
}

/// The data directory to watch, if there is one.
fn data_dir() -> Option<PathBuf> {
    let candidates = [
        std::env::var_os("EMBERBOUND_DATA").map(PathBuf::from),
        Some(PathBuf::from("assets/data")),
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/data")),
    ];
    candidates.into_iter().flatten().find(|dir| dir.is_dir())
}

/// The watched directory and what its files looked like at the last check.
#[derive(Resource, Debug)]
pub(crate) struct DataWatch {
    dir: PathBuf,
    /// Modification times at the last check. `None` before the first one,
    /// so the files are read once at startup: they may be newer than the
    /// copies embedded in the build.
    seen: Option<Vec<Option<SystemTime>>>,
    every: Duration,
    last_check: Option<Instant>,
}

impl DataWatch {
    pub(crate) fn new(dir: PathBuf, every: Duration) -> Self {
        Self { dir, seen: None, every, last_check: None }
    }
}

/// Re-reads the data files when one changed, and swaps in the new tables.
fn reload_tuning(
    mut watch: ResMut<DataWatch>,
    mut tuning: ResMut<Tuning>,
    mut reloaded: MessageWriter<TuningReloaded>,
) {
    let now = Instant::now();
    if watch.last_check.is_some_and(|last| now.duration_since(last) < watch.every) {
        return;
    }
    watch.last_check = Some(now);
    let current = stamps(&watch.dir);
    if watch.seen.as_ref() == Some(&current) {
        return;
    }
    watch.seen = Some(current);
    match read_tables(&watch.dir) {
        Ok(tables) if tables == tuning.0 => {}
        Ok(tables) => {
            info!("Reloaded tuning data from {}", watch.dir.display());
            tuning.0 = tables;
            reloaded.write(TuningReloaded);
        }
        Err(error) => warn!("Kept the tuning data in use: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use emberbound_domain::bestiary::SHIPPED_BESTIARY;
    use emberbound_domain::progression::SHIPPED_PROGRESSION;
    use emberbound_domain::roster::SHIPPED_ROSTER;
    use emberbound_domain::tuning::{BESTIARY_FILE, HEROES_FILE, PROGRESSION_FILE, Tables};

    use super::*;
    use crate::headless_app;

    /// A fresh, empty data directory for one test.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("emberbound-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Writes `text` to `file`, making sure its modification time differs
    /// from the previous version's even on coarse file systems.
    fn write(dir: &Path, file: &str, text: &str) {
        let path = dir.join(file);
        let before = std::fs::metadata(&path).and_then(|meta| meta.modified()).ok();
        std::fs::write(&path, text).unwrap();
        let bump = std::fs::File::options().write(true).open(&path).unwrap();
        let mut at = SystemTime::now();
        while Some(at) <= before {
            at += Duration::from_millis(10);
        }
        bump.set_modified(at).unwrap();
    }

    fn reloads(app: &mut App) -> usize {
        app.world_mut().resource_mut::<Messages<TuningReloaded>>().drain().count()
    }

    fn watching(dir: &Path) -> App {
        let mut app = headless_app(3);
        app.insert_resource(DataWatch::new(dir.to_owned(), Duration::ZERO))
            .add_systems(Update, reload_tuning);
        app
    }

    #[test]
    fn an_edited_file_reloads_mid_run_and_a_broken_one_is_ignored() {
        let dir = scratch("reload");
        write(&dir, BESTIARY_FILE, SHIPPED_BESTIARY);
        let mut app = watching(&dir);
        app.update();
        assert_eq!(app.world().resource::<Tuning>().0, Tables::shipped(), "same data: nothing to do");
        reloads(&mut app);

        write(&dir, BESTIARY_FILE, &SHIPPED_BESTIARY.replacen("max_health: 18.0", "max_health: 77.0", 1));
        app.update();
        let tuning = app.world().resource::<Tuning>();
        assert_eq!(
            tuning.bestiary.monster(emberbound_domain::bestiary::MonsterKind::Slime, 1.0).max_health,
            77.0
        );
        assert_eq!(reloads(&mut app), 1);

        write(&dir, BESTIARY_FILE, "(half saved");
        app.update();
        let tuning = app.world().resource::<Tuning>();
        assert_eq!(
            tuning.bestiary.monster(emberbound_domain::bestiary::MonsterKind::Slime, 1.0).max_health,
            77.0
        );
        assert_eq!(reloads(&mut app), 0);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_hero_adopts_reloaded_progression_mid_run() {
        let dir = scratch("hero");
        let mut app = watching(&dir);
        app.update();
        let level = app.world().resource::<emberbound_core::HeroState>().progress.level();
        write(&dir, HEROES_FILE, &SHIPPED_ROSTER.replacen("max_health: 100.0", "max_health: 160.0", 1));
        write(
            &dir,
            PROGRESSION_FILE,
            &SHIPPED_PROGRESSION.replacen("pickup_radius: 34.0", "pickup_radius: 50.0", 1),
        );
        app.update();
        app.update();
        let hero = app.world().resource::<emberbound_core::HeroState>();
        assert_eq!(hero.stats.max_health, 160.0);
        assert_eq!(hero.stats.pickup_radius, 50.0);
        assert_eq!(hero.progress.level(), level);
        let max = app
            .world_mut()
            .query_filtered::<&emberbound_core::Health, With<emberbound_core::Player>>()
            .single(app.world())
            .unwrap()
            .max();
        assert_eq!(max, 160.0);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
