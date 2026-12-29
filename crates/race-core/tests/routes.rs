use race_core::{Event, Input, Kind, Object, Race, Section, Stage};

// Keep the simulation independent of game assets, including in tests.
fn stages() -> [Stage; 4] {
    [
        (1400., 15., 90., 1., 45.),
        (1800., 32., 78., 1.25, 52.),
        (2200., 25., 82., 1.65, 60.),
        (2600., 40., 74., 2., 68.),
    ]
    .map(|(length, bend, half, traffic, fuel)| Stage {
        length,
        traffic,
        fuel,
        trucks: traffic > 1.5,
        layout: (0..20)
            .map(|i| Section {
                at: 150. * i as f32,
                shift: match i {
                    0 => 0.,
                    n if n % 2 == 1 => bend,
                    _ => -bend,
                },
                half,
                flow: 0.,
            })
            .collect(),
    })
}

fn offset(race: &Race, object: &Object) -> f32 {
    object.x - race.road(object.y).0
}

// Play with public information only. Wait for visible maneuvers to finish,
// then steer into the nearest clear lane, prioritizing visible pickups.
fn pilot(race: &Race) -> Input {
    let center = race.road(215.0).0;
    let preferred = race
        .objects
        .iter()
        .find(|o| o.kind == Kind::Fuel && (0.0..215.0).contains(&o.y))
        .map_or(race.x - center, |o| offset(race, o));
    let lane = [-48.0, 0.0, 48.0]
        .into_iter()
        .filter(|lane| {
            !race.objects.iter().any(|o| {
                o.kind != Kind::Fuel
                    && (105.0..256.0).contains(&o.y)
                    && (offset(race, o) - lane).abs() < 24.0
            })
        })
        .min_by_key(|lane| (preferred - lane).abs() as u32)
        .expect("traffic must leave a reachable lane");
    let dx = center + lane - race.x;
    Input {
        gas: true,
        left: dx < -1.5,
        right: dx > 1.5,
        brake: false,
    }
}

#[test]
fn all_routes_can_be_won_at_full_speed_without_collisions() {
    for stage in stages() {
        for seed in 0..32 {
            let mut race = Race::new(stage.clone(), seed);
            let mut refuels = 0;
            let mut passes = 0;
            let mut finished = false;
            for _ in 0..3600 {
                let input = pilot(&race);
                for event in race.step(input) {
                    match event {
                        Event::Crash | Event::Empty => panic!("{event:?}, seed {seed}: {race:?}"),
                        Event::Pass => passes += 1,
                        Event::Refuel => refuels += 1,
                        Event::Finish => finished = true,
                    }
                }
                if finished {
                    break;
                }
            }
            assert!(finished, "seed {seed}: {race:?}");
            assert_eq!(race.distance, stage.length);
            assert!(passes > 0 && race.score > 0);
            assert_eq!(race.combo, passes);
            assert_eq!(refuels, (stage.length / 400.0) as usize);
        }
    }
}

#[test]
fn restarting_and_replaying_the_same_inputs_reproduces_every_tick() {
    let stage = stages()[3].clone();
    let mut original = Race::new(stage.clone(), 42);
    let mut recording = Vec::new();
    while original.distance < stage.length && recording.len() < 3600 {
        let input = pilot(&original);
        let events = original.step(input);
        recording.push((input, events, original.score, original.objects.clone()));
    }
    assert!(original.score > 0);

    let mut replay = Race::new(stage, 42);
    for (input, events, score, objects) in recording {
        assert_eq!(replay.step(input), events);
        assert_eq!(replay.score, score);
        assert_eq!(replay.objects, objects);
    }
    assert_eq!(original.fuel, replay.fuel);
    assert_eq!(original.distance, replay.distance);
}

#[test]
fn lane_changes_are_signaled_before_motion_and_finish_before_contact() {
    let stage = &stages()[3];
    let mut directions = [false; 2];
    for seed in 0..64 {
        let mut race = Race::new(stage.clone(), seed);
        let gas = Input {
            gas: true,
            ..Input::default()
        };
        race.step(gas);
        let first = race.objects[0];
        if first.signal == 0 {
            continue;
        }
        assert!(matches!(first.signal, -1 | 1));
        directions[usize::from(first.signal > 0)] = true;
        let start = offset(&race, &first);
        for _ in 0..300 {
            let car = &race.objects[0];
            if car.y >= 140.0 {
                break;
            }
            if car.y < 40.0 {
                assert_eq!(car.signal, first.signal);
                assert!((offset(&race, car) - start).abs() < 0.01);
            }
            race.step(gas);
        }
        let car = &race.objects[0];
        assert_eq!(car.signal, 0);
        assert!((offset(&race, car) - start - 48.0 * f32::from(first.signal)).abs() < 0.01);
    }
    assert_eq!(directions, [true, true]);
}

#[test]
fn stage_settings_control_trucks_and_traffic_density() {
    let count = |stage: Stage| {
        let mut race = Race::new(stage, 7);
        let mut truck = false;
        for _ in 0..3600 {
            let input = pilot(&race);
            let events = race.step(input);
            truck |= race.objects.iter().any(|o| o.kind == Kind::Truck);
            if events.contains(&Event::Finish) {
                break;
            }
        }
        (race.combo, truck)
    };
    let (light, no_trucks) = count(Stage {
        traffic: 1.0,
        trucks: false,
        ..stages()[3].clone()
    });
    let (heavy, trucks) = count(stages()[3].clone());
    assert!(heavy > light);
    assert!(trucks && !no_trucks);
}

#[test]
fn holding_gas_alone_is_unreliable_on_the_hardest_route() {
    let wins = stages().map(|stage| {
        (0..32)
            .filter(|&seed| {
                let mut race = Race::new(stage.clone(), seed);
                let input = Input {
                    gas: true,
                    ..Input::default()
                };
                for _ in 0..7200 {
                    let events = race.step(input);
                    if events.contains(&Event::Finish) {
                        return true;
                    }
                    if events.contains(&Event::Empty) {
                        return false;
                    }
                }
                panic!("race did not end: {race:?}");
            })
            .count()
    });
    assert!(wins[0] > 16 && wins[3] < 16, "{wins:?}");
}
