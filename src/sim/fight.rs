//! The fight: the foes and their habits, the burdens of Nightmares, arts, blows and healing.

use super::*;

pub(super) const RETREAT_DEPTHS: u32 = 3;
const REST_HEAL: f64 = 0.35;
/// Chance in percent that a plain strike of Whimsy's hits twice as hard.
const TRUE_STRIKES: u32 = 30;
/// Share of his health that Valor's second art gives back.
const STAND_HEAL: f64 = 0.06;
/// Share of the action gauge that Whimsy's takes from every foe, for each that stands.
const PRANK_DELAY: f64 = 0.12;

/// What sets a kind of foe apart, besides its numbers.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Habit {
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

pub(super) struct FoeBase {
    pub(super) hp: f64,
    pub(super) atk: f64,
    pub(super) speed: f64,
    pub(super) habit: Habit,
}

/// The kinds of foe. They are meant to be different, not one stronger than another.
pub(super) const FOES: [FoeBase; FOE_KINDS as usize] = [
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
pub(super) const BURDENED: u32 = 110;
pub(super) const BURDENED_TWICE: u32 = 160;
/// What armour lets through, but for a Surge.
pub(super) const ARMOUR: f64 = 2.0 / 3.0;
/// The share of its health that a hungry one gets back for striking down a whole party.
const HUNGER: f64 = 0.08;
/// What the blow of a heavy one takes from an action gauge.
pub(super) const WEIGHT: f64 = 0.2;
/// How much harder a vengeful one strikes with its last breath.
pub(super) const VENGEANCE: f64 = 0.5;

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

/// How long a fight goes on as it began, and how long it then takes the blows of the foes to
/// double, over and over. Without this, foes that heal and a party that heals could go on
/// for days, and time away would bring nothing.
pub(super) const PATIENCE_SECS: f64 = 120.0;
pub(super) const DOUBLES_SECS: f64 = 60.0;
/// How much sooner the foes lose patience under each vow the party has taken. What decides a
/// sleep is the Nightmare it cannot get past in time, so a vow has to move that to be felt.
/// Silence and Solitude take something on the way there, which does not move it, so they move
/// it more themselves.
pub(super) const VOW_HASTENS_SECS: [f64; VOWS] = [120.0, 120.0, 30.0, 30.0];
/// How much harder foes strike under Dread, and how much faster they act under Haste.
pub(super) const DREAD_STRIKES: f64 = 1.6;
pub(super) const HASTE_ACTS: f64 = 1.4;

impl Foe {
    fn habit(&self) -> Option<Habit> {
        FOES.get(self.kind as usize).map(|base| base.habit)
    }

    pub(super) fn pace(&self) -> f64 {
        let wound = if self.habit() == Some(Habit::Winds) {
            (0.7 + 0.1 * f64::from(self.actions.min(8))).min(1.4)
        } else {
            1.0
        };
        self.speed * wound
    }
}

impl Game {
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

    pub(super) fn encounter(&mut self, events: &mut Vec<Event>) {
        let depth = f64::from(self.depth - 1);
        let hp = 45.0 * 1.135f64.powf(depth);
        let atk = 9.0 * 1.12f64.powf(depth) * if self.vows[DREAD] { DREAD_STRIKES } else { 1.0 };
        let haste = if self.vows[HASTE] { HASTE_ACTS } else { 1.0 };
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

    pub(super) fn fight(&mut self, events: &mut Vec<Event>) {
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

    pub(super) fn hero_acts(&mut self, hero: usize, events: &mut Vec<Event>) {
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
    pub(super) fn second_art(&mut self, hero: usize, power: f64, events: &mut Vec<Event>) {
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

    pub(super) fn foe_acts(&mut self, foe: usize, events: &mut Vec<Event>) {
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
    pub(super) fn impatience(&self) -> f64 {
        // A save may claim any time.
        let sooner: f64 = (0..VOWS).filter(|&vow| self.vows[vow]).map(|vow| VOW_HASTENS_SECS[vow]).sum();
        ((self.fought - PATIENCE_SECS + sooner) / DOUBLES_SECS).clamp(0.0, 50.0).exp2()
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
    pub(super) fn settle(&mut self, events: &mut Vec<Event>) -> bool {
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

    /// Heals everyone, the fallen included, by a share of their full health.
    pub(super) fn restore(&mut self, share: f64) {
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

    pub(super) fn hurt_foe(&mut self, foe: usize, amount: f64, crit: bool, events: &mut Vec<Event>) {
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
}
