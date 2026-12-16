use std::hint::select_unpredictable;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

// === Imports ===
mod enemys;
use crate::enemys::enemy::Enemy;

mod player;
use crate::player::Player;

mod particles;
mod shader_and_light;
mod util;

use crate::enemys::enemy_manager::EnemyManager;
use particles::particle_manager::ParticleManager;
use crate::enemys::enemy;
use crate::particles::particle::Particle;
use crate::shader_and_light::disolve_shader::DissolveMaterial;
use crate::shader_and_light::select_shader::SelectMaterial;
use crate::util::asset_manager::AssetManager;
use crate::util::image_buffer::ImageBuffer;
use crate::util::input_manager::{ InputManager};
use crate::util::ScreenState::ScreenState;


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

    // material //todo remove is test
    let mut my_selection_material = SelectMaterial::new(0.2, Color::new(1.0, 0.0, 0.0, 1.0))
        .expect("Konnte das Auswahl-Material nicht initialisieren!");

    // manager
    let asset_manager = AssetManager::new().await;
    let mut image_buffer = ImageBuffer::new(WINDOW_WIDTH as u16, WINDOW_HEIGHT as u16);
    let mut enemy_manager = EnemyManager::new();
    let mut particle_manager = ParticleManager::new();
    let mut input_manager = InputManager::new();


    // add 10 enemys
    for _ in 0..10{
        let enemy = Enemy::new(
            gen_range( (1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32) ,
            gen_range((1 + (WINDOW_HEIGHT / 8)) as f32, (WINDOW_HEIGHT - (WINDOW_HEIGHT / 8) - 1) as f32),
            3,
            gen_range(30.0, 60.0),
            gen_range(1.0,5.0),
            Enemy::return_particle_vec(),
        );
        enemy_manager.add_enemy(enemy);
    }

    // Player
    let mut player = Player::new(200.0, 200.0,50.0,3);

    //Settings
    fn draw_settings( setting:u8) {
        draw_rectangle(0.0, 0.0, WINDOW_WIDTH as f32, WINDOW_HEIGHT as f32, Color::new(0.0, 0.0, 0.0, 0.6));

        let box_width = 500.0;
        let box_height = 320.0;
        let box_x= (WINDOW_WIDTH as f32 - box_width) / 2.0;
        let box_y = (WINDOW_HEIGHT as f32 - box_height) / 2.0;

        draw_rectangle(box_x, box_y, box_width, box_height, GRAY);
        draw_rectangle_lines(box_x, box_y, box_width, box_height,3.0,  WHITE);

        //todo, refactor (pls)
        draw_text("SETTINGS", box_x + 30.0, box_y + 55.0, 36.0, WHITE);
        let selected_color = YELLOW;
        let other_color = LIGHTGRAY;
        let mut color = other_color;
        if setting == 0 {color = selected_color;}
        draw_text("- Volume", box_x + 30.0, box_y + 120.0, 26.0, color);
        let mut color = other_color;
        if setting == 1 {color = selected_color;}
        draw_text("- Graphics", box_x + 30.0, box_y + 165.0, 26.0, color);
        let mut color = other_color;
        if setting == 2 {color = selected_color;}
        draw_text("Press ESC to resume", box_x + 30.0, box_y + 260.0, 24.0, color);
    }


    // === Loop ===
    loop {
        // === Setup ===
        image_buffer.clear();
        let mut delta_time = get_frame_time();


        if is_key_down(KeyCode::Space) {
            let (_x, _y) = mouse_position();
            delta_time = delta_time / 4.0;
        }

        // === Logic / Update ===
        // todo how to handle user input?
        // player

        // Player Move todo (auslagern?)

        // todo remove is test
        if is_key_pressed(KeyCode::Space) {
            my_selection_material.toggle_selected();
        }

        let card_tex = asset_manager.get_texture("card_test");
        my_selection_material.draw_texture(card_tex, 100.0, 100.0);


        input_manager.update(delta_time,&mut player);

        if input_manager.get_screen_state() == ScreenState::Playing{
            // enemy
            enemy_manager.update(delta_time,&mut particle_manager);
            particle_manager.update(delta_time); //todo auslagern?
        }

        // draw background
        image_buffer.draw();
        particle_manager.draw();
        // draw foreground

        enemy_manager.draw();
        player.draw();

        if input_manager.get_screen_state() == ScreenState::Settings{
            draw_settings(input_manager.get_setting());
            // todo, settings etc drawn auslagern? damit einfacher "veränderbar" ? oder via shader
            // anzeigen was ausgewählt wurde?
        }


        //      let spark = PixelSpark::new(player.x,player.y,3.0,3.0,3.0,WHITE,5.0);
        // === Next Frame ===
        next_frame().await;
    }
}

