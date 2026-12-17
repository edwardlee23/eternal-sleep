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

    let buttons = reachable.on_screen();
    let at = focus.get().and_then(|e| buttons.iter().find(|b| b.0 == e)).copied();
    let first = buttons.iter().find(|(_, in_use)| *in_use).map(|b| b.0);

    const PRESSED: [GamepadButton; 6] = [
        GamepadButton::South,
        GamepadButton::East,
        GamepadButton::West,
        GamepadButton::North,
        GamepadButton::Start,
        GamepadButton::Select,
    ];
    // A direction that is held at the same time waits for the next frame.
    if !PRESSED.into_iter().any(pressed) {
        let now = pads.iter().find_map(way);
        if now == held.way {
            held.left -= time.delta_secs();
            if held.left > 0.0 {
                return;
            }
            held.left = STEP_SECS;
        } else {
            *held = Held { way: now, left: HELD_SECS };
        }
        let Some(way) = now else { return };
        let place = |e: Entity| {
            let (node, place) = places.get(e).ok()?;
            Some((e, Rect::from_center_size(place.translation, node.size())))
        };
        let to = match at.and_then(|(at, _)| place(at)) {
            Some((at, from)) => {
                let others = buttons.iter().filter(|&&(e, in_use)| in_use && e != at);
                nearest(from, way, others.filter_map(|&(e, _)| place(e)))
            }
            None => first,
        };
        if let Some(to) = to {
            focus_on(to, &mut focus, &mut visible, &mut commands);
        }
        return;
    }

    let action = if pressed(GamepadButton::South) {
        match at {
            // One that is out of use keeps the focus until it can be pressed again.
            Some((entity, in_use)) if visible.0 => {
                if in_use {
                    commands.trigger(Activate { entity });
                }
                return;
            }
            _ if reading => Action::TurnPage,
            _ => {
                if let Some(first) = at.map(|b| b.0).or(first) {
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
