//! Where the parts of the interface go, by the shape of the window.

use bevy::{prelude::*, ui_widgets::Button};

/// Where things go, by the shape of the window.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// A computer: one row of cards with the Surge beside them.
    #[default]
    Wide,
    /// A phone on its side, or a small window: the Surge goes below the cards.
    Short,
    /// A phone held upright: the cards stand two by two.
    Upright,
}

/// The shape of the interface and its size, for the window as it is.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub shape: Shape,
    /// Width of the window divided by its height.
    pub aspect: f32,
    pub(super) scale: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self::of(1280.0, 720.0)
    }
}

impl Layout {
    pub(super) fn of(width: f32, height: f32) -> Self {
        let fit = |w: f32, h: f32| (width / w).min(height / h).max(0.1);
        let wide = fit(1280.0, 720.0);
        // Below this size text is too small to read, so there the cards get tighter.
        let (shape, scale) = if height > width {
            (Shape::Upright, fit(540.0, 900.0))
        } else if wide < 0.7 {
            (Shape::Short, fit(1000.0, 520.0))
        } else {
            (Shape::Wide, wide)
        };
        Self { shape, aspect: width / height.max(1.0), scale }
    }

    /// Fingers need larger buttons than a mouse.
    pub(super) fn button_height(self) -> f32 {
        if self.shape == Shape::Wide { 34.0 } else { 48.0 }
    }
}

/// The parts of the interface that move with its shape.
#[derive(Component, Clone, Copy)]
pub(super) enum Part {
    Top,
    Counters,
    Bottom,
    Card,
    Side,
    /// What is said about the foe. It stays clear of a Nightmare's health beside it, which
    /// is further down on an upright phone.
    Foe,
    /// Left out where there is little room: the button says the percentage as well.
    SurgeBar,
}

pub(super) fn fit_window(
    window: Single<&Window, Changed<Window>>,
    mut layout: ResMut<Layout>,
    mut scale: ResMut<UiScale>,
) {
    let fitted = Layout::of(window.width(), window.height());
    layout.set_if_neq(fitted);
    if scale.0 != fitted.scale {
        scale.0 = fitted.scale;
    }
}

/// Moves the parts to where the shape wants them, and makes buttons as high as it asks.
pub(super) fn arrange(
    layout: Res<Layout>,
    mut nodes: Query<(Option<Ref<Part>>, Option<Ref<Button>>, &mut Node), Or<(With<Part>, With<Button>)>>,
) {
    let wide = layout.shape == Shape::Wide;
    let wrap = if wide { FlexWrap::NoWrap } else { FlexWrap::Wrap };
    for (part, button, mut node) in &mut nodes {
        let new = part.as_ref().is_some_and(Ref::is_added) || button.as_ref().is_some_and(Ref::is_added);
        if !new && !layout.is_changed() {
            continue;
        }
        if button.is_some() {
            node.min_height = px(layout.button_height());
        }
        match part.as_deref() {
            Some(Part::Top) => {
                node.flex_direction =
                    if layout.shape == Shape::Upright { FlexDirection::Column } else { FlexDirection::Row };
            }
            Some(Part::Counters | Part::Bottom) => node.flex_wrap = wrap,
            Some(Part::Card) => {
                node.flex_basis = match layout.shape {
                    Shape::Wide => px(0),
                    Shape::Short => percent(20),
                    Shape::Upright => percent(45),
                };
            }
            Some(Part::Side) => {
                node.width = if wide { px(212) } else { percent(100) };
                node.flex_direction = if wide { FlexDirection::Column } else { FlexDirection::Row };
            }
            Some(Part::Foe) => {
                node.max_width = if layout.shape == Shape::Upright { percent(100) } else { px(265) };
            }
            Some(Part::SurgeBar) => node.display = if wide { Display::Flex } else { Display::None },
            None => {}
        }
    }
}
