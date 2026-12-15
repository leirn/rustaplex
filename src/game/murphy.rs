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

//! Murphy logic: input handling, movement and animation.
//! Ported from open-supaplex (updateMurphy, handleMurphyDirection*, updateMurphyAnimation...).
//!
//! Murphy's tile `state` encodes the movement in progress, as in the original game:
//! 1..=4 move into space (up/left/down/right), 5..=8 eat base, 9..=12 eat infotron,
//! 13 exit, 14/15 push zonk, 16..=19 snap base, 20..=23 snap infotron,
//! 24..=27 portals, 28..=35 red disks, 36..=39 yellow disks, 40/41 orange disks,
//! 42 planting a red disk.

use super::Game;
use crate::game::animation::{K_MURPHY_ANIMATION_DESCRIPTOR, K_MURPHY_ANIMATION_FRAME_COORDINATES};
use crate::game::globals::*;
use crate::game::graphics::K_TILE_SIZE;
use crate::game::keyboard::UserInput;
use crate::game::level::Level;

pub(super) const W: usize = K_LEVEL_WIDTH;

pub(super) const SPACE: u8 = LevelTileType::Space as u8;
pub(super) const ZONK: u8 = LevelTileType::Zonk as u8;
pub(super) const BASE: u8 = LevelTileType::Base as u8;
pub(super) const MURPHY: u8 = LevelTileType::Murphy as u8;
pub(super) const INFOTRON: u8 = LevelTileType::Infotron as u8;
pub(super) const CHIP: u8 = LevelTileType::Chip as u8;
pub(super) const EXIT: u8 = LevelTileType::Exit as u8;
pub(super) const ORANGE_DISK: u8 = LevelTileType::OrangeDisk as u8;
pub(super) const PORT_RIGHT: u8 = LevelTileType::PortRight as u8;
pub(super) const PORT_DOWN: u8 = LevelTileType::PortDown as u8;
pub(super) const PORT_LEFT: u8 = LevelTileType::PortLeft as u8;
pub(super) const PORT_UP: u8 = LevelTileType::PortUp as u8;
pub(super) const SNIK_SNAK: u8 = LevelTileType::SnikSnak as u8;
pub(super) const YELLOW_DISK: u8 = LevelTileType::YellowDisk as u8;
pub(super) const TERMINAL: u8 = LevelTileType::Terminal as u8;
pub(super) const RED_DISK: u8 = LevelTileType::RedDisk as u8;
pub(super) const PORT_VERTICAL: u8 = LevelTileType::PortVertical as u8;
pub(super) const PORT_HORIZONTAL: u8 = LevelTileType::PortHorizontal as u8;
pub(super) const PORT_4_WAY: u8 = LevelTileType::Port4Way as u8;
pub(super) const BUG: u8 = LevelTileType::Bug as u8;
pub(super) const EXPLOSION: u8 = LevelTileType::Explosion as u8;

/// Neighbour offsets and per-direction constants used by the direction handlers.
#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Left,
    Down,
    Right,
}

impl Game<'_> {
    // ---------------------------------------------------------------------
    // Small helpers on the level state
    // ---------------------------------------------------------------------

    pub(super) fn tile_at(&self, position: usize) -> u8 {
        self.states.g_current_level_state[position].tile
    }

    pub(super) fn state_at(&self, position: usize) -> u8 {
        self.states.g_current_level_state[position].state
    }

    /// True when the tile is `tile` and nothing is happening on it (state 0).
    pub(super) fn is_idle(&self, position: usize, tile: u8) -> bool {
        let t = self.states.g_current_level_state[position];
        t.state == 0 && t.tile == tile
    }

    pub(super) fn set_tile(&mut self, position: usize, tile: u8, state: u8) {
        let t = &mut self.states.g_current_level_state[position];
        t.tile = tile;
        t.state = state;
    }

    pub(super) fn set_state(&mut self, position: usize, state: u8) {
        self.states.g_current_level_state[position].state = state;
    }

    /// Empties the tile unless an explosion is going on there.
    pub(super) fn clear_unless_exploding(&mut self, position: usize) {
        if self.tile_at(position) != EXPLOSION {
            self.set_tile(position, SPACE, 0);
        }
    }

    fn current_user_input(&self) -> UserInput {
        self.keyboard.borrow().g_current_user_input
    }

    /// Common tail of most movements: reset push/portal flags and start an animation.
    fn start_murphy_animation(
        &mut self,
        position: usize,
        descriptor_index: usize,
        push_counter: u16,
        through_portal: bool,
    ) -> usize {
        self.states.g_murphy_counter_to_start_push_animation = push_counter;
        self.states.g_is_murphy_going_through_portal = through_portal as u16;
        self.update_murphy_animation_info(position, descriptor_index)
    }

    /// Picks the left or right variant of an animation depending on where Murphy looks.
    fn looking_variant(&self, left: usize, right: usize) -> usize {
        if self.states.g_is_murphy_looking_left {
            left
        } else {
            right
        }
    }

    // ---------------------------------------------------------------------
    // updateMurphy
    // ---------------------------------------------------------------------

    pub(super) fn update_murphy(&mut self, position: usize) -> usize {
        if self.tile_at(position) != MURPHY {
            self.states.g_is_murphy_updated = false;
            return position;
        }

        self.states.g_is_murphy_updated = true;
        self.states.g_murphy_previous_location = position as i32;

        if self.state_at(position) != 0 {
            return self.update_murphy_animation(position);
        }

        let above = position - W;
        let below = position + W;
        let left = position - 1;
        let right = position + 1;

        self.states.g_scratch_gravity = false;
        if self.states.g_is_gravity_enabled != 0
            && self.tile_at(above) != PORT_UP
            && self.tile_at(above) != PORT_VERTICAL
            && self.tile_at(above) != PORT_4_WAY
            && self.is_idle(below, SPACE)
        {
            self.states.g_scratch_gravity = true;
        }

        let mut user_input = self.current_user_input();

        if user_input == UserInput::None {
            self.states.g_previous_user_input_was_none = true;

            if self.states.g_scratch_gravity {
                // Falling
                let descriptor = self.looking_variant(3, 4);
                self.set_tile(below, MURPHY, 3);
                self.set_tile(position, SPACE, 3);
                return self.start_murphy_animation(position + W, descriptor, 0, false);
            }

            return self.update_murphy_idle(position);
        }

        if self.states.g_scratch_gravity
            && self.is_idle(below, SPACE)
            && (user_input != UserInput::Up || !self.is_idle(above, BASE))
            && (user_input != UserInput::Left || !self.is_idle(left, BASE))
            && (user_input != UserInput::Right || !self.is_idle(right, BASE))
        {
            user_input = UserInput::Down;
        }

        match user_input {
            UserInput::Up => {
                self.states.g_previous_user_input_was_none = false;
                self.handle_murphy_direction(position, Direction::Up)
            }
            UserInput::Left => {
                self.states.g_previous_user_input_was_none = false;
                self.handle_murphy_direction(position, Direction::Left)
            }
            UserInput::Down => {
                self.states.g_previous_user_input_was_none = false;
                self.handle_murphy_direction(position, Direction::Down)
            }
            UserInput::Right => {
                self.states.g_previous_user_input_was_none = false;
                self.handle_murphy_direction(position, Direction::Right)
            }
            UserInput::SpaceUp => {
                self.states.g_previous_user_input_was_none = false;
                self.handle_murphy_snap(position, Direction::Up)
            }
            UserInput::SpaceLeft => {
                self.states.g_previous_user_input_was_none = false;
                self.states.g_is_murphy_looking_left = true;
                self.handle_murphy_snap(position, Direction::Left)
            }
            UserInput::SpaceDown => {
                self.states.g_previous_user_input_was_none = false;
                self.handle_murphy_snap(position, Direction::Down)
            }
            UserInput::SpaceRight => {
                self.states.g_previous_user_input_was_none = false;
                self.states.g_is_murphy_looking_left = false;
                self.handle_murphy_snap(position, Direction::Right)
            }
            UserInput::SpaceOnly => {
                // Plant a red disk
                if self.states.g_number_of_remaining_red_disks == 0
                    || self.states.g_planted_red_disk_countdown != 0
                    || !self.states.g_previous_user_input_was_none
                {
                    return position;
                }
                self.set_state(position, 0x2A);
                self.states.g_planted_red_disk_countdown = 1;
                self.states.g_planted_red_disk_position = position as u16;
                self.start_murphy_animation(position, 49, 0x40, false)
            }
            UserInput::None => position,
        }
    }

    /// Yawning and sleeping animations when no key is pressed.
    fn update_murphy_idle(&mut self, position: usize) -> usize {
        if (self.states.g_frame_counter & 3) != 0 {
            return position;
        }

        self.states.g_murphy_yawn_and_sleep_counter += 1;
        let counter = self.states.g_murphy_yawn_and_sleep_counter;

        let yawn_frame = |start: u16| -> (usize, usize) { (34, ((counter - start) >> 1) as usize) };

        let frame = match counter {
            4 => {
                self.graphics.draw_moving_frame(304, 132, position);
                return position;
            }
            0..=0x1F4 => return position,
            0x1F5..=0x20A => yawn_frame(0x1F4),
            0x20B..=0x3E8 => return position,
            0x3E9..=0x3FE => yawn_frame(0x3E8),
            0x3FF..=0x640 => return position,
            0x641..=0x656 => yawn_frame(0x640),
            0x677.. => return position,
            _ => {
                // Falling asleep against a wall
                let sleep_frame = ((counter - 0x656) >> 4) as usize;
                if !self.is_idle(position - 1, SPACE) {
                    (35, sleep_frame)
                } else if !self.is_idle(position + 1, SPACE) {
                    (36, sleep_frame)
                } else {
                    self.states.g_murphy_yawn_and_sleep_counter = 0x24;
                    return position;
                }
            }
        };

        let point = &K_MURPHY_ANIMATION_FRAME_COORDINATES[frame.0][frame.1];
        self.graphics
            .draw_moving_frame(point.x as usize, point.y as usize, position);
        position
    }

    /// Space + direction: eat/collect without moving (and terminals, red disks).
    fn handle_murphy_snap(&mut self, position: usize, direction: Direction) -> usize {
        // (neighbour, frame to draw, base state, infotron state, base anim, infotron anim, red disk state, red disk anim)
        let (
            target,
            frame,
            base_state,
            infotron_state,
            base_anim,
            infotron_anim,
            red_state,
            red_anim,
        ) = match direction {
            Direction::Up => (position - W, (160, 64), 0x10, 0x14, 13, 23, 0x20, 39),
            Direction::Left => (position - 1, (208, 16), 0x11, 0x15, 14, 24, 0x21, 40),
            Direction::Down => (position + W, (176, 64), 0x12, 0x16, 15, 25, 0x22, 41),
            Direction::Right => (position + 1, (192, 16), 0x13, 0x17, 16, 26, 0x23, 42),
        };

        let tile = self.tile_at(target);

        if self.is_idle(target, BASE) || tile == BUG {
            if tile == BUG {
                if self.state_at(target) < 0x80 {
                    self.detonate_big_explosion(position);
                    return position;
                }
                self.set_tile(target, BASE, 0);
            }
            self.graphics.draw_moving_frame(frame.0, frame.1, position);
            self.sounds.play_base_sound();
            self.set_state(position, base_state);
            return self.start_murphy_animation(position, base_anim, 0, false);
        }

        if self.is_idle(target, INFOTRON) {
            self.graphics.draw_moving_frame(frame.0, frame.1, position);
            self.sounds.play_infotron_sound();
            self.set_state(position, infotron_state);
            self.set_state(target, 0xFF);
            return self.start_murphy_animation(position, infotron_anim, 0, false);
        }

        if tile == TERMINAL {
            self.graphics.draw_moving_frame(frame.0, frame.1, position);
            return self.use_terminal(position, target);
        }

        if tile == RED_DISK {
            self.set_state(position, red_state);
            self.set_state(target, 3);
            return self.start_murphy_animation(position, red_anim, 0, false);
        }

        position
    }

    fn use_terminal(&mut self, position: usize, terminal_position: usize) -> usize {
        if self.states.g_are_yellow_disks_detonated {
            self.states.g_murphy_yawn_and_sleep_counter = 0xA;
            return position;
        }
        self.graphics.draw_moving_frame(256, 388, terminal_position);
        self.detonate_yellow_disks();
        position
    }

    // ---------------------------------------------------------------------
    // handleMurphyDirectionUp / Left / Down / Right
    // ---------------------------------------------------------------------

    pub(super) fn handle_murphy_direction_up(&mut self, position: usize) -> usize {
        self.handle_murphy_direction(position, Direction::Up)
    }

    pub(super) fn handle_murphy_direction_left(&mut self, position: usize) -> usize {
        self.handle_murphy_direction(position, Direction::Left)
    }

    pub(super) fn handle_murphy_direction_down(&mut self, position: usize) -> usize {
        self.handle_murphy_direction(position, Direction::Down)
    }

    pub(super) fn handle_murphy_direction_right(&mut self, position: usize) -> usize {
        self.handle_murphy_direction(position, Direction::Right)
    }

    /// The four original handlers share the same structure; the differences
    /// (states, animations, frames, which objects can be pushed) are listed here.
    fn handle_murphy_direction(&mut self, position: usize, direction: Direction) -> usize {
        let (target, beyond) = match direction {
            Direction::Up => (position - W, position - 2 * W),
            Direction::Left => (position - 1, position - 2),
            Direction::Down => (position + W, position + 2 * W),
            Direction::Right => (position + 1, position + 2),
        };

        match direction {
            Direction::Left => self.states.g_is_murphy_looking_left = true,
            Direction::Right => self.states.g_is_murphy_looking_left = false,
            _ => (),
        }

        // Move into empty space
        if self.is_idle(target, SPACE) {
            let (state, anim) = match direction {
                Direction::Up => (1, self.looking_variant(0, 1)),
                Direction::Left => (2, 2),
                Direction::Down => (3, self.looking_variant(3, 4)),
                Direction::Right => (4, 5),
            };
            self.set_tile(target, MURPHY, state);
            self.set_tile(position, SPACE, 3);
            return self.start_murphy_animation(target, anim, 0, false);
        }

        // Eat base (bugs are turned into base first, or explode)
        let tile = self.tile_at(target);
        if self.is_idle(target, BASE) || tile == BUG {
            if tile == BUG {
                if self.state_at(target) < 0x80 {
                    self.detonate_big_explosion(position);
                    return position;
                }
                self.set_tile(target, BASE, 0);
            }
            self.sounds.play_base_sound();
            let (state, anim) = match direction {
                Direction::Up => (5, self.looking_variant(7, 8)),
                Direction::Left => (2, 9),
                Direction::Down => (7, self.looking_variant(10, 11)),
                Direction::Right => (8, 12),
            };
            self.set_tile(target, MURPHY, state);
            self.set_tile(position, SPACE, 3);
            return self.start_murphy_animation(target, anim, 0, false);
        }

        // Collect infotron
        if self.is_idle(target, INFOTRON) {
            self.sounds.play_infotron_sound();
            let (state, anim) = match direction {
                Direction::Up => (9, self.looking_variant(17, 18)),
                Direction::Left => (10, 19),
                Direction::Down => (11, self.looking_variant(20, 21)),
                Direction::Right => (12, 22),
            };
            self.set_tile(target, MURPHY, state);
            self.set_tile(position, SPACE, 3);
            return self.start_murphy_animation(target, anim, 0, false);
        }

        // Exit
        if self.is_idle(target, EXIT) {
            if self.states.g_number_of_remaining_infotrons != 0 {
                return position;
            }
            self.sounds.play_exit_sound();
            self.byte_5A19B = true;
            self.states.g_current_player_level_state = PlayerLevelState::Completed;
            self.states.g_level_failed = false;
            if !self.g_has_user_cheated && self.states.g_should_update_total_level_time {
                self.byte_5A323 = true;
                self.add_current_game_time_to_player();
            }
            self.change_player_current_level_state();
            self.states.g_quit_level_countdown = 0x40;
            self.set_state(position, 0xD);
            return self.start_murphy_animation(position, 6, 0, false);
        }

        // Push zonk (horizontal only)
        if self.is_idle(target, ZONK) && matches!(direction, Direction::Left | Direction::Right) {
            if !self.is_idle(beyond, SPACE) {
                return position;
            }
            if direction == Direction::Right && self.is_idle(position + W + 1, SPACE) {
                return position;
            }
            self.set_state(beyond, 1);
            let (frame_x, state, anim) = if direction == Direction::Left {
                (64, 0xE, 27)
            } else {
                (97, 0xF, 28)
            };
            self.graphics.draw_moving_frame(frame_x, 132, position);
            self.set_state(position, state);
            return self.start_murphy_animation(position, anim, 8, false);
        }

        // Terminal
        if tile == TERMINAL {
            let frame = match direction {
                Direction::Up => (160, 64),
                Direction::Left => (208, 16),
                Direction::Down => (176, 64),
                Direction::Right => (192, 16),
            };
            self.graphics.draw_moving_frame(frame.0, frame.1, position);
            return self.use_terminal(position, target);
        }

        // Ports
        let is_port = match direction {
            Direction::Up => [PORT_UP, PORT_VERTICAL, PORT_4_WAY].contains(&tile),
            Direction::Left => [PORT_LEFT, PORT_HORIZONTAL, PORT_4_WAY].contains(&tile),
            Direction::Down => [PORT_DOWN, PORT_VERTICAL, PORT_4_WAY].contains(&tile),
            Direction::Right => [PORT_RIGHT, PORT_HORIZONTAL, PORT_4_WAY].contains(&tile),
        };
        if is_port {
            if !self.is_idle(beyond, SPACE) {
                return position;
            }
            let (state, anim) = match direction {
                Direction::Up => (0x18, 29),
                Direction::Left => (0x19, 30),
                Direction::Down => (0x1A, 31),
                Direction::Right => (0x1B, 32),
            };
            self.set_state(position, state);
            self.set_state(beyond, 3);
            return self.start_murphy_animation(position, anim, 0, true);
        }

        // Red disk: collected while moving horizontally, from a distance vertically
        let red_disk_reachable = match direction {
            Direction::Left => self.is_idle(target, RED_DISK),
            _ => tile == RED_DISK,
        };
        if red_disk_reachable {
            return match direction {
                Direction::Up | Direction::Down => {
                    let (state, anim) = if direction == Direction::Up {
                        (0x1C, self.looking_variant(33, 34))
                    } else {
                        (0x1E, self.looking_variant(36, 37))
                    };
                    self.set_state(position, state);
                    self.set_state(target, 3);
                    self.start_murphy_animation(position, anim, 0, false)
                }
                Direction::Left | Direction::Right => {
                    let (state, anim) = if direction == Direction::Left {
                        (0x1D, 35)
                    } else {
                        (0x1F, 38)
                    };
                    self.set_tile(target, MURPHY, state);
                    self.set_tile(position, SPACE, 3);
                    self.start_murphy_animation(target, anim, 0, false)
                }
            };
        }

        // Push yellow disk
        let yellow_disk_reachable = match direction {
            Direction::Left => self.is_idle(target, YELLOW_DISK),
            _ => tile == YELLOW_DISK,
        };
        if yellow_disk_reachable {
            if !self.is_idle(beyond, SPACE) {
                return position;
            }
            self.set_state(beyond, 0x12);
            let (frame_x, state, anim) = match direction {
                Direction::Up => (97, 0x24, 43),
                Direction::Left => (64, 0x25, 44),
                Direction::Down => (97, 0x27, 45),
                Direction::Right => (97, 0x26, 46),
            };
            self.graphics.draw_moving_frame(frame_x, 132, position);
            self.set_state(position, state);
            return self.start_murphy_animation(position, anim, 8, false);
        }

        // Push orange disk (horizontal only)
        if self.is_idle(target, ORANGE_DISK)
            && matches!(direction, Direction::Left | Direction::Right)
        {
            if !self.is_idle(beyond, SPACE) {
                return position;
            }
            if direction == Direction::Right && self.is_idle(position + W + 1, SPACE) {
                return position;
            }
            let (beyond_state, frame_x, state, anim) = if direction == Direction::Left {
                (8, 64, 0x28, 47)
            } else {
                (1, 97, 0x29, 48)
            };
            self.set_state(beyond, beyond_state);
            self.graphics.draw_moving_frame(frame_x, 132, position);
            self.set_state(position, state);
            return self.start_murphy_animation(position, anim, 8, false);
        }

        let user_input = match direction {
            Direction::Up => UserInput::Up,
            Direction::Left => UserInput::Left,
            Direction::Down => UserInput::Down,
            Direction::Right => UserInput::Right,
        };
        if !self.check_murphy_movement_to_position(target, user_input) {
            // The obstacle was removed (e.g. explosion debris): try again
            return self.handle_murphy_direction(position, direction);
        }

        position
    }

    // ---------------------------------------------------------------------
    // updateMurphyAnimationInfo / updateMurphyAnimation
    // ---------------------------------------------------------------------

    fn update_murphy_animation_info(&mut self, position: usize, descriptor_index: usize) -> usize {
        self.states.g_current_murphy_animation = K_MURPHY_ANIMATION_DESCRIPTOR[descriptor_index];
        self.update_murphy_animation(position)
    }

    fn update_murphy_animation(&mut self, position: usize) -> usize {
        self.states.g_murphy_yawn_and_sleep_counter = 0;

        if self.states.g_murphy_counter_to_start_push_animation != 0 {
            return self.update_murphy_push_animation(position);
        }

        let animation = self.states.g_current_murphy_animation;
        let frames = K_MURPHY_ANIMATION_FRAME_COORDINATES[animation.animation_index as usize];
        let current_frame = animation.current_frame as usize;
        let point = &frames[current_frame];

        self.states.g_murphy_position_x =
            (self.states.g_murphy_position_x as i32 + animation.speed_x as i32) as usize;
        self.states.g_murphy_position_y =
            (self.states.g_murphy_position_y as i32 + animation.speed_y as i32) as usize;
        self.states.g_current_murphy_animation.current_frame += 1;

        let dst_x = ((position % W) * K_TILE_SIZE) as i32;
        let dst_y = ((position / W) * K_TILE_SIZE) as i32;
        // Offsets are expressed in the original game's 122-bytes wide screen
        let offset_x = (animation.animation_coordinates_offset % 122) as i32 * 8;
        let offset_y = (animation.animation_coordinates_offset / 122) as i32;

        self.graphics.draw_moving_sprite_frame_in_level(
            point.x as usize,
            point.y as usize,
            animation.width as usize * 8,
            animation.height as usize,
            dst_x + offset_x,
            dst_y + offset_y,
        );

        if self.states.g_is_murphy_going_through_portal != 0 {
            let portal_frames =
                K_MURPHY_ANIMATION_FRAME_COORDINATES[animation.animation_index as usize + 1];
            let point = &portal_frames[current_frame];
            let offset_x = (animation.animation_coordinates_offset_increment % 122) as i32 * 8;
            let offset_y = (animation.animation_coordinates_offset_increment / 122) as i32;
            self.graphics.draw_moving_sprite_frame_in_level(
                point.x as usize,
                point.y as usize,
                animation.width as usize * 8,
                animation.height as usize,
                dst_x + offset_x,
                dst_y + offset_y,
            );
        } else {
            self.states
                .g_current_murphy_animation
                .animation_coordinates_offset += animation.animation_coordinates_offset_increment;
        }

        if (self.states.g_current_murphy_animation.current_frame as usize) < frames.len() {
            return position;
        }

        // Animation finished
        self.states.g_murphy_tile_x =
            (self.states.g_murphy_tile_x as i32 + animation.speed_x as i32 / 2) as usize;
        self.states.g_murphy_tile_y =
            (self.states.g_murphy_tile_y as i32 + animation.speed_y as i32 / 2) as usize;

        let previous_state = self.state_at(position);
        self.set_state(position, 0);

        self.finish_murphy_animation(position, previous_state)
    }

    /// Updates the level once a Murphy animation is over, depending on what he was doing.
    fn finish_murphy_animation(&mut self, position: usize, previous_state: u8) -> usize {
        let above = position - W;
        let below = position + W;
        let left = position - 1;
        let right = position + 1;

        match previous_state {
            // Moved / ate base / collected infotron, coming from below, the right, above, the left
            1 | 5 | 9 | 2 | 6 | 10 => {
                if previous_state >= 9 {
                    self.collect_infotron();
                }
                self.set_tile(position, MURPHY, 0);
                let from = if previous_state % 4 == 1 {
                    below
                } else {
                    right
                };
                self.handle_murphy_collision_after_movement(from);
                position
            }
            3 | 7 | 11 => {
                if previous_state == 11 {
                    self.collect_infotron();
                }
                self.clear_unless_exploding(above);
                self.set_tile(position, MURPHY, 0);
                position
            }
            4 | 8 | 12 => {
                if previous_state == 12 {
                    self.collect_infotron();
                }
                self.handle_murphy_collision_after_movement(left);
                self.set_tile(position, MURPHY, 0);
                position
            }
            // Exit
            13 => {
                self.states.g_should_exit_level = true;
                position
            }
            // Zonk pushed left / right
            14 => {
                self.clear_unless_exploding(position);
                self.set_tile(left, MURPHY, 0);
                self.set_tile(position - 2, ZONK, 0);
                self.handle_zonk_pushed_by_murphy(position - 2);
                position - 1
            }
            15 => {
                self.clear_unless_exploding(position);
                self.set_tile(right, MURPHY, 0);
                self.set_tile(position + 2, ZONK, 0);
                self.handle_zonk_pushed_by_murphy(position + 2);
                position + 1
            }
            // Snapped base (16..=19) or infotron (20..=23) without moving
            16..=23 => {
                if previous_state >= 20 {
                    self.collect_infotron();
                }
                let target = match previous_state % 4 {
                    0 => above,
                    1 => left,
                    2 => below,
                    _ => right,
                };
                self.clear_unless_exploding(target);
                position
            }
            // Went through a port
            24..=27 => {
                let (port, new_position) = match previous_state {
                    24 => (above, position - 2 * W),
                    25 => (left, position - 2),
                    26 => (below, position + 2 * W),
                    _ => (right, position + 2),
                };
                self.clear_unless_exploding(position);
                self.set_tile(new_position, MURPHY, 0);
                self.states.g_is_murphy_going_through_portal = 0;
                if self.state_at(port) == 1 {
                    self.update_special_port(port);
                }
                new_position
            }
            // Red disk collected while moving up / down
            28 => {
                self.clear_unless_exploding(position);
                self.set_tile(above, MURPHY, 0);
                self.decrease_remaining_red_disks_if_needed(above);
                above
            }
            30 => {
                self.clear_unless_exploding(position);
                self.set_tile(below, MURPHY, 0);
                self.decrease_remaining_red_disks_if_needed(below);
                below
            }
            // Red disk collected while moving left / right
            29 => {
                self.clear_unless_exploding(right);
                self.set_tile(position, MURPHY, 0);
                self.decrease_remaining_red_disks_if_needed(position);
                position
            }
            31 => {
                self.clear_unless_exploding(left);
                self.set_tile(position, MURPHY, 0);
                self.decrease_remaining_red_disks_if_needed(position);
                position
            }
            // Red disk snapped
            32..=35 => {
                let target = match previous_state {
                    32 => above,
                    33 => left,
                    34 => below,
                    _ => right,
                };
                self.clear_unless_exploding(target);
                self.decrease_remaining_red_disks_if_needed(target);
                position
            }
            // Yellow disk pushed
            36..=39 => {
                let (next, beyond) = match previous_state {
                    36 => (above, position - 2 * W),
                    37 => (left, position - 2),
                    39 => (below, position + 2 * W),
                    _ => (right, position + 2),
                };
                self.clear_unless_exploding(position);
                self.set_tile(next, MURPHY, 0);
                self.set_tile(beyond, YELLOW_DISK, 0);
                next
            }
            // Orange disk pushed
            40 => {
                self.clear_unless_exploding(position);
                self.set_tile(left, MURPHY, 0);
                self.set_tile(position - 2, ORANGE_DISK, 0);
                left
            }
            41 => {
                self.clear_unless_exploding(position);
                self.set_tile(right, MURPHY, 0);
                self.set_tile(position + 2, ORANGE_DISK, 0);
                if self.is_idle(position + W + 2, SPACE) {
                    self.set_state(position + 2, 0x20);
                    self.set_state(position + W + 2, 8);
                }
                right
            }
            // Red disk planted
            42 => {
                self.set_tile(position, MURPHY, 0);
                self.states.g_planted_red_disk_countdown = 2;
                self.states.g_number_of_remaining_red_disks -= 1;
                self.draw_number_of_remaining_red_disks();
                self.sounds.play_push_sound();
                position
            }
            _ => {
                self.states.g_should_exit_level = true;
                position
            }
        }
    }

    fn collect_infotron(&mut self) {
        if self.states.g_number_of_remaining_infotrons > 0 {
            self.states.g_number_of_remaining_infotrons -= 1;
        }
        self.draw_number_of_remaining_infotrons();
    }

    /// Murphy is pushing something and waits before the push animation actually starts.
    fn update_murphy_push_animation(&mut self, position: usize) -> usize {
        self.states.g_murphy_counter_to_start_push_animation -= 1;
        if self.states.g_murphy_counter_to_start_push_animation == 0 {
            self.sounds.play_push_sound();
        }

        let state = self.state_at(position);
        let input = self.current_user_input();

        // (input that keeps pushing, pushed object position, object, position behind it)
        let push = match state {
            0x0E => Some((UserInput::Left, position - 1, ZONK, position - 2)),
            0x0F => Some((UserInput::Right, position + 1, ZONK, position + 2)),
            0x28 => Some((UserInput::Left, position - 1, ORANGE_DISK, position - 2)),
            0x29 => Some((UserInput::Right, position + 1, ORANGE_DISK, position + 2)),
            0x24 => Some((UserInput::Up, position - W, YELLOW_DISK, position - 2 * W)),
            0x25 => Some((UserInput::Left, position - 1, YELLOW_DISK, position - 2)),
            0x27 => Some((UserInput::Down, position + W, YELLOW_DISK, position + 2 * W)),
            0x26 => Some((UserInput::Right, position + 1, YELLOW_DISK, position + 2)),
            _ => None,
        };

        if let Some((push_input, object_position, object, behind)) = push {
            if input == push_input && self.is_idle(object_position, object) {
                return position;
            }
            // Push cancelled: put everything back
            self.set_tile(position, MURPHY, 0);
            self.set_tile(object_position, object, 0);
            self.clear_unless_exploding(behind);
            self.graphics.draw_moving_frame(304, 132, position);
            return position;
        }

        if state == 0x2A {
            if input == UserInput::SpaceOnly {
                if self.states.g_murphy_counter_to_start_push_animation > 0x20 {
                    return position;
                }
                self.graphics.draw_moving_frame(288, 132, position);
                self.states.g_planted_red_disk_countdown = 1;
                return position;
            }
            self.set_tile(position, MURPHY, 0);
            self.graphics.draw_moving_frame(304, 132, position);
            self.states.g_planted_red_disk_countdown = 0;
        }

        position
    }

    // ---------------------------------------------------------------------
    // Helpers called by Murphy's logic
    // ---------------------------------------------------------------------

    /// Returns false when the target position became free and the move can be retried.
    fn check_murphy_movement_to_position(
        &mut self,
        position: usize,
        user_input: UserInput,
    ) -> bool {
        let tile = self.tile_at(position);
        let state = self.state_at(position);

        if (state == 0xFF && tile == 0xFF) || (state == 0xAA && tile == 0xAA) || state == 0 {
            return true;
        }

        if tile == ZONK {
            let state_type = state & 0xF0;
            let is_harmless = match user_input {
                UserInput::Left => matches!(state_type, 0x20 | 0x40 | 0x50 | 0x70),
                UserInput::Right => matches!(state_type, 0x30 | 0x40 | 0x60 | 0x70),
                _ => false,
            };
            if !is_harmless {
                self.detonate_big_explosion(position);
            }
            return true;
        }

        if tile == EXPLOSION {
            if (state & 0x80) != 0 || state < 4 {
                self.detonate_big_explosion(position);
                return true;
            }
            self.set_tile(position, SPACE, 0);
            return false;
        }

        if [ORANGE_DISK, PORT_RIGHT, PORT_DOWN, PORT_LEFT, PORT_UP].contains(&tile) {
            return true;
        }

        self.detonate_big_explosion(position);
        true
    }

    /// Makes objects above the tile Murphy just left start falling or sliding.
    fn handle_murphy_collision_after_movement(&mut self, position: usize) {
        self.clear_unless_exploding(position);

        let above = position - W;
        let above_left = above - 1;
        let above_right = above + 1;
        let left = position - 1;
        let right = position + 1;

        let is_rounded = |game: &Self, p: usize| {
            game.is_idle(p, ZONK) || game.is_idle(p, INFOTRON) || game.is_idle(p, CHIP)
        };

        let above_is_free = self.is_idle(above, SPACE)
            || (self.state_at(above) == 0x99 && self.tile_at(above) == 0x99);

        if above_is_free {
            if (self.is_idle(above_left, ZONK) || self.is_idle(above_left, INFOTRON))
                && is_rounded(self, left)
            {
                self.set_state(above_left, 0x60);
                self.set_tile(above, 0x88, 0x88);
                return;
            }
            if (self.is_idle(above_right, ZONK) || self.is_idle(above_right, INFOTRON))
                && is_rounded(self, right)
            {
                self.set_state(above_right, 0x50);
                self.set_tile(above, 0x88, 0x88);
            }
        } else if self.is_idle(above, ZONK) || self.is_idle(above, INFOTRON) {
            self.set_state(above, 0x40);
        }
    }

    fn update_special_port(&mut self, position: usize) {
        let level: &Level = &self.states.g_current_level;
        let number_of_ports = self.states.g_number_of_special_ports as usize;
        let position_in_bytes = (position * 2) as u16;

        let port = level.special_ports_info[..number_of_ports.min(level.special_ports_info.len())]
            .iter()
            .find(|port| port.position == position_in_bytes) // already big-endian (swap16 in C)
            .copied();

        if let Some(port) = port {
            self.states.g_is_gravity_enabled = port.gravity;
            self.states.g_are_zonks_frozen = port.freeze_zonks;
            self.states.g_are_enemies_frozen = port.freeze_enemies != 0;
        }
    }

    fn decrease_remaining_red_disks_if_needed(&mut self, position: usize) {
        // word_59B73 is the command line "infinite red disk" cheat, not supported
        if self.states.g_planted_red_disk_countdown != 0
            && self.states.g_planted_red_disk_position as usize == position
        {
            return;
        }
        self.states.g_number_of_remaining_red_disks += 1;
        self.draw_number_of_remaining_red_disks();
    }

    fn draw_number_of_remaining_red_disks(&mut self) {
        let count = self.states.g_number_of_remaining_red_disks;
        let color = if count != 0 { 6 } else { 8 };
        self.graphics.draw_text_with_chars8_font_to_game_panel(
            304,
            14,
            color,
            format!("{:02}", count % 100),
        );
        self.states.g_additional_info_in_game_panel_frame_counter = 0x46;
    }

    fn detonate_yellow_disks(&mut self) {
        self.states.g_terminal_max_frames_to_next_scroll = 7;
        self.states.g_are_yellow_disks_detonated = true;
        for i in 0..K_LEVEL_SIZE {
            if self.is_idle(i, YELLOW_DISK) {
                self.detonate_big_explosion(i);
            }
        }
    }

    fn handle_zonk_pushed_by_murphy(&mut self, position: usize) {
        let below = self.tile_at(position + W);
        if below == SNIK_SNAK || below == 0xBB {
            self.detonate_big_explosion(position + W);
        }
    }

    /// TODO: explosions are not ported yet. For now an explosion only matters when it
    /// hits Murphy: the level is failed and left after the usual delay.
    pub(super) fn detonate_big_explosion(&mut self, position: usize) {
        log::debug!("detonate_big_explosion({position}) not implemented yet");
        let murphy = self.states.g_murphy_location;
        let hits_murphy = (position as i32 - murphy as i32).abs() <= 1
            || (position as i32 - murphy as i32 - W as i32).abs() <= 1
            || (position as i32 - murphy as i32 + W as i32).abs() <= 1;
        if hits_murphy && self.states.g_quit_level_countdown == 0 {
            self.states.g_quit_level_countdown = 0x40;
        }
    }
}
