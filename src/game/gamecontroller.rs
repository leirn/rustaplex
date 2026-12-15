/*
 * This file is part of the Rustaplex application (https://github.com/leirn/rustaplex).
 * Copyright (c) 2022 Laurent Vromman <leirn@vromman.org>
 *
 * Rustaplex is a Rust port of OpenSupaplex (https://github.com/sergiou87/open-supaplex),
 * Copyright (c) 2020 Sergio Padrino, released under the GNU GPL v3.
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation, version 3.
 *
 * This program is distributed in the hope that it will be useful, but
 * WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU
 * General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License
 * along with this program. If not, see <http://www.gnu.org/licenses/>.
 */

#[derive(Default)]
pub struct GameController {}

impl GameController {
    pub fn get_game_controller_y(&mut self) -> i32 {
        0
    }
    pub fn get_game_controller_x(&mut self) -> i32 {
        0
    }
    pub fn get_game_controller_a(&mut self) -> i32 {
        0
    }
    pub fn get_game_controller_b(&mut self) -> i32 {
        0
    }
    pub fn get_game_controller_button_a(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_b(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_y(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_x(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_back(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_confirm_button(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_cancel_button(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_start(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_right_shoulder(&mut self) -> bool {
        false
    }
    pub fn get_game_controller_button_left_shoulder(&mut self) -> bool {
        false
    }
}
