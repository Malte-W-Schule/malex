use macroquad::color::{GREEN};
use macroquad::shapes::draw_rectangle;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::util::Direction::Direction;
use crate::util::Direction::Direction::*;

pub struct Player {

    x: f32,
    y: f32,
    speed: f32,
    base_speed: f32,
    health: i32,
    teleport_distance: f32,
    facing: Direction //todo
}


impl Player {

    pub fn new(x: f32, y: f32, speed: f32,health: i32) -> Self {

        Player {
            x,
            y,
            speed,
            base_speed: speed,
            health,
            teleport_distance: 30.0,
            facing: Direction::Up //todo TEMPORÄR
        }
    }

    
    pub fn check_collision(&self,x_min:f32,y_min:f32,x_max:f32,y_max:f32) -> bool {
        if (self.x > x_min && self.x < x_max) && (self.y > y_min && self.y < y_max) {
            return true;
        }
        false
    }

    pub fn teleport_player(&mut self) {

        match self.facing{
            Up =>{
            if!(self.y - self.teleport_distance < 0.0){
                self.set_player_position(self.x, self.y - self.teleport_distance);}
        },
            Right => {
                if!(self.x + self.teleport_distance > WINDOW_WIDTH as f32){
                    self.set_player_position(self.x + self.teleport_distance, self.y);}
            },
            Down =>{
                if!(self.y + self.teleport_distance > WINDOW_HEIGHT as f32){
                    self.set_player_position(self.x, self.y + self.teleport_distance);}
            },
            Left => {
                if!(self.x - self.teleport_distance < 0.0){
                    self.set_player_position(self.x - self.teleport_distance, self.y );}
            },
            UpperRight=> {self.set_player_position(self.x + self.teleport_distance, self.y - self.teleport_distance);},
            DownRight => {self.set_player_position(self.x + self.teleport_distance, self.y + self.teleport_distance);},
            DownLeft => {self.set_player_position(self.x - self.teleport_distance, self.y + self.teleport_distance);},
            UpperLeft => {self.set_player_position(self.x - self.teleport_distance, self.y - self.teleport_distance);},

        }
      //todo implement
    }

    pub fn move_up(&mut self,delta_time: f32) {
        self.y -= self.speed * delta_time;
    }

    pub fn move_down(&mut self,delta_time: f32) {
        self.y += self.speed * delta_time;
    }

    pub fn move_left(&mut self,delta_time: f32) {
        self.x -= self.base_speed * delta_time;
    }

    pub fn move_right(&mut self,delta_time: f32) {
        self.x += self.base_speed * delta_time;
    }

    /// # Returns player position (`x` , `y`)
    pub fn get_player_position(&self) -> (f32, f32) {
        (self.x, self.y)
    }

    /// # Sets the players `position` to `x` , `y`
    pub fn set_player_position(&mut self, x: f32, y: f32) {
        if x > 0.0 && x < WINDOW_WIDTH as f32 && y > 0.0 && y < WINDOW_HEIGHT as f32 {
            self.x = x;
            self.y = y;

        }
    }

    pub fn set_facing(&mut self, facing: Direction) {
        self.facing = facing;
    }

    pub fn get_facing(&self) -> Direction {
        self.facing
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
    fn test_player_initialization() {
        let player = Player::new(120.0, 240.0, 50.0, 3);
        assert_eq!(player.get_player_position(), (120.0, 240.0));
        assert_eq!(player.health, 3);
        assert_eq!(player.speed, 50.0);
        assert_eq!(player.base_speed, 50.0);
    }

    #[test]
    fn test_player_teleport(){
        let mut player = Player::new(100.0, 100.0, 50.0, 3);
        player.set_facing(Direction::Up);
        assert_eq!(player.x,100.0);
        assert_eq!(player.y,100.0);
        player.teleport_player();
        assert_eq!(player.x, 100.0);
        assert_eq!(player.y,100.0-player.teleport_distance);
        player.set_facing(Direction::Down);
        player.teleport_player();
        assert_eq!(player.x,100.0);
        assert_eq!(player.y,100.0);
        player.set_facing(Direction::Left);
        player.teleport_player();
        assert_eq!(player.x,100.0-player.teleport_distance);
        assert_eq!(player.y,100.0);
        player.set_facing(Direction::Right);
        player.teleport_player();
        assert_eq!(player.x,100.0);
        assert_eq!(player.y,100.0);

    }
    #[test]
    fn test_player_movement_all_directions() {
        let mut player = Player::new(100.0, 100.0, 50.0, 3);

        player.move_down(1.0);
        assert_eq!(player.get_player_position(), (100.0, 150.0));

        player.move_right(1.0);
        assert_eq!(player.get_player_position(), (150.0, 150.0));

        player.move_up(1.0);
        assert_eq!(player.get_player_position(), (150.0, 100.0));

        player.move_left(1.0);
        assert_eq!(player.get_player_position(), (100.0, 100.0));
    }

    #[test]
    fn test_player_movement_with_delta_time() {
        let mut player = Player::new(100.0, 100.0, 100.0, 3);

        // Halber Frame (0.5s) bei Speed 100 -> 50 Pixel
        player.move_right(0.5);
        player.move_down(0.25);

        assert_eq!(player.get_player_position(), (150.0, 125.0));
    }

    #[test]
    fn test_set_player_position_valid() {
        let mut player = Player::new(100.0, 100.0, 50.0, 3);

        player.set_player_position(500.0, 300.0);
        assert_eq!(player.get_player_position(), (500.0, 300.0));
    }

    #[test]
    fn test_set_player_position_out_of_bounds_ignored() {
        let mut player = Player::new(100.0, 100.0, 50.0, 3);

        // Negativ / 0 (da deine Bedingung x > 0.0 prüft)
        player.set_player_position(-10.0, 200.0);
        assert_eq!(player.get_player_position(), (100.0, 100.0));

        player.set_player_position(0.0, 0.0);
        assert_eq!(player.get_player_position(), (100.0, 100.0));

        // Außerhalb der Fensterbreite/-höhe
        player.set_player_position(WINDOW_WIDTH as f32, 200.0);
        assert_eq!(player.get_player_position(), (100.0, 100.0));

        player.set_player_position(200.0, WINDOW_HEIGHT as f32 + 50.0);
        assert_eq!(player.get_player_position(), (100.0, 100.0));
    }
}