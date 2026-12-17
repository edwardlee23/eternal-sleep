//! The game rules, free of Bevy: battle, growth, sinking, awakening.
//!
//! Everything advances in fixed ticks, and time spent away runs through the same
//! ticks as time spent watching, so the two can never drift apart.

mod fight;
mod growth;
mod meetings;
#[cfg(test)]
mod tests;

pub use fight::*;
pub use growth::*;
pub use meetings::*;

use serde::{Deserialize, Serialize};

pub const TICK: f64 = 0.1;
/// Time away beyond this is not simulated.
pub const MAX_AWAY_SECS: f64 = 24.0 * 3600.0;
pub const HEROES: usize = 4;
pub const MAX_FOES: usize = 4;
pub const MEMORIES: u32 = 10;
pub const DEPTHS_PER_STRATUM: u32 = 10;
pub const STRATA: u32 = 5;
pub const FOE_KINDS: u32 = 5;
/// There is nothing below this. A little further down the health of foes would leave
/// the numbers; a party that plays never gets near.
pub const DEEPEST: u32 = 5000;
/// More than a party could ever count, for what is kept in 64 bits and in 32.
const MOST_COUNTED: u64 = 1 << 53;
const MOST_COUNTED_SMALL: u32 = 1 << 29;

const SINK_SECS: f64 = 1.6;
const FALL_SECS: f64 = 3.0;

pub const VALOR: usize = 0;
pub const REASON: usize = 1;
pub const MERCY: usize = 2;
pub const WHIMSY: usize = 3;

struct HeroBase {
    hp: f64,
    atk: f64,
    /// Share of the action gauge filled per second.
    speed: f64,
    /// Every n-th action is the hero's art.
    art_every: u32,
    /// How strongly foes are drawn to this hero.
    threat: u32,
}

const BASES: [HeroBase; HEROES] = [
    HeroBase { hp: 130.0, atk: 10.0, speed: 0.50, art_every: 3, threat: 5 },
    HeroBase { hp: 70.0, atk: 13.0, speed: 0.40, art_every: 3, threat: 1 },
    HeroBase { hp: 80.0, atk: 7.0, speed: 0.45, art_every: 4, threat: 1 },
    HeroBase { hp: 75.0, atk: 9.0, speed: 0.75, art_every: 4, threat: 2 },
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hero {
    pub level: u32,
    pub xp: f64,
    pub bond: u32,
    pub hp: f64,
    pub gauge: f64,
    pub actions: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Foe {
    pub kind: u32,
    pub boss: bool,
    pub hp: f64,
    pub max_hp: f64,
    pub atk: f64,
    pub speed: f64,
    pub gauge: f64,
    pub actions: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    /// Between fights; the next one starts when the timer runs out.
    Sinking(f64),
    Fighting,
    /// The whole party is down.
    Fallen(f64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Hero(usize),
    Foe(usize),
}

/// What kind of action it was.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    Blow,
    Heal,
    /// A hero's or a Nightmare's own.
    Art,
    /// The other one that a hero can learn.
    SecondArt,
}

/// What happened, for whoever draws it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Encounter,
    Act {
        unit: Unit,
        deed: Deed,
        /// Nobody in particular when it is for everyone it can reach.
        target: Option<Unit>,
    },
    Hurt {
        unit: Unit,
        amount: f64,
        crit: bool,
    },
    Healed {
        unit: Unit,
        amount: f64,
    },
    /// A blow met a shell.
    Glanced {
        unit: Unit,
    },
    Surge,
    Victory,
    PartyFell,
    MemoryFound {
        index: u32,
    },
    KeepsakeFound(Keepsake),
    /// The dreamer awoke without the player, and this much Lucidity came of it.
    Awoke {
        lucidity: u64,
    },
    /// What came of a meeting; nothing but the Reverie when it went by.
    Met {
        kind: u32,
        gift: Option<Gift>,
        reverie: f64,
    },
}

/// What the party did while nobody was watching.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Journal {
    pub secs: f64,
    pub from_depth: u32,
    pub to_depth: u32,
    pub victories: u64,
    pub falls: u64,
    pub levels: u32,
    pub bonds: u32,
    /// Earned, whether or not the party has spent it since.
    pub reverie: f64,
    pub memories: u32,
    pub keepsakes: u64,
    pub awakenings: u32,
    pub lucidity: u64,
}

/// What an awakening takes away, as it was at one moment, to tell what was earned since.
struct Earned {
    levels: u32,
    bonds: [u32; HEROES],
    reverie: f64,
}

impl Journal {
    /// Adds what came after it, so that both are told as one.
    pub fn extend(&mut self, later: &Journal) {
        self.secs += later.secs;
        self.to_depth = later.to_depth;
        self.victories += later.victories;
        self.falls += later.falls;
        self.levels += later.levels;
        self.bonds += later.bonds;
        self.reverie += later.reverie;
        self.memories += later.memories;
        self.keepsakes += later.keepsakes;
        self.awakenings += later.awakenings;
        self.lucidity += later.lucidity;
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    rng: u64,
    /// Time not yet turned into a whole tick.
    carry: f64,
    pub depth: u32,
    /// Deepest depth cleared in this sleep.
    pub cleared: u32,
    pub best_depth: u32,
    pub heroes: [Hero; HEROES],
    pub foes: Vec<Foe>,
    pub phase: Phase,
    pub reverie: f64,
    pub surge: f64,
    pub lucidity: u64,
    pub awakenings: u32,
    /// Memories recovered, in order; kept through every awakening.
    pub memories: u32,
    pub victories: u64,
    pub falls: u64,
    /// What each hero wears; kept through awakenings.
    #[serde(default)]
    pub worn: [Option<Keepsake>; HEROES],
    /// What nobody wears, the strongest first; lost on awakening.
    #[serde(default)]
    pub bag: Vec<Keepsake>,
    /// Keepsakes found in all sleeps.
    #[serde(default)]
    pub found: u64,
    /// The player has woken up and read the ending. The dream goes on all the same.
    #[serde(default)]
    pub ended: bool,
    /// Seconds slept in all; None in a game begun before this was counted.
    #[serde(default)]
    pub slept: Option<f64>,
    /// The party deepens its bonds by itself, also while nobody watches.
    #[serde(default = "yes")]
    pub tends_bonds: bool,
    /// The dreamer awakens by itself once a sleep gets nowhere; the player has to ask for it.
    #[serde(default)]
    pub awakens: bool,
    /// Seconds since the party got deeper in this sleep.
    #[serde(default)]
    stuck: f64,
    /// Ranks learned; kept through awakenings.
    #[serde(default)]
    pub lessons: [u32; LESSONS],
    /// Who has learned a second art, and who uses it; kept through awakenings.
    #[serde(default)]
    pub second_learned: [bool; HEROES],
    #[serde(default)]
    pub second_used: [bool; HEROES],
    /// Who or what waits for an answer, and otherwise the seconds until somebody does.
    #[serde(default)]
    pub meeting: Option<Meeting>,
    #[serde(default = "first_meeting")]
    until_meeting: f64,
    #[serde(default)]
    dare: Dare,
    /// Seconds that this fight has taken.
    #[serde(default)]
    fought: f64,
    /// Counted since 0.4.0; kept through awakenings.
    #[serde(default)]
    pub tally: Tally,
    /// Goals the player has heard about, one bit each.
    #[serde(default)]
    pub goals_told: u32,
    /// Vows that hold in this sleep.
    #[serde(default)]
    pub vows: [bool; VOWS],
    /// Vows for the next one.
    #[serde(default)]
    pub next_vows: [bool; VOWS],
    /// The deepest depth cleared under each vow.
    #[serde(default)]
    pub vow_depths: [u32; VOWS],
}

fn yes() -> bool {
    true
}

impl Game {
    pub fn new(seed: u64) -> Self {
        let mut game = Self {
            rng: seed | 1,
            carry: 0.0,
            depth: 1,
            cleared: 0,
            best_depth: 1,
            heroes: std::array::from_fn(|_| Hero {
                level: 1,
                xp: 0.0,
                bond: 0,
                hp: 0.0,
                gauge: 0.0,
                actions: 0,
            }),
            foes: Vec::new(),
            phase: Phase::Sinking(SINK_SECS),
            reverie: 0.0,
            surge: 0.0,
            lucidity: 0,
            awakenings: 0,
            memories: 0,
            victories: 0,
            falls: 0,
            worn: [None; HEROES],
            bag: Vec::new(),
            found: 0,
            ended: false,
            slept: Some(0.0),
            tends_bonds: true,
            awakens: false,
            stuck: 0.0,
            lessons: [0; LESSONS],
            second_learned: [false; HEROES],
            second_used: [false; HEROES],
            meeting: None,
            until_meeting: FIRST_MEETING_SECS,
            dare: Dare::None,
            fought: 0.0,
            tally: Tally::default(),
            goals_told: 0,
            vows: [false; VOWS],
            next_vows: [false; VOWS],
            vow_depths: [0; VOWS],
        };
        game.restore(1.0);
        game
    }

    /// False for a state the rules could never reach, as in a save edited by hand.
    /// A change of any one value has to end here or play on; a test tries them all.
    pub fn is_sound(&self) -> bool {
        let fair = |v: f64| v.is_finite() && v >= 0.0;
        let share = |v: f64| (0.0..=1.0).contains(&v);
        let timer_runs_out = match self.phase {
            Phase::Sinking(left) => (0.0..=SINK_SECS).contains(&left),
            Phase::Fallen(left) => (0.0..=FALL_SECS).contains(&left),
            Phase::Fighting => self.foes.iter().any(|f| f.hp > 0.0),
        };
        self.rng != 0
            && timer_runs_out
            && self.depth >= 1
            && self.depth <= self.best_depth
            && self.best_depth <= DEEPEST
            && self.cleared < self.best_depth
            && share(self.carry)
            && fair(self.reverie)
            && share(self.surge)
            && self.memories <= MEMORIES
            && (!self.ended || self.can_wake())
            && (self.ended || (self.vows, self.next_vows) == Default::default())
            && self.vow_depths.iter().all(|&depth| depth < self.best_depth)
            && self.slept.is_none_or(fair)
            && fair(self.stuck)
            && (self.can_choose_awakening() || !self.awakens)
            && self.lessons.iter().all(|&rank| rank <= LESSON_RANKS)
            && self.lucidity >= self.lucidity_spent()
            && (0..HEROES).all(|h| self.second_learned[h] || !self.second_used[h])
            && self.meeting.is_none_or(|m| m.kind < MEETINGS as u32 && (0.0..=MEETING_SECS).contains(&m.left))
            && fair(self.until_meeting)
            && fair(self.fought)
            && self.foes.len() <= MAX_FOES
            && self.bag.len() <= BAG
            && self
                .worn
                .iter()
                .flatten()
                .chain(&self.bag)
                .all(|k| k.kind < KEEPSAKE_KINDS && k.rarity < RARITIES && (1..=DEEPEST).contains(&k.depth))
            && self.foes.iter().all(|f| {
                f.kind <= FOE_KINDS
                    && fair(f.hp)
                    && f.max_hp > 0.0
                    && fair(f.atk)
                    && f.speed > 0.0
                    && share(f.gauge)
            })
            && self.counts_are_fair()
            && self.heroes.iter().all(|h| h.level >= 1 && fair(h.xp) && fair(h.hp) && share(h.gauge))
            && (0..HEROES).all(|h| fair(self.max_hp(h)) && fair(self.attack(h)))
    }

    /// Nobody has counted so far that the next one, or their sum, would leave the numbers.
    fn counts_are_fair(&self) -> bool {
        let tally = &self.tally;
        let many = [self.victories, self.falls, self.found];
        let kinds = [tally.foes, tally.nightmares, tally.broken, tally.burdens];
        let counts = many
            .iter()
            .chain(kinds.iter().flatten())
            .chain(tally.keepsakes.iter().flatten())
            .chain(tally.meetings.iter().flatten());
        let small = self.heroes.iter().flat_map(|h| [h.level, h.actions]);
        let mut small = small.chain(self.foes.iter().map(|f| f.actions)).chain([self.awakenings]);
        counts.copied().all(|count| count <= MOST_COUNTED) && small.all(|count| count <= MOST_COUNTED_SMALL)
    }

    pub fn stratum(&self) -> u32 {
        (self.depth - 1) / DEPTHS_PER_STRATUM % STRATA
    }

    pub fn is_boss_depth(depth: u32) -> bool {
        depth.is_multiple_of(DEPTHS_PER_STRATUM)
    }

    pub fn advance(&mut self, secs: f64, events: &mut Vec<Event>) {
        self.carry += secs.max(0.0);
        while self.carry >= TICK {
            self.carry -= TICK;
            self.tick(events);
        }
    }

    /// Plays out time away and sums it up.
    pub fn fast_forward(&mut self, secs: f64) -> Journal {
        let secs = secs.clamp(0.0, MAX_AWAY_SECS);
        let mut journal = Journal { secs, from_depth: self.depth, ..Journal::default() };
        let (victories, falls, memories) = (self.victories, self.falls, self.memories);
        let (found, awakenings, lucidity) = (self.found, self.awakenings, self.lucidity);
        let mut since = self.earned();
        let mut events = Vec::new();
        let mut left = secs;
        while left > 0.0 {
            let step = left.min(60.0);
            self.carry += step;
            while self.carry >= TICK {
                self.carry -= TICK;
                let ends = self.gives_up();
                if ends {
                    self.sum_up(&since, &mut journal);
                }
                self.tick(&mut events);
                if ends {
                    since = self.earned();
                }
            }
            events.clear();
            left -= step;
        }
        journal.to_depth = self.depth;
        journal.victories = self.victories - victories;
        journal.falls = self.falls - falls;
        journal.memories = self.memories - memories;
        journal.keepsakes = self.found - found;
        journal.awakenings = self.awakenings - awakenings;
        journal.lucidity = self.lucidity - lucidity;
        self.sum_up(&since, &mut journal);
        journal
    }

    fn earned(&self) -> Earned {
        Earned {
            levels: self.total_levels(),
            bonds: self.heroes.each_ref().map(|h| h.bond),
            reverie: self.reverie,
        }
    }

    /// Adds what this sleep has earned since then.
    fn sum_up(&self, since: &Earned, journal: &mut Journal) {
        journal.levels += self.total_levels() - since.levels;
        let deepened = || (0..HEROES).flat_map(|h| since.bonds[h]..self.heroes[h].bond);
        journal.bonds += deepened().count() as u32;
        journal.reverie += self.reverie - since.reverie + deepened().map(bond_price).sum::<f64>();
    }

    fn total_levels(&self) -> u32 {
        self.heroes.iter().map(|h| h.level).sum()
    }

    fn tick(&mut self, events: &mut Vec<Event>) {
        if let Some(slept) = &mut self.slept {
            *slept += TICK;
        }
        // Before anything else, so that the journal can look at the same moment.
        if self.gives_up() {
            let lucidity = self.awaken_gain();
            self.awaken();
            events.push(Event::Awoke { lucidity });
        }
        self.stuck += TICK;
        self.meet(events);
        match self.phase {
            Phase::Sinking(left) if left > TICK => self.phase = Phase::Sinking(left - TICK),
            Phase::Sinking(_) => self.encounter(events),
            Phase::Fallen(left) if left > TICK => self.phase = Phase::Fallen(left - TICK),
            Phase::Fallen(_) => {
                self.depth = self.depth.saturating_sub(RETREAT_DEPTHS).max(1);
                self.foes.clear();
                self.restore(1.0);
                self.phase = Phase::Sinking(SINK_SECS);
            }
            Phase::Fighting => self.fight(events),
        }
    }

    /// xorshift64*; the seed is saved, so a reload cannot reroll a fight.
    fn roll(&mut self, below: u32) -> u32 {
        self.rng ^= self.rng >> 12;
        self.rng ^= self.rng << 25;
        self.rng ^= self.rng >> 27;
        let value = self.rng.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 32;
        (value % u64::from(below)) as u32
    }

    fn jitter(&mut self) -> f64 {
        0.9 + 0.02 * f64::from(self.roll(11))
    }
}

#[cfg(test)]
impl Game {
    /// A dreamer who awakens by itself, in front of a Nightmare that nobody could beat.
    fn stuck_at(cleared: u32) -> Self {
        let mut game = Self::new(5);
        (game.awakenings, game.awakens) = (1, true);
        (game.cleared, game.depth, game.best_depth) = (cleared, cleared + 1, cleared + 1);
        game
    }

    /// The same, with only these seconds left until then.
    pub fn about_to_awaken(secs: f64) -> Self {
        Self { stuck: STUCK_SECS - secs, ..Self::stuck_at(59) }
    }
}
