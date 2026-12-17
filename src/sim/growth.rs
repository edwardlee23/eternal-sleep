//! What the party becomes: levels, bonds, lessons, keepsakes, vows, awakening and the goals.

use super::*;

/// Depth that must be cleared in this sleep before the dreamer can awaken.
pub const AWAKEN_DEPTH: u32 = 20;

/// After this long without getting deeper a sleep gets nowhere, and the dreamer awakens, if
/// the player wants that.
pub const STUCK_SECS: f64 = 2.0 * 3600.0;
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
    pub(super) fn strength(&self) -> f64 {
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

/// Reverie for the next bond of a hero who has this many.
pub(super) fn bond_price(bond: u32) -> f64 {
    (30.0 * 1.35f64.powf(f64::from(bond))).round()
}

/// Lucidity for all of this many ranks of one lesson: the n-th costs 3n.
fn ranks_price(ranks: u32) -> u64 {
    3 * u64::from(ranks) * (u64::from(ranks) + 1) / 2
}

impl Game {
    pub(super) fn lucid(&self) -> f64 {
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
    pub(super) fn tend_bonds(&mut self) {
        while let Some(cheapest) = (0..HEROES).min_by_key(|&h| self.heroes[h].bond)
            && self.deepen_bond(cheapest)
        {}
    }

    pub(super) fn lucidity_spent(&self) -> u64 {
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
    pub(super) fn lesson(&self, lesson: usize) -> f64 {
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
    pub(super) fn gives_up(&self) -> bool {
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
    pub(super) fn gift(&self, hero: usize, kind: u32) -> f64 {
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
    pub(super) fn put_in_bag(&mut self, keepsake: Keepsake) {
        let at = self.bag.partition_point(|k| k.strength() >= keepsake.strength());
        self.bag.insert(at, keepsake);
        if self.bag.len() > BAG
            && let Some(weakest) = self.bag.pop()
        {
            self.reverie += weakest.worth();
        }
    }

    /// A Nightmare always leaves a keepsake, and oftener a rare one.
    pub(super) fn find_keepsake(&mut self, boss: bool, events: &mut Vec<Event>) {
        if !boss && self.roll(100) >= FIND_CHANCE {
            return;
        }
        let (rare, rarer) = if boss { (40, 10) } else { (20, 3) };
        self.leave_keepsake(rare, rarer, events);
    }

    pub(super) fn leave_keepsake(&mut self, rare: u32, rarer: u32, events: &mut Vec<Event>) {
        let luck = self.roll(100);
        let rarity = u32::from(luck < rare) + u32::from(luck < rarer);
        let keepsake = Keepsake { kind: self.roll(KEEPSAKE_KINDS), rarity, depth: self.depth };
        self.found += 1;
        self.tally.keepsakes[keepsake.kind as usize][keepsake.rarity as usize] += 1;
        events.push(Event::KeepsakeFound(keepsake));
        self.put_in_bag(keepsake);
    }

    pub(super) fn gain_xp(&mut self, xp: f64) {
        for h in 0..HEROES {
            self.heroes[h].xp += xp;
            while self.heroes[h].xp >= self.xp_to_next(h) {
                self.heroes[h].xp -= self.xp_to_next(h);
                self.heroes[h].level += 1;
            }
        }
    }
}
