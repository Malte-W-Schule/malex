
use macroquad::prelude::*;

mod particles;
use particles::pixel_spark::PixelSpark;


// todo auslagern
struct Player {

    x: f32,
    y: f32,

}
impl Player {
    fn new(x: f32, y: f32) -> Self {
        Player { x, y }
    }
}


#[macroquad::main("MALEX")]
async fn main() {

    // === Setup ===

    // Player
    let mut player = Player::new(200.0, 200.0);


    // === Loop ===
    loop {
        // === Setup ===
        clear_background(BLACK);


        // === Logic ===

        // = Print stuff =
        draw_rectangle(100.0, 100.0, 4.0, 4.0, WHITE);
        draw_line(40.0, 40.0, 100.0, 200.0, 15.0, BLUE);
        draw_rectangle(screen_width() / 2.0 - 60.0, 100.0, 120.0, 60.0, GREEN);
        draw_text("Hello, Macroquad!", 20.0, 20.0, 30.0, DARKGRAY);
        // print player
        draw_rectangle(player.x,player.y,6.0,6.0,RED);


        // Player Move todo (auslagern?)
        if is_key_down(KeyCode::W) { player.y -= 1.0; }
        if is_key_down(KeyCode::S) { player.y += 1.0; }
        if is_key_down(KeyCode::A) { player.x -= 1.0; }
        if is_key_down(KeyCode::D) { player.x += 1.0; }

        //      let spark = PixelSpark::new(player.x,player.y,3.0,3.0,3.0,WHITE,5.0);

        // === Next Frame ===
        next_frame().await;
    }
}





