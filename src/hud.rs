//! The interface: status, the party's cards, floating numbers and story pages.

use crate::{
    app::{Dream, Happened, TakeOver},
    i18n::{Locale, Tr, short_number},
    save::{self, Refused, Save},
    settings::Settings,
    sim::{
        AWAKEN_DEPTH, BAG, Event, Foe, Game, HEROES, Journal, Keepsake, LESSON_RANKS, LESSONS, MEMORIES,
        Phase, Unit,
    },
    stage::{Actor, KeepsakeArt, Portraits},
};
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    input_focus::{FocusCause, InputFocus, InputFocusVisible},
    picking::{
        events::{PointerDrag, PointerDragEnd},
        hover::Hovered,
    },
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::{Activate, Button, ScrollArea, ScrollIntoView},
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
    app.init_resource::<Layout>().init_resource::<Dragged>().init_resource::<Pasted>();
    app.add_systems(PostStartup, build)
        .add_observer(activate)
        .add_observer(drag_page)
        .add_observer(end_drag)
        .add_systems(
            Update,
            (
                press_keys,
                walk_buttons,
                fit_window,
                read_paste,
                enable_buttons,
                paint_buttons,
                fill_bars,
                write_labels,
                show_worn,
                show_wake,
                show_foe,
                follow_bag,
                show_page,
                arrange,
                size_text,
                spawn_numbers,
                float_numbers,
            )
                .chain(),
        );
}

/// Where things go, by the shape of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// A computer: one row of cards with the Surge beside them.
    #[default]
    Wide,
    /// A phone on its side, or a small window: the Surge goes below the cards.
    Short,
    /// A phone held upright: the cards stand two by two.
    Upright,
}

/// The shape of the interface and its size, for the window as it is.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub shape: Shape,
    /// Width of the window divided by its height.
    pub aspect: f32,
    scale: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::of(1280.0, 720.0)
    }
}

impl Layout {
    fn of(width: f32, height: f32) -> Self {
        let fit = |w: f32, h: f32| (width / w).min(height / h).max(0.1);
        let wide = fit(1280.0, 720.0);
        // Below this size text is too small to read, so there the cards get tighter.
        let (shape, scale) = if height > width {
            (Shape::Upright, fit(540.0, 900.0))
        } else if wide < 0.7 {
            (Shape::Short, fit(1000.0, 520.0))
        } else {
            (Shape::Wide, wide)
        };
        Self { shape, aspect: width / height.max(1.0), scale }
    }

    /// Fingers need larger buttons than a mouse.
    fn button_height(self) -> f32 {
        if self.shape == Shape::Wide { 34.0 } else { 48.0 }
    }
}

/// A finger moved the page, so lifting it does not press the button below it.
#[derive(Resource, Default)]
struct Dragged(bool);

/// The parts of the interface that move with its shape.
#[derive(Component, Clone, Copy)]
enum Part {
    Top,
    Counters,
    Bottom,
    Card,
    Side,
    /// Left out where there is little room: the button says the percentage as well.
    SurgeBar,
}

#[derive(Component, Clone, Copy, Debug, PartialEq)]
enum Action {
    Bond(usize),
    Surge,
    AskAwaken,
    Awaken,
    Memories,
    /// Asks before the ending the first time, and opens it again later.
    AskWake,
    Wake,
    /// Opens what a hero can wear.
    Keepsakes(usize),
    Wear(usize, Keepsake),
    TakeOff(usize),
    LetGo(Keepsake),
    /// Opens what can be learned for Lucidity.
    Lessons,
    Learn(usize),
    Settings,
    Change(Choice),
    /// Puts the save on the clipboard, or looks for one there.
    Copy,
    Paste,
    /// Goes on with the pasted save.
    Replace,
    TurnPage,
    /// Turns the page, or puts away all that were opened together.
    ClosePage,
}

/// One row of the settings page; its button goes on to the next value.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    Bonds,
    Language,
    TextSize,
    Motion,
    Screen,
    Music,
    Effects,
}

impl Choice {
    const ALL: [Self; 7] =
        [Self::Bonds, Self::Language, Self::Music, Self::Effects, Self::TextSize, Self::Motion, Self::Screen];
}

/// A text that follows the game.
#[derive(Component, Clone, Copy)]
enum Label {
    Stratum,
    Depth,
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
    Choice(Choice),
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
    /// Buttons between the text and the way out.
    choices: Vec<Choice>,
    /// Its place, from 1, among pages opened together, and how many those are.
    place: Option<(u32, u32)>,
    /// The hero whose keepsakes are chosen here.
    wearer: Option<usize>,
    /// What can be learned for Lucidity is chosen here.
    teaches: bool,
    /// Offers to take the save along.
    moves_save: bool,
    /// Takes place in the room, which the stage then lights.
    awake: bool,
}

/// Pages of story in the ending, before the credits.
pub const ENDING_PAGES: u32 = 4;

impl Page {
    pub fn new(title: &'static str, lines: impl IntoIterator<Item = Tr>) -> Self {
        Self::titled(Tr::new(title), lines.into_iter().collect())
    }

    fn titled(title: Tr, lines: Vec<Tr>) -> Self {
        Self {
            title,
            lines,
            confirm: None,
            journal: None,
            choices: Vec::new(),
            place: None,
            wearer: None,
            teaches: false,
            moves_save: false,
            awake: false,
        }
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
        Self::titled(Tr::new(format!("memory-{index}-title")), vec![Tr::new(format!("memory-{index}-text"))])
    }

    fn wake() -> Self {
        Self {
            confirm: Some((Tr::new("wake"), Action::Wake)),
            ..Self::new("wake-title", [Tr::new("wake-text"), Tr::new("wake-hint")])
        }
    }

    /// The story's last pages, the sleep in numbers, and the credits.
    fn ending(game: &Game) -> Vec<Self> {
        let mut pages: Vec<Self> = (0..ENDING_PAGES)
            .map(|n| {
                Self::titled(Tr::new(format!("ending-{n}-title")), vec![Tr::new(format!("ending-{n}-text"))])
            })
            .collect();
        let mut sleep = Vec::new();
        if let Some(slept) = game.slept {
            let minutes = (slept / 60.0) as u64;
            sleep.push(Tr::new("sleep-time").count("hours", minutes / 60).count("minutes", minutes % 60));
        }
        sleep.extend([
            Tr::new("sleep-depth").count("depth", game.best_depth),
            Tr::new("sleep-awakenings").count("count", game.awakenings),
            Tr::new("journal-victories").count("count", game.victories),
            Tr::new("journal-falls").count("count", game.falls),
        ]);
        if game.found > 0 {
            sleep.push(Tr::new("journal-keepsakes").count("count", game.found));
        }
        pages.push(Self::new("sleep-title", sleep));
        pages.push(Self::new(
            "credits-title",
            [Tr::new("credits-text"), Tr::new("credits-libraries"), Tr::new("credits-thanks")],
        ));
        let total = pages.len() as u32;
        for (page, at) in pages.iter_mut().zip(1..) {
            page.place = Some((at, total));
            page.awake = true;
        }
        pages
    }

    fn keepsakes(hero: usize) -> Self {
        let title = Tr::new("keepsakes-title").message("hero", format!("hero-{hero}"));
        Self { wearer: Some(hero), ..Self::titled(title, vec![Tr::new("keepsakes-hint")]) }
    }

    fn lessons() -> Self {
        Self { teaches: true, ..Self::new("lessons-title", [Tr::new("lessons-hint")]) }
    }

    fn settings() -> Self {
        Self {
            choices: Choice::ALL.to_vec(),
            moves_save: true,
            ..Self::new("settings", [Tr::new("settings-keys")])
        }
    }

    /// Asks before a pasted save takes the place of this one.
    fn replace(ours: &Game, pasted: &Game) -> Self {
        let sum = |id: &'static str, game: &Game| {
            Tr::new(id)
                .count("depth", game.depth)
                .count("memories", game.memories)
                .count("awakenings", game.awakenings)
        };
        Self {
            confirm: Some((Tr::new("paste-replace"), Action::Replace)),
            ..Self::new(
                "paste-title",
                [sum("paste-pasted", pasted), sum("paste-ours", ours), Tr::new("paste-hint")],
            )
        }
    }

    fn refused(why: Refused) -> Self {
        Self::new(
            "paste-refused",
            [Tr::new(match why {
                Refused::NotASave => "paste-nothing",
                Refused::Damaged => "paste-damaged",
                Refused::Newer => "paste-newer",
            })],
        )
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
        if journal.bonds > 0 {
            lines.push(Tr::new("journal-bonds").count("count", journal.bonds));
        }
        if journal.keepsakes > 0 {
            lines.push(Tr::new("journal-keepsakes").count("count", journal.keepsakes));
        }
        if journal.memories > 0 {
            lines.push(Tr::new("memory-found"));
        }
        Self { journal: Some(*journal), ..Self::new("journal-title", lines) }
    }

    fn awaken(game: &Game) -> Self {
        let gain = game.awaken_gain();
        let mut lines = vec![Tr::new("awaken-text").amount("amount", gain as f64), Tr::new("awaken-hint")];
        if game.could_learn_with(game.lucidity_left() + gain) {
            lines.push(Tr::new("awaken-lesson"));
        }
        Self {
            confirm: Some((Tr::new("awaken").amount("amount", gain as f64), Action::Awaken)),
            ..Self::new("awaken-title", lines)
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

    /// The page on screen takes place in the room.
    pub fn awake(&self) -> bool {
        self.0.front().is_some_and(|p| p.awake)
    }

    fn close(&mut self) {
        let together = self.0.iter().take_while(|p| p.place.is_some()).count();
        self.0.drain(..together.max(1).min(self.0.len()));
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

/// A save on its way in from the clipboard.
#[derive(Resource, Default)]
enum Pasted {
    #[default]
    Nothing,
    /// A browser asks the player first, which takes as long as it takes.
    Asked(ClipboardRead),
    /// Waiting for the player's word.
    Ready(Box<Save>),
}

/// The picture or the sign on the button for what a hero wears.
#[derive(Component)]
struct Worn(usize);

#[derive(Component)]
struct NothingWorn(usize);

/// On screen only when the dreamer can wake.
#[derive(Component)]
struct WakeButton;

#[derive(Component)]
struct FoeLine;

#[derive(Component)]
struct PageRoot;

/// Everything that is always on screen.
#[derive(Component)]
struct HudRoot;

/// A text's size before the player's setting.
#[derive(Component)]
struct TextSize(f32);

#[derive(Component)]
struct FloatingNumber {
    above: Unit,
    place: usize,
    from: Vec3,
    age: f32,
}

/// Seconds a number floats, and how far it rises in that time. Distances are those of
/// the interface, like the text, however small the figures are.
const NUMBER_SECS: f32 = 0.95;
const NUMBER_RISE: f32 = 92.0;
/// Seconds until a number has risen far enough for another to start below it.
const NUMBER_CLEARS: f32 = 0.32;
/// Places side by side above a figure, the favourite first.
const NUMBER_PLACES: [f32; 3] = [0.0, -60.0, 60.0];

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
    (TextSize(size), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(colour))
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
        Outline::new(px(2), px(2), Color::NONE),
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
            HudRoot,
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
                    row_gap: px(6),
                    ..default()
                },
                Part::Top,
                Pickable::IGNORE,
            ))
            .with_children(|top| {
                top.spawn((
                    Node { flex_direction: FlexDirection::Column, ..default() },
                    children![
                        (Label::Stratum, text(32.0, MOONLIGHT), TextShadow::default()),
                        (Label::Depth, text(19.0, MUTED), TextShadow::default()),
                        (
                            FoeLine,
                            Label::Foe,
                            text(15.0, MUTED),
                            TextShadow::default(),
                            // Beside a Nightmare's health, and as high with one line as with two.
                            Node { max_width: px(265), min_height: px(48), ..default() },
                        ),
                    ],
                ));
                let counters =
                    Node { column_gap: px(18), row_gap: px(8), align_items: AlignItems::Center, ..default() };
                top.spawn((Part::Counters, counters)).with_children(|right| {
                    right.spawn((Label::Reverie, text(21.0, LAMP), TextShadow::default()));
                    right.spawn(button(Action::Lessons, auto(), 16.0, Label::Lucidity));
                    right.spawn(button(Action::Memories, auto(), 16.0, Label::Memories));
                    right.spawn(button(Action::Settings, auto(), 16.0, Tr::new("settings")));
                });
            });

            root.spawn((
                Node { column_gap: px(10), row_gap: px(10), align_items: AlignItems::Stretch, ..default() },
                Part::Bottom,
                Pickable::IGNORE,
            ))
            .with_children(|bottom| {
                for (hero, portrait) in portraits.0.iter().enumerate() {
                    hero_card(bottom, hero, portrait.clone());
                }
                bottom
                    .spawn((
                        Part::Side,
                        Node {
                            width: px(212),
                            column_gap: px(12),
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
                        side.spawn((Part::SurgeBar, bar(Bar::Surge, 6.0, LAMP)));
                        side.spawn(button(Action::AskAwaken, percent(100), 16.0, Label::Awaken));
                        side.spawn((WakeButton, button(Action::AskWake, percent(100), 16.0, Label::Wake)));
                    });
            });
        });
}

fn hero_card(parent: &mut ChildSpawnerCommands, hero: usize, portrait: Handle<Image>) {
    parent
        .spawn((
            Part::Card,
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
                            let ranks = Node { column_gap: px(10), flex_wrap: FlexWrap::Wrap, ..default() };
                            names.spawn(ranks).with_children(|row| {
                                row.spawn((Label::Level(hero), text(15.0, MUTED)));
                                row.spawn((Label::BondRank(hero), text(15.0, MUTED)));
                            });
                        },
                    );
                });
            card.spawn((Label::HitPoints(hero), text(15.0, MOONLIGHT)));
            card.spawn(bar(Bar::Health(hero), 8.0, HEALTH));
            card.spawn(bar(Bar::Gauge(hero), 4.0, GAUGE));
            card.spawn(Node { column_gap: px(8), ..default() }).with_children(|row| {
                row.spawn(button(Action::Bond(hero), percent(100), 16.0, Label::BondCost(hero)));
                let nothing = (NothingWorn(hero), Tr::new("keepsake-none"));
                row.spawn(button(Action::Keepsakes(hero), px(48), 16.0, nothing)).with_children(|slot| {
                    slot.spawn((
                        Worn(hero),
                        ImageNode::default(),
                        Node { width: px(26), height: px(26), display: Display::None, ..default() },
                    ));
                });
            });
        });
}

fn activate(activated: On<Activate>, actions: Query<&Action>, dragged: Res<Dragged>, mut commands: Commands) {
    if !dragged.0
        && let Ok(&action) = actions.get(activated.entity)
    {
        commands.run_system_cached_with(perform, action);
    }
}

fn perform(
    In(action): In<Action>,
    mut dream: ResMut<Dream>,
    mut pages: ResMut<Pages>,
    mut locale: ResMut<Locale>,
    mut settings: ResMut<Settings>,
    mut happened: MessageWriter<Happened>,
    mut clipboard: ResMut<Clipboard>,
    mut pasted: ResMut<Pasted>,
    mut take_over: MessageWriter<TakeOver>,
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
                pages.push(Page::awaken(game));
            }
        }
        Action::Awaken => {
            pages.turn();
            game.awaken();
        }
        Action::AskWake => {
            if pages.0.is_empty() && game.ended {
                pages.0.extend(Page::ending(game));
            } else if pages.0.is_empty() && game.can_wake() {
                pages.push(Page::wake());
            }
        }
        Action::Wake => {
            pages.turn();
            if game.wake() {
                // Before anything that came in while the question was open.
                for page in Page::ending(game).into_iter().rev() {
                    pages.0.push_front(page);
                }
            }
        }
        Action::Memories => {
            if pages.0.is_empty() {
                for index in 0..game.memories {
                    pages.push(Page { place: Some((index + 1, game.memories)), ..Page::memory(index) });
                }
            }
        }
        Action::Keepsakes(hero) => {
            if pages.0.is_empty() {
                pages.push(Page::keepsakes(hero));
            }
        }
        Action::Wear(hero, keepsake) => {
            game.wear(hero, keepsake);
        }
        Action::TakeOff(hero) => {
            game.take_off(hero);
        }
        Action::LetGo(keepsake) => {
            game.let_go(keepsake);
        }
        Action::Lessons => {
            if pages.0.is_empty() && game.lucidity > 0 {
                pages.push(Page::lessons());
            }
        }
        Action::Learn(lesson) => {
            if game.learn(lesson) {
                // Drawn again, with what it costs to go on.
                pages.set_changed();
            }
        }
        Action::Settings => {
            if pages.0.is_empty() {
                pages.push(Page::settings());
            }
        }
        Action::Change(Choice::Bonds) => game.tends_bonds = !game.tends_bonds,
        Action::Change(Choice::Language) => *locale = Locale::new(locale.language().next()),
        Action::Change(Choice::TextSize) => settings.next_text_size(),
        Action::Change(Choice::Motion) => settings.calm = !settings.calm,
        Action::Change(Choice::Screen) => settings.fullscreen = !settings.fullscreen,
        Action::Change(Choice::Music) => settings.next_music(),
        Action::Change(Choice::Effects) => settings.next_effects(),
        Action::Copy => {
            let save = Save::new(game.clone(), locale.language(), settings.clone(), save::unix_now());
            let copied = save::to_text(&save).is_ok_and(|text| clipboard.set_text(text).is_ok());
            pages.turn();
            let told = if copied { "copy-done" } else { "copy-failed" };
            pages.0.push_front(Page::new("copy-title", [Tr::new(told)]));
        }
        Action::Paste => *pasted = Pasted::Asked(clipboard.fetch_text()),
        Action::Replace => {
            pages.turn();
            if let Pasted::Ready(save) = std::mem::take(&mut *pasted) {
                take_over.write(TakeOver(save));
            }
        }
        Action::ClosePage => pages.close(),
        Action::TurnPage => {
            pages.turn();
        }
    }
}

/// Shows what the clipboard held once it is known, in place of the settings.
fn read_paste(dream: Res<Dream>, mut pasted: ResMut<Pasted>, mut pages: ResMut<Pages>) {
    let Pasted::Asked(asked) = &mut *pasted else { return };
    let Some(answer) = asked.poll_result() else { return };
    if pages.0.front().is_some_and(|p| p.moves_save) {
        pages.turn();
    }
    // A refusal by the player and an empty clipboard look the same here.
    let page = match answer.map_err(|_| Refused::NotASave).and_then(|text| save::from_text(&text)) {
        Ok(save) => {
            let page = Page::replace(&dream.0, &save.game);
            *pasted = Pasted::Ready(Box::new(save));
            page
        }
        Err(why) => {
            *pasted = Pasted::Nothing;
            Page::refused(why)
        }
    };
    pages.0.push_front(page);
}

fn press_keys(
    keys: Res<ButtonInput<KeyCode>>,
    pages: Res<Pages>,
    buttons: Query<(), With<Button>>,
    mut focus: ResMut<InputFocus>,
    mut commands: Commands,
) {
    const BONDS: [KeyCode; HEROES] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    let on_button = focus.get().is_some_and(|e| buttons.contains(e));
    let reading = !pages.0.is_empty();
    let action = if keys.just_pressed(KeyCode::Space) && !on_button {
        // With the focus on a button, the press is that button's.
        if reading { Action::TurnPage } else { Action::Surge }
    } else if keys.just_pressed(KeyCode::Escape) && reading {
        Action::ClosePage
    } else if keys.just_pressed(KeyCode::Escape) && on_button {
        focus.clear();
        return;
    } else if keys.just_pressed(KeyCode::KeyL) {
        Action::Change(Choice::Language)
    } else if keys.just_pressed(KeyCode::F11) {
        Action::Change(Choice::Screen)
    } else if reading {
        return;
    } else if keys.just_pressed(KeyCode::KeyM) {
        Action::Memories
    } else if keys.just_pressed(KeyCode::KeyB) {
        Action::Change(Choice::Bonds)
    } else if keys.just_pressed(KeyCode::KeyO) {
        Action::Settings
    } else if let Some(hero) = BONDS.iter().position(|&key| keys.just_pressed(key)) {
        Action::Bond(hero)
    } else {
        return;
    };
    commands.run_system_cached_with(perform, action);
}

/// Tab goes to the next button in use, Shift+Tab to the one before; while a page
/// is open, only among its own.
fn walk_buttons(
    keys: Res<ButtonInput<KeyCode>>,
    page: Query<Entity, With<PageRoot>>,
    hud: Query<Entity, With<HudRoot>>,
    children: Query<&Children>,
    buttons: Query<Has<InteractionDisabled>, With<Button>>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut commands: Commands,
) {
    // Alt+Tab leaves the game and is not meant for it.
    if !keys.just_pressed(KeyCode::Tab) || keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        return;
    }
    let Some(root) = page.iter().chain(&hud).next() else { return };
    let reachable: Vec<Entity> =
        children.iter_descendants_depth_first(root).filter(|&e| buttons.get(e) == Ok(false)).collect();
    if reachable.is_empty() {
        return;
    }
    let back = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let last = reachable.len() - 1;
    let at = focus.get().and_then(|e| reachable.iter().position(|&r| r == e));
    let next = match (at, back) {
        (None, false) => 0,
        (None, true) => last,
        (Some(at), false) => (at + 1) % reachable.len(),
        (Some(at), true) => at.checked_sub(1).unwrap_or(last),
    };
    focus.set(reachable[next], FocusCause::Navigated);
    visible.0 = true;
    commands.trigger(ScrollIntoView { entity: reachable[next] });
}

fn fit_window(
    window: Single<&Window, Changed<Window>>,
    mut layout: ResMut<Layout>,
    mut scale: ResMut<UiScale>,
) {
    let fitted = Layout::of(window.width(), window.height());
    layout.set_if_neq(fitted);
    if scale.0 != fitted.scale {
        scale.0 = fitted.scale;
    }
}

/// Moves the parts to where the shape wants them, and makes buttons as high as it asks.
fn arrange(
    layout: Res<Layout>,
    mut nodes: Query<(Option<Ref<Part>>, Option<Ref<Button>>, &mut Node), Or<(With<Part>, With<Button>)>>,
) {
    let wide = layout.shape == Shape::Wide;
    let wrap = if wide { FlexWrap::NoWrap } else { FlexWrap::Wrap };
    for (part, button, mut node) in &mut nodes {
        let new = part.as_ref().is_some_and(Ref::is_added) || button.as_ref().is_some_and(Ref::is_added);
        if !new && !layout.is_changed() {
            continue;
        }
        if button.is_some() {
            node.min_height = px(layout.button_height());
        }
        match part.as_deref() {
            Some(Part::Top) => {
                node.flex_direction =
                    if layout.shape == Shape::Upright { FlexDirection::Column } else { FlexDirection::Row };
            }
            Some(Part::Counters | Part::Bottom) => node.flex_wrap = wrap,
            Some(Part::Card) => {
                node.flex_basis = match layout.shape {
                    Shape::Wide => px(0),
                    Shape::Short => percent(20),
                    Shape::Upright => percent(45),
                };
            }
            Some(Part::Side) => {
                node.width = if wide { px(212) } else { percent(100) };
                node.flex_direction = if wide { FlexDirection::Column } else { FlexDirection::Row };
            }
            Some(Part::SurgeBar) => node.display = if wide { Display::Flex } else { Display::None },
            None => {}
        }
    }
}

/// Moves a page that is longer than the window with the finger.
fn drag_page(
    drag: On<PointerDrag>,
    scale: Res<UiScale>,
    mut pages: Query<(&ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
    mut dragged: ResMut<Dragged>,
) {
    let Ok((node, mut at)) = pages.get_mut(drag.entity) else { return };
    let room = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
    let to = (at.y - drag.delta.y / scale.0).clamp(0.0, room.max(0.0));
    if at.y != to {
        at.y = to;
        dragged.0 |= drag.distance.length() > 8.0;
    }
}

fn end_drag(_: On<PointerDragEnd>, mut dragged: ResMut<Dragged>) {
    dragged.0 = false;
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
            Action::AskWake | Action::Wake => game.can_wake(),
            Action::Keepsakes(hero) => game.worn[hero].is_some() || !game.bag.is_empty(),
            Action::TakeOff(_) => game.bag.len() < BAG,
            Action::Wear(..) | Action::LetGo(_) => true,
            Action::Lessons => game.lucidity > 0,
            Action::Learn(lesson) => game.can_learn(lesson),
            Action::Settings | Action::Change(_) | Action::TurnPage | Action::ClosePage => true,
            Action::Copy | Action::Paste | Action::Replace => true,
        };
        if usable && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else if !usable && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
        }
    }
}

fn paint_buttons(
    focus: Res<InputFocus>,
    visible: Res<InputFocusVisible>,
    mut buttons: Query<
        (
            Entity,
            &Hovered,
            Has<Pressed>,
            Has<InteractionDisabled>,
            &Children,
            &mut BackgroundColor,
            &mut BorderColor,
            &mut Outline,
        ),
        With<Button>,
    >,
    mut colours: Query<&mut TextColor>,
) {
    for (entity, hovered, pressed, disabled, children, mut back, mut border, mut outline) in &mut buttons {
        let ring = if visible.0 && focus.get() == Some(entity) { LAMP } else { Color::NONE };
        if outline.color != ring {
            outline.color = ring;
        }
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

fn version() -> Tr {
    Tr::new("version").text("number", env!("CARGO_PKG_VERSION"))
}

fn keepsake(keepsake: &Keepsake) -> Tr {
    Tr::new(format!("keepsake-{}", keepsake.kind))
        .message("rarity", format!("rarity-{}", keepsake.rarity))
        .count("percent", keepsake.percent().round() as u64)
}

/// Names a foe and tells what it does, or that it is about to.
fn facing(game: &Game, foe: &Foe) -> Tr {
    if !foe.boss {
        return Tr::new(format!("foe-{}", foe.kind));
    }
    let stratum = game.stratum();
    if foe.gathers() {
        Tr::new("nightmare-gathers").message("name", format!("nightmare-{stratum}"))
    } else {
        Tr::new(format!("nightmare-{stratum}-art")).message("name", format!("nightmare-{stratum}"))
    }
}

/// The line about the foe keeps its place between two fights, but says nothing, and
/// lights up when a Nightmare gathers itself.
fn show_foe(dream: Res<Dream>, line: Single<(&mut Visibility, &mut TextColor), With<FoeLine>>) {
    let (mut visibility, mut colour) = line.into_inner();
    let foe = dream.0.foremost_foe();
    visibility.set_if_neq(if foe.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    colour.set_if_neq(TextColor(if foe.is_some_and(Foe::gathers) { LAMP } else { MUTED }));
}

/// What the next rank of a lesson does and costs, or what all of them do.
fn lesson(game: &Game, lesson: usize) -> Tr {
    let ranks = game.lessons[lesson];
    let price = game.lesson_price(lesson);
    let told = Tr::new(format!("lesson-{lesson}"))
        .count("rank", ranks)
        .count("ranks", LESSON_RANKS)
        .count("effect", Game::lesson_effect(lesson, (ranks + 1).min(LESSON_RANKS)))
        .count("price", price.unwrap_or(0));
    if lesson < HEROES { told.message("hero", format!("hero-{lesson}")) } else { told }
}

fn show_wake(dream: Res<Dream>, mut button: Single<&mut Node, With<WakeButton>>) {
    let display = if dream.0.can_wake() { Display::Flex } else { Display::None };
    if button.display != display {
        button.display = display;
    }
}

/// The picture of what each hero wears, on the hero's card.
fn show_worn(
    dream: Res<Dream>,
    art: Res<KeepsakeArt>,
    mut pictures: Query<(&Worn, &mut ImageNode, &mut Node), Without<NothingWorn>>,
    mut signs: Query<(&NothingWorn, &mut Node)>,
) {
    let show = |node: &mut Mut<Node>, shown: bool| {
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    };
    for (worn, mut picture, mut node) in &mut pictures {
        let keepsake = dream.0.worn[worn.0];
        show(&mut node, keepsake.is_some());
        if let Some(keepsake) = keepsake
            && picture.image != art.0[keepsake.kind as usize]
        {
            picture.image = art.0[keepsake.kind as usize].clone();
        }
    }
    for (sign, mut node) in &mut signs {
        show(&mut node, dream.0.worn[sign.0].is_none());
    }
}

/// Draws the page of keepsakes again when they change, by the player or by a find.
fn follow_bag(
    dream: Res<Dream>,
    mut pages: ResMut<Pages>,
    mut shown: Local<([Option<Keepsake>; HEROES], Vec<Keepsake>)>,
) {
    if shown.0 == dream.0.worn && shown.1 == dream.0.bag {
        return;
    }
    *shown = (dream.0.worn, dream.0.bag.clone());
    if pages.0.front().is_some_and(|p| p.wearer.is_some()) {
        pages.set_changed();
    }
}

fn choice(game: &Game, settings: &Settings, choice: Choice) -> Tr {
    match choice {
        Choice::Bonds => Tr::new("setting-bonds")
            .message("value", if game.tends_bonds { "bonds-themselves" } else { "bonds-by-hand" }),
        Choice::Music => Tr::new("setting-music").count("percent", settings.music()),
        Choice::Effects => Tr::new("setting-effects").count("percent", settings.effects()),
        Choice::Language => Tr::new("setting-language").message("value", "language-name"),
        Choice::TextSize => Tr::new("setting-text-size").count("percent", settings.text_percent()),
        Choice::Motion => Tr::new("setting-motion")
            .message("value", if settings.calm { "motion-calm" } else { "motion-full" }),
        Choice::Screen => Tr::new("setting-screen")
            .message("value", if settings.fullscreen { "screen-full" } else { "screen-window" }),
    }
}

fn label(game: &Game, settings: &Settings, label: Label) -> Tr {
    match label {
        Label::Choice(of) => choice(game, settings, of),
        Label::Stratum => Tr::new(format!("stratum-{}", game.stratum())),
        Label::Depth if Game::is_boss_depth(game.depth) => Tr::new("depth-boss").count("depth", game.depth),
        Label::Depth => Tr::new("depth").count("depth", game.depth),
        Label::Foe => game.foremost_foe().map_or(Tr::new("foe-none"), |foe| facing(game, foe)),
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
        Label::Wake if game.ended => Tr::new("wake-again"),
        Label::Wake => Tr::new("wake"),
        Label::Memories => Tr::new("memories").count("found", game.memories).count("total", MEMORIES),
    }
}

fn write_labels(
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

/// Scales every text by the player's setting.
fn size_text(settings: Res<Settings>, mut texts: Query<(Ref<TextSize>, &mut TextFont)>) {
    let scale = settings.text_percent() as f32 / 100.0;
    for (size, mut font) in &mut texts {
        if settings.is_changed() || size.is_added() {
            font.font_size = FontSize::Px(size.0 * scale);
        }
    }
}

fn show_page(
    mut commands: Commands,
    dream: Res<Dream>,
    pages: Res<Pages>,
    roots: Query<Entity, With<PageRoot>>,
    actions: Query<&Action>,
    mut focus: ResMut<InputFocus>,
    visible: Res<InputFocusVisible>,
    layout: Res<Layout>,
    scrolled: Query<&ScrollPosition, With<ScrollArea>>,
    // The button the keyboard was on when the first page opened.
    mut before: Local<Option<Entity>>,
    mut drawn: Local<Shape>,
) {
    if !pages.is_changed() && *drawn == layout.shape {
        return;
    }
    *drawn = layout.shape;
    let upright = layout.shape == Shape::Upright;
    if roots.is_empty() {
        *before = focus.get();
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Some(page) = pages.0.front() else {
        match *before {
            Some(entity) if visible.0 => focus.set(entity, FocusCause::Navigated),
            _ => focus.clear(),
        }
        return;
    };
    // The button in use keeps the focus when the page is only drawn again.
    let in_use = focus.get().and_then(|e| actions.get(e).ok()).copied();
    let mut first = None;
    let mut same = None;
    let mut reach = |action: Action, entity: Entity| {
        first.get_or_insert(entity);
        if Some(action) == in_use {
            same = Some(entity);
        }
    };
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
            // The room is bright, and is meant to be seen behind its pages.
            BackgroundColor(Color::srgba(0.01, 0.01, 0.04, if page.awake { 0.12 } else { 0.62 })),
        ))
        .with_children(|shade| {
            shade
                .spawn((
                    Node {
                        width: px(if page.wearer.is_some() || page.teaches || !page.choices.is_empty() {
                            760
                        } else {
                            620
                        }),
                        max_width: percent(94),
                        max_height: percent(96),
                        padding: UiRect::axes(px(if upright { 22 } else { 34 }), px(28)),
                        border: UiRect::all(px(1)),
                        border_radius: BorderRadius::all(px(10)),
                        flex_direction: FlexDirection::Column,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.05, 0.05, 0.11)),
                    BorderColor::all(LINE),
                ))
                .with_children(|frame| {
                    // All but the last row scrolls when the window is too low for it.
                    let body = Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(14),
                        min_height: px(0),
                        // Room for the ring around a button.
                        padding: UiRect::all(px(4)),
                        margin: UiRect::horizontal(px(-4)),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    };
                    // A page drawn again after a choice stays where the player had moved it.
                    let at = scrolled.iter().next().filter(|_| page.wearer.is_some() || page.teaches);
                    frame.spawn((ScrollArea, at.cloned().unwrap_or_default(), body)).with_children(|panel| {
                        panel.spawn((page.title.clone(), text(30.0, LAMP)));
                        for line in &page.lines {
                            panel.spawn((line.clone(), text(20.0, MOONLIGHT)));
                        }
                        // Two to a row, so that they fit however large the text is.
                        for pair in page.choices.chunks(if upright { 1 } else { 2 }) {
                            panel.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
                                for &of in pair {
                                    let one = button(
                                        Action::Change(of),
                                        percent(if upright { 100 } else { 50 }),
                                        16.0,
                                        Label::Choice(of),
                                    );
                                    reach(Action::Change(of), row.spawn(one).id());
                                }
                            });
                        }
                        if page.moves_save {
                            panel.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
                                for (action, id) in
                                    [(Action::Copy, "save-copy"), (Action::Paste, "save-paste")]
                                {
                                    let one = button(action, percent(50), 16.0, Tr::new(id));
                                    reach(action, row.spawn(one).id());
                                }
                            });
                        }
                        if page.teaches {
                            let left = Tr::new("lessons-left")
                                .amount("left", dream.0.lucidity_left() as f64)
                                .amount("all", dream.0.lucidity as f64);
                            panel.spawn((left, text(16.0, MUTED)));
                            for of in 0..LESSONS {
                                let row = button(Action::Learn(of), percent(100), 16.0, lesson(&dream.0, of));
                                let row = panel.spawn(row).id();
                                if dream.0.can_learn(of) {
                                    reach(Action::Learn(of), row);
                                }
                            }
                        }
                        if let Some(hero) = page.wearer {
                            if let Some(worn) = &dream.0.worn[hero] {
                                panel.spawn((Tr::new("keepsakes-worn"), text(16.0, MUTED)));
                                let take_off = Action::TakeOff(hero);
                                let row = button(take_off, percent(100), 16.0, keepsake(worn));
                                reach(take_off, panel.spawn(row).id());
                            }
                            let count = Tr::new("keepsakes-bag").count("count", dream.0.bag.len() as u64);
                            panel.spawn((count.count("most", BAG as u64), text(16.0, MUTED)));
                            for found in &dream.0.bag {
                                let both = Node {
                                    column_gap: px(8),
                                    row_gap: px(6),
                                    flex_wrap: if upright { FlexWrap::Wrap } else { FlexWrap::NoWrap },
                                    justify_content: JustifyContent::End,
                                    ..default()
                                };
                                panel.spawn(both).with_children(|row| {
                                    let wear = Action::Wear(hero, *found);
                                    reach(
                                        wear,
                                        row.spawn(button(wear, percent(100), 16.0, keepsake(found))).id(),
                                    );
                                    let let_go = Action::LetGo(*found);
                                    let price = Tr::new("keepsake-let-go").amount("amount", found.worth());
                                    reach(let_go, row.spawn(button(let_go, px(300), 16.0, price)).id());
                                });
                            }
                        }
                    });
                    frame
                        .spawn(Node {
                            flex_shrink: 0.0,
                            margin: UiRect::top(px(24)),
                            column_gap: px(12),
                            justify_content: JustifyContent::End,
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|row| {
                            if let Some((at, total)) = page.place {
                                let count = Tr::new("page-count").count("at", at).count("total", total);
                                row.spawn((count, text(16.0, MUTED)));
                            }
                            if !page.choices.is_empty() {
                                row.spawn((version(), text(16.0, MUTED)));
                            }
                            let way_out = if page.confirm.is_some() { "cancel" } else { "continue" };
                            let turn =
                                row.spawn(button(Action::TurnPage, auto(), 18.0, Tr::new(way_out))).id();
                            reach(Action::TurnPage, turn);
                            if let Some((label, action)) = &page.confirm {
                                reach(*action, row.spawn(button(*action, auto(), 18.0, label.clone())).id());
                            }
                        });
                });
        });
    // Whoever uses the keyboard stays inside the page; nobody else sees a ring.
    match same.or(first) {
        Some(entity) if visible.0 => focus.set(entity, FocusCause::Navigated),
        _ => focus.clear(),
    }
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
            FloatingNumber { above: unit, place, from: actor.crown(), age: 0.0 },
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
        let Ok(at) = camera.world_to_viewport(view, number.from) else { continue };
        node.left = px(at.x / scale.0 + NUMBER_PLACES[number.place] - 14.0);
        node.top = px(at.y / scale.0 - rise - 30.0);
        colour.0.set_alpha(((NUMBER_SECS - number.age) / 0.35).min(1.0));
        *visibility = Visibility::Inherited;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        i18n::Language,
        sim::{FOE_KINDS, KEEPSAKE_KINDS, RARITIES, STRATA},
    };
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput, NativeKey},
    };

    #[test]
    fn labels_and_pages_fill_every_variable() {
        let mut game = Game::new(4);
        game.fast_forward(7200.0);
        let journal =
            Journal { secs: 7384.0, falls: 2, bonds: 3, memories: 1, keepsakes: 2, ..Journal::default() };
        let kinds = [
            Label::Stratum,
            Label::Depth,
            Label::Foe,
            Label::Reverie,
            Label::Lucidity,
            Label::Level(0),
            Label::HitPoints(0),
            Label::BondRank(0),
            Label::BondCost(0),
            Label::Surge,
            Label::Awaken,
            Label::Memories,
            Label::Wake,
        ];
        let kinds: Vec<Label> = kinds.into_iter().chain(Choice::ALL.map(Label::Choice)).collect();
        let mut settings = Settings::default();
        settings.calm = true;
        let mut fresh = Game::new(4);
        fresh.tends_bonds = false;
        let mut boss = Game::new(4);
        boss.depth = 10;
        let mut texts: Vec<Tr> = [&game, &fresh, &boss]
            .iter()
            .flat_map(|&g| kinds.iter().map(|&k| label(g, &settings, k)).collect::<Vec<_>>())
            .collect();
        texts.push(version());
        let mut ended = game.clone();
        (ended.ended, ended.found) = (true, 3);
        texts.push(label(&ended, &settings, Label::Wake));
        let pages = [
            Page::journal(&journal),
            Page::awaken(&game),
            Page::settings(),
            Page::keepsakes(1),
            Page::wake(),
        ];
        let refusals = [Refused::NotASave, Refused::Damaged, Refused::Newer].map(Page::refused);
        let moves = refusals.into_iter().chain([Page::replace(&game, &fresh)]);
        texts.extend(["save-copy", "save-paste", "copy-title", "copy-done", "copy-failed"].map(Tr::new));
        for page in pages.into_iter().chain(moves).chain(Page::ending(&ended)) {
            texts.push(page.title);
            texts.extend(page.lines);
            texts.extend(page.confirm.map(|(label, _)| label));
        }
        texts.extend([Page::lessons().title, Page::lessons().lines.remove(0)]);
        texts.push(Tr::new("lessons-left").amount("left", 3.0).amount("all", 8.0));
        let mut wise = game.clone();
        wise.lessons = [LESSON_RANKS; LESSONS];
        texts.extend((0..LESSONS).flat_map(|l| [lesson(&game, l), lesson(&wise, l)]));
        let mut facing_it = boss.clone();
        while facing_it.foremost_foe().is_none_or(|f| !f.boss) {
            facing_it.advance(0.1, &mut Vec::new());
        }
        for stratum in 0..STRATA {
            facing_it.depth = 10 * (stratum + 1);
            for actions in [0, 2] {
                facing_it.foes[0].actions = actions;
                texts.push(facing(&facing_it, &facing_it.foes[0]));
            }
        }
        for kind in 0..FOE_KINDS {
            texts.push(facing(&game, &Foe { kind, boss: false, ..facing_it.foes[0].clone() }));
        }
        for kind in 0..KEEPSAKE_KINDS {
            texts.extend((0..RARITIES).map(|rarity| keepsake(&Keepsake { kind, rarity, depth: 30 })));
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
    fn small_windows_stay_readable() {
        let shapes = [
            (1280.0, 720.0, Shape::Wide),
            (1920.0, 1080.0, Shape::Wide),
            (800.0, 450.0, Shape::Short),
            (844.0, 390.0, Shape::Short),
            (667.0, 375.0, Shape::Short),
            (390.0, 844.0, Shape::Upright),
            (360.0, 640.0, Shape::Upright),
            (768.0, 1024.0, Shape::Upright),
        ];
        for (width, height, shape) in shapes {
            let layout = Layout::of(width, height);
            assert_eq!(layout.shape, shape, "{width} x {height}");
            // The smallest text in the interface is 15 high.
            assert!(15.0 * layout.scale > 9.99, "{width} x {height}: {layout:?}");
            assert!(shape == Shape::Wide || layout.button_height() * layout.scale > 31.99);
        }
        assert_eq!(Layout::of(1280.0, 720.0).scale, 1.0);
    }

    #[test]
    fn a_button_lifted_after_scrolling_is_not_pressed() {
        let mut app = keyboard(late_game());
        app.world_mut().resource_mut::<Dragged>().0 = true;
        let entity = app.world_mut().spawn(Action::Settings).id();
        app.world_mut().trigger(Activate { entity });
        app.update();
        assert_eq!(pages(&app), 0);
        app.world_mut().resource_mut::<Dragged>().0 = false;
        app.world_mut().trigger(Activate { entity });
        app.update();
        assert_eq!(pages(&app), 1);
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
            .init_resource::<Settings>()
            .init_resource::<Pages>()
            .init_resource::<Dragged>()
            .init_resource::<Clipboard>()
            .init_resource::<Pasted>()
            .add_message::<TakeOver>()
            .add_message::<Happened>()
            .add_observer(activate);
        app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
        let change = [Choice::Language, Choice::TextSize, Choice::Motion, Choice::Screen].map(Action::Change);
        for action in change.into_iter().chain([Action::Bond(2), Action::TurnPage, Action::AskAwaken]) {
            let entity = app.world_mut().spawn(action).id();
            app.world_mut().trigger(Activate { entity });
            app.update();
        }
        let world = app.world();
        assert_eq!(world.resource::<Dream>().0.heroes[2].bond, 1);
        assert_eq!(world.resource::<Locale>().language(), Language::TraditionalChinese);
        let settings = world.resource::<Settings>();
        assert_eq!((settings.text_percent(), settings.calm, settings.fullscreen), (115, true, true));
        // The page was turned, and awakening is not on offer at depth 1.
        assert!(world.resource::<Pages>().0.is_empty());
    }

    /// The HUD without a renderer, with a window to send keys to.
    fn keyboard(game: Game) -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            bevy::input::InputPlugin,
            bevy::input_focus::InputFocusPlugin,
            bevy::input_focus::InputDispatchPlugin,
            bevy::ui_widgets::ButtonPlugin,
        ))
        .insert_resource(Dream(game))
        .insert_resource(Locale::new(Language::English))
        .insert_resource(Portraits(std::array::from_fn(|_| Handle::default())))
        .init_resource::<Settings>()
        .init_resource::<Pages>()
        .init_resource::<Layout>()
        .init_resource::<Dragged>()
        .init_resource::<Clipboard>()
        .init_resource::<Pasted>()
        .add_message::<TakeOver>()
        .add_message::<Happened>()
        .add_observer(activate)
        .add_systems(Startup, build)
        .add_systems(
            Update,
            (press_keys, walk_buttons, read_paste, enable_buttons, follow_bag, show_page, arrange).chain(),
        );
        app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
        app.update();
        app
    }

    fn send(app: &mut App, key_code: KeyCode, state: ButtonState) {
        let window =
            app.world_mut().query_filtered::<Entity, With<Window>>().single(app.world()).expect("one window");
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
        app.update();
    }

    fn press(app: &mut App, key_code: KeyCode) {
        send(app, key_code, ButtonState::Pressed);
        send(app, key_code, ButtonState::Released);
    }

    fn focused(app: &App) -> Option<Action> {
        app.world().get::<Action>(app.world().resource::<InputFocus>().get()?).copied()
    }

    fn pages(app: &App) -> usize {
        app.world().resource::<Pages>().0.len()
    }

    /// A game far enough to awaken, with a full Surge and a fight to use it in.
    fn late_game() -> Game {
        let mut game = Game::new(4);
        while game.cleared < AWAKEN_DEPTH || !game.surge_ready() {
            game.fast_forward(1.0);
            for hero in 0..HEROES {
                game.deepen_bond(hero);
            }
        }
        game
    }

    #[test]
    fn an_awakening_needs_no_mouse() {
        let mut app = keyboard(late_game());
        for _ in 0..20 {
            press(&mut app, KeyCode::Tab);
            if focused(&app) == Some(Action::AskAwaken) {
                break;
            }
        }
        assert_eq!(focused(&app), Some(Action::AskAwaken));
        press(&mut app, KeyCode::Enter);
        assert_eq!(pages(&app), 1);
        // The focus goes round inside the page and starts on the harmless button.
        for expected in [Action::TurnPage, Action::Awaken, Action::TurnPage, Action::Awaken] {
            assert_eq!(focused(&app), Some(expected));
            press(&mut app, KeyCode::Tab);
        }
        send(&mut app, KeyCode::ShiftLeft, ButtonState::Pressed);
        press(&mut app, KeyCode::Tab);
        send(&mut app, KeyCode::ShiftLeft, ButtonState::Released);
        assert_eq!(focused(&app), Some(Action::Awaken));
        press(&mut app, KeyCode::Enter);
        assert_eq!(app.world().resource::<Dream>().0.awakenings, 1);
        assert_eq!(pages(&app), 0);
        assert_eq!(focused(&app), Some(Action::AskAwaken), "the focus goes back where it was");
    }

    #[test]
    fn one_press_of_space_does_one_thing() {
        let mut app = keyboard(late_game());
        let surge = |app: &App| app.world().resource::<Dream>().0.surge;
        app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
        app.update();
        press(&mut app, KeyCode::Space);
        assert_eq!((pages(&app), surge(&app)), (0, 1.0), "it turned the page only");
        while focused(&app) != Some(Action::Settings) {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::Space);
        assert_eq!((pages(&app), surge(&app)), (1, 1.0), "it opened the settings only");
        press(&mut app, KeyCode::Escape);
        assert_eq!(focused(&app), Some(Action::Settings));
        press(&mut app, KeyCode::Escape);
        assert_eq!(focused(&app), None);
        press(&mut app, KeyCode::Space);
        assert_eq!((pages(&app), surge(&app)), (0, 0.0), "it released the Surge");
    }

    #[test]
    fn the_ending_asks_first_and_can_be_read_again() {
        let reach = |app: &mut App| {
            for _ in 0..20 {
                press(app, KeyCode::Tab);
                if focused(app) == Some(Action::AskWake) {
                    return true;
                }
            }
            false
        };
        let mut game = late_game();
        game.memories = MEMORIES - 1;
        assert!(!reach(&mut keyboard(game.clone())), "one memory is missing");

        game.memories = MEMORIES;
        let mut app = keyboard(game.clone());
        assert!(reach(&mut app));
        press(&mut app, KeyCode::Enter);
        assert_eq!(focused(&app), Some(Action::TurnPage), "it starts on the harmless button");
        press(&mut app, KeyCode::Escape);
        assert_eq!(app.world().resource::<Dream>().0, game, "nothing happened");

        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Tab);
        assert_eq!(focused(&app), Some(Action::Wake));
        press(&mut app, KeyCode::Enter);
        let total = ENDING_PAGES as usize + 2;
        assert_eq!(pages(&app), total);
        assert!(app.world().resource::<Pages>().awake());
        for _ in 0..total {
            press(&mut app, KeyCode::Enter);
        }
        assert_eq!(pages(&app), 0);
        assert!(!app.world().resource::<Pages>().awake());
        game.ended = true;
        assert_eq!(app.world().resource::<Dream>().0, game, "the dream goes on where it was");

        assert_eq!(focused(&app), Some(Action::AskWake));
        press(&mut app, KeyCode::Enter);
        assert_eq!(pages(&app), total, "the second time it does not ask");
    }

    #[test]
    fn keepsakes_are_worn_and_let_go_on_their_page() {
        let (first, second) =
            (Keepsake { kind: 0, rarity: 2, depth: 9 }, Keepsake { kind: 1, rarity: 0, depth: 9 });
        let mut game = Game::new(4);
        game.bag = vec![first, second];
        let mut app = keyboard(game);
        while focused(&app) != Some(Action::Keepsakes(1)) {
            press(&mut app, KeyCode::Tab);
        }
        press(&mut app, KeyCode::Enter);
        assert_eq!(focused(&app), Some(Action::Wear(1, first)));
        press(&mut app, KeyCode::Enter);
        let game = |app: &App| app.world().resource::<Dream>().0.clone();
        assert_eq!((game(&app).worn[1], game(&app).bag), (Some(first), vec![second]));
        assert_eq!(focused(&app), Some(Action::TakeOff(1)), "the page shows what is worn now");
        press(&mut app, KeyCode::Tab);
        press(&mut app, KeyCode::Tab);
        assert_eq!(focused(&app), Some(Action::LetGo(second)));

        // A find while the page is open does not move the focus.
        app.world_mut().resource_mut::<Dream>().0.bag.insert(0, first);
        app.update();
        assert_eq!(focused(&app), Some(Action::LetGo(second)));
        press(&mut app, KeyCode::Enter);
        assert_eq!((game(&app).reverie, game(&app).bag), (second.worth(), vec![first]));
    }

    #[test]
    fn lessons_are_bought_on_their_page() {
        let game = |app: &App| app.world().resource::<Dream>().0.clone();
        let mut start = Game::new(4);
        let mut app = keyboard(start.clone());
        press(&mut app, KeyCode::Tab);
        assert_eq!(focused(&app), Some(Action::Settings), "without Lucidity there is nothing to open");

        start.lucidity = 12;
        let mut app = keyboard(start);
        press(&mut app, KeyCode::Tab);
        assert_eq!(focused(&app), Some(Action::Lessons));
        press(&mut app, KeyCode::Enter);
        assert_eq!(focused(&app), Some(Action::Learn(0)));
        press(&mut app, KeyCode::Enter);
        assert_eq!((game(&app).lessons, game(&app).lucidity_left()), ([1, 0, 0, 0, 0], 9));
        assert_eq!(focused(&app), Some(Action::Learn(0)), "it stays there for the next rank");
        press(&mut app, KeyCode::Enter);
        assert_eq!(focused(&app), Some(Action::Learn(1)), "the third rank costs too much");
        press(&mut app, KeyCode::Enter);
        assert_eq!((game(&app).lessons, game(&app).lucidity_left()), ([2, 1, 0, 0, 0], 0));
        assert_eq!(focused(&app), Some(Action::TurnPage), "nothing is left to spend");
        press(&mut app, KeyCode::Enter);
        assert_eq!((pages(&app), focused(&app)), (0, Some(Action::Lessons)));
    }

    #[test]
    fn a_pasted_save_waits_for_a_yes() {
        let theirs = Save::new(late_game(), Language::English, Settings::default(), 5.0);
        let text = save::to_text(&theirs).unwrap();
        // The system's clipboard is left alone: the answer is put where it would arrive.
        let paste = |app: &mut App, text: &str| {
            press(app, KeyCode::KeyO);
            *app.world_mut().resource_mut::<Pasted>() =
                Pasted::Asked(ClipboardRead::Ready(Ok(text.to_owned())));
            app.update();
            assert_eq!(pages(app), 1, "in place of the settings");
        };
        let taken = |app: &mut App| {
            let mut messages = app.world_mut().resource_mut::<Messages<TakeOver>>();
            messages.drain().map(|TakeOver(save)| *save).collect::<Vec<_>>()
        };
        let mut app = keyboard(Game::new(1));
        press(&mut app, KeyCode::Tab);

        paste(&mut app, &text[..500]);
        assert!(!matches!(*app.world().resource::<Pasted>(), Pasted::Ready(_)));
        press(&mut app, KeyCode::Enter);
        assert_eq!(pages(&app), 0);

        paste(&mut app, &text);
        assert_eq!(focused(&app), Some(Action::TurnPage), "it starts on the harmless button");
        press(&mut app, KeyCode::Escape);
        assert!(taken(&mut app).is_empty());

        paste(&mut app, &text);
        press(&mut app, KeyCode::Tab);
        assert_eq!(focused(&app), Some(Action::Replace));
        press(&mut app, KeyCode::Enter);
        assert_eq!(taken(&mut app), [theirs]);
        assert_eq!(pages(&app), 0);
    }

    #[test]
    fn keys_open_memories_and_deepen_bonds() {
        let mut game = late_game();
        game.reverie = game.bond_cost(2);
        let (memories, bond) = (game.memories as usize, game.heroes[2].bond);
        assert!(memories > 1);
        let mut app = keyboard(game);
        press(&mut app, KeyCode::KeyM);
        assert_eq!(pages(&app), memories);
        press(&mut app, KeyCode::Digit3);
        assert_eq!(app.world().resource::<Dream>().0.heroes[2].bond, bond, "a page is open");
        press(&mut app, KeyCode::Escape);
        assert_eq!(pages(&app), 0, "they close together");
        press(&mut app, KeyCode::Digit3);
        assert_eq!(app.world().resource::<Dream>().0.heroes[2].bond, bond + 1);
    }
}
