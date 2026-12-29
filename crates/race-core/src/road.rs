use crate::{PLAYER_Y, Race, Section, Stage};

pub(crate) const PIXELS_PER_METER: f32 = 3.0;

impl Race {
    /// Screen x and half-width in pixels at the given screen y.
    pub fn road(&self, y: f32) -> (f32, f32) {
        self.stage.road_at(self.distance, y)
    }
}

impl Stage {
    pub(crate) fn road_at(&self, distance: f32, y: f32) -> (f32, f32) {
        self.geometry(distance + (PLAYER_Y - y) / PIXELS_PER_METER)
    }

    fn segment(&self, meters: f32) -> Option<(&Section, &Section)> {
        let i = self.layout.partition_point(|k| k.at <= meters);
        let start = self.layout.get(i.saturating_sub(1))?;
        Some((start, self.layout.get(i).unwrap_or(start)))
    }

    /// World-space geometry shared by traffic, steering and the route map.
    pub fn geometry(&self, meters: f32) -> (f32, f32) {
        let Some((a, b)) = self.segment(meters) else {
            return (240., 90.);
        };
        let t = ((meters - a.at) / (b.at - a.at).max(1.)).clamp(0., 1.);
        let ease = t * t * (3. - 2. * t);
        let shift = a.shift + (b.shift - a.shift) * ease;
        let half = a.half + (b.half - a.half) * ease;
        (240. + shift, half)
    }

    pub(crate) fn density(&self, meters: f32) -> f32 {
        let change = self.segment(meters).map_or(0., |(a, _)| a.flow);
        (self.traffic + change).clamp(1., 2.)
    }
}
