//! The save: what is in it, and what happens when it is broken.

#[cfg(target_arch = "wasm32")]
use crate::browser as place;
#[cfg(not(target_arch = "wasm32"))]
use crate::disk as place;
use crate::{i18n::Language, settings::Settings, sim::Game};
use base64::{Engine, prelude::BASE64_STANDARD_NO_PAD};
use serde::{Deserialize, Serialize};
use std::{io, path::Path};
// The standard library has no clock in a browser.
use web_time::{SystemTime, UNIX_EPOCH};

pub use place::{Lock, default_path};

const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    version: u32,
    /// Unix seconds; time away is counted from here.
    pub saved_at: f64,
    /// For versions up to 0.5.2. They know two languages and set a save with another one aside.
    language: Language,
    /// The tag of the language in use. The saves of those versions have only the one above.
    #[serde(default)]
    spoken: Option<String>,
    #[serde(default)]
    pub settings: Settings,
    pub game: Game,
}

impl Save {
    pub fn new(game: Game, language: Language, settings: Settings, saved_at: f64) -> Self {
        let spoken = Some(language.tag().to_owned());
        let language = match language {
            Language::SimplifiedChinese | Language::TraditionalChinese => Language::TraditionalChinese,
            _ => Language::English,
        };
        Self { version: VERSION, saved_at, language, spoken, settings, game }
    }

    /// None when only a later version speaks it.
    pub fn language(&self) -> Option<Language> {
        self.spoken.as_ref().map_or(Some(self.language), |tag| Language::of_tag(tag))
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
    if let Some(save) = usable(&text) {
        return Ok(Loaded::Save(Box::new(save)));
    }
    let aside = path.with_extension(format!("broken-{}.json", unix_now() as u64));
    place::rename(path, &aside)?;
    Ok(Loaded::SetAside)
}

fn usable(json: &[u8]) -> Option<Save> {
    let mut save: Save = serde_json::from_slice(json).ok()?;
    if save.version != VERSION || !save.game.is_sound() {
        return None;
    }
    save.game.count_what_shows();
    Some(save)
}

/// What a save taken along as text begins with.
const TEXT_MARK: &str = "ETERNAL-SLEEP";

/// Why a pasted text is not a save to go on with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// Something else, or nothing at all.
    NotASave,
    /// Cut off or changed on the way.
    Damaged,
    /// From a later version of the game.
    Newer,
}

/// The save as one line of text, with a checksum that shows when some of it is missing.
pub fn to_text(save: &Save) -> io::Result<String> {
    let json = serde_json::to_vec(save)?;
    Ok(format!("{TEXT_MARK}:{:08x}:{}", crc32fast::hash(&json), BASE64_STANDARD_NO_PAD.encode(json)))
}

pub fn from_text(text: &str) -> Result<Save, Refused> {
    #[derive(Deserialize)]
    struct Version {
        version: u32,
    }
    // Mail and chat programs break long lines.
    let text: String = text.split_whitespace().collect();
    let rest = text.strip_prefix(TEXT_MARK).ok_or(Refused::NotASave)?;
    let mut parts = rest.splitn(3, ':').skip(1);
    let sum = parts.next().and_then(|sum| u32::from_str_radix(sum, 16).ok()).ok_or(Refused::Damaged)?;
    let json = parts.next().and_then(|json| BASE64_STANDARD_NO_PAD.decode(json).ok());
    let json = json.filter(|json| crc32fast::hash(json) == sum).ok_or(Refused::Damaged)?;
    match serde_json::from_slice::<Version>(&json) {
        Ok(Version { version }) if version > VERSION => Err(Refused::Newer),
        _ => usable(&json).ok_or(Refused::Damaged),
    }
}

/// Keeps a save that another one is about to replace, under a name of its own.
pub fn keep_aside(path: &Path, save: &Save) -> io::Result<()> {
    store(&path.with_extension(format!("replaced-{}.json", unix_now() as u64)), save)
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
        assert_eq!((save.saved_at, save.language()), (1765785600.5, Some(Language::TraditionalChinese)));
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

        // With lessons, and before the book counted anything.
        fs::write(&path, include_str!("../tests/saves/0.3.0.json")).unwrap();
        let Loaded::Save(save) = load(&path).unwrap() else { panic!("the save was set aside") };
        let mut game = save.game;
        assert_eq!((game.lessons, game.lucidity_left()), ([1, 0, 1, 0, 1], 5));
        // What the save tells all the same: five memories, and what the party carries.
        assert_eq!(game.tally.nightmares, [1; 5]);
        assert!((0..5).all(|stratum| game.nightmares_rested(stratum) == 1));
        assert_eq!((game.goal(5), game.goal(10), game.new_goals()), ((5, 10), (5, 15), vec![0]));
        assert!(game.fast_forward(3600.0).victories > 0);
        assert!(game.tally.foes.iter().sum::<u64>() > 0);
        // The book goes on from there, and forgets nothing.
        let (known, _) = game.goal(10);
        while let Some(&keepsake) = game.bag.first() {
            game.let_go(keepsake);
        }
        assert!(known >= 5 && game.goal(10).0 == known);
        while game.tally.nightmares == [1; 5] {
            game.fast_forward(60.0);
        }
        assert!(game.goal(9).0 > 5);

        // With the book and vows, and before the dreamer could awaken by itself.
        fs::write(&path, include_str!("../tests/saves/0.4.0.json")).unwrap();
        let Loaded::Save(save) = load(&path).unwrap() else { panic!("the save was set aside") };
        let mut game = save.game;
        assert_eq!((game.vows, game.next_vows), ([true, false, false, false], [false, true, false, true]));
        assert_eq!((game.vow_depths, game.tally.foes[0], game.awakenings), ([79, 0, 0, 0], 144, 1));
        assert!(!game.awakens && game.fast_forward(24.0 * 3600.0).awakenings == 0);
        assert!(game.choose_awakening() && game.fast_forward(24.0 * 3600.0).awakenings > 0);

        // With awakening by itself chosen, and before the game followed the system's language.
        fs::write(&path, include_str!("../tests/saves/0.5.0.json")).unwrap();
        let Loaded::Save(mut save) = load(&path).unwrap() else { panic!("the save was set aside") };
        assert!(save.game.awakens && save.game.fast_forward(24.0 * 3600.0).awakenings > 0);
        assert_eq!(save.language(), Some(Language::English));
        assert_eq!(
            save.settings.language(Some(Language::English), Language::TraditionalChinese),
            Language::English
        );

        // With a language picked by hand, and before saves told it by its tag.
        fs::write(&path, include_str!("../tests/saves/0.5.2.json")).unwrap();
        let Loaded::Save(mut save) = load(&path).unwrap() else { panic!("the save was set aside") };
        assert_eq!(save.language(), Some(Language::TraditionalChinese));
        assert_eq!(save.settings.language(save.language(), Language::English), Language::TraditionalChinese);
        assert_eq!((save.game.depth, save.game.cleared, save.game.victories), (8, 7, 7));

        // Before there were second arts.
        fs::write(&path, include_str!("../tests/saves/0.6.0.json")).unwrap();
        let Loaded::Save(save) = load(&path).unwrap() else { panic!("the save was set aside") };
        assert_eq!((save.language(), save.game.depth), (Some(Language::English), 8));
        assert_eq!((save.game.second_learned, save.game.second_used), ([false; 4], [false; 4]));
        assert_eq!((save.game.tally.burdens, save.game.meeting), ([0; 5], None));

        // With second arts, burdens and meetings, and before the four talked.
        fs::write(&path, include_str!("../tests/saves/0.7.0.json")).unwrap();
        let Loaded::Save(mut save) = load(&path).unwrap() else { panic!("the save was set aside") };
        assert_eq!(save.language(), Some(Language::TraditionalChinese));
        assert!(save.settings.talks, "they talk unless the player says otherwise");
        let game = &mut save.game;
        assert_eq!((game.depth, game.second_used, game.tally.burdens), (139, [true; 4], [20, 10, 1, 0, 0]));
        assert_eq!((game.tally.meetings[0], game.worn[0].map(|k| k.depth)), ([0, 0, 136], Some(120)));
        assert!(game.is_sound() && game.fast_forward(3600.0).victories > 0);
        fs::remove_dir_all(folder).unwrap();
    }

    /// Going back to an older version takes no progress away.
    #[test]
    fn a_save_in_a_language_of_a_later_version_still_loads() {
        let mut game = Game::new(9);
        game.fast_forward(1234.5);
        let save = Save::new(game, Language::English, Settings::default(), 5.0);
        let json = String::from_utf8(serde_json::to_vec(&save).unwrap()).unwrap();
        let later = json.replace(r#""spoken":"en""#, r#""spoken":"tlh""#);
        assert_ne!(json, later);
        let read = usable(later.as_bytes()).unwrap();
        assert_eq!((read.language(), read.game), (None, save.game));

        // Versions up to 0.5.2 read only this one, and know only these two.
        for language in Language::ALL {
            let save = Save::new(Game::new(1), language, Settings::default(), 0.0);
            assert!(matches!(save.language, Language::English | Language::TraditionalChinese));
            assert_eq!(save.language(), Some(language));
        }
    }

    #[test]
    fn a_save_travels_as_text() {
        let save = usable(include_bytes!("../tests/saves/0.2.0.json")).unwrap();
        let text = to_text(&save).unwrap();
        assert!(text.is_ascii() && !text.contains(char::is_whitespace));
        assert_eq!(from_text(&text).as_ref(), Ok(&save));
        let (first, second) = text.split_at(1000);
        assert_eq!(from_text(&format!("  {first}\r\n{second}\n")).as_ref(), Ok(&save));

        for other in ["", "   ", "hello", "{}"] {
            assert_eq!(from_text(other), Err(Refused::NotASave), "{other}");
        }
        for end in [TEXT_MARK.len(), TEXT_MARK.len() + 4, 100, text.len() - 1] {
            assert_eq!(from_text(&text[..end]), Err(Refused::Damaged), "cut at {end}");
        }
        let mut changed = text.into_bytes();
        changed[500] = if changed[500] == b'Q' { b'R' } else { b'Q' };
        assert_eq!(from_text(&String::from_utf8(changed).unwrap()), Err(Refused::Damaged));

        let mut newer = save.clone();
        newer.version = VERSION + 1;
        assert_eq!(from_text(&to_text(&newer).unwrap()), Err(Refused::Newer));
        let mut unsound = save;
        unsound.game.depth = 0;
        assert_eq!(from_text(&to_text(&unsound).unwrap()), Err(Refused::Damaged));
    }

    #[test]
    fn a_replaced_save_is_kept() {
        let folder = folder("replaced");
        let path = folder.join("save.json");
        let save = Save::new(Game::new(3), Language::English, Settings::default(), 5.0);
        keep_aside(&path, &save).unwrap();
        assert!(!path.exists());
        let kept = fs::read_dir(&folder).unwrap().next().unwrap().unwrap().path();
        assert!(kept.file_name().unwrap().to_str().unwrap().starts_with("save.replaced-"));
        assert_eq!(load(&kept).unwrap(), Loaded::Save(Box::new(save)));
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
