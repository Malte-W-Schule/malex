
use macroquad::prelude::*;

//todo actuall disolve.vert
const VERTEX_SHADER: &str = include_str!("blur.vert");
const FRAGMENT_SHADER: &str = include_str!("disolve.frag");

pub struct DissolveMaterial{
    material: Material,
    pub disolve_progress: f32,
}

impl DissolveMaterial {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX_SHADER,
                fragment: FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("progress", UniformType::Float1)],
                ..Default::default()
            },
        )
            .unwrap();

        Self {
            material,
            disolve_progress: 0.0,
        }
    }

    pub fn update(&mut self, active: bool, speed: f32, delta_time: f32) {
        if active {
            self.disolve_progress = (self.disolve_progress + delta_time * speed).min(1.0);
        } else {
            self.disolve_progress = (self.disolve_progress - delta_time * speed).max(0.0);
        }
    }

    pub fn draw_texture(&self, texture: &Texture2D, x: f32, y: f32) {
        self.material.set_uniform("progress", self.disolve_progress);
        gl_use_material(&self.material);
        draw_texture(texture, x, y, WHITE);
        gl_use_default_material();
    }
}