

use macroquad::color::{RED, YELLOW};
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
    particle_type: Vec<Box<dyn Particle>>,   
}

impl Enemy{
    pub fn new(x_cord: f32, y_cord: f32, health: i32,speed: f32, shot_cooldown: f32, particle_type:bool) -> Enemy{
        Self{
            x_cord,
            y_cord,
            speed,
            health,
            shot_cooldown,
            current_shot_time: shot_cooldown,
            particle_type: Vec::<Box<dyn Particle>>::new(),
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

        if !self.particle_type.is_empty(){
            let pixel_spark = PixelSpark::new(self.x_cord, self.y_cord, gen_range(-50.0,50.0), gen_range(-50.0,50.0), 4.0, RED, 5.0);
            particle_manager.add_particle(Box::new(pixel_spark));
        }
    }


}


#[cfg(test)]
mod tests{
    use super::*;
    use crate::enemys::enemy::Enemy;
    use crate::enemys::enemy_manager::EnemyManager;

    #[test]
    fn test_create_enemy(){
        let enemy = Enemy::new(3.0,2.0,3,3.0,100.0,false);
    }
    #[test]
    fn test_enemy_moves_towards_target() {

        let mut enemy = Enemy::new(0.0, 0.0, 10, 5.0, 100.0, false);
        let mut particle_manager = ParticleManager::new();

        enemy.target_x = 100.0;
        enemy.target_y = 0.0;

        enemy.update(1.0,&mut particle_manager);

        assert_eq!(enemy.x_cord, 5.0);
        assert_eq!(enemy.y_cord, 0.0);
    }

    #[test]
    fn test_enemy_swaps_target_when_close(){
        let mut enemy = Enemy::new(100.0, 100.0, 10, 1.0, 100.0, false);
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
        let mut enemy = Enemy::new(100.0, 100.0, 10, 5.0, 100.0, false);
        let mut particle_manager = ParticleManager::new();
        enemy.target_x = 100.0;
        enemy.target_y = 100.0;
        
        enemy.update(1.0,&mut particle_manager);

        assert!(!enemy.x_cord.is_nan(), "x_cord wurde NaN durch Division durch 0!");
        assert!(!enemy.y_cord.is_nan(), "y_cord wurde NaN durch Division durch 0!");
    }

}