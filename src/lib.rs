pub mod app;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(not(target_arch = "wasm32"))]
mod disk;
pub mod hud;
pub mod i18n;
mod matter;
mod moves;
pub mod save;
mod scenery;
pub mod settings;
pub mod sim;
pub mod sound;
pub mod sprites;
pub mod stage;
