
use macroquad::prelude::*;

use crate::particles::particle::Particle;


/// # Pixel Spark
///
/// - `x`: x coordinate
/// - `y`: y coordinate
/// - `vx`: x velocity
/// - `vy`: y velocity
/// - `size`: pixel size
/// - `life`: remaining lifetime
/// - `max_life`: starting lifetime
/// - `color`: color
/// ___
/// # How to use:
/// ## create:
/// ```rust
/// let sparks = Vec<PixelSpark>;
/// let spark = PixelSpark {
///             x: origin_x,
///             y: origin_y,
///             vx: angle.cos() * speed,
///             vy: angle.sin() * speed - 90.0,
///             size: rand::gen_range(6.0, 14.0),
///             life: max_life,
///             max_life,
///             color: col,
///  }
/// sparks.push(spark);
/// ```
pub struct PixelSpark {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    size: f32,
    life: f32,
    max_life: f32,
    color: Color,
}

impl PixelSpark {

    pub fn new(x: f32, y: f32,vx:f32,vy:f32 ,size: f32, color: Color,max_life:f32) -> Self {
        Self{
            x,
            y,
            vx,
            vy,
            size,
            max_life,
            life: max_life,
            color,
        }
    }


}



impl Particle for PixelSpark {
    fn draw(&self){
        draw_rectangle(self.x, self.y, 5.0,5.0, self.color);
    }

    fn update(&mut self){
        self.x += self.vx;
        self.y += self.vy;
    }
}