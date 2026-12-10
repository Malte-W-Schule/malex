use std::ops::Not;
use macroquad::color::{GREEN, RED, YELLOW};
use macroquad::shapes::draw_rectangle;
use macroquad::rand::gen_range;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::particles::particle::Particle;
use crate::particles::particle_manager::ParticleManager;
use crate::particles::pixel_spark::PixelSpark;

pub struct Enemy {
    x_cord: f32,
    y_cord: f32,
    target_x: f32,
    target_y: f32,
    health: i32,
    shot_cooldown: f32,
    current_shot_time: f32,
    speed: f32,
    particles: Vec<Box<dyn Particle>>,
}

impl Enemy{
    pub fn new(x_cord: f32, y_cord: f32, health: i32, speed: f32, shot_cooldown: f32, particles: Vec<Box<dyn Particle>>) -> Enemy{
        Self{
            x_cord,
            y_cord,
            speed,
            health,
            shot_cooldown,
            current_shot_time: shot_cooldown,
            particles,
            target_y: gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32),
            target_x: gen_range((1 + (WINDOW_WIDTH / 8)) as f32, (WINDOW_WIDTH - (WINDOW_WIDTH / 8) - 1) as f32),
        }
    }

    pub fn update(&mut self,delta_time:f32 ,particle_manager: &mut ParticleManager){

        if self.current_shot_time < 0.0{
            self.shoot(particle_manager);
            self.current_shot_time = self.shot_cooldown;
        }
        self.current_shot_time -= 1.0 * delta_time;


        // direction vector
        let dir_vec_x = self.target_x - self.x_cord;
        let dir_vec_y = self.target_y - self.y_cord;
        // normalize
        let normalized = (dir_vec_x * dir_vec_x + dir_vec_y * dir_vec_y).sqrt();

        if normalized > 0.0 {
            self.x_cord += (dir_vec_x / normalized) * self.speed*delta_time;
            self.y_cord += (dir_vec_y / normalized) * self.speed*delta_time;
        }

        // is in near of target -> swap target
        if  self.x_cord+5.0 >= self.target_x &&
            self.x_cord-5.0 <= self.target_x &&
            self.y_cord-5.0 <= self.target_y &&
            self.y_cord+5.0 >= self.target_y
        {
            self.target_y=  gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32);
            self.target_x= gen_range((1 + (WINDOW_WIDTH / 8)) as f32, (WINDOW_WIDTH - (WINDOW_WIDTH / 8) - 1) as f32);
        }
    }

    pub fn draw(&self){
        // todo , better
        draw_rectangle(self.x_cord,self.y_cord,5.0,5.0,YELLOW);
    }

    pub fn shoot(&mut self,particle_manager: &mut ParticleManager){
        if !self.particles.is_empty(){
            let pixel_spark = PixelSpark::new(self.x_cord, self.y_cord, gen_range(-50.0,50.0), gen_range(-50.0,50.0), 4.0, RED, 5.0);
            particle_manager.add_particle(Box::new(pixel_spark));
        }
    }

    //todo uhm, nich public return für tests etc
    pub fn return_particle_vec() -> Vec<Box<dyn Particle>>{
        let mut particles = Vec::<Box<dyn Particle>>::new();
        let p = PixelSpark::new(0.0,0.0,0.0,0.0, 5.0, GREEN, 5.0);
        particles.push(Box::new(p));
        particles
    }

}



#[cfg(test)]
mod tests{
    use super::*;
    use crate::enemys::enemy::Enemy;
    use macroquad::prelude::*;
    


    #[test]
    fn test_create_enemy(){

        let enemy = Enemy::new(3.0,2.0,3,3.0,100.0,Enemy::return_particle_vec());
    }
    #[test]
    fn test_enemy_moves_towards_target() {

        let mut enemy = Enemy::new(0.0, 0.0, 10, 5.0, 100.0,Enemy::return_particle_vec() );
        let mut particle_manager = ParticleManager::new();

        enemy.target_x = 100.0;
        enemy.target_y = 0.0;

        enemy.update(1.0,&mut particle_manager);

        assert_eq!(enemy.x_cord, 5.0);
        assert_eq!(enemy.y_cord, 0.0);
    }

    #[test]
    fn test_enemy_swaps_target_when_close(){
        let mut enemy = Enemy::new(100.0, 100.0, 10, 1.0, 100.0, Enemy::return_particle_vec());
        let mut particle_manager = ParticleManager::new();
        
        enemy.target_x = 102.0;
        enemy.target_y = 102.0;

        enemy.update(1.0,&mut particle_manager);

        // Neues Ziel sollte innerhalb der definierten Bounds liegen
        assert!(enemy.target_x >= (WINDOW_WIDTH / 8) as f32);
        assert!(enemy.target_x <= (WINDOW_WIDTH - (WINDOW_WIDTH / 8)) as f32);
    }

    #[test]
    fn test_enemy_at_exact_target_does_not_become_nan() {
        let mut enemy = Enemy::new(100.0, 100.0, 10, 5.0, 100.0, Enemy::return_particle_vec());
        let mut particle_manager = ParticleManager::new();
        enemy.target_x = 100.0;
        enemy.target_y = 100.0;
        
        enemy.update(1.0,&mut particle_manager);

        assert!(!enemy.x_cord.is_nan(), "x_cord wurde NaN durch Division durch 0!");
        assert!(!enemy.y_cord.is_nan(), "y_cord wurde NaN durch Division durch 0!");
    }

}