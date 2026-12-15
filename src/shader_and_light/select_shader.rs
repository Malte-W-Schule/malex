
use macroquad::prelude::*;

//todo actuall disolve.vert
const VERTEX_SHADER: &str = include_str!("blur.vert");
const FRAGMENT_SHADER: &str = include_str!("select.frag");


pub struct SelectMaterial {
    material: Material,
    pub select_threshold: f32,
    pub edge_color: Color,
    pub selected: i32,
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
                    UniformDesc::new("selected", UniformType::Int1),
                ],
                ..Default::default()
            },
        )
            .unwrap();

        Self {
            material,
            select_threshold: 0.1,
            edge_color: Color::new(1.0, 0.4, 0.0, 1.0),
            selected: 0,
        }
    }

    pub fn update(&mut self, active: i32, _delta_time: f32) {
        self.selected = (self.selected + active) % 2;
    }

    pub fn draw_texture(&self, texture: &Texture2D, x: f32, y: f32) {
        self.material.set_uniform("select_threshold", self.select_threshold);
        self.material.set_uniform(
            "edge_color",
            (self.edge_color.r, self.edge_color.g, self.edge_color.b),
        );
        self.material.set_uniform("selected", self.selected);

        gl_use_material(&self.material);
        draw_texture(texture, x, y, WHITE);
        gl_use_default_material();
    }
}