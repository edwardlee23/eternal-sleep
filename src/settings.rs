//! What the player can change about how the game looks and behaves. It is kept in
//! the save beside the game, so awakening leaves it alone.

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
    music: u32,
    effects: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self { text_percent: TEXT_SIZES[0], calm: false, fullscreen: false, music: 50, effects: 50 }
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
