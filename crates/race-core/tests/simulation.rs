use race_core::{Event, Input, Kind, Object, Race, Section, Stage};

// A short straight closes before the first generated group arrives.
const STRAIGHT: Stage = Stage {
    length: 120.0,
    layout: Vec::new(),
    traffic: 1.0,
    fuel: 30.0,
    trucks: false,
};

fn gas() -> Input {
    Input {
        gas: true,
        ..Input::default()
    }
}

fn object(kind: Kind, x: f32, y: f32) -> Object {
    Object {
        x,
        y,
        kind,
        signal: 0,
    }
}

#[test]
fn acceleration_steering_braking_and_units() {
    let mut race = Race::new(STRAIGHT, 0);
    assert_eq!((race.x, race.speed, race.distance), (240.0, 0.0, 0.0));
    for _ in 0..60 {
        race.step(gas());
    }
    assert!((race.speed - 44.0).abs() < 0.01);
    assert!((race.distance - 6.21).abs() < 0.01);
    assert!((race.fuel - 29.0 / 30.0).abs() < 0.0001);
    race.step(Input {
        left: true,
        ..gas()
    });
    assert!(race.x < 240.0);
    race.step(Input {
        right: true,
        ..gas()
    });
    assert!(race.x >= 240.0);
    for _ in 0..60 {
        race.step(Input {
            brake: true,
            ..gas()
        });
    }
    assert_eq!(race.speed, 0.0);
}

#[test]
fn shoulder_slows_the_car_and_keeps_it_on_screen() {
    let mut race = Race::new(STRAIGHT, 0);
    race.speed = 180.0;
    for _ in 0..120 {
        race.step(Input {
            right: true,
            ..gas()
        });
    }
    assert_eq!(race.x, 366.0);
    assert!(race.speed < 80.0);
    for _ in 0..120 {
        race.step(Input {
            left: true,
            ..gas()
        });
    }
    assert_eq!(race.x, 114.0);
}

#[test]
fn road_moves_three_pixels_per_meter_and_stays_inside_the_playfield() {
    let stage = Stage {
        layout: vec![
            Section {
                at: 0.,
                shift: 0.,
                half: 90.,
                flow: 0.,
            },
            Section {
                at: 75.,
                shift: 40.,
                half: 90.,
                flow: 0.,
            },
            Section {
                at: 110.,
                shift: 40.,
                half: 74.,
                flow: 0.,
            },
            Section {
                at: 300.,
                shift: -40.,
                half: 82.,
                flow: 0.,
            },
        ],
        ..STRAIGHT
    };
    let mut race = Race::new(stage, 0);
    assert_eq!(race.road(215.0), (240.0, 90.0));
    let ahead = race.road(140.0);
    race.distance = 25.0;
    assert_eq!(race.road(215.0), ahead);
    race.distance = 75.0;
    assert_eq!(race.road(215.0).0, 280.0);
    race.distance = 110.0;
    assert_eq!(race.road(215.0).1, 74.0);
    for meter in 0..2600 {
        race.distance = meter as f32;
        for y in [0.0, 215.0, 269.0] {
            let (center, half) = race.road(y);
            assert!(center - half >= 104.0 && center + half <= 376.0);
            assert!((74.0..=90.0).contains(&half));
        }
    }
}

#[test]
fn clean_passes_pay_once_and_a_crash_breaks_the_chain() {
    let mut race = Race::new(STRAIGHT, 0);
    race.speed = 150.0;
    race.objects.push(object(Kind::Car, 192.0, 255.0));
    race.objects.push(object(Kind::Van, 288.0, 255.0));
    assert_eq!(race.step(gas()), [Event::Pass, Event::Pass]);
    assert_eq!((race.combo, race.score), (2, 225));
    assert!(race.step(gas()).is_empty());
    race.objects.push(object(Kind::Sport, 240.0, 215.0));
    assert_eq!(race.step(gas()), [Event::Crash]);
    assert_eq!((race.combo, race.score), (0, 225));
    assert!(race.speed < 50.0);
    assert!(race.recovering > 0);
    race.objects.push(object(Kind::Truck, 240.0, 215.0));
    for _ in 0..race.recovering {
        assert!(race.step(gas()).is_empty());
    }
    assert_eq!((race.recovering, race.combo, race.score), (0, 0, 225));
    race.objects.push(object(Kind::Car, 240.0, 215.0));
    assert_eq!(race.step(gas()), [Event::Crash]);
}

#[test]
fn trucks_have_larger_hitboxes() {
    for (kind, hits) in [(Kind::Van, false), (Kind::Truck, true)] {
        let mut race = Race::new(STRAIGHT, 2);
        race.objects.push(object(kind, 259.0, 179.0));
        assert_eq!(race.step(gas()).contains(&Event::Crash), hits);
    }
}

#[test]
fn pickup_can_rescue_the_last_tick_and_never_overfills() {
    let mut race = Race::new(STRAIGHT, 0);
    race.fuel = 1.0 / 1800.0;
    race.objects.push(object(Kind::Fuel, 240.0, 215.0));
    assert_eq!(race.step(gas()), [Event::Refuel]);
    assert!(race.fuel > 0.1 && race.objects.is_empty());
    race.fuel = 0.99;
    race.objects.push(object(Kind::Fuel, 240.0, 215.0));
    assert_eq!(race.step(gas()), [Event::Refuel]);
    assert_eq!(race.fuel, 1.0);
    assert_eq!(race.combo, 0);
}

#[test]
fn empty_freezes_the_race_and_restart_restores_the_initial_state() {
    let stage = Stage {
        fuel: 1.0,
        ..STRAIGHT
    };
    let mut race = Race::new(stage.clone(), 5);
    for _ in 0..59 {
        assert!(race.step(Input::default()).is_empty());
    }
    assert_eq!(race.step(Input::default()), [Event::Empty]);
    assert!(race.step(gas()).is_empty());
    assert_eq!((race.speed, race.fuel, race.distance), (0.0, 0.0, 0.0));
    race = Race::new(stage, 5);
    assert_eq!(race.fuel, 1.0);
    race.step(gas());
    assert!(race.distance > 0.0);
}

#[test]
fn crossing_the_finish_on_the_last_tick_is_a_single_win() {
    let stage = Stage {
        length: 0.5,
        fuel: 1.0 / 60.0,
        ..STRAIGHT
    };
    let mut race = Race::new(stage.clone(), 5);
    race.speed = 180.0;
    assert_eq!(race.step(gas()), [Event::Finish]);
    assert!(race.step(gas()).is_empty());
    assert_eq!((race.distance, race.fuel), (stage.length, 0.0));
}
