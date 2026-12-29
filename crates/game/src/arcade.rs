use crate::{
    data::{Content, Profile, profile_path},
    render, sound,
};
use engine2d::{App, Audio, Command, Frame, Input, Key};
use race_core::{Event, Race};
use std::{cell::Cell, time::Instant};

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum Screen {
    Home,
    Records,
    Settings,
    Countdown,
    Race,
    Pause,
    Finish,
    Empty,
    Win,
}

impl Screen {
    pub fn items(self) -> &'static [&'static str] {
        match self {
            Self::Home => &["start", "records", "settings", "quit"],
            Self::Records => &["back"],
            Self::Settings => &["language", "music", "effects", "screen", "back"],
            Self::Pause => &["resume", "retry", "home"],
            Self::Finish => &["next", "home"],
            Self::Win | Self::Empty => &["retry", "home"],
            _ => &[],
        }
    }
}

pub struct Arcade {
    pub content: Content,
    pub profile: Profile,
    pub race: Race,
    pub stage: usize,
    pub previous: u32,
    pub screen: Screen,
    pub cursor: usize,
    pub ticks: u64,
    pub elapsed: u32,
    pub message: Option<(&'static str, u32)>,
    pub error: Option<&'static str>,
    pub braking: bool,
    pub steering: i8,
    effect: Option<&'static [u8]>,
    seed: u64,
    transient: bool,
    benchmark: Option<(Instant, Cell<u32>)>,
}

impl Arcade {
    pub fn new(transient: bool) -> Self {
        let content = Content::load();
        let race = Race::new(content.routes[0].stage.clone(), 0);
        let mut game = Self {
            content,
            race,
            profile: Profile::default(),
            stage: 0,
            previous: 0,
            screen: Screen::Home,
            cursor: 0,
            ticks: 0,
            elapsed: 0,
            message: None,
            error: None,
            braking: false,
            steering: 0,
            effect: None,
            seed: 0,
            transient,
            benchmark: None,
        };
        if !transient {
            match profile_path().and_then(|p| Profile::read(&p).ok()) {
                Some(profile) => game.profile = profile,
                None => game.error = Some("load_error"),
            }
        }
        game
    }

    pub fn text(&self, key: &str) -> &str {
        self.content.text(self.profile.spanish, key)
    }
    pub fn score(&self) -> u32 {
        self.previous + self.race.score
    }

    fn save(&mut self) {
        // Never replace a profile we couldn't read.
        if self.transient || self.error == Some("load_error") {
            return;
        }
        self.error = if profile_path().is_some_and(|path| self.profile.save(&path).is_ok()) {
            None
        } else {
            Some("save_error")
        };
    }

    fn show(&mut self, screen: Screen) {
        self.screen = screen;
        self.elapsed = 0;
        self.cursor = 0;
    }

    fn start(&mut self, stage: usize) {
        self.previous = if stage == 0 {
            self.seed = self.ticks;
            0
        } else {
            self.score()
        };
        self.stage = stage;
        self.race = Race::new(
            self.content.routes[stage].stage.clone(),
            self.seed.wrapping_add(stage as u64),
        );
        self.message = None;
        self.braking = false;
        self.steering = 0;
        self.show(Screen::Countdown);
    }

    fn drive(&mut self, input: race_core::Input) {
        if input.brake && !self.braking && self.race.speed > 40. {
            self.effect = Some(sound::BRAKE);
        }
        self.braking = input.brake;
        self.steering = i8::from(input.right) - i8::from(input.left);
        self.message = self
            .message
            .and_then(|(msg, n)| (n > 1).then_some((msg, n - 1)));
        for event in self.race.step(input) {
            match event {
                Event::Pass => self.message = Some(("pass", 28)),
                Event::Crash => {
                    self.effect = Some(sound::CRASH);
                    self.message = Some(("crash", 50));
                }
                Event::Refuel => {
                    self.effect = Some(sound::FUEL);
                    self.message = Some(("refuel", 42));
                }
                Event::Finish | Event::Empty => {
                    let screen = if event == Event::Empty {
                        Screen::Empty
                    } else if self.stage + 1 == self.content.routes.len() {
                        Screen::Win
                    } else {
                        Screen::Finish
                    };
                    if event == Event::Finish {
                        self.effect = Some(sound::FINISH);
                    }
                    if screen != Screen::Finish {
                        self.profile.record(self.score());
                        self.save();
                    }
                    self.show(screen);
                }
            }
        }
    }

    fn select(&mut self, item: &str, delta: i8) -> Command {
        self.effect = Some(sound::SELECT);
        match item {
            "start" | "retry" => self.start(0),
            "records" => self.show(Screen::Records),
            "settings" => self.show(Screen::Settings),
            "home" | "back" => self.show(Screen::Home),
            "resume" => self.show(Screen::Race),
            "next" => self.start(self.stage + 1),
            "quit" => return Command::Quit,
            "screen" => {
                self.profile.fullscreen = !self.profile.fullscreen;
                self.save();
                return Command::Fullscreen(self.profile.fullscreen);
            }
            "language" | "music" | "effects" => {
                let adjust = |n: u8| n.saturating_add_signed(delta).min(10);
                match item {
                    "music" => self.profile.music = adjust(self.profile.music),
                    "effects" => self.profile.effects = adjust(self.profile.effects),
                    _ => self.profile.spanish = !self.profile.spanish,
                }
                self.save();
            }
            _ => unreachable!(),
        }
        Command::Continue
    }

    fn update(&mut self, input: &Input) -> Command {
        use Key::*;
        self.ticks += 1;
        self.elapsed += 1;
        if input.pressed(F11) {
            return self.select("screen", 1);
        }
        if input.pressed(Escape) {
            match self.screen {
                Screen::Race => self.show(Screen::Pause),
                Screen::Pause => self.show(Screen::Race),
                Screen::Home => self.cursor = 3,
                _ => self.show(Screen::Home),
            }
            return Command::Continue;
        }
        match self.screen {
            Screen::Countdown => {
                if self.elapsed.is_multiple_of(60) {
                    self.effect = Some(sound::SELECT);
                }
                if self.elapsed >= 180 {
                    self.show(Screen::Race);
                    self.message = Some(("go", 42));
                }
            }
            Screen::Race => self.drive(race_core::Input {
                left: input.down(Left) || input.down(A),
                right: input.down(Right) || input.down(D),
                gas: input.down(Up) || input.down(W),
                brake: input.down(Down) || input.down(S),
            }),
            screen => {
                let items = screen.items();
                let left = input.pressed(Left) || input.pressed(A);
                let right = input.pressed(Right) || input.pressed(D);
                let up = input.pressed(Up) || input.pressed(W) || (screen == Screen::Home && left);
                let down =
                    input.pressed(Down) || input.pressed(S) || (screen == Screen::Home && right);
                if up || down {
                    self.cursor =
                        (self.cursor + if up { items.len() - 1 } else { 1 }) % items.len();
                    self.effect = Some(sound::SELECT);
                }
                let adjust = screen == Screen::Settings && self.cursor < 4 && (left || right);
                if adjust || input.pressed(Enter) || input.pressed(Space) {
                    return self.select(items[self.cursor], if left { -1 } else { 1 });
                }
            }
        }
        Command::Continue
    }
}

impl App for Arcade {
    fn tick(&mut self, input: &Input, audio: &mut Audio) -> Command {
        self.effect = None;
        let cmd = if self.transient {
            // Exercise real menus, accents, sound and moving scenery without writing a profile.
            self.ticks += 1;
            if self.ticks == 1 {
                self.profile.spanish = true;
                self.benchmark = Some((Instant::now(), Cell::new(0)));
            }
            if self.ticks == 60 {
                let stage = std::env::args()
                    .find_map(|a| a.strip_prefix("--stage=")?.parse::<usize>().ok())
                    .unwrap_or(2)
                    .clamp(1, self.content.routes.len());
                self.start(stage - 1);
            }
            if self.ticks == 120 {
                self.show(Screen::Race);
                if std::env::args().any(|a| a == "--crossing") {
                    let route = &self.content.routes[self.stage];
                    if let Some([start, end]) = route.crossings.first() {
                        // Advance normally so traffic, pickups and score match the preview.
                        let target = (start + end) * 0.5 - 180.;
                        while self.race.distance < target && self.race.fuel > 0. {
                            self.race.step(race_core::Input {
                                gas: true,
                                ..Default::default()
                            });
                        }
                    }
                }
            }
            if self.screen == Screen::Race {
                self.drive(race_core::Input {
                    gas: true,
                    ..Default::default()
                });
            }
            if self.ticks >= 360 || input.pressed(Key::Escape) {
                if let Some((start, frames)) = &self.benchmark {
                    println!(
                        "Smoke: {} frames, {:.1} FPS",
                        frames.get(),
                        frames.get() as f64 / start.elapsed().as_secs_f64()
                    );
                }
                Command::Quit
            } else {
                Command::Continue
            }
        } else {
            self.update(input)
        };
        sound::mix(audio, self, self.effect);
        cmd
    }
    fn draw(&self, frame: &mut Frame) {
        if let Some((_, count)) = &self.benchmark {
            count.set(count.get() + 1);
        }
        render::draw(self, frame);
    }
}

#[cfg(test)]
mod tests;
