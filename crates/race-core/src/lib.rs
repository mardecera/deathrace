//! Fixed-step arcade simulation. All screen coordinates refer to sprite centers.

mod road;
mod traffic;

use serde::Deserialize;
use traffic::Traffic;

const HZ: f32 = 60.0;
const PLAYER_Y: f32 = 215.0;
const MAX_SPEED: f32 = 198.0;
const STEERING: f32 = 180.0; // pixels per second
const SHOULDER_SPEED: f32 = 72.0;
const CRASH_FUEL: f32 = 0.06;
const PICKUP_FUEL: f32 = 0.12;

#[derive(Clone, Debug, Deserialize)]
pub struct Stage {
    /// Distance to the finish in meters.
    pub length: f32,
    /// Ordered control points. An empty layout is a straight test track.
    pub layout: Vec<Section>,
    /// Traffic density, from 1 to 2.
    pub traffic: f32,
    /// Seconds of driving on a full tank, including time spent stopped.
    pub fuel: f32,
    pub trucks: bool,
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Section {
    pub at: f32,
    pub shift: f32,
    pub half: f32,
    #[serde(default)]
    pub flow: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub gas: bool,
    pub brake: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Crash,
    Pass,
    Refuel,
    Finish,
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Car,
    Van,
    Sport,
    Truck,
    Fuel,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Object {
    pub x: f32,
    pub y: f32,
    pub kind: Kind,
    /// -1 for a left indicator, 1 for right and 0 for no lane change.
    pub signal: i8,
}

#[derive(Debug)]
pub struct Race {
    pub x: f32,
    /// Kilometers per hour.
    pub speed: f32,
    /// Remaining fraction of a full tank.
    pub fuel: f32,
    /// Meters from the start.
    pub distance: f32,
    pub score: u32,
    pub combo: u32,
    /// Remaining ticks of collision immunity.
    pub recovering: u32,
    pub objects: Vec<Object>,
    stage: Stage,
    traffic: Traffic,
}

impl Race {
    pub fn new(stage: Stage, seed: u64) -> Self {
        Self {
            x: 240.0,
            speed: 0.0,
            fuel: 1.0,
            distance: 0.0,
            score: 0,
            combo: 0,
            recovering: 0,
            objects: Vec::new(),
            stage,
            traffic: Traffic::new(seed),
        }
    }

    /// Advance exactly 1/60 second. Finish and Empty are emitted once and
    /// freeze the race. Crossing the finish on the last fuel tick counts.
    pub fn step(&mut self, input: Input) -> Vec<Event> {
        let mut events = Vec::new();
        if self.distance >= self.stage.length || self.fuel <= 0.0 {
            return events;
        }

        self.drive(input);
        let meters = (self.speed / (3.6 * HZ)).min(self.stage.length - self.distance);
        let tank_ticks = (self.stage.fuel * HZ).round().max(1.0);
        self.fuel = ((self.fuel * tank_ticks).round() - 1.0).max(0.0) / tank_ticks;

        self.traffic
            .spawn(&self.stage, self.distance, &mut self.objects);
        self.objects.retain_mut(|object| {
            let passed = object.advance(&self.stage, self.distance, meters);
            if object.touches(self.x) {
                if object.kind == Kind::Fuel {
                    self.fuel = (self.fuel + PICKUP_FUEL).min(1.0);
                    events.push(Event::Refuel);
                    return false;
                }
                if self.recovering == 0 {
                    self.speed *= 0.3;
                    self.fuel = (self.fuel - CRASH_FUEL).max(0.0);
                    self.combo = 0;
                    self.recovering = 90;
                    events.push(Event::Crash);
                }
                // Contact during recovery must never become a clean pass.
                return false;
            }
            if passed && self.recovering == 0 {
                self.combo += 1;
                self.score += 100 + 25 * (self.combo - 1);
                events.push(Event::Pass);
            }
            object.y < 294.0
        });

        self.distance += meters;
        if self.distance >= self.stage.length {
            events.push(Event::Finish);
        } else if self.fuel <= 0.0 {
            events.push(Event::Empty);
        }
        events
    }

    fn drive(&mut self, input: Input) {
        self.recovering = self.recovering.saturating_sub(1);
        let direction = i8::from(input.right) - i8::from(input.left);
        let steering = STEERING * (self.speed / 50.0).min(1.0);
        self.x = (self.x + f32::from(direction) * steering / HZ).clamp(114.0, 366.0);

        let (center, half) = self.road(PLAYER_Y);
        let shoulder = (self.x - center).abs() + 10.0 > half;
        self.speed = if input.brake {
            (self.speed - 115.0 / HZ).max(0.0)
        } else if shoulder && self.speed > SHOULDER_SPEED {
            (self.speed - 90.0 / HZ).max(SHOULDER_SPEED)
        } else if input.gas {
            let limit = if shoulder { SHOULDER_SPEED } else { MAX_SPEED };
            (self.speed + 44.0 / HZ).min(limit)
        } else {
            (self.speed - 18.0 / HZ).max(0.0)
        };
    }
}
