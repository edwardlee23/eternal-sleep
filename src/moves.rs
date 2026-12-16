//! How everyone moves when they act. A move is a few timed parts, written down as data;
//! the stage plays it and knows nothing of who does what.
//!
//! The rules hurt and heal in the moment of the action. So a move winds up before it, as
//! the gauge fills, and from the action to the blow only a blink passes.

use crate::sim::{Deed, MERCY, REASON, Unit, VALOR, WHIMSY};
use bevy::{math::ops, prelude::*};

/// Seconds before an action in which a figure winds up for it.
pub const WIND_SECS: f32 = 0.3;

/// How a figure holds itself, in heights of the figure and radians. Positive is towards
/// the other side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub lean: f32,
    pub lift: f32,
    /// How far what it holds is turned, and moved forward and up.
    pub turn: f32,
    pub reach: Vec2,
}

impl Pose {
    pub const REST: Self = Self { lean: 0.0, lift: 0.0, turn: 0.0, reach: Vec2::ZERO };

    pub fn lerp(self, to: Self, share: f32) -> Self {
        Self {
            lean: self.lean.lerp(to.lean, share),
            lift: self.lift.lerp(to.lift, share),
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
}

pub const TINTS: [(Tint, [f32; 3]); 4] = [
    (Tint::Steel, [5.0, 6.0, 8.0]),
    (Tint::Spell, [0.8, 6.0, 9.0]),
    (Tint::Lamp, [9.0, 6.0, 1.6]),
    (Tint::Trick, [7.0, 2.0, 8.0]),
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
    /// The ground shakes under the blow.
    pub heavy: bool,
}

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
    Pose { lean, lift, turn, reach: Vec2::new(forward, up) }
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
    heavy: false,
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
    heavy: true,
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
    heavy: false,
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
    heavy: false,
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
    heavy: false,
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
    heavy: false,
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
    heavy: false,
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
    heavy: false,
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
    heavy: false,
};

const BUMP: Move = Move {
    travel: Travel::Forward(0.55),
    wind: Pose::REST,
    strike: pose(0.0, 0.08, 0.0, 0.0, 0.0),
    go: 0.14,
    hold: 0.0,
    back: 0.14,
    tint: Tint::Steel,
    glimpses: &[],
    heavy: false,
};

pub fn of(unit: Unit, deed: Deed) -> &'static Move {
    match (unit, deed) {
        (Unit::Hero(VALOR), Deed::Art) => &CLEAVE,
        (Unit::Hero(VALOR), _) => &CUT,
        (Unit::Hero(REASON), Deed::Art) => &STORM,
        (Unit::Hero(REASON), _) => &BOLT,
        (Unit::Hero(MERCY), Deed::Art) => &BLESSING,
        (Unit::Hero(MERCY), Deed::Heal) => &MEND,
        (Unit::Hero(MERCY), Deed::Blow) => &SPARK,
        (Unit::Hero(WHIMSY), Deed::Art) => &AMBUSH,
        (Unit::Hero(_), _) => &THROW,
        (Unit::Foe(_), _) => &BUMP,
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
        Shape::Rise => {
            let wide = (size * smooth(left * 4.0)).max(0.001);
            Transform::from_translation(Vec3::new(to.x, from.y.lerp(to.y, share), to.z))
                .with_rotation(flat)
                .with_scale(Vec3::new(wide, wide, 1.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{HEROES, MAX_FOES};
    use std::collections::HashSet;

    const DEEDS: [Deed; 3] = [Deed::Blow, Deed::Heal, Deed::Art];

    fn all() -> impl Iterator<Item = &'static Move> {
        (0..HEROES)
            .map(Unit::Hero)
            .chain((0..MAX_FOES).map(Unit::Foe))
            .flat_map(|unit| DEEDS.map(|deed| of(unit, deed)))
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
    fn each_hero_has_moves_of_their_own() {
        let mut seen = HashSet::new();
        for hero in 0..HEROES {
            for deed in [Deed::Blow, Deed::Art] {
                assert!(seen.insert(std::ptr::from_ref(of(Unit::Hero(hero), deed))), "hero {hero}, {deed:?}");
            }
        }
        assert!(seen.insert(std::ptr::from_ref(of(Unit::Hero(MERCY), Deed::Heal))));
    }

    #[test]
    fn what_is_seen_stays_whole_and_goes() {
        let (from, to) = (Vec3::new(2.0, 1.0, 0.0), Vec3::new(-3.0, 1.0, 0.5));
        for glimpse in all().flat_map(|what| what.glimpses) {
            for step in 0..=20 {
                let at = glimpsed(glimpse.shape, glimpse.size, from, to, step as f32 / 20.0);
                assert!(at.is_finite() && at.scale.min_element() > 0.0, "{glimpse:?} at {step}: {at:?}");
            }
            assert!(glimpse.after + glimpse.secs <= 0.8, "{glimpse:?}");
        }
    }
}
