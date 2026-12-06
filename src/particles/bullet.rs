use std::f32::consts::TAU;
use macroquad::color::{Color, WHITE};
use macroquad::prelude::draw_rectangle;
use crate::particles::circle_around::CircleAround;
use crate::particles::particle::Particle;

pub struct BulletParticle {
    x: f32,
    y: f32,
    current_vx:f32,
    current_vy:f32,
    start_vx:f32,
    start_vy:f32,
    max_vx:f32,
    max_vy:f32,
    lifetime:f32,
    max_lifetime:f32,
    color_slow: Color,
    color_fast: Color,
}

impl BulletParticle {
    pub fn new(x:f32,y:f32,vx:f32,vy:f32,color:Color,lifetime:f32) -> BulletParticle {
        Self{
            x,
            y,
            start_vx:x,
            start_vy:y,
            current_vx:vx,
            current_vy:vy,
            max_vx:vx*10.0,
            max_vy:vy*10.0,
            lifetime:lifetime,
            max_lifetime:lifetime,
            color_fast:color,
            color_slow:WHITE,
        }
    }

}


impl Particle for BulletParticle {
    fn draw(&self) {

        if self.current_vx >= self.start_vx && self.current_vx <= self.max_vx {
            draw_rectangle(self.x, self.y,3.0,3.0,self.color_fast);
        }
        else{
            draw_rectangle(self.x, self.y,3.0,3.0,self.color_slow);
        }

    }

    fn update(&mut self, delta_time: f32) {

        todo!()
    }

    fn is_alive(&self) -> bool {
        self.lifetime > 0.0
    }
}
