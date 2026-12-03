use macroquad::color::Color;
use macroquad::shapes::draw_rectangle;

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

    pub fn draw(&self,x:f32,y:f32){
        let mut current_x = x;
        let mut current_y = y;

        for i in 0..self.max_distance as i32{
            current_x += self.vx;
            current_y += self.vy;
            draw_rectangle(current_x,current_y,1.0,1.0,self.color);
        }

    }

}