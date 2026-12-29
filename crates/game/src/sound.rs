use crate::arcade::{Arcade, Screen};
use engine2d::Audio;

macro_rules! clip {
    ($name:literal) => {
        include_bytes!(concat!("../../../assets/audio/", $name, ".wav"))
    };
}

pub const SELECT: &[u8] = clip!("select");
pub const BRAKE: &[u8] = clip!("brake");
pub const CRASH: &[u8] = clip!("crash");
pub const FUEL: &[u8] = clip!("fuel");
pub const FINISH: &[u8] = clip!("finish");

pub fn mix(audio: &mut Audio, game: &Arcade, effect: Option<&'static [u8]>) {
    let active = game.screen == Screen::Race;
    let song: &[u8] = match game.screen {
        Screen::Home | Screen::Settings | Screen::Records => clip!("menu"),
        _ => clip!("race"),
    };
    let fx = game.profile.effects as f32 / 10.;
    let music = game.profile.music as f32 / 10.;
    audio.music(
        song,
        if game.screen == Screen::Pause {
            music * 0.24
        } else {
            music * 0.7
        },
    );
    audio.engine(
        clip!("engine"),
        if active { fx * 0.32 } else { 0. },
        0.55 + game.race.speed / 145.,
    );
    if let Some(wav) = effect {
        audio.play(wav, fx);
    }
}
