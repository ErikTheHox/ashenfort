//! The light on the painting worked out by the graphics card
//! (`dokumentation/painted-far-plan.md`, phase C; 2026-12-07), while the
//! ground is kept in tiles (`ground`): the light that falls on each pixel
//! of the land - the slopes' shading, the shadows - is the tiles'
//! (`Ground::light`), made when a tile is; what changes each frame is the
//! card's: the clouds' shadows from their noise, the hour's light, the
//! firelight - every lamp a round patch added into `glow` - and the murk in
//! the corners (`SHADE`). Before, the processor went through every pixel of
//! the frame for it and handed the card 33 MB a frame at 4K.

use super::VERTEX;
use ashenfort::render::light::Lamp;
use ashenfort::render::CLOUD_NOISE;
use macroquad::miniquad::{BlendFactor, BlendState, Equation, TextureWrap};
use macroquad::prelude::*;

/// A lamp's light, as `Lamp::at`: falling off to nothing at the edge of its
/// square, its strength halved in the colour's red; added to what is there,
/// 1.2 - all the firelight a pixel takes (`light_pass`) - as 1.
const LAMP: &str = "#version 100
precision mediump float;
varying vec2 uv;
varying vec4 color;
void main() {
    float d = max(1.0 - length(uv * 2.0 - 1.0), 0.0);
    gl_FragColor = vec4(vec3(d * d * color.r * 2.0 / 1.2), 1.0);
}";

pub struct Lit {
    lamp: Material,
    dot: Texture2D,
    glow: Option<RenderTarget>,
    /// The clouds' noise (`Renderer::noise`), repeating.
    pub noise: Texture2D,
    /// The dither's steps (`light::BAYER`), 4 x 4, repeating.
    pub bayer: Texture2D,
}

impl Lit {
    pub fn new(noise: &[u8]) -> Lit {
        let pipeline_params = PipelineParams { color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)), ..Default::default() };
        let lamp = load_material(ShaderSource::Glsl { vertex: VERTEX, fragment: LAMP }, MaterialParams { pipeline_params, ..Default::default() }).expect("the lamps' shader");
        let dot = Texture2D::from_rgba8(1, 1, &[255; 4]);
        let bytes: Vec<u8> = noise.iter().flat_map(|&v| [v, v, v, 255]).collect();
        let noise = Texture2D::from_rgba8(CLOUD_NOISE as u16, CLOUD_NOISE as u16, &bytes);
        noise.set_filter(FilterMode::Nearest);
        unsafe { get_internal_gl() }.quad_context.texture_set_wrap(noise.raw_miniquad_id(), TextureWrap::Repeat, TextureWrap::Repeat);
        let steps: Vec<u8> = ashenfort::render::light::BAYER.iter().flat_map(|&v| [v as u8, 0, 0, 255]).collect();
        let bayer = Texture2D::from_rgba8(4, 4, &steps);
        bayer.set_filter(FilterMode::Nearest);
        unsafe { get_internal_gl() }.quad_context.texture_set_wrap(bayer.raw_miniquad_id(), TextureWrap::Repeat, TextureWrap::Repeat);
        Lit { lamp, dot, glow: None, noise, bayer }
    }

    /// The firelight on a frame of `fw` x `fh` pixels: `lamps` added up, a
    /// pixel of it to a pixel of the frame (upside down, as every picture
    /// the card paints).
    pub fn glow(&mut self, lamps: &[Lamp], fw: usize, fh: usize) -> Texture2D {
        if self.glow.as_ref().is_none_or(|g| (g.texture.width() as usize, g.texture.height() as usize) != (fw, fh)) {
            let target = render_target(fw as u32, fh as u32);
            target.texture.set_filter(FilterMode::Linear);
            self.glow = Some(target);
        }
        let target = self.glow.clone().unwrap();
        let texture = target.texture.clone();
        set_camera(&Camera2D { render_target: Some(target), ..Camera2D::from_display_rect(Rect::new(0.0, 0.0, fw as f32, fh as f32)) });
        clear_background(BLACK);
        gl_use_material(&self.lamp);
        for l in lamps {
            let side = vec2(l.radius * 2.0, l.radius * 2.0);
            draw_texture_ex(&self.dot, l.at.0 - l.radius, l.at.1 - l.radius, Color::new((l.strength / 2.0).min(1.0), 0.0, 0.0, 1.0), DrawTextureParams { dest_size: Some(side), ..Default::default() });
        }
        gl_use_default_material();
        set_default_camera();
        texture
    }
}
