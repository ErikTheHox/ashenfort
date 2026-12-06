//! The fog of war drawn by the graphics card (since 2026-12-06): the
//! world's frame laid on the window greyed and dimmed where it is out of
//! sight and black where it is not explored, as `render::fog::fog_pass`
//! does on the processor - which the window then leaves out
//! (`Renderer::gpu_fog`). The painted world is fogged by the same sight
//! squares (`Painted::draw`).

use crate::painted::{upload, VERTEX};
use ashenfort::config::{FOG_LIGHT, SIGHT_CELL};
use ashenfort::sim::Game;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation};
use macroquad::prelude::*;

/// The frame (`Texture`) fogged as `render::fog::fogged` fogs it, by `fog`:
/// how well each sight square in view is seen (red) and whether it is
/// explored (green), at `fog_at + uv * fog_span` on it. A pixel drawn after
/// the fog (`render::AFTER_FOG`, alpha 254) is laid as it is, whole.
const FRAME: &str = "#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 uv;
uniform sampler2D Texture;
uniform sampler2D fog;
uniform vec2 fog_at;
uniform vec2 fog_span;
uniform float fog_light;
void main() {
    vec4 p = texture2D(Texture, uv);
    if (abs(p.a * 255.0 - 254.0) < 0.5) {
        gl_FragColor = vec4(p.rgb, 1.0);
        return;
    }
    vec2 f = texture2D(fog, fog_at + uv * fog_span).rg;
    vec3 dim = (p.rgb + dot(p.rgb, vec3(77.0, 150.0, 29.0) / 256.0)) * fog_light;
    gl_FragColor = vec4(mix(dim, p.rgb, f.r) * f.g, p.a);
}";

pub struct FogShade {
    /// `FRAME`, laid over what is under it by its alpha (the painting
    /// through the frame's holes), the alpha there left whole.
    frame: Material,
    /// The sight squares in view, and where on them the view lies.
    fog: Option<Texture2D>,
    bytes: Vec<u8>,
    pub at: Vec2,
    pub span: Vec2,
}

impl FogShade {
    pub fn new() -> FogShade {
        let pipeline_params = PipelineParams {
            color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::OneMinusValue(BlendValue::SourceAlpha))),
            alpha_blend: Some(BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One)),
            ..Default::default()
        };
        let uniforms = vec![UniformDesc::new("fog_at", UniformType::Float2), UniformDesc::new("fog_span", UniformType::Float2), UniformDesc::new("fog_light", UniformType::Float1)];
        let params = MaterialParams { pipeline_params, uniforms, textures: vec!["fog".to_string()] };
        let frame = load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: FRAME }, params).expect("the fog's shader");
        FogShade { frame, fog: None, bytes: Vec::new(), at: Vec2::ZERO, span: Vec2::ONE }
    }

    /// The sight squares over the view from `origin`, `span` world pixels
    /// across, into `fog`: how well each is seen and whether it is explored
    /// (`Sight::shown`, `Sight::lit`; seen and explored where there are
    /// none: no fog), and where on it the view lies. Their middles are its
    /// pixels', so it is smoothed between them as `render::fog` smooths.
    pub fn look_out(&mut self, game: &Game, origin: (i32, i32), span: (f32, f32)) {
        let (n, shown, lit) = (game.sight.n.max(1), &game.sight.shown, &game.sight.lit);
        let cell = SIGHT_CELL as f32;
        let first = |o: i32| ((o as f32 / cell - 0.5).floor().max(0.0) as usize).min(n - 1);
        let last = |o: i32, s: f32| ((((o as f32 + s) / cell) - 0.5).ceil().max(0.0) as usize).min(n - 1);
        let (x0, y0) = (first(origin.0), first(origin.1));
        let (w, h) = (last(origin.0, span.0) - x0 + 1, last(origin.1, span.1) - y0 + 1);
        self.bytes.clear();
        for y in y0..y0 + h {
            for x in x0..x0 + w {
                let at = |v: &[u8]| v.get(y * n + x).copied().unwrap_or(255);
                self.bytes.extend([at(shown), at(lit), 0, 255]);
            }
        }
        upload(&mut self.fog, w, h, &self.bytes);
        let (w, h) = (w as f32, h as f32);
        self.at = vec2((origin.0 as f32 / cell - x0 as f32) / w, (origin.1 as f32 / cell - y0 as f32) / h);
        self.span = vec2(span.0 / cell / w, span.1 / cell / h);
    }

    /// The sight squares, once `look_out` has made them.
    pub fn texture(&self) -> Option<&Texture2D> {
        self.fog.as_ref()
    }

    /// Sets a material's fog (`fog`, `fog_at`, `fog_span`, `fog_light`).
    pub fn set_on(&self, material: &Material) {
        if let Some(fog) = &self.fog {
            material.set_texture("fog", fog.clone());
        }
        material.set_uniform("fog_at", self.at);
        material.set_uniform("fog_span", self.span);
        material.set_uniform("fog_light", FOG_LIGHT as f32 / 512.0);
    }

    /// Lays the frame (`tex`, `dest` across) on the window, fogged.
    pub fn draw(&self, tex: &Texture2D, dest: Vec2) {
        gl_use_material(&self.frame);
        self.set_on(&self.frame);
        draw_texture_ex(tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(dest), ..Default::default() });
        gl_use_default_material();
    }
}
