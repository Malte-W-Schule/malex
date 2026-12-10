use macroquad::prelude::*;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::player::Player;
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
            MainMenu => {},
            Settings => self.update_settings(delta_time),
            Playing => self.update_gameplay(delta_time, player),
        }

    }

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
        if is_key_down(KeyCode::T){
            let player_pos = player.get_player_position();
            player.teleport_player(player_pos.0, player_pos.1);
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