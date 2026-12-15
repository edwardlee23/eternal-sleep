//! The interface: status, the party's cards, floating numbers and story pages.

use crate::{
    app::{Dream, Happened},
    i18n::{Locale, Tr, short_number},
    sim::{AWAKEN_DEPTH, Event, Game, Journal, MEMORIES, Phase, Unit},
    stage::{Actor, Portraits},
};
use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button},
};
use std::collections::VecDeque;

const INK: Color = Color::srgba(0.035, 0.035, 0.085, 0.86);
const RAISED: Color = Color::srgb(0.13, 0.13, 0.25);
const HOVERED: Color = Color::srgb(0.20, 0.20, 0.36);
const PRESSED: Color = Color::srgb(0.30, 0.27, 0.42);
const LINE: Color = Color::srgb(0.36, 0.36, 0.56);
const MOONLIGHT: Color = Color::srgb(0.93, 0.92, 0.86);
const MUTED: Color = Color::srgb(0.66, 0.66, 0.80);
const LAMP: Color = Color::srgb(1.00, 0.80, 0.42);
const HEALTH: Color = Color::srgb(0.47, 0.80, 0.62);
const GAUGE: Color = Color::srgb(0.55, 0.66, 0.95);

pub fn plugin(app: &mut App) {
    app.add_systems(PostStartup, build).add_observer(activate).add_systems(
        Update,
        (
            press_keys,
            fit_window,
            enable_buttons,
            paint_buttons,
            fill_bars,
            write_labels,
            show_page,
            spawn_numbers,
            float_numbers,
        )
            .chain(),
    );
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum Action {
    Bond(usize),
    Surge,
    AskAwaken,
    Awaken,
    Memories,
    Language,
    TurnPage,
}

/// A text that follows the game.
#[derive(Component, Clone, Copy)]
enum Label {
    Stratum,
    Depth,
    Reverie,
    Lucidity,
    Level(usize),
    HitPoints(usize),
    BondRank(usize),
    BondCost(usize),
    Surge,
    Awaken,
    Memories,
}

#[derive(Component, Clone, Copy)]
enum Bar {
    Health(usize),
    Gauge(usize),
    Surge,
}

/// Something about the save that the player has to know.
#[derive(Clone, Copy, Debug)]
pub enum Notice {
    /// Progress is not being written.
    NotSaving,
    /// The save was unusable and is kept under another name.
    SetAside,
    /// Another copy of the game is running.
    AlreadyOpen,
}

/// A page of story, shown over the game until it is turned.
#[derive(Clone, Debug)]
pub struct Page {
    title: Tr,
    lines: Vec<Tr>,
    confirm: Option<(Tr, Action)>,
    /// What a journal page tells, so that the next gap can be added to it.
    journal: Option<Journal>,
}

impl Page {
    pub fn new(title: &'static str, lines: impl IntoIterator<Item = Tr>) -> Self {
        Self { title: Tr::new(title), lines: lines.into_iter().collect(), confirm: None, journal: None }
    }

    pub fn notice(notice: Notice) -> Self {
        Self::new(
            "notice-title",
            [match notice {
                Notice::NotSaving => Tr::new("notice-not-saving"),
                Notice::SetAside => Tr::new("notice-set-aside"),
                Notice::AlreadyOpen => Tr::new("notice-already-open"),
            }],
        )
    }

    pub fn memory(index: u32) -> Self {
        Self {
            title: Tr::new(format!("memory-{index}-title")),
            lines: vec![Tr::new(format!("memory-{index}-text"))],
            confirm: None,
            journal: None,
        }
    }

    pub fn journal(journal: &Journal) -> Self {
        let minutes = (journal.secs / 60.0) as u64;
        let mut lines = vec![
            Tr::new("journal-time").count("hours", minutes / 60).count("minutes", minutes % 60),
            Tr::new("journal-depth").count("from", journal.from_depth).count("to", journal.to_depth),
            Tr::new("journal-victories").count("count", journal.victories),
            Tr::new("journal-falls").count("count", journal.falls),
            Tr::new("journal-gains").amount("reverie", journal.reverie).count("levels", journal.levels),
        ];
        if journal.memories > 0 {
            lines.push(Tr::new("memory-found"));
        }
        Self { journal: Some(*journal), ..Self::new("journal-title", lines) }
    }

    fn awaken(gain: u64) -> Self {
        Self {
            confirm: Some((Tr::new("awaken").amount("amount", gain as f64), Action::Awaken)),
            ..Self::new(
                "awaken-title",
                [Tr::new("awaken-text").amount("amount", gain as f64), Tr::new("awaken-hint")],
            )
        }
    }
}

/// Pages waiting to be read; the first one is on screen.
#[derive(Resource, Default)]
pub struct Pages(VecDeque<Page>);

impl Pages {
    pub fn push(&mut self, page: Page) {
        self.0.push_back(page);
    }

    /// Tells about time away: in the journal still waiting to be read, if there is one.
    pub fn tell(&mut self, journal: &Journal) {
        for page in &mut self.0 {
            if let Some(mut whole) = page.journal {
                whole.extend(journal);
                *page = Page::journal(&whole);
                return;
            }
        }
        self.push(Page::journal(journal));
    }

    /// Puts the page on screen away.
    pub fn turn(&mut self) {
        self.0.pop_front();
    }
}

#[cfg(test)]
impl Pages {
    pub fn waiting(&self) -> usize {
        self.0.len()
    }

    pub fn unread_journal(&self) -> Option<Journal> {
        self.0.iter().find_map(|p| p.journal)
    }
}

#[derive(Component)]
struct PageRoot;

#[derive(Component)]
struct FloatingNumber {
    above: Unit,
    place: usize,
    from: Vec3,
    age: f32,
}

/// Seconds a number floats, and how far it rises in that time.
const NUMBER_SECS: f32 = 0.95;
const NUMBER_RISE: f32 = 0.95;
/// Seconds until a number has risen far enough for another to start below it.
const NUMBER_CLEARS: f32 = 0.32;
/// Places side by side above a figure, the favourite first.
const NUMBER_PLACES: [f32; 3] = [0.0, -0.62, 0.62];

/// The first place whose last number is out of the way, or else the one that
/// will be soonest. Takes the place and age of the numbers above one figure.
fn free_place(floating: impl Iterator<Item = (usize, f32)>) -> usize {
    let mut youngest = [f32::INFINITY; NUMBER_PLACES.len()];
    for (place, age) in floating {
        youngest[place] = youngest[place].min(age);
    }
    youngest.iter().position(|&age| age >= NUMBER_CLEARS).unwrap_or_else(|| {
        (0..youngest.len()).max_by(|&a, &b| youngest[a].total_cmp(&youngest[b])).unwrap_or(0)
    })
}

fn text(size: f32, colour: Color) -> impl Bundle {
    (TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(colour))
}

fn button(action: Action, width: Val, size: f32, label: impl Bundle) -> impl Bundle {
    (
        action,
        Button,
        Hovered::default(),
        Node {
            width,
            min_height: px(34),
            padding: UiRect::axes(px(12), px(5)),
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(6)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(RAISED),
        BorderColor::all(LINE),
        children![(label, text(size, MOONLIGHT))],
    )
}

fn bar(kind: Bar, height: f32, colour: Color) -> impl Bundle {
    (
        Node {
            width: percent(100),
            height: px(height),
            border_radius: BorderRadius::all(px(3)),
            ..default()
        },
        BackgroundColor(Color::srgb(0.09, 0.09, 0.17)),
        children![(
            kind,
            Node {
                width: percent(0),
                height: percent(100),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(colour),
        )],
    )
}

fn panel() -> (BackgroundColor, BorderColor) {
    (BackgroundColor(INK), BorderColor::all(LINE))
}

fn build(mut commands: Commands, portraits: Res<Portraits>) {
    commands
        .spawn((
            Node {
                width: percent(100),
                height: percent(100),
                padding: UiRect::all(px(16)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Start,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|top| {
                top.spawn((
                    Node { flex_direction: FlexDirection::Column, ..default() },
                    children![
                        (Label::Stratum, text(32.0, MOONLIGHT), TextShadow::default()),
                        (Label::Depth, text(19.0, MUTED), TextShadow::default()),
                    ],
                ));
                top.spawn(Node { column_gap: px(18), align_items: AlignItems::Center, ..default() })
                    .with_children(|right| {
                        right.spawn((Label::Reverie, text(21.0, LAMP), TextShadow::default()));
                        right.spawn((Label::Lucidity, text(21.0, MOONLIGHT), TextShadow::default()));
                        right.spawn(button(Action::Memories, auto(), 16.0, Label::Memories));
                        right.spawn(button(Action::Language, auto(), 16.0, Tr::new("language-name")));
                    });
            });

            root.spawn((
                Node { column_gap: px(10), align_items: AlignItems::Stretch, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|bottom| {
                for (hero, portrait) in portraits.0.iter().enumerate() {
                    hero_card(bottom, hero, portrait.clone());
                }
                bottom
                    .spawn((
                        Node {
                            width: px(212),
                            padding: UiRect::all(px(12)),
                            border: UiRect::all(px(1)),
                            border_radius: BorderRadius::all(px(8)),
                            flex_direction: FlexDirection::Column,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        panel(),
                    ))
                    .with_children(|side| {
                        side.spawn(button(Action::Surge, percent(100), 20.0, Label::Surge));
                        side.spawn(bar(Bar::Surge, 6.0, LAMP));
                        side.spawn(button(Action::AskAwaken, percent(100), 16.0, Label::Awaken));
                    });
            });
        });
}

fn hero_card(parent: &mut ChildSpawnerCommands, hero: usize, portrait: Handle<Image>) {
    parent
        .spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                padding: UiRect::all(px(12)),
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(8)),
                flex_direction: FlexDirection::Column,
                row_gap: px(6),
                ..default()
            },
            panel(),
        ))
        .with_children(|card| {
            card.spawn(Node { column_gap: px(10), align_items: AlignItems::Center, ..default() })
                .with_children(|head| {
                    head.spawn((
                        ImageNode {
                            image: portrait,
                            rect: Some(Rect::new(1.0, 0.0, 15.0, 12.0)),
                            ..default()
                        },
                        Node { width: px(56), height: px(48), ..default() },
                    ));
                    head.spawn(Node { flex_direction: FlexDirection::Column, ..default() }).with_children(
                        |names| {
                            names.spawn((Tr::new(format!("hero-{hero}")), text(21.0, MOONLIGHT)));
                            names.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
                                row.spawn((Label::Level(hero), text(15.0, MUTED)));
                                row.spawn((Label::BondRank(hero), text(15.0, MUTED)));
                            });
                        },
                    );
                });
            card.spawn((Label::HitPoints(hero), text(15.0, MOONLIGHT)));
            card.spawn(bar(Bar::Health(hero), 8.0, HEALTH));
            card.spawn(bar(Bar::Gauge(hero), 4.0, GAUGE));
            card.spawn(button(Action::Bond(hero), percent(100), 16.0, Label::BondCost(hero)));
        });
}

fn activate(activated: On<Activate>, actions: Query<&Action>, mut commands: Commands) {
    if let Ok(&action) = actions.get(activated.entity) {
        commands.run_system_cached_with(perform, action);
    }
}

fn perform(
    In(action): In<Action>,
    mut dream: ResMut<Dream>,
    mut pages: ResMut<Pages>,
    mut locale: ResMut<Locale>,
    mut happened: MessageWriter<Happened>,
) {
    let game = &mut dream.0;
    match action {
        Action::Bond(hero) => {
            game.deepen_bond(hero);
        }
        Action::Surge => {
            let mut events = Vec::new();
            game.unleash_surge(&mut events);
            for event in events {
                if let Event::MemoryFound { index } = event {
                    pages.push(Page::memory(index));
                }
                happened.write(Happened(event));
            }
        }
        Action::AskAwaken => {
            if pages.0.is_empty() && game.awaken_gain() > 0 {
                pages.push(Page::awaken(game.awaken_gain()));
            }
        }
        Action::Awaken => {
            pages.turn();
            game.awaken();
        }
        Action::Memories => {
            if pages.0.is_empty() {
                for index in 0..game.memories {
                    pages.push(Page::memory(index));
                }
            }
        }
        Action::Language => *locale = Locale::new(locale.language().next()),
        Action::TurnPage => {
            pages.turn();
        }
    }
}

fn press_keys(keys: Res<ButtonInput<KeyCode>>, pages: Res<Pages>, mut commands: Commands) {
    let action = if keys.just_pressed(KeyCode::Space) && pages.0.is_empty() {
        Action::Surge
    } else if keys.any_just_pressed([KeyCode::Space, KeyCode::Escape]) && !pages.0.is_empty() {
        Action::TurnPage
    } else if keys.just_pressed(KeyCode::KeyL) {
        Action::Language
    } else {
        return;
    };
    commands.run_system_cached_with(perform, action);
}

/// The layout is made for 1280 x 720 and scales with the window.
fn fit_window(window: Single<&Window, Changed<Window>>, mut scale: ResMut<UiScale>) {
    let fitted = (window.width() / 1280.0).min(window.height() / 720.0).max(0.1);
    if scale.0 != fitted {
        scale.0 = fitted;
    }
}

fn enable_buttons(
    mut commands: Commands,
    dream: Res<Dream>,
    buttons: Query<(Entity, &Action, Has<InteractionDisabled>)>,
) {
    let game = &dream.0;
    for (entity, action, disabled) in &buttons {
        let usable = match *action {
            Action::Bond(hero) => game.reverie >= game.bond_cost(hero),
            Action::Surge => game.surge_ready(),
            Action::AskAwaken | Action::Awaken => game.awaken_gain() > 0,
            Action::Memories => game.memories > 0,
            Action::Language | Action::TurnPage => true,
        };
        if usable && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else if !usable && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        }
    }
}

fn paint_buttons(
    mut buttons: Query<
        (&Hovered, Has<Pressed>, Has<InteractionDisabled>, &Children, &mut BackgroundColor, &mut BorderColor),
        With<Button>,
    >,
    mut colours: Query<&mut TextColor>,
) {
    for (hovered, pressed, disabled, children, mut back, mut border) in &mut buttons {
        let (fill, line, ink) = match (disabled, pressed, hovered.get()) {
            (true, ..) => {
                (Color::srgb(0.07, 0.07, 0.13), Color::srgb(0.18, 0.18, 0.29), Color::srgb(0.52, 0.52, 0.66))
            }
            (_, true, _) => (PRESSED, LAMP, MOONLIGHT),
            (_, _, true) => (HOVERED, LAMP, MOONLIGHT),
            _ => (RAISED, LINE, MOONLIGHT),
        };
        back.set_if_neq(BackgroundColor(fill));
        border.set_if_neq(BorderColor::all(line));
        for &child in children {
            if let Ok(mut colour) = colours.get_mut(child) {
                colour.set_if_neq(TextColor(ink));
            }
        }
    }
}

fn fill_bars(dream: Res<Dream>, mut bars: Query<(&Bar, &mut Node)>) {
    let game = &dream.0;
    for (bar, mut node) in &mut bars {
        let share = match *bar {
            Bar::Health(h) => game.heroes[h].hp / game.max_hp(h),
            Bar::Gauge(h) if game.phase == Phase::Fighting && game.heroes[h].hp > 0.0 => game.heroes[h].gauge,
            Bar::Gauge(_) => 0.0,
            Bar::Surge => game.surge,
        };
        let width = percent(share.clamp(0.0, 1.0) as f32 * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
}

fn label(game: &Game, label: Label) -> Tr {
    match label {
        Label::Stratum => Tr::new(format!("stratum-{}", game.stratum())),
        Label::Depth if Game::is_boss_depth(game.depth) => Tr::new("depth-boss").count("depth", game.depth),
        Label::Depth => Tr::new("depth").count("depth", game.depth),
        Label::Reverie => Tr::new("reverie").amount("amount", game.reverie),
        Label::Lucidity => Tr::new("lucidity").amount("amount", game.lucidity as f64),
        Label::Level(h) => Tr::new("level").count("level", game.heroes[h].level),
        Label::HitPoints(h) => {
            Tr::new("hit-points").amount("hp", game.heroes[h].hp.ceil()).amount("max", game.max_hp(h).ceil())
        }
        Label::BondRank(h) => Tr::new("bond-rank").count("rank", game.heroes[h].bond),
        Label::BondCost(h) => Tr::new("bond").amount("cost", game.bond_cost(h)),
        Label::Surge if game.surge >= 1.0 => Tr::new("surge"),
        Label::Surge => Tr::new("surge-charging").count("percent", (game.surge * 100.0) as u64),
        Label::Awaken if game.awaken_gain() == 0 => Tr::new("awaken-locked").count("depth", AWAKEN_DEPTH),
        Label::Awaken => Tr::new("awaken").amount("amount", game.awaken_gain() as f64),
        Label::Memories => Tr::new("memories").count("found", game.memories).count("total", MEMORIES),
    }
}

fn write_labels(
    mut commands: Commands,
    dream: Res<Dream>,
    mut labels: Query<(Entity, &Label, Option<&mut Tr>)>,
) {
    for (entity, kind, tr) in &mut labels {
        let new = label(&dream.0, *kind);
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

fn show_page(mut commands: Commands, pages: Res<Pages>, roots: Query<Entity, With<PageRoot>>) {
    if !pages.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(page) = pages.0.front() else { return };
    commands
        .spawn((
            PageRoot,
            GlobalZIndex(10),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.01, 0.01, 0.04, 0.62)),
        ))
        .with_children(|shade| {
            shade
                .spawn((
                    Node {
                        width: px(620),
                        padding: UiRect::axes(px(34), px(28)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(10)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(14),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.05, 0.05, 0.11)),
                    BorderColor::all(LINE),
                ))
                .with_children(|panel| {
                    panel.spawn((page.title.clone(), text(30.0, LAMP)));
                    for line in &page.lines {
                        panel.spawn((line.clone(), text(20.0, MOONLIGHT)));
                    }
                    panel
                        .spawn(Node {
                            margin: UiRect::top(px(10)),
                            column_gap: px(12),
                            justify_content: JustifyContent::End,
                            ..default()
                        })
                        .with_children(|row| {
                            if let Some((label, action)) = &page.confirm {
                                row.spawn(button(Action::TurnPage, auto(), 18.0, Tr::new("cancel")));
                                row.spawn(button(*action, auto(), 18.0, label.clone()));
                            } else {
                                row.spawn(button(Action::TurnPage, auto(), 18.0, Tr::new("continue")));
                            }
                        });
                });
        });
}

fn spawn_numbers(
    mut commands: Commands,
    locale: Res<Locale>,
    mut happened: MessageReader<Happened>,
    actors: Query<&Actor>,
    numbers: Query<&FloatingNumber>,
) {
    let mut floating: Vec<(Unit, usize, f32)> = numbers.iter().map(|n| (n.above, n.place, n.age)).collect();
    for Happened(event) in happened.read() {
        let (unit, amount, size, colour) = match *event {
            Event::Hurt { unit: unit @ Unit::Hero(_), amount, .. } => {
                (unit, amount, 22.0, Color::srgb(1.0, 0.55, 0.52))
            }
            Event::Hurt { unit, amount, crit: true } => (unit, amount, 32.0, LAMP),
            Event::Hurt { unit, amount, .. } => (unit, amount, 24.0, MOONLIGHT),
            Event::Healed { unit, amount } => (unit, amount, 22.0, HEALTH),
            _ => continue,
        };
        let Some(actor) = actors.iter().find(|a| a.unit == unit) else { continue };
        let place = free_place(floating.iter().filter(|f| f.0 == unit).map(|f| (f.1, f.2)));
        floating.push((unit, place, 0.0));
        commands.spawn((
            FloatingNumber {
                above: unit,
                place,
                from: actor.crown() + Vec3::X * NUMBER_PLACES[place],
                age: 0.0,
            },
            Text::new(short_number(amount.ceil(), locale.language())),
            text(size, colour),
            TextShadow::default(),
            Node { position_type: PositionType::Absolute, ..default() },
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
}

fn float_numbers(
    mut commands: Commands,
    time: Res<Time>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut numbers: Query<(Entity, &mut FloatingNumber, &mut Node, &mut TextColor, &mut Visibility)>,
) {
    let (camera, view) = *camera;
    for (entity, mut number, mut node, mut colour, mut visibility) in &mut numbers {
        number.age += time.delta_secs();
        if number.age >= NUMBER_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        // At a steady pace, so that numbers in one place keep their distance.
        let rise = number.age / NUMBER_SECS * NUMBER_RISE;
        let Ok(at) = camera.world_to_viewport(view, number.from + Vec3::Y * rise) else { continue };
        node.left = px(at.x / scale.0 - 14.0);
        node.top = px(at.y / scale.0 - 30.0);
        colour.0.set_alpha(((NUMBER_SECS - number.age) / 0.35).min(1.0));
        *visibility = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Language;

    #[test]
    fn labels_and_pages_fill_every_variable() {
        let mut game = Game::new(4);
        game.fast_forward(7200.0);
        let journal = Journal { secs: 7384.0, falls: 2, memories: 1, ..Journal::default() };
        let kinds = [
            Label::Stratum,
            Label::Depth,
            Label::Reverie,
            Label::Lucidity,
            Label::Level(0),
            Label::HitPoints(0),
            Label::BondRank(0),
            Label::BondCost(0),
            Label::Surge,
            Label::Awaken,
            Label::Memories,
        ];
        let fresh = Game::new(4);
        let mut boss = Game::new(4);
        boss.depth = 10;
        let mut texts: Vec<Tr> =
            [&game, &fresh, &boss].iter().flat_map(|g| kinds.map(|k| label(g, k))).collect();
        for page in [Page::journal(&journal), Page::awaken(3)] {
            texts.push(page.title);
            texts.extend(page.lines);
            texts.extend(page.confirm.map(|(label, _)| label));
        }
        for language in Language::ALL {
            let locale = Locale::new(language);
            for tr in &texts {
                let text = locale.text(tr);
                // Fluent leaves {$name} in place of a variable it was not given.
                assert!(!text.contains('{') && text != tr.id, "{}: {text}", language.tag());
            }
        }
    }

    #[test]
    fn numbers_above_one_figure_keep_apart() {
        const FRAME: f32 = 1.0 / 60.0;
        let mut game = Game::new(1);
        game.fast_forward(3600.0);
        let mut floating: Vec<(Unit, usize, f32)> = Vec::new();
        let (mut all, mut covered) = (0, 0);
        for _ in 0..3600 * 60 {
            for number in &mut floating {
                number.2 += FRAME;
            }
            floating.retain(|n| n.2 < NUMBER_SECS);
            let mut events = Vec::new();
            game.advance(f64::from(FRAME), &mut events);
            for event in events {
                let (Event::Hurt { unit, .. } | Event::Healed { unit, .. }) = event else { continue };
                let place = free_place(floating.iter().filter(|f| f.0 == unit).map(|f| (f.1, f.2)));
                all += 1;
                covered +=
                    u32::from(floating.iter().any(|n| n.0 == unit && n.1 == place && n.2 < NUMBER_CLEARS));
                floating.push((unit, place, 0.0));
            }
        }
        assert!(all > 5000);
        assert!(covered * 200 < all, "{covered} of {all} numbers cover another");
    }

    #[test]
    fn a_number_takes_the_first_place_that_is_clear() {
        let place = |floating: &[(usize, f32)]| free_place(floating.iter().copied());
        assert_eq!(place(&[]), 0);
        assert_eq!(place(&[(0, 0.1)]), 1);
        assert_eq!(place(&[(0, 0.1), (1, 0.0)]), 2);
        assert_eq!(place(&[(0, 0.5), (1, 0.0)]), 0);
        assert_eq!(place(&[(0, 0.1), (1, 0.3), (2, 0.0)]), 1);
    }

    #[test]
    fn buttons_do_what_they_say() {
        let mut app = App::new();
        let mut game = Game::new(4);
        game.reverie = 1000.0;
        app.insert_resource(Dream(game))
            .insert_resource(Locale::new(Language::English))
            .init_resource::<Pages>()
            .add_message::<Happened>()
            .add_observer(activate);
        app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
        for action in [Action::Bond(2), Action::Language, Action::TurnPage, Action::AskAwaken] {
            let entity = app.world_mut().spawn(action).id();
            app.world_mut().trigger(Activate { entity });
            app.update();
        }
        let world = app.world();
        assert_eq!(world.resource::<Dream>().0.heroes[2].bond, 1);
        assert_eq!(world.resource::<Locale>().language(), Language::TraditionalChinese);
        // The page was turned, and awakening is not on offer at depth 1.
        assert!(world.resource::<Pages>().0.is_empty());
    }
}
