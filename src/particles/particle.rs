
use macroquad::prelude::*;


pub trait Particle {

    fn draw(&self);
    fn update(&mut self,delta_time:f32);

    fn is_alive(&self) -> bool;
}




