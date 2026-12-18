//! Puts the pieces together: the clock that drives the rules, the save, the window.

use crate::{
    hud::{self, Notice, Page, Pages},
    i18n::{self, Language, Locale, Tr},
    matter,
    save::{self, Loaded, Lock, Save},
    settings::Settings,
    sim::{Event, Game},
    sound, sprites, stage,
};
use bevy::{
    app::OnAppExitSystems,
    camera::RenderTarget,
    ecs::system::NonSendMarker,
    prelude::*,
    render::{
        Render, RenderApp,
        render_resource::{PipelineCache, PollType, TextureFormat},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    time::Real,
    window::{PrimaryWindow, WindowMode},
    winit::{UpdateMode, WINIT_WINDOWS, WinitSettings},
};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};
use winit::window::Icon;

/// A gap in the clock this long (a sleeping computer) counts as time away.
const AWAY_SECS: f64 = 60.0;
/// After a gap longer than this nobody watched what happened in it, as in a hidden
/// browser tab, so it is not shown all at once. Slow machines stay below it.
const WATCHED_SECS: f64 = 1.0;
/// A browser closes a page without telling the game, so there it saves every second.
const AUTOSAVE_SECS: f32 = if cfg!(target_arch = "wasm32") { 1.0 } else { 15.0 };
/// Frames a second. The game is left open for hours, and behind other windows it
/// needs no more than the rules' ten ticks.
const FRONT_FPS: f64 = 60.0;
const BACK_FPS: f64 = 10.0;

#[derive(Resource)]
pub struct Dream(pub Game);

/// A game event, passed on to the stage and the HUD.
#[derive(Message, Clone, Copy)]
pub struct Happened(pub Event);

/// The player goes on with a pasted save.
#[derive(Message, Clone)]
pub struct TakeOver(pub Box<Save>);

/// The pasted save is in the place of the old one.
#[derive(Message, Clone, Copy)]
pub struct Replaced;

#[derive(Resource)]
struct SaveFile {
    /// The path with the claim on it; None when this game cannot be saved.
    file: Option<(PathBuf, Lock)>,
    /// The last save failed, and the player has been told.
    failing: bool,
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
    ready: Drawn,
    picture: Handle<Image>,
}

/// Whether the renderer has made everything it needs to draw. Until then it leaves
/// things out, and without a graphics card that takes longer than the whole moment.
#[derive(Resource, Clone, Default)]
struct Drawn(Arc<AtomicBool>);

pub fn run() -> AppExit {
    let now = save::unix_now();
    let mut pages = Pages::default();
    let mut problem = None;
    let opened = open_save(&mut problem);
    if let Some((notice, _)) = &problem {
        pages.push(Page::notice(*notice));
    }
    let (file, saved) = match opened {
        Some((path, lock, saved)) => (Some((path, lock)), saved),
        None => (None, None),
    };
    let system = Language::of_system();
    let (game, language, mut settings) = match saved {
        Some(mut save) => {
            come_back(&mut save.game, now - save.saved_at, &mut pages);
            let language = save.language();
            (save.game, language, save.settings)
        }
        None => {
            pages.push(Page::new("intro-title", [Tr::new("intro-text"), Tr::new("intro-hint")]));
            (Game::new(now.to_bits()), Some(system), Settings::default())
        }
    };
    let locale = Locale::new(settings.language(language, system));
    let shot = std::env::var_os("ETERNAL_SLEEP_SHOT").map(PathBuf::from);

    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: locale.text(&Tr::new("game-title")),
            resolution: (1280, 720).into(),
            // A browser's page is as large as it is; the canvas must not be larger.
            resize_constraints: if cfg!(target_arch = "wasm32") {
                WindowResizeConstraints { min_width: 1.0, min_height: 1.0, ..default() }
            } else {
                WindowResizeConstraints { min_width: 800.0, min_height: 450.0, ..default() }
            },
            visible: shot.is_none(),
            mode: window_mode(&settings),
            // In a browser: the canvas in web/index.html, as large as the page.
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    }));
    if let Some((_, detail)) = problem {
        error!("{detail}");
    }
    keep_pace(&mut app.world_mut().resource_mut::<Time<Virtual>>());

    if let Some(path) = shot {
        let ready = Drawn::default();
        let picture = Image::new_target_texture(1280, 720, TextureFormat::Rgba8UnormSrgb, None);
        let picture = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.insert_resource(ready.clone()).add_systems(Render, note_drawn);
        }
        app.insert_resource(WinitSettings::continuous())
            .insert_resource(Shot { path, after: Timer::from_seconds(6.0, TimerMode::Once), ready, picture })
            .add_systems(PostStartup, draw_aside)
            .add_systems(Update, take_shot);
    } else {
        app.insert_resource(frame_limits()).add_plugins(sound::plugin);
    }

    app.insert_resource(Dream(game))
        .insert_resource(locale)
        .insert_resource(settings)
        .insert_resource(pages)
        .insert_resource(SaveFile {
            file,
            failing: false,
            last_seen: now,
            timer: Timer::from_seconds(AUTOSAVE_SECS, TimerMode::Repeating),
        })
        .add_message::<Happened>()
        .add_message::<TakeOver>()
        .add_message::<Replaced>()
        .add_plugins((matter::plugin, stage::plugin, hud::plugin))
        .add_systems(PreUpdate, pass_time)
        .add_systems(
            Update,
            (
                show_icon,
                take_over,
                title_window.run_if(resource_changed::<Locale>),
                fill_screen.run_if(resource_changed::<Settings>),
            ),
        )
        .add_systems(PostUpdate, i18n::translate.before(bevy::ui::UiSystems::Content))
        // In this set it runs after the system that turns a closed window into an exit.
        .add_systems(Last, keep_save.in_set(OnAppExitSystems))
        .run()
}

fn frame_limits() -> WinitSettings {
    // Input waits for the next frame: if it caused one, a moving mouse would lift the limit.
    let at_most = |fps: f64| UpdateMode::Reactive {
        wait: Duration::from_secs_f64(1.0 / fps),
        react_to_device_events: false,
        react_to_user_events: false,
        react_to_window_events: false,
    };
    WinitSettings { focused_mode: at_most(FRONT_FPS), unfocused_mode: at_most(BACK_FPS) }
}

type Opened = (PathBuf, Lock, Option<Box<Save>>);

/// Claims and reads the save. None means this game must not touch it; the problem
/// says why, for the player and for the log.
fn open_save(problem: &mut Option<(Notice, String)>) -> Option<Opened> {
    let Some(path) = save::default_path() else {
        *problem = Some((Notice::NotSaving, "there is no user data folder".to_owned()));
        return None;
    };
    let opened = save::claim(&path).and_then(|lock| match lock {
        Some(lock) => Ok(Some((lock, save::load(&path)?))),
        None => Ok(None),
    });
    match opened {
        Ok(Some((lock, Loaded::Save(save)))) => Some((path, lock, Some(save))),
        Ok(Some((lock, Loaded::Nothing))) => Some((path, lock, None)),
        Ok(Some((lock, Loaded::SetAside))) => {
            *problem = Some((Notice::SetAside, format!("{} was unusable and is renamed", path.display())));
            Some((path, lock, None))
        }
        Ok(None) => {
            *problem = Some((Notice::AlreadyOpen, "another copy of the game holds the save".to_owned()));
            None
        }
        Err(error) => {
            *problem = Some((Notice::NotSaving, format!("cannot open {}: {error}", path.display())));
            None
        }
    }
}

/// Plays out time away and queues what there is to tell about it.
fn come_back(game: &mut Game, secs: f64, pages: &mut Pages) {
    let first = game.memories;
    let journal = game.fast_forward(secs);
    // A new sleep has to be explained, however short the gap.
    if journal.secs >= AWAY_SECS || journal.awakenings > 0 {
        pages.tell(&journal);
    }
    for index in first..game.memories {
        pages.push(Page::memory(index));
    }
}

/// The stage and the sound go by the virtual clock, which Bevy lets go at most a quarter of a
/// second a frame. The rules go up to `WATCHED_SECS` a frame with what is shown, so on a slow
/// machine the scene would fall behind them, and moves would be cut off.
fn keep_pace(time: &mut Time<Virtual>) {
    time.set_max_delta(core::time::Duration::from_secs_f64(WATCHED_SECS));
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
    let secs = time.delta_secs_f64().min(AWAY_SECS);
    dream.0.advance(secs, &mut events);
    for event in events.drain(..) {
        if let Event::MemoryFound { index } = event {
            pages.push(Page::memory(index));
        }
        if secs <= WATCHED_SECS || matches!(event, Event::Awoke { .. }) {
            happened.write(Happened(event));
        }
    }
}

/// Puts a pasted save in the place of this one, which is kept beside it.
fn take_over(
    mut asked: MessageReader<TakeOver>,
    mut file: ResMut<SaveFile>,
    mut dream: ResMut<Dream>,
    locale: Res<Locale>,
    settings: Res<Settings>,
    mut pages: ResMut<Pages>,
    mut replaced: MessageWriter<Replaced>,
) {
    for TakeOver(save) in asked.read() {
        if let Some((path, _)) = &file.file {
            let ours = Save::new(dream.0.clone(), locale.language(), settings.clone(), file.last_seen);
            if let Err(error) = save::keep_aside(path, &ours) {
                error!("cannot keep the save that is to be replaced: {error}");
                pages.push(Page::notice(Notice::NotSaving));
                continue;
            }
        }
        dream.0 = save.game.clone();
        // What is still to be read is about the dream that was here.
        *pages = Pages::default();
        replaced.write(Replaced);
        come_back(&mut dream.0, file.last_seen - save.saved_at, &mut pages);
        // The next frame writes it.
        let whole = file.timer.duration();
        file.timer.set_elapsed(whole);
    }
}

fn keep_save(
    time: Res<Time<Real>>,
    mut file: ResMut<SaveFile>,
    dream: Res<Dream>,
    locale: Res<Locale>,
    settings: Res<Settings>,
    mut pages: ResMut<Pages>,
    mut exits: MessageReader<AppExit>,
) {
    let leaving = exits.read().next().is_some();
    if !file.timer.tick(time.delta()).just_finished() && !leaving {
        return;
    }
    let Some((path, _)) = &file.file else { return };
    let save = Save::new(dream.0.clone(), locale.language(), settings.clone(), file.last_seen);
    let result = save::store(path, &save);
    if let Err(error) = &result {
        error!("cannot save to {}: {error}", path.display());
        if !file.failing {
            pages.push(Page::notice(Notice::NotSaving));
        }
    }
    file.failing = result.is_err();
}

fn title_window(locale: Res<Locale>, mut window: Single<&mut Window>) {
    window.title = locale.text(&Tr::new("game-title"));
}

/// Puts the icon on the window, once there is one. Bevy has no setting for it.
fn show_icon(
    window: Single<Entity, With<PrimaryWindow>>,
    mut done: Local<bool>,
    // Windows can only be reached from the main thread.
    _main_thread: NonSendMarker,
) {
    const SCALE: usize = 4;
    if *done {
        return;
    }
    WINIT_WINDOWS.with_borrow(|windows| {
        let Some(window) = windows.get_window(*window) else { return };
        *done = true;
        let side = (sprites::SIZE * SCALE) as u32;
        match Icon::from_rgba(sprites::icon(SCALE), side, side) {
            Ok(icon) => {
                #[cfg(windows)]
                winit::platform::windows::WindowExtWindows::set_taskbar_icon(&**window, Some(icon.clone()));
                window.set_window_icon(Some(icon));
            }
            Err(error) => warn!("no window icon: {error}"),
        }
    });
}

fn window_mode(settings: &Settings) -> WindowMode {
    if settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    }
}

fn fill_screen(settings: Res<Settings>, mut window: Single<&mut Window>) {
    let mode = window_mode(&settings);
    if window.mode != mode {
        window.mode = mode;
    }
}

/// Draws into a picture instead of the window: some systems give a hidden window
/// nothing to draw on, and then nothing at all is drawn.
fn draw_aside(shot: Res<Shot>, camera: Single<Entity, With<Camera>>, mut commands: Commands) {
    let target = RenderTarget::Image(shot.picture.clone().into());
    commands.entity(*camera).insert((target, IsDefaultUiCamera));
}

/// Also waits for the frames handed over so far. No window slows the game down here, and
/// without a graphics card frames would pile up until the memory is full.
fn note_drawn(pipelines: Res<PipelineCache>, ready: Res<Drawn>, device: Res<RenderDevice>) {
    if let Err(error) = device.poll(PollType::wait_indefinitely()) {
        warn!("cannot wait for a frame: {error}");
    }
    ready.0.store(pipelines.waiting_pipelines().next().is_none(), Ordering::Relaxed);
}

/// Counts with the game's clock, which takes short steps however slow the frames are.
fn take_shot(time: Res<Time>, mut shot: ResMut<Shot>, mut commands: Commands) {
    if !shot.ready.0.load(Ordering::Relaxed) {
        return;
    }
    if shot.after.tick(time.delta()).just_finished() {
        commands
            .spawn(Screenshot::image(shot.picture.clone()))
            .observe(save_to_disk(shot.path.clone()))
            .observe(|_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                exit.write(AppExit::Success);
            });
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_scene_keeps_pace_with_the_rules_at_two_frames_a_second() {
        use bevy::time::TimeUpdateStrategy;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(core::time::Duration::from_millis(500)));
        keep_pace(&mut app.world_mut().resource_mut::<Time<Virtual>>());
        for _ in 0..3 {
            app.update();
        }
        assert_eq!(app.world().resource::<Time>().delta_secs(), 0.5);
    }

    use super::*;

    #[test]
    fn nothing_lifts_the_frame_limits() {
        let limits = frame_limits();
        for (focused, shortest) in [(true, 1.0 / 60.0), (false, 1.0 / 10.0)] {
            let UpdateMode::Reactive {
                wait,
                react_to_device_events: false,
                react_to_user_events: false,
                react_to_window_events: false,
            } = limits.update_mode(focused)
            else {
                panic!("focused {focused}: something besides time starts a frame");
            };
            assert!(wait.as_secs_f64() >= shortest - 1e-6, "focused {focused}: {wait:?}");
        }
    }

    #[test]
    fn gaps_in_a_row_are_told_in_one_journal() {
        let mut pages = Pages::default();
        let mut game = Game::new(1);
        game.tends_bonds = false;
        for _ in 0..12 {
            come_back(&mut game, 3600.0, &mut pages);
        }
        let memories = game.memories;
        assert!(memories > 0);
        assert_eq!(pages.waiting(), 1 + memories as usize);
        let told = pages.unread_journal().unwrap();
        assert_eq!((told.secs, told.from_depth, told.to_depth), (12.0 * 3600.0, 1, game.depth));
        assert_eq!((told.victories, told.falls, told.memories), (game.victories, game.falls, memories));
        assert_eq!(told.reverie, game.reverie);

        // Once it has been read, the next gap gets a journal of its own.
        while pages.waiting() > 0 {
            pages.turn();
        }
        come_back(&mut game, 3600.0, &mut pages);
        assert_eq!(pages.unread_journal().unwrap().secs, 3600.0);
    }

    #[test]
    fn a_pasted_save_replaces_ours_and_ours_is_kept() {
        let folder = std::env::temp_dir().join(format!("eternal-sleep-{}-take-over", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        let path = folder.join("save.json");
        let lock = save::claim(&path).unwrap().unwrap();
        let (mut ours, mut theirs) = (Game::new(1), Game::new(2));
        ours.fast_forward(600.0);
        theirs.fast_forward(7200.0);
        let mut pages = Pages::default();
        come_back(&mut ours, 600.0, &mut pages);
        assert!(pages.waiting() > 0);
        let mut app = App::new();
        app.insert_resource(Dream(ours.clone()))
            .insert_resource(Locale::new(Language::English))
            .init_resource::<Settings>()
            .insert_resource(pages)
            .insert_resource(SaveFile {
                file: Some((path, lock)),
                failing: false,
                last_seen: 10_000.0,
                timer: Timer::from_seconds(AUTOSAVE_SECS, TimerMode::Repeating),
            })
            .add_message::<TakeOver>()
            .add_message::<Replaced>()
            .add_systems(Update, take_over);
        let save = Save::new(theirs.clone(), Language::English, Settings::default(), 10_000.0 - 3600.0);
        app.world_mut().write_message(TakeOver(Box::new(save)));
        app.update();

        theirs.fast_forward(3600.0);
        assert_eq!(app.world().resource::<Dream>().0, theirs);
        assert_eq!(app.world().resource::<Messages<Replaced>>().len(), 1);
        assert_eq!(app.world().resource::<Pages>().unread_journal().unwrap().secs, 3600.0);
        let kept = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path());
        let kept: Vec<_> = kept.filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
        assert_eq!(kept.len(), 1);
        let Loaded::Save(kept) = save::load(&kept[0]).unwrap() else { panic!("ours is not usable") };
        assert_eq!(kept.game, ours);
        drop(app);
        std::fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn what_nobody_watched_is_not_shown() {
        // At a Nightmare that falls at once, with the next memory.
        let mut start = Game::new(1);
        (start.depth, start.best_depth, start.lucidity) = (10, 10, 1000);
        let after = |secs: f64| {
            let mut app = App::new();
            app.insert_resource(Dream(start.clone()))
                .init_resource::<Pages>()
                .init_resource::<Time<Real>>()
                .insert_resource(SaveFile {
                    file: None,
                    failing: false,
                    last_seen: save::unix_now(),
                    timer: Timer::from_seconds(AUTOSAVE_SECS, TimerMode::Repeating),
                })
                .add_message::<Happened>()
                .add_systems(Update, pass_time);
            let mut shown = 0;
            // The clock starts at its first step; the second ends in the middle of the fight.
            for step in [0.0, 2.5, secs] {
                app.world_mut()
                    .resource_mut::<Time<Real>>()
                    .update_with_duration(Duration::from_secs_f64(step));
                app.update();
                shown = app.world_mut().resource_mut::<Messages<Happened>>().drain().count();
            }
            (app.world().resource::<Dream>().0.clone(), shown, app.world().resource::<Pages>().waiting())
        };
        let (_, shown, _) = after(0.9);
        assert!(shown > 0, "a slow machine still shows the fight");
        let (game, shown, pages) = after(30.0);
        let mut same = start.clone();
        same.advance(2.5, &mut Vec::new());
        same.advance(30.0, &mut Vec::new());
        assert_eq!(game, same, "the rules went on");
        assert_eq!(shown, 0);
        assert!(pages > 0 && pages == game.memories as usize, "memories are told all the same");
    }

    #[test]
    fn an_awakening_is_told_however_short_the_gap() {
        // The game was closed for a moment.
        let mut pages = Pages::default();
        let mut game = Game::about_to_awaken(5.0);
        come_back(&mut game, 30.0, &mut pages);
        assert_eq!((game.awakenings, pages.waiting()), (2, 1));
        assert_eq!(pages.unread_journal().unwrap().awakenings, 1);

        // Or the window stood still.
        let mut app = App::new();
        app.insert_resource(Dream(Game::about_to_awaken(5.0)))
            .init_resource::<Pages>()
            .init_resource::<Time<Real>>()
            .insert_resource(SaveFile {
                file: None,
                failing: false,
                last_seen: save::unix_now(),
                timer: Timer::from_seconds(AUTOSAVE_SECS, TimerMode::Repeating),
            })
            .add_message::<Happened>()
            .add_systems(Update, pass_time);
        for step in [0.0, 30.0] {
            let step = Duration::from_secs_f64(step);
            app.world_mut().resource_mut::<Time<Real>>().update_with_duration(step);
            app.update();
        }
        let shown: Vec<_> = app.world_mut().resource_mut::<Messages<Happened>>().drain().collect();
        assert!(matches!(shown[..], [Happened(Event::Awoke { .. })]));
    }

    #[test]
    fn a_short_gap_is_not_worth_a_page() {
        let mut pages = Pages::default();
        come_back(&mut Game::new(1), AWAY_SECS - 1.0, &mut pages);
        assert_eq!(pages.waiting(), 0);
    }
}
