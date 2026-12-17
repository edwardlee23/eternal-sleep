//! How everyone moves when they act. A move is a few timed parts, written down as data;
//! the stage plays it and knows nothing of who does what.
//!
//! The rules hurt and heal in the moment of the action. So a move winds up before it, as
//! the gauge fills, and from the action to the blow only a blink passes.

use crate::sim::{Deed, Game, MERCY, REASON, Unit, VALOR, WHIMSY};
use bevy::{math::ops, prelude::*};

/// Seconds before an action in which a figure winds up for it.
pub const WIND_SECS: f32 = 0.3;

/// How a figure holds itself, in heights of the figure and radians. Positive is towards
/// the other side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub lean: f32,
    pub lift: f32,
    /// How far it has rolled on.
    pub spin: f32,
    /// How far what it holds is turned, and moved forward and up.
    pub turn: f32,
    pub reach: Vec2,
}

impl Pose {
    pub const REST: Self = Self { lean: 0.0, lift: 0.0, spin: 0.0, turn: 0.0, reach: Vec2::ZERO };

    pub fn lerp(self, to: Self, share: f32) -> Self {
        Self {
            lean: self.lean.lerp(to.lean, share),
            lift: self.lift.lerp(to.lift, share),
            spin: self.spin.lerp(to.spin, share),
            turn: self.turn.lerp(to.turn, share),
            reach: self.reach.lerp(to.reach, share),
        }
    }
}

/// Where a move leads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Travel {
    Stays,
    /// A short way forward, whoever it is aimed at.
    Forward(f32),
    /// In front of the target, in a leap of this height.
    Reaches(f32),
    /// Gone from here, and there behind the target.
    Behind,
}

/// The colours of what is seen of an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tint {
    Steel,
    Spell,
    Lamp,
    Trick,
    Claw,
    Thread,
    Stare,
    Water,
    Paper,
}

pub const TINTS: [(Tint, [f32; 3]); 9] = [
    (Tint::Steel, [5.0, 6.0, 8.0]),
    (Tint::Spell, [0.8, 6.0, 9.0]),
    (Tint::Lamp, [9.0, 6.0, 1.6]),
    (Tint::Trick, [7.0, 2.0, 8.0]),
    (Tint::Claw, [8.0, 1.4, 1.2]),
    (Tint::Thread, [1.4, 7.0, 2.2]),
    (Tint::Stare, [3.4, 1.2, 8.0]),
    (Tint::Water, [0.5, 2.4, 6.0]),
    (Tint::Paper, [2.6, 2.4, 2.2]),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    /// Flies from whoever acts to the target.
    Bolt,
    /// The same, turning over and over.
    Knife,
    /// Comes down on the target from above.
    Fall,
    /// A cut across the target.
    Slash,
    /// A ring that spreads on the ground.
    Ring,
    /// A ring that climbs from the feet to the head.
    Rise,
    /// A ring that sinks from the head to the feet.
    Sink,
    /// A line between the two, for a moment.
    Beam,
    /// A wave that runs over the ground and past the target.
    Wave,
    /// A sheet of paper that tumbles to the target.
    Page,
    /// One that tumbles back from there.
    Shred,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum On {
    Doer,
    /// The target, or each of them.
    Target,
    /// The middle of the party.
    Party,
}

/// Something that is seen for a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glimpse {
    pub shape: Shape,
    pub on: On,
    /// Seconds after the action, and how long it lasts.
    pub after: f32,
    pub secs: f32,
    pub size: f32,
}

const fn glimpse(shape: Shape, on: On, after: f32, secs: f32, size: f32) -> Glimpse {
    Glimpse { shape, on, after, secs, size }
}

#[derive(Debug, PartialEq)]
pub struct Move {
    pub travel: Travel,
    /// Held before the action, and in the moment of the blow.
    pub wind: Pose,
    pub strike: Pose,
    /// Seconds to the target, there, and back.
    pub go: f32,
    pub hold: f32,
    pub back: f32,
    pub tint: Tint,
    pub glimpses: &'static [Glimpse],
    /// How it sounds.
    pub family: Family,
    /// The ground shakes under the blow.
    pub heavy: bool,
    /// Faster each time, like the one who does it.
    pub quickens: bool,
    /// Light and colour leave the place for a moment.
    pub drains: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Step,
    Blade,
    Throw,
    Spell,
}

/// What most moves have in common.
const PLAIN: Move = Move {
    travel: Travel::Stays,
    wind: Pose::REST,
    strike: Pose::REST,
    go: 0.1,
    hold: 0.2,
    back: 0.25,
    tint: Tint::Claw,
    glimpses: &[],
    family: Family::Step,
    heavy: false,
    quickens: false,
    drains: false,
};

/// Where a figure is in the middle of a move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// From its place.
    pub away: Vec3,
    pub pose: Pose,
    /// 0 when it is not to be seen.
    pub width: f32,
    pub acting: bool,
}

impl Move {
    pub fn secs(&self) -> f32 {
        self.go + self.hold + self.back
    }

    /// `to` leads from the figure's place to where the move ends up.
    pub fn at(&self, secs: f32, to: Vec3) -> Moment {
        // 0 at home, 1 at the target.
        let there = if secs < self.go {
            smooth(secs / self.go)
        } else {
            1.0 - smooth((secs - self.go - self.hold) / self.back)
        };
        let pose = if secs < self.go {
            self.wind.lerp(self.strike, there)
        } else {
            Pose::REST.lerp(self.strike, there)
        };
        let (away, width) = match self.travel {
            Travel::Behind => (if there < 0.5 { Vec3::ZERO } else { to }, (there * 2.0 - 1.0).abs()),
            Travel::Reaches(leap) => (to * there + Vec3::Y * leap * 4.0 * there * (1.0 - there), 1.0),
            Travel::Stays | Travel::Forward(_) => (to * there, 1.0),
        };
        Moment { away, pose, width, acting: secs < self.go + self.hold }
    }
}

fn smooth(share: f32) -> f32 {
    let x = share.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

const fn pose(lean: f32, lift: f32, turn: f32, forward: f32, up: f32) -> Pose {
    Pose { lean, lift, spin: 0.0, turn, reach: Vec2::new(forward, up) }
}

/// A step up to the target and a cut with the sword.
const CUT: Move = Move {
    travel: Travel::Reaches(0.15),
    wind: pose(-0.14, 0.0, -0.7, 0.0, 0.08),
    strike: pose(0.20, 0.0, 1.7, 0.45, 0.0),
    go: 0.12,
    hold: 0.14,
    back: 0.24,
    tint: Tint::Steel,
    glimpses: &[glimpse(Shape::Slash, On::Target, 0.08, 0.18, 1.0)],
    family: Family::Blade,
    ..PLAIN
};

/// A short cut behind the shield of his own light.
const STAND: Move = Move {
    travel: Travel::Reaches(0.0),
    wind: pose(-0.08, -0.05, 0.3, 0.10, 0.10),
    strike: pose(0.08, -0.03, 0.9, 0.35, 0.05),
    go: 0.12,
    hold: 0.30,
    back: 0.28,
    tint: Tint::Steel,
    glimpses: &[
        glimpse(Shape::Slash, On::Target, 0.08, 0.16, 0.7),
        glimpse(Shape::Rise, On::Doer, 0.04, 0.50, 0.7),
        glimpse(Shape::Rise, On::Doer, 0.18, 0.50, 0.7),
    ],
    family: Family::Blade,
    ..PLAIN
};

/// A leap that comes down sword first.
const CLEAVE: Move = Move {
    travel: Travel::Reaches(1.5),
    wind: pose(-0.22, -0.06, -1.1, 0.0, 0.14),
    strike: pose(0.34, -0.04, 2.1, 0.45, -0.05),
    go: 0.22,
    hold: 0.22,
    back: 0.30,
    tint: Tint::Steel,
    glimpses: &[
        glimpse(Shape::Slash, On::Target, 0.16, 0.24, 1.35),
        glimpse(Shape::Ring, On::Target, 0.20, 0.34, 1.7),
    ],
    family: Family::Blade,
    heavy: true,
    ..PLAIN
};

const BOLT: Move = Move {
    travel: Travel::Stays,
    wind: pose(-0.08, 0.0, -0.2, 0.0, 0.14),
    strike: pose(0.10, 0.0, 0.6, 0.12, 0.06),
    go: 0.08,
    hold: 0.20,
    back: 0.22,
    tint: Tint::Spell,
    glimpses: &[glimpse(Shape::Bolt, On::Target, 0.0, 0.13, 1.0)],
    family: Family::Spell,
    ..PLAIN
};

/// A circle of light, and a bolt out of the dark on every foe.
const STORM: Move = Move {
    travel: Travel::Stays,
    wind: pose(-0.04, 0.05, 0.0, 0.10, 0.20),
    strike: pose(0.0, 0.14, 0.0, 0.10, 0.30),
    go: 0.10,
    hold: 0.42,
    back: 0.26,
    tint: Tint::Spell,
    glimpses: &[
        glimpse(Shape::Ring, On::Doer, 0.0, 0.50, 1.1),
        glimpse(Shape::Fall, On::Target, 0.0, 0.16, 1.5),
        glimpse(Shape::Ring, On::Target, 0.14, 0.30, 0.9),
    ],
    family: Family::Spell,
    ..PLAIN
};

/// The staff points at one of them, and that is where all of it goes.
const LANCE: Move = Move {
    travel: Travel::Stays,
    wind: pose(-0.12, 0.0, -0.6, -0.05, 0.10),
    strike: pose(0.16, 0.0, 1.2, 0.40, 0.05),
    go: 0.08,
    hold: 0.36,
    back: 0.28,
    tint: Tint::Spell,
    glimpses: &[
        glimpse(Shape::Beam, On::Target, 0.0, 0.40, 2.6),
        glimpse(Shape::Ring, On::Target, 0.06, 0.36, 1.5),
        glimpse(Shape::Ring, On::Doer, 0.0, 0.30, 0.8),
    ],
    family: Family::Spell,
    ..PLAIN
};

const SPARK: Move = Move {
    travel: Travel::Stays,
    wind: pose(-0.08, 0.0, -0.3, 0.0, 0.10),
    strike: pose(0.12, 0.0, 0.5, 0.35, 0.10),
    go: 0.08,
    hold: 0.16,
    back: 0.22,
    tint: Tint::Lamp,
    glimpses: &[glimpse(Shape::Bolt, On::Target, 0.0, 0.15, 0.7)],
    family: Family::Spell,
    ..PLAIN
};

/// The lamp goes up, and light climbs around the one who is healed.
const MEND: Move = Move {
    travel: Travel::Stays,
    wind: pose(0.0, 0.0, 0.0, 0.0, 0.16),
    strike: pose(0.0, 0.04, 0.0, 0.0, 0.40),
    go: 0.10,
    hold: 0.36,
    back: 0.26,
    tint: Tint::Lamp,
    glimpses: &[
        glimpse(Shape::Rise, On::Target, 0.0, 0.50, 0.62),
        glimpse(Shape::Rise, On::Target, 0.14, 0.50, 0.62),
    ],
    family: Family::Spell,
    ..PLAIN
};

/// The lamp is swung, and embers rain on every foe.
const EMBER: Move = Move {
    travel: Travel::Stays,
    wind: pose(-0.10, 0.04, -0.8, -0.1, 0.30),
    strike: pose(0.16, 0.08, 1.0, 0.35, 0.20),
    go: 0.12,
    hold: 0.40,
    back: 0.30,
    tint: Tint::Lamp,
    glimpses: &[
        glimpse(Shape::Fall, On::Target, 0.0, 0.22, 0.9),
        glimpse(Shape::Fall, On::Target, 0.12, 0.22, 0.6),
        glimpse(Shape::Ring, On::Target, 0.20, 0.34, 0.8),
    ],
    family: Family::Spell,
    ..PLAIN
};

const BLESSING: Move = Move {
    travel: Travel::Stays,
    wind: pose(0.0, 0.04, 0.0, -0.1, 0.22),
    strike: pose(0.0, 0.18, 0.0, -0.1, 0.50),
    go: 0.12,
    hold: 0.50,
    back: 0.30,
    tint: Tint::Lamp,
    glimpses: &[
        glimpse(Shape::Ring, On::Party, 0.0, 0.60, 2.5),
        glimpse(Shape::Rise, On::Target, 0.10, 0.55, 0.62),
    ],
    family: Family::Spell,
    ..PLAIN
};

const THROW: Move = Move {
    travel: Travel::Forward(0.25),
    wind: pose(-0.18, 0.0, -0.8, 0.0, 0.12),
    strike: pose(0.22, 0.06, 1.2, 0.10, 0.08),
    go: 0.07,
    hold: 0.12,
    back: 0.18,
    tint: Tint::Trick,
    glimpses: &[glimpse(Shape::Knife, On::Target, 0.0, 0.14, 1.0)],
    family: Family::Throw,
    ..PLAIN
};

/// Gone, and behind the target.
const AMBUSH: Move = Move {
    travel: Travel::Behind,
    wind: pose(-0.10, -0.06, -0.5, 0.0, 0.0),
    strike: pose(-0.22, 0.05, -1.3, 0.0, 0.10),
    go: 0.16,
    hold: 0.24,
    back: 0.28,
    tint: Tint::Trick,
    glimpses: &[
        glimpse(Shape::Ring, On::Doer, 0.0, 0.22, 0.7),
        glimpse(Shape::Slash, On::Target, 0.10, 0.20, 1.0),
        glimpse(Shape::Slash, On::Target, 0.18, 0.20, 1.2),
    ],
    family: Family::Blade,
    ..PLAIN
};

/// A hop, and a handful of knives for all of them, who lose their place.
const PRANK: Move = Move {
    travel: Travel::Forward(0.7),
    wind: pose(-0.18, -0.04, -1.0, 0.0, 0.10),
    strike: pose(0.10, 0.26, 2.4, 0.30, 0.10),
    go: 0.10,
    hold: 0.26,
    back: 0.26,
    tint: Tint::Trick,
    glimpses: &[
        glimpse(Shape::Knife, On::Target, 0.0, 0.18, 0.8),
        glimpse(Shape::Sink, On::Target, 0.14, 0.50, 0.62),
    ],
    family: Family::Throw,
    ..PLAIN
};

/// Shellback: shell first.
const RAM: Move = Move {
    travel: Travel::Reaches(0.0),
    wind: pose(-0.20, 0.0, 0.0, 0.0, 0.0),
    strike: pose(0.42, 0.0, 0.0, 0.0, 0.0),
    go: 0.13,
    hold: 0.10,
    back: 0.34,
    glimpses: &[glimpse(Shape::Ring, On::Target, 0.10, 0.22, 0.7)],
    ..PLAIN
};

/// Flutter: up, and down on the target.
const SWOOP: Move = Move {
    travel: Travel::Reaches(1.1),
    wind: pose(-0.25, 0.22, 0.0, 0.0, 0.0),
    strike: pose(0.55, 0.10, 0.0, 0.0, 0.0),
    go: 0.20,
    hold: 0.06,
    back: 0.26,
    glimpses: &[glimpse(Shape::Slash, On::Target, 0.12, 0.14, 0.7)],
    family: Family::Throw,
    ..PLAIN
};

/// Cogwheel: there and back on its teeth.
const ROLL: Move = Move {
    travel: Travel::Reaches(0.0),
    wind: Pose { spin: -0.9, ..Pose::REST },
    strike: Pose { spin: 9.4, ..Pose::REST },
    go: 0.20,
    hold: 0.04,
    back: 0.40,
    glimpses: &[glimpse(Shape::Slash, On::Target, 0.14, 0.14, 0.7)],
    quickens: true,
    ..PLAIN
};

/// Mender: a needle when it fights, a thread when it mends.
const NEEDLE: Move = Move {
    wind: pose(-0.16, 0.0, 0.0, 0.0, 0.0),
    strike: pose(0.18, 0.05, 0.0, 0.0, 0.0),
    tint: Tint::Thread,
    glimpses: &[glimpse(Shape::Knife, On::Target, 0.0, 0.14, 0.7)],
    family: Family::Throw,
    ..PLAIN
};

const STITCH: Move = Move {
    wind: pose(0.0, 0.05, 0.0, 0.0, 0.0),
    strike: pose(0.0, 0.16, 0.0, 0.0, 0.0),
    hold: 0.34,
    tint: Tint::Thread,
    glimpses: &[
        glimpse(Shape::Beam, On::Target, 0.0, 0.42, 0.4),
        glimpse(Shape::Rise, On::Target, 0.06, 0.50, 0.62),
        glimpse(Shape::Rise, On::Target, 0.20, 0.50, 0.62),
    ],
    family: Family::Spell,
    ..PLAIN
};

/// Gaze: a look that weighs the struck one down.
const STARE: Move = Move {
    wind: pose(0.0, 0.10, 0.0, 0.0, 0.0),
    strike: pose(0.12, 0.10, 0.0, 0.0, 0.0),
    hold: 0.24,
    tint: Tint::Stare,
    glimpses: &[
        glimpse(Shape::Beam, On::Target, 0.0, 0.26, 1.0),
        glimpse(Shape::Sink, On::Target, 0.06, 0.60, 0.62),
    ],
    family: Family::Spell,
    ..PLAIN
};

/// What every Nightmare does between its arts.
const MAUL: Move = Move {
    travel: Travel::Forward(1.1),
    wind: pose(-0.10, 0.0, 0.0, 0.0, 0.0),
    strike: pose(0.20, 0.0, 0.0, 0.0, 0.0),
    go: 0.12,
    hold: 0.12,
    back: 0.34,
    glimpses: &[glimpse(Shape::Slash, On::Target, 0.06, 0.18, 1.0)],
    family: Family::Blade,
    ..PLAIN
};

/// The Undertow: a wave over everyone.
const FLOOD: Move = Move {
    wind: pose(-0.12, -0.10, 0.0, 0.0, 0.0),
    strike: pose(0.22, 0.10, 0.0, 0.0, 0.0),
    go: 0.12,
    hold: 0.36,
    back: 0.36,
    tint: Tint::Water,
    glimpses: &[
        glimpse(Shape::Wave, On::Party, 0.00, 0.48, 1.6),
        glimpse(Shape::Wave, On::Party, 0.08, 0.50, 1.2),
        glimpse(Shape::Wave, On::Party, 0.16, 0.52, 0.8),
    ],
    family: Family::Spell,
    heavy: true,
    ..PLAIN
};

/// The Librarian: pages over everyone, who lose their place.
const LECTURE: Move = Move {
    wind: pose(0.0, 0.04, 0.0, 0.0, 0.0),
    strike: pose(0.06, 0.12, 0.0, 0.0, 0.0),
    hold: 0.40,
    back: 0.30,
    tint: Tint::Paper,
    glimpses: &[
        glimpse(Shape::Page, On::Target, 0.00, 0.26, 1.0),
        glimpse(Shape::Page, On::Target, 0.10, 0.30, 0.8),
        glimpse(Shape::Sink, On::Target, 0.16, 0.50, 0.62),
    ],
    family: Family::Spell,
    ..PLAIN
};

/// The Pendulum: the whole weight of it, on one.
const TOLL: Move = Move {
    travel: Travel::Reaches(0.5),
    wind: pose(-0.40, 0.10, 0.0, 0.0, 0.0),
    strike: pose(0.40, 0.0, 0.0, 0.0, 0.0),
    go: 0.20,
    hold: 0.14,
    back: 0.50,
    glimpses: &[
        glimpse(Shape::Slash, On::Target, 0.12, 0.24, 1.35),
        glimpse(Shape::Ring, On::Target, 0.18, 0.34, 1.7),
    ],
    family: Family::Blade,
    heavy: true,
    ..PLAIN
};

/// The Paper Tide: cuts for all, and what it cut off flies back to it.
const SHRED: Move = Move {
    wind: pose(-0.14, 0.06, 0.0, 0.0, 0.0),
    strike: pose(0.18, 0.16, 0.0, 0.0, 0.0),
    hold: 0.46,
    back: 0.30,
    tint: Tint::Paper,
    glimpses: &[
        glimpse(Shape::Page, On::Target, 0.00, 0.18, 0.7),
        glimpse(Shape::Slash, On::Target, 0.12, 0.20, 0.8),
        glimpse(Shape::Shred, On::Target, 0.26, 0.42, 0.6),
    ],
    family: Family::Throw,
    ..PLAIN
};

/// The Quiet One: for a moment there is nothing.
const HUSH: Move = Move {
    wind: pose(0.0, 0.03, 0.0, 0.0, 0.0),
    strike: pose(0.0, 0.10, 0.0, 0.0, 0.0),
    hold: 0.60,
    back: 0.40,
    tint: Tint::Stare,
    glimpses: &[glimpse(Shape::Sink, On::Target, 0.0, 0.70, 0.75)],
    family: Family::Spell,
    drains: true,
    ..PLAIN
};

/// Who acts, as far as it matters for how it looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Who {
    Hero(usize),
    /// By kind, and by stratum.
    Foe(u32),
    Nightmare(u32),
}

impl Who {
    pub fn of(game: &Game, unit: Unit) -> Self {
        match unit {
            Unit::Hero(hero) => Self::Hero(hero),
            Unit::Foe(foe) => match game.foes.get(foe) {
                Some(foe) if foe.boss => Self::Nightmare(game.stratum()),
                foe => Self::Foe(foe.map_or(0, |f| f.kind)),
            },
        }
    }
}

pub fn of(who: Who, deed: Deed) -> &'static Move {
    match (who, deed) {
        (Who::Hero(VALOR), Deed::SecondArt) => &STAND,
        (Who::Hero(REASON), Deed::SecondArt) => &LANCE,
        (Who::Hero(MERCY), Deed::SecondArt) => &EMBER,
        (Who::Hero(_), Deed::SecondArt) => &PRANK,
        (Who::Hero(VALOR), Deed::Art) => &CLEAVE,
        (Who::Hero(VALOR), _) => &CUT,
        (Who::Hero(REASON), Deed::Art) => &STORM,
        (Who::Hero(REASON), _) => &BOLT,
        (Who::Hero(MERCY), Deed::Art) => &BLESSING,
        (Who::Hero(MERCY), Deed::Heal) => &MEND,
        (Who::Hero(MERCY), Deed::Blow) => &SPARK,
        (Who::Hero(WHIMSY), Deed::Art) => &AMBUSH,
        (Who::Hero(_), _) => &THROW,
        (Who::Foe(_), Deed::Heal) => &STITCH,
        (Who::Foe(0), _) => &RAM,
        (Who::Foe(1), _) => &SWOOP,
        (Who::Foe(2), _) => &ROLL,
        (Who::Foe(3), _) => &NEEDLE,
        (Who::Foe(_), _) => &STARE,
        (Who::Nightmare(0), Deed::Art) => &FLOOD,
        (Who::Nightmare(1), Deed::Art) => &LECTURE,
        (Who::Nightmare(2), Deed::Art) => &TOLL,
        (Who::Nightmare(3), Deed::Art) => &SHRED,
        (Who::Nightmare(_), Deed::Art) => &HUSH,
        (Who::Nightmare(_), _) => &MAUL,
    }
}

/// Something seen, `share` of the way through its time, from 0 to 1.
pub fn glimpsed(shape: Shape, size: f32, from: Vec3, to: Vec3, share: f32) -> Transform {
    let left = 1.0 - share;
    let flat = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    match shape {
        Shape::Bolt | Shape::Fall => {
            let way = (to - from).normalize_or(Vec3::NEG_X);
            let thick = 0.13 * size;
            Transform::from_translation(from.lerp(to, share))
                .with_rotation(Quat::from_rotation_arc(Vec3::X, way))
                .with_scale(Vec3::new(0.75 * size, thick, thick))
        }
        Shape::Knife => Transform::from_translation(from.lerp(to, share))
            .with_rotation(Quat::from_rotation_z(share * 14.0))
            .with_scale(Vec3::new(0.5, 0.11, 0.05) * size),
        Shape::Slash => {
            // It opens fast and closes slowly.
            let open = ops::sin(ops::sqrt(share) * std::f32::consts::PI);
            Transform::from_translation(to + Vec3::new(0.0, -0.2, 0.35))
                .with_rotation(Quat::from_rotation_z(0.9 - share * 1.5))
                .with_scale(Vec3::new(size, size * open, 1.0).max(Vec3::splat(0.001)))
        }
        Shape::Ring => {
            let wide = size * (0.25 + 0.75 * ops::sqrt(share));
            // The floor covers it up at the end.
            let height = 0.05 - 0.09 * smooth((share - 0.7) / 0.3);
            Transform::from_translation(Vec3::new(to.x, height, to.z))
                .with_rotation(flat)
                .with_scale(Vec3::new(wide, wide, 1.0))
        }
        Shape::Rise | Shape::Sink => {
            let wide = (size * smooth(left * 4.0)).max(0.001);
            Transform::from_translation(Vec3::new(to.x, from.y.lerp(to.y, share), to.z))
                .with_rotation(flat)
                .with_scale(Vec3::new(wide, wide, 1.0))
        }
        Shape::Beam => {
            let thick = (0.16 * size * ops::sin(ops::sqrt(share) * std::f32::consts::PI)).max(0.001);
            Transform::from_translation((from + to) / 2.0)
                .with_rotation(Quat::from_rotation_arc(Vec3::X, (to - from).normalize_or(Vec3::X)))
                .with_scale(Vec3::new(from.distance(to).max(0.001), thick, thick))
        }
        Shape::Wave => {
            let high = (size * ops::sin(share * std::f32::consts::PI)).max(0.001);
            Transform::from_translation(Vec3::new(from.x.lerp(to.x, share), -0.1, to.z + 0.5))
                .with_rotation(Quat::from_rotation_y(0.35))
                .with_scale(Vec3::new(0.9 * size, high, 1.0))
        }
        Shape::Page | Shape::Shred => {
            let drift = ops::sin(share * std::f32::consts::PI);
            Transform::from_translation(from.lerp(to, share) + Vec3::Y * drift * 0.7)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, share * 9.0, share * 6.0, share * 4.0))
                .with_scale(Vec3::new(0.34, 0.44, 1.0) * size)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{FOE_KINDS, HEROES, STRATA};
    use std::collections::HashSet;

    const DEEDS: [Deed; 4] = [Deed::Blow, Deed::Heal, Deed::Art, Deed::SecondArt];

    fn all() -> impl Iterator<Item = &'static Move> {
        (0..HEROES)
            .map(Who::Hero)
            .chain((0..FOE_KINDS).map(Who::Foe))
            .chain((0..STRATA).map(Who::Nightmare))
            .flat_map(|who| DEEDS.map(|deed| of(who, deed)))
    }

    #[test]
    fn every_move_leads_to_the_target_and_back() {
        let to = Vec3::new(-4.0, 0.0, 1.0);
        for what in all() {
            let start = what.at(0.0, to);
            assert_eq!((start.away, start.pose, start.width), (Vec3::ZERO, what.wind, 1.0), "{what:?}");
            let blow = what.at(what.go, to);
            assert!(
                blow.pose == what.strike && blow.width == 1.0 && blow.away.distance(to) < 0.01,
                "{what:?}"
            );
            let end = what.at(what.secs(), to);
            assert_eq!((end.away, end.pose, end.width), (Vec3::ZERO, Pose::REST, 1.0), "{what:?}");
            // The rules have already dealt the blow.
            assert!(what.go <= 0.25, "{what:?}");
        }
    }

    #[test]
    fn nobody_shares_a_move() {
        let arts = (0..HEROES).map(Who::Hero).chain((0..STRATA).map(Who::Nightmare)).map(|w| (w, Deed::Art));
        let blows = (0..HEROES).map(Who::Hero).chain((0..FOE_KINDS).map(Who::Foe)).map(|w| (w, Deed::Blow));
        let others =
            [(Who::Hero(MERCY), Deed::Heal), (Who::Foe(3), Deed::Heal), (Who::Nightmare(0), Deed::Blow)];
        let mut seen = HashSet::new();
        let second = (0..HEROES).map(|h| (Who::Hero(h), Deed::SecondArt));
        for (who, deed) in arts.chain(second).chain(blows).chain(others) {
            let what = of(who, deed);
            assert!(seen.insert(std::ptr::from_ref(what)), "{who:?}, {deed:?}");
            assert!(!what.glimpses.is_empty(), "{who:?}, {deed:?}");
        }
    }

    #[test]
    fn what_is_seen_stays_whole_and_goes() {
        let (from, to) = (Vec3::new(2.0, 1.0, 0.0), Vec3::new(-3.0, 1.0, 0.5));
        for glimpse in all().flat_map(|what| what.glimpses) {
            for step in 0..=20 {
                let at = glimpsed(glimpse.shape, glimpse.size, from, to, step as f32 / 20.0);
                assert!(at.is_finite() && at.scale.min_element() > 0.0, "{glimpse:?} at {step}: {at:?}");
            }
            assert!(glimpse.after + glimpse.secs <= 0.85, "{glimpse:?}");
        }
    }
}
