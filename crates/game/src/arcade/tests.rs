use super::*;
use race_core::Kind;

#[test]
fn real_routes_form_a_complete_run() {
    for seed in 0..32 {
        play_routes(seed);
    }
}

fn play_routes(seed: u64) {
    let mut game = Arcade::new(true);
    game.ticks = seed;
    game.select("start", 1);
    let mut total = 0;
    for stage in 0..game.content.routes.len() {
        assert_eq!(game.stage, stage);
        assert_eq!(game.screen, Screen::Countdown);
        for _ in 0..180 {
            game.update(&Input::default());
        }
        assert_eq!(game.screen, Screen::Race);
        // Follow a free lane from the visible road, without modifying race state.
        for _ in 0..6000 {
            let r = &game.race;
            let center = r.road(215.).0;
            let target = [-48., 0., 48.]
                .into_iter()
                .filter(|lane| {
                    !r.objects.iter().any(|obj| {
                        obj.kind != Kind::Fuel
                            && (105.0..256.0).contains(&obj.y)
                            && (obj.x - r.road(obj.y).0 - lane).abs() < 24.
                    })
                })
                .map(|lane| center + lane)
                .min_by_key(|x| (x - r.x).abs() as i32)
                .unwrap();
            game.drive(race_core::Input {
                gas: true,
                left: target < r.x - 1.5,
                right: target > r.x + 1.5,
                brake: false,
            });
            assert_eq!(game.race.recovering, 0, "stage {stage}, seed {seed}");
            assert!(
                game.race
                    .objects
                    .iter()
                    .all(|obj| { !matches!(obj.kind, Kind::Van | Kind::Truck) || obj.signal == 0 })
            );
            if game.screen != Screen::Race {
                break;
            }
        }
        total += game.race.score;
        assert_eq!(game.score(), total);
        if stage + 1 < game.content.routes.len() {
            assert_eq!(game.screen, Screen::Finish);
            game.select("next", 1);
        }
    }
    assert_eq!(game.screen, Screen::Win);
    assert!(total > 0);
    assert_eq!(game.profile.records, [total]);
}

#[test]
fn pause_stops_consumption_and_retry_resets_run() {
    let mut game = Arcade::new(true);
    game.start(0);
    game.show(Screen::Pause);
    for _ in 0..300 {
        game.update(&Input::default());
    }
    assert_eq!(game.race.fuel, 1.);
    game.select("resume", 1);
    for _ in 0..2700 {
        game.update(&Input::default());
    }
    assert_eq!(game.screen, Screen::Empty);
    game.select("retry", 1);
    assert_eq!(game.race.fuel, 1.);
    assert_eq!(game.score(), 0);
    assert_eq!(game.screen, Screen::Countdown);
}

#[test]
fn both_catalogs_render_every_screen_and_settings() {
    let mut game = Arcade::new(true);
    for spanish in [false, true] {
        game.profile.spanish = spanish;
        for screen in [
            Screen::Home,
            Screen::Settings,
            Screen::Records,
            Screen::Countdown,
            Screen::Race,
            Screen::Pause,
            Screen::Finish,
            Screen::Win,
            Screen::Empty,
        ] {
            game.show(screen);
            for i in 0..screen.items().len().max(1) {
                game.cursor = i;
                game.draw(&mut Frame::default());
            }
        }
        for item in Screen::Home.items() {
            assert!(game.text(item).chars().count() * 12 <= 112);
        }
        game.select("language", 1);
        assert_ne!(game.profile.spanish, spanish);
    }
}
