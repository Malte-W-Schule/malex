use macroquad::prelude::*;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::player::Player;
use crate::util::Direction::Direction::*;
use crate::util::ScreenState::ScreenState;
use crate::util::ScreenState::ScreenState::*;

pub struct InputManager {
    screen_state: ScreenState,
}

impl InputManager {
    pub fn new() -> Self {
        Self { screen_state: ScreenState::Playing } //vorübergehend Playing
    }

    fn switch_screen_state(&mut self, screen_state: ScreenState) {
        self.screen_state = screen_state;
    }

    pub fn get_screen_state(&self) -> ScreenState {
        self.screen_state
    }

    pub fn update(&mut self, delta_time: f32,player: &mut Player) {

        match self.screen_state {
            Titlescreen => {},
            MainMenu    => {},
            Settings    => self.update_settings(delta_time),
            Playing     => self.update_gameplay(delta_time, player),
        }

    }

    fn update_gameplay(&mut self, delta_time: f32,player: &mut Player) {

        let up = is_key_down(KeyCode::W);
        let down = is_key_down(KeyCode::S);
        let left = is_key_down(KeyCode::A);
        let right = is_key_down(KeyCode::D);

        let origin = is_key_pressed(KeyCode::K);
        let settings = is_key_pressed(KeyCode::Escape);
        let teleport = is_key_pressed(KeyCode::T);


        let up = is_key_down(KeyCode::W);
        let down = is_key_down(KeyCode::S);
        let left = is_key_down(KeyCode::A);
        let right = is_key_down(KeyCode::D);

        let move_y = (down as i8)-(up as i8);   // -1 = up, 0 = neutral/beide, +1 = down
        let move_x = (right as i8)-(left as i8); // -1 = left, 0 = neutral/beide, +1 = right

        match (move_x, move_y) {
            (0, -1) => {
                player.set_facing(Up);
                player.move_up(delta_time);
            }
            (0, 1) => {
                player.set_facing(Down);
                player.move_down(delta_time);
            }
            (-1, 0) => {
                player.set_facing(Left);
                player.move_left(delta_time);
            }
            (1, 0) => {
                player.set_facing(Right);
                player.move_right(delta_time);
            }
            (-1, -1) => {
                player.set_facing(UpperLeft);
                player.move_left(delta_time);
                player.move_up(delta_time);
            }
            (1, -1) => {
                player.set_facing(UpperRight);
                player.move_right(delta_time);
                player.move_up(delta_time);
            }
            (1, 1) => {
                player.set_facing(DownRight);
                player.move_right(delta_time);
                player.move_down(delta_time);
            }
            (-1, 1) => {
                player.set_facing(DownLeft);
                player.move_left(delta_time);
                player.move_down(delta_time);
            }
            _ => {} // (0, 0) oder beide Gegentasten gleichzeitig gedrückt
        }

        if origin {
            player.set_player_position(WINDOW_WIDTH as f32 / 2.0, WINDOW_HEIGHT as f32 / 2.0);
        }
        if settings{
            self.switch_screen_state(Settings);
        }
        if teleport {
            player.teleport_player();
        }
        // todo add abilitys? items? save itesm in player? slot 1-4?
    }

    fn update_settings(&mut self,_delta_time: f32) {
        self.switch_screen_state(ScreenState::Settings);



        if is_key_pressed(KeyCode::Escape){
            self.screen_state = ScreenState::Playing;
        }
    }
}