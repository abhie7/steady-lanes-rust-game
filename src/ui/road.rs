use super::*;
use crate::game::{
    Mistake, Run, Shape, CAR_Y, CIRCLE_RADIUS, LANE_WIDTH, SPEED_LABELS, TRACK_HEIGHT,
};
fn center(run: &Run, side: usize, lane: f32) -> f32 {
    15. + (side as f32 * 2. + lane + 0.5) * LANE_WIDTH * 2. / run.cars.len() as f32
}

impl Ui {
    pub(super) fn object(&self, shape: Shape, at: Vec2, size: f32, color: Color, rotation: f32) {
        let y = if shape == Shape::Circle { 16. } else { 176. };
        // Include the two transparent edge pixels for subpixel movement.
        self.glass_sprite(
            Rect::new(222., y - 2., 132., 132.),
            at,
            Vec2::splat(size * 132. / 128.),
            color,
            rotation,
        );
    }

    pub(super) fn failure_marker(&self, run: &Run, time: f32) {
        if let Some(item) = run.failure_item {
            let pulse = if self.reduced_motion {
                1.
            } else {
                1. + 0.16 * (time * 4.).sin()
            };
            let pos = vec2(
                center(run, item.side, item.lane as f32),
                105. + item.y.min(TRACK_HEIGHT - 22.),
            );
            draw_circle_lines(
                pos.x,
                pos.y,
                item.shape.half_size() * pulse + 6.,
                1.5,
                self.theme.ink,
            );
            self.object(
                item.shape,
                pos,
                2. * item.shape.half_size() * pulse,
                self.theme.cars[item.side],
                0.,
            );
        }
    }
    pub(super) fn road_scene(&self, run: &Run, alpha: f32, reduced_motion: bool) {
        let t = self.theme;
        let top = 105.;
        let height = TRACK_HEIGHT;
        // Clip in native pixels so the leading and trailing edges pass behind the HUD.
        let dpi = screen_dpi_scale();
        let clip = (
            0,
            ((self.origin.y + top * self.scale) * dpi).round() as i32,
            (screen_width() * dpi).round() as i32,
            (height * self.scale * dpi).round() as i32,
        );
        // SAFETY: draw runs on Macroquad's render thread. The GL borrow ends before the next draw.
        unsafe {
            get_internal_gl().quad_gl.scissor(Some(clip));
        }
        let scroll = if reduced_motion {
            0.
        } else {
            (run.road_offset - (1. - alpha) * run.step_distance).rem_euclid(90.)
        };
        for side in 0..run.cars.len() {
            let x = center(run, side, 0.5);
            if side > 0 {
                draw_rectangle(center(run, side, -0.5) - 1., top, 2., height, t.tone(0.22));
            }
            for i in -1..=7 {
                draw_rectangle(
                    x - 0.8,
                    top + i as f32 * 90. + scroll,
                    1.6,
                    35.,
                    t.tone(0.16),
                );
            }
        }

        for item in &run.items {
            let x = center(run, item.side, item.lane as f32);
            let y = top + item.y - (1. - alpha) * run.step_distance;
            let half = item.shape.half_size();
            if y + half < top {
                continue;
            }
            self.object(item.shape, vec2(x, y), 2. * half, t.cars[item.side], 0.);
        }
        // SAFETY: restore the unclipped viewport before drawing controls.
        unsafe {
            get_internal_gl().quad_gl.scissor(None);
        }
        for (side, car) in run.cars.iter().enumerate() {
            let fx = car.previous_x + (car.x - car.previous_x) * alpha;
            let angle = if reduced_motion {
                0.
            } else {
                car.previous_lean + (car.lean - car.previous_lean) * alpha
            };
            self.coupe(
                center(run, side, fx),
                top + CAR_Y - angle.abs() * 8.,
                68.,
                side,
                angle,
            );
            if let Some((tick, lane)) = run.flashes[side] {
                let progress = (run.ticks - tick) as f32 / 16.;
                if !reduced_motion && progress < 1. {
                    let c = Color {
                        a: 1. - progress,
                        ..t.cars[side]
                    };
                    self.object(
                        Shape::Circle,
                        vec2(
                            center(run, side, lane as f32),
                            top + CAR_Y - 43. - progress * 10.,
                        ),
                        2. * CIRCLE_RADIUS * (1. - progress),
                        c,
                        0.,
                    );
                }
            }
        }
    }

    pub(super) fn road(&self, run: &Run, alpha: f32, reduced_motion: bool) {
        self.road_scene(run, alpha, reduced_motion);
        let t = self.theme;
        let age = run
            .flashes
            .iter()
            .flatten()
            .map(|(tick, _)| run.ticks - tick)
            .min()
            .unwrap_or(24);
        let bounce = if reduced_motion {
            0.
        } else {
            (1. - age.min(24) as f32 / 24.).powi(2)
        };
        let pause = Rect::new(320., 33., 46., 46.);
        self.glass.surface(pause, t);
        if bounce > 0. {
            self.glass
                .halo(vec2(CENTER, 60.), vec2(125., 100.), t.ink, 0.15 * bounce);
        }
        self.label(&self.score, CENTER, 60. - bounce * 4., 38., t.ink, true);
        self.label(
            if run.practice { "Practice" } else { "Speed" },
            62.,
            51.,
            14.,
            t.tone(0.7),
            false,
        );
        if run.rising {
            self.label(&self.speed_label, 62., 75., 19., t.ink, true);
        } else {
            self.label(SPEED_LABELS[run.start_level], 62., 75., 19., t.ink, true);
        }
        let record_age = run
            .record_tick
            .map(|tick| run.ticks.saturating_sub(tick))
            .unwrap_or(u64::MAX);
        let highlight = record_age < 120;
        let color = if highlight { t.cars[1] } else { t.tone(0.7) };
        self.label(
            if highlight { "New best" } else { "Best" },
            CENTER,
            89.,
            13.,
            color,
            false,
        );
        let best = if !run.practice && run.score > run.previous_best {
            &self.score
        } else {
            &self.best_label
        };
        self.label(
            best,
            CENTER + 48.,
            89.,
            if highlight && !reduced_motion {
                15. + 2. * (1. - record_age as f32 / 120.)
            } else {
                15.
            },
            color,
            true,
        );
        if run.practice {
            self.label("Deaths", 266., 51., 14., t.tone(0.7), false);
            self.label(&self.deaths, 266., 75., 19., t.ink, true);
        }
        for offset in [-5., 5.] {
            rounded(
                Rect::new(
                    pause.center().x + offset - 2.5,
                    pause.center().y - 10.,
                    5.,
                    20.,
                ),
                2.5,
                t.ink,
            );
        }
        if let Some((tick, mistake)) = run.practice_cue.filter(|(tick, _)| run.ticks - tick < 84) {
            let text = match mistake {
                Mistake::Miss => "Missed a circle",
                Mistake::Crash => "Hit a square",
            };
            let fade = if reduced_motion {
                1.
            } else {
                ((84 - (run.ticks - tick)) as f32 / 24.).min(1.)
            };
            self.label(text, CENTER, 749., 15., Color { a: fade, ..t.ink }, true);
        } else if run.ticks < 360 && run.ended.is_none() {
            self.label(
                if run.cars.len() == 4 {
                    "Tap one of the four road sections"
                } else {
                    "Tap each side to switch lanes"
                },
                CENTER,
                749.,
                15.,
                t.tone(0.68),
                false,
            );
        }
    }
}
