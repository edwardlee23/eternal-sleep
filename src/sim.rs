//! The game rules, free of Bevy: battle, growth, sinking, awakening.
//!
//! Everything advances in fixed ticks, and time spent away runs through the same
//! ticks as time spent watching, so the two can never drift apart.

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
/// Depth that must be cleared in this sleep before the dreamer can awaken.
pub const AWAKEN_DEPTH: u32 = 20;

/// After this long without getting deeper a sleep gets nowhere, and the dreamer awakens, if
/// the player wants that.
pub const STUCK_SECS: f64 = 2.0 * 3600.0;

const SINK_SECS: f64 = 1.6;
const FALL_SECS: f64 = 3.0;
const RETREAT_DEPTHS: u32 = 3;
const REST_HEAL: f64 = 0.35;
/// Chance in percent that a plain strike of Whimsy's hits twice as hard.
const TRUE_STRIKES: u32 = 30;
const LUCIDITY_BONUS: f64 = 0.10;

/// What the party can learn for Lucidity and keeps for good: one lesson for each
/// hero, in their order, and one for all.
pub const LESSONS: usize = HEROES + 1;
pub const PARTY: usize = HEROES;
pub const LESSON_RANKS: u32 = 5;
/// For each lesson what one rank adds, in percent, the last in depths: less damage
/// taken, a stronger art for each foe it strikes, health for the fallen, more true
/// strikes, a deeper start.
const LESSON_STEP: [u32; LESSONS] = [8, 5, 10, 8, 3];

/// Lucidity for the second art of a hero.
pub const SECOND_ART_PRICE: u64 = 150;
/// Share of his health that Valor's second art gives back.
const STAND_HEAL: f64 = 0.06;
/// Share of the action gauge that Whimsy's takes from every foe, for each that stands.
const PRANK_DELAY: f64 = 0.12;

/// Keepsakes the party can carry besides those it wears.
pub const BAG: usize = 6;
pub const RARITIES: u32 = 3;
/// Chance in percent that a fight with no Nightmare leaves a keepsake.
const FIND_CHANCE: u32 = 2;

/// What the party can take upon itself for a sleep once the story has ended.
pub const VOWS: usize = 4;
/// The Surge does not fill.
pub const SILENCE: usize = 0;
/// What the heroes wear does nothing.
pub const SOLITUDE: usize = 1;
/// Foes strike harder.
pub const DREAD: usize = 2;
/// Foes act faster.
pub const HASTE: usize = 3;
/// For each vow how much more Lucidity the sleep brings, in percent.
const VOW_GAIN: [u32; VOWS] = [20, 20, 30, 30];

/// What the book asks for. It gives nothing but itself.
pub const GOALS: usize = 18;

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

/// What sets a kind of foe apart, besides its numbers.
#[derive(Clone, Copy, PartialEq)]
enum Habit {
    /// Blows below a tenth of its health glance off; heavier ones break through.
    Shell,
    /// Quick and frail; its numbers say it all.
    Flits,
    /// Begins slowly and turns faster with every action.
    Winds,
    /// Every third action mends the most wounded foe.
    Mends,
    /// Whoever it strikes loses part of the action gauge.
    Slows,
}

struct FoeBase {
    hp: f64,
    atk: f64,
    speed: f64,
    habit: Habit,
}

/// The kinds of foe. They are meant to be different, not one stronger than another.
const FOES: [FoeBase; FOE_KINDS as usize] = [
    FoeBase { hp: 1.0, atk: 1.0, speed: 1.0, habit: Habit::Shell },
    FoeBase { hp: 0.75, atk: 0.9, speed: 1.45, habit: Habit::Flits },
    FoeBase { hp: 1.0, atk: 1.0, speed: 1.0, habit: Habit::Winds },
    FoeBase { hp: 0.9, atk: 1.0, speed: 1.0, habit: Habit::Mends },
    FoeBase { hp: 1.0, atk: 0.9, speed: 1.0, habit: Habit::Slows },
];
/// A Nightmare's art is every n-th of its actions.
const NIGHTMARE_ART: u32 = 3;

/// What makes the Nightmares of the deep harder, as its place in [burdens].
pub const ARMOURED: usize = 0;
pub const RESTLESS: usize = 1;
pub const HUNGRY: usize = 2;
pub const HEAVY: usize = 3;
pub const VENGEFUL: usize = 4;
pub const BURDENS: usize = 5;
/// From here on a Nightmare carries one, and from the other depth two.
const BURDENED: u32 = 110;
const BURDENED_TWICE: u32 = 160;
/// What armour lets through, but for a Surge.
const ARMOUR: f64 = 2.0 / 3.0;
/// The share of its health that a hungry one gets back for striking down a whole party.
const HUNGER: f64 = 0.08;
/// What the blow of a heavy one takes from an action gauge.
const WEIGHT: f64 = 0.2;
/// How much harder a vengeful one strikes with its last breath.
const VENGEANCE: f64 = 0.5;

/// The burdens of the Nightmare at a depth. They follow from the depth alone, so that who
/// comes again can be prepared, and the same Nightmare has others each time it returns.
pub fn burdens(depth: u32) -> impl Iterator<Item = usize> + Clone {
    let after = depth.saturating_sub(BURDENED) / DEPTHS_PER_STRATUM;
    let (place, round) = ((after % STRATA) as usize, (after / STRATA) as usize);
    let first = (place + round) % BURDENS;
    let second = (first + 1 + round % (BURDENS - 1)) % BURDENS;
    let count = usize::from(depth >= BURDENED) + usize::from(depth >= BURDENED_TWICE);
    [first, second].into_iter().take(if Game::is_boss_depth(depth) { count } else { 0 })
}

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
struct Encountered {
    /// The only place where it is met, or anywhere.
    stratum: Option<u32>,
    answers: [Gift; 2],
}

const fn met(stratum: Option<u32>, first: Gift, second: Gift) -> Encountered {
    Encountered { stratum, answers: [first, second] }
}

pub const MEETINGS: usize = 12;
const ENCOUNTERED: [Encountered; MEETINGS] = [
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
const FIRST_MEETING_SECS: f64 = 300.0;
const MEETING_EVERY: f64 = 480.0;
const MEETING_SPREAD: u32 = 241;
/// Reverie in fights won: for an answer, for one that went by, and for a dare.
const ANSWERED: f64 = 12.0;
const WENT_BY: f64 = 2.0;
const DARED: f64 = 20.0;
/// How much harder a dare makes the foes: their health and their blows.
const DARE: (f64, f64) = (1.5, 1.25);

/// How long a fight goes on as it began, and how long it then takes the blows of the foes to
/// double, over and over. Without this, foes that heal and a party that heals could go on
/// for days, and time away would bring nothing.
const PATIENCE_SECS: f64 = 120.0;
const DOUBLES_SECS: f64 = 60.0;

/// Something that waits beside the way.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Meeting {
    pub kind: u32,
    /// Seconds until it goes by.
    pub left: f64,
}

/// A harder fight that the player asked for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
enum Dare {
    #[default]
    None,
    Ahead,
    Fought,
}

/// What a keepsake does for whoever wears it, as its place in [Keepsake::kind].
pub const WATCH: u32 = 0;
pub const MUSIC_BOX: u32 = 1;
pub const LETTER: u32 = 2;
pub const LANTERN: u32 = 3;
pub const COIN: u32 = 4;
pub const KEEPSAKE_KINDS: u32 = 5;

/// For each kind the percentage a plain one from the surface gives: a faster gauge,
/// stronger arts, health back with every action, more Surge, more reverie.
const KEEPSAKE_PERCENT: [f64; KEEPSAKE_KINDS as usize] = [6.0, 18.0, 1.5, 40.0, 12.0];

/// A thing found in the dream, for one hero to wear.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Keepsake {
    pub kind: u32,
    pub rarity: u32,
    /// Where it was found; deeper ones are stronger.
    pub depth: u32,
}

impl Keepsake {
    /// How much stronger it is than a plain one of its kind from the surface.
    fn strength(&self) -> f64 {
        (1.0 + 0.5 * f64::from(self.rarity)) * (1.0 + f64::from(self.depth) / 100.0).min(3.0)
    }

    pub fn percent(&self) -> f64 {
        KEEPSAKE_PERCENT[self.kind as usize] * self.strength()
    }

    /// Reverie for letting it go.
    pub fn worth(&self) -> f64 {
        (10.0 * 1.11f64.powf(f64::from(self.depth - 1)) * f64::from(1 + self.rarity)).round()
    }
}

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

impl Foe {
    fn habit(&self) -> Option<Habit> {
        FOES.get(self.kind as usize).map(|base| base.habit)
    }

    fn pace(&self) -> f64 {
        let wound = if self.habit() == Some(Habit::Winds) {
            (0.7 + 0.1 * f64::from(self.actions.min(8))).min(1.4)
        } else {
            1.0
        };
        self.speed * wound
    }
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

/// What the party met, found and did in all sleeps, for the book.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Tally {
    /// Foes laid to rest, by kind.
    pub foes: [u64; FOE_KINDS as usize],
    pub nightmares: [u64; STRATA as usize],
    /// Arts that a Surge broke, by Nightmare.
    pub broken: [u64; STRATA as usize],
    /// Keepsakes found, by kind and rarity.
    pub keepsakes: [[u64; RARITIES as usize]; KEEPSAKE_KINDS as usize],
    /// Nightmares laid to rest with each burden.
    #[serde(default)]
    pub burdens: [u64; BURDENS],
    /// How each meeting ended: with one answer, with the other, or with none.
    #[serde(default)]
    pub meetings: [[u64; 3]; MEETINGS],
}

/// For saves from before there were meetings.
fn first_meeting() -> f64 {
    FIRST_MEETING_SECS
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

/// Reverie for the next bond of a hero who has this many.
fn bond_price(bond: u32) -> f64 {
    (30.0 * 1.35f64.powf(f64::from(bond))).round()
}

/// Lucidity for all of this many ranks of one lesson: the n-th costs 3n.
fn ranks_price(ranks: u32) -> u64 {
    3 * u64::from(ranks) * (u64::from(ranks) + 1) / 2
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

    fn lucid(&self) -> f64 {
        1.0 + LUCIDITY_BONUS * self.lucidity as f64
    }

    fn growth(&self, hero: usize) -> f64 {
        let h = &self.heroes[hero];
        (1.0 + 0.12 * f64::from(h.level - 1)) * 1.10f64.powf(f64::from(h.bond)) * self.lucid()
    }

    pub fn max_hp(&self, hero: usize) -> f64 {
        BASES[hero].hp * self.growth(hero)
    }

    pub fn attack(&self, hero: usize) -> f64 {
        BASES[hero].atk * self.growth(hero)
    }

    pub fn xp_to_next(&self, hero: usize) -> f64 {
        40.0 * 1.20f64.powf(f64::from(self.heroes[hero].level - 1))
    }

    pub fn bond_cost(&self, hero: usize) -> f64 {
        bond_price(self.heroes[hero].bond)
    }

    /// Spends reverie on a hero; false when there is not enough.
    pub fn deepen_bond(&mut self, hero: usize) -> bool {
        let cost = self.bond_cost(hero);
        if self.reverie < cost {
            return false;
        }
        let share = self.heroes[hero].hp / self.max_hp(hero);
        self.reverie -= cost;
        self.heroes[hero].bond += 1;
        self.heroes[hero].hp = share * self.max_hp(hero);
        true
    }

    /// Spends what there is on the bonds, always the cheapest first.
    fn tend_bonds(&mut self) {
        while let Some(cheapest) = (0..HEROES).min_by_key(|&h| self.heroes[h].bond)
            && self.deepen_bond(cheapest)
        {}
    }

    fn lucidity_spent(&self) -> u64 {
        let arts = self.second_learned.iter().filter(|&&learned| learned).count() as u64;
        self.lessons.iter().map(|&ranks| ranks_price(ranks)).sum::<u64>() + arts * SECOND_ART_PRICE
    }

    /// Lucidity that can still pay for lessons. Spending it takes nothing from its bonus.
    pub fn lucidity_left(&self) -> u64 {
        self.lucidity - self.lucidity_spent()
    }

    /// What the next rank costs; None when there is no more to learn.
    pub fn lesson_price(&self, lesson: usize) -> Option<u64> {
        let ranks = self.lessons[lesson];
        (ranks < LESSON_RANKS).then(|| ranks_price(ranks + 1) - ranks_price(ranks))
    }

    /// Whether this much Lucidity pays for a rank of some lesson, or for a second art.
    pub fn could_learn_with(&self, lucidity: u64) -> bool {
        let arts = self.second_learned.contains(&false).then_some(SECOND_ART_PRICE);
        (0..LESSONS).filter_map(|l| self.lesson_price(l)).chain(arts).any(|price| price <= lucidity)
    }

    pub fn can_learn(&self, lesson: usize) -> bool {
        self.lesson_price(lesson).is_some_and(|price| price <= self.lucidity_left())
    }

    pub fn learn(&mut self, lesson: usize) -> bool {
        let can = self.can_learn(lesson);
        self.lessons[lesson] += u32::from(can);
        can
    }

    /// Whether the foe of this fight carries a burden.
    fn is_burdened(&self, foe: &Foe, burden: usize) -> bool {
        foe.boss && burdens(self.depth).any(|b| b == burden)
    }

    /// A Nightmare whose next action is its art. Both what is drawn and what the
    /// Surge can break follow from this.
    pub fn gathers(&self, foe: &Foe) -> bool {
        let every = if self.is_burdened(foe, RESTLESS) { NIGHTMARE_ART - 1 } else { NIGHTMARE_ART };
        foe.boss && foe.hp > 0.0 && foe.actions % every == every - 1
    }

    /// Whether a hero's second art can be learned, or is there to be switched.
    pub fn can_choose_art(&self, hero: usize) -> bool {
        self.second_learned[hero] || self.lucidity_left() >= SECOND_ART_PRICE
    }

    /// Changes which art a hero uses. The second one has to be learned for that.
    pub fn choose_art(&mut self, hero: usize) -> bool {
        let can = self.can_choose_art(hero);
        self.second_learned[hero] |= can;
        self.second_used[hero] ^= can;
        can
    }

    /// What this many ranks of a lesson do, in percent, or in depths for the party's.
    pub fn lesson_effect(lesson: usize, ranks: u32) -> u32 {
        LESSON_STEP[lesson] * ranks
    }

    /// What a lesson does now, as a share.
    fn lesson(&self, lesson: usize) -> f64 {
        f64::from(Self::lesson_effect(lesson, self.lessons[lesson])) / 100.0
    }

    /// Lucidity an awakening would grant now; zero means it is not possible yet.
    pub fn awaken_gain(&self) -> u64 {
        if self.cleared < AWAKEN_DEPTH {
            return 0;
        }
        let vowed: u32 = (0..VOWS).filter(|&v| self.vows[v]).map(|v| VOW_GAIN[v]).sum();
        ((f64::from(self.cleared) / 10.0).powf(1.6) * f64::from(100 + vowed) / 100.0) as u64
    }

    /// The first awakening is the player's own, who then knows what it takes.
    pub fn can_choose_awakening(&self) -> bool {
        self.awakenings > 0
    }

    /// Changes whether the dreamer awakens by itself. What was too long before does not count,
    /// or the sleep could end as the player makes the choice.
    pub fn choose_awakening(&mut self) -> bool {
        self.awakens ^= self.can_choose_awakening();
        self.stuck = 0.0;
        self.can_choose_awakening()
    }

    /// Whether the dreamer is about to awaken without the player.
    fn gives_up(&self) -> bool {
        self.awakens && self.stuck >= STUCK_SECS && self.awaken_gain() > 0
    }

    /// Starts a new sleep, trading this one's progress for lucidity.
    pub fn awaken(&mut self) -> bool {
        let gain = self.awaken_gain();
        if gain == 0 {
            return false;
        }
        let old = std::mem::replace(self, Self::new(self.rng));
        self.best_depth = old.best_depth;
        self.lucidity = old.lucidity.saturating_add(gain);
        self.awakenings = old.awakenings.saturating_add(1);
        self.memories = old.memories;
        self.victories = old.victories;
        self.falls = old.falls;
        self.worn = old.worn;
        self.found = old.found;
        self.ended = old.ended;
        self.slept = old.slept;
        self.tends_bonds = old.tends_bonds;
        self.awakens = old.awakens;
        // Time that is still to be played out goes on in the new sleep.
        self.carry = old.carry;
        self.lessons = old.lessons;
        self.second_learned = old.second_learned;
        self.second_used = old.second_used;
        // Whoever waits goes on waiting, but nobody with a Surge for a sleep in silence.
        let silent = old.next_vows[SILENCE];
        self.meeting = old.meeting.filter(|m| !(silent && Self::gifts(m.kind).contains(&Gift::Surge)));
        self.until_meeting = old.until_meeting;
        // A dare that was taken is still to come; one that was being fought is over.
        if old.dare == Dare::Ahead {
            self.dare = Dare::Ahead;
        }
        self.tally = old.tally;
        self.goals_told = old.goals_told;
        // They stay chosen for the sleep after that.
        (self.vows, self.next_vows) = (old.next_vows, old.next_vows);
        self.vow_depths = old.vow_depths;
        self.depth = (1 + Self::lesson_effect(PARTY, self.lessons[PARTY])).min(self.best_depth);
        self.restore(1.0);
        true
    }

    /// Starts the count of a save from before there was one with what that save shows: each of
    /// the first memories was won from a Nightmare, and what the party carries was found.
    pub fn count_what_shows(&mut self) {
        if self.tally != Tally::default() {
            return;
        }
        for (stratum, count) in self.tally.nightmares.iter_mut().enumerate() {
            *count = u64::from(self.memories as usize > stratum);
        }
        for keepsake in self.worn.iter().flatten().chain(&self.bag) {
            self.tally.keepsakes[keepsake.kind as usize][keepsake.rarity as usize] += 1;
        }
    }

    /// How often this Nightmare was laid to rest. The first versions that counted did not
    /// start with what the save showed, so it can be more than the count.
    pub fn nightmares_rested(&self, stratum: usize) -> u64 {
        self.tally.nightmares[stratum].max(u64::from(self.memories as usize > stratum))
    }

    /// How many such keepsakes the party has found; at least those that it carries, for the
    /// same reason.
    pub fn keepsakes_found(&self, kind: u32, rarity: u32) -> u64 {
        let carried = self.worn.iter().flatten().chain(&self.bag);
        let carried = carried.filter(|k| (k.kind, k.rarity) == (kind, rarity)).count();
        self.tally.keepsakes[kind as usize][rarity as usize].max(carried as u64)
    }

    /// How far a goal is, and how far it goes.
    pub fn goal(&self, goal: usize) -> (u64, u64) {
        let many = |counts: &[u64], enough: u64| counts.iter().filter(|&&n| n >= enough).count() as u64;
        let kinds = (0..KEEPSAKE_KINDS).flat_map(|k| (0..RARITIES).map(move |r| (k, r)));
        let (done, all) = match goal {
            0 => (u64::from(self.best_depth - 1), 50),
            1 => (u64::from(self.best_depth - 1), 75),
            2 => (u64::from(self.best_depth - 1), 120),
            3 => (u64::from(self.awakenings), 5),
            4 => (u64::from(self.awakenings), 20),
            5 => (u64::from(self.memories), u64::from(MEMORIES)),
            6 => (u64::from(self.ended), 1),
            7 => (many(&self.tally.broken, 1), u64::from(STRATA)),
            8 => (many(&self.tally.foes, 100), u64::from(FOE_KINDS)),
            9 => ((0..STRATA as usize).map(|stratum| self.nightmares_rested(stratum)).sum(), 50),
            10 => {
                let known = kinds.filter(|&(kind, rarity)| self.keepsakes_found(kind, rarity) > 0).count();
                (known as u64, u64::from(KEEPSAKE_KINDS * RARITIES))
            }
            11 => {
                (self.lessons.iter().map(|&r| u64::from(r)).sum(), LESSONS as u64 * u64::from(LESSON_RANKS))
            }
            12 => (u64::from(self.best_depth - 1), 160),
            13 => (u64::from(self.best_depth - 1), 200),
            14 => (u64::from(self.best_depth - 1), 220),
            15 => (u64::from(self.awakenings), 1000),
            16 => ((0..STRATA as usize).map(|stratum| self.nightmares_rested(stratum)).sum(), 10_000),
            _ => (many(&self.tally.burdens, 1), BURDENS as u64),
        };
        (done.min(all), all)
    }

    /// The goals reached that the player has not heard about.
    pub fn new_goals(&self) -> Vec<usize> {
        let new = |&goal: &usize| {
            let (done, all) = self.goal(goal);
            done == all && self.goals_told >> goal & 1 == 0
        };
        (0..GOALS).filter(new).collect()
    }

    /// Every memory is back, so the dreamer can wake for good.
    pub fn can_wake(&self) -> bool {
        self.memories >= MEMORIES
    }

    /// Ends the story. It takes nothing from the dream, which goes on where it was.
    pub fn wake(&mut self) -> bool {
        self.ended |= self.can_wake();
        self.can_wake()
    }

    /// Takes a vow for the next sleep, or gives it up. The story comes first: before its
    /// end there are none.
    pub fn choose_vow(&mut self, vow: usize) -> bool {
        self.next_vows[vow] ^= self.ended;
        self.ended
    }

    /// How much more Lucidity a vow brings, in percent.
    pub fn vow_gain(vow: usize) -> u32 {
        VOW_GAIN[vow]
    }

    /// What the keepsake of this kind adds for a hero, as a share; zero without one.
    fn gift(&self, hero: usize, kind: u32) -> f64 {
        self.worn[hero]
            .filter(|k| k.kind == kind && !self.vows[SOLITUDE])
            .map_or(0.0, |k| k.percent() / 100.0)
    }

    /// Puts a keepsake from the bag on a hero; what the hero wore goes into the bag.
    pub fn wear(&mut self, hero: usize, keepsake: Keepsake) -> bool {
        let Some(at) = self.bag.iter().position(|&k| k == keepsake) else { return false };
        self.bag.remove(at);
        if let Some(old) = self.worn[hero].replace(keepsake) {
            self.put_in_bag(old);
        }
        true
    }

    /// Puts what a hero wears into the bag; false when there is nothing or no room.
    pub fn take_off(&mut self, hero: usize) -> bool {
        if self.bag.len() >= BAG {
            return false;
        }
        let Some(old) = self.worn[hero].take() else { return false };
        self.put_in_bag(old);
        true
    }

    /// Turns a keepsake in the bag into reverie.
    pub fn let_go(&mut self, keepsake: Keepsake) -> bool {
        let Some(at) = self.bag.iter().position(|&k| k == keepsake) else { return false };
        self.bag.remove(at);
        self.reverie += keepsake.worth();
        true
    }

    /// Keeps the bag in order. When it is too full, the weakest is let go.
    fn put_in_bag(&mut self, keepsake: Keepsake) {
        let at = self.bag.partition_point(|k| k.strength() >= keepsake.strength());
        self.bag.insert(at, keepsake);
        if self.bag.len() > BAG
            && let Some(weakest) = self.bag.pop()
        {
            self.reverie += weakest.worth();
        }
    }

    /// A Nightmare always leaves a keepsake, and oftener a rare one.
    fn find_keepsake(&mut self, boss: bool, events: &mut Vec<Event>) {
        if !boss && self.roll(100) >= FIND_CHANCE {
            return;
        }
        let (rare, rarer) = if boss { (40, 10) } else { (20, 3) };
        self.leave_keepsake(rare, rarer, events);
    }

    fn leave_keepsake(&mut self, rare: u32, rarer: u32, events: &mut Vec<Event>) {
        let luck = self.roll(100);
        let rarity = u32::from(luck < rare) + u32::from(luck < rarer);
        let keepsake = Keepsake { kind: self.roll(KEEPSAKE_KINDS), rarity, depth: self.depth };
        self.found += 1;
        self.tally.keepsakes[keepsake.kind as usize][keepsake.rarity as usize] += 1;
        events.push(Event::KeepsakeFound(keepsake));
        self.put_in_bag(keepsake);
    }

    pub fn surge_ready(&self) -> bool {
        self.surge >= 1.0 && self.phase == Phase::Fighting
    }

    /// The one attack the player triggers by hand: everyone strikes every foe.
    pub fn unleash_surge(&mut self, events: &mut Vec<Event>) -> bool {
        if !self.surge_ready() {
            return false;
        }
        self.surge = 0.0;
        events.push(Event::Surge);
        let power: f64 = (0..HEROES).filter(|&h| self.heroes[h].hp > 0.0).map(|h| self.attack(h)).sum();
        for foe in 0..self.foes.len() {
            if self.gathers(&self.foes[foe]) {
                // The art is lost, and the Nightmare begins again.
                self.foes[foe].actions += 1;
                self.tally.broken[self.stratum() as usize] += 1;
            }
            self.wound_foe(foe, power * 2.0, true, events);
        }
        self.settle(events);
        true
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

    /// Lets somebody come between two fights, and go by when there is no answer.
    fn meet(&mut self, events: &mut Vec<Event>) {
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
    fn worth_of_fights(&self, fights: f64) -> f64 {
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

    fn encounter(&mut self, events: &mut Vec<Event>) {
        let depth = f64::from(self.depth - 1);
        let hp = 45.0 * 1.135f64.powf(depth);
        let atk = 9.0 * 1.12f64.powf(depth) * if self.vows[DREAD] { 1.25 } else { 1.0 };
        let haste = if self.vows[HASTE] { 1.2 } else { 1.0 };
        let boss = Self::is_boss_depth(self.depth);
        let dared = self.dare == Dare::Ahead && !boss;
        if dared {
            self.dare = Dare::Fought;
        }
        let (hp, atk) = if dared { (hp * DARE.0, atk * DARE.1) } else { (hp, atk) };
        let count = if boss { 1 } else { 1 + self.roll((1 + self.depth / 3).min(MAX_FOES as u32)) };
        self.foes = (0..count)
            .map(|_| {
                let (hp, atk) = if boss {
                    (hp * 6.0, atk * 1.8)
                } else {
                    // A crowd is stronger than one foe, but not count times stronger.
                    let share = f64::from(count).powf(-0.6);
                    (hp * 1.5 * share, atk * share)
                };
                let kind = if boss { FOE_KINDS } else { self.roll(FOE_KINDS) };
                let base = FOES.get(kind as usize);
                let (hp, atk) = base.map_or((hp, atk), |b| (hp * b.hp, atk * b.atk));
                Foe {
                    kind,
                    boss,
                    hp,
                    max_hp: hp,
                    atk,
                    speed: (0.35 + 0.02 * f64::from(self.roll(10))) * base.map_or(1.0, |b| b.speed) * haste,
                    gauge: 0.0,
                    actions: 0,
                }
            })
            .collect();
        self.phase = Phase::Fighting;
        self.fought = 0.0;
        events.push(Event::Encounter);
    }

    fn fight(&mut self, events: &mut Vec<Event>) {
        self.fought += TICK;
        for h in 0..HEROES {
            if self.heroes[h].hp <= 0.0 {
                continue;
            }
            self.heroes[h].gauge += self.hero_pace(h) * TICK;
            if self.heroes[h].gauge >= 1.0 {
                self.heroes[h].gauge -= 1.0;
                self.hero_acts(h, events);
                if self.settle(events) {
                    return;
                }
            }
        }
        for f in 0..self.foes.len() {
            if self.foes[f].hp <= 0.0 {
                continue;
            }
            self.foes[f].gauge += self.foes[f].pace() * TICK;
            if self.foes[f].gauge >= 1.0 {
                self.foes[f].gauge -= 1.0;
                self.foe_acts(f, events);
                if self.settle(events) {
                    return;
                }
            }
        }
    }

    fn hero_pace(&self, hero: usize) -> f64 {
        BASES[hero].speed * (1.0 + self.gift(hero, WATCH))
    }

    /// Seconds until this one acts, and between two of its actions; nothing outside a
    /// fight and for the fallen.
    pub fn turn(&self, unit: Unit) -> Option<(f64, f64)> {
        let (hp, gauge, pace) = match unit {
            Unit::Hero(h) => (self.heroes[h].hp, self.heroes[h].gauge, self.hero_pace(h)),
            Unit::Foe(f) => self.foes.get(f).map(|f| (f.hp, f.gauge, f.pace()))?,
        };
        (self.phase == Phase::Fighting && hp > 0.0).then(|| ((1.0 - gauge) / pace, 1.0 / pace))
    }

    /// What the next action of this one will be, as far as it can be told.
    pub fn next_deed(&self, unit: Unit) -> Deed {
        let art = match unit {
            Unit::Hero(h) => (self.heroes[h].actions + 1).is_multiple_of(BASES[h].art_every),
            Unit::Foe(f) => self.foes.get(f).is_some_and(|foe| self.gathers(foe)),
        };
        match unit {
            Unit::Hero(h) if art && self.second_used[h] => Deed::SecondArt,
            _ if art => Deed::Art,
            _ => Deed::Blow,
        }
    }

    fn hero_acts(&mut self, hero: usize, events: &mut Vec<Event>) {
        self.heroes[hero].actions += 1;
        if !self.vows[SILENCE] {
            self.surge = (self.surge + 0.02 * (1.0 + self.gift(hero, LANTERN))).min(1.0);
        }
        let art = self.heroes[hero].actions.is_multiple_of(BASES[hero].art_every);
        let power = self.attack(hero) * if art { 1.0 + self.gift(hero, MUSIC_BOX) } else { 1.0 };
        let act = |deed, target| Event::Act { unit: Unit::Hero(hero), deed, target };
        let warmth = self.gift(hero, LETTER);
        if warmth > 0.0 {
            self.heal(hero, self.max_hp(hero) * warmth, events);
        }

        if art && self.second_used[hero] {
            self.second_art(hero, power, events);
            return;
        }
        if hero == MERCY {
            if art {
                events.push(act(Deed::Art, None));
                for h in 0..HEROES {
                    if self.heroes[h].hp <= 0.0 {
                        self.raise(h, events);
                    } else {
                        self.heal(h, power * 2.0, events);
                    }
                }
                return;
            }
            if let Some(h) = self.most_wounded(0.7) {
                events.push(act(Deed::Heal, Some(Unit::Hero(h))));
                self.heal(h, power * 3.5, events);
                return;
            }
        }
        if hero == REASON && art {
            events.push(act(Deed::Art, None));
            let struck = self.foes.iter().filter(|f| f.hp > 0.0).count() as f64;
            let power = power * (1.2 + 1.2 * self.lesson(REASON) * struck);
            for f in 0..self.foes.len() {
                self.hurt_foe(f, power, false, events);
            }
            return;
        }
        let Some(target) = self.weakest_foe() else { return };
        events.push(act(if art { Deed::Art } else { Deed::Blow }, Some(Unit::Foe(target))));
        let (scale, crit) = match (hero, art) {
            (VALOR, true) => (2.0, false),
            (WHIMSY, true) => (3.0, true),
            (WHIMSY, false)
                if self.roll(100) < TRUE_STRIKES + Self::lesson_effect(WHIMSY, self.lessons[WHIMSY]) =>
            {
                (2.0, true)
            }
            _ => (1.0, false),
        };
        self.hurt_foe(target, power * scale, crit, events);
    }

    /// The art that a hero learned later. Each is for another kind of fight than the first.
    fn second_art(&mut self, hero: usize, power: f64, events: &mut Vec<Event>) {
        let one = |target| Event::Act { unit: Unit::Hero(hero), deed: Deed::SecondArt, target };
        match hero {
            // Stand: a lighter blow, and Valor gathers himself.
            VALOR => {
                let Some(target) = self.weakest_foe() else { return };
                events.push(one(Some(Unit::Foe(target))));
                self.heal(hero, self.max_hp(hero) * STAND_HEAL, events);
                self.hurt_foe(target, power * 0.5, false, events);
            }
            // Lance: the whole storm on the strongest foe.
            REASON => {
                let Some(target) = self.strongest_foe() else { return };
                events.push(one(Some(Unit::Foe(target))));
                self.hurt_foe(target, power * 2.5 * (1.0 + self.lesson(REASON)), false, events);
            }
            // Ember: it burns every foe, and its warmth goes to the most wounded. With the lesson
            // it raises one of the fallen, not all.
            MERCY => {
                events.push(one(None));
                let before: f64 = self.foes.iter().map(|f| f.hp).sum();
                for f in 0..self.foes.len() {
                    self.hurt_foe(f, power * 2.6, false, events);
                }
                if let Some(fallen) = (0..HEROES).find(|&h| self.heroes[h].hp <= 0.0) {
                    self.raise(fallen, events);
                }
                let burned = before - self.foes.iter().map(|f| f.hp).sum::<f64>();
                if let Some(h) = self.most_wounded(1.0) {
                    self.heal(h, burned, events);
                }
            }
            // Prank: a scratch for every foe, and the more there are, the more time they lose.
            _ => {
                events.push(one(None));
                let crowd = self.foes.iter().filter(|f| f.hp > 0.0).count() as f64;
                for f in 0..self.foes.len() {
                    self.hurt_foe(f, power * 0.5, false, events);
                    self.foes[f].gauge = (self.foes[f].gauge - PRANK_DELAY * crowd).max(0.0);
                }
            }
        }
    }

    fn foe_acts(&mut self, foe: usize, events: &mut Vec<Event>) {
        let carries = |burden| self.is_burdened(&self.foes[foe], burden);
        let (heavy, hungry, vengeful) = (carries(HEAVY), carries(HUNGRY), carries(VENGEFUL));
        let lost = 1.0 - self.foes[foe].hp / self.foes[foe].max_hp;
        let atk = self.foes[foe].atk * if vengeful { 1.0 + VENGEANCE * lost } else { 1.0 };
        let atk = atk * self.impatience();
        let before = self.heroes.each_ref().map(|h| h.hp);
        self.foe_strikes(foe, atk, events);

        let taken: [f64; HEROES] = std::array::from_fn(|h| before[h] - self.heroes[h].hp);
        if heavy {
            for (hero, _) in self.heroes.iter_mut().zip(taken).filter(|(_, taken)| *taken > 0.0) {
                hero.gauge = (hero.gauge - WEIGHT).max(0.0);
            }
        }
        if hungry {
            let whole: f64 = (0..HEROES).map(|h| self.max_hp(h)).sum();
            self.mend_foe(foe, HUNGER * taken.iter().sum::<f64>() / whole, events);
        }
    }

    /// How much harder the foes strike in a fight that will not end.
    fn impatience(&self) -> f64 {
        // A save may claim any time.
        ((self.fought - PATIENCE_SECS) / DOUBLES_SECS).clamp(0.0, 50.0).exp2()
    }

    fn foe_strikes(&mut self, foe: usize, atk: f64, events: &mut Vec<Event>) {
        let art = self.gathers(&self.foes[foe]);
        self.foes[foe].actions += 1;
        let habit = self.foes[foe].habit();
        let act = |deed, target| Event::Act { unit: Unit::Foe(foe), deed, target };
        if art {
            let struck = if self.stratum() == 2 { self.healthiest() } else { None };
            events.push(act(Deed::Art, struck.map(Unit::Hero)));
            self.nightmare_art(foe, atk, events);
        } else if habit == Some(Habit::Mends)
            && self.foes[foe].actions.is_multiple_of(3)
            && let Some(wounded) = self.most_wounded_foe()
        {
            events.push(act(Deed::Heal, Some(Unit::Foe(wounded))));
            self.mend_foe(wounded, 0.12, events);
        } else if let Some(h) = self.draw_target() {
            events.push(act(Deed::Blow, Some(Unit::Hero(h))));
            self.hurt_hero(h, atk, events);
            if habit == Some(Habit::Slows) {
                self.heroes[h].gauge = (self.heroes[h].gauge - 0.25).max(0.0);
            }
        }
    }

    fn healthiest(&self) -> Option<usize> {
        (0..HEROES).max_by(|&a, &b| self.heroes[a].hp.total_cmp(&self.heroes[b].hp))
    }

    /// Each stratum's Nightmare has an art of its own.
    fn nightmare_art(&mut self, foe: usize, atk: f64, events: &mut Vec<Event>) {
        let everyone = match self.stratum() {
            // The Undertow: a wave over everyone.
            0 => 0.8,
            // The Librarian: everyone has to begin the turn again.
            1 => {
                for hero in &mut self.heroes {
                    hero.gauge = 0.0;
                }
                0.6
            }
            // The Pendulum: one blow, on whoever has the most health.
            2 => {
                if let Some(h) = self.healthiest() {
                    self.hurt_hero(h, atk * 2.6, events);
                }
                return;
            }
            // The Paper Tide: it patches itself with what it cuts.
            3 => {
                self.mend_foe(foe, 0.03, events);
                0.7
            }
            // The Quiet One: half of the Surge is gone.
            _ => {
                self.surge = (self.surge - 0.5).max(0.0);
                0.75
            }
        };
        for h in 0..HEROES {
            self.hurt_hero(h, atk * everyone, events);
        }
    }

    /// Ends the fight if one side is down.
    fn settle(&mut self, events: &mut Vec<Event>) -> bool {
        if self.heroes.iter().all(|h| h.hp <= 0.0) {
            self.falls += 1;
            if self.dare == Dare::Fought {
                self.dare = Dare::None;
            }
            self.phase = Phase::Fallen(FALL_SECS);
            events.push(Event::PartyFell);
            return true;
        }
        if self.foes.iter().any(|f| f.hp > 0.0) {
            return false;
        }
        events.push(Event::Victory);
        self.victories += 1;
        let stratum = self.stratum() as usize;
        for foe in &self.foes {
            let count = self.tally.foes.get_mut(foe.kind as usize);
            *count.unwrap_or(&mut self.tally.nightmares[stratum]) += 1;
        }
        for burden in burdens(self.depth) {
            self.tally.burdens[burden] += 1;
        }
        let depth = f64::from(self.depth - 1);
        let boss = Self::is_boss_depth(self.depth);
        let bonus = if boss { 5.0 } else { 1.0 };
        let luck: f64 = 1.0 + (0..HEROES).map(|h| self.gift(h, COIN)).sum::<f64>();
        self.reverie += (6.0 * 1.11f64.powf(depth) * bonus * self.lucid() * luck).round();
        if self.dare == Dare::Fought {
            self.dare = Dare::None;
            self.reverie += self.gift_worth(Gift::Dare);
        }
        self.gain_xp(7.0 * 1.10f64.powf(depth) * bonus * self.lucid());
        if self.depth > self.cleared {
            self.stuck = 0.0;
        }
        self.cleared = self.cleared.max(self.depth).min(DEEPEST - 1);
        for (deepest, _) in self.vow_depths.iter_mut().zip(self.vows).filter(|(_, held)| *held) {
            *deepest = self.cleared.max(*deepest);
        }
        self.find_keepsake(boss, events);
        if boss && self.memories < MEMORIES && self.depth / DEPTHS_PER_STRATUM > self.memories {
            events.push(Event::MemoryFound { index: self.memories });
            self.memories += 1;
        }
        self.depth = (self.depth + 1).min(DEEPEST);
        self.best_depth = self.best_depth.max(self.depth);
        if self.tends_bonds {
            self.tend_bonds();
        }
        self.restore(REST_HEAL);
        self.phase = Phase::Sinking(SINK_SECS);
        true
    }

    fn gain_xp(&mut self, xp: f64) {
        for h in 0..HEROES {
            self.heroes[h].xp += xp;
            while self.heroes[h].xp >= self.xp_to_next(h) {
                self.heroes[h].xp -= self.xp_to_next(h);
                self.heroes[h].level += 1;
            }
        }
    }

    /// Heals everyone, the fallen included, by a share of their full health.
    fn restore(&mut self, share: f64) {
        for h in 0..HEROES {
            let max = self.max_hp(h);
            self.heroes[h].hp = (self.heroes[h].hp.max(0.0) + max * share).min(max);
        }
    }

    fn heal(&mut self, hero: usize, amount: f64, events: &mut Vec<Event>) {
        let max = self.max_hp(hero);
        let hp = &mut self.heroes[hero].hp;
        if *hp <= 0.0 || *hp >= max {
            return;
        }
        let amount = amount.min(max - *hp);
        *hp += amount;
        events.push(Event::Healed { unit: Unit::Hero(hero), amount });
    }

    /// Brings a fallen hero back into the fight, for those who have learned it.
    fn raise(&mut self, hero: usize, events: &mut Vec<Event>) {
        let amount = self.max_hp(hero) * self.lesson(MERCY);
        if amount > 0.0 {
            self.heroes[hero].hp = amount;
            events.push(Event::Healed { unit: Unit::Hero(hero), amount });
        }
    }

    fn hurt_hero(&mut self, hero: usize, amount: f64, events: &mut Vec<Event>) {
        if self.heroes[hero].hp <= 0.0 {
            return;
        }
        let lesson = if hero == VALOR { self.lesson(VALOR) } else { 0.0 };
        let amount = amount * (1.0 - lesson) * self.jitter();
        self.heroes[hero].hp = (self.heroes[hero].hp - amount).max(0.0);
        events.push(Event::Hurt { unit: Unit::Hero(hero), amount, crit: false });
    }

    fn hurt_foe(&mut self, foe: usize, amount: f64, crit: bool, events: &mut Vec<Event>) {
        let armoured = self.is_burdened(&self.foes[foe], ARMOURED);
        self.wound_foe(foe, amount * if armoured { ARMOUR } else { 1.0 }, crit, events);
    }

    /// What goes through armour as well.
    fn wound_foe(&mut self, foe: usize, amount: f64, crit: bool, events: &mut Vec<Event>) {
        if self.foes[foe].hp <= 0.0 {
            return;
        }
        let mut amount = amount * self.jitter();
        let shell = self.foes[foe].habit() == Some(Habit::Shell);
        let glanced = shell && amount < self.foes[foe].max_hp * 0.1;
        if shell {
            amount *= if glanced { 0.7 } else { 1.2 };
        }
        self.foes[foe].hp = (self.foes[foe].hp - amount).max(0.0);
        events.push(Event::Hurt { unit: Unit::Foe(foe), amount, crit });
        if glanced {
            events.push(Event::Glanced { unit: Unit::Foe(foe) });
        }
    }

    fn most_wounded(&self, below: f64) -> Option<usize> {
        (0..HEROES)
            .filter(|&h| self.heroes[h].hp > 0.0)
            .map(|h| (h, self.heroes[h].hp / self.max_hp(h)))
            .filter(|&(_, share)| share < below)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(h, _)| h)
    }

    fn mend_foe(&mut self, foe: usize, share: f64, events: &mut Vec<Event>) {
        let foe_now = &mut self.foes[foe];
        let amount = (foe_now.max_hp * share).min(foe_now.max_hp - foe_now.hp);
        if amount > 0.0 {
            foe_now.hp += amount;
            events.push(Event::Healed { unit: Unit::Foe(foe), amount });
        }
    }

    /// The foe still standing that has lost the largest share of its health.
    fn most_wounded_foe(&self) -> Option<usize> {
        let share = |f: usize| self.foes[f].hp / self.foes[f].max_hp;
        (0..self.foes.len())
            .filter(|&f| self.foes[f].hp > 0.0 && share(f) < 1.0)
            .min_by(|&a, &b| share(a).total_cmp(&share(b)))
    }

    /// The foe the interface tells about: the first that still stands.
    pub fn foremost_foe(&self) -> Option<&Foe> {
        self.foes.iter().find(|f| f.hp > 0.0).filter(|_| self.phase == Phase::Fighting)
    }

    fn weakest_foe(&self) -> Option<usize> {
        (0..self.foes.len())
            .filter(|&f| self.foes[f].hp > 0.0)
            .min_by(|&a, &b| self.foes[a].hp.total_cmp(&self.foes[b].hp))
    }

    fn strongest_foe(&self) -> Option<usize> {
        (0..self.foes.len())
            .filter(|&f| self.foes[f].hp > 0.0)
            .max_by(|&a, &b| self.foes[a].hp.total_cmp(&self.foes[b].hp))
    }

    fn draw_target(&mut self) -> Option<usize> {
        let standing = |h: &usize| self.heroes[*h].hp > 0.0;
        let candidates: Vec<usize> = (0..HEROES).filter(standing).collect();
        let total: u32 = candidates.iter().map(|&h| BASES[h].threat).sum();
        if total == 0 {
            return None;
        }
        let mut pick = self.roll(total);
        for h in candidates {
            if pick < BASES[h].threat {
                return Some(h);
            }
            pick -= BASES[h].threat;
        }
        None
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Spends reverie the way a simple player would: always the cheapest bond.
    fn spend(game: &mut Game) {
        loop {
            let hero = (0..HEROES).min_by(|&a, &b| game.bond_cost(a).total_cmp(&game.bond_cost(b))).unwrap();
            if !game.deepen_bond(hero) {
                break;
            }
        }
        // And wears the strongest keepsakes, whatever they do.
        for hero in 0..HEROES {
            let Some(&best) = game.bag.first() else { return };
            if game.worn[hero].is_none_or(|k| k.strength() < best.strength()) {
                game.wear(hero, best);
            }
        }
    }

    fn play(game: &mut Game, minutes: u32) {
        for _ in 0..minutes {
            game.fast_forward(60.0);
            spend(game);
        }
    }

    #[test]
    fn time_away_equals_time_watched() {
        let mut away = Game::new(7);
        let mut watched = away.clone();
        away.fast_forward(3600.0);
        let mut events = Vec::new();
        // 1/64 s is exact in binary, so no rounding hides a difference.
        for _ in 0..3600 * 64 {
            watched.advance(1.0 / 64.0, &mut events);
        }
        assert_eq!(away.depth, watched.depth);
        assert!(away.found > 0);
        assert_eq!((&away.bag, away.found), (&watched.bag, watched.found));
        assert!(away.victories.abs_diff(watched.victories) <= 1);
        assert!(away.victories > 50);
    }

    #[test]
    fn journal_matches_what_changed() {
        let mut game = Game::new(3);
        game.tends_bonds = false;
        let journal = game.fast_forward(1800.0);
        assert_eq!(journal.from_depth, 1);
        assert_eq!(journal.to_depth, game.depth);
        assert_eq!((journal.reverie, journal.bonds), (game.reverie, 0));
        assert_eq!(journal.victories, game.victories);
        assert_eq!(journal.keepsakes, game.found);
        assert_eq!(journal.levels, game.total_levels() - HEROES as u32);
    }

    #[test]
    fn the_journal_counts_reverie_that_was_spent() {
        let mut game = Game::new(3);
        let journal = game.fast_forward(1800.0);
        assert_eq!(journal.bonds, game.heroes.iter().map(|h| h.bond).sum::<u32>());
        assert!(journal.bonds > 8);
        let spent: f64 = game.heroes.iter().flat_map(|h| 0..h.bond).map(bond_price).sum();
        assert_eq!(journal.reverie, game.reverie + spent);
        // Nothing is left that the cheapest bond could take.
        assert!((0..HEROES).all(|h| game.reverie < game.bond_cost(h)));
    }

    #[test]
    fn a_day_away_gets_as_far_as_a_day_of_spending() {
        for seed in [1, 99, 12345] {
            let mut start = Game::new(seed);
            play(&mut start, 120);
            let day = |tends: bool, by_hand: bool| {
                let mut game = start.clone();
                game.tends_bonds = tends;
                if by_hand {
                    play(&mut game, 24 * 60)
                } else {
                    game.fast_forward(24.0 * 3600.0);
                }
                game.cleared
            };
            let (own, hand, none) = (day(true, false), day(false, true), day(false, false));
            assert!(own > none && own + DEPTHS_PER_STRATUM >= hand, "seed {seed}: {own}, {hand}, {none}");
        }
    }

    #[test]
    fn time_away_is_capped_and_never_negative() {
        let mut game = Game::new(3);
        assert_eq!(game.clone().fast_forward(1e12).secs, MAX_AWAY_SECS);
        let before = game.clone();
        assert_eq!(game.fast_forward(-50.0).secs, 0.0);
        assert_eq!(game, before);
    }

    #[test]
    fn pacing_holds() {
        for seed in [1, 99, 12345] {
            let mut game = Game::new(seed);
            play(&mut game, 15);
            assert!(game.cleared >= 10, "seed {seed}: first boss stands after 15 min at {}", game.cleared);
            play(&mut game, 105);
            assert!(game.cleared >= AWAKEN_DEPTH, "seed {seed}: no awakening after 2 h at {}", game.cleared);
            play(&mut game, 22 * 60);
            assert!(game.cleared < 100, "seed {seed}: the story is over in a day");
        }
    }

    #[test]
    fn awakening_makes_the_next_sleep_faster() {
        let mut game = Game::new(5);
        play(&mut game, 180);
        let first = game.cleared;
        let memories = game.memories;
        let gain = game.awaken_gain();
        assert!(gain > 0);
        assert!(game.awaken());
        assert_eq!((game.depth, game.lucidity, game.memories), (1, gain, memories));
        assert_eq!(game.reverie, 0.0);
        play(&mut game, 180);
        assert!(game.cleared > first, "{} <= {first}", game.cleared);
    }

    fn keepsake(kind: u32, depth: u32) -> Keepsake {
        Keepsake { kind, rarity: 1, depth }
    }

    /// A game in a fight that lasts, so that what one action does can be compared.
    fn long_fight() -> Game {
        let mut game = Game::new(4);
        while game.phase != Phase::Fighting {
            game.advance(TICK, &mut Vec::new());
        }
        for foe in &mut game.foes {
            // The kind without a habit, so that only what is tested makes a difference.
            foe.kind = FOES.iter().position(|f| f.habit == Habit::Flits).unwrap() as u32;
            (foe.hp, foe.max_hp, foe.atk) = (1e9, 1e9, 0.0);
        }
        game
    }

    /// A fight with one lasting foe of a kind, after a few actions by everyone.
    fn fight_with(kind: u32, others: u32) -> (Game, Vec<Event>) {
        let mut game = long_fight();
        let foe =
            Foe { kind, hp: 5e8, atk: 0.01, speed: 0.5, gauge: 0.0, actions: 0, ..game.foes[0].clone() };
        game.foes = vec![foe; 1 + others as usize];
        let mut events = Vec::new();
        game.advance(30.0, &mut events);
        (game, events)
    }

    #[test]
    fn each_kind_of_foe_fights_in_its_own_way() {
        let kind = |habit: Habit| FOES.iter().position(|f| f.habit == habit).unwrap() as u32;
        let shell = |power: f64| {
            let mut game = long_fight();
            game.foes.truncate(1);
            game.foes[0].kind = kind(Habit::Shell);
            let mut events = Vec::new();
            game.hurt_foe(0, power, false, &mut events);
            (
                (game.foes[0].max_hp - game.foes[0].hp) / power,
                events.contains(&Event::Glanced { unit: Unit::Foe(0) }),
            )
        };
        // The dice add or take a tenth at most.
        let ((small, glanced), (heavy, through)) = (shell(1e7), shell(3e8));
        assert!(small < 0.78 && glanced, "{small}");
        assert!(heavy > 1.07 && !through, "{heavy}");

        let (plain, _) = fight_with(kind(Habit::Slows), 0);
        let (winding, _) = fight_with(kind(Habit::Winds), 0);
        assert!(winding.foes[0].actions > plain.foes[0].actions);
        let fresh = Foe { actions: 0, ..winding.foes[0].clone() };
        assert!(fresh.pace() < fresh.speed && winding.foes[0].pace() > fresh.speed);

        let mended = |kind: u32| {
            let healed = |e: &&Event| matches!(e, Event::Healed { unit: Unit::Foe(_), .. });
            fight_with(kind, 1).1.iter().filter(healed).count()
        };
        assert!(mended(kind(Habit::Mends)) > 0 && mended(kind(Habit::Flits)) == 0);

        let gauge = |kind: u32| {
            let mut game = long_fight();
            game.foes.truncate(1);
            game.foes[0].kind = kind;
            for hero in &mut game.heroes {
                hero.gauge = 0.9;
            }
            game.foe_acts(0, &mut Vec::new());
            game.heroes.iter().map(|h| h.gauge).sum::<f64>()
        };
        assert!((gauge(kind(Habit::Slows)) - 3.35).abs() < 1e-9);
        assert!((gauge(kind(Habit::Winds)) - 3.6).abs() < 1e-9);

        let hardest = FOES.iter().map(|f| f.speed).fold(0.0, f64::max);
        assert_eq!(FOES[kind(Habit::Flits) as usize].speed, hardest);
        assert!(FOES.iter().all(|f| f.hp >= FOES[kind(Habit::Flits) as usize].hp));
    }

    /// A fight with the Nightmare of a stratum, whose next action is its art.
    fn before_the_art(stratum: u32) -> Game {
        let mut game = long_fight();
        game.depth = (stratum + 1) * DEPTHS_PER_STRATUM;
        game.best_depth = game.depth;
        let foe = game.foes[0].clone();
        game.foes = vec![Foe { kind: FOE_KINDS, boss: true, hp: 5e8, atk: 10.0, actions: 2, ..foe }];
        for hero in &mut game.heroes {
            hero.gauge = 0.5;
        }
        game.surge = 1.0;
        game
    }

    #[test]
    fn each_nightmare_has_its_own_art() {
        let struck = |events: &[Event]| {
            events.iter().filter(|e| matches!(e, Event::Hurt { unit: Unit::Hero(_), .. })).count()
        };
        for stratum in 0..STRATA {
            let mut game = before_the_art(stratum);
            assert_eq!(game.stratum(), stratum);
            assert!(game.gathers(&game.foes[0]));
            let before = game.clone();
            let mut events = Vec::new();
            game.foe_acts(0, &mut events);
            let target = (stratum == 2).then_some(Unit::Hero(VALOR));
            assert!(events.contains(&Event::Act { unit: Unit::Foe(0), deed: Deed::Art, target }));
            assert!(!game.gathers(&game.foes[0]), "it has to gather again");
            assert_eq!(struck(&events), if stratum == 2 { 1 } else { HEROES }, "stratum {stratum}");
            assert_eq!(game.heroes.iter().all(|h| h.gauge == 0.0), stratum == 1, "stratum {stratum}");
            assert_eq!(game.foes[0].hp > before.foes[0].hp, stratum == 3, "stratum {stratum}");
            assert_eq!(game.surge < 1.0, stratum == 4, "stratum {stratum}");
            if stratum == 2 {
                // Valor has the most health.
                assert!(game.heroes[VALOR].hp < before.heroes[VALOR].hp - 2.0 * 10.0);
            }
        }
    }

    /// A game in which this one waits.
    fn meeting(kind: usize) -> Game {
        let mut game = long_fight();
        game.depth = 10 * ENCOUNTERED[kind].stratum.unwrap_or(0) + 5;
        game.best_depth = game.depth;
        game.meeting = Some(Meeting { kind: kind as u32, left: MEETING_SECS });
        game
    }

    #[test]
    fn somebody_waits_now_and_then_and_goes_by() {
        let mut game = Game::new(3);
        let mut events = Vec::new();
        game.tends_bonds = false;
        let (mut met, mut last, mut gap, mut paid) = (0, None, f64::INFINITY, 0.0);
        for tick in 0..(8 * 3600 * 10) {
            let before = game.meeting;
            let (victories, reverie) = (game.victories, game.reverie);
            // They go by before anybody acts, and so before the depth can change.
            let worth = game.worth_of_fights(WENT_BY);
            events.clear();
            game.tick(&mut events);
            let now = f64::from(tick) * TICK;
            match (before, game.meeting) {
                (None, Some(new)) => {
                    let place = ENCOUNTERED[new.kind as usize].stratum;
                    assert!(place.is_none_or(|stratum| stratum == game.stratum()));
                    assert!(matches!(game.phase, Phase::Sinking(_)) || game.phase == Phase::Fighting);
                    gap = last.map_or(gap, |last: f64| gap.min(now - last));
                    last = Some(now);
                    met += 1;
                }
                (Some(old), None) => {
                    assert!(old.left <= TICK + 1e-9, "it had {} s left", old.left);
                    // Nothing else pays on such a tick, if nothing was won on it.
                    if game.victories == victories {
                        assert!((game.reverie - reverie - worth).abs() < 1e-6 && worth > 0.0);
                        paid += worth;
                    }
                    assert!(events.contains(&Event::Met { kind: old.kind, gift: None, reverie: worth }));
                }
                _ => {}
            }
            assert!(game.is_sound());
        }
        assert!(paid > 10.0, "they left a little, {paid} in all");
        // One in about ten minutes.
        assert!((35..=50).contains(&met) && gap >= MEETING_EVERY, "{met} in eight hours, {gap} s apart");
        assert_eq!(game.tally.meetings.iter().map(|m| m[0] + m[1]).sum::<u64>(), 0);
        let went_by: u64 = game.tally.meetings.iter().map(|m| m[2]).sum();
        assert_eq!(went_by + u64::from(game.meeting.is_some()), met);
    }

    #[test]
    fn each_answer_brings_what_it_says() {
        for kind in 0..MEETINGS {
            let gifts = Game::gifts(kind as u32);
            assert_ne!(gifts[0], gifts[1], "{kind} has nothing to decide");
            for (answer, gift) in gifts.into_iter().enumerate() {
                let mut game = meeting(kind);
                for hero in &mut game.heroes {
                    hero.hp = 1.0;
                }
                let before = game.clone();
                let worth = game.gift_worth(gift);
                let mut events = Vec::new();
                assert!(game.answer(answer, &mut events) && !game.answer(answer, &mut events));
                assert!(events.contains(&Event::Met { kind: kind as u32, gift: Some(gift), reverie: worth }));
                assert_eq!(game.tally.meetings[kind][answer], 1);
                assert!(game.until_meeting >= MEETING_EVERY && game.is_sound());
                let got = [
                    game.reverie == before.reverie + worth && worth > 0.0,
                    game.surge == 1.0,
                    (0..HEROES).all(|h| game.heroes[h].hp >= game.max_hp(h) * 0.5),
                    game.found == before.found + 1 && game.bag.len() == before.bag.len() + 1,
                    game.dare == Dare::Ahead,
                ];
                let wanted = [Gift::Reverie, Gift::Surge, Gift::Health, Gift::Keepsake, Gift::Dare];
                assert_eq!(got, wanted.map(|w| w == gift), "{kind}: {gift:?}");
            }
        }
        assert!(!Game::new(1).answer(0, &mut Vec::new()), "nobody waits");
    }

    #[test]
    fn a_dare_is_one_harder_fight_that_pays() {
        let start = |dare, depth| {
            let mut game = Game::new(6);
            (game.depth, game.best_depth, game.dare) = (depth, depth, dare);
            game.tends_bonds = false;
            game.encounter(&mut Vec::new());
            game
        };
        let (plain, mut dared) = (start(Dare::None, 15), start(Dare::Ahead, 15));
        assert!((dared.foes[0].max_hp / plain.foes[0].max_hp - DARE.0).abs() < 1e-9);
        assert!((dared.foes[0].atk / plain.foes[0].atk - DARE.1).abs() < 1e-9);
        let win = |mut game: Game| {
            game.foes.iter_mut().for_each(|foe| foe.hp = 0.0);
            game.settle(&mut Vec::new());
            game
        };
        let (won, worth) = (win(dared.clone()), dared.gift_worth(Gift::Dare));
        assert_eq!((won.reverie - win(plain).reverie, won.dare), (worth, Dare::None));

        // Nobody is dared to fight a Nightmare, and a fall ends it.
        assert_eq!(start(Dare::Ahead, 20).dare, Dare::Ahead);
        dared.heroes.iter_mut().for_each(|hero| hero.hp = 0.0);
        assert!(dared.settle(&mut Vec::new()) && dared.dare == Dare::None && dared.reverie == 0.0);
    }

    #[test]
    fn nobody_promises_a_surge_under_the_vow_of_silence() {
        for seed in 1..200 {
            let mut game = Game::new(seed);
            game.depth = 35;
            game.vows[SILENCE] = true;
            (game.until_meeting, game.depth) = (0.0, 1 + 10 * (seed as u32 % 5));
            game.meet(&mut Vec::new());
            let kind = game.meeting.expect("somebody else comes").kind;
            assert!(!Game::gifts(kind).contains(&Gift::Surge));
        }
        // One that waited since before the vow.
        let mut game = meeting(3);
        game.vows[SILENCE] = true;
        assert!(game.answer(0, &mut Vec::new()) && game.surge == 0.0);
        // Whoever promises a Surge does not wait into such a sleep, but others do.
        for (kind, waits) in [(3, false), (0, true)] {
            let mut game = meeting(kind);
            (game.cleared, game.next_vows[SILENCE]) = (AWAKEN_DEPTH, true);
            game.awaken();
            assert!(game.vows[SILENCE] && game.meeting.is_some() == waits, "{kind}");
        }
    }

    #[test]
    fn nightmares_of_the_deep_carry_burdens() {
        let at = |depth| burdens(depth).collect::<Vec<_>>();
        assert!((0..BURDENED).chain([111, 119, 165]).all(|depth| at(depth).is_empty()));
        for depth in (BURDENED..=DEEPEST).step_by(DEPTHS_PER_STRATUM as usize) {
            let carried = at(depth);
            assert_eq!(carried.len(), if depth < BURDENED_TWICE { 1 } else { 2 }, "{depth}");
            assert!(carried.iter().all(|&b| b < BURDENS) && carried.first() != carried.get(1), "{depth}");
            // The same Nightmare comes back with something else.
            assert!(depth < BURDENED_TWICE || carried != at(depth - 50), "{depth}");
        }
        let mut early: Vec<usize> = (0..STRATA).flat_map(|n| at(BURDENED + n * DEPTHS_PER_STRATUM)).collect();
        early.sort_unstable();
        assert_eq!(early, [0, 1, 2, 3, 4], "the first five show them all");
    }

    /// A Nightmare that has just one burden, and the same with none, in a fight that lasts.
    fn with_and_without(burden: usize) -> [Game; 2] {
        let depth = (BURDENED..BURDENED_TWICE).find(|&d| burdens(d).any(|b| b == burden)).unwrap();
        [depth, depth - 50].map(|depth| {
            let mut game = before_the_art(0);
            (game.depth, game.best_depth) = (depth, depth);
            (game.foes[0].actions, game.foes[0].max_hp) = (0, 1e9);
            for hero in &mut game.heroes {
                hero.level = 60;
            }
            for h in 0..HEROES {
                game.heroes[h].hp = game.max_hp(h);
            }
            assert_eq!(burdens(depth).next(), (depth >= BURDENED).then_some(burden));
            game
        })
    }

    #[test]
    fn each_burden_does_its_own_thing() {
        let mut quiet = Vec::new();
        let [a, b] = with_and_without(ARMOURED).map(|mut game| {
            let start = game.foes[0].hp;
            game.hurt_foe(0, 1000.0, false, &mut quiet);
            let blow = start - game.foes[0].hp;
            game.surge = 1.0;
            let start = game.foes[0].hp;
            assert!(game.unleash_surge(&mut quiet));
            (blow, start - game.foes[0].hp)
        });
        assert!((a.0 / b.0 - ARMOUR).abs() < 1e-6 && (a.1 / b.1 - 1.0).abs() < 1e-6, "{a:?} {b:?}");

        let [a, b] = with_and_without(RESTLESS).map(|mut game| {
            let gathers = |game: &Game| game.gathers(&game.foes[0]);
            (0..6)
                .filter(|_| {
                    let art = gathers(&game);
                    game.foe_acts(0, &mut quiet);
                    art
                })
                .count()
        });
        assert_eq!((a, b), (3, 2));

        let [a, b] = with_and_without(HUNGRY).map(|mut game| {
            game.foe_acts(0, &mut quiet);
            game.foes[0].hp - 5e8
        });
        assert!(a > 0.0 && b == 0.0);

        let [a, b] = with_and_without(HEAVY).map(|mut game| {
            game.foe_acts(0, &mut quiet);
            game.heroes.iter().map(|h| h.gauge).sum::<f64>()
        });
        assert!((b - a - WEIGHT).abs() < 1e-9, "one hero was struck: {a} {b}");

        let [a, b] = with_and_without(VENGEFUL).map(|mut game| {
            let whole = |game: &Game| game.heroes.iter().map(|h| h.hp).sum::<f64>();
            let start = whole(&game);
            game.foe_acts(0, &mut quiet);
            start - whole(&game)
        });
        // Half of its health is gone, so half of its anger is there.
        assert!((a / b - (1.0 + VENGEANCE / 2.0)).abs() < 1e-6, "{a} {b}");
    }

    #[test]
    fn burdens_laid_to_rest_are_counted() {
        let [mut game, _] = with_and_without(HUNGRY);
        game.foes[0].hp = 0.0;
        assert!(game.settle(&mut Vec::new()));
        assert_eq!(game.tally.burdens, [0, 0, 1, 0, 0]);
        assert_eq!(game.goal(17), (1, 5));
    }

    #[test]
    fn the_surge_breaks_what_a_nightmare_gathers() {
        let mut game = before_the_art(1);
        assert!(game.unleash_surge(&mut Vec::new()));
        assert!(!game.gathers(&game.foes[0]));
        assert_eq!(game.tally.broken, [0, 1, 0, 0, 0]);
        let mut events = Vec::new();
        game.foe_acts(0, &mut events);
        assert!(matches!(events[0], Event::Act { deed: Deed::Blow, target: Some(Unit::Hero(_)), .. }));
        // At any other time it changes nothing about the Nightmare's turn.
        let mut game = before_the_art(1);
        game.foes[0].actions = 1;
        assert!(game.unleash_surge(&mut Vec::new()));
        assert_eq!((game.foes[0].actions, game.tally.broken), (1, [0; STRATA as usize]));
    }

    #[test]
    fn an_action_names_whom_it_then_meets() {
        for second in [false, true] {
            an_action_names_whom_it_meets(second);
        }
    }

    fn an_action_names_whom_it_meets(second: bool) {
        let mut game = long_fight();
        (game.second_learned, game.second_used) = ([second; HEROES], [second; HEROES]);
        let art = if second { Deed::SecondArt } else { Deed::Art };
        game.heroes[REASON].hp = 1.0;
        for foe in &mut game.foes {
            foe.atk = 0.01;
        }
        let mut deeds = Vec::new();
        for _ in 0..400 {
            let next = [0, 1, 2, 3].map(|h| game.next_deed(Unit::Hero(h)) == art);
            let mut events = Vec::new();
            game.tick(&mut events);
            for (at, event) in events.iter().enumerate() {
                let Event::Act { unit, deed, target } = *event else { continue };
                // What follows up to the next action comes of this one.
                let met: Vec<Unit> = events[at + 1..]
                    .iter()
                    .take_while(|e| !matches!(e, Event::Act { .. }))
                    .filter_map(|e| match *e {
                        Event::Hurt { unit, .. } if deed != Deed::Heal => Some(unit),
                        Event::Healed { unit, .. } if deed == Deed::Heal => Some(unit),
                        _ => None,
                    })
                    .collect();
                if let Some(target) = target {
                    assert_eq!(met, [target], "{event:?}");
                }
                if let Unit::Hero(h) = unit {
                    assert_eq!(next[h], deed == art, "{event:?}");
                    if !deeds.contains(&(h, deed)) {
                        deeds.push((h, deed));
                    }
                }
            }
        }
        assert_eq!(deeds.len(), 2 * HEROES + 1, "{deeds:?}");
    }

    #[test]
    fn a_turn_tells_when_someone_acts() {
        let mut game = long_fight();
        for _ in 0..60 {
            let (left, whole) = game.turn(Unit::Hero(WHIMSY)).unwrap();
            assert!(left > 0.0 && left <= whole);
            let mut events = Vec::new();
            game.tick(&mut events);
            let acts = |e: &Event| matches!(e, Event::Act { unit: Unit::Hero(WHIMSY), .. });
            if left > TICK + 1e-9 || left < TICK - 1e-9 {
                assert_eq!(events.iter().any(acts), left < TICK, "{left}");
            }
        }
        game.heroes[WHIMSY].hp = 0.0;
        assert_eq!(game.turn(Unit::Hero(WHIMSY)), None);
        assert_eq!(game.turn(Unit::Foe(99)), None);
        game.phase = Phase::Sinking(1.0);
        assert_eq!(game.turn(Unit::Hero(VALOR)), None);
    }

    #[test]
    fn each_lesson_does_its_own_thing() {
        let fight = |lesson: Option<usize>| {
            let mut game = long_fight();
            if let Some(lesson) = lesson {
                game.lessons[lesson] = LESSON_RANKS;
            }
            for foe in &mut game.foes {
                foe.atk = 0.01;
            }
            game.heroes[REASON].hp = 0.0;
            let mut events = Vec::new();
            game.advance(30.0, &mut events);
            (game, events)
        };
        let count = |events: &[Event], what: fn(&Event) -> bool| events.iter().filter(|&e| what(e)).count();
        let (_, plain) = fight(None);

        // The same foes strike the same heroes, since no die falls differently.
        let taken = |events: &[Event]| -> f64 {
            let hurt = events.iter().filter_map(|e| match e {
                Event::Hurt { unit: Unit::Hero(VALOR), amount, .. } => Some(*amount),
                _ => None,
            });
            hurt.sum()
        };
        let (_, valor) = fight(Some(VALOR));
        assert!(taken(&plain) > 0.0 && (taken(&valor) / taken(&plain) - 0.6).abs() < 1e-9);

        let risen = |e: &Event| matches!(e, Event::Healed { unit: Unit::Hero(REASON), .. });
        let (game, mercy) = fight(Some(MERCY));
        assert!(count(&plain, risen) == 0 && count(&mercy, risen) > 0 && game.heroes[REASON].hp > 0.0);

        let truly = |e: &Event| matches!(e, Event::Hurt { crit: true, .. });
        assert!(count(&fight(Some(WHIMSY)).1, truly) > count(&plain, truly));

        // Reason's art, with one foe and with four.
        let art = |ranks: u32, foes: usize| {
            let mut game = long_fight();
            game.foes = vec![game.foes[0].clone(); foes];
            game.lessons[REASON] = ranks;
            game.heroes[REASON].actions = BASES[REASON].art_every - 1;
            game.hero_acts(REASON, &mut Vec::new());
            game.foes[0].max_hp - game.foes[0].hp
        };
        assert!((art(5, 1) / art(0, 1) - 1.25).abs() < 1e-6);
        assert!((art(5, 4) / art(0, 4) - 2.0).abs() < 1e-6);
    }

    #[test]
    fn lessons_are_paid_for_and_kept() {
        let mut game = Game::new(5);
        assert!(!game.learn(VALOR), "there is no Lucidity yet");
        play(&mut game, 180);
        assert!(game.awaken());
        let (lucidity, strength) = (game.lucidity, game.attack(VALOR));
        assert!(game.learn(PARTY));
        assert_eq!((game.lucidity, game.lucidity_left()), (lucidity, lucidity - 3));
        assert_eq!(game.attack(VALOR), strength, "spending keeps the bonus");
        while (0..LESSONS).any(|l| game.learn(l)) {}
        assert!(!game.could_learn_with(game.lucidity_left()) && game.is_sound());

        let lessons = game.lessons;
        play(&mut game, 240);
        assert!(game.awaken());
        assert_eq!(game.lessons, lessons);
        assert_eq!(game.depth, 1 + 3 * lessons[PARTY]);
        assert!(game.depth > 1 && game.is_sound());

        game.lucidity = game.lucidity_spent() - 1;
        assert!(!game.is_sound(), "it could not have paid for them");
        game.lucidity = 1000;
        assert!(game.is_sound());
        while (0..LESSONS).any(|l| game.learn(l)) {}
        assert_eq!((game.lessons, game.lucidity_left()), ([LESSON_RANKS; LESSONS], 1000 - 225));
        assert_eq!(game.lesson_price(VALOR), None);
        game.lessons[VALOR] += 1;
        assert!(!game.is_sound(), "there is no such rank");
    }

    #[test]
    fn second_arts_are_paid_for_kept_and_switched() {
        let mut game = Game::new(4);
        game.lucidity = SECOND_ART_PRICE * 2 + 3;
        assert!(game.learn(VALOR) && game.choose_art(REASON) && game.choose_art(WHIMSY));
        assert_eq!((game.lucidity_left(), game.second_used), (0, [false, true, false, true]));
        assert!(!game.choose_art(MERCY) && game.is_sound(), "there is nothing left to pay with");
        assert!(game.choose_art(REASON) && !game.second_used[REASON] && game.second_learned[REASON]);

        (game.cleared, game.best_depth) = (AWAKEN_DEPTH, AWAKEN_DEPTH + 1);
        let (learned, used) = (game.second_learned, game.second_used);
        assert!(game.awaken() && game.is_sound());
        assert_eq!((game.second_learned, game.second_used), (learned, used));

        game.second_used[MERCY] = true;
        assert!(!game.is_sound(), "nobody uses what they have not learned");
        (game.second_used[MERCY], game.lucidity) = (false, SECOND_ART_PRICE);
        assert!(!game.is_sound(), "it could not have paid for both");
        assert!(Game::new(1).could_learn_with(SECOND_ART_PRICE));
    }

    /// What the arts of one hero do in a fight against this many that lasts.
    fn arts_of(hero: usize, foes: usize, second: bool) -> Game {
        let mut game = long_fight();
        game.foes = vec![game.foes[0].clone(); foes];
        (game.second_learned[hero], game.second_used[hero]) = (second, second);
        for other in (0..HEROES).filter(|&h| h != hero) {
            game.heroes[other].hp = 1.0;
        }
        game.heroes[hero].hp = game.max_hp(hero) * 0.5;
        for _ in 0..12 {
            let next = game.next_deed(Unit::Hero(hero));
            let mut events = Vec::new();
            game.hero_acts(hero, &mut events);
            let done = events.iter().find_map(|e| match e {
                Event::Act { deed, .. } => Some(*deed),
                _ => None,
            });
            let art = if second { Deed::SecondArt } else { Deed::Art };
            assert_eq!(next == art, done == Some(art), "what comes next was told before");
            assert!(second || done != Some(Deed::SecondArt));
        }
        game
    }

    #[test]
    fn each_second_art_does_its_own_thing() {
        let lost = |game: &Game| game.foes.iter().map(|f| f.max_hp - f.hp).collect::<Vec<_>>();
        let sum = |game: &Game| lost(game).iter().sum::<f64>();
        let both = |hero, foes| [false, true].map(|second| arts_of(hero, foes, second));

        let [cleave, stand] = both(VALOR, 1);
        assert!(stand.heroes[VALOR].hp > cleave.heroes[VALOR].hp && sum(&stand) < sum(&cleave));

        // All of it on one: better against one, and worse against four.
        let [storm, lance] = both(REASON, 1);
        assert!(sum(&lance) > sum(&storm) * 1.3);
        let [storm, lance] = both(REASON, 4);
        assert!(sum(&lance) < sum(&storm));
        // Its lesson counts for the lance as for the storm.
        let [plain, learned] = [0, 2].map(|ranks| {
            let mut game = long_fight();
            game.lessons[REASON] = ranks;
            game.second_art(REASON, 1.0, &mut Vec::new());
            sum(&game)
        });
        assert!(learned > plain * 1.05, "{learned} against {plain}");

        let [blessing, ember] = both(MERCY, 4);
        assert!(sum(&ember) > sum(&blessing) && lost(&ember).iter().all(|&l| l > 0.0));
        let hp = |game: &Game| game.heroes.iter().map(|h| h.hp).sum::<f64>();
        assert!(hp(&ember) > 3.0 && hp(&ember) != hp(&blessing));
        // What it burns comes back as health.
        let mut warm = long_fight();
        warm.heroes[VALOR].hp = 1.0;
        warm.second_art(MERCY, 1.0, &mut Vec::new());
        assert!((warm.heroes[VALOR].hp - 1.0 - sum(&warm)).abs() < 1e-3 && sum(&warm) > 2.0);

        let mut prank = long_fight();
        prank.foes = vec![Foe { gauge: 0.9, ..prank.foes[0].clone() }; 4];
        prank.second_art(WHIMSY, 1.0, &mut Vec::new());
        assert!(prank.foes.iter().all(|f| (f.gauge - 0.42).abs() < 1e-9 && f.hp < f.max_hp));
        prank.foes.truncate(1);
        prank.second_art(WHIMSY, 1.0, &mut Vec::new());
        assert!((prank.foes[0].gauge - 0.30).abs() < 1e-9, "one alone loses less");
    }

    #[test]
    fn ember_raises_one_of_the_fallen_with_the_lesson() {
        for ranks in [0, 2] {
            let mut game = long_fight();
            game.lessons[MERCY] = ranks;
            (game.heroes[VALOR].hp, game.heroes[WHIMSY].hp) = (0.0, 0.0);
            game.second_art(MERCY, 0.001, &mut Vec::new());
            let standing = [VALOR, WHIMSY].iter().filter(|&&h| game.heroes[h].hp > 0.0).count();
            assert_eq!(standing, usize::from(ranks > 0));
        }
    }

    /// A day of a player who awakens every few hours; the memories found.
    fn day_of_awakenings(seed: u64, hours: u32, learns: bool) -> u32 {
        let mut game = Game::new(seed);
        for _ in 0..24 / hours {
            play(&mut game, hours * 60);
            game.awaken();
            while learns
                && let Some(next) =
                    (0..LESSONS).filter(|&l| game.can_learn(l)).min_by_key(|&l| game.lessons[l])
            {
                game.learn(next);
            }
        }
        game.memories
    }

    /// Awakening every hour, all day long, is enough for the ten memories even without
    /// lessons. They must not bring that much closer.
    #[test]
    fn lessons_do_not_end_the_story_in_a_day() {
        for seed in [1, 99, 12345] {
            for hours in [2, 4, 8] {
                let (with, without) =
                    (day_of_awakenings(seed, hours, true), day_of_awakenings(seed, hours, false));
                let told =
                    format!("seed {seed}, every {hours} h: {with} memories, {without} without lessons");
                assert!(with <= without + 1, "{told}");
                assert!(with < MEMORIES || hours < 4, "{told}");
            }
        }
    }

    #[test]
    fn each_kind_of_keepsake_does_its_own_thing() {
        let after = |kind: Option<u32>| {
            let mut game = long_fight();
            for hero in &mut game.heroes {
                hero.hp *= 0.5;
            }
            game.worn[WHIMSY] = kind.map(|k| keepsake(k, 50));
            let mut events = Vec::new();
            game.advance(15.0, &mut events);
            let dealt: f64 = game.foes.iter().map(|f| f.max_hp - f.hp).sum();
            let healed =
                events.iter().filter(|e| matches!(e, Event::Healed { unit: Unit::Hero(WHIMSY), .. }));
            (game.heroes[WHIMSY].actions, dealt, healed.count(), game.surge)
        };
        let plain = after(None);
        assert!(after(Some(WATCH)).0 > plain.0);
        let music = after(Some(MUSIC_BOX));
        assert!(music.1 > plain.1 && music.0 == plain.0);
        assert!(after(Some(LETTER)).2 > plain.2);
        assert!(after(Some(LANTERN)).3 > plain.3);

        let earned = |worn: Option<Keepsake>| {
            let mut game = long_fight();
            game.worn[MERCY] = worn;
            for foe in &mut game.foes {
                foe.hp = 0.1;
            }
            game.advance(10.0, &mut Vec::new());
            game.reverie
        };
        assert!(earned(Some(keepsake(COIN, 200))) > earned(None));
    }

    #[test]
    fn a_nightmare_always_leaves_a_keepsake() {
        for seed in 1..20 {
            let mut game = Game::new(seed);
            game.depth = 10;
            game.best_depth = 10;
            game.lucidity = 100;
            let mut events = Vec::new();
            while game.victories == 0 {
                game.advance(TICK, &mut events);
            }
            assert!(events.iter().any(|e| matches!(e, Event::KeepsakeFound(k) if k.depth == 10)));
            assert_eq!((game.found, game.bag.len()), (1, 1));
        }
    }

    #[test]
    fn keepsakes_change_places_and_none_is_lost() {
        let mut game = Game::new(2);
        let (old, new) = (keepsake(WATCH, 10), keepsake(LETTER, 20));
        game.put_in_bag(old);
        game.put_in_bag(new);
        assert_eq!(game.bag, [new, old], "the strongest first");
        assert!(game.wear(VALOR, old));
        assert!(!game.wear(REASON, old), "it is not in the bag any more");
        assert!(game.wear(VALOR, new));
        assert_eq!((game.worn[VALOR], game.bag.as_slice()), (Some(new), [old].as_slice()));
        assert!(game.let_go(old));
        assert_eq!((game.reverie, game.bag.len()), (old.worth(), 0));
        assert!(game.take_off(VALOR));
        assert!(!game.take_off(VALOR));
        assert_eq!(game.bag, [new]);
    }

    #[test]
    fn a_full_bag_lets_the_weakest_go() {
        let mut game = Game::new(2);
        for depth in 1..=BAG as u32 {
            game.put_in_bag(keepsake(COIN, depth + 1));
        }
        assert_eq!((game.bag.len(), game.reverie), (BAG, 0.0));
        game.put_in_bag(keepsake(COIN, 50));
        assert_eq!((game.bag.len(), game.bag[0].depth), (BAG, 50));
        assert_eq!(game.reverie, keepsake(COIN, 2).worth());
        game.worn[VALOR] = Some(keepsake(WATCH, 5));
        assert!(!game.take_off(VALOR), "there is no room");
        assert!(game.is_sound());
    }

    #[test]
    fn awakening_keeps_what_is_worn_and_loses_the_bag() {
        let mut game = Game::new(5);
        play(&mut game, 180);
        let worn = game.worn;
        assert!(worn.iter().any(Option::is_some));
        game.put_in_bag(keepsake(WATCH, 1));
        assert!(game.awaken());
        assert_eq!((game.worn, game.bag.len()), (worn, 0));
    }

    #[test]
    fn awakening_keeps_what_belongs_to_the_player() {
        let mut game = Game::new(5);
        play(&mut game, 180);
        (game.ended, game.memories) = (true, MEMORIES);
        (game.meeting, game.until_meeting) = (Some(Meeting { kind: 4, left: 33.0 }), 77.0);
        (game.dare, game.vow_depths[HASTE]) = (Dare::Ahead, 12);
        let old = game.clone();
        assert!(old.found > 0 && old.victories > 0 && old.falls > 0);
        assert!(game.awaken());
        assert_eq!((game.meeting, game.until_meeting, game.dare), (old.meeting, 77.0, Dare::Ahead));
        assert_eq!(game.vow_depths, old.vow_depths);
        assert_eq!((game.found, game.victories, game.falls), (old.found, old.victories, old.falls));

        // The fight itself does not go on, and neither does its dare.
        play(&mut game, 180);
        game.dare = Dare::Fought;
        assert!(game.awaken() && game.dare == Dare::None);
    }

    #[test]
    fn every_fight_ends() {
        // These heal one another, and the party heals as well.
        for seed in 1..40 {
            let mut game = Game::new(seed * 2 + 1);
            let mut secs = 0.0;
            for tick in 0..(24 * 36_000) {
                if tick % (6 * 36_000) == 0 {
                    game.awaken();
                }
                let before = game.victories + game.falls;
                game.tick(&mut Vec::new());
                let over = game.phase != Phase::Fighting || game.victories + game.falls > before;
                secs = if over { 0.0 } else { secs + TICK };
                assert!(secs < PATIENCE_SECS + 6.0 * DOUBLES_SECS, "seed {seed}: {:?}", game.foes);
            }
        }
        let mut game = long_fight();
        assert_eq!(game.impatience(), 1.0);
        game.fought = PATIENCE_SECS + 2.0 * DOUBLES_SECS;
        assert_eq!(game.impatience(), 4.0);
        game.encounter(&mut Vec::new());
        assert_eq!(game.impatience(), 1.0, "the next one begins anew");
        game.fought = f64::MAX;
        assert!(game.is_sound() && game.impatience().is_finite());
    }

    #[test]
    fn waking_needs_every_memory_and_takes_nothing() {
        let mut game = Game::new(5);
        play(&mut game, 180);
        game.memories = MEMORIES - 1;
        assert!(!game.wake());
        assert!(!game.ended);
        game.memories = MEMORIES;
        let before = game.clone();
        assert!(game.wake());
        assert_eq!(game, Game { ended: true, ..before });
        assert!(game.is_sound());
        assert!(game.awaken());
        assert!(game.ended, "an awakening does not forget the ending");
        let slept = game.slept.expect("counted from the start");
        assert!((slept - 180.0 * 60.0).abs() < 1.0, "{slept}");
    }

    #[test]
    fn awakening_needs_depth() {
        let mut game = Game::new(5);
        let before = game.clone();
        assert!(!game.awaken());
        assert_eq!(game, before);
    }

    #[test]
    fn each_memory_is_found_once() {
        let mut game = Game::new(11);
        game.lucidity = 100;
        let mut found = Vec::new();
        let mut events = Vec::new();
        for _ in 0..2 {
            for _ in 0..4 * 3600 {
                game.advance(1.0, &mut events);
                for event in events.drain(..) {
                    if let Event::MemoryFound { index } = event {
                        found.push(index);
                    }
                }
                spend(&mut game);
            }
            assert!(game.awaken());
        }
        assert!(found.len() >= 2);
        assert_eq!(found, (0..found.len() as u32).collect::<Vec<_>>());
    }

    #[test]
    fn a_fallen_party_retreats_and_recovers() {
        let mut game = Game::new(2);
        game.depth = 60;
        let mut events = Vec::new();
        while game.falls == 0 {
            game.advance(TICK, &mut events);
        }
        assert!(events.contains(&Event::PartyFell));
        game.advance(FALL_SECS + 2.0 * TICK, &mut events);
        assert_eq!(game.depth, 57);
        for h in 0..HEROES {
            assert_eq!(game.heroes[h].hp, game.max_hp(h));
        }
    }

    /// Puts others in the place of each value of a saved game, one at a time, whatever its name.
    fn with_one_value_changed(saved: &serde_json::Value) -> Vec<(String, serde_json::Value)> {
        use serde_json::{Value, json};
        let places = |at: &Value| -> Vec<String> {
            match at {
                Value::Object(of) => of.keys().cloned().collect(),
                Value::Array(of) => (0..of.len()).map(|i| i.to_string()).collect(),
                _ => Vec::new(),
            }
        };
        let mut changed = Vec::new();
        let mut ahead = vec![String::new()];
        while let Some(path) = ahead.pop() {
            let at = saved.pointer(&path).unwrap();
            ahead.extend(places(at).into_iter().map(|place| format!("{path}/{place}")));
            let others = match at {
                Value::Bool(old) => vec![json!(!old)],
                Value::Number(old) if old.is_u64() => {
                    let old = old.as_u64().unwrap();
                    let more = [0, 1, old + 1, 50, u64::from(u32::MAX) - 1, u64::from(u32::MAX), u64::MAX];
                    more.map(|v| json!(v)).to_vec()
                }
                Value::Number(old) => {
                    let old = old.as_f64().unwrap();
                    [0.0, -1.0, old + 1.0, old / 2.0, 1e-300, 1e18, 1e300, f64::MAX]
                        .map(|v| json!(v))
                        .to_vec()
                }
                Value::Array(of) => {
                    let many = of.first().map(|one| json!(vec![one.clone(); 50]));
                    many.into_iter().chain([json!([])]).collect()
                }
                Value::String(_) => {
                    vec![json!("Fighting"), json!({ "Sinking": 1.0 }), json!({ "Fallen": 1.0 })]
                }
                _ => Vec::new(),
            };
            for other in others.into_iter().chain([Value::Null]) {
                let mut copy = saved.clone();
                let told = format!("{path} = {other}").chars().take(120).collect();
                *copy.pointer_mut(&path).unwrap() = other;
                changed.push((told, copy));
            }
        }
        changed
    }

    #[test]
    fn a_game_with_any_value_changed_is_refused_or_plays_on() {
        let mut young = Game::new(5);
        young.fast_forward(900.0);
        while young.phase != Phase::Fighting {
            young.tick(&mut Vec::new());
        }
        young.meeting = Some(Meeting { kind: 3, left: 60.0 });
        // After the ending, with everything that a game can have.
        let mut old = Game::new(7);
        play(&mut old, 300);
        (old.memories, old.ended, old.awakens) = (MEMORIES, true, true);
        (old.lucidity, old.lessons, old.awakenings) = (1000, [1; LESSONS], 3);
        (old.second_learned, old.second_used) = ([true; HEROES], [true, false, true, false]);
        (old.next_vows, old.dare) = ([false, true, true, true], Dare::Ahead);
        (old.depth, old.best_depth, old.cleared) = (30, 125, 29);
        while !old.foes.iter().any(|f| f.boss) {
            old.tick(&mut Vec::new());
        }
        assert!(!old.bag.is_empty() && old.worn.iter().any(Option::is_some));

        let (mut refused, mut played) = (0, 0);
        let mut broken = Vec::new();
        let mut sinking = Game::new(5);
        sinking.phase = Phase::Sinking(1.0);
        for game in [young, old, sinking] {
            assert!(game.is_sound());
            for (change, json) in with_one_value_changed(&serde_json::to_value(&game).unwrap()) {
                let Ok(mut game) = serde_json::from_value::<Game>(json) else {
                    refused += 1;
                    continue;
                };
                if !game.is_sound() {
                    refused += 1;
                    continue;
                }
                played += 1;
                let plays_on = std::panic::catch_unwind(move || {
                    game.count_what_shows();
                    let minutes = |game: &mut Game| {
                        let fights = game.victories + game.falls;
                        for _ in 0..30 {
                            game.fast_forward(60.0);
                            if let Some(meeting) = game.meeting {
                                game.answer((meeting.kind % 2) as usize, &mut Vec::new());
                            }
                            game.unleash_surge(&mut Vec::new());
                            spend(game);
                            game.new_goals();
                            assert!(game.is_sound());
                        }
                        assert!(game.victories + game.falls > fights, "it stands still");
                    };
                    minutes(&mut game);
                    (game.cleared, game.best_depth) =
                        (game.cleared.max(AWAKEN_DEPTH), game.best_depth.max(AWAKEN_DEPTH + 1));
                    assert!(game.awaken() && game.is_sound());
                    minutes(&mut game);
                });
                if plays_on.is_err() {
                    broken.push(change);
                }
            }
        }
        assert!(broken.is_empty(), "{} of {played}: {broken:#?}", broken.len());
        assert!(refused > 500 && played > 500, "{refused} refused, {played} played");
    }

    #[test]
    fn states_out_of_reach_are_not_sound() {
        let mut fighting = Game::new(4);
        while fighting.phase != Phase::Fighting {
            fighting.advance(TICK, &mut Vec::new());
        }
        assert!(fighting.is_sound());
        let breaks: [(&str, fn(&mut Game)); 29] = [
            ("awakening by itself before the first time", |g| g.awakens = true),
            ("stuck for less than no time", |g| g.stuck = -1.0),
            ("a vow before the ending", |g| g.next_vows[0] = true),
            ("a vow kept deeper than ever reached", |g| g.vow_depths[0] = g.best_depth),
            ("endless sinking", |g| g.phase = Phase::Sinking(1e300)),
            ("endless fall", |g| g.phase = Phase::Fallen(1e300)),
            ("negative timer", |g| g.phase = Phase::Sinking(-1.0)),
            ("surge over full", |g| g.surge = 50.0),
            ("cleared deeper than ever reached", |g| g.cleared = u32::MAX),
            ("deeper than ever reached", |g| g.depth = g.best_depth + 1),
            ("foe that heals by hitting", |g| g.foes[0].atk = -5.0),
            ("foe that never acts", |g| g.foes[0].speed = 0.0),
            ("foe with endless turns", |g| g.foes[0].gauge = 1e300),
            ("hero with endless turns", |g| g.heroes[0].gauge = 1e300),
            ("bond past all numbers", |g| g.heroes[0].bond = u32::MAX),
            ("ending without its memories", |g| g.ended = true),
            ("sleep without end", |g| g.slept = Some(f64::INFINITY)),
            ("unknown keepsake", |g| {
                g.worn[0] = Some(Keepsake { kind: KEEPSAKE_KINDS, rarity: 0, depth: 1 })
            }),
            ("deeper than the numbers go", |g| (g.depth, g.best_depth) = (DEEPEST + 1, DEEPEST + 1)),
            ("keepsake from below the deepest", |g| {
                g.worn[0] = Some(Keepsake { kind: 0, rarity: 0, depth: DEEPEST + 1 })
            }),
            ("somebody unheard of", |g| g.meeting = Some(Meeting { kind: MEETINGS as u32, left: 9.0 })),
            ("somebody who waits for ever", |g| g.meeting = Some(Meeting { kind: 0, left: 1e300 })),
            ("nobody before the past", |g| g.until_meeting = -1.0),
            ("fight from before it began", |g| g.fought = -1.0),
            ("debt", |g| g.reverie = -1.0),
            ("more memories than there are", |g| g.memories = MEMORIES + 1),
            ("a crowd that has no room", |g| g.foes = vec![g.foes[0].clone(); MAX_FOES + 1]),
            ("a bag that holds too much", |g| {
                g.bag = vec![Keepsake { kind: 0, rarity: 0, depth: 1 }; BAG + 1]
            }),
            ("keepsake from nowhere", |g| g.bag.push(Keepsake { kind: 0, rarity: 0, depth: 0 })),
        ];
        for (name, break_it) in breaks {
            let mut game = fighting.clone();
            break_it(&mut game);
            assert!(!game.is_sound(), "{name}");
        }
    }

    #[test]
    fn the_book_counts_the_same_watched_and_away() {
        let mut watched = Game::new(5);
        let mut away = watched.clone();
        for _ in 0..7200 {
            watched.advance(1.0, &mut Vec::new());
        }
        away.fast_forward(7200.0);
        assert_eq!(watched.tally, away.tally);
        let tally = &away.tally;
        assert!(tally.foes.iter().all(|&n| n > 0) && tally.nightmares[0] > 0, "{tally:?}");
        assert_eq!(tally.keepsakes.iter().flatten().sum::<u64>(), away.found);
        // Every fight at a Nightmare's depth has one, every other one to four foes.
        let nightmares: u64 = tally.nightmares.iter().sum();
        let foes: u64 = tally.foes.iter().sum();
        let fights = away.victories - nightmares;
        assert!((fights..=fights * MAX_FOES as u64).contains(&foes), "{foes} in {fights} fights");

        (away.cleared, away.best_depth) = (AWAKEN_DEPTH, AWAKEN_DEPTH + 1);
        (away.depth, away.goals_told) = (1, 5);
        let before = away.tally.clone();
        assert!(away.awaken());
        assert_eq!((&away.tally, away.goals_told), (&before, 5));
    }

    #[test]
    fn every_goal_can_be_reached_and_is_told_once() {
        let mut game = Game::new(1);
        assert!(game.new_goals().is_empty());
        for goal in 0..GOALS {
            let (done, all) = game.goal(goal);
            assert!(done < all, "goal {goal} is there from the start");
        }
        game.best_depth = 221;
        (game.awakenings, game.memories, game.ended) = (1000, MEMORIES, true);
        game.lessons = [LESSON_RANKS; LESSONS];
        game.tally.foes = [100; FOE_KINDS as usize];
        game.tally.nightmares = [2000; STRATA as usize];
        game.tally.burdens = [1; BURDENS];
        game.tally.broken = [1; STRATA as usize];
        game.tally.keepsakes = [[1; RARITIES as usize]; KEEPSAKE_KINDS as usize];
        assert_eq!(game.new_goals(), (0..GOALS).collect::<Vec<_>>());
        game.tally.keepsakes[4][2] = 0;
        game.goals_told = 1;
        assert_eq!(game.new_goals().len(), GOALS - 2);
        // One that the party still carries is known as well.
        game.bag = vec![Keepsake { kind: 4, rarity: 2, depth: 3 }];
        assert_eq!(game.goal(10), (15, 15));
        // It has a bit for each.
        const { assert!(GOALS <= u32::BITS as usize) };
    }

    /// A party that no play could make, at the bottom of everything.
    #[test]
    fn the_numbers_hold_at_the_deepest() {
        let mut game = Game::new(1);
        (game.depth, game.best_depth) = (DEEPEST - 2, DEEPEST - 1);
        for hero in &mut game.heroes {
            hero.bond = 7000;
        }
        game.restore(1.0);
        game.put_in_bag(keepsake(COIN, DEEPEST));
        assert!(game.is_sound());
        let mut events = Vec::new();
        for _ in 0..3600 {
            game.advance(1.0, &mut events);
            assert!(game.is_sound(), "{game:?}");
        }
        assert_eq!((game.depth, game.best_depth, game.cleared), (DEEPEST, DEEPEST, DEEPEST - 1));
        assert!(game.let_go(game.bag[0]) && game.is_sound());
        assert!(game.awaken() && game.is_sound());

        let mut weak = Game::new(1);
        (weak.depth, weak.best_depth) = (DEEPEST, DEEPEST);
        weak.fast_forward(3600.0);
        assert!(weak.falls > 0 && weak.is_sound());
    }

    #[test]
    fn every_state_on_the_way_is_sound() {
        for seed in [1, 99, 12345] {
            let mut game = Game::new(seed);
            let mut events = Vec::new();
            for tick in 0..6 * 36_000 {
                game.advance(TICK, &mut events);
                assert!(game.is_sound(), "seed {seed}, tick {tick}: {game:?}");
                if tick % 600 == 0 {
                    spend(&mut game);
                    game.unleash_surge(&mut events);
                }
                if tick == 4 * 36_000 {
                    assert!(game.awaken());
                }
                assert!(game.is_sound(), "seed {seed}, tick {tick}: {game:?}");
                events.clear();
            }
            assert!(game.falls > 0 && game.awakenings == 1);
        }
    }

    #[test]
    fn surge_needs_a_full_gauge_and_a_fight() {
        let mut game = Game::new(2);
        let mut events = Vec::new();
        game.surge = 1.0;
        assert!(!game.unleash_surge(&mut events), "no foes yet");
        while game.phase != Phase::Fighting {
            game.advance(TICK, &mut events);
        }
        assert!(game.unleash_surge(&mut events));
        assert_eq!(game.surge, 0.0);
        assert!(!game.unleash_surge(&mut events));
    }

    #[test]
    fn bonds_wait_for_the_player_when_told_to() {
        let mut game = Game::new(5);
        game.tends_bonds = false;
        game.fast_forward(3.0 * 3600.0);
        assert!(game.heroes.iter().all(|h| h.bond == 0) && game.reverie > 1000.0);
        assert!(game.awaken());
        assert!(!game.tends_bonds, "an awakening leaves the choice alone");
    }

    #[test]
    fn bonds_cost_reverie() {
        let mut game = Game::new(2);
        assert!(!game.deepen_bond(VALOR));
        game.reverie = 35.0;
        let before = game.attack(VALOR);
        assert!(game.deepen_bond(VALOR));
        assert_eq!(game.reverie, 5.0);
        assert!(game.attack(VALOR) > before);
    }

    #[test]
    fn a_sleep_that_gets_nowhere_ends_by_itself() {
        let mut game = Game::stuck_at(59);
        let gain = game.awaken_gain();
        game.fast_forward(STUCK_SECS - 1.0);
        assert_eq!((game.awakenings, game.lucidity), (1, 0));
        let mut events = Vec::new();
        game.advance(2.0, &mut events);
        assert_eq!((game.awakenings, game.lucidity, game.cleared), (2, gain, 0));
        let awoke = events.iter().filter(|e| matches!(e, Event::Awoke { .. })).collect::<Vec<_>>();
        assert_eq!(awoke, [&Event::Awoke { lucidity: gain }]);
        assert!(game.awakens && game.is_sound(), "and the next one may as well");

        // Not when the player has not asked for it, and not before depth 20.
        let mut asked_not = Game::stuck_at(59);
        asked_not.awakens = false;
        asked_not.fast_forward(2.0 * STUCK_SECS);
        assert_eq!(asked_not.awakenings, 1);
        // Who asks for it now has two hours from here.
        assert!(asked_not.choose_awakening() && asked_not.awakens);
        asked_not.fast_forward(STUCK_SECS - 1.0);
        assert_eq!(asked_not.awakenings, 1);
        let mut shallow = Game::stuck_at(59);
        shallow.cleared = AWAKEN_DEPTH - 1;
        shallow.depth = 59;
        shallow.fast_forward(STUCK_SECS + 60.0);
        assert!(shallow.cleared >= AWAKEN_DEPTH || shallow.awakenings == 1);

        // A party that gets deeper is left alone.
        let mut sinking = Game::stuck_at(20);
        sinking.lucidity = 100;
        sinking.stuck = STUCK_SECS - 120.0;
        sinking.fast_forward(600.0);
        assert!(sinking.awakenings == 1 && sinking.cleared > 20 && sinking.stuck < 600.0);
    }

    #[test]
    fn awakenings_by_itself_are_the_same_watched_and_away() {
        let mut watched = Game::new(8);
        play(&mut watched, 180);
        assert!(watched.awaken());
        watched.awakens = true;
        let mut away = watched.clone();
        let journal = away.fast_forward(MAX_AWAY_SECS);
        let (before, mut levels, mut lucidity) = (watched.clone(), 0, 0);
        let mut last = watched.total_levels();
        for _ in 0..24 * 60 {
            // In steps of a tick, so that no level is missed before an awakening.
            for _ in 0..600 {
                let mut events = Vec::new();
                watched.advance(TICK, &mut events);
                for event in events {
                    if let Event::Awoke { lucidity: gain } = event {
                        lucidity += gain;
                        last = HEROES as u32;
                    }
                }
                levels += watched.total_levels() - last;
                last = watched.total_levels();
            }
        }
        assert!(journal.awakenings > 3, "{journal:?}");
        assert_eq!(journal.awakenings, away.awakenings - before.awakenings);
        assert_eq!(journal.lucidity, away.lucidity - before.lucidity);
        assert_eq!((away.awakenings, away.cleared), (watched.awakenings, watched.cleared));
        assert_eq!(journal.lucidity, lucidity);
        assert!(journal.levels.abs_diff(levels) <= HEROES as u32, "{} and {levels}", journal.levels);
        assert!(journal.reverie > 0.0 && journal.bonds > 0);

        // Two gaps in a row are told as one.
        let mut whole = journal;
        whole.extend(&journal);
        assert_eq!((whole.awakenings, whole.lucidity), (2 * journal.awakenings, 2 * journal.lucidity));
    }

    /// A sleep after the ending, under these vows.
    fn vowed(vows: &[usize], lucidity: u64) -> Game {
        let mut game = Game::new(1);
        (game.cleared, game.depth, game.best_depth) = (AWAKEN_DEPTH, 1, AWAKEN_DEPTH + 1);
        assert!(!game.choose_vow(0), "the story comes first");
        (game.memories, game.ended) = (MEMORIES, true);
        for &vow in vows {
            assert!(game.choose_vow(vow));
        }
        assert_eq!(game.vows, [false; VOWS], "only for the next sleep");
        assert!(game.awaken() && game.is_sound());
        game.lucidity = lucidity;
        game.restore(1.0);
        game
    }

    #[test]
    fn each_vow_does_its_own_thing() {
        let fight = |vows: &[usize]| {
            let mut game = vowed(vows, 0);
            game.worn[VALOR] = Some(Keepsake { kind: WATCH, rarity: 0, depth: 1 });
            game.advance(2.0, &mut Vec::new());
            assert_eq!(game.phase, Phase::Fighting);
            game
        };
        let plain = fight(&[]);
        let about = |a: f64, b: f64| (a / b - 1.0).abs() < 1e-9;
        for vow in 0..VOWS {
            let game = fight(&[vow]);
            assert_eq!(game.gift(VALOR, WATCH) == 0.0, vow == SOLITUDE);
            let harder = if vow == DREAD { 1.25 } else { 1.0 };
            assert!(about(game.foes[0].atk, plain.foes[0].atk * harder));
            let faster = if vow == HASTE { 1.2 } else { 1.0 };
            assert!(about(game.foes[0].speed, plain.foes[0].speed * faster));
            let mut later = game.clone();
            later.fast_forward(60.0);
            assert_eq!(later.surge == 0.0, vow == SILENCE);
            // Only what was vowed is remembered.
            later.fast_forward(600.0);
            let kept = |v: usize| if v == vow { later.cleared } else { 0 };
            assert!(later.cleared > 0 && later.vow_depths == std::array::from_fn(kept));
        }
    }

    #[test]
    fn vows_pay_at_the_next_awakening_and_stay_chosen() {
        let gain = |vows: &[usize]| {
            let mut game = vowed(vows, 0);
            (game.cleared, game.best_depth) = (100, 101);
            game.awaken_gain()
        };
        assert_eq!(gain(&[]), 39);
        assert_eq!([gain(&[SILENCE]), gain(&[SOLITUDE]), gain(&[DREAD]), gain(&[HASTE])], [47, 47, 51, 51]);
        assert_eq!(gain(&[SILENCE, SOLITUDE, DREAD, HASTE]), 79);
        let mut game = vowed(&[DREAD], 0);
        (game.cleared, game.best_depth) = (100, 101);
        assert!(game.awaken());
        assert_eq!((game.vows, game.next_vows), ([false, false, true, false], [false, false, true, false]));
        assert!(game.choose_vow(DREAD) && game.vows[DREAD] && !game.next_vows[DREAD]);
    }

    #[test]
    fn all_vows_leave_an_awakening_in_reach() {
        let mut game = vowed(&[SILENCE, SOLITUDE, DREAD, HASTE], 50);
        game.fast_forward(4.0 * 3600.0);
        assert!(game.awaken_gain() > 0, "cleared {}", game.cleared);
    }

    #[test]
    #[ignore = "prints how deep a sleep gets under each vow"]
    fn vow_table() {
        for lucidity in [40, 100, 300] {
            for vows in [&[][..], &[0], &[1], &[2], &[3], &[0, 1, 2, 3]] {
                let mut game = vowed(vows, lucidity);
                let mut line = format!("lucidity {lucidity:>3} vows {vows:?}:");
                for _ in 0..4 {
                    for _ in 0..8 {
                        play(&mut game, 15);
                    }
                    line += &format!(" {} (+{})", game.cleared, game.awaken_gain());
                }
                println!("{line}");
            }
        }
    }

    #[test]
    #[ignore = "prints the pacing table; run it when tuning numbers"]
    fn pacing_table() {
        let mut game = Game::new(1);
        for hour in 0..24 {
            for part in 0..4 {
                play(&mut game, 15);
                if hour < 3 || part == 3 {
                    println!(
                        "{:>2}h{:02} cleared {:>3} level {:>3} bond {:>2} falls {:>4} reverie {:.0}",
                        hour,
                        part * 15 + 15,
                        game.cleared,
                        game.heroes[0].level,
                        game.heroes[0].bond,
                        game.falls,
                        game.reverie
                    );
                }
            }
            if game.awaken_gain() > 0 && hour % 4 == 3 {
                println!("awaken +{}", game.awaken_gain());
                game.awaken();
            }
        }
    }
}
