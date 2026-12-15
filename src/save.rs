//! The save file: where it is, how it is written, what happens when it is broken.

use crate::{i18n::Language, sim::Game};
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const VERSION: u32 = 1;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    version: u32,
    /// Unix seconds; time away is counted from here.
    pub saved_at: f64,
    pub language: Language,
    pub game: Game,
}

impl Save {
    pub fn new(game: Game, language: Language, saved_at: f64) -> Self {
        Self { version: VERSION, saved_at, language, game }
    }
}

pub fn unix_now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

/// ETERNAL_SLEEP_SAVE overrides the place, so a test run leaves the real save alone.
pub fn default_path() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ETERNAL_SLEEP_SAVE") {
        return Some(path.into());
    }
    Some(dirs::data_dir()?.join("eternal-sleep").join("save.json"))
}

/// Reads the save. One that cannot be used is moved aside, never overwritten.
pub fn load(path: &Path) -> io::Result<Option<Save>> {
    let text = match fs::read(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    if let Ok(save) = serde_json::from_slice::<Save>(&text)
        && save.version == VERSION
        && save.game.is_sound()
    {
        return Ok(Some(save));
    }
    let aside = path.with_extension(format!("broken-{}.json", unix_now() as u64));
    fs::rename(path, aside)?;
    Ok(None)
}

/// Writes beside the save and swaps it in, so a crash cannot leave half a file.
pub fn store(path: &Path, save: &Save) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let fresh = path.with_extension("tmp");
    fs::write(&fresh, serde_json::to_vec(save)?)?;
    fs::rename(&fresh, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("eternal-sleep-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_save_comes_back_the_same() {
        let folder = folder("roundtrip");
        let path = folder.join("deep").join("save.json");
        assert_eq!(load(&path).unwrap(), None);
        let mut game = Game::new(9);
        game.fast_forward(1234.5);
        let save = Save::new(game, Language::TraditionalChinese, 1000.0);
        store(&path, &save).unwrap();
        store(&path, &save).unwrap();
        assert_eq!(load(&path).unwrap(), Some(save));
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_broken_save_is_kept_aside() {
        let folder = folder("broken");
        let path = folder.join("save.json");
        let mut newer = Save::new(Game::new(1), Language::English, 0.0);
        newer.version = VERSION + 1;
        let mut unsound = Save::new(Game::new(1), Language::English, 0.0);
        unsound.game.depth = 0;
        fs::create_dir_all(&folder).unwrap();
        for text in [
            "{ half a fi".to_owned(),
            serde_json::to_string(&newer).unwrap(),
            serde_json::to_string(&unsound).unwrap(),
        ] {
            fs::write(&path, &text).unwrap();
            assert_eq!(load(&path).unwrap(), None);
            assert!(!path.exists());
            let kept: Vec<_> = fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).collect();
            assert_eq!(kept.len(), 1);
            assert_eq!(fs::read_to_string(&kept[0]).unwrap(), text);
            fs::remove_file(&kept[0]).unwrap();
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
