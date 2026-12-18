use super::*;
use crate::app::Action;

#[derive(Default)]
pub(super) struct Motion {
    pub slider: f32,
    pub themes: [f32; 6],
    pub mode: f32,
    pub switches: [f32; 3],
    pub button_opacity: f32,
    pub buttons: [f32; 2],
    pub entrance: f32,
    pub time: f32,
    pub held: Option<Action>,
    pub press: f32,
    screen: Option<Screen>,
}

impl Motion {
    pub fn pressure(&self, action: Action) -> f32 {
        if self.held == Some(action) {
            self.press
        } else {
            0.
        }
    }

    pub fn update(&mut self, app: &App, held: Option<Action>, pointer: Vec2, dt: f32) {
        let prefs = &app.prefs;
        let changed = self.screen != Some(app.screen);
        self.screen = Some(app.screen);
        if matches!(app.screen, Screen::Run | Screen::Countdown) {
            return;
        }
        self.button_opacity = if app.results_locked() {
            if prefs.reduced_motion {
                0.45
            } else {
                0.45 + 0.55 * (app.screen_time / crate::app::RESULTS_GUARD).powi(3) as f32
            }
        } else {
            1.
        };
        if changed || held.is_some() && self.held != held {
            self.press = 0.;
            self.held = held;
        }
        let dt = dt.clamp(0., 0.05);
        // Frame-rate independent approach. Retarget from the current value on rapid taps.
        let blend = if changed || prefs.reduced_motion {
            1.
        } else {
            1. - (-20. * dt).exp()
        };
        let approach = |value: &mut f32, target: f32| {
            *value += (target - *value) * blend;
            if (*value - target).abs() < 0.001 {
                *value = target;
            }
        };
        approach(&mut self.press, held.is_some() as u8 as f32);
        if self.press == 0. {
            self.held = None;
        }
        let level = match held {
            Some(Action::Speed(i)) => i,
            _ => prefs.level,
        };
        approach(&mut self.slider, level as f32);
        for (i, amount) in self.themes.iter_mut().enumerate() {
            approach(amount, (prefs.theme == i) as u8 as f32);
        }
        approach(&mut self.mode, prefs.rising as u8 as f32);
        for (position, state) in
            self.switches
                .iter_mut()
                .zip([prefs.sound, prefs.haptics, prefs.reduced_motion])
        {
            approach(position, state as u8 as f32);
        }
        for (i, rect) in menus::buttons(app.screen).into_iter().enumerate() {
            let action = menus::hit(app, rect.center());
            let pressed = held.is_some() && held == action;
            let hover = rect.contains(pointer);
            approach(
                &mut self.buttons[i],
                if pressed {
                    -1.
                } else if hover {
                    0.48
                } else {
                    0.
                },
            );
        }
        if changed {
            self.entrance = 1.;
        }
        self.entrance *= (-17. * dt).exp();
        if self.entrance < 0.002 {
            self.entrance = 0.;
        }
        self.time += dt;
        if prefs.reduced_motion {
            self.entrance = 0.;
            self.time = 0.;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rapid_retargeting_and_reduced_motion() {
        let mut app = App::new(Default::default(), 1);
        let mut motion = Motion::default();
        let frame = 1. / 60.;
        motion.update(&app, None, Vec2::ZERO, frame);
        app.prefs.rising = true;
        app.prefs.level = 7;
        motion.update(&app, None, Vec2::ZERO, frame);
        let partial = motion.mode;
        assert!(partial > 0. && partial < 1.);
        assert!((motion.slider - (1. + 6. * partial)).abs() < 0.001);
        app.prefs.rising = false;
        motion.update(&app, None, Vec2::ZERO, frame);
        assert!(motion.mode > 0. && motion.mode < partial);
        app.prefs.reduced_motion = true;
        motion.update(&app, None, Vec2::ZERO, frame);
        assert_eq!(motion.mode, 0.);
        assert_eq!(motion.slider, 7.);
        assert_eq!(motion.entrance, 0.);
    }
}
