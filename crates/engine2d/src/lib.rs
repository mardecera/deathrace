//! Motor de píxeles enteros. La simulación avanza a 60 Hz, independientemente
//! de las veces que se dibuje la ventana.

mod audio;
mod frame;
mod gpu;
mod input;

pub use audio::Audio;
pub use frame::Frame;
pub use input::{Input, Key};
pub use miniquad::conf::Icon as WindowIcon;

use miniquad::{EventHandler, KeyCode, KeyMods, conf, window};
use std::time::{Duration, Instant};

const WIDTH: i32 = 480;
const HEIGHT: i32 = 270;

pub trait App {
    fn tick(&mut self, input: &Input, audio: &mut Audio) -> Command;
    fn draw(&self, frame: &mut Frame);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Continue,
    Quit,
    Fullscreen(bool),
}

/// Abre una ventana con un atlas PNG RGBA de 512 × 512 píxeles.
pub fn run(
    app: impl App + 'static,
    atlas_png: &'static [u8],
    fullscreen: bool,
    app_id: &'static str,
    icon: Option<WindowIcon>,
) {
    let config = conf::Conf {
        window_title: app_id.to_owned(),
        window_width: WIDTH * 2,
        window_height: HEIGHT * 2,
        high_dpi: true,
        fullscreen,
        icon,
        platform: conf::Platform {
            linux_wm_class: app_id,
            swap_interval: Some(1),
            ..Default::default()
        },
        ..Default::default()
    };
    miniquad::start(config, move || {
        Box::new(Runtime {
            app,
            renderer: gpu::Renderer::new(atlas_png),
            frame: Frame::default(),
            audio: Audio::open(),
            input: Input::default(),
            clock: Clock::default(),
            last_update: Instant::now(),
        })
    });
}

#[derive(Default)]
struct Clock {
    remainder: u64,
    ticks: u64,
}

impl Clock {
    fn advance(&mut self, elapsed: Duration) -> u64 {
        // Acumular antes de dividir evita redondear 1/60 s en cada paso.
        // Tras una suspensión no intentamos simular más de 15 pasos juntos.
        let nanos = elapsed.min(Duration::from_millis(250)).as_nanos() as u64;
        self.remainder += nanos * 60;
        let steps = self.remainder / 1_000_000_000;
        self.remainder %= 1_000_000_000;
        self.ticks += steps;
        steps
    }
}

struct Runtime<A> {
    app: A,
    renderer: gpu::Renderer,
    frame: Frame,
    audio: Audio,
    input: Input,
    clock: Clock,
    last_update: Instant,
}

impl<A: App> EventHandler for Runtime<A> {
    fn update(&mut self) {
        let now = Instant::now();
        let steps = self.clock.advance(now - self.last_update);
        self.last_update = now;
        for _ in 0..steps {
            let command = self.app.tick(&self.input, &mut self.audio);
            self.input.end_tick();
            match command {
                Command::Continue => {}
                Command::Quit => {
                    window::quit();
                    break;
                }
                Command::Fullscreen(enabled) => window::set_fullscreen(enabled),
            }
        }
    }

    fn draw(&mut self) {
        self.frame.begin(self.clock.ticks);
        self.app.draw(&mut self.frame);
        self.renderer.present(&self.frame);
    }

    fn key_down_event(&mut self, key: KeyCode, _: KeyMods, repeat: bool) {
        if !repeat {
            self.input.set(key, true);
        }
    }

    fn key_up_event(&mut self, key: KeyCode, _: KeyMods) {
        self.input.set(key, false);
    }

    fn window_minimized_event(&mut self) {
        self.input = Input::default();
    }

    fn window_restored_event(&mut self) {
        self.last_update = Instant::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_progress_at_60_and_144_hz() {
        for hz in [60, 144] {
            let mut clock = Clock::default();
            let mut previous = Duration::ZERO;
            let mut ticks = 0;
            for frame in 1..=hz * 120 {
                let now = Duration::from_secs(frame) / hz as u32;
                ticks += clock.advance(now - previous);
                previous = now;
                if frame % hz == 0 {
                    assert_eq!(ticks, frame / hz * 60);
                }
            }
        }
    }

    #[test]
    fn clock_retains_fractional_time_and_bounds_catch_up() {
        let mut clock = Clock::default();
        assert_eq!(clock.advance(Duration::from_millis(16)), 0);
        assert_eq!(clock.advance(Duration::from_millis(34)), 3);
        assert_eq!(clock.advance(Duration::from_secs(30)), 15);
        assert_eq!(clock.advance(Duration::ZERO), 0);
    }
}
