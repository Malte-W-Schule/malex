
use macroquad::prelude::*;

// === Imports ===
mod enemys;
use enemys::enemy::Enemy;

mod player;
use crate::player::Player;

mod particles;
use particles::particle::ParticleManager;
use particles::pixel_spark::PixelSpark;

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

    // Enemy:
    let mut first_enemy = Enemy::new(200.0,400.0,3,1.0,100,None);
    let mut second_enemy = Enemy::new(200.0,400.0,3,1.0,100,None);

    // Player
    let mut player = Player::new(200.0, 200.0,50.0,3);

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
        first_enemy.update();
        second_enemy.update();


        // === Draw ===
        // player
        player.draw();
        first_enemy.draw();
        second_enemy.draw();



        //      let spark = PixelSpark::new(player.x,player.y,3.0,3.0,3.0,WHITE,5.0);

        // === Next Frame ===
        next_frame().await;
    }
}





