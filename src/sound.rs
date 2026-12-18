//! Sound, made from sums of sines and noise when the game starts, as the pictures
//! are made from text: no recordings, so no licences.

use crate::{
    app::{Dream, Happened},
    moves::{self, Family, Who},
    settings::Settings,
    sim::{Event, Game, MEMORIES, Phase, Unit},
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
    Swing,
    Throw,
    Cast,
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
    const ALL: [Self; 13] = [
        Self::Step,
        Self::Swing,
        Self::Throw,
        Self::Cast,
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

    fn of(event: &Event, game: &Game) -> Option<Self> {
        Some(match event {
            // The blow that glanced off is heard by itself.
            Event::Encounter | Event::Glanced { .. } | Event::Met { gift: None, .. } => return None,
            Event::Act { unit, deed, .. } => match moves::of(Who::of(game, *unit), *deed).family {
                Family::Step => Self::Step,
                Family::Blade => Self::Swing,
                Family::Throw => Self::Throw,
                Family::Spell => Self::Cast,
            },
            Event::Hurt { unit: Unit::Hero(_), .. } => Self::Ouch,
            Event::Hurt { crit: true, .. } => Self::Crit,
            Event::Hurt { .. } => Self::Hit,
            Event::Healed { .. } => Self::Heal,
            Event::Surge => Self::Surge,
            Event::Victory => Self::Victory,
            Event::PartyFell => Self::Fall,
            Event::MemoryFound { .. } | Event::Awoke { .. } => Self::Memory,
            Event::KeepsakeFound(_) | Event::Met { gift: Some(_), .. } => Self::Find,
        })
    }

    /// Seconds before the same effect may start again, so that a crowd is not a din.
    fn rest(self) -> f32 {
        match self {
            Self::Step | Self::Swing | Self::Throw | Self::Cast => 0.18,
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
            Self::Swing => {
                w = silence(0.22);
                noise(&mut w, 0.26, 20.0, 0.55);
                slide(&mut w, 0.0, 0.16, (620.0, 210.0), 0.10);
            }
            Self::Throw => {
                w = silence(0.16);
                noise(&mut w, 0.16, 34.0, 0.7);
                slide(&mut w, 0.0, 0.12, (480.0, 1100.0), 0.10);
            }
            Self::Cast => {
                w = silence(0.45);
                slide(&mut w, 0.0, 0.22, (300.0, 900.0), 0.09);
                bell(&mut w, 0.03, note(91), 0.08, 11.0);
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

/// What the song depends on. The melody is the same everywhere, since it is the one that
/// somebody hums beside the bed; what is under it belongs to the place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Score {
    place: u32,
    /// Before the last memory the song breaks off.
    whole: bool,
}

impl Score {
    fn of(game: &Game) -> Self {
        Self { place: game.stratum(), whole: game.memories >= MEMORIES }
    }

    /// Everything that sounds in the eight bars, which can be repeated.
    fn parts(self) -> Vec<Part> {
        let mut parts = Vec::new();
        let second = if self.whole { [C, F, G, C] } else { [A_MINOR, F, A_MINOR, G] };
        for (bar, chord) in [C, A_MINOR, F, G].into_iter().chain(second).enumerate() {
            self.accompany(bar as f32 * BAR, bar, chord, &mut parts);
        }
        let rest: &[(f32, i32)] = if self.whole { &ENDING } else { &ECHO };
        // The last place is empty, and the notes hang in it for longer.
        let decay = if self.place == 4 { 1.2 } else { 1.8 };
        for &(beat, pitch) in SONG.iter().chain(rest) {
            parts.push(Part::Bell { at: beat * BEAT, hz: note(pitch), gain: 0.16, decay });
        }
        parts
    }

    fn accompany(self, at: f32, bar: usize, chord: [i32; 3], parts: &mut Vec<Part>) {
        let breath = |pitch, gain| Part::Pad { at, secs: BAR, hz: note(pitch), gain };
        let strike =
            |beat: f32, pitch, gain, decay| Part::Bell { at: at + beat * BEAT, hz: note(pitch), gain, decay };
        let [low, middle, high] = chord;
        match self.place {
            0 => parts.extend(chord.map(|pitch| breath(pitch, 0.05))),
            // Water drips from the shelves.
            1 => {
                parts.extend([breath(low, 0.055), breath(middle, 0.035)]);
                for (beat, pitch) in
                    [(0.5, high + 24), (1.75, middle + 24), (2.5, high + 12), (3.25, middle + 36)]
                {
                    parts.push(strike(beat, pitch, 0.035, 4.5));
                }
            }
            // Every eighth a wheel moves on by a tooth.
            2 => {
                parts.extend([breath(low, 0.04), breath(high, 0.025)]);
                for (n, pitch) in [low, high, middle, high, low, high, middle, high].into_iter().enumerate() {
                    let beat = n as f32 / 2.0;
                    parts.push(strike(beat, pitch + 12, 0.055, 9.0));
                    parts.push(strike(beat, 103, if n % 2 == 0 { 0.016 } else { 0.009 }, 60.0));
                }
            }
            // Light and high, and a leaf turns over now and then.
            3 => {
                parts.extend([breath(middle + 12, 0.035), breath(high + 12, 0.03)]);
                for (n, pitch) in [middle, high, low + 12, high].into_iter().enumerate() {
                    parts.push(strike(2.0 + n as f32 / 3.0, pitch + 24, 0.028, 5.0));
                }
            }
            // Hardly anything: one voice, every other bar.
            _ => {
                if bar.is_multiple_of(2) {
                    parts.push(Part::Pad { at, secs: 2.0 * BAR, hz: note(low), gain: 0.07 });
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Part {
    Bell { at: f32, hz: f32, gain: f32, decay: f32 },
    Pad { at: f32, secs: f32, hz: f32, gain: f32 },
}

/// A song in the making. It takes longer than a frame may, and a browser has no other thread
/// for it, so it is made a part at a time.
struct Composing {
    score: Score,
    wave: Wave,
    parts: Vec<Part>,
}

impl Composing {
    fn new(score: Score) -> Self {
        Self { score, wave: silence(8.0 * BAR), parts: score.parts() }
    }

    /// Adds one part; false once there is none left.
    fn go_on(&mut self) -> bool {
        match self.parts.pop() {
            Some(Part::Bell { at, hz, gain, decay }) => bell(&mut self.wave, at, hz, gain, decay),
            Some(Part::Pad { at, secs, hz, gain }) => pad(&mut self.wave, at, secs, hz, gain),
            None => return false,
        }
        true
    }

    fn finish(mut self) -> Wave {
        while self.go_on() {}
        fade_ends(&mut self.wave);
        self.wave
    }
}

/// A heart under the song while a Nightmare stands there: half a bar, to be repeated.
fn heartbeat() -> Wave {
    let mut w = silence(BAR / 2.0);
    slide(&mut w, 0.02, 0.32, (105.0, 46.0), 0.50);
    slide(&mut w, 0.38, 0.28, (92.0, 42.0), 0.34);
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

/// A song that plays, or the heartbeat under it. Songs blend into each other.
#[derive(Component)]
struct Theme {
    /// None for the heartbeat.
    score: Option<Score>,
    /// How far it has come in, from 0 to 1.
    level: f32,
    /// Another song takes its place.
    leaves: bool,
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

/// The party goes back and forth at a border, and the song does not go along each time.
const SETTLED_SECS: f32 = 10.0;
const BLEND_SECS: f32 = 2.5;

/// What the song should be, for how long that has been so, and the one that is being made.
#[derive(Default)]
struct Conductor {
    wanted: Option<(Score, f32)>,
    composing: Option<Composing>,
}

impl Conductor {
    /// Follows the game, and hands over a song once it is ready.
    fn follow(&mut self, score: Score, playing: Option<Score>, secs: f32) -> Option<(Score, Wave)> {
        let since = self.wanted.filter(|(wanted, _)| *wanted == score).map_or(0.0, |(_, since)| since + secs);
        self.wanted = Some((score, since));
        let at_once = playing.is_none_or(|playing| playing.whole != score.whole);
        let made = self.composing.as_ref().map(|song| song.score);
        if playing == Some(score) {
            self.composing = None;
        } else if made != Some(score) && (at_once || since >= SETTLED_SECS) {
            self.composing = Some(Composing::new(score));
        }
        if self.composing.as_mut()?.go_on() {
            return None;
        }
        self.composing.take().map(|song| (song.score, song.finish()))
    }
}

/// Keeps the song of the place going while the game is in front, and a heartbeat under it
/// in front of a Nightmare.
fn play_theme(
    mut commands: Commands,
    time: Res<Time>,
    dream: Res<Dream>,
    settings: Res<Settings>,
    window: Single<&Window>,
    mut sources: ResMut<Assets<AudioSource>>,
    mut conductor: Local<Conductor>,
    mut playing: Query<(Entity, &mut Theme, Option<&mut AudioSink>)>,
) {
    let game = &dream.0;
    let mut begin = |score, wave: &Wave| {
        commands.spawn((
            Theme { score, level: 0.0, leaves: false },
            AudioPlayer::new(sources.add(wav(wave))),
            PlaybackSettings::LOOP.with_volume(Volume::SILENT),
        ));
    };
    let now = playing.iter().filter(|(_, theme, _)| !theme.leaves).find_map(|(_, theme, _)| theme.score);
    let next = conductor.follow(Score::of(game), now, time.delta_secs());
    if let Some((score, wave)) = &next {
        begin(Some(*score), wave);
    }
    let danger = game.phase == Phase::Fighting && Game::is_boss_depth(game.depth);
    if danger && playing.iter().all(|(_, theme, _)| theme.score.is_some()) {
        begin(None, &heartbeat());
    }

    let heard = window.focused && settings.music() > 0;
    for (entity, mut theme, sink) in &mut playing {
        theme.leaves |= next.is_some() && theme.score.is_some();
        let comes = if theme.score.is_some() { !theme.leaves } else { danger };
        let step = time.delta_secs() / BLEND_SECS;
        theme.level = (theme.level + if comes { step } else { -step }).clamp(0.0, 1.0);
        // Without a device there is no sink, and nothing to blend.
        if theme.leaves && (theme.level == 0.0 || sink.is_none()) {
            commands.entity(entity).despawn();
            continue;
        }
        let Some(mut sink) = sink else { continue };
        let loud = volume(settings.music()) * Volume::Linear(theme.level);
        if sink.volume() != loud {
            sink.set_volume(loud);
        }
        let heard = heard && (theme.level > 0.0 || comes);
        if heard && sink.is_paused() {
            sink.play();
        } else if !heard && !sink.is_paused() {
            sink.pause();
        }
    }
}

/// When each effect was last started.
#[derive(Default)]
struct Rests(HashMap<Effect, f64>);

impl Rests {
    /// Whether the effect may start now; if so, its rest begins.
    fn allow(&mut self, effect: Effect, now: f64) -> bool {
        let rested = self.0.get(&effect).is_none_or(|last| now - last >= f64::from(effect.rest()));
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
    dream: Res<Dream>,
    mut happened: MessageReader<Happened>,
    waiting: Query<(), (With<Playing>, Without<AudioSink>)>,
    mut rests: Local<Rests>,
    mut count: Local<u32>,
) {
    let mut room = MOST_WAITING.saturating_sub(waiting.iter().len());
    for Happened(event) in happened.read() {
        let Some(effect) = Effect::of(event, &dream.0) else { continue };
        if room == 0 || settings.effects() == 0 || !window.focused {
            continue;
        }
        if !rests.allow(effect, time.elapsed_secs_f64()) {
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
    use crate::sim::{DEPTHS_PER_STRATUM, Deed, STRATA};
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn scores() -> impl Iterator<Item = Score> {
        (0..STRATA).flat_map(|place| [false, true].map(|whole| Score { place, whole }))
    }

    fn theme(score: Score) -> Wave {
        Composing::new(score).finish()
    }

    fn peak(wave: &[f32]) -> f32 {
        wave.iter().fold(0.0, |loudest, s| loudest.max(s.abs()))
    }

    #[test]
    fn waves_begin_and_end_at_silence_and_do_not_clip() {
        let effects = Effect::ALL.map(|e| (format!("{e:?}"), e.wave()));
        let themes = scores().map(|score| (format!("{score:?}"), theme(score)));
        let beat = [("heartbeat".to_owned(), heartbeat())];
        for (name, wave) in effects.into_iter().chain(themes).chain(beat) {
            let loudest = peak(&wave);
            assert!((0.05..1.0).contains(&loudest), "{name}: peak {loudest}");
            assert!(wave[0] == 0.0 && wave[wave.len() - 1] == 0.0, "{name}: a click");
            // Cut off before it died away, it would end with a bump.
            assert!(peak(&wave[wave.len() - RATE as usize / 100..]) < 0.03, "{name}: cut off");
        }
    }

    #[test]
    fn the_song_breaks_off_until_it_is_whole() {
        for place in 0..STRATA {
            let [broken, whole] = [false, true].map(|whole| theme(Score { place, whole }));
            assert_eq!(broken.len(), whole.len());
            let missing = (15.0 * BEAT * RATE as f32) as usize;
            let differ = |a: &[f32], b: &[f32]| a.iter().zip(b).any(|(a, b)| (a - b).abs() > 1e-4);
            assert!(!differ(&broken[..missing], &whole[..missing]), "place {place}");
            assert!(differ(&broken[missing..], &whole[missing..]), "place {place}");
        }
    }

    #[test]
    fn each_place_has_a_sound_of_its_own() {
        let themes: Vec<Wave> = (0..STRATA).map(|place| theme(Score { place, whole: true })).collect();
        for (a, one) in themes.iter().enumerate() {
            for (b, other) in themes.iter().enumerate().skip(a + 1) {
                let apart = one.iter().zip(other).map(|(x, y)| (x - y).powi(2)).sum::<f32>();
                let whole = one.iter().map(|x| x * x).sum::<f32>();
                assert!(apart > 0.05 * whole, "{a} and {b} differ by {}", apart / whole);
            }
        }
    }

    /// Plays at a depth for this many seconds; what the songs are then, and the heartbeats.
    fn listen(app: &mut App, depth: u32, secs: u32) -> (Vec<Score>, usize) {
        app.world_mut().resource_mut::<Dream>().0.depth = depth;
        for _ in 0..secs * 20 {
            app.update();
        }
        let themes: Vec<_> = app.world_mut().query::<&Theme>().iter(app.world()).map(|t| t.score).collect();
        (themes.iter().flatten().copied().collect(), themes.iter().filter(|s| s.is_none()).count())
    }

    fn silent_app() -> App {
        silent_app_with(Game::new(1))
    }

    fn silent_app_with(game: Game) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(50)))
            .init_asset::<AudioSource>()
            .init_resource::<Settings>()
            .insert_resource(Dream(game))
            .add_message::<Happened>()
            .add_plugins(plugin);
        app.world_mut().spawn(Window { focused: true, ..default() });
        app
    }

    #[test]
    fn the_song_follows_the_place_and_the_last_memory() {
        let mut app = silent_app();
        let song = |place, whole| vec![Score { place, whole }];
        // A game that goes on at the bottom starts with the song from there.
        assert_eq!(listen(&mut app, 45, 12), (song(4, false), 0));
        // A moment in another place is not enough.
        assert_eq!(listen(&mut app, 1, 8), (song(4, false), 0));
        assert_eq!(listen(&mut app, 45, 8), (song(4, false), 0));
        assert_eq!(listen(&mut app, 1, 30), (song(0, false), 0));
        // The ending of the song does not wait.
        app.world_mut().resource_mut::<Dream>().0.memories = MEMORIES;
        assert_eq!(listen(&mut app, 1, 9), (song(0, true), 0));
        for place in 0..STRATA {
            assert_eq!(listen(&mut app, place * DEPTHS_PER_STRATUM + 1, 30), (song(place, true), 0));
        }
        app.world_mut().resource_mut::<Dream>().0.phase = Phase::Fighting;
        assert_eq!(listen(&mut app, 50, 5), (song(4, true), 1));
    }

    /// What app::pass_time does, without the clock of the wall.
    fn play(time: Res<Time>, mut dream: ResMut<Dream>) {
        dream.0.advance(time.delta_secs_f64(), &mut Vec::new());
    }

    /// The songs that play and do not leave, and the heartbeats.
    fn heard(app: &mut App) -> (Vec<Score>, usize) {
        let themes: Vec<_> = app
            .world_mut()
            .query::<&Theme>()
            .iter(app.world())
            .filter(|t| !t.leaves)
            .map(|t| t.score)
            .collect();
        (themes.iter().flatten().copied().collect(), themes.iter().filter(|s| s.is_none()).count())
    }

    #[test]
    fn a_resumed_game_is_heard_as_a_played_one() {
        let at = |holds: fn(&Game) -> bool| {
            let mut game = Game::new(5);
            while !holds(&game) {
                game.fast_forward(1.0);
            }
            game
        };
        let moments: [(&str, Game); 3] = [
            ("deep", at(|g| g.depth > 25)),
            (
                "a Nightmare",
                at(|g| g.phase == Phase::Fighting && Game::is_boss_depth(g.depth) && g.depth > 10),
            ),
            ("a memory back", at(|g| g.memories > 0)),
        ];
        for (what, game) in moments {
            let mut live = silent_app_with(game);
            live.add_systems(PreUpdate, play);
            for _ in 0..200 {
                live.update();
            }
            let mut resumed = silent_app_with(live.world().resource::<Dream>().0.clone());
            resumed.add_systems(PreUpdate, play);
            // The first frame of an app has no time in it, so the game would fall a frame behind.
            resumed.update();
            // A new place is heard once it has lasted, so give both the time.
            for _ in 0..20 * 20 {
                live.update();
                resumed.update();
            }
            let songs = heard(&mut live);
            assert!(!songs.0.is_empty(), "{what}: a song plays");
            assert_eq!(songs, heard(&mut resumed), "{what}");
        }
    }

    #[test]
    fn an_effect_rests_before_it_starts_again() {
        let mut rests = Rests::default();
        assert!(rests.allow(Effect::Hit, 1.0));
        assert!(!rests.allow(Effect::Hit, 1.05));
        assert!(rests.allow(Effect::Crit, 1.05), "another effect is free");
        assert!(rests.allow(Effect::Hit, 1.0 + f64::from(Effect::Hit.rest()) + 0.001));
    }

    #[test]
    fn without_a_device_effects_do_not_pile_up() {
        let mut app = silent_app();
        let events = [Event::Surge, Event::Victory, Event::PartyFell, Event::MemoryFound { index: 0 }];
        for _ in 0..200 {
            let all_kinds = [
                Event::Act { unit: Unit::Hero(0), deed: Deed::Blow, target: None },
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
