//! Who waits beside the way, and the dares that come of it.

use super::*;

/// What an answer to a meeting brings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gift {
    Reverie,
    /// Fills the Surge.
    Surge,
    /// Everyone recovers.
    Health,
    Keepsake,
    /// The next fight that is not with a Nightmare is harder, and pays far more.
    Dare,
}

/// Something that is no foe, and two ways to deal with it.
pub(super) struct Encountered {
    /// The only place where it is met, or anywhere.
    pub(super) stratum: Option<u32>,
    pub(super) answers: [Gift; 2],
}

const fn met(stratum: Option<u32>, first: Gift, second: Gift) -> Encountered {
    Encountered { stratum, answers: [first, second] }
}

pub const MEETINGS: usize = 12;
pub(super) const ENCOUNTERED: [Encountered; MEETINGS] = [
    met(None, Gift::Health, Gift::Reverie),
    met(None, Gift::Health, Gift::Keepsake),
    met(Some(0), Gift::Dare, Gift::Keepsake),
    met(Some(0), Gift::Surge, Gift::Reverie),
    met(Some(1), Gift::Dare, Gift::Reverie),
    met(Some(1), Gift::Health, Gift::Surge),
    met(Some(2), Gift::Surge, Gift::Health),
    met(Some(2), Gift::Dare, Gift::Keepsake),
    met(Some(3), Gift::Health, Gift::Keepsake),
    met(Some(3), Gift::Reverie, Gift::Dare),
    met(Some(4), Gift::Reverie, Gift::Surge),
    met(Some(4), Gift::Health, Gift::Keepsake),
];
/// How long one waits for an answer.
pub const MEETING_SECS: f64 = 120.0;
/// The time up to the first one, and the least and the spread between two.
pub(super) const FIRST_MEETING_SECS: f64 = 300.0;
pub(super) const MEETING_EVERY: f64 = 480.0;
const MEETING_SPREAD: u32 = 241;
/// Reverie in fights won: for an answer, for one that went by, and for a dare.
const ANSWERED: f64 = 12.0;
pub(super) const WENT_BY: f64 = 2.0;
const DARED: f64 = 20.0;
/// How much harder a dare makes the foes: their health and their blows.
pub(super) const DARE: (f64, f64) = (1.5, 1.25);

/// Something that waits beside the way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Meeting {
    pub kind: u32,
    /// Seconds until it goes by.
    pub left: f64,
}

/// A harder fight that the player asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Dare {
    #[default]
    None,
    Ahead,
    Fought,
}

/// For saves from before there were meetings.
pub(super) fn first_meeting() -> f64 {
    FIRST_MEETING_SECS
}

impl Game {
    /// Lets somebody come between two fights, and go by when there is no answer.
    pub(super) fn meet(&mut self, events: &mut Vec<Event>) {
        if let Some(meeting) = &mut self.meeting {
            meeting.left -= TICK;
            if meeting.left <= 0.0 {
                self.end_meeting(None, events);
            }
            return;
        }
        self.until_meeting = (self.until_meeting - TICK).max(0.0);
        if self.until_meeting > 0.0 || !matches!(self.phase, Phase::Sinking(_)) {
            return;
        }
        let here = self.stratum();
        // Under the vow of silence nobody promises a Surge.
        let fits = |m: &Encountered| {
            m.stratum.is_none_or(|s| s == here) && !(self.vows[SILENCE] && m.answers.contains(&Gift::Surge))
        };
        let around: Vec<usize> = (0..MEETINGS).filter(|&m| fits(&ENCOUNTERED[m])).collect();
        let kind = around[self.roll(around.len() as u32) as usize] as u32;
        self.meeting = Some(Meeting { kind, left: MEETING_SECS });
    }

    /// What the two answers to a meeting bring.
    pub fn gifts(kind: u32) -> [Gift; 2] {
        ENCOUNTERED[kind as usize].answers
    }

    /// What so many fights at this depth bring in.
    pub(super) fn worth_of_fights(&self, fights: f64) -> f64 {
        (6.0 * 1.11f64.powf(f64::from(self.depth - 1)) * self.lucid() * fights).round()
    }

    /// The Reverie that an answer brings now, or a dare once it is won.
    pub fn gift_worth(&self, gift: Gift) -> f64 {
        match gift {
            Gift::Reverie => self.worth_of_fights(ANSWERED),
            Gift::Dare => self.worth_of_fights(DARED),
            Gift::Surge | Gift::Health | Gift::Keepsake => 0.0,
        }
    }

    /// Gives one of the two answers to whoever waits.
    pub fn answer(&mut self, answer: usize, events: &mut Vec<Event>) -> bool {
        if self.meeting.is_some() {
            self.end_meeting(Some(answer), events);
            return true;
        }
        false
    }

    fn end_meeting(&mut self, answer: Option<usize>, events: &mut Vec<Event>) {
        let Some(Meeting { kind, .. }) = self.meeting.take() else { return };
        self.until_meeting = MEETING_EVERY + f64::from(self.roll(MEETING_SPREAD));
        self.tally.meetings[kind as usize][answer.unwrap_or(2)] += 1;
        let gift = answer.map(|answer| Self::gifts(kind)[answer]);
        let reverie = gift.map_or(self.worth_of_fights(WENT_BY), |gift| self.gift_worth(gift));
        events.push(Event::Met { kind, gift, reverie });
        match gift {
            None | Some(Gift::Reverie) => self.reverie += reverie,
            Some(Gift::Surge) => self.surge = if self.vows[SILENCE] { 0.0 } else { 1.0 },
            Some(Gift::Health) => self.restore(0.5),
            Some(Gift::Keepsake) => self.leave_keepsake(40, 10, events),
            Some(Gift::Dare) => self.dare = Dare::Ahead,
        }
    }
}
