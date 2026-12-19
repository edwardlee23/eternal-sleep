//! The interface without a renderer: every text, and every button by keyboard.

use super::{
    book::news,
    labels::{answer, facing, how_it_ended, keepsake, label, lesson, second_art, version, vow},
    numbers::{NUMBER_CLEARS, NUMBER_PLACES, NUMBER_SECS, free_place, number_left},
    talk::{Face, LINES, Talk, Words, words},
    *,
};
use super::{keys::Reachable, pad::nearest};
use crate::{
    app::Replaced,
    sim::{
        AWAKEN_DEPTH, FOE_KINDS, Foe, GOALS, Game, HEROES, Journal, KEEPSAKE_KINDS, LESSON_RANKS, LESSONS,
        LETTER, MEETINGS, MEMORIES, Meeting, RARITIES, SECOND_ART_PRICE, SILENCE, STRATA, Unit, VOWS, WATCH,
    },
    stage::FoeArt,
};
use bevy::input::{
    ButtonState,
    gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent},
    keyboard::{Key, KeyboardInput, NativeKey},
};
use bevy::{
    input_focus::InputFocus, time::TimeUpdateStrategy, ui::UiGlobalTransform, ui_widgets::ScrollArea,
};
use std::time::Duration;

#[test]
fn labels_and_pages_fill_every_variable() {
    let mut game = Game::new(4);
    game.fast_forward(7200.0);
    let journal = Journal {
        secs: 7384.0,
        falls: 2,
        bonds: 3,
        memories: 1,
        keepsakes: 2,
        awakenings: 2,
        lucidity: 41,
        ..Journal::default()
    };
    let kinds = [
        Label::Stratum,
        Label::Depth,
        Label::Vows,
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
        Label::Meeting,
        Label::Answer(0),
        Label::Answer(1),
    ];
    let kinds: Vec<Label> = kinds.into_iter().chain(Choice::ALL.map(Label::Choice)).collect();
    let mut settings = Settings::default();
    settings.calm = true;
    let mut fresh = Game::new(4);
    fresh.tends_bonds = false;
    let mut boss = Game::new(4);
    boss.depth = 10;
    let mut awoken = game.clone();
    awoken.awakenings = 1;
    let mut awakens = awoken.clone();
    awakens.awakens = true;
    let mut texts: Vec<Tr> = [&game, &fresh, &boss, &awoken, &awakens]
        .iter()
        .flat_map(|&g| kinds.iter().map(|&k| label(g, &settings, k)).collect::<Vec<_>>())
        .collect();
    texts.push(version());
    let mut following = Settings::default();
    following.pick_language(false);
    texts.push(label(&game, &following, Label::Choice(Choice::Language)));
    assert_eq!(texts.last().unwrap().id, "setting-language-system");
    let mut ended = game.clone();
    (ended.ended, ended.found) = (true, 3);
    let mut vowed = ended.clone();
    (vowed.vows, vowed.next_vows, vowed.vow_depths) = ([true; VOWS], [true; VOWS], [30; VOWS]);
    texts.extend([&ended, &vowed].map(|g| label(g, &settings, Label::Vows)));
    texts.push(label(&vowed, &settings, Label::Surge));
    texts.extend((0..VOWS).flat_map(|v| [vow(&ended, v), vow(&vowed, v)]));
    texts.push(Tr::new("vows-hint"));
    texts.extend(super::speech::state(&game));
    let mut herald = super::speech::Herald::default();
    let mut nightmare = game.clone();
    nightmare.depth = 10;
    herald.hear(&game, [], 0.0);
    texts.extend(herald.hear(
        &nightmare,
        [
            crate::sim::Event::Encounter,
            crate::sim::Event::Victory,
            crate::sim::Event::PartyFell,
            crate::sim::Event::MemoryFound { index: 0 },
            crate::sim::Event::Awoke { lucidity: 3 },
        ],
        super::speech::DEPTH_SECS,
    ));
    texts.push(label(&game, &settings, Label::Choice(Choice::News)));
    texts.push(label(&ended, &settings, Label::Wake));
    let pages = [
        Page::journal(&journal),
        Page::awaken(&game),
        Page::settings(true),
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
    wise.second_learned = [true; HEROES];
    let mut other = wise.clone();
    other.second_used = [true; HEROES];
    texts.extend([&game, &wise, &other].into_iter().flat_map(|g| (0..HEROES).map(|h| second_art(g, h))));
    texts.push(Tr::new("arts-hint"));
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
    facing_it.foes[0].actions = 0;
    for depth in [110, 160] {
        facing_it.depth = depth;
        texts.push(facing(&facing_it, &facing_it.foes[0]));
    }
    assert_eq!(texts.last().unwrap().id, "nightmare-burdened-twice");
    facing_it.foes[0].actions = 2;
    facing_it.depth = 10;
    // A Surge that never fills breaks nothing, so nothing promises that it does.
    facing_it.vows[SILENCE] = true;
    texts.push(facing(&facing_it, &facing_it.foes[0]));
    assert_eq!(texts.last().unwrap().id, "nightmare-gathers-silent");
    for kind in 0..FOE_KINDS {
        texts.push(facing(&game, &Foe { kind, boss: false, ..facing_it.foes[0].clone() }));
    }
    for kind in 0..MEETINGS as u32 {
        let mut waits = game.clone();
        waits.meeting = Some(Meeting { kind, left: 60.0 });
        texts.push(label(&waits, &settings, Label::Meeting));
        let page = Page::meeting(kind);
        texts.push(page.title);
        texts.extend(page.lines);
        texts.extend([0, 1].map(|of| answer(&game, kind, of)));
        texts.extend(Game::gifts(kind).map(|gift| how_it_ended(kind, Some(gift), 3.0)));
        texts.push(how_it_ended(kind, None, 3.0));
    }
    for (n, line) in LINES.iter().enumerate() {
        texts.push(words(n, false).1);
        texts.extend(line.answer.map(|_| words(n, true).1));
    }
    texts.extend((0..GOALS).map(|goal| news(&game, &[goal])));
    texts.push(news(&game, &[0, 1]));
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
fn an_unreadable_save_is_said_to_be_where_it_is_kept() {
    for language in Language::ALL {
        let locale = Locale::new(language);
        let [folder, browser] = [false, true].map(|browser| locale.text(&super::pages::set_aside(browser)));
        assert!(folder != browser && !browser.contains('{'), "{}: {browser}", language.tag());
    }
    assert_eq!(Page::notice(Notice::SetAside).lines[0].id, "notice-set-aside");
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
            covered += u32::from(floating.iter().any(|n| n.0 == unit && n.1 == place && n.2 < NUMBER_CLEARS));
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
fn every_number_is_whole_inside_the_window() {
    // An upright phone, and "4.85萬" in the largest text.
    let (window, width) = (540.0, 84.0);
    for middle in [40.0, 270.0, 485.0] {
        let lefts = std::array::from_fn(|place| number_left(middle, place, width, window));
        for left in lefts {
            assert!(left >= 0.0 && left + width <= window, "{middle}: {left}");
        }
        let [first, second, third]: [f32; NUMBER_PLACES.len()] = lefts;
        assert!(first != second && second != third && first != third, "{middle}: {lefts:?}");
    }
    assert_eq!(number_left(270.0, 2, width, window), 270.0 + NUMBER_PLACES[2] - 14.0);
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
        .add_message::<Replaced>()
        .add_message::<Happened>()
        .add_observer(activate);
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    let change = [Choice::Language, Choice::TextSize, Choice::Motion, Choice::Screen].map(Action::Change);
    let chinese = Action::Speak(Some(Language::TraditionalChinese));
    for action in change.into_iter().chain([chinese, Action::Bond(2), Action::TurnPage, Action::AskAwaken]) {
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
    .insert_resource(KeepsakeArt(std::array::from_fn(|_| Handle::default())))
    .insert_resource(FoeArt {
        foes: std::array::from_fn(|_| Handle::default()),
        nightmares: std::array::from_fn(|_| Handle::default()),
    })
    .init_resource::<Settings>()
    .init_resource::<Pages>()
    .init_resource::<Layout>()
    .init_resource::<Dragged>()
    .init_resource::<Clipboard>()
    .init_resource::<Pasted>()
    .add_message::<TakeOver>()
    .add_message::<Replaced>()
    .add_message::<Happened>()
    .add_observer(activate)
    .add_systems(Startup, build)
    .add_systems(
        Update,
        (
            press_keys,
            press_pad,
            walk_buttons,
            scroll_page,
            read_paste,
            enable_buttons,
            (tell_goals, talk).chain(),
            follow_bag,
            follow_sleep,
            follow_meeting,
            show_meeting,
            write_labels,
            show_page,
            arrange,
        )
            .chain(),
    );
    app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
    app.update();
    app
}

/// Every text the interface shows, but the lines that come and go: what the four say, and
/// what was just reached.
fn shown(app: &mut App) -> Vec<String> {
    let world = app.world_mut();
    let mut texts: Vec<String> = world
        .query_filtered::<&Tr, (Without<super::book::GoalLine>, Without<Words>)>()
        .iter(world)
        .map(|tr| format!("{tr:?}"))
        .collect();
    texts.sort();
    texts
}

#[test]
fn a_resumed_interface_shows_what_a_played_one_does() {
    let ended = || {
        let mut game = late_game();
        (game.memories, game.ended) = (MEMORIES, true);
        game.next_vows[0] = true;
        assert!(game.awaken());
        game
    };
    let awoken = || {
        let mut game = late_game();
        assert!(game.awaken());
        game
    };
    let moments: [(&str, Game); 4] =
        [("new", Game::new(5)), ("late", late_game()), ("after an awakening", awoken()), ("vowed", ended())];
    for (what, game) in moments {
        let mut live = keyboard(game);
        let step = |app: &mut App| {
            app.world_mut().resource_mut::<Dream>().0.advance(0.05, &mut Vec::new());
            app.update();
        };
        for _ in 0..200 {
            step(&mut live);
        }
        let game = live.world().resource::<Dream>().0.clone();
        let text =
            crate::save::to_text(&crate::save::Save::new(game, Language::English, Settings::default(), 0.0));
        let mut resumed = keyboard(crate::save::from_text(&text.unwrap()).unwrap().game);
        for _ in 0..60 {
            step(&mut live);
            step(&mut resumed);
        }
        assert_eq!(shown(&mut live), shown(&mut resumed), "{what}");
        // The book tells the same, too, page by page.
        press(&mut live, KeyCode::KeyJ);
        press(&mut resumed, KeyCode::KeyJ);
        assert_eq!(pages(&live), 4, "{what}: the book is open");
        for page in 0..4 {
            assert_eq!(shown(&mut live), shown(&mut resumed), "{what}: page {page} of the book");
            press(&mut live, KeyCode::Space);
            press(&mut resumed, KeyCode::Space);
        }
    }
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

#[test]
fn a_language_is_picked_from_the_list_over_what_is_read() {
    let mut app = keyboard(Game::new(4));
    let spoken = |app: &App| {
        let settings = app.world().resource::<Settings>();
        (settings.follows_system(), app.world().resource::<Locale>().language())
    };
    press(&mut app, KeyCode::Tab);
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    app.update();
    press(&mut app, KeyCode::KeyL);
    press(&mut app, KeyCode::KeyL);
    assert_eq!((pages(&app), focused(&app)), (2, Some(Action::Speak(None))), "it opens once");
    let chosen = |app: &mut App| {
        let texts = app.world_mut().query::<&Tr>().iter(app.world()).cloned().collect::<Vec<_>>();
        let rows = texts.iter().filter(|tr| tr.id == "language-system" || tr.id == "language-one");
        rows.map(|tr| tr.args[2].1 == crate::i18n::Arg::Count(1)).collect::<Vec<_>>()
    };
    assert_eq!(chosen(&mut app).len(), 1 + Language::ALL.len());
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert_eq!((pages(&app), spoken(&app)), (1, (false, Language::ALL[1])));
    press(&mut app, KeyCode::KeyL);
    assert_eq!(chosen(&mut app).iter().position(|&now| now), Some(2));
    press(&mut app, KeyCode::Enter);
    assert_eq!((pages(&app), spoken(&app)), (1, (true, Language::of_system())));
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
fn the_book_opens_with_a_key_and_fills_every_variable() {
    let mut deep = late_game();
    deep.tally.burdens = [1, 0, 2, 3, 4];
    deep.tally.meetings = [[1, 0, 2]; MEETINGS];
    let mut deeper = deep.clone();
    deeper.tally.burdens = [1; 5];
    for game in [Game::new(4), late_game(), deep, deeper] {
        let mut app = keyboard(game);
        press(&mut app, KeyCode::KeyJ);
        assert_eq!(pages(&app), 4);
        for left in (0..4).rev() {
            let texts: Vec<Tr> = app.world_mut().query::<&Tr>().iter(app.world()).cloned().collect();
            assert!(texts.len() > 12);
            for language in Language::ALL {
                let locale = Locale::new(language);
                for tr in &texts {
                    let text = locale.text(tr);
                    assert!(!text.contains('{') && text != tr.id, "{}: {text}", language.tag());
                }
            }
            press(&mut app, KeyCode::Space);
            assert_eq!(pages(&app), left);
        }
        press(&mut app, KeyCode::KeyJ);
        press(&mut app, KeyCode::Escape);
        assert_eq!(pages(&app), 0);
    }
}

#[test]
fn a_goal_is_told_once_and_not_behind_a_page() {
    let mut app = keyboard(Game::new(4));
    let said = |app: &mut App| {
        let (words, visibility) = app
            .world_mut()
            .query_filtered::<(&Tr, &Visibility), With<GoalLine>>()
            .single(app.world())
            .unwrap();
        (*visibility == Visibility::Inherited).then(|| words.clone())
    };
    assert_eq!(said(&mut app), None);
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    app.world_mut().resource_mut::<Dream>().0.awakenings = 5;
    app.update();
    assert_eq!(said(&mut app), None);
    press(&mut app, KeyCode::Space);
    app.update();
    let told = said(&mut app).expect("it is told once the page is gone");
    assert_eq!(Locale::new(Language::English).text(&told), "Goal reached · Awaken 5 times");
    assert!(app.world().resource::<Dream>().0.new_goals().is_empty());
}

#[test]
fn awakening_by_itself_is_a_choice_after_the_first_time() {
    let mut game = late_game();
    let pressed = |game: &Game| {
        let mut app = keyboard(game.clone());
        press(&mut app, KeyCode::KeyO);
        for _ in 0..12 {
            press(&mut app, KeyCode::Tab);
            if focused(&app) == Some(Action::Change(Choice::Awakening)) {
                press(&mut app, KeyCode::Enter);
                break;
            }
        }
        app
    };
    assert!(!pressed(&game).world().resource::<Dream>().0.awakens, "the first time is the player's");
    game.awakenings = 1;
    let mut app = pressed(&game);
    assert!(app.world().resource::<Dream>().0.awakens);

    // It is told, also when a page was open as it happened.
    app.world_mut().write_message(Happened(Event::Awoke { lucidity: 12 }));
    app.update();
    press(&mut app, KeyCode::Escape);
    app.update();
    let (words, visibility) =
        app.world_mut().query_filtered::<(&Tr, &Visibility), With<GoalLine>>().single(app.world()).unwrap();
    assert_eq!(*visibility, Visibility::Inherited);
    let said = Locale::new(Language::English).text(words);
    assert_eq!(said, "The dreamer awoke, and sleeps again · Lucidity +12");
}

/// What the line above the cards says, if it shows.
fn told(app: &mut App) -> Option<String> {
    let mut line = app.world_mut().query_filtered::<(&Tr, &Visibility), With<GoalLine>>();
    let (words, visibility) = line.single(app.world()).unwrap();
    (*visibility == Visibility::Inherited).then(|| Locale::new(Language::English).text(words))
}

/// What somebody says above the cards, if it shows.
fn talked(app: &mut App) -> Option<String> {
    let node = app.world_mut().query_filtered::<&Node, With<Talk>>().single(app.world()).unwrap();
    let shown = node.display != Display::None;
    let mut texts = app.world_mut().query::<(&Words, &Tr)>();
    let (_, words) = texts.iter(app.world()).find(|(part, _)| **part == Words::Said).unwrap();
    shown.then(|| Locale::new(Language::English).text(words))
}

#[test]
fn the_four_talk_while_it_is_quiet_and_change_nothing() {
    let mut app = keyboard(Game::new(4));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    let before = game(&app).clone();
    app.update();
    assert_eq!(talked(&mut app), None);
    app.world_mut().write_message(Happened(Event::PartyFell));
    app.update();
    let said = talked(&mut app).expect("a fall is worth a word");
    assert_eq!(focused(&app), None, "it asks for nothing");

    // Behind a page it waits, and is read in full afterwards.
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    for _ in 0..80 {
        app.update();
        assert_eq!(talked(&mut app), None);
    }
    press(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(talked(&mut app), Some(said));

    // A goal comes first, and after it all it is quiet.
    app.world_mut().resource_mut::<Dream>().0.awakenings = 5;
    app.update();
    assert!(told(&mut app).is_some() && talked(&mut app).is_none());
    for _ in 0..100 {
        app.update();
    }
    assert!(told(&mut app).is_none() && talked(&mut app).is_none());

    // Another fall so soon is not worth one.
    app.world_mut().write_message(Happened(Event::PartyFell));
    app.update();
    assert_eq!(talked(&mut app), None);
    let mut after = game(&app).clone();
    (after.awakenings, after.goals_told) = (before.awakenings, before.goals_told);
    assert_eq!(after, before);
}

#[test]
fn somebody_speaks_up_after_a_silence_unless_the_player_wants_none() {
    for talks in [true, false] {
        let mut app = keyboard(Game::new(4));
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs(1)));
        app.world_mut().resource_mut::<Time<Virtual>>().set_max_delta(Duration::from_secs(1));
        app.world_mut().resource_mut::<Settings>().talks = talks;
        app.world_mut().resource_mut::<Dream>().0.phase = Phase::Sinking(1.0);
        // It must not run out of things to say in one place.
        for hour in 0..if talks { 3 } else { 1 } {
            let mut heard = 0;
            let mut before = None;
            for _ in 0..3600 {
                app.update();
                let now = talked(&mut app);
                heard += u32::from(now.is_some() && before.is_none());
                before = now;
            }
            let fine = if talks { (11..=20).contains(&heard) } else { heard == 0 };
            assert!(fine, "{talks}, hour {hour}: {heard}");
        }
    }
}

/// Who speaks above the cards, by name and by face.
fn speaker(app: &mut App) -> (String, Handle<Image>) {
    let mut texts = app.world_mut().query::<(&Words, &Tr)>();
    let (_, name) = texts.iter(app.world()).find(|(part, _)| **part == Words::Name).unwrap();
    let name = Locale::new(Language::English).text(name);
    let face = app.world_mut().query_filtered::<&ImageNode, With<Face>>().single(app.world()).unwrap();
    (name, face.image.clone())
}

#[test]
fn a_memory_is_talked_about_by_two_and_the_switch_ends_it() {
    let mut app = keyboard(Game::new(4));
    let faces: [Handle<Image>; HEROES] =
        std::array::from_fn(|n| Handle::Uuid(bevy::asset::uuid::Uuid::from_u128(n as u128 + 1), default()));
    app.insert_resource(Portraits(faces.clone()));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    app.update();
    app.world_mut().resource_mut::<Dream>().0.memories = 1;
    app.update();
    let said = talked(&mut app).expect("a memory came back");
    assert!(said.starts_with("Someone sat in that chair"), "{said}");
    assert_eq!(speaker(&mut app), ("Mercy".into(), faces[2].clone()));
    for _ in 0..28 {
        app.update();
    }
    let answer = talked(&mut app).expect("another answers");
    assert!(answer.starts_with("Long enough"), "{answer}");
    assert_eq!(speaker(&mut app), ("Reason".into(), faces[1].clone()));

    app.world_mut().resource_mut::<Settings>().talks = false;
    app.update();
    assert_eq!(talked(&mut app), None);
}

#[test]
fn nothing_is_said_about_what_is_long_over_or_was_in_another_dream() {
    let mut app = keyboard(Game::new(4));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    app.update();
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    app.world_mut().write_message(Happened(Event::PartyFell));
    app.update();
    press(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(talked(&mut app), None, "the fall was behind the page");

    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    app.world_mut().resource_mut::<Dream>().0.memories = 1;
    app.update();
    app.world_mut().resource_mut::<Dream>().0 = Game::new(5);
    app.world_mut().write_message(Replaced);
    press(&mut app, KeyCode::Escape);
    for _ in 0..20 {
        app.update();
        assert_eq!(talked(&mut app), None, "the new dream has no memory yet");
    }
}

#[test]
fn awakenings_behind_a_page_are_told_together_and_after_a_goal() {
    let mut app = keyboard(Game::new(4));
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(250)));
    app.world_mut().resource_mut::<Dream>().0.awakenings = 5;
    app.update();
    let goal = Some("Goal reached · Awaken 5 times".to_owned());
    assert_eq!(told(&mut app), goal);
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    for lucidity in [20, 5] {
        app.world_mut().write_message(Happened(Event::Awoke { lucidity }));
        app.update();
    }
    press(&mut app, KeyCode::Escape);
    assert_eq!(told(&mut app), goal, "it is not cut off");
    for _ in 0..24 {
        app.update();
    }
    assert_eq!(told(&mut app).unwrap(), "The dreamer awoke, and sleeps again · Lucidity +25");
    for _ in 0..24 {
        app.update();
    }
    assert_eq!(told(&mut app), None);
}

#[test]
fn pages_follow_an_awakening_by_itself() {
    let sleep_ends = |app: &mut App| {
        app.world_mut().resource_mut::<Dream>().0.advance(2.0, &mut Vec::new());
        assert_eq!(app.world().resource::<Dream>().0.awakenings, 2);
        app.update();
        app.update();
    };
    // The question is about a sleep that is over.
    let mut app = keyboard(Game::about_to_awaken(1.0));
    let question = Page::awaken(&app.world().resource::<Dream>().0);
    app.world_mut().resource_mut::<Pages>().push(Page::memory(0));
    app.world_mut().resource_mut::<Pages>().push(question);
    app.update();
    sleep_ends(&mut app);
    assert_eq!(pages(&app), 1, "what there is to read stays");

    // There is more to spend.
    let mut app = keyboard(Game::about_to_awaken(1.0));
    app.world_mut().resource_mut::<Pages>().push(Page::lessons());
    app.update();
    let to_spend = |app: &mut App| {
        let words: Vec<Tr> = app.world_mut().query::<&Tr>().iter(app.world()).cloned().collect();
        words.into_iter().find(|w| w.id == "lessons-left").map(|w| Locale::new(Language::English).text(&w))
    };
    let before = to_spend(&mut app);
    sleep_ends(&mut app);
    assert_ne!(to_spend(&mut app).expect("the page is still open"), before.unwrap());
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
fn the_awaken_page_tells_what_an_awakening_gives_now() {
    let mut app = keyboard(late_game());
    for _ in 0..20 {
        press(&mut app, KeyCode::Tab);
        if focused(&app) == Some(Action::AskAwaken) {
            break;
        }
    }
    press(&mut app, KeyCode::Enter);
    let before = app.world().resource::<Dream>().0.awaken_gain();
    let mut dream = app.world_mut().resource_mut::<Dream>();
    while dream.0.awaken_gain() == before {
        dream.0.fast_forward(10.0);
    }
    app.update();
    let game = app.world().resource::<Dream>().0.clone();
    let page = app.world().resource::<Pages>().0.front().cloned().expect("the page is still open");
    let now = Page::awaken(&game);
    assert_eq!(page.confirm, now.confirm, "the button gives what an awakening gives");
    assert_eq!(page.lines, now.lines);
    assert_eq!(focused(&app), Some(Action::TurnPage), "the focus stays on the page");
}

#[test]
fn a_page_over_the_awaken_question_keeps_its_place_while_the_gain_changes() {
    let mut app = keyboard(late_game());
    while focused(&app) != Some(Action::AskAwaken) {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Enter);
    press(&mut app, KeyCode::KeyL);
    assert_eq!(pages(&app), 2, "the languages over the question");
    let scroll = |app: &mut App, y: Option<f32>| {
        let mut query = app.world_mut().query_filtered::<&mut ScrollPosition, With<ScrollArea>>();
        let mut position = query.single_mut(app.world_mut()).expect("one list scrolls");
        if let Some(y) = y {
            position.y = y;
        }
        position.y
    };
    scroll(&mut app, Some(120.0));
    app.update();
    let before = app.world().resource::<Dream>().0.awaken_gain();
    let mut dream = app.world_mut().resource_mut::<Dream>();
    while dream.0.awaken_gain() == before {
        dream.0.fast_forward(10.0);
    }
    app.update();
    app.update();
    assert_eq!(scroll(&mut app, None), 120.0, "the list stays where it was");
    press(&mut app, KeyCode::Escape);
    let game = app.world().resource::<Dream>().0.clone();
    let page = app.world().resource::<Pages>().0.front().cloned().expect("the question is still open");
    assert_eq!(page.confirm, Page::awaken(&game).confirm, "the question underneath tells the gain of now");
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
    // What was reached is told beside this.
    game.goals_told = 1 << 5;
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
    app.update();
    // The ending is a goal too, but its turn comes after the one that is still told.
    game.ended = true;
    assert_eq!(app.world().resource::<Dream>().0, game, "the dream goes on where it was");

    assert_eq!(focused(&app), Some(Action::AskWake));
    press(&mut app, KeyCode::Enter);
    assert_eq!(pages(&app), total, "the second time it does not ask");
}

#[test]
fn keepsakes_that_differ_read_differently() {
    let letters = [(0, 10), (0, 30), (1, 5), (1, 10)]
        .map(|(rarity, depth)| keepsake(&Keepsake { kind: LETTER, rarity, depth }));
    let watch = keepsake(&Keepsake { kind: WATCH, rarity: 0, depth: 66 });
    for language in Language::ALL {
        let locale = Locale::new(language);
        // French writes a space that does not break before a percent sign.
        let text = |tr: &Tr| locale.text(tr).replace('\u{a0}', "");
        let told = letters.each_ref().map(text);
        for (text, percent) in told.iter().zip(["1.7%", "2.0%", "2.4%", "2.5%"]) {
            assert!(text.contains(percent), "{text}: not {percent}");
        }
        assert!(text(&watch).contains(" 10%"), "{}", text(&watch));
    }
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
fn a_full_bag_starts_its_page_on_a_button_that_works() {
    let find = |kind| Keepsake { kind, rarity: 0, depth: 9 };
    let mut game = Game::new(4);
    game.bag = (0..BAG as u32).map(|n| find(n % KEEPSAKE_KINDS)).collect();
    game.worn[1] = Some(find(2));
    let first = game.bag[0];
    let mut app = keyboard(game);
    while focused(&app) != Some(Action::Keepsakes(1)) {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Enter);
    assert_eq!(focused(&app), Some(Action::Wear(1, first)), "taking off has no room to go");
}

#[test]
fn vows_are_taken_on_the_way_out_after_the_ending() {
    let mut game = late_game();
    assert_eq!(Page::awaken(&game).offer, Offer::Nothing, "the story comes first");
    (game.memories, game.ended) = (MEMORIES, true);
    let mut app = keyboard(game);
    let now = |app: &App| app.world().resource::<Dream>().0.clone();
    for _ in 0..20 {
        press(&mut app, KeyCode::Tab);
        if focused(&app) == Some(Action::AskAwaken) {
            break;
        }
    }
    press(&mut app, KeyCode::Enter);
    assert_eq!(focused(&app), Some(Action::Vow(0)));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert_eq!(focused(&app), Some(Action::Vow(1)), "the page was drawn again around it");
    assert_eq!((now(&app).next_vows, now(&app).vows), ([false, true, false, false], [false; VOWS]));
    for _ in 0..4 {
        press(&mut app, KeyCode::Tab);
    }
    assert_eq!(focused(&app), Some(Action::Awaken));
    press(&mut app, KeyCode::Enter);
    assert_eq!(now(&app).vows, [false, true, false, false]);
}

#[test]
fn lessons_are_bought_on_their_page() {
    let game = |app: &App| app.world().resource::<Dream>().0.clone();
    let mut start = Game::new(4);
    let mut app = keyboard(start.clone());
    press(&mut app, KeyCode::Tab);
    assert_eq!(focused(&app), Some(Action::Book), "without Lucidity there is nothing to learn");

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
fn second_arts_are_learned_and_switched_on_the_page_of_lessons() {
    let game = |app: &App| app.world().resource::<Dream>().0.clone();
    let mut start = Game::new(4);
    start.lessons = [LESSON_RANKS; LESSONS];
    start.lucidity = 225 + SECOND_ART_PRICE;
    let mut app = keyboard(start);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert_eq!(focused(&app), Some(Action::Art(0)));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert_eq!((game(&app).second_used, game(&app).lucidity_left()), ([false, true, false, false], 0));
    assert_eq!(focused(&app), Some(Action::Art(1)), "it stays there to be switched");
    press(&mut app, KeyCode::Enter);
    assert_eq!((game(&app).second_used, game(&app).second_learned[1]), ([false; HEROES], true));
    press(&mut app, KeyCode::Tab);
    assert_eq!(focused(&app), Some(Action::TurnPage), "the others cost too much");
}

#[test]
fn whoever_waits_is_answered_on_a_page_or_goes_by() {
    let game = |app: &App| app.world().resource::<Dream>().0.clone();
    let mut start = Game::new(4);
    let mut app = keyboard(start.clone());
    press(&mut app, KeyCode::KeyT);
    assert_eq!(pages(&app), 0, "nobody is there");

    start.meeting = Some(Meeting { kind: 3, left: 60.0 });
    let mut app = keyboard(start.clone());
    press(&mut app, KeyCode::KeyT);
    assert_eq!((pages(&app), focused(&app)), (1, None));
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Tab);
    assert_eq!(focused(&app), Some(Action::Answer(1)));
    press(&mut app, KeyCode::Enter);
    assert_eq!((pages(&app), game(&app).meeting), (0, None));
    assert_eq!(game(&app).tally.meetings[3], [0, 1, 0]);
    assert!(game(&app).reverie > 0.0);

    // From the button itself: once it is gone, the keys are the party's again.
    let mut full = start.clone();
    full.fast_forward(5.0);
    (full.surge, full.phase) = (1.0, Phase::Fighting);
    full.meeting = start.meeting;
    let mut app = keyboard(full);
    while focused(&app) != Some(Action::Meeting) {
        press(&mut app, KeyCode::Tab);
    }
    press(&mut app, KeyCode::Enter);
    // The page tells what an answer brings now, not when it was opened.
    let told = |app: &mut App| {
        let mut labels = app.world_mut().query::<(&Label, &Tr)>();
        let dared = labels.iter(app.world()).find(|(label, _)| matches!(label, Label::Answer(1)));
        format!("{:?}", dared.map(|(_, tr)| tr.clone()))
    };
    app.update();
    let before = told(&mut app);
    app.world_mut().resource_mut::<Dream>().0.depth += 3;
    app.update();
    assert_ne!(told(&mut app), before);
    press(&mut app, KeyCode::Tab);
    press(&mut app, KeyCode::Enter);
    assert_eq!((pages(&app), game(&app).meeting), (0, None));
    press(&mut app, KeyCode::Space);
    assert!(game(&app).surge < 1.0, "Space releases the Surge");

    // Tab comes to the one button that is on screen, not to the other as well.
    let mut app = keyboard(start.clone());
    for shape in [Shape::Wide, Shape::Short, Shape::Upright] {
        app.world_mut().resource_mut::<Layout>().shape = shape;
        app.update();
        let mut found = 0;
        for _ in 0..30 {
            press(&mut app, KeyCode::Tab);
            found += usize::from(focused(&app) == Some(Action::Meeting));
            if found > 0 && focused(&app) == Some(Action::Settings) {
                break;
            }
        }
        assert_eq!(found, 1, "{shape:?}");
    }

    // It can be left for later, and is put away once it is too late.
    let mut app = keyboard(start);
    press(&mut app, KeyCode::KeyT);
    press(&mut app, KeyCode::Escape);
    assert!(pages(&app) == 0 && game(&app).meeting.is_some());
    press(&mut app, KeyCode::KeyT);
    app.world_mut().resource_mut::<Dream>().0.meeting = None;
    app.update();
    assert_eq!(pages(&app), 0);
}

fn game(app: &App) -> &Game {
    &app.world().resource::<Dream>().0
}

/// Presses a button of the gamepad and lets go of it.
fn tap(app: &mut App, pad: Entity, button: GamepadButton) {
    for value in [1.0, 0.0] {
        let change = RawGamepadButtonChangedEvent::new(pad, button, value);
        app.world_mut().write_message(RawGamepadEvent::Button(change));
        app.update();
    }
}

#[test]
fn each_button_of_the_gamepad_does_its_own_thing() {
    let mut start = late_game();
    (start.surge, start.meeting) = (1.0, Some(Meeting { kind: 3, left: 60.0 }));
    let mut app = keyboard(start);
    let pad = app.world_mut().spawn(Gamepad::default()).id();

    tap(&mut app, pad, GamepadButton::North);
    assert_eq!(pages(&app), 4);
    tap(&mut app, pad, GamepadButton::West);
    assert_eq!(game(&app).surge, 1.0, "a page is open");
    tap(&mut app, pad, GamepadButton::South);
    assert_eq!(pages(&app), 3, "it turns the page");
    tap(&mut app, pad, GamepadButton::East);
    assert_eq!(pages(&app), 0, "the book closes as one");

    tap(&mut app, pad, GamepadButton::Start);
    let page = app.world().resource::<Pages>().0.front().unwrap().clone();
    assert_eq!(page.lines[0].id, "settings-gamepad");
    tap(&mut app, pad, GamepadButton::East);

    tap(&mut app, pad, GamepadButton::Select);
    assert_eq!(pages(&app), 1);
    tap(&mut app, pad, GamepadButton::DPadDown);
    assert_eq!(focused(&app), Some(Action::Answer(0)));
    tap(&mut app, pad, GamepadButton::South);
    assert_eq!((pages(&app), game(&app).meeting), (0, None));

    // The first press only shows where it is.
    tap(&mut app, pad, GamepadButton::East);
    assert_eq!(focused(&app), None);
    tap(&mut app, pad, GamepadButton::South);
    assert!(focused(&app).is_some() && pages(&app) == 0);

    // A button that goes out of use keeps the focus, and a direction goes on from there.
    let surge = |app: &mut App, of| app.world_mut().resource_mut::<Dream>().0.surge = of;
    surge(&mut app, 1.0);
    while focused(&app) != Some(Action::Surge) {
        press(&mut app, KeyCode::Tab);
    }
    surge(&mut app, 0.0);
    app.update();
    tap(&mut app, pad, GamepadButton::South);
    assert!(focused(&app) == Some(Action::Surge) && pages(&app) == 0);
    press(&mut app, KeyCode::Tab);
    assert_eq!(focused(&app), Some(Action::AskAwaken), "Tab goes on from there as well");
    surge(&mut app, 1.0);

    // A press counts also while a direction is held.
    let hold = |app: &mut App, value| {
        let change = RawGamepadButtonChangedEvent::new(pad, GamepadButton::DPadDown, value);
        app.world_mut().write_message(RawGamepadEvent::Button(change));
    };
    hold(&mut app, 1.0);
    tap(&mut app, pad, GamepadButton::North);
    assert_eq!(pages(&app), 4);
    hold(&mut app, 0.0);
    tap(&mut app, pad, GamepadButton::East);

    // Behind another window it plays another game.
    let windows = |app: &mut App, focused| {
        app.world_mut().query::<&mut Window>().single_mut(app.world_mut()).unwrap().focused = focused;
    };
    windows(&mut app, false);
    for button in [GamepadButton::North, GamepadButton::West, GamepadButton::Start, GamepadButton::South] {
        tap(&mut app, pad, button);
    }
    assert!(pages(&app) == 0 && game(&app).surge >= 1.0);
    windows(&mut app, true);
    tap(&mut app, pad, GamepadButton::West);
    assert!(game(&app).surge < 1.0);
}

/// The whole interface with the places of everything, but nothing drawn.
fn laid_out(game: Game, width: u32, height: u32) -> App {
    use bevy::render::{
        RenderPlugin,
        settings::{RenderCreation, WgpuSettings},
    };
    let nothing = WgpuSettings { backends: None, ..default() };
    let window = Window { resolution: (width, height).into(), ..default() };
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(RenderPlugin { render_creation: RenderCreation::Automatic(Box::new(nothing)), ..default() })
            .set(WindowPlugin { primary_window: Some(window), ..default() })
            .disable::<bevy::winit::WinitPlugin>()
            .disable::<bevy::log::LogPlugin>()
            .disable::<bevy::gilrs::GilrsPlugin>()
            .disable::<bevy::audio::AudioPlugin>(),
    )
    .insert_resource(Dream(game))
    .insert_resource(Locale::new(Language::English))
    .insert_resource(Portraits(std::array::from_fn(|_| Handle::default())))
    .insert_resource(KeepsakeArt(std::array::from_fn(|_| Handle::default())))
    .insert_resource(FoeArt {
        foes: std::array::from_fn(|_| Handle::default()),
        nightmares: std::array::from_fn(|_| Handle::default()),
    })
    .init_resource::<Settings>()
    .init_resource::<Pages>()
    .add_message::<TakeOver>()
    .add_message::<Replaced>()
    .add_message::<Happened>();
    plugin(&mut app);
    app.world_mut().spawn(Camera2d);
    app.finish();
    app.cleanup();
    for _ in 0..4 {
        app.update();
    }
    app
}

#[test]
fn a_gamepad_comes_to_every_button_by_direction() {
    let mut start = late_game();
    (start.meeting, start.lucidity, start.reverie) = (Some(Meeting { kind: 3, left: 60.0 }), 100_000, 1e12);
    (start.ended, start.awakenings, start.surge) = (true, 3, 1.0);
    for (width, height, shape) in
        [(1280, 720, Shape::Wide), (844, 390, Shape::Short), (390, 844, Shape::Upright)]
    {
        let mut app = laid_out(start.clone(), width, height);
        assert_eq!(app.world().resource::<Layout>().shape, shape);
        for action in [
            None,
            Some(Action::Settings),
            Some(Action::Lessons),
            Some(Action::Keepsakes(1)),
            Some(Action::Book),
            Some(Action::Meeting),
            Some(Action::AskAwaken),
            Some(Action::Change(Choice::Language)),
        ] {
            if let Some(action) = action {
                app.world_mut().run_system_cached_with(perform, action).unwrap();
            }
            for _ in 0..4 {
                app.update();
            }
            assert_eq!(pages(&app) > 0, action.is_some(), "{action:?}");
            let find = |reachable: Reachable, places: Query<(&ComputedNode, &UiGlobalTransform)>| {
                let place = |e: Entity| {
                    let (node, at) = places.get(e).unwrap();
                    (e, Rect::from_center_size(at.translation, node.size()))
                };
                let in_use = reachable.on_screen().into_iter().filter(|b| b.1);
                in_use.map(|(e, _)| place(e)).collect::<Vec<_>>()
            };
            let all = app.world_mut().run_system_cached(find).unwrap();
            assert!(all.iter().all(|(_, rect)| !rect.is_empty()), "{shape:?} {action:?}");
            let mut seen = vec![all[0]];
            let mut at = 0;
            while at < seen.len() {
                let (from, rect) = seen[at];
                for way in [Dir2::X, Dir2::NEG_X, Dir2::Y, Dir2::NEG_Y] {
                    let others = all.iter().copied().filter(|&(e, _)| e != from);
                    let to = nearest(rect, way, others);
                    if let Some(to) = to.filter(|&to| seen.iter().all(|&(e, _)| e != to)) {
                        seen.push(*all.iter().find(|(e, _)| *e == to).unwrap());
                    }
                }
                at += 1;
            }
            let missed: Vec<_> = all
                .iter()
                .filter(|(e, _)| seen.iter().all(|(s, _)| s != e))
                .map(|&(e, rect)| (app.world().get::<Action>(e).copied(), rect))
                .collect();
            assert!(missed.is_empty(), "{shape:?} {action:?}: {missed:?} of {}", all.len());
            app.world_mut().resource_mut::<Pages>().0.clear();
            app.update();
        }
    }
}

#[test]
fn a_pasted_save_waits_for_a_yes() {
    let theirs = Save::new(late_game(), Language::English, Settings::default(), 5.0);
    let text = save::to_text(&theirs).unwrap();
    // The system's clipboard is left alone: the answer is put where it would arrive.
    let paste = |app: &mut App, text: &str| {
        press(app, KeyCode::KeyO);
        *app.world_mut().resource_mut::<Pasted>() = Pasted::Asked(ClipboardRead::Ready(Ok(text.to_owned())));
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

fn ids(said: &[Tr]) -> Vec<&str> {
    said.iter().map(|tr| tr.id.as_ref()).collect()
}

#[test]
fn the_news_tells_what_matters_and_not_the_blows() {
    use super::speech::{DEPTH_SECS, Herald};
    use crate::sim::{Event, Unit};
    let mut herald = Herald::default();
    let mut game = Game::new(4);
    assert!(herald.hear(&game, [], 0.1).is_empty(), "nothing has happened");
    let hurt = Event::Hurt { unit: Unit::Hero(0), amount: 3.0, crit: false };
    let healed = Event::Healed { unit: Unit::Hero(1), amount: 2.0 };
    assert!(
        herald.hear(&game, [hurt; 30].into_iter().chain([healed; 10]), 0.1).is_empty(),
        "a burst of blows"
    );
    game.depth += 1;
    assert!(herald.hear(&game, [], 1.0).is_empty(), "a new depth waits a while");
    game.depth += 1;
    let said = herald.hear(&game, [], DEPTH_SECS);
    assert_eq!(said, [Tr::new("news-depth").count("depth", game.depth)], "and then the latest is told");
    game.depth = 10;
    assert_eq!(
        ids(&herald.hear(&game, [Event::Encounter], 0.1)),
        ["news-nightmare"],
        "too soon for the depth"
    );
    assert_eq!(ids(&herald.hear(&game, [hurt, Event::Victory], 0.1)), ["news-nightmare-beaten"]);
    game.depth = 11;
    assert!(
        herald.hear(&game, [Event::Encounter, Event::Victory], 0.1).is_empty(),
        "other foes are not news"
    );
    assert_eq!(ids(&herald.hear(&game, [Event::Encounter, Event::PartyFell], 0.1)), ["news-fell"]);
    let found = Keepsake { kind: 0, rarity: 1, depth: 11 };
    let more = [Event::MemoryFound { index: 2 }, Event::KeepsakeFound(found), Event::Awoke { lucidity: 5 }];
    assert_eq!(
        ids(&herald.hear(&game, more, DEPTH_SECS)),
        ["news-depth", "news-memory", "news-keepsake", "news-awoke"]
    );
}

/// The HUD as a screen reader gets it.
fn spoken(game: Game, language: Language) -> App {
    let mut app = keyboard(game);
    use bevy::ecs::system::RunSystemOnce;
    app.world_mut().run_system_once(super::speech::spawn_news).unwrap();
    app.insert_resource(Locale::new(language)).add_systems(
        PostUpdate,
        (crate::i18n::translate, super::speech::tell, super::speech::name_controls).chain(),
    );
    app.update();
    app
}

fn heard_news(app: &mut App) -> String {
    let world = app.world_mut();
    let mut news = world.query_filtered::<&bevy::a11y::AccessibilityNode, With<super::speech::News>>();
    news.single(world).unwrap().label().unwrap_or_default().to_owned()
}

#[test]
fn every_control_has_a_name_in_every_language() {
    let game = late_game();
    for language in Language::ALL {
        let mut app = spoken(game.clone(), language);
        let mut pages = vec![
            Page::settings(true),
            Page::languages(),
            Page::lessons(),
            Page::keepsakes(0),
            Page::awaken(&game),
            Page::wake(),
            Page::memory(0),
        ];
        pages.extend(Page::book());
        for page in [None].into_iter().chain(pages.into_iter().map(Some)) {
            let title = page.as_ref().map(|page| page.title.id.clone());
            if let Some(page) = page {
                app.world_mut().resource_mut::<Pages>().0.push_front(page);
            }
            app.update();
            app.update();
            let world = app.world_mut();
            let mut controls = world.query::<(&Action, &bevy::a11y::AccessibilityNode)>();
            let mut named = 0;
            for (action, node) in controls.iter(world) {
                let name = node.label().unwrap_or_default();
                assert!(!name.trim().is_empty(), "{}: {action:?} on {title:?}", language.tag());
                named += 1;
            }
            assert!(named > 10, "{}: {named} controls on {title:?}", language.tag());
            if title.is_some() {
                assert!(!heard_news(&mut app).is_empty(), "{}: the page {title:?} is told", language.tag());
            }
        }
    }
}

#[test]
fn r_tells_how_things_stand_and_the_setting_silences_the_news() {
    let mut app = spoken(late_game(), Language::English);
    press(&mut app, KeyCode::KeyR);
    let said = heard_news(&mut app);
    let depth = app.world().resource::<Dream>().0.depth;
    for part in [format!("Depth {depth}"), "Valor:".into(), "Whimsy:".into()] {
        assert!(said.contains(&part), "{said}: not {part}");
    }
    app.world_mut().resource_mut::<Settings>().news = false;
    app.world_mut().resource_mut::<Pages>().push(Page::memory(1));
    app.update();
    assert_eq!(heard_news(&mut app), said, "a page opens without news");
    press(&mut app, KeyCode::KeyR);
    assert!(heard_news(&mut app).contains("Valor:"), "but R still answers");
}
