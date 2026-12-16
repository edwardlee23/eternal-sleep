//! Sound, made from sums of sines and noise when the game starts, as the pictures
//! are made from text: no recordings, so no licences.

use crate::{
    app::{Dream, Happened},
    settings::Settings,
    sim::{Event, MEMORIES, Unit},
};
use bevy::{audio::Volume, prelude::*};
use std::{collections::HashMap, f32::consts::TAU};

const RATE: u32 = 32_000;
/// Without an audio device effects would wait for ever; this many may.
const MOST_WAITING: usize = 8;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, tune).add_systems(Update, (play_theme, play_effects));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Effect {
    Step,
    Hit,
    Crit,
    Ouch,
    Heal,
    Surge,
    Victory,
    Fall,
    Memory,
    Find,
}

impl Effect {
    const ALL: [Self; 10] = [
        Self::Step,
        Self::Hit,
        Self::Crit,
        Self::Ouch,
        Self::Heal,
        Self::Surge,
        Self::Victory,
        Self::Fall,
        Self::Memory,
        Self::Find,
    ];

    fn of(event: &Event) -> Option<Self> {
        Some(match event {
            // The blow that glanced off is heard by itself.
            Event::Encounter | Event::Glanced { .. } => return None,
            Event::Act { .. } => Self::Step,
            Event::Hurt { unit: Unit::Hero(_), .. } => Self::Ouch,
            Event::Hurt { crit: true, .. } => Self::Crit,
            Event::Hurt { .. } => Self::Hit,
            Event::Healed { .. } => Self::Heal,
            Event::Surge => Self::Surge,
            Event::Victory => Self::Victory,
            Event::PartyFell => Self::Fall,
            Event::MemoryFound { .. } | Event::Awoke { .. } => Self::Memory,
            Event::KeepsakeFound(_) => Self::Find,
        })
    }

    /// Seconds before the same effect may start again, so that a crowd is not a din.
    fn rest(self) -> f32 {
        match self {
            Self::Step => 0.18,
            Self::Hit | Self::Ouch => 0.12,
            Self::Crit => 0.20,
            Self::Heal => 0.35,
            Self::Surge | Self::Victory | Self::Fall | Self::Memory | Self::Find => 0.50,
        }
    }

    fn wave(self) -> Wave {
        let mut w;
        match self {
            Self::Step => {
                w = silence(0.10);
                noise(&mut w, 0.34, 45.0, 0.18);
            }
            Self::Hit => {
                w = silence(0.20);
                noise(&mut w, 0.45, 38.0, 0.35);
                slide(&mut w, 0.0, 0.14, (190.0, 80.0), 0.45);
            }
            Self::Crit => {
                w = silence(0.40);
                noise(&mut w, 0.55, 26.0, 0.6);
                slide(&mut w, 0.0, 0.18, (260.0, 70.0), 0.5);
                bell(&mut w, 0.01, note(86), 0.16, 12.0);
            }
            Self::Ouch => {
                w = silence(0.22);
                noise(&mut w, 0.25, 30.0, 0.12);
                slide(&mut w, 0.0, 0.18, (130.0, 62.0), 0.5);
            }
            Self::Heal => {
                w = silence(0.90);
                bell(&mut w, 0.0, note(79), 0.22, 6.0);
                bell(&mut w, 0.09, note(84), 0.22, 6.0);
            }
            Self::Surge => {
                w = silence(1.60);
                slide(&mut w, 0.0, 0.55, (110.0, 880.0), 0.30);
                noise(&mut w, 0.40, 4.0, 0.25);
                for (n, pitch) in [60, 67, 72, 76].into_iter().enumerate() {
                    bell(&mut w, 0.30 + 0.03 * n as f32, note(pitch), 0.22, 3.5);
                }
            }
            Self::Victory => {
                w = silence(0.90);
                for (n, pitch) in [72, 76, 79].into_iter().enumerate() {
                    bell(&mut w, 0.09 * n as f32, note(pitch), 0.16, 6.5);
                }
            }
            Self::Fall => {
                w = silence(1.80);
                for (n, pitch) in [64, 60, 57].into_iter().enumerate() {
                    bell(&mut w, 0.28 * n as f32, note(pitch), 0.26, 3.5);
                }
                slide(&mut w, 0.0, 1.2, (110.0, 48.0), 0.28);
            }
            Self::Find => {
                w = silence(1.40);
                for (n, pitch) in [84, 88, 91].into_iter().enumerate() {
                    bell(&mut w, 0.35 + 0.07 * n as f32, note(pitch), 0.16, 5.5);
                }
            }
            Self::Memory => {
                w = silence(3.20);
                for (n, pitch) in [67, 72, 76, 79, 84].into_iter().enumerate() {
                    bell(&mut w, 0.16 * n as f32, note(pitch), 0.20, 1.9);
                }
            }
        }
        fade_ends(&mut w);
        w
    }
}

type Wave = Vec<f32>;

fn silence(secs: f32) -> Wave {
    vec![0.0; (secs * RATE as f32) as usize]
}

/// The frequency of a MIDI note; 69 is the A of 440 Hz.
fn note(midi: i32) -> f32 {
    440.0 * 2f32.powf((midi - 69) as f32 / 12.0)
}

/// The samples from a time on, each with the seconds since then.
fn from(wave: &mut Wave, at: f32) -> impl Iterator<Item = (f32, &mut f32)> {
    wave.iter_mut().skip((at * RATE as f32) as usize).enumerate().map(|(n, s)| (n as f32 / RATE as f32, s))
}

/// A music box's tine: struck at once, gone by itself.
fn bell(wave: &mut Wave, at: f32, hz: f32, gain: f32, decay: f32) {
    for (t, sample) in from(wave, at) {
        let left = (-decay * t).exp();
        if left < 0.001 {
            break;
        }
        let strike = (t / 0.004).min(1.0);
        let tine = (TAU * hz * t).sin()
            + 0.30 * left * (TAU * hz * 2.0 * t).sin()
            + 0.14 * left * left * (TAU * hz * 4.1 * t).sin();
        *sample += gain * strike * left * tine;
    }
}

/// A breath of two voices a little out of tune.
fn pad(wave: &mut Wave, at: f32, secs: f32, hz: f32, gain: f32) {
    let swell = |x: f32| x.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * x.clamp(0.0, 1.0));
    for (t, sample) in from(wave, at).take((secs * RATE as f32) as usize) {
        let loud = swell(t / 0.9) * swell((secs - t) / 0.9);
        let voices =
            (TAU * hz * 0.9985 * t).sin() + (TAU * hz * 1.0015 * t).sin() + 0.25 * (TAU * hz * 2.0 * t).sin();
        *sample += gain * loud * voices;
    }
}

/// A tone that moves from one frequency to another and dies away.
fn slide(wave: &mut Wave, at: f32, secs: f32, (low, high): (f32, f32), gain: f32) {
    let mut phase = 0.0;
    for (t, sample) in from(wave, at).take((secs * RATE as f32) as usize) {
        let way = t / secs;
        phase = (phase + (low + (high - low) * way) / RATE as f32).fract();
        *sample += gain * (t / 0.005).min(1.0) * (1.0 - way) * (TAU * phase).sin();
    }
}

/// Noise that dies away; the closer `bright` is to 1, the less of its treble is gone.
fn noise(wave: &mut Wave, gain: f32, decay: f32, bright: f32) {
    let (mut seed, mut smooth) = (0x9E37_79B9_u32, 0.0);
    for (t, sample) in from(wave, 0.0) {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let white = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
        smooth += (white - smooth) * bright;
        *sample += gain * (-decay * t).exp() * smooth;
    }
}

/// Starts and ends a wave at silence, so that neither clicks.
fn fade_ends(wave: &mut Wave) {
    let edge = (RATE as usize / 200).min(wave.len() / 2);
    let last = wave.len() - 1;
    for n in 0..edge {
        let share = n as f32 / edge as f32;
        wave[n] *= share;
        wave[last - n] *= share;
    }
}

const BEAT: f32 = 60.0 / 72.0;
const BAR: f32 = 4.0 * BEAT;
/// The four bars someone hums beside the bed, as beats and notes. The last beat is missing.
const SONG: [(f32, i32); 15] = [
    (0.0, 76),
    (1.0, 79),
    (2.0, 81),
    (3.0, 79),
    (4.0, 76),
    (5.5, 72),
    (6.0, 74),
    (7.0, 76),
    (8.0, 81),
    (9.5, 84),
    (10.0, 83),
    (11.0, 81),
    (12.0, 79),
    (13.0, 74),
    (14.0, 71),
];
/// What comes after, once the last memory is back.
const ENDING: [(f32, i32); 9] = [
    (15.0, 74),
    (16.0, 72),
    (18.0, 76),
    (20.0, 81),
    (22.0, 79),
    (24.0, 74),
    (25.0, 76),
    (26.0, 71),
    (28.0, 72),
];
/// Two notes lost in the bars where the ending should be.
const ECHO: [(f32, i32); 2] = [(20.0, 76), (26.0, 79)];

const C: [i32; 3] = [48, 55, 64];
const A_MINOR: [i32; 3] = [45, 52, 60];
const F: [i32; 3] = [41, 53, 60];
const G: [i32; 3] = [43, 50, 59];

/// Eight bars that can be repeated. Before the last memory the song breaks off.
fn theme(whole: bool) -> Wave {
    let mut w = silence(8.0 * BAR);
    let second = if whole { [C, F, G, C] } else { [A_MINOR, F, A_MINOR, G] };
    for (bar, chord) in [C, A_MINOR, F, G].into_iter().chain(second).enumerate() {
        for pitch in chord {
            pad(&mut w, bar as f32 * BAR, BAR, note(pitch), 0.05);
        }
    }
    let rest: &[(f32, i32)] = if whole { &ENDING } else { &ECHO };
    for &(beat, pitch) in SONG.iter().chain(rest) {
        bell(&mut w, beat * BEAT, note(pitch), 0.16, 1.8);
    }
    fade_ends(&mut w);
    w
}

/// The wave as a WAV file: one channel of 16 bits.
fn wav(wave: &Wave) -> AudioSource {
    let size = wave.len() as u32 * 2;
    let mut bytes = Vec::with_capacity(44 + size as usize);
    bytes.extend(b"RIFF");
    bytes.extend((36 + size).to_le_bytes());
    bytes.extend(b"WAVEfmt ");
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(RATE.to_le_bytes());
    bytes.extend((RATE * 2).to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(16u16.to_le_bytes());
    bytes.extend(b"data");
    bytes.extend(size.to_le_bytes());
    for sample in wave {
        bytes.extend(((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16).to_le_bytes());
    }
    AudioSource { bytes: bytes.into() }
}

#[derive(Resource)]
struct Effects(HashMap<Effect, Handle<AudioSource>>);

#[derive(Component)]
struct Theme {
    whole: bool,
}

#[derive(Component)]
struct Playing;

fn tune(mut commands: Commands, mut sources: ResMut<Assets<AudioSource>>) {
    commands.insert_resource(Effects(Effect::ALL.map(|e| (e, sources.add(wav(&e.wave())))).into()));
}

/// Loudness is heard in proportions, so half way up is a quarter of the amplitude.
fn volume(percent: u32) -> Volume {
    Volume::Linear((percent as f32 / 100.0).powi(2))
}

/// Keeps the song going while the game is in front.
fn play_theme(
    mut commands: Commands,
    dream: Res<Dream>,
    settings: Res<Settings>,
    window: Single<&Window>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut playing: Query<(Entity, &Theme, Option<&mut AudioSink>)>,
) {
    let whole = dream.0.memories >= MEMORIES;
    let loud = settings.music();
    let Some((entity, theme_now, sink)) = playing.iter_mut().next() else {
        let song = theme(whole);
        commands.spawn((
            Theme { whole },
            AudioPlayer::new(sources.add(wav(&song))),
            PlaybackSettings::LOOP.with_volume(volume(loud)),
        ));
        return;
    };
    if theme_now.whole != whole {
        commands.entity(entity).despawn();
        return;
    }
    let Some(mut sink) = sink else { return };
    let heard = window.focused && loud > 0;
    if heard && sink.is_paused() {
        sink.play();
    } else if !heard && !sink.is_paused() {
        sink.pause();
    }
    if settings.is_changed() {
        sink.set_volume(volume(loud));
    }
}

/// When each effect was last started.
#[derive(Default)]
struct Rests(HashMap<Effect, f32>);

impl Rests {
    /// Whether the effect may start now; if so, its rest begins.
    fn allow(&mut self, effect: Effect, now: f32) -> bool {
        let rested = self.0.get(&effect).is_none_or(|last| now - last >= effect.rest());
        if rested {
            self.0.insert(effect, now);
        }
        rested
    }
}

fn play_effects(
    mut commands: Commands,
    time: Res<Time>,
    settings: Res<Settings>,
    window: Single<&Window>,
    effects: Res<Effects>,
    mut happened: MessageReader<Happened>,
    waiting: Query<(), (With<Playing>, Without<AudioSink>)>,
    mut rests: Local<Rests>,
    mut count: Local<u32>,
) {
    let mut room = MOST_WAITING.saturating_sub(waiting.iter().len());
    for Happened(event) in happened.read() {
        let Some(effect) = Effect::of(event) else { continue };
        if room == 0 || settings.effects() == 0 || !window.focused {
            continue;
        }
        if !rests.allow(effect, time.elapsed_secs()) {
            continue;
        }
        room -= 1;
        // A little higher or lower each time, or the same hit over and over would tire.
        *count = (*count + 1) % 5;
        commands.spawn((
            Playing,
            AudioPlayer::new(effects.0[&effect].clone()),
            PlaybackSettings::DESPAWN
                .with_volume(volume(settings.effects()))
                .with_speed(0.94 + 0.03 * *count as f32),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Game;

    fn peak(wave: &[f32]) -> f32 {
        wave.iter().fold(0.0, |loudest, s| loudest.max(s.abs()))
    }

    #[test]
    fn waves_begin_and_end_at_silence_and_do_not_clip() {
        let effects = Effect::ALL.map(|e| (format!("{e:?}"), e.wave()));
        let themes = [false, true].map(|whole| (format!("theme, whole: {whole}"), theme(whole)));
        for (name, wave) in effects.into_iter().chain(themes) {
            let loudest = peak(&wave);
            assert!((0.05..1.0).contains(&loudest), "{name}: peak {loudest}");
            assert!(wave[0] == 0.0 && wave[wave.len() - 1] == 0.0, "{name}: a click");
            // Cut off before it died away, it would end with a bump.
            assert!(peak(&wave[wave.len() - RATE as usize / 100..]) < 0.03, "{name}: cut off");
        }
    }

    #[test]
    fn the_song_breaks_off_until_it_is_whole() {
        let (broken, whole) = (theme(false), theme(true));
        assert_eq!(broken.len(), whole.len());
        let missing = (15.0 * BEAT * RATE as f32) as usize;
        assert_eq!(broken[1000..missing], whole[1000..missing]);
        assert_ne!(broken[missing..], whole[missing..]);
    }

    #[test]
    fn an_effect_rests_before_it_starts_again() {
        let mut rests = Rests::default();
        assert!(rests.allow(Effect::Hit, 1.0));
        assert!(!rests.allow(Effect::Hit, 1.05));
        assert!(rests.allow(Effect::Crit, 1.05), "another effect is free");
        assert!(rests.allow(Effect::Hit, 1.0 + Effect::Hit.rest() + 0.001));
    }

    #[test]
    fn without_a_device_effects_do_not_pile_up() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<AudioSource>()
            .init_resource::<Settings>()
            .insert_resource(Dream(Game::new(1)))
            .add_message::<Happened>()
            .add_plugins(plugin);
        app.world_mut().spawn(Window { focused: true, ..default() });
        let events = [Event::Surge, Event::Victory, Event::PartyFell, Event::MemoryFound { index: 0 }];
        for _ in 0..20 {
            let all_kinds = [
                Event::Act { unit: Unit::Hero(0), art: false },
                Event::Hurt { unit: Unit::Hero(0), amount: 1.0, crit: false },
                Event::Hurt { unit: Unit::Foe(0), amount: 1.0, crit: false },
                Event::Hurt { unit: Unit::Foe(0), amount: 1.0, crit: true },
                Event::Healed { unit: Unit::Hero(0), amount: 1.0 },
            ];
            for event in events.into_iter().chain(all_kinds) {
                app.world_mut().write_message(Happened(event));
            }
            app.update();
        }
        let waiting = app.world_mut().query_filtered::<(), With<Playing>>().iter(app.world()).len();
        assert_eq!(waiting, MOST_WAITING);
        assert_eq!(app.world_mut().query::<&Theme>().iter(app.world()).len(), 1);
    }
}
