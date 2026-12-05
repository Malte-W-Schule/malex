use macroquad::color::{GREEN, RED};
use macroquad::prelude::get_frame_time;
use macroquad::shapes::draw_rectangle;

pub struct Player {

    x: f32,
    y: f32,
    speed: f32,
    base_speed: f32,
    health: i32,
}


impl Player {

    pub fn new(x: f32, y: f32, speed: f32,health: i32) -> Self {

        Player {
            x,
            y,
            speed,
            base_speed: speed,
            health,
        }
    }


    // todo remove speed param use player speed instead
    /// `X` : x velocity
    /// `Y`: y velocity
    pub fn move_player(&mut self, x: f32, y: f32,delta_time: f32) {
        self.x += x * delta_time;
        self.y += y * delta_time;
    }

    pub fn draw(&self)
    {
        // todo , better
        draw_rectangle(self.x,self.y,5.0,5.0,GREEN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_player_movement(){
        println!("Player movement test");
        let mut player = Player::new(100.0,100.0,50.0,3);
        println!("{},{}", player.x, player.y);
        assert_eq!(player.x , 100.0);
        assert_eq!(player.y , 100.0);

        player.move_player(50.0,50.0,1.0);

        println!("{},{}", player.x, player.y);
        assert_eq!(player.x , 150.0);
        assert_eq!(player.y , 150.0);

        player.move_player(-50.0,-50.0,1.0);

        println!("{},{}", player.x, player.y);
        assert_eq!(player.x , 100.0);
        assert_eq!(player.y , 100.0);
    }


}