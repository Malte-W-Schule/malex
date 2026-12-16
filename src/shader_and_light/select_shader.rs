
use macroquad::prelude::*;

//todo actuall disolve.vert
const VERTEX_SHADER: &str = include_str!("blur.vert");
const FRAGMENT_SHADER: &str = include_str!("select.frag");


pub struct SelectMaterial {
    material: Material,
    pub select_threshold: f32,
    pub edge_color: Color,
    pub is_selected: bool,
}

impl SelectMaterial {
    pub fn new(threshold:f32,color: Color) -> Result<Self, String>  {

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
        ).map_err(|err| err.to_string())?; //fehler abfangen
        Ok(Self {
            material,
            select_threshold: threshold,
            edge_color: color,
            is_selected: false,
        })
    }

    pub fn toggle_selected(&mut self) {
        self.is_selected = !self.is_selected;
    }

    pub fn draw_texture(&self, texture: &Texture2D, x: f32, y: f32) {
        // Die Uniforms werden nur mit den aktuellen Werten des Objekts gesetzt
        self.material.set_uniform("select_threshold", self.select_threshold);
        self.material.set_uniform(
            "edge_color",
            (self.edge_color.r, self.edge_color.g, self.edge_color.b),
        );
        self.material.set_uniform("selected", if self.is_selected { 1 } else { 0 });

        gl_use_material(&self.material);
        draw_texture(texture, x, y, WHITE);
        gl_use_default_material();
    }
}