use macroquad::color::YELLOW;
use macroquad::shapes::draw_rectangle;
use crate::particles::particle::Particle;
use rand::Rng;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};

pub struct Enemy {
    x_cord: f32,
    y_cord: f32,
    target_x: f32,
    target_y: f32,
    health: i32,
    shot_cooldown: i32,
    current_shot_time: i32,
    speed: f32,
    particle_type: Option<Box<dyn Particle>>,
}

impl Enemy{
    pub fn new(x_cord: f32, y_cord: f32, health: i32,speed: f32, shot_cooldown: i32, particle_type: Option<Box<dyn Particle>>) -> Enemy{
        let mut rng = rand::thread_rng();

        Self{
            x_cord,
            y_cord,
            speed,
            health,
            shot_cooldown,
            current_shot_time: shot_cooldown,
            particle_type,
            target_y: rng.gen_range(1+(WINDOW_HEIGHT/8)..=WINDOW_HEIGHT-(WINDOW_HEIGHT/8)) as f32,
            target_x: rng.gen_range(1+(WINDOW_WIDTH/8)..=WINDOW_WIDTH-(WINDOW_WIDTH/8)) as f32,
        }
    }

    pub fn update(&mut self){
        // direction vector
        let mut dir_vec_x = self.target_x - self.x_cord;
        let mut dir_vec_y = self.target_y - self.y_cord;
        // normalize
        let normalized = (dir_vec_x * dir_vec_x + dir_vec_y * dir_vec_y).sqrt();
        // multiply directional vec * normalize * speed
        dir_vec_x = dir_vec_x / normalized * self.speed;
        dir_vec_y = dir_vec_y / normalized * self.speed;
        // move in direction
        self.x_cord += dir_vec_x;
        self.y_cord += dir_vec_y;

        // is in near of target -> swap target
        if  self.x_cord+5.0 >= self.target_x &&
            self.x_cord-5.0 <= self.target_x &&
            self.y_cord-5.0 <= self.target_y &&
            self.y_cord+5.0 >= self.target_y
        {

            let mut rng = rand::thread_rng();
            // todo als flaot
            self.target_x= rng.gen_range(1+(WINDOW_HEIGHT/8)..=WINDOW_HEIGHT-(WINDOW_HEIGHT/8)) as f32;
            self.target_y= rng.gen_range(1+(WINDOW_HEIGHT/8)..=WINDOW_HEIGHT-(WINDOW_HEIGHT/8)) as f32;
        }



    }

    pub fn draw(&self){
        // todo , better
        draw_rectangle(self.x_cord,self.y_cord,5.0,5.0,YELLOW);
    }

    pub fn shoot(&mut self){

    }

    pub fn move_random(&mut self){

    }

}
