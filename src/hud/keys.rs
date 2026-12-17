//! The keyboard: a key for each thing to do, and Tab to walk from button to button.

use super::{
    Action, HudRoot,
    labels::Choice,
    pages::{PageRoot, Pages},
    perform,
};
use crate::sim::HEROES;
use bevy::{
    ecs::system::SystemParam,
    input_focus::{FocusCause, InputFocus, InputFocusVisible},
    prelude::*,
    ui::InteractionDisabled,
    ui_widgets::{Button, ScrollArea, ScrollIntoView},
};

pub(super) fn press_keys(
    keys: Res<ButtonInput<KeyCode>>,
    pages: Res<Pages>,
    reachable: Reachable,
    mut focus: ResMut<InputFocus>,
    mut commands: Commands,
) {
    const BONDS: [KeyCode; HEROES] = [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3, KeyCode::Digit4];
    // Not one that is gone, such as that of somebody who no longer waits.
    let on_button = focus.get().is_some_and(|e| reachable.on_screen().iter().any(|&(b, _)| b == e));
    let reading = !pages.is_empty();
    let action = if keys.just_pressed(KeyCode::Space) && !on_button {
        // With the focus on a button, the press is that button's.
        if reading { Action::TurnPage } else { Action::Surge }
    } else if keys.just_pressed(KeyCode::Escape) && reading {
        Action::ClosePage
    } else if keys.just_pressed(KeyCode::Escape) && on_button {
        focus.clear();
        return;
    } else if keys.just_pressed(KeyCode::KeyL) {
        Action::Change(Choice::Language)
    } else if keys.just_pressed(KeyCode::F11) {
        Action::Change(Choice::Screen)
    } else if reading {
        return;
    } else if keys.just_pressed(KeyCode::KeyM) {
        Action::Memories
    } else if keys.just_pressed(KeyCode::KeyJ) {
        Action::Book
    } else if keys.just_pressed(KeyCode::KeyT) {
        Action::Meeting
    } else if keys.just_pressed(KeyCode::KeyB) {
        Action::Change(Choice::Bonds)
    } else if keys.just_pressed(KeyCode::KeyO) {
        Action::Settings
    } else if let Some(hero) = BONDS.iter().position(|&key| keys.just_pressed(key)) {
        Action::Bond(hero)
    } else {
        return;
    };
    commands.run_system_cached_with(perform, action);
}

/// The arrows, Page Up and Page Down move a page that is longer than the window.
pub(super) fn scroll_page(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut pages: Query<(&ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
) {
    let held = |key| f32::from(u8::from(keys.pressed(key)));
    let pressed = |key| f32::from(u8::from(keys.just_pressed(key)));
    let lines = (held(KeyCode::ArrowDown) - held(KeyCode::ArrowUp)) * time.delta_secs() * 600.0;
    let whole = pressed(KeyCode::PageDown) - pressed(KeyCode::PageUp);
    if lines != 0.0 || whole != 0.0 {
        scroll_by(&mut pages, lines, whole);
    }
}

/// Moves the page on screen by so much, and by so many windows of it.
pub(super) fn scroll_by(
    pages: &mut Query<(&ComputedNode, &mut ScrollPosition), With<ScrollArea>>,
    lines: f32,
    whole: f32,
) {
    for (node, mut at) in pages {
        let scale = node.inverse_scale_factor();
        let (seen, room) = (node.size().y * scale, (node.content_size().y - node.size().y) * scale);
        let to = (at.y + lines + whole * seen * 0.8).clamp(0.0, room.max(0.0));
        at.y = to;
    }
}

/// The buttons on screen, in the order in which they are read; while a page is open, only
/// its own.
#[derive(SystemParam)]
pub(super) struct Reachable<'w, 's> {
    page: Query<'w, 's, Entity, With<PageRoot>>,
    hud: Query<'w, 's, Entity, With<HudRoot>>,
    children: Query<'w, 's, &'static Children>,
    parents: Query<'w, 's, &'static ChildOf>,
    nodes: Query<'w, 's, &'static Node>,
    buttons: Query<'w, 's, Has<InteractionDisabled>, With<Button>>,
}

impl Reachable<'_, '_> {
    /// Each button with whether it can be pressed now.
    pub(super) fn on_screen(&self) -> Vec<(Entity, bool)> {
        let Some(root) = self.page.iter().chain(&self.hud).next() else { return Vec::new() };
        let left_out = |e| self.nodes.get(e).is_ok_and(|node| node.display == Display::None);
        self.children
            .iter_descendants_depth_first(root)
            .filter_map(|e| Some((e, !self.buttons.get(e).ok()?)))
            .filter(|&(e, _)| !left_out(e) && !self.parents.iter_ancestors(e).any(left_out))
            .collect()
    }
}

/// Tab goes to the next button in use, Shift+Tab to the one before.
pub(super) fn walk_buttons(
    keys: Res<ButtonInput<KeyCode>>,
    reachable: Reachable,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut commands: Commands,
) {
    // Alt+Tab leaves the game and is not meant for it.
    if !keys.just_pressed(KeyCode::Tab) || keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        return;
    }
    let mut buttons = reachable.on_screen();
    if keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]) {
        buttons.reverse();
    }
    // On from where it is, also when that button has gone out of use.
    let at = focus.get().and_then(|e| buttons.iter().position(|&(b, _)| b == e));
    buttons.rotate_left(at.map_or(0, |at| at + 1));
    if let Some(&(next, _)) = buttons.iter().find(|(_, in_use)| *in_use) {
        focus_on(next, &mut focus, &mut visible, &mut commands);
    }
}

/// Puts the focus on a button and shows it, also when that is further down a long page.
pub(super) fn focus_on(
    entity: Entity,
    focus: &mut InputFocus,
    visible: &mut InputFocusVisible,
    commands: &mut Commands,
) {
    focus.set(entity, FocusCause::Navigated);
    visible.0 = true;
    commands.trigger(ScrollIntoView { entity });
}
