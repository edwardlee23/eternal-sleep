//! The pieces the interface is made of: colours, texts, buttons and bars.

use super::{Action, Bar};
use crate::{
    i18n::{Letters, Locale},
    settings::Settings,
};
use bevy::{
    input_focus::{InputFocus, InputFocusVisible},
    picking::hover::Hovered,
    prelude::*,
    ui::{InteractionDisabled, Pressed},
    ui_widgets::Button,
};

pub(super) const INK: Color = Color::srgba(0.035, 0.035, 0.085, 0.86);
pub(super) const RAISED: Color = Color::srgb(0.13, 0.13, 0.25);
pub(super) const HOVERED: Color = Color::srgb(0.20, 0.20, 0.36);
pub(super) const PRESSED: Color = Color::srgb(0.30, 0.27, 0.42);
pub(super) const LINE: Color = Color::srgb(0.36, 0.36, 0.56);
pub(super) const MOONLIGHT: Color = Color::srgb(0.93, 0.92, 0.86);
pub(super) const MUTED: Color = Color::srgb(0.66, 0.66, 0.80);
pub(super) const LAMP: Color = Color::srgb(1.00, 0.80, 0.42);
pub(super) const HEALTH: Color = Color::srgb(0.47, 0.80, 0.62);
pub(super) const GAUGE: Color = Color::srgb(0.55, 0.66, 0.95);

/// A text's size before the player's setting.
#[derive(Component)]
pub(super) struct TextSize(f32);

pub(super) fn text(size: f32, colour: Color) -> impl Bundle {
    (TextSize(size), TextFont { font_size: FontSize::Px(size), ..default() }, TextColor(colour))
}

pub(super) fn button(action: Action, width: Val, size: f32, label: impl Bundle) -> impl Bundle {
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

pub(super) fn bar(kind: Bar, height: f32, colour: Color) -> impl Bundle {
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

pub(super) fn panel() -> (BackgroundColor, BorderColor) {
    (BackgroundColor(INK), BorderColor::all(LINE))
}

pub(super) fn paint_buttons(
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

/// The fonts, in the order of [Letters::ALL].
#[derive(Resource)]
pub(super) struct Fonts([Handle<Font>; Letters::ALL.len()]);

impl FromWorld for Fonts {
    fn from_world(world: &mut World) -> Self {
        let mut fonts = world.resource_mut::<Assets<Font>>();
        Self(Letters::ALL.map(|letters| fonts.add(Font::from_bytes(letters.font().to_vec()))))
    }
}

impl Fonts {
    /// The font of these letters, and the others for what it lacks: every language is listed
    /// by its own name.
    fn of(&self, letters: Letters) -> FontSource {
        let first = letters as usize;
        let others = (0..self.0.len()).filter(|&other| other != first);
        FontSource::list(std::iter::once(first).chain(others).map(|font| &self.0[font]))
    }
}

/// Gives every text the font of the language, and scales it by the player's setting.
pub(super) fn set_text(
    settings: Res<Settings>,
    locale: Res<Locale>,
    fonts: Res<Fonts>,
    mut texts: Query<(Ref<TextSize>, &mut TextFont)>,
) {
    let scale = settings.text_percent() as f32 / 100.0;
    for (size, mut font) in &mut texts {
        if settings.is_changed() || size.is_added() {
            font.font_size = FontSize::Px(size.0 * scale);
        }
        if locale.is_changed() || size.is_added() {
            font.font = fonts.of(locale.language().letters());
        }
    }
}
