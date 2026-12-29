use race_core::Stage;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Coast,
    Canyon,
    Factory,
    Summit,
}

#[derive(Deserialize)]
pub struct Route {
    pub id: String,
    pub theme: Theme,
    pub crossings: Vec<[f32; 2]>,
    #[serde(flatten)]
    pub stage: Stage,
}

impl Route {
    pub fn crossing(&self, meters: f32) -> bool {
        self.crossings
            .iter()
            .any(|&[start, end]| (start..end).contains(&meters))
    }
}

pub struct Content {
    pub routes: Vec<Route>,
    catalog: [BTreeMap<String, String>; 2],
}

impl Content {
    pub fn load() -> Self {
        Self {
            routes: serde_json::from_str(include_str!("../../../assets/stages/routes.json"))
                .unwrap(),
            catalog: [
                include_str!("../../../assets/i18n/en.json"),
                include_str!("../../../assets/i18n/es.json"),
            ]
            .map(|json| serde_json::from_str(json).unwrap()),
        }
    }

    pub fn text(&self, spanish: bool, key: &str) -> &str {
        &self.catalog[spanish as usize][key]
    }
}

#[derive(Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Profile {
    pub spanish: bool,
    pub music: u8,
    pub effects: u8,
    pub fullscreen: bool,
    pub records: Vec<u32>,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            spanish: sys_locale::get_locale()
                .is_some_and(|tag| tag.to_ascii_lowercase().starts_with("es")),
            music: 5,
            effects: 7,
            fullscreen: false,
            records: Vec::new(),
        }
    }
}

pub fn profile_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|path| path.join("Deathrace/profile.json"))
}

impl Profile {
    pub fn record(&mut self, score: u32) {
        if score > 0 {
            self.records.push(score);
        }
        self.records.sort_unstable_by(|a, b| b.cmp(a));
        self.records.truncate(10);
    }

    pub fn read(path: &Path) -> io::Result<Self> {
        match fs::read(path) {
            Ok(bytes) => {
                let mut profile: Self = serde_json::from_slice(&bytes)?;
                profile.music = profile.music.min(10);
                profile.effects = profile.effects.min(10);
                profile.record(0);
                Ok(profile)
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(err) => Err(err),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        fs::create_dir_all(path.parent().unwrap())?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authored_routes_have_room_for_traffic_and_smooth_transitions() {
        for route in Content::load().routes {
            let stage = &route.stage;
            assert_eq!(stage.layout.first().unwrap().at, 0.);
            assert_eq!(stage.layout.last().unwrap().at, stage.length);
            for knots in stage.layout.windows(2) {
                let span = knots[1].at - knots[0].at;
                // Bound peak slope of the cubic easing function.
                assert!(span > 0. && (knots[1].shift - knots[0].shift).abs() * 1.5 / span < 0.85);
            }
            for point in &stage.layout {
                assert!(point.half >= 68. && point.half + point.shift.abs() <= 136.);
                assert_eq!(stage.geometry(point.at), (240. + point.shift, point.half));
            }
            for [start, end] in &route.crossings {
                assert!(*start > 0. && start < end && *end < stage.length);
            }
        }
    }

    #[test]
    fn translations_fit_the_font_and_cover_routes() {
        let data = Content::load();
        assert!(data.catalog[0].keys().eq(data.catalog[1].keys()));
        for catalog in &data.catalog {
            for route in &data.routes {
                assert!(catalog.contains_key(&route.id));
            }
            for text in catalog.values() {
                assert!(text.chars().all(|c| (32..=255).contains(&(c as u32))));
                assert!(text.chars().count() * 6 < 480);
            }
        }
    }

    #[test]
    fn scores_survive_restart() {
        let dir = std::env::temp_dir().join(format!("deathrace-test-{}", std::process::id()));
        let file = dir.join("profile.json");
        let mut profile = Profile::default();
        profile.save(&file).unwrap();
        for score in 1..=15 {
            profile.record(score);
        }
        profile.spanish = !profile.spanish;
        profile.save(&file).unwrap();
        assert_eq!(profile.records, (6..=15).rev().collect::<Vec<_>>());
        assert_eq!(Profile::read(&file).unwrap(), profile);
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
