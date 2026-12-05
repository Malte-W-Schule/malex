use macroquad::color::Color;
use macroquad::prelude::draw_rectangle;
use crate::particles::particle::Particle;
use crate::particles::pixel_spark::PixelSpark;
use std::f32::consts::TAU;
pub struct CircleAround{

    x_center: f32,
    y_center: f32,
    radius: f32,
    speed: f32,
    angle: f32, //grad 0-360
    life_time: f32,
    max_life_time: f32,
    x_current_position: f32,
    y_current_position: f32,
    color: Color,

}

impl CircleAround
{
    pub fn new(x_center:f32,y_center:f32,radius:f32,speed:f32,angle:f32,max_life_time:f32,color: Color) ->Self{
        Self{
            x_center,
            y_center,
            radius,
            speed,
            angle,
            max_life_time,
            x_current_position: 0.0,
            y_current_position: 0.0,
            color,
            life_time:max_life_time
        }
    }
}


impl Particle for CircleAround {
    fn draw(&self){
        draw_rectangle(self.x_current_position, self.y_current_position, 5.0,5.0,self.color);
    }

    fn update(&mut self,delta_time:f32){
        let angle_change = self.speed * delta_time*0.1; // *0.1 to make it "slow"-er
        self.angle = (self.angle + angle_change).rem_euclid(TAU);

        // calc dir_vec from new angle0
        let dir_x = self.angle.cos();
        let dir_y = self.angle.sin();

        // multiply dir_vec
        // normalize
        let length = (dir_x * dir_x + dir_y * dir_y).sqrt();
        let (scaled_x, scaled_y) = if length > 0.0 {
            ((dir_x / length) * self.radius, (dir_y / length) * self.radius)
        } else {
            (0.0, 0.0)
        };
        self.x_current_position = self.x_center + scaled_x;
        self.y_current_position = self.y_center + scaled_y;

    }

    fn is_alive(&self) -> bool {
        self.life_time > 0.0
    }
}
