//! Pages shown over the game: the story, the journal, questions, and what is chosen
//! for the party.

use super::{
    Action, book,
    labels::{Choice, Label, keepsake, lesson, second_art, version, vow},
    layout::{Layout, Shape},
    widgets::{LAMP, LINE, MOONLIGHT, MUTED, button, text},
};
use crate::{
    app::Dream,
    i18n::{Language, Locale, Tr},
    save::Refused,
    settings::Settings,
    sim::{BAG, Game, HEROES, Journal, Keepsake, LESSONS, VOWS},
    stage::{FoeArt, KeepsakeArt},
};
use bevy::{
    input_focus::{FocusCause, InputFocus, InputFocusVisible},
    picking::events::{PointerDrag, PointerDragEnd},
    prelude::*,
    ui_widgets::ScrollArea,
};
use std::collections::VecDeque;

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

/// What the player can do on a page. A new kind needs a constructor of [Page], and a
/// function that draws it, called in [show_page].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Offer {
    /// It is only read.
    Nothing,
    /// The settings, and taking the save along.
    Settings,
    Languages,
    /// What can be learned for Lucidity.
    Lessons,
    /// What this hero can wear.
    Keepsakes(usize),
    /// Vows for the next sleep.
    Vows,
    /// The two answers to this meeting.
    Meeting(u32),
    /// The parts of the book, which are only read.
    Foes,
    Finds,
    Meetings,
    Goals,
}

impl Offer {
    /// A choice on it changes what it shows, and then it stays where the player had moved it.
    fn is_drawn_again(self) -> bool {
        matches!(self, Self::Lessons | Self::Vows | Self::Keepsakes(_))
    }
}

/// A page of story, shown over the game until it is turned.
#[derive(Clone, Debug)]
pub struct Page {
    pub(super) title: Tr,
    pub(super) lines: Vec<Tr>,
    pub(super) confirm: Option<(Tr, Action)>,
    /// What a journal page tells, so that the next gap can be added to it.
    pub(super) journal: Option<Journal>,
    /// What can be done on it, between its text and the way out.
    pub(super) offer: Offer,
    /// Its place, from 1, among pages opened together, and how many those are.
    pub(super) place: Option<(u32, u32)>,
    /// Takes place in the room, which the stage then lights.
    pub(super) awake: bool,
}

/// Pages of story in the ending, before the credits.
pub const ENDING_PAGES: u32 = 4;

/// Where the save that could not be read is kept: in a folder, or in the browser.
pub(super) fn set_aside(browser: bool) -> Tr {
    Tr::new(if browser { "notice-set-aside-browser" } else { "notice-set-aside" })
}

impl Page {
    pub fn new(title: &'static str, lines: impl IntoIterator<Item = Tr>) -> Self {
        Self::titled(Tr::new(title), lines.into_iter().collect())
    }

    fn titled(title: Tr, lines: Vec<Tr>) -> Self {
        Self { title, lines, confirm: None, journal: None, offer: Offer::Nothing, place: None, awake: false }
    }

    pub fn notice(notice: Notice) -> Self {
        Self::new(
            "notice-title",
            [match notice {
                Notice::NotSaving => Tr::new("notice-not-saving"),
                Notice::SetAside => set_aside(cfg!(target_arch = "wasm32")),
                Notice::AlreadyOpen => Tr::new("notice-already-open"),
            }],
        )
    }

    pub fn memory(index: u32) -> Self {
        Self::titled(Tr::new(format!("memory-{index}-title")), vec![Tr::new(format!("memory-{index}-text"))])
    }

    pub(super) fn wake() -> Self {
        Self {
            confirm: Some((Tr::new("wake"), Action::Wake)),
            ..Self::new("wake-title", [Tr::new("wake-text"), Tr::new("wake-hint")])
        }
    }

    /// The story's last pages, the sleep in numbers, and the credits.
    pub(super) fn ending(game: &Game) -> Vec<Self> {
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

    pub(super) fn keepsakes(hero: usize) -> Self {
        let title = Tr::new("keepsakes-title").message("hero", format!("hero-{hero}"));
        Self { offer: Offer::Keepsakes(hero), ..Self::titled(title, vec![Tr::new("keepsakes-hint")]) }
    }

    pub(super) fn lessons() -> Self {
        Self { offer: Offer::Lessons, ..Self::new("lessons-title", [Tr::new("lessons-hint")]) }
    }

    pub(super) fn meeting(kind: u32) -> Self {
        let title = Tr::new(format!("meeting-{kind}"));
        Self {
            offer: Offer::Meeting(kind),
            ..Self::titled(title, vec![Tr::new(format!("meeting-{kind}-text"))])
        }
    }

    /// The four parts of the book.
    pub(super) fn book() -> [Self; 4] {
        let parts = [
            ("book-foes", Offer::Foes),
            ("book-finds", Offer::Finds),
            ("book-meetings", Offer::Meetings),
            ("book-goals", Offer::Goals),
        ];
        let mut at = 0;
        parts.map(|(title, offer)| {
            at += 1;
            Self { offer, place: Some((at, 4)), ..Self::titled(Tr::new(title), Vec::new()) }
        })
    }

    /// What the gamepad does is told to whoever has one.
    pub(super) fn settings(gamepad: bool) -> Self {
        let mut lines = vec![Tr::new("settings-keys")];
        if gamepad {
            lines.insert(0, Tr::new("settings-gamepad"));
        }
        Self { offer: Offer::Settings, ..Self::titled(Tr::new("settings"), lines) }
    }

    pub(super) fn languages() -> Self {
        Self { offer: Offer::Languages, ..Self::new("languages-title", []) }
    }

    /// Asks before a pasted save takes the place of this one.
    pub(super) fn replace(ours: &Game, pasted: &Game) -> Self {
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

    pub(super) fn refused(why: Refused) -> Self {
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
        let minutes = ((journal.secs / 60.0) as u64).max(1);
        let mut lines = vec![
            Tr::new("journal-time").count("hours", minutes / 60).count("minutes", minutes % 60),
            Tr::new("journal-depth").count("from", journal.from_depth).count("to", journal.to_depth),
            Tr::new("journal-victories").count("count", journal.victories),
            Tr::new("journal-falls").count("count", journal.falls),
            Tr::new("journal-gains").amount("reverie", journal.reverie).count("levels", journal.levels),
        ];
        if journal.awakenings > 0 {
            let told = Tr::new("journal-awakenings").count("count", journal.awakenings);
            lines.insert(1, told.amount("lucidity", journal.lucidity as f64));
        }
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

    pub(super) fn awaken(game: &Game) -> Self {
        let gain = game.awaken_gain();
        let mut lines = vec![Tr::new("awaken-text").amount("amount", gain as f64), Tr::new("awaken-hint")];
        if game.could_learn_with(game.lucidity_left() + gain) {
            lines.push(Tr::new("awaken-lesson"));
        }
        Self {
            offer: if game.ended { Offer::Vows } else { Offer::Nothing },
            confirm: Some((Tr::new("awaken").amount("amount", gain as f64), Action::Awaken)),
            ..Self::new("awaken-title", lines)
        }
    }
}

/// Pages waiting to be read; the first one is on screen.
#[derive(Resource, Default)]
pub struct Pages(pub(super) VecDeque<Page>);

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

    /// No page is on screen.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn close(&mut self) {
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

#[derive(Component)]
pub(super) struct PageRoot;

/// A finger moved the page, so lifting it does not press the button below it.
#[derive(Resource, Default)]
pub(super) struct Dragged(pub(super) bool);

/// Moves a page that is longer than the window with the finger.
pub(super) fn drag_page(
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

pub(super) fn end_drag(_: On<PointerDragEnd>, mut dragged: ResMut<Dragged>) {
    dragged.0 = false;
}

/// Draws the page of keepsakes again when they change, by the player or by a find.
pub(super) fn follow_bag(
    dream: Res<Dream>,
    mut pages: ResMut<Pages>,
    mut shown: Local<([Option<Keepsake>; HEROES], Vec<Keepsake>)>,
) {
    if shown.0 == dream.0.worn && shown.1 == dream.0.bag {
        return;
    }
    *shown = (dream.0.worn, dream.0.bag.clone());
    if pages.0.front().is_some_and(|p| matches!(p.offer, Offer::Keepsakes(_))) {
        pages.set_changed();
    }
}

/// The question whether to awaken goes with the sleep it was about, which may end by itself,
/// and tells what an awakening would give now; the page of lessons shows what there is to spend.
pub(super) fn follow_sleep(dream: Res<Dream>, mut pages: ResMut<Pages>, mut shown: Local<(u32, u64, u64)>) {
    let game = &dream.0;
    let now = (game.awakenings, game.lucidity_left(), game.awaken_gain());
    let before = std::mem::replace(&mut *shown, now);
    let asks = |page: &Page| matches!(page.confirm, Some((_, Action::Awaken)));
    if before.0 != now.0 && pages.0.iter().any(asks) {
        pages.0.retain(|page| !asks(page));
    } else if before.2 != now.2 && pages.0.iter().any(asks) {
        // A page over the question is not drawn again, which would lose its scroll and focus.
        let front = pages.0.front().is_some_and(asks);
        for page in pages.bypass_change_detection().0.iter_mut().filter(|page| asks(page)) {
            *page = Page { place: page.place, ..Page::awaken(game) };
        }
        if front {
            pages.set_changed();
        }
    } else if before != now && pages.0.front().is_some_and(|p| matches!(p.offer, Offer::Lessons)) {
        pages.set_changed();
    }
}

/// Whoever went by cannot be answered any more.
pub(super) fn follow_meeting(dream: Res<Dream>, mut pages: ResMut<Pages>) {
    let waits = dream.0.meeting.map(|meeting| meeting.kind);
    let gone = |page: &Page| matches!(page.offer, Offer::Meeting(kind) if Some(kind) != waits);
    if pages.0.iter().any(gone) {
        pages.0.retain(|page| !gone(page));
    }
}

/// Where the focus goes when a page is drawn.
struct Reach {
    /// What the button in use does. It keeps the focus when the page is only drawn again.
    in_use: Option<Action>,
    first: Option<Entity>,
    same: Option<Entity>,
}

impl Reach {
    fn add(&mut self, action: Action, button: Entity) {
        self.first.get_or_insert(button);
        if Some(action) == self.in_use {
            self.same = Some(button);
        }
    }
}

pub(super) fn show_page(
    mut commands: Commands,
    dream: Res<Dream>,
    pages: Res<Pages>,
    roots: Query<Entity, With<PageRoot>>,
    actions: Query<&Action>,
    mut focus: ResMut<InputFocus>,
    visible: Res<InputFocusVisible>,
    layout: Res<Layout>,
    (locale, settings): (Res<Locale>, Res<Settings>),
    foe_art: Res<FoeArt>,
    keepsake_art: Res<KeepsakeArt>,
    scrolled: Query<&ScrollPosition, With<ScrollArea>>,
    // The button the keyboard was on when the first page opened.
    mut before: Local<Option<Entity>>,
    mut drawn: Local<(Shape, Option<Offer>)>,
) {
    if !pages.is_changed() && drawn.0 == layout.shape {
        return;
    }
    let offer = pages.0.front().map(|page| page.offer);
    let before_this = std::mem::replace(&mut *drawn, (layout.shape, offer)).1;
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
    let in_use = match focus.get().and_then(|e| actions.get(e).ok()).copied() {
        // From the list back to what opened it.
        Some(Action::Speak(_)) if before_this != offer => Some(Action::Change(Choice::Language)),
        // Every page has a way out, but that is not where another one starts.
        Some(Action::TurnPage) if before_this != offer => None,
        action => action,
    };
    let mut reach = Reach { in_use, first: None, same: None };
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
                        width: px(if page.offer == Offer::Nothing { 620 } else { 760 }),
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
                        min_height: px(0),
                        // Room for the ring around a button.
                        padding: UiRect::all(px(4)),
                        margin: UiRect::horizontal(px(-4)),
                        overflow: Overflow::scroll_y(),
                        ..default()
                    };
                    // A page drawn again after a choice stays where the player had moved it.
                    let at = scrolled.iter().next().filter(|_| page.offer.is_drawn_again());
                    // What scrolls keeps its height, or a button with two lines shrinks to one.
                    let content = Node {
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.0,
                        row_gap: px(14),
                        ..default()
                    };
                    frame.spawn((ScrollArea, at.cloned().unwrap_or_default(), body)).with_children(|area| {
                        area.spawn(content).with_children(|panel| {
                            panel.spawn((page.title.clone(), text(30.0, LAMP)));
                            for line in &page.lines {
                                panel.spawn((line.clone(), text(20.0, MOONLIGHT)));
                            }
                            match page.offer {
                                Offer::Nothing => {}
                                Offer::Settings => offer_settings(panel, upright, &mut reach),
                                Offer::Languages => {
                                    let now = (!settings.follows_system()).then(|| locale.language());
                                    offer_languages(panel, now, &mut reach);
                                }
                                Offer::Lessons => offer_lessons(panel, &dream.0, &mut reach),
                                Offer::Vows => offer_vows(panel, &dream.0, &mut reach),
                                Offer::Keepsakes(hero) => {
                                    offer_keepsakes(panel, &dream.0, hero, upright, &mut reach);
                                }
                                Offer::Foes => book::show_foes(panel, &dream.0, &foe_art, upright),
                                Offer::Finds => book::show_finds(panel, &dream.0, &keepsake_art, upright),
                                Offer::Meeting(_) => offer_answers(panel, &mut reach),
                                Offer::Meetings => book::show_meetings(panel, &dream.0),
                                Offer::Goals => book::show_goals(panel, &dream.0),
                            }
                        });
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
                            if page.offer == Offer::Settings {
                                row.spawn((version(), text(16.0, MUTED)));
                            }
                            let way_out = if page.confirm.is_some() { "cancel" } else { "continue" };
                            let turn =
                                row.spawn(button(Action::TurnPage, auto(), 18.0, Tr::new(way_out))).id();
                            reach.add(Action::TurnPage, turn);
                            if let Some((label, action)) = &page.confirm {
                                reach.add(
                                    *action,
                                    row.spawn(button(*action, auto(), 18.0, label.clone())).id(),
                                );
                            }
                        });
                });
        });
    // Whoever uses the keyboard stays inside the page; nobody else sees a ring.
    match reach.same.or(reach.first) {
        Some(entity) if visible.0 => focus.set(entity, FocusCause::Navigated),
        _ => focus.clear(),
    }
}

fn offer_settings(panel: &mut ChildSpawnerCommands, upright: bool, reach: &mut Reach) {
    // Two to a row, so that they fit however large the text is.
    for pair in Choice::ALL.chunks(if upright { 1 } else { 2 }) {
        panel.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
            for &of in pair {
                let width = percent(if upright { 100 } else { 50 });
                let one = button(Action::Change(of), width, 16.0, Label::Choice(of));
                reach.add(Action::Change(of), row.spawn(one).id());
            }
        });
    }
    panel.spawn(Node { column_gap: px(10), ..default() }).with_children(|row| {
        for (action, id) in [(Action::Copy, "save-copy"), (Action::Paste, "save-paste")] {
            let one = button(action, percent(50), 16.0, Tr::new(id));
            reach.add(action, row.spawn(one).id());
        }
    });
}

/// Every language by its own name, after that of the system.
fn offer_languages(panel: &mut ChildSpawnerCommands, now: Option<Language>, reach: &mut Reach) {
    for of in std::iter::once(None).chain(Language::ALL.map(Some)) {
        let language = of.unwrap_or_else(Language::of_system);
        let label = Tr::new(if of.is_none() { "language-system" } else { "language-one" })
            .text("name", language.name())
            .count("ai", u32::from(language.by_ai()))
            .count("chosen", u32::from(of == now));
        let row = panel.spawn(button(Action::Speak(of), percent(100), 16.0, label)).id();
        reach.add(Action::Speak(of), row);
    }
}

fn offer_lessons(panel: &mut ChildSpawnerCommands, game: &Game, reach: &mut Reach) {
    let left = Tr::new("lessons-left")
        .amount("left", game.lucidity_left() as f64)
        .amount("all", game.lucidity as f64);
    panel.spawn((left, text(16.0, MUTED)));
    for of in 0..LESSONS {
        let row = button(Action::Learn(of), percent(100), 16.0, lesson(game, of));
        let row = panel.spawn(row).id();
        if game.can_learn(of) {
            reach.add(Action::Learn(of), row);
        }
    }
    panel.spawn((Tr::new("arts-hint"), text(16.0, MUTED)));
    for hero in 0..HEROES {
        let row = button(Action::Art(hero), percent(100), 16.0, second_art(game, hero));
        let row = panel.spawn(row).id();
        if game.can_choose_art(hero) {
            reach.add(Action::Art(hero), row);
        }
    }
}

/// What they bring follows the depth, and the party goes on while the player reads.
fn offer_answers(panel: &mut ChildSpawnerCommands, reach: &mut Reach) {
    for of in 0..2 {
        let row = button(Action::Answer(of), percent(100), 16.0, Label::Answer(of));
        reach.add(Action::Answer(of), panel.spawn(row).id());
    }
}

fn offer_vows(panel: &mut ChildSpawnerCommands, game: &Game, reach: &mut Reach) {
    panel.spawn((Tr::new("vows-hint"), text(16.0, MUTED)));
    for of in 0..VOWS {
        let row = button(Action::Vow(of), percent(100), 16.0, vow(game, of));
        reach.add(Action::Vow(of), panel.spawn(row).id());
    }
}

fn offer_keepsakes(
    panel: &mut ChildSpawnerCommands,
    game: &Game,
    hero: usize,
    upright: bool,
    reach: &mut Reach,
) {
    if let Some(worn) = &game.worn[hero] {
        panel.spawn((Tr::new("keepsakes-worn"), text(16.0, MUTED)));
        let take_off = Action::TakeOff(hero);
        let row = panel.spawn(button(take_off, percent(100), 16.0, keepsake(worn))).id();
        // A full bag has no room for it.
        if game.bag.len() < BAG {
            reach.add(take_off, row);
        }
    }
    let count = Tr::new("keepsakes-bag").count("count", game.bag.len() as u64);
    panel.spawn((count.count("most", BAG as u64), text(16.0, MUTED)));
    for found in &game.bag {
        let both = Node {
            column_gap: px(8),
            row_gap: px(6),
            flex_wrap: if upright { FlexWrap::Wrap } else { FlexWrap::NoWrap },
            justify_content: JustifyContent::End,
            ..default()
        };
        panel.spawn(both).with_children(|row| {
            let wear = Action::Wear(hero, *found);
            reach.add(wear, row.spawn(button(wear, percent(100), 16.0, keepsake(found))).id());
            let let_go = Action::LetGo(*found);
            let price = Tr::new("keepsake-let-go").amount("amount", found.worth());
            reach.add(let_go, row.spawn(button(let_go, px(300), 16.0, price)).id());
        });
    }
}
