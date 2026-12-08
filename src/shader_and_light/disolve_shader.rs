
use macroquad::prelude::*;

//todo actuall disolve.vert
const VERTEX_SHADER: &str = include_str!("blur.vert");
const FRAGMENT_SHADER: &str = include_str!("disolve.frag");


pub struct DissolveMaterial {
    material: Material,
    pub progress: f32,
    pub noise_scale: f32,
    pub noise_strength: f32,
    pub hole_rarity: f32,
    pub edge_color: Color,
}

impl DissolveMaterial {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX_SHADER,
                fragment: FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("disolve_progress", UniformType::Float1),
                    UniformDesc::new("noise_scale", UniformType::Float1),
                    UniformDesc::new("noise_strength", UniformType::Float1),
                    UniformDesc::new("hole_rarity", UniformType::Float1),
                    UniformDesc::new("edge_color", UniformType::Float3),
                ],
                ..Default::default()
            },
        )
            .unwrap();

        Self {
            material,
            progress: 0.0,
            noise_scale: 20.0,
            noise_strength: 0.25,
            hole_rarity: 0.85,
            edge_color: Color::new(1.0, 0.4, 0.0, 1.0),
        }
    }

    pub fn update(&mut self, active: bool, speed: f32, delta_time: f32) {
        if active {
            self.progress = (self.progress + delta_time * speed).min(1.0);
        } else {
            self.progress = (self.progress - delta_time * speed).max(0.0);
        }
    }

    pub fn draw_texture(&self, texture: &Texture2D, x: f32, y: f32) {
        self.material.set_uniform("disolve_progress", self.progress);
        self.material.set_uniform("noise_scale", self.noise_scale);
        self.material.set_uniform("noise_strength", self.noise_strength);
        self.material.set_uniform("hole_rarity", self.hole_rarity);
        self.material.set_uniform(
            "edge_color",
            (self.edge_color.r, self.edge_color.g, self.edge_color.b),
        );

        gl_use_material(&self.material);
        draw_texture(texture, x, y, WHITE);
        gl_use_default_material();
    }
}