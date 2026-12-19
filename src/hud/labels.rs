//! What the interface says about the game, as messages to translate.

use super::{
    FoeLine,
    widgets::{LAMP, MUTED},
};
use crate::{
    app::Dream,
    i18n::Tr,
    settings::Settings,
    sim::{
        AWAKEN_DEPTH, DREAD, Foe, Game, Gift, HASTE, HEROES, Keepsake, LESSON_RANKS, MEMORIES,
        SECOND_ART_PRICE, SILENCE, SOLITUDE, STUCK_SECS, burdens,
    },
};
use bevy::prelude::*;

/// One row of the settings page; its button goes on to the next value, or opens a list of them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Choice {
    Bonds,
    Awakening,
    Language,
    TextSize,
    Motion,
    Talk,
    News,
    Screen,
    Music,
    Effects,
}

impl Choice {
    pub(super) const ALL: [Self; 10] = [
        Self::Bonds,
        Self::Awakening,
        Self::Language,
        Self::Music,
        Self::Effects,
        Self::TextSize,
        Self::Motion,
        Self::Talk,
        Self::News,
        Self::Screen,
    ];
}

/// A text that follows the game.
#[derive(Component, Clone, Copy)]
pub(super) enum Label {
    Stratum,
    Depth,
    /// The vows that hold.
    Vows,
    /// Who the party is facing, and what that one does.
    Foe,
    Reverie,
    Lucidity,
    Level(usize),
    HitPoints(usize),
    BondRank(usize),
    BondCost(usize),
    Surge,
    Awaken,
    Memories,
    Wake,
    Meeting,
    /// One of the two answers to whoever waits.
    Answer(usize),
    Choice(Choice),
}

pub(super) fn version() -> Tr {
    Tr::new("version").text("number", env!("CARGO_PKG_VERSION"))
}

pub(super) fn keepsake(keepsake: &Keepsake) -> Tr {
    Tr::new(format!("keepsake-{}", keepsake.kind))
        .message("rarity", format!("rarity-{}", keepsake.rarity))
        .percent("percent", keepsake.percent())
}

/// Names a foe and tells what it does, or that it is about to.
pub(super) fn facing(game: &Game, foe: &Foe) -> Tr {
    if !foe.boss {
        return Tr::new(format!("foe-{}", foe.kind));
    }
    let stratum = game.stratum();
    if game.gathers(foe) {
        let id = if game.vows[SILENCE] { "nightmare-gathers-silent" } else { "nightmare-gathers" };
        Tr::new(id).message("name", format!("nightmare-{stratum}"))
    } else {
        let line =
            Tr::new(format!("nightmare-{stratum}-art")).message("name", format!("nightmare-{stratum}"));
        let mut carried = burdens(game.depth);
        match (carried.next(), carried.next()) {
            (None, _) => line,
            (Some(one), None) => {
                Tr::new("nightmare-burdened").whole("line", line).message("first", format!("burden-{one}"))
            }
            (Some(one), Some(other)) => Tr::new("nightmare-burdened-twice")
                .whole("line", line)
                .message("first", format!("burden-{one}"))
                .message("second", format!("burden-{other}")),
        }
    }
}

/// The line about the foe keeps its place between two fights, but says nothing, and
/// lights up when a Nightmare gathers itself.
pub(super) fn show_foe(dream: Res<Dream>, line: Single<(&mut Visibility, &mut TextColor), With<FoeLine>>) {
    let (mut visibility, mut colour) = line.into_inner();
    let foe = dream.0.foremost_foe();
    visibility.set_if_neq(if foe.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    colour.set_if_neq(TextColor(if foe.is_some_and(|foe| dream.0.gathers(foe)) { LAMP } else { MUTED }));
}

/// What the next rank of a lesson does and costs, or what all of them do.
pub(super) fn lesson(game: &Game, lesson: usize) -> Tr {
    let ranks = game.lessons[lesson];
    let price = game.lesson_price(lesson);
    let told = Tr::new(format!("lesson-{lesson}"))
        .count("rank", ranks)
        .count("ranks", LESSON_RANKS)
        .count("effect", Game::lesson_effect(lesson, (ranks + 1).min(LESSON_RANKS)))
        .count("price", price.unwrap_or(0));
    if lesson < HEROES { told.message("hero", format!("hero-{lesson}")) } else { told }
}

/// What a hero's second art does, and whether it is used; its price until it is learned.
pub(super) fn second_art(game: &Game, hero: usize) -> Tr {
    let state = match (game.second_learned[hero], game.second_used[hero]) {
        (false, _) => Tr::new("art-price").count("price", SECOND_ART_PRICE),
        (_, true) => Tr::new("art-used"),
        (_, false) => Tr::new("art-rests"),
    };
    Tr::new(format!("art-{hero}")).message("hero", format!("hero-{hero}")).whole("state", state)
}

/// What came of a meeting, or what an answer to it will bring.
pub(super) fn gift(gift: Option<Gift>, reverie: f64) -> Tr {
    let id = match gift {
        None | Some(Gift::Reverie) => "gift-reverie",
        Some(Gift::Surge) => "gift-surge",
        Some(Gift::Health) => "gift-health",
        Some(Gift::Keepsake) => "gift-keepsake",
        Some(Gift::Dare) => "gift-dare",
    };
    Tr::new(id).amount("amount", reverie)
}

/// One of the two answers to a meeting, with what it brings.
pub(super) fn answer(game: &Game, kind: u32, answer: usize) -> Tr {
    let brings = Game::gifts(kind)[answer];
    Tr::new("meeting-answer")
        .message("answer", format!("meeting-{kind}-{answer}"))
        .whole("gift", gift(Some(brings), game.gift_worth(brings)))
}

/// Tells how a meeting ended.
pub(super) fn how_it_ended(kind: u32, ended: Option<Gift>, reverie: f64) -> Tr {
    let id = if ended.is_some() { "meeting-told" } else { "meeting-went-by" };
    Tr::new(id).message("name", format!("meeting-{kind}")).whole("gift", gift(ended, reverie))
}

/// The vows of this sleep, by name.
fn vows(game: &Game) -> Tr {
    let held = |vow: usize| u32::from(game.vows[vow]);
    Tr::new("vows-held")
        .count("silence", held(SILENCE))
        .count("solitude", held(SOLITUDE))
        .count("dread", held(DREAD))
        .count("haste", held(HASTE))
}

/// What a vow does and brings, whether it is taken for the next sleep, and how deep the
/// party ever got with it.
pub(super) fn vow(game: &Game, vow: usize) -> Tr {
    Tr::new(format!("vow-{vow}"))
        .count("gain", Game::vow_gain(vow))
        .count("taken", u32::from(game.next_vows[vow]))
        .count("depth", game.vow_depths[vow])
}

pub(super) fn choice(game: &Game, settings: &Settings, choice: Choice) -> Tr {
    match choice {
        Choice::Bonds => Tr::new("setting-bonds")
            .message("value", if game.tends_bonds { "bonds-themselves" } else { "bonds-by-hand" }),
        Choice::Awakening if !game.can_choose_awakening() => {
            Tr::new("setting-awakening").message("value", "awakening-first")
        }
        Choice::Awakening if game.awakens => Tr::new("setting-awakening")
            .whole("value", Tr::new("awakening-itself").count("hours", (STUCK_SECS / 3600.0) as u64)),
        Choice::Awakening => Tr::new("setting-awakening").message("value", "awakening-by-hand"),
        Choice::Music => Tr::new("setting-music").count("percent", settings.music()),
        Choice::Effects => Tr::new("setting-effects").count("percent", settings.effects()),
        Choice::Language if settings.follows_system() => {
            Tr::new("setting-language-system").message("value", "language-name")
        }
        Choice::Language => Tr::new("setting-language").message("value", "language-name"),
        Choice::TextSize => Tr::new("setting-text-size").count("percent", settings.text_percent()),
        Choice::Motion => Tr::new("setting-motion")
            .message("value", if settings.calm { "motion-calm" } else { "motion-full" }),
        Choice::Talk => {
            Tr::new("setting-talk").message("value", if settings.talks { "talk-on" } else { "talk-off" })
        }
        Choice::News => {
            Tr::new("setting-news").message("value", if settings.news { "news-on" } else { "news-off" })
        }
        Choice::Screen => Tr::new("setting-screen")
            .message("value", if settings.fullscreen { "screen-full" } else { "screen-window" }),
    }
}

pub(super) fn label(game: &Game, settings: &Settings, label: Label) -> Tr {
    match label {
        Label::Choice(of) => choice(game, settings, of),
        Label::Stratum => Tr::new(format!("stratum-{}", game.stratum())),
        Label::Depth if Game::is_boss_depth(game.depth) => Tr::new("depth-boss").count("depth", game.depth),
        Label::Depth => Tr::new("depth").count("depth", game.depth),
        Label::Vows => vows(game),
        Label::Foe => game.foremost_foe().map_or(Tr::new("foe-none"), |foe| facing(game, foe)),
        Label::Reverie => Tr::new("reverie").amount("amount", game.reverie),
        Label::Lucidity => Tr::new("lucidity").amount("amount", game.lucidity as f64),
        Label::Level(h) => Tr::new("level").count("level", game.heroes[h].level),
        Label::HitPoints(h) => {
            Tr::new("hit-points").amount("hp", game.heroes[h].hp.ceil()).amount("max", game.max_hp(h).ceil())
        }
        Label::BondRank(h) => Tr::new("bond-rank").count("rank", game.heroes[h].bond),
        Label::BondCost(h) => Tr::new("bond").amount("cost", game.bond_cost(h)),
        Label::Surge if game.vows[SILENCE] => Tr::new("surge-silent"),
        Label::Surge if game.surge >= 1.0 => Tr::new("surge"),
        Label::Surge => Tr::new("surge-charging").count("percent", (game.surge * 100.0) as u64),
        Label::Awaken if game.awaken_gain() == 0 => Tr::new("awaken-locked").count("depth", AWAKEN_DEPTH),
        Label::Awaken => Tr::new("awaken").amount("amount", game.awaken_gain() as f64),
        Label::Wake if game.ended => Tr::new("wake-again"),
        Label::Wake => Tr::new("wake"),
        Label::Meeting => game.meeting.map_or(Tr::new("foe-none"), |meeting| {
            Tr::new("meeting-waits")
                .message("name", format!("meeting-{}", meeting.kind))
                .count("secs", meeting.left.ceil() as u64)
        }),
        Label::Answer(of) => game.meeting.map_or(Tr::new("foe-none"), |m| answer(game, m.kind, of)),
        Label::Memories => Tr::new("memories").count("found", game.memories).count("total", MEMORIES),
    }
}

pub(super) fn write_labels(
    mut commands: Commands,
    dream: Res<Dream>,
    settings: Res<Settings>,
    mut labels: Query<(Entity, &Label, Option<&mut Tr>)>,
) {
    for (entity, kind, tr) in &mut labels {
        let new = label(&dream.0, &settings, *kind);
        match tr {
            Some(mut tr) => {
                tr.set_if_neq(new);
            }
            None => {
                commands.entity(entity).insert(new);
            }
        }
    }
}
