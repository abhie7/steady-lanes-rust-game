use crate::{
    app::Action,
    ui::{self, Ui},
    App, Screen,
};
use macroquad::{
    miniquad::{EventHandler, TouchPhase},
    prelude::*,
};

#[derive(Default)]
pub struct Input {
    events: Vec<(u64, TouchPhase, Vec2)>,
    button: Option<(u64, Action)>,
    interrupted: bool,
}

impl EventHandler for Input {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        if phase != TouchPhase::Moved || matches!(self.held_button(), Some(Action::Speed(_))) {
            self.events
                .push((id, phase, vec2(x, y) / miniquad::window::dpi_scale()));
        }
    }

    fn window_minimized_event(&mut self) {
        self.interrupted = true;
    }
}

impl Input {
    pub fn held_button(&self) -> Option<Action> {
        self.button.map(|(_, action)| action)
    }

    pub fn handle(&mut self, app: &mut App, ui: &Ui, subscriber: usize) {
        use Action::*;
        macroquad::input::utils::repeat_all_miniquad_input(self, subscriber);
        if std::mem::take(&mut self.interrupted) {
            self.events.clear();
            self.button = None;
            if matches!(app.screen, Screen::Run | Screen::Countdown) {
                app.act(Pause);
            }
            return;
        }
        let initial = app.screen;
        let mouse = mouse_position().into();
        if is_mouse_button_pressed(MouseButton::Left) {
            self.events.push((u64::MAX, TouchPhase::Started, mouse));
        }
        if is_mouse_button_down(MouseButton::Left) && matches!(self.held_button(), Some(Speed(_))) {
            self.events.push((u64::MAX, TouchPhase::Moved, mouse));
        }
        if is_mouse_button_released(MouseButton::Left) {
            self.events.push((u64::MAX, TouchPhase::Ended, mouse));
        }
        for (id, phase, xy) in self.events.drain(..) {
            let point = ui.point(xy);
            let hit = ui::hit(app, point);
            if matches!(self.button, Some((owner, Speed(_))) if owner == id)
                && matches!(phase, TouchPhase::Moved | TouchPhase::Ended)
            {
                let action = Speed(ui::slider_level(point.x));
                self.button = Some((id, action));
                if phase == TouchPhase::Ended {
                    self.button = None;
                    if ui::on_slider(point) {
                        app.act(action);
                    }
                }
                continue;
            }
            match phase {
                TouchPhase::Started => match hit {
                    // Menu buttons release inside their bounds. Steering always fires on contact.
                    Some(action @ (Steer(_) | Pause)) => app.act(action),
                    Some(action) if self.button.is_none() => self.button = Some((id, action)),
                    Some(_) => {}
                    None => {}
                },
                TouchPhase::Ended | TouchPhase::Cancelled => {
                    if let Some((owner, action)) = self.button {
                        if id == owner {
                            self.button = None;
                            if phase == TouchPhase::Ended && hit == Some(action) {
                                app.act(action);
                            }
                        }
                    }
                }
                _ => {}
            }
            if initial != app.screen {
                self.button = None;
                return;
            }
        }
        let enter = is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter);
        let escape = is_key_pressed(KeyCode::Escape);
        let left = is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A);
        let right = is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D);
        match app.screen {
            Screen::Guide(stage) => {
                if stage != crate::game::Lesson::Complete {
                    if left {
                        app.act(Steer(0));
                    }
                    if right {
                        app.act(Steer(1));
                    }
                } else if enter {
                    app.act(Start(true));
                }
                if escape {
                    app.act(FinishTour);
                }
            }
            Screen::Home => {
                if left {
                    app.act(Speed(app.prefs.level.saturating_sub(1)));
                }
                if right {
                    app.act(Speed((app.prefs.level + 1).min(crate::game::LAST_SPEED)));
                }
                if enter {
                    app.act(Start(false));
                } else if is_key_pressed(KeyCode::P) {
                    app.act(Start(true));
                }
            }
            Screen::Run => {
                if app.run.cars.len() == 4 {
                    for (side, key) in [KeyCode::A, KeyCode::S, KeyCode::K, KeyCode::L]
                        .into_iter()
                        .enumerate()
                    {
                        if is_key_pressed(key) {
                            app.act(Steer(side));
                        }
                    }
                } else {
                    if left {
                        app.act(Steer(0));
                    }
                    if right {
                        app.act(Steer(1));
                    }
                }
                if escape || enter {
                    app.act(Pause);
                }
            }
            Screen::Countdown => {
                if escape {
                    app.act(Pause);
                }
            }
            Screen::Pause => {
                if enter || escape {
                    app.act(Resume);
                }
            }
            Screen::Results => {
                if enter {
                    app.act(Start(app.run.practice));
                } else if escape {
                    app.act(Home);
                }
            }
            Screen::Modes => {
                if left {
                    app.act(Speed(app.prefs.level.saturating_sub(1)));
                }
                if right {
                    app.act(Speed((app.prefs.level + 1).min(crate::game::LAST_SPEED)));
                }
                if escape {
                    app.act(Home);
                }
                if enter {
                    app.act(StartFour(false));
                }
            }
            Screen::History => {
                if escape || enter {
                    app.act(GameSettings);
                }
            }
            Screen::GameSettings | Screen::About | Screen::Settings => {
                if enter || escape {
                    app.act(Home);
                }
            }
        }
        if initial != app.screen {
            self.button = None;
        }
    }
}
