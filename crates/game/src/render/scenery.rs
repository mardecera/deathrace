use super::{Frame, GOLD, INK, WHITE};
use crate::data::{Route, Theme};
use race_core::Race;

pub(super) const MAP_LEFT: i32 = 64;
const MAP_W: i32 = 352;

pub(super) struct Palette {
    pub tile: i32,
    pub ground: u32,
    pub verge: u32,
    pub asphalt: u32,
    pub stripe: u32,
}

impl Palette {
    pub fn new(theme: Theme) -> Self {
        let (tile, ground, verge, asphalt, stripe) = match theme {
            Theme::Coast => (0, 0x59b854, 0xe5be79, 0x56556a, 0xfffadc),
            Theme::Canyon => (1, 0xd98248, 0xf8ad5f, 0x584953, 0xffe1a7),
            Theme::Factory => (2, 0x67647b, 0x91909d, 0x424559, 0xffce63),
            Theme::Summit => (3, 0x264960, 0x96c8d4, 0x212a45, 0x77e6fc),
        };
        Self {
            tile,
            ground,
            verge,
            asphalt,
            stripe,
        }
    }
}

pub(super) fn ground(f: &mut Frame, p: &Palette, scroll: i32) {
    f.rect(MAP_LEFT, 0, MAP_W, 270, p.ground);
    let u = 256 + p.tile * 64;
    for i in -1..=2 {
        let y = scroll % 128 + i * 128;
        f.sprite(MAP_LEFT, y, [u, 0, 64, 128]);
        f.sprite(MAP_LEFT + MAP_W - 64, y, [u, 384, 64, 128]);
    }
    if p.tile == 0 {
        f.sprite(
            MAP_LEFT - 5,
            (scroll * 4 / 5 + 208) % 552 - 48,
            [480, 332, 32, 48],
        );
    }
    // Fix the scatter pattern to the world, not to the current frame.
    for row in -1..=9 {
        let y = scroll % 32 + row * 32;
        let key = scroll / 32 - row;
        for side in [-1, 1] {
            let offset = 78 + (key * 37 + side * 23).rem_euclid(35);
            f.sprite(
                240 + side * offset - 16,
                y,
                [256 + p.tile * 32, 128, 32, 24],
            );
        }
    }
}

pub(super) fn crossing(f: &mut Frame, theme: Theme, y: i32, line: i32) {
    match theme {
        Theme::Coast | Theme::Canyon => {
            let (dark, bright) = if matches!(theme, Theme::Coast) {
                (0x1386ac, 0x58dfda)
            } else {
                (0x542b41, 0xa85a46)
            };
            f.rect(MAP_LEFT, y, MAP_W, 1, dark);
            if line % 5 == 0 {
                for k in 0..5 {
                    let x = MAP_LEFT + ((line * 73 + k * 113) % 335);
                    f.rect(x, y, 3 + line % 12, 1, bright);
                }
            }
        }
        Theme::Factory => f.rect(MAP_LEFT + 42, y, MAP_W - 42, 1, 0x50485b),
        Theme::Summit => {
            f.rect(MAP_LEFT, y, MAP_W, 1, 0x101b34);
            if line % 4 < 2 {
                f.rect(MAP_LEFT + line * 19 % 345, y, 4, 1, 0x426689);
            }
        }
    }
}

fn rail_crossing(f: &mut Frame, y: i32) {
    f.rect(MAP_LEFT, y - 11, MAP_W, 22, 0x342e41);
    for x in (MAP_LEFT..MAP_LEFT + MAP_W).step_by(9) {
        f.rect(x, y - 10, 5, 20, 0x935e49);
        f.rect(x, y - 10, 1, 20, 0xd79869);
    }
    for dy in [-7, 6] {
        f.rect(MAP_LEFT, y + dy, MAP_W, 3, INK);
        f.rect(MAP_LEFT, y + dy, MAP_W, 1, 0xe1dbe0);
    }
}

pub(super) fn roadside(f: &mut Frame, route: &Route, r: &Race, p: &Palette, scroll: i32) {
    if matches!(route.theme, Theme::Factory) {
        for [start, end] in &route.crossings {
            let y = 215 + scroll - ((start + end) * 1.5) as i32;
            if (-12..282).contains(&y) {
                rail_crossing(f, y);
            }
        }
        let engine = (scroll * 4 / 3 + 160) % 1100 - 48;
        for car in 0..5 {
            let u = if car == 0 { 192 } else { 224 };
            f.sprite(MAP_LEFT + 4, engine - car * 48, [u, 0, 32, 48]);
        }
    }
    for i in -1..=5 {
        for side in [-1, 1] {
            let y = scroll % 64 + i * 64 + side * 12;
            let n = scroll / 64 - i;
            let at = r.distance + (215 - y) as f32 / 3.;
            if route.crossing(at) {
                continue;
            }
            let (cx, w) = r.road(y as f32);
            let x = cx.round() as i32 + side * (w.round() as i32 + 29);
            // Keep signs and trees off the water, railway and cliff faces.
            let bounds = match route.theme {
                Theme::Coast => 105..=398,
                Theme::Canyon => 108..=363,
                Theme::Factory => 122..=357,
                Theme::Summit => 86..=394,
            };
            if !bounds.contains(&x) {
                continue;
            }
            let (ahead, narrow) = route.stage.geometry(at + 55.);
            let turn = ahead - cx;
            let index = if turn * (side as f32) < -15. && n % 2 == 0 {
                if turn > 0. { 4 } else { 7 }
            } else if route.crossing(at + 21.) || w - narrow > 7. {
                6
            } else if matches!(route.theme, Theme::Summit | Theme::Factory) && (n + side) % 3 == 0 {
                5
            } else if (n + side).rem_euclid(5) == 1 {
                continue;
            } else {
                p.tile
            };
            f.sprite(x - 16, y - 20, [index * 32, 48, 32, 40]);
        }
    }
    // Distance boards count down to the finish.
    let remaining = route.stage.length - r.distance;
    let marker = (remaining / 250.).floor() * 250.;
    let y = 215 - ((remaining - marker) * 3.) as i32;
    if marker > 0. && y >= -14 {
        let (cx, w) = r.road(y as f32);
        let x = (cx + w) as i32 + 10;
        f.rect(x, y, 32, 15, INK);
        f.rect(x + 1, y + 1, 30, 13, 0x156762);
        f.rect(x + 2, y + 1, 28, 1, GOLD);
        f.text(x + 4, y + 3, &format!("{marker:>4.0}"), WHITE, 1);
    }
}
