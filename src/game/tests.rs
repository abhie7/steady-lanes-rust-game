use super::*;
fn start() -> Run {
    Run::new(&Preferences::default(), false, 7)
}

fn item_at_car(side: usize, lane: u8, shape: Shape) -> Item {
    Item {
        side,
        lane,
        y: CAR_Y,
        shape,
    }
}

#[test]
fn only_circles_count_once() {
    let mut run = start();
    run.items.extend([
        item_at_car(0, 0, Shape::Circle),
        item_at_car(1, 1, Shape::Circle),
    ]);
    assert_eq!(run.step().pickups, 2);
    run.step();
    assert_eq!(run.score, 2);
    run.items.push(item_at_car(0, 0, Shape::Block));
    run.step();
    assert_eq!(run.ended, Some(Mistake::Crash));
    assert_eq!(run.score, 2);
    let ticks = run.ticks;
    run.step();
    assert_eq!(ticks, run.ticks);
}

#[test]
fn missing_and_practice() {
    for practice in [false, true] {
        let mut run = start();
        run.practice = practice;
        let mut item = item_at_car(0, 1, Shape::Circle);
        item.y += CAR_HALF_HEIGHT + CIRCLE_RADIUS;
        run.items.push(item);
        assert_eq!(run.step().mistake, Some(Mistake::Miss));
        assert_eq!(run.ended.is_none(), practice);
        assert_eq!(run.practice_deaths, u32::from(practice));
        if practice {
            run.items.push(item_at_car(1, 1, Shape::Block));
            run.step();
            assert!(run.ended.is_none());
        }
        assert_eq!(run.score, 0);
    }
}

#[test]
fn simultaneous_turn_and_reverse() {
    let mut run = start();
    run.tap(0);
    run.tap(1);
    for _ in 0..8 {
        run.step();
    }
    let x = run.cars[0].x;
    assert!((0.3..0.6).contains(&x));
    run.tap(0);
    run.step();
    assert!(run.cars[0].x < x);
    for _ in 0..10 {
        run.step();
    }
    assert_eq!(run.cars[0].x, 0.);
    assert_eq!(run.cars[1].x, 0.);
}

#[test]
fn all_speeds_allow_a_quarter_second_to_react() {
    for (level, speed) in SPEEDS.into_iter().enumerate() {
        let prefs = Preferences {
            level,
            ..Default::default()
        };
        let mut run = Run::new(&prefs, false, 19);
        for _ in 0..7200 {
            for side in 0..2 {
                if let Some(obj) = run.items.iter().find(|o| {
                    o.side == side
                        && o.y >= BASE_SPEED * speed * 0.25
                        && o.y < CAR_Y + CAR_HALF_HEIGHT + o.shape.half_size()
                }) {
                    let target = if obj.shape == Shape::Circle {
                        obj.lane
                    } else {
                        1 - obj.lane
                    };
                    if run.cars[side].to != target as f32 {
                        run.tap(side);
                    }
                }
            }
            run.step();
            assert_eq!(run.ended, None);
            assert!(run.items.len() <= 20);
        }
        assert_eq!(run.start_level, level);
        assert!(run.score > 4);
    }
}

#[test]
fn rising_continues_beyond_the_slider() {
    let mut run = Run::new(
        &Preferences {
            level: 0,
            rising: true,
            ..Default::default()
        },
        true,
        7,
    );
    let mut previous = run.multiplier();
    assert_eq!(previous, 0.5);
    for tick in 1..=120 * 300 {
        run.step();
        let rate = run.multiplier();
        assert!(rate >= previous && rate - previous < 0.00024);
        match tick {
            44 => assert_eq!((rate * 100.).floor(), 51.),
            2160 => assert_eq!(rate, 1.),
            6480 => assert_eq!(rate, 2.),
            _ => {}
        }
        previous = rate;
    }
    assert!(run.multiplier() > SPEEDS[LAST_SPEED]);
}

#[test]
fn queue_starts_above_track_and_refills_out_of_sight() {
    for level in 0..SPEEDS.len() {
        let mut run = Run::new(
            &Preferences {
                level,
                ..Default::default()
            },
            true,
            19,
        );
        assert_eq!(run.items.len(), 2);
        assert!(run
            .items
            .iter()
            .all(|item| item.y < -item.shape.half_size()));
        for _ in 0..1200 {
            let old = run.items.clone();
            run.step();
            for item in run
                .items
                .iter()
                .filter(|item| item.y >= -item.shape.half_size())
            {
                assert!(old.iter().any(|prev| prev.side == item.side
                    && prev.lane == item.lane
                    && (item.y - prev.y - run.step_distance).abs() < 0.001));
            }
        }
    }
}

#[test]
fn contact_matches_glass_silhouettes() {
    let circle = item_at_car(0, 0, Shape::Circle);
    let block = item_at_car(0, 0, Shape::Block);
    for (item, extent) in [(circle, 16.), (block, 15.)] {
        assert_eq!(item.shape.half_size(), extent);
        assert!(item.touches_car(CAR_HALF_WIDTH + extent, 0.));
        assert!(!item.touches_car(CAR_HALF_WIDTH + extent + 0.1, 0.));
        assert!(item.touches_car(0., CAR_HALF_HEIGHT + extent));
        assert!(!item.touches_car(0., CAR_HALF_HEIGHT + extent + 0.1));
    }
    assert!(!circle.touches_car(27., 43.));
    assert!(block.touches_car(27., 43.));
}

#[test]
fn seeded_distribution_and_replay() {
    let mut run = start();
    let mut replay = start();
    let mut counts = [0; 4];
    let mut aligns = 0;
    let mut gaps = std::collections::HashSet::new();
    for _ in 0..4000 {
        run.practice = true;
        replay.practice = true;
        run.step();
        replay.step();
        assert_eq!(run.items.len(), replay.items.len());
        for (a, b) in run.items.iter().zip(&replay.items) {
            assert_eq!(
                (a.side, a.lane, a.shape, a.y),
                (b.side, b.lane, b.shape, b.y)
            );
        }
    }
    // Generate in moving road coordinates and observe each placement once.
    run = start();
    for _ in 0..40_000 {
        for side in 0..2 {
            if run.next_y[side] >= -SPAWN_AHEAD {
                let prior = run.items.iter().rev().find(|i| i.side == side).map(|i| i.y);
                run.spawn(side);
                let a = run.items.last().unwrap();
                counts[2 * (a.shape == Shape::Block) as usize + a.lane as usize] += 1;
                if let Some(y) = prior {
                    gaps.insert((y - a.y).round() as i32);
                }
                if run
                    .items
                    .iter()
                    .any(|b| a.side != b.side && (a.y - b.y).abs() < 0.01)
                {
                    aligns += 1;
                }
            }
            run.next_y[side] += 12.;
        }
        for a in &mut run.items {
            a.y += 12.;
        }
        run.items.retain(|a| a.y < TRACK_HEIGHT);
    }
    let total = counts.iter().sum::<i32>() as f32;
    let blocks = (counts[2] + counts[3]) as f32 / total;
    assert!((0.49..0.55).contains(&blocks));
    assert!(gaps.len() > 90 && aligns > 50);
}

#[test]
fn every_multiplier_matches_its_label_and_movement() {
    for (level, rate) in SPEEDS.into_iter().enumerate() {
        assert_eq!(SPEED_LABELS[level], format!("{rate}×"));
        let mut run = start();
        run.start_level = level;
        run.step();
        assert!((run.step_distance * 120. - rate * BASE_SPEED).abs() < 0.001);
    }
}

#[test]
fn spacing_allows_a_full_turn_even_across_rising_transitions() {
    for level in 0..SPEEDS.len() {
        let mut run = Run::new(
            &Preferences {
                level,
                rising: true,
                ..Default::default()
            },
            true,
            19,
        );
        for _ in 0..30000 {
            run.step();
            for side in 0..2 {
                let mut prior: Option<(f32, u8, Shape)> = None;
                for item in run.items.iter().filter(|item| {
                    item.side == side && item.y < CAR_Y - CAR_HALF_HEIGHT - CIRCLE_RADIUS
                }) {
                    let target = item.lane ^ u8::from(item.shape == Shape::Block);
                    if let Some((y, _, prev_shape)) = prior.filter(|(_, lane, _)| *lane != target) {
                        let clear = y - item.y - 2. * CAR_HALF_HEIGHT - item.shape.half_size();
                        let extra = if prev_shape == Shape::Block && item.shape == Shape::Block {
                            0.25
                        } else {
                            0.
                        };
                        assert!(
                            clear
                                > BASE_SPEED
                                    * run.multiplier()
                                    * (TURN_SECONDS + STEP as f32 + extra)
                        );
                    }
                    prior = Some((item.y - item.shape.half_size(), target, item.shape));
                }
            }
        }
    }
}

#[test]
fn failure_preserves_the_object_and_turns_settle() {
    for shape in [Shape::Circle, Shape::Block] {
        let mut run = start();
        let mut item = item_at_car(0, if shape == Shape::Circle { 1 } else { 0 }, shape);
        if shape == Shape::Circle {
            item.y += 47.;
        }
        run.items.push(item);
        run.step();
        let failed = run.failure_item.unwrap();
        assert_eq!(
            (failed.side, failed.lane, failed.shape),
            (item.side, item.lane, shape)
        );
        assert_eq!(failed.y, item.y + run.step_distance);
    }
    let mut run = start();
    run.tap(0);
    for _ in 0..8 {
        run.step();
    }
    assert!(run.cars[0].lean > 0.2);
    for _ in 0..40 {
        run.step();
    }
    assert_eq!(run.cars[0].lean, 0.);
}

#[test]
fn previous_best_stays_fixed_and_notification_triggers_once() {
    let mut prefs = Preferences::default();
    prefs.record(1, false);
    let mut run = Run::new(&prefs, false, 7);
    for score in 1..=3 {
        run.items.push(item_at_car(0, 0, Shape::Circle));
        run.step();
        assert_eq!(run.score, score);
        assert_eq!(run.previous_best, 1);
        assert_eq!(run.record_tick, if score > 1 { Some(2) } else { None });
    }
}
