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
    StartFour(bool),
    Modes,
    Tour,

    FinishTour,
    Pause,
    Resume,
    Home,
    Settings,
    GameSettings,
    About,
    History,
    HistoryPage(usize),
    Updates,
    Github,
    #[cfg(target_os = "android")]
    Memory,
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
    GameSettings,
    About,
    History,
    Run,
    Pause,
    Results,
    Countdown,
    Guide(Lesson),
    Modes,
}
pub(crate) struct App {
    pub(crate) prefs: Preferences,
    pub(crate) run: Run,
    pub(crate) screen: Screen,
    pub(crate) screen_time: f64,
    path: PathBuf,
    pub(crate) history: Vec<String>,
    pub(crate) history_page: usize,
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
            history: Vec::new(),
            history_page: 0,
            save_error: false,
            seed,
        }
    }

    fn record_run(&mut self, outcome: &str) {
        use std::io::Write;
        let path = self.path.with_extension("runs");
        let result = (|| -> std::io::Result<()> {
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;
            writeln!(
                file,
                "{}{}   {}   {}   ·   {}",
                if self.run.cars.len() == 4 {
                    "4C · "
                } else {
                    ""
                },
                game::SPEED_LABELS[self.run.start_level],
                if self.run.practice {
                    "Practice"
                } else if self.prefs.rising {
                    "Rising"
                } else {
                    "Fixed"
                },
                self.run.score,
                outcome
            )
        })();
        self.save_error |= result.is_err();
    }

    #[cfg(any(target_os = "android", test))]
    pub(crate) fn checkpoint(&mut self) {
        if matches!(self.screen, Screen::Run | Screen::Countdown | Screen::Pause) {
            self.screen = Screen::Pause;
            self.screen_time = 0.;
            let path = self.path.with_extension("run-v1");
            let temp = path.with_extension("checkpoint-tmp");
            self.save_error |= (|| -> std::io::Result<()> {
                std::fs::create_dir_all(path.parent().unwrap())?;
                std::fs::write(&temp, serde_json::to_vec(&self.run)?)?;
                std::fs::rename(temp, path)
            })()
            .is_err();
        }
    }

    #[cfg(any(target_os = "android", test))]
    pub(crate) fn restore(&mut self) {
        let path = self.path.with_extension("run-v1");
        if let Some(run) = std::fs::read(path)
            .ok()
            .and_then(|raw| serde_json::from_slice::<Run>(&raw).ok())
        {
            if matches!(run.cars.len(), 2 | 4)
                && run.ended.is_none()
                && run.start_level < game::SPEEDS.len()
                && run
                    .items
                    .iter()
                    .all(|i| i.side < run.cars.len() && i.lane < 2)
            {
                self.run = run;
                self.screen = Screen::Pause;
            }
        }
    }

    fn clear_checkpoint(&self) {
        #[cfg(any(target_os = "android", test))]
        let _ = std::fs::remove_file(self.path.with_extension("run-v1"));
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
                    Screen::GameSettings
                } else {
                    Screen::Home
                };
                settings_changed = !self.prefs.toured;
                self.prefs.toured = true;
            }
            Modes => self.screen = Screen::Modes,
            Start(practice) | StartFour(practice) => {
                let four = matches!(action, StartFour(_))
                    || self.screen == Screen::Results && self.run.cars.len() == 4;
                if matches!(self.screen, Screen::Guide(_)) && !self.prefs.toured {
                    self.prefs.toured = true;
                    settings_changed = true;
                }
                self.seed = self.seed.wrapping_add(0x9e3779b97f4a7c15);
                self.run = Run::with_cars(&self.prefs, practice, self.seed, four);
                self.screen = Screen::Run;
            }
            Steer(side) => self.run.tap(side),
            Pause => self.screen = Screen::Pause,
            Resume => self.screen = Screen::Countdown,
            Home => {
                self.clear_checkpoint();
                if self.screen == Screen::Pause {
                    self.record_run("Quit");
                }
                self.screen = Screen::Home;
            }
            History => {
                self.history = match std::fs::read_to_string(self.path.with_extension("runs")) {
                    Ok(text) => text.lines().rev().map(str::to_owned).collect(),
                    Err(e) => {
                        self.save_error |= e.kind() != std::io::ErrorKind::NotFound;
                        Vec::new()
                    }
                };
                self.history_page = 0;
                self.screen = Screen::History;
            }
            HistoryPage(page) => {
                self.history_page = page.min(self.history.len().saturating_sub(1) / 10)
            }
            #[cfg(target_os = "android")]
            Memory => platform::show_memory(),
            #[cfg(target_os = "android")]
            Updates => platform::check_updates(),
            GameSettings => self.screen = Screen::GameSettings,
            About => self.screen = Screen::About,
            Github => platform::open_project(false),
            #[cfg(not(target_os = "android"))]
            Updates => platform::open_project(true),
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
                self.clear_checkpoint();
                self.screen = Screen::Results;
                self.screen_time = 0.;
                let record = if self.run.cars.len() == 4 {
                    let index = self.prefs.index(self.run.start_level);
                    let best = &mut self.prefs.four_best[index];
                    let improved = !self.run.practice && self.run.score > *best;
                    if improved {
                        *best = self.run.score;
                    }
                    improved
                } else {
                    self.prefs.record(self.run.score, self.run.practice)
                };
                if record {
                    self.save();
                }
                self.record_run(match self.run.ended {
                    Some(game::Mistake::Crash) => "Crash",
                    _ => "Miss",
                });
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
    fn four_zones_steer_independently_and_keep_their_own_record() {
        let mut app = test_app("four");
        app.act(Action::StartFour(false));
        for (side, x) in [60., 150., 240., 330.].into_iter().enumerate() {
            let action = crate::ui::hit(&app, macroquad::prelude::vec2(x, 450.)).unwrap();
            assert!(action == Action::Steer(side));
        }
        app.act(Action::Steer(2));
        app.advance(STEP, &mut 0.);
        assert!(app.run.cars[2].x > 0.);
        assert_eq!(app.run.cars[0].x, 0.);
        app.run.score = 8;
        app.run.items.push(Item {
            side: 0,
            lane: 0,
            shape: Shape::Block,
            y: CAR_Y,
        });
        app.advance(STEP, &mut 0.);
        let saved = Preferences::read(&app.path);
        assert_eq!(saved.four_best[saved.index(saved.level)], 8);
        assert_eq!(saved.best(), 0);
        let mut reopened = App::new(app.path.clone(), 42);
        reopened.act(Action::History);
        assert!(reopened.history[0].starts_with("4C"));
        assert!(reopened.history[0].contains("8   ·   Crash"));
        app.screen_time = 1.;
        app.act(Action::Start(false));
        assert_eq!(app.run.cars.len(), 4);
        fs::remove_file(app.path.with_extension("runs")).unwrap();
        fs::remove_file(app.path).unwrap();
    }

    #[test]
    fn checkpoint_restores_four_cars_and_record_progress() {
        let mut app = test_app("checkpoint");
        app.act(Action::StartFour(false));
        app.act(Action::Steer(2));
        app.run.score = 7;
        app.advance(STEP, &mut 0.);
        app.checkpoint();
        let mut restored = App::new(app.path.clone(), 100);
        restored.restore();
        assert_eq!(restored.screen, Screen::Pause);
        assert_eq!(restored.run.record_tick, Some(1));
        assert_eq!(
            serde_json::to_value(&restored.run).unwrap(),
            serde_json::to_value(&app.run).unwrap()
        );
        restored.clear_checkpoint();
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
        let mut reopened = App::new(app.path.clone(), 42);
        reopened.act(Action::History);
        assert_eq!(reopened.history.len(), 1);
        assert!(reopened.history[0].contains("5   ·   Crash"));
        fs::remove_file(app.path.with_extension("runs")).unwrap();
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
        assert_eq!(app.screen, Screen::GameSettings);
        fs::remove_file(app.path).unwrap();
    }
}
