use macroquad::color;
use macroquad::color::Color;
use macroquad::rand::gen_range;
use crate::particles::particle_manager::ParticleManager;
use crate::particles::pixel_spark::PixelSpark;

pub struct ExplosionSpark{

}

impl ExplosionSpark{

    // todo eigenes new particle machen?
    // spawn a lot of pixel sparks with different setting and add them to paricle_manager

    pub fn spawn( particle_count:usize,x:f32,y:f32,  particle_manager: &mut ParticleManager){


        for _ in 0 .. particle_count{

            let pixel_spark = PixelSpark::new(
                x,
                y,
                gen_range(-70.0,70.0),
                gen_range(-70.0,70.0),
                gen_range(0.1,0.2),
                color::Color::new(0.4,0.6,0.8, 1.0),
                gen_range(0.8,1.2),

            );
            particle_manager.add_particle(Box::new(pixel_spark));
        }
    }
}

