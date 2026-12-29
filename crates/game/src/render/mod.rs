mod road;
mod scenery;

use crate::arcade::{Arcade, Screen};
use engine2d::Frame;

const INK: u32 = 0x0a1021;
const PANEL: u32 = 0x151f37;
const LINE: u32 = 0x334463;
const WHITE: u32 = 0xfff5db;
const CYAN: u32 = 0x65ead7;
const GOLD: u32 = 0xffcc52;
const RED: u32 = 0xff4c55;
const MUTED: u32 = 0x9eafc9;

fn center(f: &mut Frame, x: i32, y: i32, text: &str, color: u32, size: i32) {
    f.text(
        x - 3 * size * text.chars().count() as i32,
        y,
        text,
        color,
        size,
    );
}

fn stripes(f: &mut Frame, x: i32, y: i32, color: u32) {
    for i in 0..4 {
        for j in 0..7 {
            f.rect(x + 6 * i - j / 2, y + j, 3, 1, color);
        }
    }
}

pub fn draw(g: &Arcade, f: &mut Frame) {
    f.rect(0, 0, 480, 270, INK);
    match g.screen {
        Screen::Home => title(g, f),
        Screen::Records | Screen::Settings => panel(g, f),
        _ => {
            road::draw(g, f);
            dashboard(g, f);
            match g.screen {
                Screen::Race => {
                    if let Some((key, _)) = g.message {
                        f.rect(398, 242, 80, 19, INK);
                        center(
                            f,
                            438,
                            247,
                            g.text(key),
                            if key == "crash" { RED } else { GOLD },
                            1,
                        );
                    }
                }
                Screen::Countdown => {
                    let route = &g.content.routes[g.stage];
                    f.rect(90, 32, 260, 97, INK);
                    f.rect(90, 32, 260, 2, GOLD);
                    center(f, 220, 42, g.text(&route.id), WHITE, 2);
                    for i in 0..3 {
                        let x = 190 + 24 * i;
                        f.rect(x - 2, 66, 16, 16, LINE);
                        let lit = i as u32 <= g.elapsed / 60;
                        f.rect(x, 68, 12, 12, if lit { RED } else { PANEL });
                        if lit {
                            f.rect(x + 2, 69, 6, 2, 0xffc9a3);
                        }
                    }
                    center(
                        f,
                        220,
                        91,
                        g.text(match route.theme {
                            crate::data::Theme::Coast => "hint",
                            crate::data::Theme::Canyon => "hint_canyon",
                            crate::data::Theme::Factory => "hint_factory",
                            crate::data::Theme::Summit => "hint_summit",
                        }),
                        GOLD,
                        1,
                    );
                    center(f, 220, 110, g.text("drive"), MUTED, 1);
                }
                _ => panel(g, f),
            }
        }
    }
    if let Some(err) = g.error {
        f.rect(0, 255, 480, 15, RED);
        center(f, 240, 258, g.text(err), INK, 1);
    }
}

fn title(g: &Arcade, f: &mut Frame) {
    f.sprite(0, 0, [0, 152, 480, 180]);
    f.sprite(13, -4, [0, 88, 240, 64]);
    f.rect(0, 180, 480, 3, RED);
    f.rect(0, 184, 480, 1, GOLD);
    for (i, key) in g.screen.items().iter().enumerate() {
        let selected = i == g.cursor;
        let x = 10 + 116 * i as i32;
        let label = g.text(key);
        f.rect(x, 197, 112, 32, if selected { GOLD } else { PANEL });
        f.rect(x, 229, 112, 2, if selected { RED } else { LINE });
        center(f, x + 56, 205, label, if selected { INK } else { WHITE }, 2);
    }
    stripes(f, 17, 247, RED);
    center(f, 240, 246, g.text("select"), MUTED, 1);
    stripes(f, 445, 247, RED);
}

fn panel(g: &Arcade, f: &mut Frame) {
    let key = match g.screen {
        Screen::Settings => "settings",
        Screen::Records => "records",
        Screen::Pause => "pause",
        Screen::Empty => "empty",
        Screen::Finish => "finish",
        Screen::Win => "win",
        _ => unreachable!(),
    };
    let menu = matches!(g.screen, Screen::Settings | Screen::Records);
    if menu {
        for row in 0..270 {
            f.rect(0, row, 480, 1, if (row / 6) % 2 == 0 { PANEL } else { INK });
        }
    }
    let (top, h) = if menu { (15, 240) } else { (48, 174) };
    f.rect(104, top, 272, h, INK);
    f.rect(104, top, 272, 2, GOLD);
    f.rect(104, top + h - 2, 272, 2, RED);
    stripes(f, 119, top + 20, RED);
    stripes(f, 342, top + 20, RED);
    center(f, 240, top + 15, g.text(key), WHITE, 2);
    if g.screen == Screen::Records {
        if g.profile.records.is_empty() {
            center(f, 240, 118, g.text("none"), MUTED, 1);
        }
        for (i, score) in g.profile.records.iter().enumerate() {
            let y = 60 + 16 * i as i32;
            f.rect(145, y, 190, 15, PANEL);
            f.text(156, y + 3, &format!("#{:02}", i + 1), MUTED, 1);
            f.text(
                271,
                y + 3,
                &format!("{score:08}"),
                if i == 0 { GOLD } else { CYAN },
                1,
            );
        }
        center(f, 240, 232, g.text("exit"), WHITE, 1);
        return;
    }
    if !menu {
        center(
            f,
            240,
            top + 40,
            &format!("{}  {:08}", g.text("score"), g.score()),
            CYAN,
            1,
        );
    }
    for (i, item) in g.screen.items().iter().enumerate() {
        let y = top + 58 + i as i32 * 29;
        let selected = g.cursor == i;
        f.rect(128, y, 224, 24, if selected { GOLD } else { PANEL });
        let color = if selected { INK } else { WHITE };
        let value = match *item {
            "language" => Some(
                if g.profile.spanish {
                    "Español"
                } else {
                    "English"
                }
                .to_owned(),
            ),
            "music" => Some(g.profile.music.to_string()),
            "effects" => Some(g.profile.effects.to_string()),
            "screen" => Some(
                g.text(if g.profile.fullscreen {
                    "full"
                } else {
                    "window"
                })
                .to_owned(),
            ),
            _ => None,
        };
        if let Some(value) = value {
            f.text(140, y + 8, g.text(item), color, 1);
            center(f, 297, y + 8, &format!("< {value} >"), color, 1);
        } else {
            center(f, 240, y + 8, g.text(item), color, 1);
        }
    }
    let hint = if menu { "adjust" } else { "select" };
    center(f, 240, top + h - 19, g.text(hint), MUTED, 1);
}

fn dashboard(g: &Arcade, f: &mut Frame) {
    let r = &g.race;
    let route = &g.content.routes[g.stage];
    f.rect(0, 0, 44, 270, INK);
    f.rect(42, 0, 2, 270, LINE);
    f.rect(396, 0, 84, 270, INK);
    f.rect(396, 0, 2, 270, LINE);
    // The ribbon and car marker share the same coordinates as the simulation.
    center(f, 21, 9, g.text("stage"), MUTED, 1);
    center(
        f,
        21,
        21,
        &format!("{}/{}", g.stage + 1, g.content.routes.len()),
        GOLD,
        2,
    );
    for y in 0..190 {
        let meters = route.stage.length * (189 - y) as f32 / 189.;
        let (c, w) = route.stage.geometry(meters);
        let x = 21 + ((c - 240.) * 0.23).round() as i32;
        let width = (w / 14.).round() as i32;
        f.rect(
            x - width - 1,
            y + 52,
            width * 2 + 3,
            1,
            if route.crossing(meters) { GOLD } else { LINE },
        );
        f.rect(
            x - width,
            y + 52,
            width * 2 + 1,
            1,
            if meters <= r.distance {
                0x1e857e
            } else {
                PANEL
            },
        );
        if y % 7 < 3 {
            f.rect(x, y + 52, 1, 1, MUTED);
        }
    }
    for i in 0..6 {
        for j in 0..2 {
            if (i + j) % 2 == 0 {
                f.rect(12 + i * 3, 46 + j * 3, 3, 3, WHITE);
            }
        }
    }
    let progress = r.distance / route.stage.length;
    let x = 21 + ((r.road(215.).0 - 240.) * 0.23).round() as i32;
    let y = 241 - (189. * progress) as i32;
    f.rect(x - 4, y - 6, 9, 13, WHITE);
    f.rect(x - 3, y - 5, 7, 11, RED);
    f.rect(x - 2, y - 2, 5, 3, INK);
    center(
        f,
        21,
        253,
        &format!("{}%", (progress * 100.) as i32),
        CYAN,
        1,
    );

    for y in [50, 113, 162, 202, 239] {
        f.rect(404, y, 68, 1, LINE);
    }
    let label = |f: &mut Frame, y, key| center(f, 438, y, g.text(key), MUTED, 1);
    label(f, 9, "score");
    center(f, 438, 22, &format!("{:06}", g.score()), GOLD, 2);
    center(
        f,
        438,
        38,
        &format!(
            "{} {:06}",
            g.text("best"),
            g.profile.records.first().copied().unwrap_or(0)
        ),
        WHITE,
        1,
    );
    center(f, 438, 58, &format!("{:03}", r.speed as i32), WHITE, 3);
    center(f, 438, 86, "KM/H", CYAN, 1);
    for i in 0..16 {
        let color = if i >= 13 {
            RED
        } else if i >= 10 {
            GOLD
        } else {
            CYAN
        };
        f.rect(
            407 + i * 4,
            100,
            3,
            6,
            if r.speed > i as f32 * 12.4 {
                color
            } else {
                LINE
            },
        );
    }
    label(f, 120, "fuel");
    let fuel = if r.fuel < 0.22 { RED } else { GOLD };
    center(
        f,
        438,
        131,
        &format!("{}%", (r.fuel * 100.).ceil() as i32),
        fuel,
        2,
    );
    for i in 0..12 {
        f.rect(
            403 + 6 * i,
            150,
            4,
            6,
            if (i as f32) < r.fuel * 12. {
                fuel
            } else {
                LINE
            },
        );
    }
    label(f, 169, "remaining");
    center(
        f,
        438,
        181,
        &format!("{:04} M", (route.stage.length - r.distance).ceil() as i32),
        WHITE,
        2,
    );
    label(f, 208, "combo");
    center(f, 438, 219, &format!("x{:02}", r.combo), CYAN, 2);
    stripes(f, 429, 249, RED);
}
