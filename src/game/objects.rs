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

//! Falling objects (zonks, infotrons, orange disks), terminals and bugs, and the
//! dispatch of all moving objects.
//! Ported from open-supaplex (updateZonkTiles, updateInfotronTiles,
//! handleZonkStateAfterFallingOneTile, handleInfotronStateAfterFallingOneTile).
//!
//! The tile `state` of a falling object encodes what it is doing:
//! - 0x10..=0x17 falling one tile (8 frames)
//! - 0x20..=0x27 / 0x30..=0x37 finishing a slide to the left / right
//! - 0x40..=0x41 about to fall
//! - 0x50..=0x51 / 0x60..=0x61 about to slide to the left / right
//! - 0x70 falling, needs to move to the tile below
//!
//! Special tiles used as markers: 0x88 (tile reserved for a sliding object),
//! 0x99 (tile reserved for a falling object), 0xAA (tile being freed by a slide),
//! 0xFF (tile being left).

use super::Game;
use super::murphy::*;
use crate::game::animation::K_BUG_FRAME_COORDINATES;
use crate::game::animation::{
    K_INFOTRON_SLIDE_LEFT_ANIMATION_FRAME_COORDINATES,
    K_INFOTRON_SLIDE_RIGHT_ANIMATION_FRAME_COORDINATES,
    K_ZONK_SLIDE_LEFT_ANIMATION_FRAME_COORDINATES, K_ZONK_SLIDE_RIGHT_ANIMATION_FRAME_COORDINATES,
    Point,
};
use crate::game::globals::*;
use crate::game::graphics::K_TILE_SIZE;

const ELECTRON: u8 = LevelTileType::Electron as u8;
const RED_DISK_TILE: u8 = LevelTileType::RedDisk as u8;
const SNIK_SNAK_TILE: u8 = LevelTileType::SnikSnak as u8;
const YELLOW_DISK_TILE: u8 = LevelTileType::YellowDisk as u8;
const ORANGE_DISK_TILE: u8 = LevelTileType::OrangeDisk as u8;

/// Vertical offset (in pixels) of each frame of the fall animation.
/// The original table is expressed in a 122-bytes wide screen, so it is i * 122.
const K_FALL_ANIMATION_GRAVITY_OFFSETS: [u16; 18] = [
    0x0000, 0x007A, 0x00F4, 0x016E, 0x01E8, 0x0262, 0x02DC, 0x0356, 0x03D0, 0x044A, 0x04C4, 0x053E,
    0x05B8, 0x0632, 0x06AC, 0x0726, 0x07A0, 0x081A,
];

/// Murphy states during which a falling object does not hurt him (pushing).
const MURPHY_PUSHING_STATES: [u8; 6] = [0xE, 0xF, 0x28, 0x29, 0x25, 0x26];

#[derive(Clone, Copy, PartialEq)]
enum FallingObject {
    Zonk,
    Infotron,
}

impl FallingObject {
    fn tile(self) -> u8 {
        match self {
            FallingObject::Zonk => ZONK,
            FallingObject::Infotron => INFOTRON,
        }
    }

    fn slide_left_frames(self) -> &'static [Point; 8] {
        match self {
            FallingObject::Zonk => &K_ZONK_SLIDE_LEFT_ANIMATION_FRAME_COORDINATES,
            FallingObject::Infotron => &K_INFOTRON_SLIDE_LEFT_ANIMATION_FRAME_COORDINATES,
        }
    }

    fn slide_right_frames(self) -> &'static [Point; 8] {
        match self {
            FallingObject::Zonk => &K_ZONK_SLIDE_RIGHT_ANIMATION_FRAME_COORDINATES,
            FallingObject::Infotron => &K_INFOTRON_SLIDE_RIGHT_ANIMATION_FRAME_COORDINATES,
        }
    }

    /// Sprite drawn while falling, in MOVING.DAT
    fn fall_sprite(self) -> (usize, usize) {
        match self {
            FallingObject::Zonk => (224, 82),
            FallingObject::Infotron => (240, 178),
        }
    }
}

impl Game<'_> {
    /// Calls the update function of every object of the level that can move
    /// (movingFunctions in open-supaplex). Only zonks and infotrons are ported.
    pub(super) fn update_moving_tiles(&mut self) {
        // Collect first: updating an object can change the tiles after it.
        let mut moving = Vec::new();
        for i in (W + 1)..(K_LEVEL_SIZE - W - 1) {
            let tile = self.tile_at(i);
            if (tile & LevelTileType::SportRight as u8) == 0 || tile >= 0x20 {
                continue;
            }
            if tile == ZONK
                || tile == INFOTRON
                || tile == SNIK_SNAK
                || tile == LevelTileType::Electron as u8
                || tile == LevelTileType::Explosion as u8
                || tile == ORANGE_DISK_TILE
                || tile == TERMINAL
                || tile == BUG
            {
                moving.push((i, tile));
            }
        }

        for (position, tile) in moving {
            match tile {
                ZONK => self.update_zonk_tiles(position),
                INFOTRON => self.update_infotron_tiles(position),
                SNIK_SNAK => self.update_snik_snak_tiles(position),
                ORANGE_DISK_TILE => self.update_orange_disk_tiles(position),
                TERMINAL => self.update_terminal_tiles(position),
                BUG => self.update_bug_tiles(position),
                t if t == LevelTileType::Electron as u8 => self.update_electron_tiles(position),
                _ => self.update_explosion_tiles(position),
            }
        }
    }

    pub(super) fn update_zonk_tiles(&mut self, position: usize) {
        self.update_falling_object(position, FallingObject::Zonk);
    }

    pub(super) fn update_infotron_tiles(&mut self, position: usize) {
        self.update_falling_object(position, FallingObject::Infotron);
    }

    /// Free tile, or tile already reserved by / being freed from a slide.
    fn is_free_for_slide(&self, position: usize) -> bool {
        self.is_idle(position, SPACE)
            || (self.state_at(position) == 0x88 && self.tile_at(position) == 0x88)
            || (self.state_at(position) == 0xAA && self.tile_at(position) == 0xAA)
    }

    /// Something an object can roll off.
    fn is_rounded(&self, position: usize) -> bool {
        self.is_idle(position, ZONK)
            || self.is_idle(position, INFOTRON)
            || self.is_idle(position, CHIP)
    }

    fn draw_slide_frame(&mut self, frames: &[Point; 8], frame: u8, tile_position: usize) {
        let point = &frames[(frame & 0x7) as usize];
        let dst_x = ((tile_position % W) * K_TILE_SIZE) as i32;
        let dst_y = ((tile_position / W) * K_TILE_SIZE) as i32;
        self.graphics.draw_moving_sprite_frame_in_level(
            point.x as usize,
            point.y as usize,
            K_TILE_SIZE * 2,
            K_TILE_SIZE,
            dst_x,
            dst_y,
        );
    }

    fn handle_state_after_falling_one_tile(&mut self, position: usize, object: FallingObject) {
        match object {
            FallingObject::Zonk => self.handle_zonk_state_after_falling_one_tile(position),
            FallingObject::Infotron => self.handle_infotron_state_after_falling_one_tile(position),
        }
    }

    /// Shared implementation of updateZonkTiles and updateInfotronTiles.
    /// Their differences are marked with `is_zonk`.
    fn update_falling_object(&mut self, position: usize, object: FallingObject) {
        let obj = object.tile();
        let is_zonk = object == FallingObject::Zonk;
        let frozen = is_zonk && self.states.g_are_zonks_frozen == 2;

        if self.tile_at(position) != obj {
            return;
        }

        let mut position = position;
        let mut skip_first_part = false;

        if self.state_at(position) != 0 {
            skip_first_part = true;
        } else {
            if frozen {
                return;
            }
            let below = position + W;
            if self.is_idle(below, SPACE) {
                self.set_state(position, 0x40);
                skip_first_part = true;
            } else {
                if !self.is_rounded(below) {
                    return;
                }
                if self.is_free_for_slide(below - 1) && self.is_idle(position - 1, SPACE) {
                    self.set_state(position, 0x50);
                    self.set_tile(position - 1, 0x88, 0x88);
                    skip_first_part = true;
                }
            }
        }

        // Zonk only: set when the zonk lands on a tile that is exploding (loc_481C6),
        // in which case Murphy's pushing states are not checked.
        let mut skip_pushing_check = false;

        loop {
            let below = position + W;
            let left = position - 1;
            let right = position + 1;
            let below_left = below - 1;
            let below_right = below + 1;

            if !skip_first_part {
                // Try to slide to the right
                if !self.is_free_for_slide(below_right) {
                    return;
                }
                let right_is_free = self.is_idle(right, SPACE)
                    || (is_zonk
                        && self.state_at(right) == 0x99
                        && self.tile_at(right) == 0x99
                        && self.tile_at(position - W + 1) == ZONK);
                if !right_is_free {
                    return;
                }
                self.set_state(position, 0x60);
                self.set_tile(right, 0x88, 0x88);
            }
            skip_first_part = false;

            let state = self.state_at(position);
            match state & 0xF0 {
                0x10 => (), // Falling: handled below
                0x20 => {
                    // End of a slide to the left (drawn from the tile on the left)
                    self.draw_slide_frame(object.slide_left_frames(), state, position);
                    let state = self.state_at(position).wrapping_add(1);
                    if state == 0x24 {
                        self.set_tile(right, 0xAA, 0xAA);
                    }
                    if state == 0x26 {
                        self.set_state(position, state);
                        self.handle_state_after_falling_one_tile(right, object);
                    } else if state < 0x28 {
                        self.set_state(position, state);
                    } else if is_zonk {
                        self.set_tile(position, 0xFF, 0xFF);
                        self.set_tile(below, ZONK, 0x10);
                    } else {
                        self.set_tile(position, INFOTRON, 0x70);
                    }
                    return;
                }
                0x30 => {
                    // End of a slide to the right
                    self.draw_slide_frame(object.slide_right_frames(), state, position - 1);
                    let state = self.state_at(position).wrapping_add(1);
                    if state == 0x34 {
                        self.set_tile(left, 0xAA, 0xAA);
                    }
                    if state == 0x36 {
                        self.set_state(position, state);
                        self.handle_state_after_falling_one_tile(left, object);
                    } else if state < 0x38 {
                        self.set_state(position, state);
                    } else if is_zonk {
                        self.set_tile(position, 0xFF, 0xFF);
                        self.set_tile(below, ZONK, 0x10);
                    } else {
                        self.set_tile(position, INFOTRON, 0x70);
                    }
                    return;
                }
                _ if frozen => return,
                0x40 => {
                    // About to fall
                    let state = state + 1;
                    if state < 0x42 {
                        self.set_state(position, state);
                    } else if !self.is_idle(below, SPACE) {
                        self.set_state(position, state - 1);
                    } else if is_zonk {
                        self.set_tile(position, 0xFF, 0xFF);
                        self.set_tile(below, ZONK, 0x10);
                    } else {
                        self.set_tile(position, 0xFF, 0xFF);
                        self.set_tile(below, INFOTRON, 0x10);
                    }
                    return;
                }
                0x50 => {
                    // About to slide to the left
                    self.draw_slide_frame(object.slide_left_frames(), state, position - 1);
                    let state = self.state_at(position) + 1;
                    if state < 0x52 {
                        self.set_state(position, state);
                    } else if !self.is_idle(below_left, SPACE)
                        || (!self.is_idle(left, SPACE)
                            && !(self.state_at(left) == 0x88 && self.tile_at(left) == 0x88))
                    {
                        self.set_state(position, state - 1);
                    } else {
                        self.set_tile(position, 0xFF, 0xFF);
                        self.set_tile(left, obj, 0x22);
                        let marker = if is_zonk { 0xFF } else { 0x99 };
                        self.set_tile(below_left, marker, marker);
                    }
                    return;
                }
                0x60 => {
                    // About to slide to the right
                    self.draw_slide_frame(object.slide_right_frames(), state, position);
                    let state = self.state_at(position) + 1;
                    if state < 0x62 {
                        self.set_state(position, state);
                    } else if !self.is_idle(below_right, SPACE)
                        || (!self.is_idle(right, SPACE)
                            && !(self.state_at(right) == 0x88 && self.tile_at(right) == 0x88))
                    {
                        self.set_state(position, state - 1);
                    } else {
                        self.set_tile(position, 0xFF, 0xFF);
                        self.set_tile(right, obj, 0x32);
                        let marker = if is_zonk { 0xFF } else { 0x99 };
                        self.set_tile(below_right, marker, marker);
                    }
                    return;
                }
                0x70 => {
                    // Keep falling: move to the tile below
                    let below_is_free = if is_zonk {
                        // Faithful to the original condition (`&&` on state and tile)
                        self.is_idle(below, SPACE)
                            || (self.state_at(below) == 0x99 || self.tile_at(below) == 0x99)
                    } else {
                        self.is_idle(below, SPACE)
                            || (self.state_at(below) == 0x99 && self.tile_at(below) == 0x99)
                    };
                    if !below_is_free {
                        return;
                    }
                    self.set_tile(position, 0xFF, 0xFF);
                    position += W;
                    self.set_tile(position, obj, 0x10);
                }
                _ => return,
            }

            // Falling one tile
            let below = position + W;
            let left = position - 1;
            let right = position + 1;
            let below_left = below - 1;
            let below_right = below + 1;

            let offset_index = (state.wrapping_mul(2) & 0x1F) as usize;
            let offset = K_FALL_ANIMATION_GRAVITY_OFFSETS[offset_index];
            let final_position = position - W;
            let dst_x = ((final_position % W) * K_TILE_SIZE) as i32 + (offset % 122) as i32;
            let dst_y = ((final_position / W) * K_TILE_SIZE) as i32 + (offset / 122) as i32;
            let (sprite_x, sprite_y) = object.fall_sprite();
            self.graphics.draw_moving_sprite_frame_in_level(
                sprite_x,
                sprite_y,
                K_TILE_SIZE,
                K_TILE_SIZE + 2,
                dst_x,
                dst_y,
            );

            let new_state = self.state_at(position) + 1;
            if new_state == 0x16 {
                self.set_state(position, new_state);
                self.handle_state_after_falling_one_tile(position - W, object);
                return;
            } else if new_state < 0x18 {
                self.set_state(position, new_state);
                return;
            }

            // Landed on a new tile
            self.set_state(position, 0);
            if frozen {
                return;
            }

            if self.is_idle(below, SPACE)
                || (self.tile_at(below) == 0x99 && self.state_at(below) == 0x99)
            {
                self.set_tile(position, obj, 0x70);
                self.set_tile(below, 0x99, 0x99);
                return;
            }

            let below_tile = self.tile_at(below);
            let below_state = self.state_at(below);

            if below_tile == MURPHY {
                if is_zonk {
                    break;
                }
                if MURPHY_PUSHING_STATES.contains(&below_state) {
                    return;
                }
                self.detonate_big_explosion(below);
                return;
            }

            if is_zonk {
                if below_tile == SNIK_SNAK_TILE {
                    self.detonate_big_explosion(below);
                    return;
                }
                if below_tile == 0xBB && below_state == 0x2 {
                    skip_pushing_check = true;
                    break;
                }
                if below_tile == 0xBB && below_state == 0x4 {
                    if self.tile_at(below_right) == ELECTRON {
                        self.set_tile(below, ELECTRON, 0);
                    }
                    self.clear_unless_exploding(below_right);
                    self.detonate_big_explosion(below);
                    return;
                }
                if below_tile == ELECTRON {
                    self.detonate_big_explosion(below);
                    return;
                }
                if below_tile == ORANGE_DISK_TILE && below_state == 0 {
                    self.states
                        .g_current_level_state
                        .set_explosion_timer(below, 6);
                    return;
                }
            } else if (below_tile == RED_DISK_TILE && below_state == 0)
                || below_tile == SNIK_SNAK_TILE
                || below_tile == ELECTRON
                || (below_tile == YELLOW_DISK_TILE && below_state == 0)
                || (below_tile == ORANGE_DISK_TILE && below_state == 0)
            {
                self.detonate_big_explosion(below);
                return;
            }

            self.sounds.play_fall_sound();

            if !self.is_rounded(below) {
                return;
            }

            if self.is_free_for_slide(below_left) {
                if self.is_idle(left, SPACE) {
                    self.set_state(position, 0x50);
                    self.set_tile(left, 0x88, 0x88);
                    return;
                }
                // Try to slide to the right instead (back to the start of the loop)
                continue;
            }

            if self.is_free_for_slide(below_right) && self.is_idle(right, SPACE) {
                self.set_state(position, 0x60);
                self.set_tile(right, 0x88, 0x88);
            }
            return;
        }

        // Zonk fell on Murphy (or on an exploding tile)
        let below = position + W;
        let below_left = below - 1;
        if !skip_pushing_check && MURPHY_PUSHING_STATES.contains(&self.state_at(below)) {
            return;
        }
        if self.tile_at(below_left) == ELECTRON {
            self.set_tile(below, ELECTRON, 0);
        }
        self.clear_unless_exploding(below_left);
        self.detonate_big_explosion(below);
    }

    /// Port of updateOrangeDiskTiles. Orange disks fall straight down (they never
    /// roll) and explode when they land on anything but an explosion.
    ///
    /// States: 0x20..=0x21 about to fall, 0x30..=0x37 falling one tile.
    /// The tile below a falling disk is reserved with an empty tile in state 8.
    pub(super) fn update_orange_disk_tiles(&mut self, position: usize) {
        if self.tile_at(position) != ORANGE_DISK_TILE {
            return;
        }

        let below = position + W;
        let state = self.state_at(position);

        if state >= 0x30 {
            // Falling one tile
            let offset = K_FALL_ANIMATION_GRAVITY_OFFSETS[(state.wrapping_mul(2) & 0xF) as usize];
            let dst_x = ((position % W) * K_TILE_SIZE) as i32 + (offset % 122) as i32;
            let dst_y = ((position / W) * K_TILE_SIZE) as i32 + (offset / 122) as i32;
            self.graphics.draw_moving_sprite_frame_in_level(
                128,
                64,
                K_TILE_SIZE,
                K_TILE_SIZE + 2,
                dst_x,
                dst_y,
            );

            let state = state + 1;
            if (state & 7) != 0 {
                self.set_state(position, state);
                return;
            }

            // Moved down one tile
            self.set_tile(position, SPACE, 0);
            self.set_tile(below, ORANGE_DISK_TILE, 0);

            let position = below;
            let below = position + W;
            if self.is_idle(below, SPACE) {
                self.set_state(position, 0x30);
                self.set_state(below, 8);
            } else if self.tile_at(below) != LevelTileType::Explosion as u8 {
                self.detonate_big_explosion(position);
            }
            return;
        }

        if state >= 0x20 {
            // About to fall: wait while the tile below is reserved
            if !self.is_idle(below, SPACE) {
                let state = if state + 1 == 0x22 { 0x30 } else { state + 1 };
                self.set_state(position, state);
                return;
            }
            self.set_tile(position, ORANGE_DISK_TILE, 0);
            return;
        }

        if self.is_idle(below, SPACE) {
            self.set_state(position, 0x20);
            self.set_state(below, 8);
        }
    }

    /// Port of updateTerminalTiles: terminal screens scroll at random intervals,
    /// faster once the yellow disks have been detonated. The state is a negative
    /// countdown (as i8) to the next scroll.
    pub(super) fn update_terminal_tiles(&mut self, position: usize) {
        if self.tile_at(position) != TERMINAL {
            return;
        }

        let state = (self.state_at(position) as i8).wrapping_add(1);
        if state <= 0 {
            self.set_state(position, state as u8);
            return;
        }

        let value = (self.generate_random_number() & 0xFF) as u8
            & self.states.g_terminal_max_frames_to_next_scroll;
        self.set_state(position, value.wrapping_neg());
        self.graphics.scroll_terminal_screen(position);
    }

    /// Port of updateBugTiles: a bug is a base tile that sparks from time to time.
    /// Its state is the spark frame (0..=13) or, as i8, a negative countdown to the
    /// next sparks. Murphy dies if he eats a sparking bug (see murphy.rs).
    pub(super) fn update_bug_tiles(&mut self, position: usize) {
        if self.tile_at(position) != BUG {
            return;
        }
        if (self.states.g_frame_counter & 3) != 0 {
            return;
        }

        let mut frame = (self.state_at(position) as i8).wrapping_add(1);
        if frame >= 0xE {
            let value = ((self.generate_random_number() & 0xFF) as u8 & 0x3F) + 0x20;
            frame = value.wrapping_neg() as i8;
        }
        self.set_state(position, frame as u8);

        if frame < 0 {
            return;
        }

        let neighbours = [
            position - W - 1,
            position - W,
            position - W + 1,
            position - 1,
            position + 1,
            position + W - 1,
            position + W,
            position + W + 1,
        ];
        if neighbours.iter().any(|&p| self.tile_at(p) == MURPHY) {
            self.sounds.play_bug_sound();
        }

        let point = &K_BUG_FRAME_COORDINATES[frame as usize];
        self.graphics
            .draw_moving_frame(point.x as usize, point.y as usize, position);
    }

    /// Makes zonks next to the tile just freed start sliding into it.
    fn handle_zonk_state_after_falling_one_tile(&mut self, position: usize) {
        self.clear_unless_exploding(position);

        let above = position - W;
        if !self.is_idle(above, SPACE) {
            if !(self.state_at(above) == 0x99 && self.tile_at(above) == 0x99) {
                return;
            }
            if self.tile_at(above - W) != INFOTRON {
                return;
            }
        }

        if self.is_idle(above - 1, ZONK) && self.is_rounded(position - 1) {
            self.set_tile(above - 1, ZONK, 0x60);
            self.set_tile(above, 0x88, 0x88);
            return;
        }

        if self.is_idle(above + 1, ZONK) {
            if !self.is_rounded(position + 1) {
                return;
            }
            self.set_tile(above + 1, ZONK, 0x50);
            self.set_tile(above, 0x88, 0x88);
        }
    }

    /// Makes infotrons next to the tile just freed start sliding into it.
    fn handle_infotron_state_after_falling_one_tile(&mut self, position: usize) {
        self.clear_unless_exploding(position);

        let above = position - W;
        if !self.is_idle(above, SPACE) {
            if !(self.state_at(above) == 0x99 && self.tile_at(above) == 0x99) {
                return;
            }
            if self.tile_at(above - W) != ZONK {
                return;
            }
        }

        if self.is_idle(above - 1, INFOTRON) && self.is_rounded(position - 1) {
            self.set_tile(above - 1, INFOTRON, 0x60);
            self.set_tile(above, 0x88, 0x88);
            return;
        }

        if !self.is_idle(above + 1, INFOTRON) || !self.is_rounded(position + 1) {
            return;
        }
        self.set_tile(above + 1, INFOTRON, 0x50);
        self.set_tile(above, 0x88, 0x88);
    }
}
