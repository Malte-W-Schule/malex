

use macroquad::prelude::*;
use macroquad::rand::gen_range;

// === Imports ===
mod enemys;
use enemys::enemy::Enemy;
use crate::enemys::enemy_manager::EnemyManager;


mod player;
use crate::player::Player;

mod particles;
mod shader_and_light;

use particles::pixel_spark::PixelSpark;
use particles::particle::Particle;
use particles::particle_manager::ParticleManager;
// === Main ===

pub const WINDOW_WIDTH: i32 = 1280;
pub const WINDOW_HEIGHT: i32 = 720;

fn window_conf() -> Conf {
    Conf {
        window_title: "Malex".to_owned(),
        window_width: WINDOW_WIDTH,
        window_height: WINDOW_HEIGHT,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {

    // === Setup ===

    // Enemy-Manager
    let mut enemy_manager = EnemyManager::new();

    // add 10 enemys
    for _ in 0..10{

        let enemy = Enemy::new(
            gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32) ,
            gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32),
            3,
            gen_range(0.5, 1.0),
            100,
            true
        );
        enemy_manager.add_enemy(enemy);
    }


    // Player
    let mut player = Player::new(200.0, 200.0,2.0,3);

    // particles
    let mut particle_manager = ParticleManager::new();

    // === Loop ===
    loop {
        // === Setup ===
        clear_background(BLACK);


        // === Logic / Update ===


        // player
        let mut x = 0.0;
        let mut y = 0.0;
        let scale = 5.0;
        // Player Move todo (auslagern?)
        if is_key_down(KeyCode::W) {
            y -= 1.0;
        }
        if is_key_down(KeyCode::S) {
            y += 1.0;
        }
        if is_key_down(KeyCode::A) {
            x -= 1.0;
        }
        if is_key_down(KeyCode::D) {
            x += 1.0;
        }
        player.move_player(x*scale,y*scale);

        // enemy
        enemy_manager.update(&mut particle_manager);
        particle_manager.update();


        // === Draw ===
        // player
        player.draw();
        enemy_manager.draw();
        particle_manager.draw();



        //      let spark = PixelSpark::new(player.x,player.y,3.0,3.0,3.0,WHITE,5.0);

        // === Next Frame ===
        next_frame().await;
    }
}





