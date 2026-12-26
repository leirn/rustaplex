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

//! Enemies: snik snaks and electrons.
//! Ported from open-supaplex (updateSnikSnakTiles, updateSnikSnakTurnLeft/Right,
//! updateSnikSnakMovement*, and the equivalent updateElectron* functions).
//!
//! Both enemies follow the wall on their left and share exactly the same logic in
//! the original game (the electron functions are the snik snak ones with other
//! names). They only differ by their sprites and by how they react when they run
//! into Murphy: a snik snak spares him while he is going through a port, an
//! electron does not.
//!
//! Enemy tile states:
//! - 0x00..=0x07 turning left (0 = facing up, 2 = left, 4 = down, 6 = right)
//! - 0x08..=0x0F turning right (8 = facing up, 0xA = right, 0xC = down, 0xE = left)
//! - 0x10..=0x17 moving up, 0x18..=0x1F left, 0x20..=0x27 down, 0x28..=0x2F right
//!
//! While moving, the tile being left is marked with tile 0xBB and state 1 (up),
//! 2 (left), 3 (down) or 4 (right).

use super::Game;
use super::murphy::*;
use crate::game::animation::{
    K_ELECTRON_ANIMATION_FRAME_COORDINATES, K_SNIK_SNAK_ANIMATION_FRAME_COORDINATES, Point,
};
use crate::game::globals::*;
use crate::game::graphics::K_TILE_SIZE;

const EXPLOSION_TILE: u8 = LevelTileType::Explosion as u8;
const ELECTRON_TILE: u8 = LevelTileType::Electron as u8;

/// Vertical movement offsets (i * 122 in the original 122-bytes wide screen).
const K_FALL_ANIMATION_GRAVITY_OFFSETS: [u16; 18] = [
    0x0000, 0x007A, 0x00F4, 0x016E, 0x01E8, 0x0262, 0x02DC, 0x0356, 0x03D0, 0x044A, 0x04C4, 0x053E,
    0x05B8, 0x0632, 0x06AC, 0x0726, 0x07A0, 0x081A,
];

/// Murphy states while going through a port: a snik snak does not kill him then.
const MURPHY_IN_PORT_STATES: [u8; 4] = [0x18, 0x19, 0x1A, 0x1B];

#[derive(Clone, Copy, PartialEq)]
enum Enemy {
    SnikSnak,
    Electron,
}

#[derive(Clone, Copy, PartialEq)]
enum Heading {
    Up,
    Left,
    Down,
    Right,
}

impl Enemy {
    fn tile(self) -> u8 {
        match self {
            Enemy::SnikSnak => SNIK_SNAK,
            Enemy::Electron => ELECTRON_TILE,
        }
    }

    fn frames(self) -> &'static [Point; 48] {
        match self {
            Enemy::SnikSnak => &K_SNIK_SNAK_ANIMATION_FRAME_COORDINATES,
            Enemy::Electron => &K_ELECTRON_ANIMATION_FRAME_COORDINATES,
        }
    }
}

impl Heading {
    fn offset(self, position: usize) -> usize {
        match self {
            Heading::Up => position - W,
            Heading::Left => position - 1,
            Heading::Down => position + W,
            Heading::Right => position + 1,
        }
    }

    /// Moving state of the tile ahead, and marker state of the tile being left.
    fn moving_states(self) -> (u8, u8) {
        match self {
            Heading::Up => (0x10, 1),
            Heading::Left => (0x18, 2),
            Heading::Down => (0x20, 3),
            Heading::Right => (0x28, 4),
        }
    }
}

impl Game<'_> {
    pub(super) fn update_snik_snak_tiles(&mut self, position: usize) {
        self.update_enemy_tiles(position, Enemy::SnikSnak);
    }

    pub(super) fn update_electron_tiles(&mut self, position: usize) {
        self.update_enemy_tiles(position, Enemy::Electron);
    }

    fn update_enemy_tiles(&mut self, position: usize, enemy: Enemy) {
        // Only 1 freezes them: special ports can hold other values
        if self.states.g_are_enemies_frozen == 1 {
            return;
        }
        if self.tile_at(position) != enemy.tile() {
            return;
        }

        let frame = self.state_at(position);
        match frame {
            0x00..=0x07 => self.update_enemy_turn(position, frame, enemy, false),
            0x08..=0x0F => self.update_enemy_turn(position, frame, enemy, true),
            0x10..=0x17 => self.update_enemy_movement(position, frame, enemy, Heading::Up),
            0x18..=0x1F => self.update_enemy_movement(position, frame, enemy, Heading::Left),
            0x20..=0x27 => self.update_enemy_movement(position, frame, enemy, Heading::Down),
            0x28..=0x2F => self.update_enemy_movement(position, frame, enemy, Heading::Right),
            _ => (),
        }
    }

    /// Starts moving towards `heading`: the current tile becomes a 0xBB marker.
    fn start_enemy_movement(&mut self, position: usize, enemy: Enemy, heading: Heading) {
        let (moving_state, marker_state) = heading.moving_states();
        self.set_tile(position, 0xBB, marker_state);
        self.set_tile(heading.offset(position), enemy.tile(), moving_state);
    }

    /// Port of update{SnikSnak,Electron}Turn{Left,Right}.
    fn update_enemy_turn(&mut self, position: usize, frame: u8, enemy: Enemy, turning_right: bool) {
        let value = self.states.g_frame_counter & 3;
        if value == 0 {
            let point = &enemy.frames()[frame as usize];
            self.graphics
                .draw_moving_frame(point.x as usize, point.y as usize, position);
            let mut next = (frame + 1) & 7;
            if turning_right {
                next |= 8;
            }
            self.set_state(position, next);
            return;
        } else if value != 3 {
            return;
        }

        // Every 4 frames, when facing a direction, try to move forward
        let heading = match (self.state_at(position), turning_right) {
            (0, false) | (8, true) => Heading::Up,
            (2, false) | (0xE, true) => Heading::Left,
            (4, false) | (0xC, true) => Heading::Down,
            (6, false) | (0xA, true) => Heading::Right,
            _ => return,
        };

        let ahead = heading.offset(position);
        if self.is_idle(ahead, SPACE) {
            self.start_enemy_movement(position, enemy, heading);
            return;
        }
        if self.tile_at(ahead) != MURPHY {
            return;
        }
        if enemy == Enemy::SnikSnak && MURPHY_IN_PORT_STATES.contains(&self.state_at(ahead)) {
            return;
        }
        self.detonate_big_explosion(position);
    }

    /// Port of update{SnikSnak,Electron}Movement{Up,Left,Down,Right}.
    fn update_enemy_movement(
        &mut self,
        position: usize,
        frame: u8,
        enemy: Enemy,
        heading: Heading,
    ) {
        let point = &enemy.frames()[frame as usize];
        let (moving_state, _) = heading.moving_states();

        // Draw the frame and compute the step (1..=8) of the movement
        let step = match heading {
            Heading::Up | Heading::Down => {
                let (index, from, sign, step) = if heading == Heading::Up {
                    // frame - 15: steps 1..=8, offsets 1..=8
                    let step = frame - 0x0F;
                    (step as usize, position + W, -1, step)
                } else {
                    // frame - 0x20: offsets 0..=7, then step + 1
                    let index = frame - 0x20;
                    (index as usize, position - W, 1, index + 1)
                };
                let offset = K_FALL_ANIMATION_GRAVITY_OFFSETS[index];
                let dst_x = ((from % W) * K_TILE_SIZE) as i32 + sign * (offset % 122) as i32 * 2;
                let dst_y = ((from / W) * K_TILE_SIZE) as i32 + sign * (offset / 122) as i32 * 2;
                self.graphics.draw_moving_sprite_frame_in_level(
                    point.x as usize,
                    point.y as usize,
                    K_TILE_SIZE,
                    K_TILE_SIZE + 2,
                    dst_x,
                    dst_y,
                );
                step
            }
            Heading::Left | Heading::Right => {
                let from = if heading == Heading::Left {
                    position
                } else {
                    position - 1
                };
                let dst_x = ((from % W) * K_TILE_SIZE) as i32;
                let dst_y = ((from / W) * K_TILE_SIZE) as i32;
                self.graphics.draw_moving_sprite_frame_in_level(
                    point.x as usize,
                    point.y as usize,
                    K_TILE_SIZE * 2,
                    K_TILE_SIZE,
                    dst_x,
                    dst_y,
                );
                (frame & 7) + 1
            }
        };

        // Tile left behind
        let behind = match heading {
            Heading::Up => position + W,
            Heading::Left => position + 1,
            Heading::Down => position - W,
            Heading::Right => position - 1,
        };
        if step == 7 && self.tile_at(behind) != EXPLOSION_TILE {
            self.set_tile(behind, SPACE, 0);
        }

        if step < 8 {
            self.set_state(position, step + moving_state);
            return;
        }

        // Movement finished: follow the wall on the left
        self.set_tile(position, enemy.tile(), 0);

        // (tile on the left, turn-left state, tile on the right, turn-right state)
        let (left_side, turn_left_state, right_side, turn_right_state) = match heading {
            Heading::Up => (position - 1, 1, position + 1, 9),
            Heading::Left => (position + W, 3, position - W, 0xF),
            Heading::Down => (position + 1, 5, position - 1, 0xD),
            Heading::Right => (position - W, 7, position + W, 0xB),
        };

        if self.is_idle(left_side, SPACE) || self.tile_at(left_side) == MURPHY {
            self.set_state(position, turn_left_state);
            return;
        }

        let ahead = heading.offset(position);
        if self.is_idle(ahead, SPACE) {
            self.start_enemy_movement(position, enemy, heading);
            return;
        }
        if self.tile_at(ahead) == MURPHY {
            self.detonate_big_explosion(position);
            return;
        }

        if self.is_idle(right_side, SPACE) || self.tile_at(right_side) == MURPHY {
            self.set_state(position, turn_right_state);
            return;
        }

        self.set_state(position, turn_left_state);
    }
}
