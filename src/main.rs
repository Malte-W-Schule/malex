
use macroquad::prelude::*;


#[macroquad::main("monarque")]
async fn main() {
    loop {
        // === Setup ===
        clear_background(BLACK);


        // === Logic ===
        draw_rectangle(100.0, 100.0, 4.0, 4.0, WHITE);


        // === Next Frame ===
        next_frame().await;
    }
}





