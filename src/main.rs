// A release build is a game, not a console program.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> bevy::app::AppExit {
    eternal_sleep::app::run()
}
