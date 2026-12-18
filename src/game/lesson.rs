//! Short, scripted encounters on the normal road. Only the course is scripted.
use super::{Car, Feedback, Item, Run, Shape, CAR_Y};
use crate::storage::Preferences;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lesson {
    Collect,
    Dodge,
    Together,
    Complete,
}

impl Lesson {
    pub fn begin() -> Run {
        let mut run = Run::new(&Preferences::default(), true, 1);
        Self::Collect.place(&mut run);
        run
    }

    fn place(self, run: &mut Run) {
        run.items.clear();
        let mut place = |side: usize, shape: Shape| {
            let current = run.cars[side].to as u8;
            let lane = if shape == Shape::Circle {
                1 - current
            } else {
                current
            };
            run.items.push(Item {
                side,
                lane,
                shape,
                y: CAR_Y - 280.,
            });
        };
        match self {
            Self::Collect => place(0, Shape::Circle),
            Self::Dodge => place(1, Shape::Block),
            Self::Together => {
                place(0, Shape::Circle);
                place(1, Shape::Circle);
            }
            Self::Complete => {}
        }
    }

    pub fn lined_up(car: &Car, item: &Item) -> bool {
        let safe = item.lane ^ u8::from(item.shape == Shape::Block);
        (car.x - safe as f32).abs() < 0.03
    }

    pub fn waiting(self, run: &Run) -> bool {
        matches!(self, Self::Collect | Self::Dodge)
            && run.items.iter().any(|item| {
                item.y >= CAR_Y - 135.
                    && item.y < CAR_Y - 100.
                    && !Self::lined_up(&run.cars[item.side], item)
            })
    }

    pub fn tick(self, run: &mut Run) -> (Self, Feedback) {
        if self == Self::Complete {
            return (self, Feedback::default());
        }
        let distance = if self.waiting(run) {
            0.
        } else {
            super::BASE_SPEED * super::STEP as f32
        };
        let event = run.advance_objects(distance);
        if event.mistake.is_some() {
            // A two-circle attempt only counts if both are collected together.
            run.score = if self == Self::Collect { 0 } else { 1 };
            run.flashes = [None; 2];
            self.place(run);
            return (self, event);
        }
        let done = match self {
            Self::Collect | Self::Together => run.items.is_empty(),
            Self::Dodge => run.items.iter().all(|item| item.y > CAR_Y + 56.),
            Self::Complete => true,
        };
        if !done {
            return (self, event);
        }
        let next = match self {
            Self::Collect => Self::Dodge,
            Self::Dodge => Self::Together,
            _ => Self::Complete,
        };
        next.place(run);
        if next == Self::Complete {
            run.flashes = [None; 2];
        }
        run.practice_cue = None;
        (next, event)
    }
}
