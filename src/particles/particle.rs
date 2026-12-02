
use macroquad::prelude::*;

pub trait Particle {
    fn draw(&self);
    fn update(&mut self);
}


pub struct ParticleManager {
    particles: Vec<Box<dyn Particle>>,
}

impl ParticleManager {
    pub fn new() -> Self {
        ParticleManager {
            particles: Vec::new(),
        }
    }

   //pub fn spawn<P: Particle + 'static>(&mut self, particle: P) {
   //    self.particles.push(Box::new(particle));
   //}

    pub fn add_particle(&mut self, particle: Box<dyn Particle>) {
        self.particles.push(particle);
    }

    pub fn draw(&self) {
        for particle in &self.particles {
            particle.draw();
        }
    }

    pub fn update(&mut self) {
        for particle in &mut self.particles {
            particle.update();
        }
    }
}

