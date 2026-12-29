use crate::road::PIXELS_PER_METER;
use crate::{Kind, Object, PLAYER_Y, Stage};

const LANE: f32 = 48.0;
// The fastest traffic sets the earliest spawn and the latest clearance.
const CLOSING: f32 = PIXELS_PER_METER * 0.55;
const CLEAR: f32 = PLAYER_Y + 17.0 + 24.0;
const CHANGE_START: f32 = 40.0;
const CHANGE_END: f32 = 105.0;

#[derive(Debug)]
pub(crate) struct Traffic {
    random: u64,
    // Player distance at which each group will be level with the player.
    next: f32,
    next_fuel: f32,
}

impl Traffic {
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            random: seed,
            next: 145.0,
            next_fuel: 320.0,
        }
    }

    // Sample only when a group is created, never based on elapsed time.
    fn roll(&mut self, range: u32) -> u32 {
        self.random = self
            .random
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.random >> 32) as u32 % range
    }

    fn vehicle(&mut self, trucks: bool) -> Kind {
        match self.roll(10) {
            0..=1 if trucks => Kind::Truck,
            2..=3 => Kind::Van,
            4..=5 => Kind::Sport,
            _ => Kind::Car,
        }
    }

    pub(crate) fn spawn(&mut self, stage: &Stage, distance: f32, objects: &mut Vec<Object>) {
        let ahead = self.next - distance;
        let y = PLAYER_Y - ahead * CLOSING;
        if y < -25.0 || self.next + (CLEAR - PLAYER_Y) / CLOSING > stage.length {
            return;
        }

        // Leave one lane clear at the encounter. Only its immediate neighbor
        // may start there, and it must vacate the lane well before contact.
        let gap = self.roll(3) as i8 - 1;
        let target = match gap {
            0 if self.roll(2) == 0 => -1,
            0 => 1,
            _ => 0,
        };
        // Vans and freight stay in lane. Sports cars cut across more often.
        let maneuver = self.roll(100);
        let lead = self.vehicle(stage.trucks);
        let chance = match lead {
            Kind::Sport => 80,
            Kind::Car => 45,
            _ => 0,
        };
        let origin = if maneuver < chance { gap } else { target };
        // Align encounters by distance rather than spawn row. Slower vehicles
        // enter later but leave the same escape lane at the planned encounter.
        let mut add = |kind: Kind, lane: i8, signal| {
            let y = PLAYER_Y - ahead * kind.closing_rate();
            objects.push(Object {
                x: stage.road_at(distance, y).0 + f32::from(lane) * LANE,
                y,
                kind,
                signal,
            });
        };
        add(lead, origin, target - origin);

        let density = stage.density(self.next);
        if self.roll(100) < (25.0 + 45.0 * (density - 1.0)) as u32 {
            let other = -gap - target;
            add(self.vehicle(stage.trucks), other, 0);
        }

        if self.next >= self.next_fuel {
            // The pickup is fixed to the road, not moving with the cars.
            add(Kind::Fuel, gap, 0);
            self.next_fuel += 400.0;
        }

        // At maximum density even two rows of trucks leave 83 free pixels
        // (100 m * 1.65 - 2 * 41), enough time to cross both lanes at top speed.
        self.next += 200.0 / density;
    }
}

impl Kind {
    fn closing_rate(self) -> f32 {
        match self {
            Self::Sport => CLOSING,
            Self::Car => 1.72,
            Self::Van => 1.80,
            Self::Truck => 1.88,
            Self::Fuel => PIXELS_PER_METER,
        }
    }
}

impl Object {
    /// Returns true only on the tick the player clears the entire group.
    pub(crate) fn advance(&mut self, stage: &Stage, distance: f32, meters: f32) -> bool {
        let old_y = self.y;
        let vehicle = self.kind != Kind::Fuel;
        self.y += meters * self.kind.closing_rate();
        self.x += stage.road_at(distance + meters, self.y).0 - stage.road_at(distance, old_y).0;

        if self.signal != 0 {
            let progress =
                |y: f32| ((y - CHANGE_START) / (CHANGE_END - CHANGE_START)).clamp(0.0, 1.0);
            self.x += f32::from(self.signal) * LANE * (progress(self.y) - progress(old_y));
            if self.y >= CHANGE_END {
                self.signal = 0;
            }
        }
        vehicle && old_y < CLEAR && self.y >= CLEAR
    }

    pub(crate) fn touches(&self, player_x: f32) -> bool {
        // Slightly inset hitboxes forgive transparent corners of the sprites.
        let (dx, dy) = match self.kind {
            Kind::Truck => (20.0, 38.0),
            Kind::Fuel => (18.0, 24.0),
            _ => (18.0, 31.0),
        };
        (self.x - player_x).abs() < dx && (self.y - PLAYER_Y).abs() < dy
    }
}
