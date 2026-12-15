//! Puts the pieces together: the clock that drives the rules, the save, the window.

use crate::{
    hud::{self, Page, Pages},
    i18n::{self, Language, Locale, Tr},
    save::{self, Save},
    sim::{Event, Game},
    stage,
};
use bevy::{
    asset::AssetId,
    prelude::*,
    render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    time::Real,
    winit::WinitSettings,
};
use std::path::PathBuf;

/// A gap in the clock this long (a sleeping computer) counts as time away.
const AWAY_SECS: f64 = 60.0;
const AUTOSAVE_SECS: f32 = 15.0;

#[derive(Resource)]
pub struct Dream(pub Game);

/// A game event, passed on to the stage and the HUD.
#[derive(Message, Clone, Copy)]
pub struct Happened(pub Event);

#[derive(Resource)]
struct SaveFile {
    path: Option<PathBuf>,
    /// Wall clock at the last frame, in Unix seconds.
    last_seen: f64,
    timer: Timer,
}

/// Development aid: ETERNAL_SLEEP_SHOT=file.png plays hidden for a moment, saves
/// a picture of the game there and quits.
#[derive(Resource)]
struct Shot {
    path: PathBuf,
    after: Timer,
}

pub fn run() -> AppExit {
    let now = save::unix_now();
    let mut path = save::default_path();
    let mut problem = None;
    let saved = match path.as_deref().map(save::load) {
        Some(Ok(saved)) => saved,
        Some(Err(error)) => {
            // Unreadable is not the same as absent: playing on must not replace it.
            problem = Some(format!("cannot read the save, so this game will not be saved: {error}"));
            path = None;
            None
        }
        None => None,
    };

    let mut pages = Pages::default();
    let (game, language) = match saved {
        Some(mut save) => {
            come_back(&mut save.game, now - save.saved_at, &mut pages);
            (save.game, save.language)
        }
        None => {
            pages.push(Page::new("intro-title", [Tr::new("intro-text"), Tr::new("intro-hint")]));
            (Game::new(now.to_bits()), Language::of_system())
        }
    };
    let locale = Locale::new(language);
    let shot = std::env::var_os("ETERNAL_SLEEP_SHOT").map(PathBuf::from);

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: locale.text(&Tr::new("game-title")),
            resolution: (1280, 720).into(),
            resize_constraints: WindowResizeConstraints { min_width: 800.0, min_height: 450.0, ..default() },
            visible: shot.is_none(),
            ..default()
        }),
        ..default()
    }));
    if let Some(problem) = problem {
        error!("{problem}");
    }

    // Replacing the default font spares every text from naming one.
    let font = Font::from_bytes(include_bytes!("../assets/fonts/LXGWWenKaiTC-Subset.ttf").to_vec());
    app.world_mut()
        .resource_mut::<Assets<Font>>()
        .insert(AssetId::default(), font)
        .expect("the default font has a fixed id");

    if let Some(path) = shot {
        app.insert_resource(WinitSettings::continuous())
            .insert_resource(Shot { path, after: Timer::from_seconds(6.0, TimerMode::Once) })
            .add_systems(Update, take_shot);
    } else {
        // Out of focus the game keeps going at a low frame rate.
        app.insert_resource(WinitSettings::game());
    }

    app.insert_resource(Dream(game))
        .insert_resource(locale)
        .insert_resource(pages)
        .insert_resource(SaveFile {
            path,
            last_seen: now,
            timer: Timer::from_seconds(AUTOSAVE_SECS, TimerMode::Repeating),
        })
        .add_message::<Happened>()
        .add_plugins((stage::plugin, hud::plugin))
        .add_systems(PreUpdate, pass_time)
        .add_systems(Update, title_window.run_if(resource_changed::<Locale>))
        .add_systems(PostUpdate, i18n::translate.before(bevy::ui::UiSystems::Content))
        .add_systems(Last, keep_save)
        .run()
}

/// Plays out time away and queues what there is to tell about it.
fn come_back(game: &mut Game, secs: f64, pages: &mut Pages) {
    let first = game.memories;
    let journal = game.fast_forward(secs);
    if journal.secs >= AWAY_SECS {
        pages.push(Page::journal(&journal));
    }
    for index in first..game.memories {
        pages.push(Page::memory(index));
    }
}

fn pass_time(
    time: Res<Time<Real>>,
    mut file: ResMut<SaveFile>,
    mut dream: ResMut<Dream>,
    mut pages: ResMut<Pages>,
    mut happened: MessageWriter<Happened>,
    mut events: Local<Vec<Event>>,
) {
    let now = save::unix_now();
    let gap = now - file.last_seen;
    file.last_seen = now;
    if gap >= AWAY_SECS {
        come_back(&mut dream.0, gap, &mut pages);
        return;
    }
    dream.0.advance(time.delta_secs_f64().min(AWAY_SECS), &mut events);
    for event in events.drain(..) {
        if let Event::MemoryFound { index } = event {
            pages.push(Page::memory(index));
        }
        happened.write(Happened(event));
    }
}

fn keep_save(
    time: Res<Time<Real>>,
    mut file: ResMut<SaveFile>,
    dream: Res<Dream>,
    locale: Res<Locale>,
    mut exits: MessageReader<AppExit>,
) {
    let leaving = exits.read().next().is_some();
    if !file.timer.tick(time.delta()).just_finished() && !leaving {
        return;
    }
    let Some(path) = &file.path else { return };
    let save = Save::new(dream.0.clone(), locale.language(), file.last_seen);
    if let Err(error) = save::store(path, &save) {
        error!("cannot save to {}: {error}", path.display());
    }
}

fn title_window(locale: Res<Locale>, mut window: Single<&mut Window>) {
    window.title = locale.text(&Tr::new("game-title"));
}

fn take_shot(time: Res<Time<Real>>, mut shot: ResMut<Shot>, mut commands: Commands) {
    if shot.after.tick(time.delta()).just_finished() {
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(shot.path.clone())).observe(
            |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            },
        );
    }
}
