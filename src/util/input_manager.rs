
use macroquad::prelude::*;
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use crate::player::Player;

pub struct InputManager {

    menu: u8, //todo enum:  for now 0 = game, 1 = settings...
}

impl InputManager {
    pub fn new() -> Self {
        Self { menu: 0 }
    }

    pub fn update(&mut self, delta_time: f32,player: &mut Player) {

        match self.menu {
            0 => self.menu0(delta_time, player),
            1 => self.menu1(delta_time),
            _ => println!("Error, in input manager in state {}",self.menu),
        }


    }

    // todo, enum better method name
    fn menu0(&mut self, delta_time: f32,player: &mut Player) {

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

        // todo add abilitys? items? save itesm in player? slot 1-4?
    }

    fn menu1(&mut self,delta_time: f32) {
        // todo menu (settings) ui
        // save/exit change settings...
    }
}