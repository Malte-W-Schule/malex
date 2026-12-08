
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
use crate::shader_and_light::light::Light;


// === Main ===
// === Const ===
pub const WINDOW_WIDTH: i32 = 1280;
pub const WINDOW_HEIGHT: i32 = 720;
// Shader
const VERTEX_SHADER_BLUR: &str = include_str!("shader_and_light/blur.vert");
const FRAGMENT_SHADER_BLUR: &str = include_str!("shader_and_light/blur.frag");
const FRAGMENT_SHADER_DISOLVE: &str = include_str!("shader_and_light/disolve.frag");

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
            gen_range(0.5, 1.0),
            100,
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
    let material = load_material(
        ShaderSource::Glsl {
            vertex: VERTEX_SHADER_BLUR,
            fragment: FRAGMENT_SHADER_DISOLVE,
        },
        MaterialParams {
            uniforms: vec![UniformDesc::new("progress", UniformType::Float1)],
            ..Default::default()
        },
    ).unwrap();

    let mut dissolve_progress: f32 = 0.0;

    // === Loop ===
    loop {
        // === Setup ===
        image_buffer.clear();
        
        let delta_time = get_frame_time();

        //draw_texture(&card_tex, 100.0, 100.0, WHITE);

        // Im Loop:
        if is_key_down(KeyCode::Space) {
            dissolve_progress = (dissolve_progress + get_frame_time() * 0.5).min(1.0);
        } else {
            dissolve_progress = (dissolve_progress - get_frame_time() * 0.5).max(0.0);
        }

        // Wert an den Shader schicken und Textur zeichnen:
        material.set_uniform("progress", dissolve_progress);
        gl_use_material(&material);
        draw_texture(&card_tex, 0.0, 0.0, WHITE);
        gl_use_default_material();

//        gl_use_material(&material);
  //      draw_texture(&card_tex, 0.0, 0.0, WHITE);
    //    gl_use_default_material(); // Wichtig, damit danach wieder normal gezeichnet wird!

        // === Logic / Update ===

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


        if is_mouse_button_pressed(MouseButton::Left) {
            let (_x, _y) = mouse_position();
         }

        // enemy
        enemy_manager.update(&mut particle_manager);
        particle_manager.update();

        // === Draw ===
        blue_light.draw(&mut image_buffer);
        red_light.draw(&mut image_buffer);

        // draw background
        image_buffer.draw();
        particle_manager.draw();
        // draw foreground
        enemy_manager.draw();
        player.draw();


        //      let spark = PixelSpark::new(player.x,player.y,3.0,3.0,3.0,WHITE,5.0);
        // === Next Frame ===
        next_frame().await;
    }
}





