use super::*;
use crate::app::Action;
use crate::{
    game::{Lesson, Mistake, Shape, LAST_SPEED, SPEED_LABELS},
    storage::Preferences,
};
use Action::*;

pub(super) const PLAY: Rect = Rect::new(24., 626., 342., 56.);
pub(super) const SECOND: Rect = Rect::new(24., 695., 342., 53.);
const MODE: Rect = Rect::new(24., 537., 342., 49.);
const OPTIONS: Rect = Rect::new(316., 27., 54., 54.);
const BACK: Rect = Rect::new(18., 27., 54., 54.);
pub(super) const EXIT: Rect = Rect::new(49., 425., 104., 54.);
const CONTINUE: Rect = Rect::new(165., 425., 176., 54.);
const SLIDER: Rect = Rect::new(24., 433., 342., 70.);
const FIRST_STOP: f32 = 41.;
const STOP_STEP: f32 = 308. / LAST_SPEED as f32;
const GUIDE_SKIP: Rect = Rect::new(291., 28., 77., 50.);
const TOUR_ROW: Rect = Rect::new(24., 638., 165., 45.);

const TABS: [(Screen, Action, &str); 4] = [
    (Screen::Settings, Settings, "General"),
    (Screen::GameSettings, GameSettings, "Game"),
    (Screen::Modes, Modes, "Modes"),
    (Screen::About, About, "About"),
];
fn tab(i: usize) -> Rect {
    Rect::new(24. + 86. * i as f32, 92., 83., 66.)
}
fn about_row(i: usize) -> Rect {
    Rect::new(24., 426. + 56. * i as f32, 342., 52.)
}
const PREV: Rect = Rect::new(24., 638., 165., 45.);
const NEXT: Rect = Rect::new(202., 638., 164., 45.);
pub(super) fn buttons(screen: Screen) -> [Rect; 2] {
    if matches!(screen, Screen::Pause | Screen::Results) {
        [CONTINUE, EXIT]
    } else {
        [PLAY, SECOND]
    }
}

pub fn slider_level(x: f32) -> usize {
    ((x - FIRST_STOP) / STOP_STEP)
        .round()
        .clamp(0., LAST_SPEED as f32) as usize
}

pub fn on_slider(point: Vec2) -> bool {
    SLIDER.contains(point)
}

fn swatch(i: usize) -> Rect {
    Rect::new(
        24. + 176. * (i % 2) as f32,
        233. + 87. * (i / 2) as f32,
        166.,
        77.,
    )
}
fn option(i: usize) -> Rect {
    Rect::new(24., 213. + 58. * i as f32, 342., 58.)
}

pub fn hit(app: &App, point: Vec2) -> Option<Action> {
    let inside = |r: Rect| r.contains(point);
    if TABS.iter().any(|(screen, _, _)| *screen == app.screen) {
        if inside(BACK) {
            return Some(Home);
        }
        for (i, (_, action, _)) in TABS.iter().enumerate() {
            if inside(tab(i)) {
                return Some(*action);
            }
        }
    }
    match app.screen {
        Screen::Guide(stage) => {
            if stage == Lesson::Complete && inside(PLAY) {
                return Some(Start(true));
            }
            if stage != Lesson::Complete && inside(GUIDE_SKIP)
                || stage == Lesson::Complete && inside(SECOND)
            {
                return Some(FinishTour);
            }
            if stage != Lesson::Complete && point.y >= 105. {
                return Some(Steer(usize::from(point.x >= CENTER)));
            }
        }
        Screen::Home => {
            if inside(PLAY) {
                return Some(Start(false));
            }
            if inside(SECOND) {
                return Some(Start(true));
            }
            if inside(OPTIONS) {
                return Some(Settings);
            }
            if inside(MODE) {
                return Some(Rising(point.x > CENTER));
            }
            return on_slider(point).then(|| Speed(slider_level(point.x)));
        }
        Screen::History => {
            if inside(BACK) || inside(SECOND) {
                return Some(GameSettings);
            }
            if inside(PREV) && app.history_page > 0 {
                return Some(HistoryPage(app.history_page - 1));
            }
            if inside(NEXT) && (app.history_page + 1) * 10 < app.history.len() {
                return Some(HistoryPage(app.history_page + 1));
            }
        }
        Screen::Modes => {
            if inside(BACK) {
                return Some(Home);
            }
            if inside(PLAY) {
                return Some(StartFour(false));
            }
            if inside(SECOND) {
                return Some(StartFour(true));
            }
            if inside(MODE) {
                return Some(Rising(point.x > CENTER));
            }
            return on_slider(point).then(|| Speed(slider_level(point.x)));
        }
        Screen::About => {
            if inside(about_row(0)) {
                return Some(Github);
            }
            if inside(about_row(1)) {
                return Some(Updates);
            }
            #[cfg(target_os = "android")]
            if inside(about_row(2)) {
                return Some(Memory);
            }
        }
        Screen::GameSettings => {
            if inside(NEXT) {
                return Some(History);
            }
            if inside(TOUR_ROW) {
                return Some(Tour);
            }
            for i in 0..6 {
                if inside(swatch(i)) {
                    return Some(Action::Theme(i));
                }
            }
        }
        Screen::Settings => {
            if inside(MODE) {
                return Some(Rising(point.x > CENTER));
            }
            if on_slider(point) {
                return Some(Speed(slider_level(point.x)));
            }
            for (i, a) in [Sound, Haptics, Reduce].into_iter().enumerate() {
                if inside(option(i)) {
                    return Some(a);
                }
            }
        }
        Screen::Run => {
            return Some(if inside(OPTIONS) {
                Pause
            } else {
                Steer(
                    (((point.x - 15.) / 360. * app.run.cars.len() as f32).floor() as usize)
                        .min(app.run.cars.len() - 1),
                )
            })
        }
        Screen::Countdown => return inside(OPTIONS).then_some(Pause),
        Screen::Pause | Screen::Results => {
            if app.results_locked() {
                return None;
            }
            if inside(CONTINUE) {
                return Some(if app.screen == Screen::Pause {
                    Resume
                } else {
                    Start(app.run.practice)
                });
            }
            if inside(EXIT) {
                return Some(Home);
            }
        }
    }
    None
}

impl Ui {
    fn mark(&self) {
        for (i, color) in self.theme.cars.into_iter().enumerate() {
            let x = 32. + i as f32 * 13.;
            draw_line(x, 68., x + 9., 46., 8., color);
        }
    }

    pub(super) fn home(&self, prefs: &Preferences, held: Option<Action>) {
        let t = self.theme;
        self.mark();
        let button = 46. - self.motion.pressure(Settings) * 3.;
        self.glass.surface(
            Rect::new(343. - button / 2., 54. - button / 2., button, button),
            t,
        );
        for (i, x) in [346., 339., 347.].iter().enumerate() {
            let y = 47. + i as f32 * 7.;
            draw_line(332., y, 354., y, 1.8, t.ink);
            draw_circle(*x, y, 3., t.ink);
        }
        self.label("Steady Lanes", CENTER, 99., 42., t.ink, true);
        self.label(
            "Two cars. One focus.",
            CENTER,
            137.,
            16.,
            t.tone(0.77),
            false,
        );
        self.showcase(0.);
        self.object(Shape::Circle, vec2(106., 341.), 14., t.cars[0], 0.);
        self.label("Collect", 149., 341., 14., t.tone(0.84), false);
        self.object(Shape::Block, vec2(226., 341.), 13., t.cars[1], 0.);
        self.label("Avoid", 264., 341., 14., t.tone(0.84), false);
        self.speed_controls(prefs, held);
        self.button(PLAY, "Play", true);
        self.button(SECOND, "Practice", false);
    }

    fn showcase(&self, offset: f32) {
        let t = self.theme;
        let time = self.motion.time;
        for i in 0..12 {
            let pos = (i as f32 * 14. + time * 21.).rem_euclid(168.);
            let fade = (pos.min(168. - pos) / 48.).min(1.);
            let line = Color {
                a: 0.22 * fade,
                ..t.ink
            };
            for x in [107., 283.] {
                draw_rectangle(x, offset + 163. + pos, 1.5, 7., line);
            }
            draw_rectangle(194., offset + 163. + pos, 2., 14., line);
        }
        let bob = (time * 1.65).sin() * 3.;
        for (side, (x, y, angle)) in [(146., 257. + bob, -0.06), (244., 224. - bob, 0.06)]
            .into_iter()
            .enumerate()
        {
            let y = y + offset;
            self.coupe(x, y, 95., side, angle);
            let phase = (time - side as f32 * 0.7).rem_euclid(5.2);
            let light = (1. - (phase - 1.).abs() * 3.5).max(0.);
            for dx in [-12., 12.] {
                let lamp = vec2(x + dx + angle * 41., y - 41. + dx * angle);
                if !self.reduced_motion && light > 0. {
                    self.glass
                        .halo(lamp - vec2(0., 6.), vec2(25., 35.), WHITE, 0.47 * light);
                    draw_line(
                        lamp.x - 4.,
                        lamp.y,
                        lamp.x + 4.,
                        lamp.y + 8. * angle,
                        2.5,
                        Color { a: light, ..WHITE },
                    );
                }
            }
        }
        self.object(
            Shape::Circle,
            vec2(66., offset + 209. + bob),
            24.,
            t.cars[0],
            0.,
        );
        self.object(
            Shape::Block,
            vec2(319., offset + 279. - bob),
            22.5,
            t.cars[1],
            time * 0.75,
        );
        self.object(
            Shape::Circle,
            vec2(319., offset + 183. + bob),
            24.,
            t.cars[1],
            0.,
        );
    }

    fn speed_controls(&self, prefs: &Preferences, held: Option<Action>) {
        let t = self.theme;
        let level = if let Some(Speed(i)) = held {
            i
        } else {
            prefs.level
        };
        self.label(
            if prefs.rising { "Start speed" } else { "Speed" },
            if prefs.rising { 74. } else { 51. },
            410.,
            17.,
            t.ink,
            true,
        );
        self.label(SPEED_LABELS[level], CENTER, 408., 29., t.ink, true);
        self.label("Best", 301., 410., 15., t.tone(0.76), false);
        self.label(&self.best_label, 344., 410., 16., t.ink, true);
        let x = FIRST_STOP + self.motion.slider * STOP_STEP;
        let y = 460.;
        let track = Rect::new(FIRST_STOP - 5., y - 5., 318., 10.);
        rounded(track, 5., t.tone(0.19));
        let fill = Rect::new(track.x, track.y, x - FIRST_STOP + 10., track.h);
        rounded(fill, 5., t.cars[1]);
        for i in 0..=LAST_SPEED {
            let stop = FIRST_STOP + i as f32 * STOP_STEP;
            draw_circle(
                stop,
                y,
                2.,
                if stop <= x {
                    t.accent_ink()
                } else {
                    t.tone(0.52)
                },
            );
        }
        let size = if self.reduced_motion {
            34.
        } else {
            34. + 4. * self.motion.pressure(Speed(level))
        };
        self.glass.lens(
            Rect::new(x - size / 2., y - size / 2., size, size),
            size / 2.,
            mix(t.tone(0.76), WHITE, t.light),
            t,
            1.,
            Some((fill, t.cars[1])),
        );
        self.label(SPEED_LABELS[0], 42., 494., 14., t.tone(0.68), false);
        self.label(
            SPEED_LABELS[LAST_SPEED],
            347.,
            494.,
            14.,
            t.tone(0.68),
            false,
        );
        // One lens moves along a quiet track. Fixed and Rising share the same hit geometry.
        let track = mix(t.tone(0.055), t.tone(0.09), t.light);
        rounded(MODE, MODE.h * 0.5, track);
        let stretch = 20. * self.motion.mode * (1. - self.motion.mode);
        let x = MODE.x + 3. + self.motion.mode * 168. - stretch;
        let highlight = mix(t.tone(0.15), WHITE, t.light);
        self.glass.lens(
            Rect::new(x, MODE.y + 3., 168. + 2. * stretch, 43.),
            21.5,
            Color {
                a: 0.74,
                ..highlight
            },
            t,
            1.,
            None,
        );
        for (i, label) in ["Fixed", "Rising"].iter().enumerate() {
            let weight = 1. - (i as f32 - self.motion.mode).abs();
            self.label(
                label,
                111. + 168. * i as f32,
                MODE.center().y,
                16.,
                t.tone(0.68 + 0.32 * weight),
                false,
            );
        }
    }

    pub(super) fn settings(&self, app: &App, held: Option<Action>) {
        let t = self.theme;
        self.glass.surface(Rect::new(23., 32., 44., 44.), t);
        draw_line(49., 46., 41., 54., 2.2, t.ink);
        draw_line(41., 54., 49., 62., 2.2, t.ink);
        self.label("Settings", CENTER, 54., 24., t.ink, true);
        for (i, (screen, _, name)) in TABS.iter().enumerate() {
            let rect = tab(i);
            let c = rect.center();
            let on = app.screen == *screen;
            let ink = if on { t.ink } else { t.tone(0.65) };
            if on {
                self.glass.surface(rect, t);
            }
            let x = c.x;
            let y = c.y - 9.;
            match i {
                0 => {
                    for (dy, dx) in [(-5., -4.), (5., 4.)] {
                        draw_line(x - 10., y + dy, x + 10., y + dy, 2., ink);
                        draw_circle(x + dx, y + dy, 3., ink);
                    }
                }
                1 => {
                    draw_circle_lines(x - 5., y - 3., 6., 2., ink);
                    draw_rectangle_lines(x + 1., y, 10., 10., 2., ink);
                }
                2 => {
                    rounded(Rect::new(x - 13., y - 7., 26., 14.), 6., ink);
                    let cut = t.background;
                    draw_line(x - 9., y, x - 3., y, 1.6, cut);
                    draw_line(x - 6., y - 3., x - 6., y + 3., 1.6, cut);
                    draw_circle(x + 6., y - 2., 1.6, cut);
                    draw_circle(x + 9., y + 1., 1.6, cut);
                }
                _ => {
                    draw_circle_lines(x, y, 9., 2., ink);
                    draw_circle(x, y - 4., 1.3, ink);
                    draw_line(x, y - 1., x, y + 5., 2., ink);
                }
            }
            self.label(name, x, c.y + 15., 14., ink, on);
        }
        let prefs = &app.prefs;
        if app.screen == Screen::Modes {
            self.modes(app, held);
            return;
        }
        if app.screen == Screen::About {
            self.left_label("Steady Lanes", 28., 216., 32., t.ink);
            self.left_label(
                concat!("Version ", env!("CARGO_PKG_VERSION"), " · Build 15"),
                28.,
                255.,
                16.,
                t.tone(0.75),
            );
            for (i, line) in [
                "An open-source arcade game for two thumbs.",
                "Built with Rust and Macroquad. Play offline,",
                "collect circles, and beat your own best.",
            ]
            .iter()
            .enumerate()
            {
                self.left_label(line, 28., 313. + 25. * i as f32, 16., t.ink);
            }
            for (i, label) in ["GitHub repository", "Check for updates", "Memory use"]
                .iter()
                .enumerate()
            {
                if i == 2 && !cfg!(target_os = "android") {
                    break;
                }
                let row = about_row(i);
                self.left_label(label, row.x + 4., row.center().y, 17., t.ink);
                self.label("›", 346., row.center().y, 22., t.tone(0.7), false);
                draw_line(28., row.y + row.h, 362., row.y + row.h, 1., t.tone(0.2));
            }
            self.left_label(
                "github.com/abhie7/steady-lanes-rust-game",
                28.,
                642.,
                15.,
                t.tone(0.75),
            );
            return;
        }
        if app.screen == Screen::GameSettings {
            self.label("Theme", 54., 201., 18., t.ink, true);
            for i in 0..6 {
                let candidate = theme::Theme::new(i);
                let amount = self.motion.themes[i];
                let pressure = self.motion.pressure(Action::Theme(i));
                let inset = if self.reduced_motion {
                    0.
                } else {
                    pressure * 2. - amount * 1.5
                };
                let mut r = swatch(i);
                r = Rect::new(r.x + inset, r.y + inset, r.w - inset * 2., r.h - inset * 2.);
                let fill = mix(
                    t.surface(),
                    Color {
                        a: 0.52,
                        ..mix(t.tone(0.13), t.cars[1], 0.38)
                    },
                    amount,
                );
                self.glass.lens(r, 22., fill, t, 0.85 + amount * 0.15, None);
                let cx = r.center().x;
                let cy = r.center().y - 12.;
                let sample = Rect::new(cx - 35., cy - 13., 70., 26.);
                self.glass
                    .lens(sample, 13., candidate.background, candidate, 0.65, None);
                self.object(
                    Shape::Circle,
                    vec2(cx - 12., cy),
                    14.,
                    candidate.cars[0],
                    0.,
                );
                self.object(Shape::Block, vec2(cx + 12., cy), 13., candidate.cars[1], 0.);
                if prefs.theme == i {
                    let center = vec2(r.x + r.w - 19., r.y + 18.);
                    let radius = if prefs.reduced_motion {
                        9.
                    } else {
                        6. + 3. * amount
                    };
                    draw_circle(center.x, center.y, radius, t.cars[1]);
                    let color = t.accent_ink();
                    draw_line(
                        center.x - 4.,
                        center.y,
                        center.x - 1.,
                        center.y + 3.,
                        1.7,
                        color,
                    );
                    draw_line(
                        center.x - 1.,
                        center.y + 3.,
                        center.x + 4.,
                        center.y - 3.,
                        1.7,
                        color,
                    );
                }
                self.label(
                    candidate.name,
                    r.center().x,
                    r.center().y + 17.,
                    15.,
                    t.ink,
                    prefs.theme == i,
                );
            }
            self.glass.surface(TOUR_ROW, t);
            self.label(
                "Replay tour",
                TOUR_ROW.center().x,
                TOUR_ROW.center().y,
                16.,
                t.ink,
                false,
            );
            self.glass.surface(NEXT, t);
            self.label(
                "Run history",
                NEXT.center().x,
                NEXT.center().y,
                16.,
                t.ink,
                false,
            );
            return;
        }
        self.label("Preferences", 78., 193., 18., t.ink, true);
        self.glass.lens(
            Rect::new(24., 213., 342., 174.),
            24.,
            t.surface(),
            t,
            0.72,
            None,
        );
        for (i, label) in ["Sound", "Haptics", "Reduced motion"]
            .into_iter()
            .enumerate()
        {
            let r = option(i);
            if i > 0 {
                draw_rectangle(r.x + 18., r.y, r.w - 36., 1., Color { a: 0.13, ..t.ink });
            }
            self.left_label(label, 44., r.center().y, 16., t.ink);
            let position = self.motion.switches[i];
            let track = Rect::new(289., r.center().y - 14., 55., 28.);
            let color = mix(t.tone(0.23), Color::from_hex(0x34BE60), position);
            rounded(track, 14., color);
            let pressure = self.motion.pressure([Sound, Haptics, Reduce][i]);
            let width = if prefs.reduced_motion {
                38.
            } else {
                38. + pressure * 5. + 12. * position * (1. - position)
            };
            let thumb = Rect::new(
                303. + 27. * position - width / 2.,
                r.center().y - 17.,
                width,
                34.,
            );
            self.glass.lens(
                thumb,
                17.,
                Color::from_hex(0xE9EFF7),
                t,
                1.,
                Some((track, color)),
            );
        }
        self.speed_controls(prefs, held);
    }

    pub(super) fn modes(&self, app: &App, held: Option<Action>) {
        let t = self.theme;

        self.label("Four cars", CENTER, 200., 32., t.ink, true);
        self.label(
            "The normal game, but on steroids.",
            CENTER,
            239.,
            18.,
            t.ink,
            false,
        );
        for side in 0..4 {
            self.coupe(96. + side as f32 * 66., 294., 58., side, 0.);
        }
        self.label(
            "Four tap zones. Two per thumb.",
            CENTER,
            351.,
            17.,
            t.ink,
            false,
        );
        self.speed_controls(&app.prefs, held);
        self.button(PLAY, "Start scored run", true);
        self.button(SECOND, "Practice four cars", false);
    }

    pub(super) fn history(&self, app: &App) {
        let t = self.theme;
        self.button(BACK, "‹", false);
        self.label("Run history", CENTER, 54., 24., t.ink, true);
        if app.history.is_empty() {
            self.label(
                "Your runs will appear here",
                CENTER,
                330.,
                18.,
                t.ink,
                false,
            );
        }
        for (i, row) in app
            .history
            .iter()
            .skip(app.history_page * 10)
            .take(10)
            .enumerate()
        {
            let y = 120. + i as f32 * 48.;
            self.left_label(
                &format!("#{}", app.history.len() - app.history_page * 10 - i),
                30.,
                y,
                15.,
                t.tone(0.7),
            );
            self.left_label(row, 102., y, 17., t.ink);
        }
        if app.history_page > 0 {
            self.button(PREV, "Newer", false);
        }
        if (app.history_page + 1) * 10 < app.history.len() {
            self.button(NEXT, "Older", false);
        }
        self.button(SECOND, "Done", true);
    }

    pub(super) fn pause(&self, app: &App) {
        let t = self.theme;
        if app.screen == Screen::Countdown {
            let beat = app.screen_time as usize;
            let phase = app.screen_time.fract() as f32;
            let pulse = if self.reduced_motion {
                0.
            } else {
                (1. - phase).powi(4)
            };
            self.glass.lens(
                Rect::new(140., 278., 110., 110.),
                55.,
                Color {
                    a: 0.94,
                    ..t.tone(0.08)
                },
                t,
                1.,
                None,
            );
            self.label(
                ["1", "2", "3"][beat.min(2)],
                CENTER,
                330. - pulse * 5.,
                54.,
                t.ink,
                true,
            );
            for i in 0..3 {
                draw_circle(
                    CENTER + (i as f32 - 1.) * 13.,
                    367.,
                    3.,
                    if i <= beat { t.cars[1] } else { t.tone(0.3) },
                );
            }
            return;
        }
        draw_rectangle(
            -self.origin.x / self.scale,
            -self.origin.y / self.scale,
            screen_width() / self.scale,
            screen_height() / self.scale,
            Color {
                a: 0.69,
                ..t.background
            },
        );
        let slide = self.motion.entrance * 10.;
        self.glass.lens(
            Rect::new(23., 232., 344., 275.),
            31.,
            Color {
                a: 0.91,
                ..t.tone(0.055)
            },
            t,
            1.,
            None,
        );
        for (i, c) in t.cars.into_iter().enumerate() {
            rounded(
                Rect::new(184. + 14. * i as f32, 259. + slide, 8., 25.),
                4.,
                c,
            );
        }
        self.label("Paused", CENTER, 320. + slide, 36., t.ink, true);
        self.stats(app, 376.);
        self.button(CONTINUE, "Resume", true);
        self.button(EXIT, "Home", false);
    }

    fn stats(&self, app: &App, y: f32) {
        let t = self.theme;
        let paused = app.screen == Screen::Pause;
        let speed = if app.run.rising {
            &self.speed_label
        } else {
            SPEED_LABELS[app.run.start_level]
        };
        let mode = if app.run.rising { "Rising" } else { "Fixed" };
        draw_rectangle(CENTER - 0.5, y - 18., 1., 36., t.tone(0.21));
        for (x, label, value) in [
            (
                122.,
                if paused {
                    if app.run.practice {
                        "Practice"
                    } else {
                        "Score"
                    }
                } else {
                    "Best"
                },
                if paused {
                    self.score.as_str()
                } else {
                    self.best_label.as_str()
                },
            ),
            (268., mode, speed),
        ] {
            self.label(label, x, y - 13., 14., t.tone(0.7), false);
            self.label(value, x, y + 11., 20., t.ink, true);
        }
    }

    pub(super) fn results(&self, app: &App) {
        let t = self.theme;
        self.glass.lens(
            Rect::new(23., 193., 344., 312.),
            31.,
            Color {
                a: 0.88,
                ..t.tone(0.06)
            },
            t,
            1.,
            None,
        );
        let record = app.run.record_tick.is_some();
        if record && !self.reduced_motion && app.screen_time < 1.5 {
            let time = app.screen_time as f32;
            for i in 0..14 {
                let direction = if i % 2 == 0 { 1. } else { -1. };
                let x = CENTER + direction * (130. - time * (20. + (i * 17 % 100) as f32));
                let y = 257. - time * (110. + (i * 31 % 155) as f32) + 145. * time * time;
                let mut color = t.cars[i % 4];
                color.a = (1.5 - time).min(1.);
                draw_rectangle(x, y, 3., 5., color);
            }
        }
        self.label(
            if record {
                "New personal best!"
            } else {
                "Run over"
            },
            CENTER,
            240.,
            32.,
            t.ink,
            true,
        );
        self.label(
            match app.run.ended {
                Some(Mistake::Miss) => "Missed a circle",
                _ => "Hit a square",
            },
            CENTER,
            281.,
            17.,
            t.tone(0.82),
            false,
        );
        if record {
            for (x, value, label) in [
                (120., &self.best_label, "Previous best"),
                (270., &self.score, "New best"),
            ] {
                self.label(value, x, 343., 38., t.ink, true);
                self.label(label, x, 387., 15., t.tone(0.82), false);
            }
        } else {
            self.label(&self.score, CENTER, 343., 52., t.ink, true);
            self.label("Circles collected", CENTER, 392., 15., t.ink, false);
        }
        self.button(EXIT, "Home", false);
        self.button(CONTINUE, "Retry", true);
    }

    fn thumb(&self, at: Vec2, mirror: bool) {
        let dir = if mirror { -1. } else { 1. };
        let skin = Color::from_hex(0xffcfad);
        let cuff = Color::from_hex(0x566381);
        rounded(Rect::new(at.x - 6., at.y + 6., 14., 6.), 2.5, cuff);
        rounded(Rect::new(at.x - 8., at.y - 3., 18., 12.), 5., skin);
        draw_line(
            at.x - 4. * dir,
            at.y + 1.,
            at.x - 8. * dir,
            at.y - 8.,
            6.,
            skin,
        );
        draw_circle(at.x - 8. * dir, at.y - 8., 3., skin);
        draw_circle(at.x - 8. * dir, at.y - 8.5, 1.6, Color::from_hex(0xffeadb));
        for x in [-2., 4.] {
            draw_circle(at.x + x, at.y + 2., 1., Color::from_hex(0x694a50));
        }
    }

    pub(super) fn guide(&self, stage: Lesson, app: &App) {
        let t = self.theme;
        let (title, tip, side) = match stage {
            Lesson::Collect => ("Catch the circle", "Tap left to switch lanes", Some(0)),
            Lesson::Dodge => ("Dodge the square", "Tap right to switch lanes", Some(1)),
            Lesson::Together => (
                "Catch both circles",
                "Switch both cars before the circles pass",
                None,
            ),
            Lesson::Complete => (
                "Ready to drive",
                "Practice keeps going when you miss.",
                None,
            ),
        };
        self.left_label("Driving lesson", 26., 55., 18., t.ink);
        if stage != Lesson::Complete {
            self.glass.surface(GUIDE_SKIP, t);
            self.label("Skip", GUIDE_SKIP.center().x, 53., 16., t.ink, false);
        }
        self.glass.lens(
            Rect::new(24., 121., 342., 101.),
            22.,
            Color {
                a: 0.93,
                ..t.tone(0.06)
            },
            t,
            0.8,
            None,
        );
        self.label(title, CENTER, 156., 25., t.ink, true);
        let aligned = stage != Lesson::Complete
            && app
                .run
                .items
                .iter()
                .all(|item| Lesson::lined_up(&app.run.cars[item.side], item));
        self.label(
            if aligned { "Hold your lane" } else { tip },
            CENTER,
            193.,
            15.,
            t.tone(0.86),
            false,
        );
        if stage == Lesson::Complete {
            self.label(
                "Fixed holds your speed. Rising gets faster.",
                CENTER,
                316.,
                16.,
                t.ink,
                false,
            );
            self.label(
                "Use Pause to take a break.",
                CENTER,
                352.,
                16.,
                t.tone(0.8),
                false,
            );
            self.button(PLAY, "Try practice", true);
            self.button(SECOND, "Done", false);
            return;
        }
        for i in 0..2 {
            let x = if i == 0 { 105. } else { 285. };
            let active = side.is_none() || side == Some(i);
            let pressure = if stage.waiting(&app.run) && active && !self.reduced_motion {
                0.5 + 0.5 * (app.screen_time as f32 * 3.).sin()
            } else {
                0.
            };
            if active
                && app
                    .run
                    .items
                    .iter()
                    .any(|item| item.side == i && !Lesson::lined_up(&app.run.cars[i], item))
            {
                self.glass.lens(
                    Rect::new(x - 64., 680., 128., 44.),
                    22.,
                    Color {
                        a: 0.38 + 0.16 * pressure,
                        ..t.cars[i]
                    },
                    t,
                    0.9,
                    None,
                );
                self.thumb(vec2(x - 41., 700. - 2. * pressure), i == 1);
                self.label(
                    if i == 0 { "Tap left" } else { "Tap right" },
                    x + 10.,
                    702.,
                    16.,
                    t.ink,
                    true,
                );
            }
        }
        let hint = if app
            .run
            .practice_cue
            .is_some_and(|(tick, _)| app.run.ticks - tick < 180)
        {
            "Try again · follow the shapes"
        } else if stage == Lesson::Dodge {
            "Circle collected  +1"
        } else if stage == Lesson::Together {
            "Square avoided"
        } else {
            "One circle earns one point"
        };
        self.label(hint, CENTER, 752., 16., t.tone(0.78), false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slider_snaps_and_clamps() {
        let mut app = App::new(std::path::PathBuf::new(), 1);
        app.screen = Screen::Home;
        for i in 0..=LAST_SPEED {
            assert!(hit(&app, vec2(FIRST_STOP + i as f32 * STOP_STEP, 460.)) == Some(Speed(i)));
        }
        assert_eq!(slider_level(-50.), 0);
        assert_eq!(slider_level(800.), LAST_SPEED);
    }
    #[test]
    fn steering_does_not_restart() {
        let mut app = App::new(Default::default(), 1);
        app.act(Start(false));
        app.screen = Screen::Results;
        assert!(hit(&app, CONTINUE.center()).is_none());
        app.screen_time = 0.6;
        assert!(hit(&app, CONTINUE.center()) == Some(Start(false)));
        assert!(hit(&app, PLAY.center()).is_none());
        assert!(hit(&app, SECOND.center()).is_none());
        app.screen = Screen::Countdown;
        assert!(hit(&app, PLAY.center()).is_none());
        assert!(hit(&app, OPTIONS.center()) == Some(Pause));
    }
}
