//! What a screen reader hears: a name for every control, the texts, and a little news. Bevy's
//! accessibility is young, so all of it is here; docs/superpowers/specs/ has the design.

use super::{
    Action,
    labels::{Label, label},
    numbers::FloatingNumber,
    pages::Pages,
};
use crate::{
    app::{Dream, Happened, Replaced},
    i18n::{Locale, Tr},
    settings::Settings,
    sim::{Event, Game, HEROES},
};
use accesskit::{Live, Node as Access, Role};
use bevy::{a11y::AccessibilityNode, prelude::*, ui::InteractionDisabled};

/// How long a new depth waits after the last one that was told, so that sinking fast is not a
/// stream of numbers.
pub(super) const DEPTH_SECS: f32 = 10.0;

/// Picks out of what happens the few things worth saying. Blows, heals and arts are not.
#[derive(Default)]
pub(super) struct Herald {
    /// The depth told last, and how long ago.
    depth: Option<u32>,
    since: f32,
    /// A Nightmare is being fought.
    nightmare: bool,
}

impl Herald {
    /// What to say of a moment of the game, given what happened in it and the game after it.
    pub(super) fn hear(
        &mut self,
        game: &Game,
        events: impl IntoIterator<Item = Event>,
        secs: f32,
    ) -> Vec<Tr> {
        let mut said = Vec::new();
        self.since += secs;
        match self.depth {
            Some(depth) if depth != game.depth && self.since >= DEPTH_SECS => {
                said.push(Tr::new("news-depth").count("depth", game.depth));
                (self.depth, self.since) = (Some(game.depth), 0.0);
            }
            Some(_) => {}
            None => (self.depth, self.since) = (Some(game.depth), 0.0),
        }
        for event in events {
            match event {
                Event::Encounter if Game::is_boss_depth(game.depth) => {
                    self.nightmare = true;
                    said.push(
                        Tr::new("news-nightmare").message("name", format!("nightmare-{}", game.stratum())),
                    );
                }
                Event::Victory if std::mem::take(&mut self.nightmare) => {
                    said.push(Tr::new("news-nightmare-beaten"))
                }
                Event::PartyFell => {
                    self.nightmare = false;
                    said.push(Tr::new("news-fell"));
                }
                Event::MemoryFound { index } => {
                    said.push(Tr::new("news-memory").message("title", format!("memory-{index}-title")));
                }
                Event::KeepsakeFound(_) => said.push(Tr::new("news-keepsake")),
                Event::Awoke { lucidity } => {
                    said.push(Tr::new("news-awoke").amount("amount", lucidity as f64))
                }
                _ => {}
            }
        }
        said
    }
}

/// How each of the four is, in words.
pub(super) fn state(game: &Game) -> Vec<Tr> {
    let mut said: Vec<Tr> =
        [Label::Stratum, Label::Depth, Label::Reverie].map(|of| label(game, &Settings::default(), of)).into();
    for hero in 0..HEROES {
        let share = game.heroes[hero].hp / game.max_hp(hero);
        let health = Tr::new("news-hero").message(
            "health",
            match share {
                s if s <= 0.0 => "health-fallen",
                s if s < 0.35 => "health-badly",
                s if s < 0.75 => "health-hurt",
                _ => "health-well",
            },
        );
        said.push(health.message("name", format!("hero-{hero}")));
    }
    said
}

/// The node that holds the news; a screen reader says what it is given.
#[derive(Component)]
pub(super) struct News;

pub(super) fn spawn_news(mut commands: Commands) {
    let mut news = Access::new(Role::Status);
    news.set_live(Live::Polite);
    commands.spawn((
        News,
        AccessibilityNode(news),
        Pickable::IGNORE,
        Node { position_type: PositionType::Absolute, width: px(1), height: px(1), ..default() },
    ));
}

/// Tells the news, and the state when the player asks for it with R.
pub(super) fn tell(
    time: Res<Time>,
    dream: Res<Dream>,
    settings: Res<Settings>,
    locale: Res<Locale>,
    keys: Res<ButtonInput<KeyCode>>,
    pages: Res<Pages>,
    mut happened: MessageReader<Happened>,
    mut replaced: MessageReader<Replaced>,
    mut herald: Local<Herald>,
    mut page: Local<Option<Tr>>,
    mut news: Single<&mut AccessibilityNode, With<News>>,
) {
    if replaced.read().count() > 0 {
        *herald = Herald::default();
        happened.clear();
    }
    let events: Vec<Event> = happened.read().map(|Happened(event)| *event).collect();
    let mut said = herald.hear(&dream.0, events, time.delta_secs());
    let front = pages.0.front().map(|page| page.title.clone());
    if *page != front {
        said.extend(front.clone());
        *page = front;
    }
    if !settings.news {
        said.clear();
    }
    if keys.just_pressed(KeyCode::KeyR) {
        said.extend(state(&dream.0));
    }
    if !said.is_empty() {
        let text: Vec<String> = said.iter().map(|tr| locale.text(tr)).collect();
        let text = text.join(" ");
        #[cfg(target_arch = "wasm32")]
        crate::browser::say("news", &text);
        news.set_label(text);
    }
}

/// Whether a node takes up room on screen; one that does not is hidden from a screen reader too.
fn shown(room: Option<&ComputedNode>, visible: Option<&InheritedVisibility>) -> bool {
    room.is_none_or(|room| !room.is_empty()) && visible.is_none_or(|visible| visible.get())
}

fn show(node: &mut AccessibilityNode, shown: bool) {
    if node.is_hidden() == shown {
        if shown {
            node.clear_hidden();
        } else {
            node.set_hidden();
        }
    }
}

/// Names each control after its text, and puts the other texts in the tree as labels.
pub(super) fn name_controls(
    mut commands: Commands,
    mut controls: Query<
        (
            Entity,
            &mut AccessibilityNode,
            Has<InteractionDisabled>,
            Option<&ComputedNode>,
            Option<&InheritedVisibility>,
        ),
        With<Action>,
    >,
    mut texts: Query<
        (
            Entity,
            Ref<Text>,
            &ChildOf,
            Option<&mut AccessibilityNode>,
            Option<&ComputedNode>,
            Option<&InheritedVisibility>,
        ),
        (With<Tr>, Without<Action>, Without<FloatingNumber>),
    >,
    children: Query<&Children>,
    words: Query<&Text>,
    is_control: Query<(), With<Action>>,
) {
    for (entity, mut node, disabled, room, visible) in &mut controls {
        let said: Vec<&str> = children
            .iter_descendants(entity)
            .filter_map(|child| words.get(child).ok())
            .map(|t| t.0.as_str())
            .collect();
        let name = said.join(" ");
        if node.label() != Some(name.as_str()) {
            node.set_label(name);
        }
        if node.is_disabled() != disabled {
            if disabled {
                node.set_disabled();
            } else {
                node.clear_disabled();
            }
        }
        show(&mut node, shown(room, visible));
    }
    for (entity, text, parent, node, room, visible) in &mut texts {
        // A control says its text itself.
        if is_control.contains(parent.parent()) {
            continue;
        }
        match node {
            Some(mut node) => {
                if text.is_changed() && node.value() != Some(text.0.as_str()) {
                    node.set_value(text.0.clone());
                }
                show(&mut node, shown(room, visible));
            }
            None => {
                let mut node = AccessibilityNode(Access::new(Role::Label));
                node.set_value(text.0.clone());
                show(&mut node, shown(room, visible));
                commands.entity(entity).insert(node);
            }
        }
    }
}

/// A browser has no tree for a screen reader to follow the focus in, so the page is told the
/// name of the control that has it.
#[cfg(target_arch = "wasm32")]
pub(super) fn tell_focus(
    focus: Res<bevy::input_focus::InputFocus>,
    controls: Query<&AccessibilityNode, With<Action>>,
    mut told: Local<Option<Entity>>,
) {
    let now = focus.get();
    if *told == now {
        return;
    }
    *told = now;
    if let Some(name) = now.and_then(|control| controls.get(control).ok()).and_then(|node| node.label()) {
        crate::browser::say("focused", name);
    }
}
