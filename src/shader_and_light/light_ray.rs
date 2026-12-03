use macroquad::color::Color;
use macroquad::shapes::draw_rectangle;
use crate::image_buffer::ImageBuffer;

pub struct LightRay{

    vx:f32,
    vy:f32,
    distance:f32,
    max_distance:f32,
    color: Color,
}

impl LightRay{
    pub fn new(vx:f32, vy:f32, distance:f32, color: Color) -> LightRay{
        Self{
            vx,
            vy,
            distance,
            max_distance:distance,
            color,

        }
    }

    pub fn draw(&self,x:f32,y:f32,image_buffer: &mut ImageBuffer){
        let mut current_x = x;
        let mut current_y = y;

        for i in 0..self.max_distance as i32{
            current_x += self.vx;
            current_y += self.vy;
            image_buffer.set_max_pixel(current_x as u32, current_y as u32, self.color);
        }

    }

}