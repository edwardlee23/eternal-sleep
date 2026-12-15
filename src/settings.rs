//! What the player can change about how the game looks and behaves. It is kept in
//! the save beside the game, so awakening leaves it alone.

use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};

/// Text sizes on offer, in percent.
const TEXT_SIZES: [u32; 3] = [100, 115, 130];

#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    text_percent: u32,
    /// No flashes, shaking, sparks or rushing scenery.
    pub calm: bool,
    pub fullscreen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { text_percent: TEXT_SIZES[0], calm: false, fullscreen: false }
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
