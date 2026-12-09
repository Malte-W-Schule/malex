use crate::shader_and_light::light_ray::LightRay;
use std::f32::consts::TAU;
use macroquad::color::Color;
use crate::util::image_buffer::ImageBuffer;

pub struct Light{

    x: f32,
    y: f32,
    light_rays: Vec<LightRay>,


}

impl Light {

    pub fn new(x: f32, y: f32, light_rays_count: u32,distance:f32,color:Color) -> Light {
        let mut rays = Vec::with_capacity(light_rays_count as usize);

        for i in 0..light_rays_count {
            let angle = (i as f32 / light_rays_count as f32) * TAU;

            let vx = angle.cos();
            let vy = angle.sin();

            rays.push(LightRay::new(vx, vy,distance,color));
        }

        Self {
            x,
            y,
            light_rays: rays,
        }
    }

    pub fn draw(&self,image_buffer: &mut ImageBuffer){
        for light in self.light_rays.iter() {
            light.draw(self.x, self.y, image_buffer);
        }
    }

}