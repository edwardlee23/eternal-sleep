//! The gamepad: from button to button in a direction, and a button for each thing that is done
//! often.

use super::{
    Action,
    keys::{Reachable, focus_on, scroll_by},
    pages::Pages,
    perform,
};
use bevy::{
    input_focus::{InputFocus, InputFocusVisible},
    prelude::*,
    ui::UiGlobalTransform,
    ui_widgets::{Activate, ScrollArea},
    window::PrimaryWindow,
};

/// How far a stick has to lean to count as a direction.
const LEANS: f32 = 0.55;
/// Seconds until a direction that is held goes on, and between two steps after that.
const HELD_SECS: f32 = 0.40;
const STEP_SECS: f32 = 0.14;

/// The direction that is held, and the time until it counts again.
#[derive(Default)]
pub(super) struct Held {
    way: Option<Dir2>,
    left: f32,
}

/// Up, down, left or right: whichever the stick or the cross leans to most.
fn way(pad: &Gamepad) -> Option<Dir2> {
    let lean = if pad.dpad() == Vec2::ZERO { pad.left_stick() } else { pad.dpad() };
    let straight = if lean.x.abs() > lean.y.abs() { Vec2::new(lean.x, 0.0) } else { Vec2::new(0.0, lean.y) };
    if straight.length() < LEANS { None } else { Dir2::new(straight).ok() }
}

/// The nearest of these boxes in a direction. Up is up, though boxes count down the window.
/// What is level with where it starts comes before what is nearer but off to the side.
pub(super) fn nearest(from: Rect, way: Dir2, others: impl Iterator<Item = (Entity, Rect)>) -> Option<Entity> {
    let along = Vec2::new(way.x, -way.y);
    let aside = along.perp();
    let reach = |rect: Rect, axis: Vec2| (rect.half_size() * axis.abs()).element_sum();
    others
        .filter_map(|(entity, to)| {
            let between = to.center() - from.center();
            let ahead = between.dot(along);
            let beside = between.dot(aside).abs();
            // It has to begin further that way, not only to be larger.
            let edge = ahead - reach(to, along) + reach(from, along);
            if ahead <= 1.0 || edge <= 1.0 {
                return None;
            }
            let gap = (beside - reach(from, aside) - reach(to, aside)).max(0.0);
            Some((entity, ahead + 3.0 * gap + 0.2 * beside))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

pub(super) fn press_pad(
    pads: Query<&Gamepad>,
    window: Option<Single<&Window, With<PrimaryWindow>>>,
    time: Res<Time>,
    pages: Res<Pages>,
    reachable: Reachable,
    places: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut areas: Query<(&ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut held: Local<Held>,
    mut commands: Commands,
) {
    // A gamepad is heard behind other windows as well, where it plays another game.
    if window.is_some_and(|window| !window.focused) {
        *held = Held::default();
        return;
    }
    let pressed = |button| pads.iter().any(|pad| pad.just_pressed(button));
    let reading = !pages.is_empty();

    let leans: f32 = pads.iter().map(|pad| pad.right_stick().y).sum();
    if leans.abs() > 0.2 {
        scroll_by(&mut areas, -leans * time.delta_secs() * 900.0, 0.0);
    }

    let now = pads.iter().find_map(way);
    let counts = if now != held.way {
        held.left = HELD_SECS;
        true
    } else {
        held.left -= time.delta_secs();
        let again = held.left <= 0.0;
        if again {
            held.left = STEP_SECS;
        }
        again
    };
    held.way = now;

    let buttons = reachable.buttons();
    let at = focus.get().filter(|e| buttons.contains(e));
    let place = |e: Entity| {
        places.get(e).ok().map(|(node, place)| (e, Rect::from_center_size(place.translation, node.size())))
    };
    if let Some(way) = now.filter(|_| counts) {
        let to = match at.and_then(place) {
            Some((at, from)) => {
                nearest(from, way, buttons.iter().filter(|&&e| e != at).filter_map(|&e| place(e)))
            }
            None => buttons.first().copied(),
        };
        if let Some(to) = to {
            focus_on(to, &mut focus, &mut visible, &mut commands);
        }
        return;
    }

    let action = if pressed(GamepadButton::South) {
        match at {
            Some(entity) if visible.0 => {
                commands.trigger(Activate { entity });
                return;
            }
            _ if reading => Action::TurnPage,
            _ => {
                if let Some(first) = at.or(buttons.first().copied()) {
                    focus_on(first, &mut focus, &mut visible, &mut commands);
                }
                return;
            }
        }
    } else if pressed(GamepadButton::East) && reading {
        Action::ClosePage
    } else if pressed(GamepadButton::East) {
        focus.clear();
        return;
    } else if reading {
        return;
    } else if pressed(GamepadButton::West) {
        Action::Surge
    } else if pressed(GamepadButton::North) {
        Action::Book
    } else if pressed(GamepadButton::Start) {
        Action::Settings
    } else if pressed(GamepadButton::Select) {
        Action::Meeting
    } else {
        return;
    };
    commands.run_system_cached_with(perform, action);
}
