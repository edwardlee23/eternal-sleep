//! The interface: status and the party's cards, and what each button does.

mod book;
mod keys;
mod labels;
mod layout;
mod numbers;
mod pad;
mod pages;
mod speech;
mod talk;
#[cfg(test)]
mod tests;
mod widgets;

pub use layout::{Layout, Shape};
pub use pages::{ENDING_PAGES, Notice, Page, Pages};

use crate::{
    app::{Dream, Happened, TakeOver},
    i18n::{Language, Locale, Tr},
    save::{self, Refused, Save},
    settings::Settings,
    sim::{BAG, Event, Keepsake, Phase},
    stage::{KeepsakeArt, Portraits},
};
use bevy::{
    clipboard::{Clipboard, ClipboardRead},
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::Activate,
};
use book::{GoalLine, tell_goals};
use keys::{press_keys, scroll_page, walk_buttons};
use labels::{Choice, Label, show_foe, write_labels};
use layout::{Part, arrange, fit_window};
use numbers::{float_numbers, spawn_numbers};
use pad::press_pad;
use pages::{Dragged, Offer, drag_page, end_drag, follow_bag, follow_meeting, follow_sleep, show_page};
use talk::{talk, talk_line};
use widgets::{GAUGE, HEALTH, LAMP, MOONLIGHT, MUTED, bar, button, paint_buttons, panel, set_text, text};

pub fn plugin(app: &mut App) {
    #[cfg(target_arch = "wasm32")]
    app.add_systems(PostUpdate, speech::tell_focus.after(speech::name_controls));
    app.init_resource::<Layout>().init_resource::<Dragged>().init_resource::<Pasted>();
    app.add_systems(PostStartup, (build, speech::spawn_news))
        .add_systems(
            PostUpdate,
            (speech::tell, speech::name_controls)
                .after(crate::i18n::translate)
                .before(bevy::a11y::AccessibilitySystems::Update),
        )
        .add_observer(activate)
        .add_observer(drag_page)
        .add_observer(end_drag)
        .init_resource::<widgets::Fonts>()
        .add_systems(
            Update,
            (
                (press_keys, press_pad).chain(),
                walk_buttons,
                scroll_page,
                fit_window,
                read_paste,
                enable_buttons,
                paint_buttons,
                fill_bars,
                write_labels,
                show_worn,
                show_wake,
                (show_vows, show_meeting),
                show_foe,
                (tell_goals, talk).chain(),
                (follow_bag, follow_sleep, follow_meeting),
                show_page,
                arrange,
                spawn_numbers,
                float_numbers,
                // After everything that makes texts.
                set_text,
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
    /// Opens what the party met, found and did.
    Book,
    /// Opens the page of whoever waits beside the way, and gives one of the answers.
    Meeting,
    Answer(usize),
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
    /// Learns a hero's second art, or changes which of the two is used.
    Art(usize),
    /// Takes a vow for the next sleep, or gives it up.
    Vow(usize),
    Settings,
    Change(Choice),
    /// Goes on in this language, or in that of the system.
    Speak(Option<Language>),
    /// Puts the save on the clipboard, or looks for one there.
    Copy,
    Paste,
    /// Goes on with the pasted save.
    Replace,
    TurnPage,
    /// Turns the page, or puts away all that were opened together.
    ClosePage,
}

#[derive(Component, Clone, Copy)]
enum Bar {
    Health(usize),
    Gauge(usize),
    Surge,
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

/// The name of the place. A phone on its side has no room for it while somebody waits.
#[derive(Component)]
struct PlaceName;

/// On screen only while somebody waits for an answer, and where the shape of the window has
/// room: under the line about the foe, instead of the name of the place, or above the cards.
#[derive(Component)]
struct MeetingButton(Shape);

fn meeting_button(shape: Shape) -> impl Bundle {
    let place = Node { margin: UiRect::vertical(px(8)), max_width: px(230), ..default() };
    let place = if shape == Shape::Upright {
        Node { align_self: AlignSelf::Center, max_width: auto(), ..place }
    } else {
        place
    };
    let label = button(Action::Meeting, auto(), 15.0, Label::Meeting);
    (MeetingButton(shape), Pickable::IGNORE, place, children![label])
}

/// On screen only when the party keeps a vow.
#[derive(Component)]
struct VowLine;

#[derive(Component)]
struct FoeLine;

/// Everything that is always on screen.
#[derive(Component)]
struct HudRoot;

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
                        meeting_button(Shape::Short),
                        (
                            PlaceName,
                            Label::Stratum,
                            text(32.0, MOONLIGHT),
                            TextShadow::default(),
                            Node::default()
                        ),
                        (Label::Depth, text(19.0, MUTED), TextShadow::default()),
                        (
                            VowLine,
                            Label::Vows,
                            text(15.0, LAMP),
                            TextShadow::default(),
                            Node { max_width: px(265), ..default() },
                        ),
                        (
                            FoeLine,
                            Part::Foe,
                            Label::Foe,
                            text(15.0, MUTED),
                            TextShadow::default(),
                            // As high with one line as with two.
                            Node { min_height: px(48), ..default() },
                        ),
                        meeting_button(Shape::Wide),
                    ],
                ));
                let counters =
                    Node { column_gap: px(18), row_gap: px(8), align_items: AlignItems::Center, ..default() };
                top.spawn((Part::Counters, counters)).with_children(|right| {
                    right.spawn((Label::Reverie, text(21.0, LAMP), TextShadow::default()));
                    right.spawn(button(Action::Lessons, auto(), 16.0, Label::Lucidity));
                    right.spawn(button(Action::Memories, auto(), 16.0, Label::Memories));
                    right.spawn(button(Action::Book, auto(), 16.0, Tr::new("book")));
                    right.spawn(button(Action::Settings, auto(), 16.0, Tr::new("settings")));
                });
            });

            root.spawn((
                GoalLine::default(),
                Tr::new("foe-none"),
                text(18.0, LAMP),
                TextShadow::default(),
                Visibility::Hidden,
                // Right above the cards, whether or not it says anything.
                Node {
                    align_self: AlignSelf::Center,
                    margin: UiRect::new(auto(), auto(), auto(), px(8)),
                    ..default()
                },
                Pickable::IGNORE,
            ));

            root.spawn(talk_line());
            root.spawn(meeting_button(Shape::Upright));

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
    gamepads: Query<(), With<Gamepad>>,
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
        Action::Book => {
            if pages.0.is_empty() {
                pages.0.extend(Page::book());
            }
        }
        Action::Meeting => {
            if pages.0.is_empty()
                && let Some(meeting) = game.meeting
            {
                pages.push(Page::meeting(meeting.kind));
            }
        }
        Action::Answer(answer) => {
            let mut events = Vec::new();
            if game.answer(answer, &mut events) {
                pages.turn();
            }
            happened.write_batch(events.into_iter().map(Happened));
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
        Action::Art(hero) => {
            if game.choose_art(hero) {
                pages.set_changed();
            }
        }
        Action::Vow(vow) => {
            if game.choose_vow(vow) {
                pages.set_changed();
            }
        }
        Action::Settings => {
            if pages.0.is_empty() {
                pages.push(Page::settings(!gamepads.is_empty()));
            }
        }
        Action::Change(Choice::Bonds) => game.tends_bonds = !game.tends_bonds,
        Action::Change(Choice::Awakening) => {
            game.choose_awakening();
        }
        Action::Change(Choice::Language) => {
            if pages.0.front().is_none_or(|p| p.offer != Offer::Languages) {
                // Over what is being read, which then goes on in that language.
                pages.0.push_front(Page::languages());
            }
        }
        Action::Speak(language) => {
            pages.turn();
            settings.pick_language(language.is_some());
            *locale = Locale::new(language.unwrap_or_else(Language::of_system));
        }
        Action::Change(Choice::TextSize) => settings.next_text_size(),
        Action::Change(Choice::Motion) => settings.calm = !settings.calm,
        Action::Change(Choice::Talk) => settings.talks = !settings.talks,
        Action::Change(Choice::News) => settings.news = !settings.news,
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
    if pages.0.front().is_some_and(|p| p.offer == Offer::Settings) {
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
            Action::Art(hero) => game.can_choose_art(hero),
            Action::Vow(_) => game.ended,
            Action::Meeting | Action::Answer(_) => game.meeting.is_some(),
            Action::Change(Choice::Awakening) => game.can_choose_awakening(),
            Action::Book | Action::Settings | Action::Change(_) | Action::Speak(_) => true,
            Action::TurnPage | Action::ClosePage => true,
            Action::Copy | Action::Paste | Action::Replace => true,
        };
        if usable && disabled {
            commands.entity(entity).remove::<InteractionDisabled>();
        } else if !usable && !disabled {
            commands.entity(entity).insert(InteractionDisabled);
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

fn show_wake(dream: Res<Dream>, mut button: Single<&mut Node, With<WakeButton>>) {
    let display = if dream.0.can_wake() { Display::Flex } else { Display::None };
    if button.display != display {
        button.display = display;
    }
}

fn show_meeting(
    dream: Res<Dream>,
    layout: Res<Layout>,
    mut buttons: Query<(&MeetingButton, &mut Node)>,
    mut name: Single<&mut Node, (With<PlaceName>, Without<MeetingButton>)>,
) {
    let waits = dream.0.meeting.is_some();
    let show = |node: &mut Mut<Node>, shown: bool| {
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    };
    for (button, mut node) in &mut buttons {
        show(&mut node, waits && button.0 == layout.shape);
    }
    show(&mut name, !(waits && layout.shape == Shape::Short));
}

fn show_vows(dream: Res<Dream>, mut line: Single<&mut Node, With<VowLine>>) {
    let display = if dream.0.vows.contains(&true) { Display::Flex } else { Display::None };
    if line.display != display {
        line.display = display;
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
