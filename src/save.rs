//! The save: what is in it, and what happens when it is broken.

#[cfg(target_arch = "wasm32")]
use crate::browser as place;
#[cfg(not(target_arch = "wasm32"))]
use crate::disk as place;
use crate::{i18n::Language, settings::Settings, sim::Game};
use serde::{Deserialize, Serialize};
use std::{io, path::Path};
// The standard library has no clock in a browser.
use web_time::{SystemTime, UNIX_EPOCH};

pub use place::{Lock, default_path};

const VERSION: u32 = 1;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    version: u32,
    /// Unix seconds; time away is counted from here.
    pub saved_at: f64,
    pub language: Language,
    #[serde(default)]
    pub settings: Settings,
    pub game: Game,
}

impl Save {
    pub fn new(game: Game, language: Language, settings: Settings, saved_at: f64) -> Self {
        Self { version: VERSION, saved_at, language, settings, game }
    }
}

pub fn unix_now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

#[derive(Debug, PartialEq)]
pub enum Loaded {
    Nothing,
    Save(Box<Save>),
    /// There was a file, but not a usable save; it now has another name.
    SetAside,
}

/// Claims the save for this copy of the game until the lock is dropped; None when
/// another copy holds it.
pub fn claim(path: &Path) -> io::Result<Option<Lock>> {
    place::claim(path)
}

/// Reads the save. One that cannot be used is moved aside, never overwritten.
pub fn load(path: &Path) -> io::Result<Loaded> {
    let Some(text) = place::read(path)? else { return Ok(Loaded::Nothing) };
    if let Ok(save) = serde_json::from_slice::<Save>(&text)
        && save.version == VERSION
        && save.game.is_sound()
    {
        return Ok(Loaded::Save(Box::new(save)));
    }
    let aside = path.with_extension(format!("broken-{}.json", unix_now() as u64));
    place::rename(path, &aside)?;
    Ok(Loaded::SetAside)
}

pub fn store(path: &Path, save: &Save) -> io::Result<()> {
    place::write(path, &serde_json::to_vec(save)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Phase;
    use std::{fs, path::PathBuf};

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("eternal-sleep-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_save_comes_back_the_same() {
        let folder = folder("roundtrip");
        let path = folder.join("deep").join("save.json");
        assert_eq!(load(&path).unwrap(), Loaded::Nothing);
        let mut game = Game::new(9);
        game.fast_forward(1234.5);
        let mut settings = Settings::default();
        settings.next_text_size();
        settings.calm = true;
        let save = Save::new(game, Language::TraditionalChinese, settings, 1000.0);
        store(&path, &save).unwrap();
        store(&path, &save).unwrap();
        assert_eq!(load(&path).unwrap(), Loaded::Save(Box::new(save)));
        fs::remove_dir_all(folder).unwrap();
    }

    /// Files in tests/saves are what released versions wrote. They are never edited:
    /// a change that breaks this test would take away players' progress.
    #[test]
    fn saves_of_older_versions_still_load() {
        let folder = folder("older");
        let path = folder.join("save.json");
        fs::create_dir_all(&folder).unwrap();
        fs::write(&path, include_str!("../tests/saves/0.1.0.json")).unwrap();
        let Loaded::Save(save) = load(&path).unwrap() else { panic!("the save was set aside") };
        assert_eq!((save.saved_at, save.language), (1765785600.5, Language::TraditionalChinese));
        assert_eq!(save.settings, Settings::default());
        let mut game = save.game;
        assert_eq!((game.depth, game.cleared, game.best_depth), (47, 49, 50));
        assert_eq!(game.heroes.each_ref().map(|h| h.level), [36; 4]);
        assert_eq!(game.heroes.each_ref().map(|h| h.bond), [21, 20, 20, 20]);
        assert_eq!((game.reverie, game.surge), (9388.0, 0.34));
        assert_eq!((game.lucidity, game.awakenings, game.memories), (8, 1, 4));
        assert_eq!((game.ended, game.slept), (false, None));
        assert_eq!((game.victories, game.falls), (658, 191));
        assert_eq!(game.foes.len(), 2);
        assert!(game.tends_bonds);
        assert!(game.fast_forward(3600.0).victories > 0);

        // In the middle of a fight, with keepsakes.
        fs::write(&path, include_str!("../tests/saves/0.2.0.json")).unwrap();
        let Loaded::Save(save) = load(&path).unwrap() else { panic!("the save was set aside") };
        assert_eq!(
            (save.settings.text_percent(), save.settings.music(), save.settings.calm),
            (115, 75, true)
        );
        let mut game = save.game;
        assert_eq!((game.phase, game.foes.len()), (Phase::Fighting, 4));
        assert_eq!(game.heroes.each_ref().map(|h| h.bond), [28, 27, 27, 27]);
        assert_eq!((game.found, game.bag.len(), game.worn.iter().flatten().count()), (40, 6, 4));
        assert!(!game.ended && game.slept.is_some() && game.tends_bonds);
        assert!(game.fast_forward(3600.0).victories > 0);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn only_one_copy_can_claim_the_save() {
        let folder = folder("claim");
        let path = folder.join("save.json");
        let first = claim(&path).unwrap();
        assert!(first.is_some());
        assert!(claim(&path).unwrap().is_none());
        drop(first);
        assert!(claim(&path).unwrap().is_some());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_broken_save_is_kept_aside() {
        let folder = folder("broken");
        let path = folder.join("save.json");
        let mut newer = Save::new(Game::new(1), Language::English, Settings::default(), 0.0);
        newer.version = VERSION + 1;
        let mut unsound = Save::new(Game::new(1), Language::English, Settings::default(), 0.0);
        unsound.game.depth = 0;
        fs::create_dir_all(&folder).unwrap();
        for text in [
            "{ half a fi".to_owned(),
            serde_json::to_string(&newer).unwrap(),
            serde_json::to_string(&unsound).unwrap(),
        ] {
            fs::write(&path, &text).unwrap();
            assert_eq!(load(&path).unwrap(), Loaded::SetAside);
            assert!(!path.exists());
            let kept: Vec<_> = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).collect();
            assert_eq!(kept.len(), 1);
            assert_eq!(fs::read_to_string(&kept[0]).unwrap(), text);
            fs::remove_file(&kept[0]).unwrap();
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
