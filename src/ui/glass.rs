//! One analytical lens per control. No full-screen capture or blur pass.
use super::*;
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, ShaderSource, UniformDesc,
    UniformType,
};

pub(super) struct Glass {
    glow: Texture2D,
    material: Option<Material>,
}

impl Glass {
    pub fn new() -> Self {
        let mut image = Image::gen_image_color(112, 112, BLANK);
        for y in 0..112 {
            for x in 0..112 {
                let offset = vec2(x as f32 - 55.5, y as f32 - 55.5) / 56.;
                let weight = (1. - offset.length_squared()).max(0.);
                image.set_pixel(
                    x,
                    y,
                    Color {
                        a: weight.powi(3),
                        ..WHITE
                    },
                );
            }
        }
        let source = ShaderSource::Glsl {
            vertex: include_str!("glass.vert"),
            fragment: include_str!("glass.frag"),
        };
        let params = MaterialParams {
            uniforms: ["Bounds", "Surface", "Optics", "Track", "TrackColor"]
                .map(|name| UniformDesc::new(name, UniformType::Float4))
                .into(),
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        };
        let material = load_material(source, params)
            .inspect_err(|err| eprintln!("Glass shader unavailable: {err}"))
            .ok();
        Self {
            glow: Texture2D::from_image(&image),
            material,
        }
    }

    pub fn halo(&self, center: Vec2, extent: Vec2, color: Color, opacity: f32) {
        let at = center - extent * 0.5;
        draw_texture_ex(
            &self.glow,
            at.x,
            at.y,
            Color {
                a: opacity,
                ..color
            },
            DrawTextureParams {
                dest_size: Some(extent),
                ..Default::default()
            },
        );
    }

    pub fn background(&self, t: Theme) {
        let intensity = 0.20;
        self.halo(vec2(40., 190.), vec2(630., 650.), t.cars[0], intensity);
        self.halo(vec2(350., 235.), vec2(680., 770.), t.cars[1], intensity);
        self.halo(vec2(70., 740.), vec2(700., 640.), t.cars[1], 0.11);
        self.halo(vec2(350., 690.), vec2(620., 610.), t.cars[0], 0.085);
    }

    pub fn surface(&self, r: Rect, t: Theme) {
        self.lens(r, r.h / 2., t.surface(), t, 1., None);
    }

    pub fn lens(
        &self,
        rect: Rect,
        radius: f32,
        fill: Color,
        t: Theme,
        strength: f32,
        track: Option<(Rect, Color)>,
    ) {
        let Some(material) = &self.material else {
            rounded(rect, radius, Color { a: 1., ..fill });
            return;
        };
        let center = rect.center();
        let (track, track_color) = track.unwrap_or((Rect::default(), BLANK));
        let offset = track.center() - center;
        let scale = (screen_width() / 390.).min(screen_height() / 800.) * screen_dpi_scale();
        material.set_uniform("Bounds", vec4(center.x, center.y, rect.w, rect.h));
        material.set_uniform("Surface", fill.to_vec());
        material.set_uniform(
            "Optics",
            vec4(radius, t.light, 0.7 / scale.max(0.5), strength),
        );
        material.set_uniform("Track", vec4(offset.x, offset.y, track.w, track.h));
        material.set_uniform("TrackColor", track_color.to_vec());
        gl_use_material(material);
        draw_rectangle(rect.x - 6., rect.y - 6., rect.w + 12., rect.h + 14., WHITE);
        gl_use_default_material();
    }
}
