use super::{Arcade, Frame, GOLD, INK, RED, WHITE, center, scenery};
use crate::data::Theme;
use race_core::Kind;

pub fn draw(g: &Arcade, f: &mut Frame) {
    let route = &g.content.routes[g.stage];
    let r = &g.race;
    let palette = scenery::Palette::new(route.theme);
    let asphalt = palette.asphalt;
    let paint = palette.stripe;
    let scroll = (r.distance * 3.) as i32;
    f.camera(20, 0);
    scenery::ground(f, &palette, scroll);
    for y in 0..270 {
        let line = (scroll - y).rem_euclid(480);
        let (cx, half) = r.road(y as f32);
        let (cx, half) = (cx.round() as i32, half.round() as i32);
        let left = cx - half;
        let span = route.crossing(r.distance + (215 - y) as f32 / 3.);
        if span {
            scenery::crossing(f, route.theme, y, line);
        }
        let hazard = span || half < 76;
        let curb = match (hazard, line % 24 < 12) {
            (true, true) => GOLD,
            (true, false) => INK,
            (false, true) => WHITE,
            (false, false) => RED,
        };
        let fringe = if span { 11 } else { 12 + line / 9 % 3 };
        f.rect(
            left - fringe,
            y,
            2 * (half + fringe),
            1,
            if span { 0x9eacbe } else { palette.verge },
        );
        f.rect(left - 7, y, 2 * half + 14, 1, INK);
        f.rect(left - 5, y, 2 * half + 10, 1, curb);
        f.rect(left, y, 2 * half, 1, asphalt);
        let grain = (line * 47) % (2 * half - 9);
        f.rect(left + 4 + grain, y, 2, 1, asphalt + 0x0a090b);
        for side in [-1, 1] {
            f.rect(cx + side * (half - 4) - 1, y, 2, 1, paint);
            if line % 48 < 23 {
                f.rect(cx + side * 24 - 1, y, 3, 1, paint);
            }
            if line % 40 < 5 {
                let x = cx + side * (half + 10);
                f.rect(x - 2, y, 5, 1, INK);
                if line % 40 < 3 {
                    f.rect(x - 1, y, 3, 1, WHITE);
                }
            }
        }
    }
    let finish = 215 - ((route.stage.length - r.distance) * 3.) as i32;
    for flag_y in [242 + scroll, finish] {
        if !(-12..=270).contains(&flag_y) {
            continue;
        }
        let (cx, half) = r.road(flag_y as f32);
        for i in 0..(half as i32 / 3) {
            for row in 0..2 {
                f.rect(
                    (cx - half) as i32 + 6 * i,
                    flag_y + row * 6,
                    6,
                    6,
                    if (i + row) % 2 == 0 { INK } else { WHITE },
                );
            }
        }
    }
    let start = scroll + 174;
    if start < 270 {
        let (cx, _) = r.road(start as f32);
        let x = cx as i32;
        f.rect(x - 47, start - 3, 94, 22, WHITE);
        f.rect(x - 45, start - 1, 90, 18, asphalt);
        center(f, x, start, g.text("grid"), WHITE, 2);
    }
    for i in -1..=1 {
        let y = scroll % 224 + i * 224;
        let (cx, _) = r.road(y as f32);
        if (r.road(y as f32 + 32.).0 - cx).abs() > 3. {
            f.sprite(cx as i32 - 32, y, [192, 480, 64, 32]);
        }
    }
    scenery::roadside(f, route, r, &palette, scroll);
    if matches!(route.theme, Theme::Summit) {
        f.sprite(r.x as i32 - 32, 104, [192, 384, 64, 96]);
    }
    vehicles(g, f);
    f.camera(0, 0);
}

fn vehicles(g: &Arcade, f: &mut Frame) {
    let r = &g.race;
    for obj in &r.objects {
        let (x, y) = (obj.x.round() as i32, obj.y.round() as i32);
        let index = match obj.kind {
            Kind::Car => 1,
            Kind::Van => 2,
            Kind::Sport => 3,
            Kind::Truck => 4,
            Kind::Fuel => {
                f.animated(x - 16, y - 24, [7 * 32, 332, 32, 48], 4, 7);
                continue;
            }
        };
        f.sprite(x - 16, y - 24, [index * 32, 0, 32, 48]);
        if obj.signal != 0 && g.ticks % 16 < 10 {
            let side = i32::from(obj.signal);
            for j in 0..7 {
                f.rect(
                    x + side * (17 - (j - 3_i32).abs()) - 2,
                    y + 6 + j,
                    4,
                    1,
                    GOLD,
                );
            }
        }
    }
    let x = r.x.round() as i32;
    let braking = g.braking && r.speed > 40.;
    if braking {
        for dx in [-7, 7] {
            f.rect(x + dx - 1, 226, 3, 44, INK);
        }
    }
    if braking || r.recovering > 20 {
        f.animated(x - 16, 216, [11 * 32, 332, 32, 48], 4, 5);
    }
    if r.recovering % 10 < 7 {
        let pose = match (braking, g.steering, r.speed > 18.) {
            (true, _, _) => [64, 332, 32, 48],
            (_, -1, true) => [0, 332, 32, 48],
            (_, 1, true) => [32, 332, 32, 48],
            _ => [0, 0, 32, 48],
        };
        f.sprite(x - 16, 191, pose);
    }
    if r.recovering > 70 {
        let phase = (90 - r.recovering as i32) / 5;
        f.sprite(x - 16, 179, [(3 + phase) * 32, 332, 32, 48]);
    }
}
