mod lesson;
use crate::storage::Preferences;
pub use lesson::Lesson;
pub const STEP: f64 = 1.0 / 120.0;
pub const SPEEDS: [f32; 9] = [0.5, 1., 1.5, 2., 3., 4., 5., 6., 7.];
pub const SPEED_LABELS: [&str; 9] = ["0.5×", "1×", "1.5×", "2×", "3×", "4×", "5×", "6×", "7×"];
pub const DEFAULT_SPEED: usize = 1;
pub const LAST_SPEED: usize = SPEEDS.len() - 1;
pub const CIRCLE_RADIUS: f32 = 16.;
const BLOCK_SIZE: f32 = 30.;
// Virtual road is 360 by 620. Cars are 36 by 68 and objects at most 32 across.
pub const TRACK_HEIGHT: f32 = 620.;
pub const CAR_Y: f32 = 505.;
pub const LANE_WIDTH: f32 = 90.;
const BASE_SPEED: f32 = 144.;
const SECONDS_PER_MULTIPLIER: f32 = 36.;
const SPAWN_AHEAD: f32 = 120.;
const TURN_SECONDS: f32 = 0.14;

const CAR_HALF_HEIGHT: f32 = 30.;
const CAR_HALF_WIDTH: f32 = 14.;

#[derive(Default, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Car {
    pub x: f32,
    pub previous_x: f32,
    pub lean: f32,
    pub previous_lean: f32,
    from: f32,
    to: f32,
    elapsed: f32,
}

impl Car {
    fn tap(&mut self) {
        self.from = self.x;
        self.to = 1. - self.to;
        self.elapsed = 0.;
    }

    fn step(&mut self) {
        self.previous_x = self.x;
        self.elapsed += STEP as f32;
        let t = (self.elapsed / (TURN_SECONDS * (self.to - self.from).abs().max(0.001))).min(1.);
        self.x = self.from + (self.to - self.from) * t * t * (3. - 2. * t);
        self.previous_lean = self.lean;
        let desired = ((self.x - self.previous_x) * 4.4).clamp(-0.39, 0.39);
        self.lean += (desired - self.lean) * 0.42;
        if self.lean.abs() < 0.0001 {
            self.lean = 0.;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Shape {
    Circle,
    Block,
}

impl Shape {
    pub fn half_size(self) -> f32 {
        match self {
            Self::Circle => CIRCLE_RADIUS,
            Self::Block => BLOCK_SIZE / 2.,
        }
    }
}

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Item {
    pub side: usize,
    pub lane: u8,
    pub y: f32,
    pub shape: Shape,
}

impl Item {
    fn touches_car(&self, dx: f32, dy: f32) -> bool {
        let x = (dx - CAR_HALF_WIDTH).max(0.);
        let y = (dy.abs() - CAR_HALF_HEIGHT).max(0.);
        match self.shape {
            Shape::Circle => x * x + y * y <= CIRCLE_RADIUS * CIRCLE_RADIUS,
            Shape::Block => x.max(y) <= BLOCK_SIZE / 2.,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
pub enum Mistake {
    Miss,
    Crash,
}

#[derive(Default)]
pub struct Feedback {
    pub pickups: u8,
    pub mistake: Option<Mistake>,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Run {
    pub cars: Vec<Car>,
    pub items: Vec<Item>,
    pub score: u32,
    pub previous_best: u32,
    pub record_tick: Option<u64>,
    pub ticks: u64,
    pub practice: bool,
    pub start_level: usize,
    pub road_offset: f32,
    pub ended: Option<Mistake>,
    pub failure_item: Option<Item>,
    pub practice_deaths: u32,
    pub practice_cue: Option<(u64, Mistake)>,
    pub step_distance: f32,
    pub flashes: [Option<(u64, u8)>; 4],
    pub rising: bool,
    seed: u64,
    next_y: [f32; 4],
}

impl Run {
    pub fn new(prefs: &Preferences, practice: bool, seed: u64) -> Self {
        Self::with_cars(prefs, practice, seed, false)
    }

    pub fn with_cars(prefs: &Preferences, practice: bool, seed: u64, four: bool) -> Self {
        let outer = Car {
            x: 1.,
            previous_x: 1.,
            from: 1.,
            to: 1.,
            ..Default::default()
        };
        let mut run = Self {
            cars: if four {
                vec![Car::default(), outer, Car::default(), outer]
            } else {
                vec![Car::default(), outer]
            },
            items: Vec::with_capacity(10),
            score: 0,
            previous_best: if four {
                prefs.four_best[prefs.index(prefs.level)]
            } else {
                prefs.best()
            },
            record_tick: None,
            ticks: 0,
            practice,
            start_level: prefs.level,
            road_offset: 0.,
            ended: None,
            failure_item: None,
            practice_deaths: 0,
            practice_cue: None,
            step_distance: 0.,
            flashes: [None; 4],
            rising: prefs.rising,
            seed: seed.max(1),
            next_y: [-48.; 4],
        };
        run.next_y[1] -= (run.random() % 85) as f32;
        for side in 0..run.cars.len() {
            run.spawn(side);
        }

        run
    }

    pub fn multiplier(&self) -> f32 {
        self.multiplier_at(self.ticks)
    }
    fn multiplier_at(&self, ticks: u64) -> f32 {
        let start = SPEEDS[self.start_level];
        if !self.rising {
            return start;
        }
        start + ticks as f32 * STEP as f32 / SECONDS_PER_MULTIPLIER
    }

    pub fn tap(&mut self, side: usize) {
        if self.ended.is_none() {
            self.cars[side].tap();
        }
    }

    fn random(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }

    // Schedule each half independently. Reserve extra road only when the next
    // encounter needs a lane change. Occasionally align two nearby encounters.
    fn spawn(&mut self, side: usize) {
        let bits = self.random();
        let shape = if bits % 100 < 52 {
            Shape::Block
        } else {
            Shape::Circle
        };
        let lane = ((bits >> 12) & 1) as u8;
        let target = lane ^ u8::from(shape == Shape::Block);
        let mut y = self.next_y[side];
        if let Some(last) = self.items.iter().rev().find(|i| i.side == side) {
            if target != (last.lane ^ u8::from(last.shape == Shape::Block)) {
                let current = BASE_SPEED * self.multiplier();
                // Budget the turn at encounter speed, including acceleration before the car arrives.
                let rate = if self.rising {
                    (current * current
                        + 2. * BASE_SPEED / SECONDS_PER_MULTIPLIER
                            * (TRACK_HEIGHT - last.y).max(0.))
                    .sqrt()
                } else {
                    current
                };
                // Two hit zones, a complete turn and a small allowance for rising speed.
                let turn_margin = if shape == Shape::Block && last.shape == Shape::Block {
                    0.30
                } else {
                    0.02
                };
                y = y.min(last.y - 96. - rate * (TURN_SECONDS + turn_margin));
            } else if shape == Shape::Block && last.shape == Shape::Block {
                y = y.min(last.y - 112.);
            }
        }
        if let Some(other) = self.items.iter().rev().find(|i| i.side != side) {
            if other.y <= y && y - other.y < 40. {
                y = other.y;
            }
        }
        if self.cars.len() == 4 {
            // Give a thumb time to move to its neighboring tap zone.
            if let Some(sibling) = self.items.iter().rev().find(|i| i.side == (side ^ 1)) {
                y = y.min(sibling.y - 72. - BASE_SPEED * self.multiplier() * 0.18);
            }
        }
        self.items.push(Item {
            side,
            lane,
            shape,
            y,
        });
        let roll = (bits >> 16) % 100;
        let jitter = ((bits >> 32) % 55) as f32;
        self.next_y[side] = y - if roll < 43 {
            94. + jitter
        } else if roll < 90 {
            145. + jitter
        } else {
            200. + jitter
        };
    }

    pub fn step(&mut self) -> Feedback {
        if self.ended.is_some() {
            return Feedback::default();
        }
        let distance = BASE_SPEED * self.multiplier_at(self.ticks + 1) * STEP as f32;
        for side in 0..self.cars.len() {
            while self.next_y[side] >= -SPAWN_AHEAD {
                self.spawn(side);
            }
            self.next_y[side] += distance;
        }
        self.advance_objects(distance)
    }

    fn advance_objects(&mut self, distance: f32) -> Feedback {
        let mut feedback = Feedback::default();
        self.ticks += 1;
        self.step_distance = distance;
        self.road_offset = (self.road_offset + distance) % 90.;
        for car in &mut self.cars {
            car.step();
        }
        let mut failure = None;
        self.items.retain_mut(|item| {
            item.y += self.step_distance;
            let dy = item.y - CAR_Y;
            let dx = (self.cars[item.side].x - item.lane as f32).abs() * LANE_WIDTH * 2.
                / self.cars.len() as f32;
            // Test the swept vertical interval, including very long Rising runs.
            let swept_dy = if dy < 0. {
                dy
            } else {
                (dy - self.step_distance).max(0.)
            };
            if item.touches_car(dx, swept_dy) {
                match item.shape {
                    Shape::Circle => {
                        self.score += 1;
                        self.flashes[item.side] = Some((self.ticks, item.lane));
                        feedback.pickups += 1;
                    }
                    Shape::Block => {
                        failure.get_or_insert((Mistake::Crash, *item));
                    }
                }
                return false;
            } else if dy > CAR_HALF_HEIGHT + CIRCLE_RADIUS && item.shape == Shape::Circle {
                failure.get_or_insert((Mistake::Miss, *item));
                return false;
            }
            item.y < TRACK_HEIGHT + item.shape.half_size() + self.step_distance
        });
        if !self.practice && self.score > self.previous_best && self.record_tick.is_none() {
            self.record_tick = Some(self.ticks);
        }
        if let Some((mistake, item)) = failure {
            feedback.mistake = Some(mistake);
            if self.practice {
                self.practice_deaths += 1;
                self.practice_cue = Some((self.ticks, mistake));
            } else {
                self.ended = Some(mistake);
                self.failure_item = Some(item);
            }
        }
        feedback
    }
}

#[cfg(test)]
mod tests;
