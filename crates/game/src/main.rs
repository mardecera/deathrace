#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod arcade;
mod data;
mod render;
mod sound;

use arcade::Arcade;

fn main() {
    let smoke = std::env::args().any(|arg| arg == "--smoke");
    let game = Arcade::new(smoke);
    let fullscreen =
        game.profile.fullscreen || (smoke && std::env::args().any(|arg| arg == "--fullscreen"));
    engine2d::run(
        game,
        include_bytes!("../../../assets/art/atlas.png"),
        fullscreen,
        env!("CARGO_BIN_NAME"),
        Some(engine2d::WindowIcon {
            small: *include_bytes!(concat!(env!("OUT_DIR"), "/icon-16.rgba")),
            medium: *include_bytes!(concat!(env!("OUT_DIR"), "/icon-32.rgba")),
            big: *include_bytes!(concat!(env!("OUT_DIR"), "/icon-64.rgba")),
        }),
    );
}
