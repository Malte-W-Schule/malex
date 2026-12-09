
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use macroquad::ui::{root_ui, widgets};

// === Imports ===
mod enemys;
use enemys::enemy::Enemy;
use crate::enemys::enemy_manager::EnemyManager;

mod player;
use crate::player::Player;

mod particles;
mod shader_and_light;
mod image_buffer;

use particles::particle_manager::ParticleManager;
use crate::image_buffer::ImageBuffer;
use crate::particles::circle_around::CircleAround;
use crate::shader_and_light::disolve_shader::DissolveMaterial;
use crate::shader_and_light::light::Light;
use crate::shader_and_light::select_shader::SelectMaterial;

// === Main ===
// === Const ===
pub const WINDOW_WIDTH: i32 = 1280;
pub const WINDOW_HEIGHT: i32 = 720;
// Shader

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
    let card_tex: Texture2D = load_texture("assets/card_test.png").await.unwrap();
    card_tex.set_filter(FilterMode::Nearest);

    // image buffer
    let mut image_buffer = ImageBuffer::new(WINDOW_WIDTH as u16, WINDOW_HEIGHT as u16);

    // Enemy-Manager
    let mut enemy_manager = EnemyManager::new();
    // add 10 enemys
    for _ in 0..10{

        let enemy = Enemy::new(
            gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32) ,
            gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32),
            3,
            gen_range(30.0, 60.0),
            gen_range(5.0,20.0),
            true
        );
        enemy_manager.add_enemy(enemy);
    }

    // Light
    let blue_light = Light::new(400.0,300.0,300,200.0,Color::new(0.0, 0.0, 0.2, 1.0));
    let red_light = Light::new(500.0,400.0,200,200.0,Color::new(0.2, 0.0, 0.0, 1.0));

    // Player
    let mut player = Player::new(200.0, 200.0,2.0,3);

    // particles
    let mut particle_manager = ParticleManager::new();

    let circle_particle = CircleAround::new(200.0,200.0,50.0,40.0,0.0,100.0,WHITE);
    let circle_particle2 = CircleAround::new(200.0,200.0,50.0,40.0,180.0,100.0,WHITE);
    
    particle_manager.add_particle(Box::new(circle_particle));
    particle_manager.add_particle(Box::new(circle_particle2));

    // materials
    let mut dissolve_material = DissolveMaterial::new();
    let mut select_material = SelectMaterial::new();

    // === Loop ===
    loop {
        // === Setup ===
        image_buffer.clear();
        
        let mut delta_time = get_frame_time();

        //draw_texture(&card_tex, 100.0, 100.0, WHITE);

        if is_key_down(KeyCode::Space) {
            let (_x, _y) = mouse_position();
            delta_time = delta_time / 4.0;
        }

        // === Logic / Update ===
        // todo how to handle user input?
        // player
        let mut x = 0.0;
        let mut y = 0.0;
        let scale = 50.0;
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
        player.move_player(x*scale,y*scale,delta_time);



        // enemy
        enemy_manager.update(delta_time,&mut particle_manager);
        particle_manager.update(delta_time);

        // === Draw ===
        blue_light.draw(&mut image_buffer);
        red_light.draw(&mut image_buffer);


        // draw background
        image_buffer.draw();
        particle_manager.draw();
        // draw foreground

        //draw card with material
        select_material.update(is_mouse_button_pressed(MouseButton::Left), delta_time);
        select_material.draw_texture(&card_tex, 300.0, 300.0);


        enemy_manager.draw();
        player.draw();


        //      let spark = PixelSpark::new(player.x,player.y,3.0,3.0,3.0,WHITE,5.0);
        // === Next Frame ===
        next_frame().await;
    }
}





