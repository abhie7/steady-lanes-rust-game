//! Navigation, persistence and coordination between rendering and simulation.
use crate::{
    game::{self, Lesson, Run, STEP},
    platform,
    storage::Preferences,
};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Action {
    Start(bool),
    Tour,

    FinishTour,
    Pause,
    Resume,
    Home,
    Settings,
    Speed(usize),
    Rising(bool),
    Theme(usize),
    Sound,
    Haptics,
    Reduce,
    Steer(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Screen {
    Home,
    Settings,
    Run,
    Pause,
    Results,
    Countdown,
    Guide(Lesson),
}
pub(crate) struct App {
    pub(crate) prefs: Preferences,
    pub(crate) run: Run,
    pub(crate) screen: Screen,
    pub(crate) screen_time: f64,
    path: PathBuf,
    pub(crate) save_error: bool,
    seed: u64,
    replaying_tour: bool,
}

pub(crate) const RESULTS_GUARD: f64 = 0.55;

impl App {
    pub(crate) fn new(path: PathBuf, seed: u64) -> Self {
        let prefs = Preferences::read(&path);
        Self {
            run: if prefs.toured {
                Run::new(&prefs, false, seed)
            } else {
                Lesson::begin()
            },
            screen: if prefs.toured {
                Screen::Home
            } else {
                Screen::Guide(Lesson::Collect)
            },
            replaying_tour: false,
            prefs,
            screen_time: 0.,
            path,
            save_error: false,
            seed,
        }
    }

    fn save(&mut self) {
        self.save_error = self.prefs.save(&self.path).is_err();
    }

    pub(crate) fn act(&mut self, action: Action) {
        use Action::*;
        if self.results_locked() {
            return;
        }
        let previous = self.screen;
        let mut settings_changed = false;
        match action {
            Tour => {
                self.replaying_tour = true;
                self.run = Lesson::begin();
                self.screen = Screen::Guide(Lesson::Collect);
            }
            FinishTour => {
                self.screen = if self.replaying_tour {
                    Screen::Settings
                } else {
                    Screen::Home
                };
                settings_changed = !self.prefs.toured;
                self.prefs.toured = true;
            }
            Start(practice) => {
                if matches!(self.screen, Screen::Guide(_)) && !self.prefs.toured {
                    self.prefs.toured = true;
                    settings_changed = true;
                }
                self.seed = self.seed.wrapping_add(0x9e3779b97f4a7c15);
                self.run = Run::new(&self.prefs, practice, self.seed);
                self.screen = Screen::Run;
            }
            Steer(side) => self.run.tap(side),
            Pause => self.screen = Screen::Pause,
            Resume => self.screen = Screen::Countdown,
            Home => self.screen = Screen::Home,
            Settings => self.screen = Screen::Settings,
            Speed(level) if level == self.prefs.level => return,
            Rising(on) if on == self.prefs.rising => return,
            Theme(index) if index == self.prefs.theme => return,
            Speed(level) => {
                self.prefs.level = level;
                settings_changed = true;
            }
            Rising(on) => {
                self.prefs.rising = on;
                settings_changed = true;
            }
            Theme(index) => {
                self.prefs.theme = index;
                platform::theme_icon(index);
                settings_changed = true;
            }
            Sound => {
                self.prefs.sound = !self.prefs.sound;
                settings_changed = true;
            }
            Haptics => {
                self.prefs.haptics = !self.prefs.haptics;
                settings_changed = true;
                if self.prefs.haptics {
                    platform::pulse();
                }
            }
            Reduce => {
                self.prefs.reduced_motion = !self.prefs.reduced_motion;
                settings_changed = true;
            }
        }
        if previous != self.screen {
            self.screen_time = 0.;
        }
        if settings_changed {
            self.save();
        }
    }

    pub(crate) fn results_locked(&self) -> bool {
        self.screen == Screen::Results && self.screen_time < RESULTS_GUARD
    }

    pub(crate) fn advance(&mut self, dt: f64, lag: &mut f64) -> game::Feedback {
        let mut result = game::Feedback::default();
        self.screen_time += dt.min(0.1);
        if self.screen == Screen::Countdown && self.screen_time >= 3. - 1e-8 {
            self.screen = Screen::Run;
            self.screen_time = 0.;
            return result;
        }
        if let Screen::Guide(mut lesson) = self.screen {
            *lag += dt.min(0.1);
            while *lag >= STEP {
                *lag -= STEP;
                let (next, event) = lesson.tick(&mut self.run);
                result.pickups += event.pickups;
                result.mistake = result.mistake.or(event.mistake);
                if next != lesson {
                    self.screen_time = 0.;
                }
                lesson = next;
            }
            self.screen = Screen::Guide(lesson);
            return result;
        }
        if self.screen != Screen::Run {
            if !matches!(self.screen, Screen::Pause | Screen::Countdown) {
                *lag = 0.;
            }
            return result;
        }
        *lag += dt.min(0.1);
        while *lag >= STEP {
            *lag -= STEP;
            let event = self.run.step();
            result.pickups += event.pickups;
            result.mistake = result.mistake.or(event.mistake);
            if self.run.ended.is_some() {
                self.screen = Screen::Results;
                self.screen_time = 0.;
                if self.prefs.record(self.run.score, self.run.practice) {
                    self.save();
                }
                *lag = 0.;
                break;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Item, Shape, CAR_Y};
    use std::fs;

    fn test_app(name: &str) -> App {
        let path =
            std::env::temp_dir().join(format!("steady-lanes-{}-{name}.txt", std::process::id()));
        App::new(path, 42)
    }

    #[test]
    fn pause_discards_background_time() {
        let mut app = test_app("pause");
        let mut lag = 0.;
        app.act(Action::Start(false));
        app.advance(0.055, &mut lag);
        let fraction = lag;
        let ticks = app.run.ticks;
        app.act(Action::Pause);
        app.advance(600., &mut lag);
        assert_eq!(ticks, app.run.ticks);
        app.act(Action::Resume);
        assert_eq!(app.screen, Screen::Countdown);
        for _ in 0..179 {
            app.advance(1. / 60., &mut lag);
        }
        assert_eq!(app.screen, Screen::Countdown);
        assert_eq!(ticks, app.run.ticks);
        app.advance(1. / 60., &mut lag);
        assert_eq!(app.screen, Screen::Run);
        assert_eq!(lag, fraction);
        app.advance(STEP, &mut lag);
        assert_eq!(ticks + 1, app.run.ticks);
    }

    #[test]
    fn retry_and_relaunch_preserve_settings_and_best() {
        let mut app = test_app("save");
        app.act(Action::Speed(7));
        app.act(Action::Rising(true));
        app.act(Action::Theme(4));
        app.act(Action::Start(false));
        app.run.score = 5;
        app.run.items.push(Item {
            side: 0,
            lane: 0,
            shape: Shape::Block,
            y: CAR_Y,
        });
        app.advance(STEP, &mut 0.);
        assert_eq!(app.screen, Screen::Results);
        for _ in 0..5 {
            app.advance(0.1, &mut 0.);
        }
        app.act(Action::Start(false));
        assert_eq!(app.screen, Screen::Results);
        app.advance(0.06, &mut 0.);
        app.act(Action::Start(false));
        assert_eq!(app.run.score, 0);
        assert_eq!(app.run.start_level, 7);
        let saved = Preferences::read(&app.path);
        assert_eq!(saved, app.prefs);
        assert_eq!(saved.best(), 5);
        fs::remove_file(app.path).unwrap();
    }

    #[test]
    fn refresh_rate_does_not_change_the_course() {
        let simulate = |fps: u32| {
            let mut app = test_app("refresh");
            app.act(Action::Start(true));
            let mut lag = 0.;
            for _ in 0..fps * 30 {
                app.advance(1. / fps as f64, &mut lag);
            }
            (app.run.ticks, app.run.score, app.run.items[0].y)
        };
        assert_eq!(simulate(60), simulate(120));
        assert_eq!(simulate(30), simulate(120));
    }

    #[test]
    fn tour_runs_once_and_can_be_replayed() {
        let mut app = test_app("guide");
        assert_eq!(app.screen, Screen::Guide(Lesson::Collect));
        let step = |app: &mut App, count| {
            for _ in 0..count {
                app.advance(STEP, &mut 0.);
            }
        };
        step(&mut app, 600);
        assert!(Lesson::Collect.waiting(&app.run));
        app.act(Action::Steer(0));
        step(&mut app, 400);
        assert!(Lesson::Dodge.waiting(&app.run));
        app.act(Action::Steer(1));
        step(&mut app, 200);
        assert_eq!(app.screen, Screen::Guide(Lesson::Together));
        step(&mut app, 300);
        assert_eq!(app.screen, Screen::Guide(Lesson::Together));
        app.act(Action::Steer(0));
        app.act(Action::Steer(1));
        step(&mut app, 270);
        assert_eq!(app.screen, Screen::Guide(Lesson::Complete));
        assert_eq!(app.run.score, 3);
        assert_eq!(app.prefs.best(), 0);
        app.act(Action::FinishTour);
        assert_eq!(app.screen, Screen::Home);
        assert_eq!(App::new(app.path.clone(), 7).screen, Screen::Home);
        app.act(Action::Tour);
        app.act(Action::FinishTour);
        assert_eq!(app.screen, Screen::Settings);
        fs::remove_file(app.path).unwrap();
    }
}
