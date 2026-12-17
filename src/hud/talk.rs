//! What the four say to each other on the way down. The game does not know of it, so that
//! time away stays the same as time watched.

use super::{
    book::GoalLine,
    pages::Pages,
    widgets::{INK, LAMP, MOONLIGHT, text},
};
use crate::{
    app::{Dream, Happened, Replaced},
    i18n::Tr,
    settings::Settings,
    sim::{Event, Game, MERCY, Phase, REASON, VALOR, WHIMSY},
    stage::Portraits,
};
use bevy::prelude::*;

/// When something fits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum When {
    Anywhere,
    /// In this place of the dream.
    Place(u32),
    /// The party fell.
    Fell,
    /// A Nightmare that the party knows.
    Again,
    Awoke,
    /// This memory came back, just now or some time ago.
    Memory(u32),
}

/// One thing to say, in the texts as `talk-` and its place here.
pub(super) struct Line {
    pub who: usize,
    pub when: When,
    /// Who answers.
    pub answer: Option<usize>,
    /// Memories that have to be back, so that nobody gives one away.
    pub memories: u32,
}

const fn line(who: usize, when: When) -> Line {
    Line { who, when, answer: None, memories: 0 }
}

impl Line {
    const fn answer(self, who: usize) -> Self {
        Self { answer: Some(who), ..self }
    }

    const fn after(self, memories: u32) -> Self {
        Self { memories, ..self }
    }
}

pub(super) const LINES: [Line; 40] = [
    line(MERCY, When::Memory(0)).answer(REASON),
    line(WHIMSY, When::Memory(1)).answer(VALOR),
    line(VALOR, When::Memory(2)).answer(WHIMSY),
    line(REASON, When::Memory(3)).answer(MERCY),
    line(VALOR, When::Memory(4)).answer(MERCY),
    line(MERCY, When::Memory(5)).answer(VALOR),
    line(REASON, When::Memory(6)).answer(WHIMSY),
    line(WHIMSY, When::Memory(7)).answer(REASON),
    line(VALOR, When::Memory(8)).answer(MERCY),
    line(WHIMSY, When::Memory(9)).answer(VALOR),
    line(VALOR, When::Place(0)),
    line(WHIMSY, When::Place(0)).answer(REASON),
    line(MERCY, When::Place(0)).answer(WHIMSY),
    line(REASON, When::Place(1)).answer(WHIMSY),
    line(MERCY, When::Place(1)),
    line(WHIMSY, When::Place(1)).answer(VALOR),
    line(REASON, When::Place(2)),
    line(WHIMSY, When::Place(2)),
    line(VALOR, When::Place(2)).answer(REASON),
    line(MERCY, When::Place(3)),
    line(VALOR, When::Place(3)).answer(WHIMSY),
    line(REASON, When::Place(3)),
    line(MERCY, When::Place(4)),
    line(WHIMSY, When::Place(4)).answer(REASON),
    line(VALOR, When::Place(4)),
    line(VALOR, When::Fell),
    line(MERCY, When::Fell),
    line(REASON, When::Fell),
    line(WHIMSY, When::Fell).answer(VALOR),
    line(REASON, When::Awoke),
    line(WHIMSY, When::Awoke).answer(VALOR),
    line(MERCY, When::Awoke),
    line(VALOR, When::Again),
    line(REASON, When::Again),
    line(WHIMSY, When::Again),
    line(VALOR, When::Anywhere).answer(WHIMSY),
    line(REASON, When::Anywhere),
    line(MERCY, When::Anywhere),
    line(WHIMSY, When::Anywhere).answer(REASON),
    line(MERCY, When::Anywhere).answer(VALOR).after(9),
];

/// How long one thing stays on screen.
const SAID_SECS: f32 = 7.0;
/// How long it is quiet at least before a fall or a Nightmare is worth a word, before a new
/// place or an awakening is, and before a memory is.
const QUIET_SECS: [f32; 3] = [120.0, 30.0, 1.5];
/// The least and the spread of the silence before somebody just says something.
const SILENCE_SECS: (f32, f32) = (180.0, 120.0);
/// So many others are said before one comes again. Fewer than fit in any place, or the party
/// would run out of things to say there.
const REMEMBERED: usize = 6;

/// The place where they are read, and who is talking.
#[derive(Component)]
pub(super) struct Talk {
    /// What is said, and whether it is the answer.
    saying: Option<(usize, bool)>,
    left: f32,
    quiet: f32,
    /// How quiet it has to be until somebody speaks without a reason.
    patience: f32,
    moment: Option<When>,
    /// Awakenings, memories and place at the last frame.
    seen: Option<(u32, u32, u32)>,
    said: Vec<usize>,
    dice: u32,
}

impl Default for Talk {
    fn default() -> Self {
        Self {
            saying: None,
            left: 0.0,
            // The first one does not let the player wait as long.
            quiet: QUIET_SECS[0],
            patience: SILENCE_SECS.0,
            moment: None,
            seen: None,
            said: Vec::new(),
            dice: 1,
        }
    }
}

impl Talk {
    /// A number below this one. The dice of the game are not touched.
    fn roll(&mut self, below: usize) -> usize {
        self.dice = self.dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.dice >> 16) as usize % below.max(1)
    }

    /// Something that fits and was not said lately.
    pub(super) fn choose(&mut self, when: When, memories: u32) -> Option<usize> {
        let fits: Vec<usize> = (0..LINES.len())
            .filter(|&n| LINES[n].when == when && LINES[n].memories <= memories && !self.said.contains(&n))
            .collect();
        let chosen = *fits.get(self.roll(fits.len()))?;
        self.said.push(chosen);
        if self.said.len() > REMEMBERED {
            self.said.remove(0);
        }
        Some(chosen)
    }

    /// Notices what is worth a word.
    fn watch(&mut self, game: &Game, events: impl Iterator<Item = Event>) {
        for event in events {
            let known = game.depth < game.best_depth;
            match event {
                Event::PartyFell => self.moment = self.moment.or(Some(When::Fell)),
                Event::Encounter if Game::is_boss_depth(game.depth) && known => {
                    self.moment = self.moment.or(Some(When::Again));
                }
                _ => {}
            }
        }
        let now = (game.awakenings, game.memories, game.stratum());
        let Some(before) = self.seen.replace(now) else {
            // Each visit begins with something else.
            self.dice = self.dice.wrapping_add((game.victories as u32).wrapping_mul(2_654_435_761));
            return;
        };
        if now.1 == before.1 + 1 {
            self.moment = Some(When::Memory(before.1));
        } else if now.0 == before.0 + 1 {
            self.moment = Some(When::Awoke);
        } else if now.2 != before.2
            && game.depth == game.best_depth
            && !matches!(self.moment, Some(When::Memory(_)))
        {
            self.moment = Some(When::Place(now.2));
        }
    }

    /// What there is to say now, if it has been quiet for long enough.
    fn begin(&mut self, game: &Game) -> Option<usize> {
        if let Some(moment) = self.moment {
            let quiet = match moment {
                When::Fell | When::Again => QUIET_SECS[0],
                When::Memory(_) => QUIET_SECS[2],
                _ => QUIET_SECS[1],
            };
            if matches!(moment, When::Place(place) if place != game.stratum()) {
                self.moment = None;
            } else if self.quiet >= quiet {
                self.moment = None;
                return self.choose(moment, game.memories);
            }
            // These are over in a moment, and the others can wait.
            if matches!(moment, When::Fell | When::Again) {
                self.moment = None;
            }
        }
        if self.quiet < self.patience || !matches!(game.phase, Phase::Sinking(_)) {
            return None;
        }
        let about = match self.roll(6) {
            0..3 => When::Place(game.stratum()),
            // One that came back while the game was closed was not talked about yet.
            3 if game.memories > 0 => When::Memory(self.roll(game.memories as usize) as u32),
            _ => When::Anywhere,
        };
        self.choose(about, game.memories).or_else(|| self.choose(When::Anywhere, game.memories))
    }
}

#[derive(Component)]
pub(super) struct Face;

/// The name, and what is said.
#[derive(Component, PartialEq)]
pub(super) enum Words {
    Name,
    Said,
}

pub(super) fn talk_line() -> impl Bundle {
    (
        Talk::default(),
        Pickable::IGNORE,
        Node {
            display: Display::None,
            align_self: AlignSelf::Center,
            align_items: AlignItems::Center,
            column_gap: px(10),
            max_width: percent(96),
            margin: UiRect::bottom(px(8)),
            padding: UiRect::axes(px(12), px(6)),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(INK),
        children![
            (
                Face,
                ImageNode::default(),
                Node { width: px(34), height: px(34), flex_shrink: 0.0, ..default() }
            ),
            (
                Node { flex_direction: FlexDirection::Column, flex_shrink: 1.0, ..default() },
                children![
                    (Words::Name, Tr::new("foe-none"), text(13.0, LAMP)),
                    (Words::Said, Tr::new("foe-none"), text(16.0, MOONLIGHT)),
                ]
            ),
        ],
    )
}

/// What is read of a line or its answer: who says it, and the text.
pub(super) fn words(line: usize, answer: bool) -> (usize, Tr) {
    match LINES[line].answer {
        Some(who) if answer => (who, Tr::new(format!("talk-{line}-answer"))),
        _ => (LINES[line].who, Tr::new(format!("talk-{line}"))),
    }
}

pub(super) fn talk(
    time: Res<Time>,
    dream: Res<Dream>,
    settings: Res<Settings>,
    pages: Res<Pages>,
    portraits: Res<Portraits>,
    mut happened: MessageReader<Happened>,
    mut replaced: MessageReader<Replaced>,
    goals: Single<&GoalLine>,
    line: Single<(&mut Talk, &mut Node)>,
    mut face: Single<&mut ImageNode, With<Face>>,
    mut texts: Query<(&Words, &mut Tr)>,
) {
    let (mut talk, mut node) = line.into_inner();
    if replaced.read().count() > 0 {
        // Whatever was on their minds was in the dream that was here.
        *talk = Talk::default();
        happened.clear();
    }
    talk.watch(&dream.0, happened.read().map(|Happened(event)| *event));
    // What the game tells comes first, and nobody talks while the player reads.
    let free = pages.is_empty() && !goals.tells();
    if !free && matches!(talk.moment, Some(When::Fell | When::Again)) {
        // It will be long over.
        talk.moment = None;
    }
    if !settings.talks {
        (talk.saying, talk.moment) = (None, None);
    } else if free {
        let before = talk.saying;
        if let Some((line, answer)) = talk.saying {
            talk.left -= time.delta_secs();
            if talk.left <= 0.0 {
                let more = !answer && LINES[line].answer.is_some();
                talk.saying = more.then_some((line, true));
                talk.quiet = 0.0;
                talk.patience = SILENCE_SECS.0 + talk.roll(100) as f32 / 100.0 * SILENCE_SECS.1;
            }
        } else {
            talk.quiet += time.delta_secs();
            talk.saying = talk.begin(&dream.0).map(|line| (line, false));
        }
        if let Some((line, answer)) = talk.saying.filter(|_| talk.saying != before) {
            talk.left = SAID_SECS;
            let (who, said) = words(line, answer);
            face.image = portraits.0[who].clone();
            for (part, mut tr) in &mut texts {
                *tr = if *part == Words::Name { Tr::new(format!("hero-{who}")) } else { said.clone() };
            }
        }
    }
    let shown = if free && talk.saying.is_some() { Display::Flex } else { Display::None };
    if node.display != shown {
        node.display = shown;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{MEMORIES, STRATA};

    #[test]
    fn there_is_something_to_say_at_every_moment() {
        let moments = [When::Anywhere, When::Fell, When::Again, When::Awoke];
        let places = (0..STRATA).map(When::Place);
        for when in moments.into_iter().chain(places) {
            let fits = LINES.iter().filter(|l| l.when == when && l.memories == 0).count();
            assert!(fits >= 3, "{when:?}: {fits}");
        }
        for memory in 0..MEMORIES {
            assert!(LINES.iter().any(|l| l.when == When::Memory(memory)), "{memory}");
        }
        assert!(LINES.iter().all(|l| l.answer != Some(l.who)), "nobody answers themselves");
    }

    #[test]
    fn nothing_is_said_again_soon_or_given_away() {
        let mut talk = Talk::default();
        let mut last = Vec::new();
        for _ in 0..200 {
            for when in [When::Anywhere, When::Place(1), When::Fell, When::Awoke, When::Place(2)] {
                let Some(line) = talk.choose(when, 0) else { continue };
                assert!(LINES[line].when == when && LINES[line].memories == 0);
                assert!(!last.contains(&line), "{line} came again");
                last.push(line);
                if last.len() > REMEMBERED {
                    last.remove(0);
                }
            }
        }
    }

    #[test]
    fn what_happens_is_noticed_and_the_memory_comes_first() {
        let mut game = Game::new(4);
        let mut talk = Talk::default();
        talk.watch(&game, std::iter::empty());
        talk.watch(&game, [Event::PartyFell].into_iter());
        assert_eq!(talk.moment.take(), Some(When::Fell));

        game.depth = 10;
        talk.watch(&game, [Event::Encounter].into_iter());
        assert_eq!(talk.moment, None, "the first time there is nothing to remember");
        game.memories = 1;
        talk.watch(&game, std::iter::empty());
        (game.depth, game.best_depth) = (11, 11);
        talk.watch(&game, std::iter::empty());
        assert_eq!(talk.moment.take(), Some(When::Memory(0)), "the new place does not push it aside");
        game.depth = 10;
        talk.watch(&game, [Event::Encounter].into_iter());
        assert_eq!(talk.moment.take(), Some(When::Again));

        (game.depth, game.awakenings) = (1, 1);
        talk.watch(&game, std::iter::empty());
        assert_eq!(talk.moment.take(), Some(When::Awoke));

        // Far down, where no memories are left to find.
        (game.depth, game.best_depth, game.memories) = (110, 151, MEMORIES);
        talk.seen = None;
        talk.watch(&game, [Event::Encounter].into_iter());
        assert_eq!(talk.moment.take(), Some(When::Again));
        (game.depth, game.best_depth) = (161, 161);
        talk.watch(&game, std::iter::empty());
        assert_eq!(talk.moment.take(), Some(When::Place(1)), "the deepest place so far is new");
    }

    #[test]
    fn memories_that_are_back_are_talked_about_later_too() {
        let mut game = Game::new(4);
        (game.phase, game.memories) = (Phase::Sinking(1.0), 3);
        let mut talk = Talk::default();
        let about: Vec<When> = (0..200)
            .filter_map(|_| {
                talk.quiet = talk.patience;
                talk.begin(&game).map(|line| LINES[line].when)
            })
            .collect();
        for memory in 0..MEMORIES {
            assert_eq!(about.contains(&When::Memory(memory)), memory < 3, "{memory}");
        }
    }
}
