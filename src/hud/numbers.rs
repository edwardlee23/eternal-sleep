//! The numbers that rise from a figure when it is hurt or healed.

use super::widgets::{HEALTH, LAMP, MOONLIGHT, text};
use crate::{
    app::Happened,
    i18n::{Locale, short_number},
    sim::{Event, Unit},
    stage::Actor,
};
use bevy::prelude::*;

#[derive(Component)]
pub(super) struct FloatingNumber {
    above: Unit,
    place: usize,
    from: Vec3,
    age: f32,
}

/// Seconds a number floats, and how far it rises in that time. Distances are those of
/// the interface, like the text, however small the figures are.
pub(super) const NUMBER_SECS: f32 = 0.95;
pub(super) const NUMBER_RISE: f32 = 92.0;
/// Seconds until a number has risen far enough for another to start below it.
pub(super) const NUMBER_CLEARS: f32 = 0.32;
/// Places side by side above a figure, the favourite first.
pub(super) const NUMBER_PLACES: [f32; 3] = [0.0, -60.0, 60.0];

/// The first place whose last number is out of the way, or else the one that
/// will be soonest. Takes the place and age of the numbers above one figure.
pub(super) fn free_place(floating: impl Iterator<Item = (usize, f32)>) -> usize {
    let mut youngest = [f32::INFINITY; NUMBER_PLACES.len()];
    for (place, age) in floating {
        youngest[place] = youngest[place].min(age);
    }
    youngest.iter().position(|&age| age >= NUMBER_CLEARS).unwrap_or_else(|| {
        (0..youngest.len()).max_by(|&a, &b| youngest[a].total_cmp(&youngest[b])).unwrap_or(0)
    })
}

/// Where a number begins: beside the middle of its figure, and whole inside the window. By an
/// edge the place on that side moves to the far end of the other.
pub(super) fn number_left(middle: f32, place: usize, width: f32, window: f32) -> f32 {
    let aside = NUMBER_PLACES[place];
    let outside = |aside: f32| {
        let left = middle + aside - 14.0;
        left < 0.0 || left + width > window
    };
    let aside = if aside != 0.0 && outside(aside) { -2.0 * aside } else { aside };
    (middle + aside - 14.0).min(window - width - 4.0).max(4.0)
}

pub(super) fn spawn_numbers(
    mut commands: Commands,
    locale: Res<Locale>,
    mut happened: MessageReader<Happened>,
    actors: Query<&Actor>,
    numbers: Query<&FloatingNumber>,
) {
    let mut floating: Vec<(Unit, usize, f32)> = numbers.iter().map(|n| (n.above, n.place, n.age)).collect();
    for Happened(event) in happened.read() {
        let (unit, amount, size, colour) = match *event {
            Event::Hurt { unit: unit @ Unit::Hero(_), amount, .. } => {
                (unit, amount, 22.0, Color::srgb(1.0, 0.55, 0.52))
            }
            Event::Hurt { unit, amount, crit: true } => (unit, amount, 32.0, LAMP),
            Event::Hurt { unit, amount, .. } => (unit, amount, 24.0, MOONLIGHT),
            Event::Healed { unit, amount } => (unit, amount, 22.0, HEALTH),
            _ => continue,
        };
        let Some(actor) = actors.iter().find(|a| a.unit == unit) else { continue };
        let place = free_place(floating.iter().filter(|f| f.0 == unit).map(|f| (f.1, f.2)));
        floating.push((unit, place, 0.0));
        commands.spawn((
            FloatingNumber { above: unit, place, from: actor.crown(), age: 0.0 },
            Text::new(short_number(amount.ceil(), locale.language())),
            text(size, colour),
            TextShadow::default(),
            Node { position_type: PositionType::Absolute, ..default() },
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
}

pub(super) fn float_numbers(
    mut commands: Commands,
    time: Res<Time>,
    scale: Res<UiScale>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut numbers: Query<(
        Entity,
        &mut FloatingNumber,
        &ComputedNode,
        &mut Node,
        &mut TextColor,
        &mut Visibility,
    )>,
) {
    let (camera, view) = *camera;
    let window = camera.logical_viewport_size().map_or(f32::INFINITY, |size| size.x / scale.0);
    for (entity, mut number, drawn, mut node, mut colour, mut visibility) in &mut numbers {
        number.age += time.delta_secs();
        if number.age >= NUMBER_SECS {
            commands.entity(entity).despawn();
            continue;
        }
        // At a steady pace, so that numbers in one place keep their distance.
        let rise = number.age / NUMBER_SECS * NUMBER_RISE;
        let Ok(at) = camera.world_to_viewport(view, number.from) else { continue };
        let width = drawn.size().x * drawn.inverse_scale_factor();
        node.left = px(number_left(at.x / scale.0, number.place, width, window));
        node.top = px(at.y / scale.0 - rise - 30.0);
        colour.0.set_alpha(((NUMBER_SECS - number.age) / 0.35).min(1.0));
        *visibility = Visibility::Inherited;
    }
}
