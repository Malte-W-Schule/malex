use macroquad::prelude::*;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::player::Player;
use crate::util::ScreenState::ScreenState;
use crate::util::ScreenState::ScreenState::Settings;

pub struct InputManager {
    screen_state: ScreenState,
}

impl InputManager {
    pub fn new() -> Self {
        Self { screen_state: ScreenState::Playing } //vorübergehend MainGame
    }

    fn switch_screen_state(&mut self, screen_state: ScreenState) {
        self.screen_state = screen_state;
    }

    pub fn get_screen_state(&self) -> ScreenState {
        self.screen_state
    }

    pub fn update(&mut self, delta_time: f32,player: &mut Player) {

        match self.screen_state {
            ScreenState::Titlescreen => {},
            ScreenState::MainMenu => {},
            ScreenState::Settings => self.update_settings(delta_time),
            ScreenState::Playing => self.update_gameplay(delta_time, player),
        }

    }

    // todo, enum better method name
    fn update_gameplay(&mut self, delta_time: f32,player: &mut Player) {

        if is_key_down(KeyCode::K){
            player.set_player_position(WINDOW_WIDTH as f32 / 2.0 ,WINDOW_HEIGHT as f32 /2.0);
        }

        if is_key_down(KeyCode::W) {
            player.move_up(delta_time);
        }
        if is_key_down(KeyCode::S) {
            player.move_down(delta_time);
        }
        if is_key_down(KeyCode::A) {
            player.move_left(delta_time);
        }
        if is_key_down(KeyCode::D) {
            player.move_right(delta_time);
        }
        if is_key_pressed(KeyCode::Escape){
            self.switch_screen_state(Settings)
        }

        // todo add abilitys? items? save itesm in player? slot 1-4?
    }

    fn update_settings(&mut self,delta_time: f32) {
        self.switch_screen_state(ScreenState::Settings);



        if is_key_pressed(KeyCode::Escape){
            self.screen_state = ScreenState::Playing;
        }
    }
}