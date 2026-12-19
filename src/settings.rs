//! What the player can change about how the game looks and behaves. It is kept in
//! the save beside the game, so awakening leaves it alone.

use crate::i18n::Language;
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

/// Text sizes on offer, in percent.
const TEXT_SIZES: [u32; 3] = [100, 115, 130];
/// A volume goes up by this, and after the loudest to silence.
const VOLUME_STEP: u32 = 25;

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    text_percent: u32,
    /// No flashes, shaking, sparks or rushing scenery.
    pub calm: bool,
    pub fullscreen: bool,
    /// The four talk to each other.
    pub talks: bool,
    /// A screen reader is told what happens.
    pub news: bool,
    /// The player wants another language than that of the system. Saves from before 0.5.2 do
    /// not tell.
    own_language: Option<bool>,
    music: u32,
    effects: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            text_percent: TEXT_SIZES[0],
            calm: false,
            fullscreen: false,
            talks: true,
            news: true,
            own_language: None,
            music: 50,
            effects: 50,
        }
    }
}

impl Settings {
    /// The text size in percent, whatever number the save holds.
    pub fn text_percent(&self) -> u32 {
        self.text_percent.clamp(TEXT_SIZES[0], TEXT_SIZES[TEXT_SIZES.len() - 1])
    }

    pub fn next_text_size(&mut self) {
        self.text_percent =
            TEXT_SIZES.into_iter().find(|&size| size > self.text_percent).unwrap_or(TEXT_SIZES[0]);
    }

    /// The language to start in: that of the system, which may have changed since the save,
    /// unless the player wants another.
    pub fn language(&mut self, saved: Option<Language>, system: Language) -> Language {
        let Some(saved) = saved else {
            // Nothing that this version can speak.
            self.own_language = Some(false);
            return system;
        };
        let own = *self.own_language.get_or_insert(saved != system);
        if own { saved } else { system }
    }

    /// The player picked a language of their own, or that of the system, whatever it will be.
    pub fn pick_language(&mut self, own: bool) {
        self.own_language = Some(own);
    }

    pub fn follows_system(&self) -> bool {
        self.own_language == Some(false)
    }

    /// Volumes in percent; 0 is off.
    pub fn music(&self) -> u32 {
        self.music.min(100)
    }

    pub fn effects(&self) -> u32 {
        self.effects.min(100)
    }

    pub fn next_music(&mut self) {
        self.music = next_volume(self.music);
    }

    pub fn next_effects(&mut self) {
        self.effects = next_volume(self.effects);
    }
}

fn next_volume(now: u32) -> u32 {
    if now >= 100 { 0 } else { (now / VOLUME_STEP + 1) * VOLUME_STEP }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_go_round_through_silence() {
        let mut settings = Settings::default();
        let seen: Vec<u32> = (0..5)
            .map(|_| {
                settings.next_music();
                settings.music()
            })
            .collect();
        assert_eq!(seen, [75, 100, 0, 25, 50]);
        assert_eq!(settings.effects(), 50, "the other volume is its own");
        settings.effects = u32::MAX;
        assert_eq!(settings.effects(), 100);
        settings.next_effects();
        assert_eq!(settings.effects(), 0);
    }

    #[test]
    fn the_language_is_that_of_the_system_unless_the_player_picked_another() {
        use Language::{English, TraditionalChinese as Chinese};
        // A new game, then one whose system has changed.
        let mut settings = Settings::default();
        assert_eq!(settings.language(Some(English), English), English);
        assert!(settings.follows_system());
        assert_eq!(settings.language(Some(English), Chinese), Chinese);

        settings.pick_language(true);
        assert!(!settings.follows_system());
        assert_eq!(settings.language(Some(English), Chinese), English);
        settings.pick_language(false);
        assert_eq!(settings.language(Some(Chinese), English), English);

        // A save from before: another language than the system's was picked.
        assert_eq!(Settings::default().language(Some(Chinese), English), Chinese);

        // One that a later version speaks.
        settings.pick_language(true);
        assert_eq!(settings.language(None, Chinese), Chinese);
        assert!(settings.follows_system());
    }

    #[test]
    fn text_sizes_go_round_and_stay_in_range() {
        let mut settings = Settings::default();
        let seen: Vec<u32> = (0..4)
            .map(|_| {
                settings.next_text_size();
                settings.text_percent()
            })
            .collect();
        assert_eq!(seen, [115, 130, 100, 115]);
        for odd in [0, 5000] {
            settings.text_percent = odd;
            assert!((100..=130).contains(&settings.text_percent()));
        }
    }
}
