mod glass;
mod menus;
mod motion;
mod road;
mod theme;

use crate::{App, Screen};
use macroquad::prelude::*;
use theme::{mix, Theme};
const CENTER: f32 = 195.;
pub struct Ui {
    font: Font,
    bold: Font,
    sprites: Texture2D,
    theme: Theme,
    glass: glass::Glass,
    motion: motion::Motion,
    score: String,
    score_value: u32,
    deaths: String,
    death_count: u32,
    speed_hundredths: u32,
    speed_label: String,
    best_label: String,
    best_value: u32,
    reduced_motion: bool,
    scale: f32,
    origin: Vec2,
}

impl Ui {
    pub fn new() -> Self {
        Self {
            font: load_ttf_font_from_bytes(include_bytes!(
                "../../assets/fonts/SpaceGrotesk-Medium.ttf"
            ))
            .expect("regular font"),
            bold: load_ttf_font_from_bytes(include_bytes!(
                "../../assets/fonts/SpaceGrotesk-Bold.ttf"
            ))
            .expect("bold font"),
            sprites: Texture2D::from_file_with_format(
                include_bytes!("../../assets/art/car.png"),
                Some(ImageFormat::Png),
            ),
            theme: Theme::new(0),
            glass: glass::Glass::new(),
            motion: motion::Motion::default(),
            score: String::from("0"),
            score_value: 0,
            deaths: "0".into(),
            death_count: 0,
            speed_hundredths: 0,
            speed_label: String::with_capacity(8),
            best_value: 0,
            best_label: String::from("0"),
            reduced_motion: false,
            scale: 0.,
            origin: Vec2::ZERO,
        }
    }

    pub fn layout(&mut self) {
        let size = vec2(screen_width(), screen_height());
        let design = vec2(390., 800.);
        let scale = (size / design).min_element().max(0.01);
        if scale != self.scale {
            self.scale = scale;
            // Prepare the changing digits before drawing. Growing the font atlas
            // mid-frame can invalidate a label already queued for the GPU.
            for (size, glyphs) in [
                (19., "0123456789.×PlayResumtry"),
                (29., "0123456789.×"),
                (38., "0123456789"),
                (35., "Run over"),
                (20., "0123456789.×"),
                (54., "123"),
            ] {
                measure_text(
                    glyphs,
                    Some(&self.bold),
                    (size * scale).round().max(1.) as u16,
                    1.,
                );
            }
            // Warm both font atlases before queuing the first settings frame.
            for (face, size, text) in [
                (&self.font, 14., "New bestBest"),
                (&self.font, 15., "Previous bestNew bestCircles collected"),
                (&self.bold, 32., "New personal best!Run over"),
                (&self.bold, 38., "0123456789"),
                (&self.bold, 52., "0123456789"),
                (&self.font, 17., "Missed a circleHit a square"),
                (&self.bold, 24., "Settings"),
                (&self.bold, 18., "ThemePreferences"),
                (&self.bold, 17., "Done"),
                (&self.bold, 19., "Done"),
                (&self.bold, 15., "MidnightPaperMintMonochromeSunsetOcean"),
                (&self.font, 15., "MidnightPaperMintMonochromeSunsetOcean"),
                (&self.font, 16., "Replay tourSoundHapticsReduced motion"),
            ] {
                measure_text(
                    text,
                    Some(face),
                    (size * self.scale).round().max(1.) as u16,
                    1.,
                );
            }
        }
        self.origin = (size - design * self.scale) * 0.5;
    }

    pub fn point(&self, p: Vec2) -> Vec2 {
        (p - self.origin) / self.scale
    }

    pub fn render(&mut self, app: &App, alpha: f32, held: Option<crate::app::Action>, dt: f32) {
        self.theme = Theme::new(app.prefs.theme);
        self.reduced_motion = app.prefs.reduced_motion;
        let pointer = if cfg!(any(target_os = "android", target_os = "ios")) {
            Vec2::NEG_ONE
        } else {
            self.point(mouse_position().into())
        };
        self.motion.update(app, held, pointer, dt);
        let speed = (app.run.multiplier() * 100.).floor() as u32;
        if speed != self.speed_hundredths {
            use std::fmt::Write;
            self.speed_hundredths = speed;
            self.speed_label.clear();
            let _ = write!(&mut self.speed_label, "{}.{:02}×", speed / 100, speed % 100);
        }
        if self.death_count != app.run.practice_deaths {
            self.death_count = app.run.practice_deaths;
            self.deaths = self.death_count.to_string();
        }
        if self.score_value != app.run.score {
            use std::fmt::Write;
            self.score_value = app.run.score;
            self.score.clear();
            let _ = write!(&mut self.score, "{}", self.score_value);
        }
        let best = if app.screen == Screen::Modes {
            let level = if let Some(crate::app::Action::Speed(i)) = held {
                i
            } else {
                app.prefs.level
            };
            app.prefs.four_best[app.prefs.index(level)]
        } else if matches!(
            app.screen,
            Screen::Run | Screen::Countdown | Screen::Results | Screen::Pause
        ) {
            app.run.previous_best
        } else if let Some(crate::app::Action::Speed(level)) = held {
            app.prefs.best_at(level)
        } else {
            app.prefs.best()
        };
        if self.best_value != best {
            self.best_value = best;
            self.best_label = self.best_value.to_string();
        }
        clear_background(self.theme.background);
        let view = Rect::new(
            -self.origin.x / self.scale,
            -self.origin.y / self.scale,
            screen_width() / self.scale,
            screen_height() / self.scale,
        );
        // A screen camera in macroquad 0.4.16 already flips the Y axis.
        let mut camera = Camera2D::from_display_rect(view);
        camera.zoom.y = camera.zoom.y.abs();
        let on_road = matches!(
            app.screen,
            Screen::Run | Screen::Pause | Screen::Countdown | Screen::Results | Screen::Guide(_)
        );
        if !on_road {
            camera.target.y -= self.motion.entrance * 7.;
        }
        set_camera(&camera);
        if !on_road {
            self.glass.background(self.theme);
        }
        match app.screen {
            Screen::Home => self.home(&app.prefs, held),
            Screen::History => self.history(app),
            Screen::Modes | Screen::GameSettings | Screen::About | Screen::Settings => {
                self.settings(app, held)
            }
            Screen::Run => self.road(&app.run, alpha, app.prefs.reduced_motion),
            Screen::Pause | Screen::Countdown => {
                self.road(&app.run, alpha, app.prefs.reduced_motion);
                self.pause(app);
            }
            Screen::Results => {
                self.road(&app.run, 1., app.prefs.reduced_motion);
                self.failure_marker(&app.run, app.screen_time as f32);
                self.results(app);
            }
            Screen::Guide(step) => {
                self.road_scene(&app.run, alpha, self.reduced_motion);
                self.guide(step, app);
            }
        }
        if app.save_error {
            self.label(
                "Could not save on this device",
                CENTER,
                776.,
                13.,
                self.theme.cars[0],
                true,
            );
        }
        set_default_camera();
    }

    fn label(&self, text: &str, x: f32, y: f32, size: f32, color: Color, bold: bool) {
        let font = if bold { &self.bold } else { &self.font };
        let font_size = (size.min(54.) * self.scale).round().max(1.) as u16;
        let font_scale = size / font_size as f32;
        let m = measure_text(text, Some(font), font_size, font_scale);
        draw_text_ex(
            text,
            x - m.width * 0.5,
            y + size * 0.34,
            TextParams {
                font: Some(font),
                font_size,
                font_scale,
                color,
                ..Default::default()
            },
        );
    }

    // tools/art.swift packs a tint mask and a neutral reflection side by side.
    // Both quads share a texture and can be batched with the rest of the road.
    fn glass_sprite(&self, mut source: Rect, at: Vec2, size: Vec2, color: Color, rotation: f32) {
        for tint in [
            color,
            Color {
                a: color.a,
                ..WHITE
            },
        ] {
            draw_texture_ex(
                &self.sprites,
                at.x - size.x / 2.,
                at.y - size.y / 2.,
                tint,
                DrawTextureParams {
                    source: Some(source),
                    dest_size: Some(size),
                    rotation,
                    ..Default::default()
                },
            );
            source.x += self.sprites.width() / 2.;
        }
    }

    fn coupe(&self, x: f32, y: f32, height: f32, side: usize, rotation: f32) {
        self.glass_sprite(
            Rect::new(0., 0., 208., 384.),
            vec2(x, y),
            vec2(height * 52. / 96., height),
            self.theme.cars[side],
            rotation,
        );
    }

    fn left_label(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        let font_size = (size.min(54.) * self.scale).round().max(1.) as u16;
        let font_scale = size / font_size as f32;
        draw_text_ex(
            text,
            x,
            y + size * 0.34,
            TextParams {
                font: Some(&self.font),
                font_size,
                font_scale,
                color,
                ..Default::default()
            },
        );
    }

    fn button(&self, mut rect: Rect, text: &str, primary: bool) {
        let t = self.theme;
        let effect = self.motion.buttons[usize::from(rect == menus::SECOND || rect == menus::EXIT)];
        if !self.reduced_motion {
            let grow = effect * 3.;
            rect = Rect::new(
                rect.x - grow,
                rect.y - grow * 0.36,
                rect.w + 2. * grow,
                rect.h + grow * 0.72,
            );
        }
        let mut fill = if primary { t.ink } else { t.surface() };
        fill = mix(
            fill,
            if primary { t.background } else { t.ink },
            effect.abs() * 0.09,
        );
        fill.a *= self.motion.button_opacity;
        self.glass.lens(
            rect,
            rect.h / 2.,
            fill,
            t,
            if primary { 0.56 } else { 0.94 },
            None,
        );
        let mut color = if primary { t.background } else { t.ink };
        color.a *= self.motion.button_opacity;
        let center = rect.center();
        if text == "Play" {
            let x = center.x - 27.;
            draw_triangle(
                vec2(x - 5., center.y - 7.),
                vec2(x - 5., center.y + 7.),
                vec2(x + 6., center.y),
                color,
            );
        }
        self.label(
            text,
            center.x + if text == "Play" { 10. } else { 0. },
            center.y,
            if primary { 19. } else { 17. },
            color,
            primary,
        );
    }
}

fn rounded(rect: Rect, r: f32, c: Color) {
    let Rect { x, y, w, h } = rect;
    draw_rectangle(x + r, y, w - 2. * r, h, c);
    draw_rectangle(x, y + r, w, h - 2. * r, c);
    for cx in [x + r, x + w - r] {
        for cy in [y + r, y + h - r] {
            draw_circle(cx, cy, r, c);
        }
    }
}

pub use menus::{hit, on_slider, slider_level};

#[cfg(all(debug_assertions, target_os = "macos"))]
impl Ui {
    pub async fn preview(&mut self, app: &mut App) {
        std::fs::create_dir_all("dist").unwrap();
        app.prefs = crate::storage::Preferences::default();
        app.run = crate::game::Run::new(&app.prefs, true, 7);
        for _ in 0..870 {
            app.run.step();
        }
        for (screen, theme, name) in [
            (Screen::Home, 0, "home"),
            (Screen::Run, 0, "play"),
            (Screen::Settings, 0, "settings"),
            (Screen::GameSettings, 0, "settings-game"),
            (Screen::Modes, 0, "settings-modes"),
            (Screen::About, 0, "settings-about"),
            (Screen::Pause, 0, "pause"),
            (Screen::Countdown, 0, "resume"),
            (Screen::Home, 1, "paper"),
            (Screen::Settings, 1, "paper-settings"),
            (Screen::Run, 1, "paper-play"),
            (Screen::Results, 0, "results"),
            (Screen::Results, 1, "miss"),
            (Screen::Guide(crate::game::Lesson::Collect), 0, "guide"),
        ] {
            app.screen = screen;
            app.screen_time = 1.2;
            if screen == Screen::Results {
                use crate::game::{Mistake, Run};
                let cause = if name == "miss" {
                    Mistake::Miss
                } else {
                    Mistake::Crash
                };
                app.run = (1..100)
                    .find_map(|seed| {
                        let mut run = Run::new(&app.prefs, false, seed);
                        for _ in 0..2400 {
                            run.step();
                            if run.ended.is_some() {
                                break;
                            }
                        }
                        (run.ended == Some(cause)).then_some(run)
                    })
                    .expect("preview course with requested ending");
                app.prefs.record(app.run.score, false);
            } else {
                app.run.ended = None;
                app.run.practice = true;
            }
            if let Screen::Guide(lesson) = screen {
                app.run = crate::game::Lesson::begin();
                for _ in 0..150 {
                    lesson.tick(&mut app.run);
                }
            }
            if name == "paper" {
                app.prefs.rising = true;
                app.prefs.level = 7;
            }
            app.prefs.theme = theme;
            self.layout();
            self.motion.update(app, None, Vec2::NEG_ONE, 0.);
            self.motion.entrance = 0.;
            self.motion.time = 0.92;
            self.render(app, 1., None, 0.);
            get_screen_data().export_png(&format!("dist/{name}.png"));
            next_frame().await;
        }
    }
}
