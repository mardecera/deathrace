#[cfg(any(target_os = "linux", test))]
mod install;
#[cfg(any(target_os = "linux", test))]
mod strings;
#[cfg(target_os = "linux")]
mod ui;

#[cfg(target_os = "linux")]
fn main() -> eframe::Result {
    #[cfg(embedded_game)]
    let payload = Some(install::Payload {
        game: include_bytes!(env!("DEATHRACE_BIN")),
        icon: include_bytes!("../../../assets/art/icon.png"),
    });
    #[cfg(not(embedded_game))]
    let payload = None;

    ui::run(payload)
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Solo para Linux / Linux only.");
}
