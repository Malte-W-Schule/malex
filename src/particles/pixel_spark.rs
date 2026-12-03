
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
    life_time: f32,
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
            life_time: max_life,
            color,
        }
    }


}



impl Particle for PixelSpark {
    fn draw(&self){
        draw_rectangle(self.x, self.y, 5.0,5.0, self.color);
    }

    fn update(&mut self,delta_time:f32){
        self.x += self.vx * delta_time;
        self.y += self.vy * delta_time;
        self.life_time -= delta_time;
    }

    fn is_alive(&self) -> bool {
        self.life_time > 0.0
    }
}

#[cfg(test)]
mod tests {
    use macroquad::color;
    use macroquad::rand::gen_range;
    use super::*;
    #[test]
    fn test_particle_movement(){
        let mut pixel_spark = PixelSpark::new(
            100.0,
            100.0,
            50.0,
            50.0,
            1.0,
            color::Color::new(0.4,0.6,0.8, 1.0),
            gen_range(0.8,1.2),
        );
        assert_eq!(pixel_spark.x, 100.0);
        assert_eq!(pixel_spark.y, 100.0);

        pixel_spark.update(1.0);
        assert_eq!(pixel_spark.x, 150.0);
        assert_eq!(pixel_spark.y, 150.0);
    }
}