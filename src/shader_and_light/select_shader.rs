
use macroquad::prelude::*;

//todo actuall disolve.vert
const VERTEX_SHADER: &str = include_str!("blur.vert");
const FRAGMENT_SHADER: &str = include_str!("select.frag");


pub struct SelectMaterial {
    material: Material,
    pub select_threshold: f32,
    pub edge_color: Color,
}

impl SelectMaterial {
    pub fn new() -> Self {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX_SHADER,
                fragment: FRAGMENT_SHADER,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("select_threshold", UniformType::Float1),
                    UniformDesc::new("edge_color", UniformType::Float3),
                ],
                ..Default::default()
            },
        )
            .unwrap();

        Self {
            material,
            select_threshold: 0.0,
            edge_color: Color::new(1.0, 0.4, 0.0, 1.0),
        }
    }

    pub fn update(&mut self, active: bool, _delta_time: f32) {
        if active {
            self.select_threshold = 0.1
        } else {
            self.select_threshold = 0.0
        }
    }

    pub fn draw_texture(&self, texture: &Texture2D, x: f32, y: f32) {
        self.material.set_uniform("select_threshold", self.select_threshold);
        self.material.set_uniform(
            "edge_color",
            (self.edge_color.r, self.edge_color.g, self.edge_color.b),
        );

        gl_use_material(&self.material);
        draw_texture(texture, x, y, WHITE);
        gl_use_default_material();
    }
}