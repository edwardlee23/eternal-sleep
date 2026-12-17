//! The book: whom the party met, what it found, and what there is left to do.

use super::{
    labels::how_it_ended,
    pages::Pages,
    widgets::{LAMP, MOONLIGHT, MUTED, RAISED, text},
};
use crate::{
    app::{Dream, Happened},
    i18n::Tr,
    sim::{BURDENS, Event, FOE_KINDS, GOALS, Game, KEEPSAKE_KINDS, RARITIES, STRATA},
    stage::{FoeArt, KeepsakeArt},
};
use bevy::prelude::*;

/// Tells of a goal or an awakening above the cards for a while.
#[derive(Component, Default)]
pub(super) struct GoalLine {
    left: f32,
    /// What awakenings brought that were not told yet.
    awoke: u64,
    /// How a meeting ended.
    met: Option<Tr>,
}

impl GoalLine {
    pub(super) fn tells(&self) -> bool {
        self.left > 0.0
    }
}

const GOAL_SECS: f32 = 6.0;

/// A picture on a tile. What is not known yet is only a shape.
fn picture(image: &Handle<Image>, known: bool) -> impl Bundle {
    (
        Node {
            width: px(48),
            height: px(48),
            flex_shrink: 0.0,
            padding: UiRect::all(px(5)),
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        BackgroundColor(RAISED),
        children![(
            ImageNode {
                image: image.clone(),
                color: if known { Color::WHITE } else { Color::BLACK },
                ..default()
            },
            Node { width: percent(100), height: percent(100), ..default() },
        )],
    )
}

/// One foe: its picture, what it is, and how often it was met.
fn foe(grid: &mut ChildSpawnerCommands, image: &Handle<Image>, known: bool, name: Tr, count: Tr) {
    grid.spawn(Node { column_gap: px(10), align_items: AlignItems::Center, ..default() }).with_children(
        |row| {
            row.spawn(picture(image, known));
            row.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|words| {
                words.spawn((if known { name } else { Tr::new("foe-none") }, text(15.0, MOONLIGHT)));
                words.spawn((count, text(15.0, MUTED)));
            });
        },
    );
}

pub(super) fn show_foes(panel: &mut ChildSpawnerCommands, game: &Game, art: &FoeArt, upright: bool) {
    let columns = Node {
        display: Display::Grid,
        // Foes on the left and Nightmares on the right, or below them.
        grid_auto_flow: if upright { GridAutoFlow::Row } else { GridAutoFlow::Column },
        grid_template_columns: RepeatedGridTrack::flex(if upright { 1 } else { 2 }, 1.0),
        grid_template_rows: if upright { Vec::new() } else { RepeatedGridTrack::auto(FOE_KINDS as u16) },
        column_gap: px(16),
        row_gap: px(8),
        ..default()
    };
    panel.spawn(columns).with_children(|grid| {
        for kind in 0..FOE_KINDS as usize {
            let count = game.tally.foes[kind];
            let told = Tr::new("book-rested").count("count", count);
            foe(grid, &art.foes[kind], count > 0, Tr::new(format!("foe-{kind}")), told);
        }
        for stratum in 0..STRATA as usize {
            let name = format!("nightmare-{stratum}");
            let name = Tr::new(format!("{name}-art")).message("name", name);
            let count = game.nightmares_rested(stratum);
            let told =
                Tr::new("book-nightmare").count("count", count).count("broken", game.tally.broken[stratum]);
            foe(grid, &art.nightmares[stratum], count > 0, name, told);
        }
    });
    show_burdens(panel, game);
}

pub(super) fn show_finds(panel: &mut ChildSpawnerCommands, game: &Game, art: &KeepsakeArt, upright: bool) {
    for kind in 0..KEEPSAKE_KINDS {
        let known = (0..RARITIES).any(|rarity| game.keepsakes_found(kind, rarity) > 0);
        let row = Node { column_gap: px(12), align_items: AlignItems::Center, ..default() };
        panel.spawn(row).with_children(|row| {
            row.spawn(picture(&art.0[kind as usize], known));
            row.spawn(Node {
                flex_grow: 1.0,
                flex_direction: if upright { FlexDirection::Column } else { FlexDirection::Row },
                ..default()
            })
            .with_children(|words| {
                let name = if known { Tr::new(format!("find-{kind}")) } else { Tr::new("foe-none") };
                let part = |share| Node { flex_grow: share, flex_basis: px(0), ..default() };
                words.spawn((name, text(17.0, MOONLIGHT), if upright { Node::default() } else { part(1.0) }));
                let cells = Node { column_gap: px(8), ..if upright { Node::default() } else { part(3.0) } };
                words.spawn(cells).with_children(|cells| {
                    for rarity in 0..RARITIES {
                        let count = game.keepsakes_found(kind, rarity);
                        let colour = if count > 0 { LAMP } else { MUTED };
                        let cell = Tr::new("book-found")
                            .message("rarity", format!("rarity-{rarity}"))
                            .count("count", count);
                        cells.spawn((cell, text(15.0, colour), part(1.0)));
                    }
                });
            });
        });
    }
}

/// The burdens of the deep, which nobody hears about before meeting the first.
fn show_burdens(panel: &mut ChildSpawnerCommands, game: &Game) {
    if game.tally.burdens == [0; BURDENS] {
        return;
    }
    panel.spawn((Tr::new("burdens-title"), text(20.0, LAMP)));
    panel.spawn((Tr::new("burdens-hint"), text(15.0, MUTED)));
    for (burden, &count) in game.tally.burdens.iter().enumerate() {
        let name = format!("burden-{burden}");
        let does = Tr::new(format!("{name}-does")).message("name", name);
        let told = Tr::new("book-rested").count("count", count);
        panel.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|words| {
            words.spawn((if count > 0 { does } else { Tr::new("foe-none") }, text(15.0, MOONLIGHT)));
            words.spawn((told, text(15.0, MUTED)));
        });
    }
}

/// Whom the party met beside the way, and how often it gave which answer.
pub(super) fn show_meetings(panel: &mut ChildSpawnerCommands, game: &Game) {
    for (kind, [first, second, none]) in game.tally.meetings.iter().copied().enumerate() {
        let known = first + second + none > 0;
        let name = if known { Tr::new(format!("meeting-{kind}")) } else { Tr::new("foe-none") };
        panel.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(|words| {
            words.spawn((name, text(16.0, if known { MOONLIGHT } else { MUTED })));
            if known {
                let told = Tr::new("book-met")
                    .message("first", format!("meeting-{kind}-0"))
                    .message("second", format!("meeting-{kind}-1"))
                    .count("firsts", first)
                    .count("seconds", second)
                    .count("none", none);
                words.spawn((told, text(15.0, MUTED)));
            }
        });
    }
}

/// What a goal asks for.
fn goal(game: &Game, goal: usize) -> Tr {
    Tr::new(format!("goal-{goal}")).count("goal", game.goal(goal).1)
}

pub(super) fn show_goals(panel: &mut ChildSpawnerCommands, game: &Game) {
    panel.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(7), ..default() }).with_children(
        |list| {
            for n in 0..GOALS {
                let (done, all) = game.goal(n);
                let (colour, progress) = if done == all {
                    (LAMP, Tr::new("goal-reached"))
                } else {
                    (MOONLIGHT, Tr::new("goal-progress").count("done", done).count("goal", all))
                };
                let row = Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: px(16),
                    ..default()
                };
                list.spawn(row).with_children(|row| {
                    row.spawn((goal(game, n), text(16.0, colour)));
                    row.spawn((progress, text(16.0, MUTED), Node { flex_shrink: 0.0, ..default() }));
                });
            }
        },
    );
}

/// What is said about these goals, just reached.
pub(super) fn news(game: &Game, goals: &[usize]) -> Tr {
    match goals {
        [one] => Tr::new("goal-told").whole("goal", goal(game, *one)),
        many => Tr::new("goals-told").count("count", many.len() as u64),
    }
}

/// Says once that a goal was reached, or that the dreamer awoke, when no page hides it.
pub(super) fn tell_goals(
    time: Res<Time>,
    pages: Res<Pages>,
    mut dream: ResMut<Dream>,
    mut happened: MessageReader<Happened>,
    line: Single<(&mut GoalLine, &mut Tr, &mut Visibility)>,
) {
    let (mut line, mut words, mut visibility) = line.into_inner();
    for Happened(event) in happened.read() {
        if let Event::Awoke { lucidity } = *event {
            line.awoke += lucidity;
        }
        if let Event::Met { kind, gift, reverie } = *event {
            line.met = Some(how_it_ended(kind, gift, reverie));
        }
    }
    if !pages.is_empty() {
        return;
    }
    // One thing after the other.
    if line.left == 0.0 {
        let new = dream.0.new_goals();
        if line.awoke > 0 {
            *words = Tr::new("awoke").amount("lucidity", std::mem::take(&mut line.awoke) as f64);
            line.left = GOAL_SECS;
        } else if let Some(met) = line.met.take() {
            *words = met;
            line.left = GOAL_SECS;
        } else if !new.is_empty() {
            *words = news(&dream.0, &new);
            line.left = GOAL_SECS;
            for goal in new {
                dream.0.goals_told |= 1 << goal;
            }
        }
    }
    line.left = (line.left - time.delta_secs()).max(0.0);
    visibility.set_if_neq(if line.left > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
}
