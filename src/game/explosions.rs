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

//! Explosions, explosion timers and planted red disks.
//! Ported from open-supaplex (detonateBigExplosion, detonateBigExplosionTile,
//! detonateZonk, sub_4AA34, sub_4AAB4, updateExplosionTiles,
//! updateExplosionTimers, updatePlantedRedDisk).
//!
//! An explosion turns the 3x3 tiles around its center into `Explosion` tiles.
//! Their state is the animation frame: 0..=7 for a regular explosion (leaves an
//! empty tile), 0x80..=0x88 for an electron explosion (leaves an infotron).
//! Explosive objects caught in it (disks, snik snaks, electrons) get an explosion
//! timer and detonate a few frames later, which makes chain reactions.

use super::Game;
use super::murphy::*;
use crate::game::animation::{
    K_INFOTRON_EXPLOSION_ANIMATION_FRAME_COORDINATES,
    K_REGULAR_EXPLOSION_ANIMATION_FRAME_COORDINATES,
};
use crate::game::globals::*;
use crate::game::graphics::K_TILE_SIZE;

const EXPLOSION_TILE: u8 = LevelTileType::Explosion as u8;
const HARDWARE: u8 = LevelTileType::Hardware as u8;
const ELECTRON_TILE: u8 = LevelTileType::Electron as u8;
const ORANGE_DISK_TILE: u8 = LevelTileType::OrangeDisk as u8;
const YELLOW_DISK_TILE: u8 = LevelTileType::YellowDisk as u8;
const SNIK_SNAK_TILE: u8 = LevelTileType::SnikSnak as u8;

/// Frames before an explosive object caught in an explosion detonates.
const K_EXPLOSION_TIMER: i8 = 13;

impl Game<'_> {
    fn explosion_timer(&self, position: usize) -> i8 {
        self.states.g_current_level_state.explosion_timer(position)
    }

    fn set_explosion_timer(&mut self, position: usize, timer: i8) {
        self.states
            .g_current_level_state
            .set_explosion_timer(position, timer);
    }

    /// Detonates a 3x3 explosion centered on `position`.
    pub(super) fn detonate_big_explosion(&mut self, position: usize) {
        let tile = self.tile_at(position);
        if tile == HARDWARE {
            return;
        }

        self.states.g_is_explosion_started = true;

        if tile == MURPHY {
            self.states.g_should_kill_murphy = true;
        }

        // An electron explosion leaves infotrons behind
        let (new_tile, new_state, timer) = if tile == ELECTRON_TILE {
            (EXPLOSION_TILE, 0x80, -K_EXPLOSION_TIMER)
        } else {
            (EXPLOSION_TILE, 0, K_EXPLOSION_TIMER)
        };

        for neighbour in [
            position - W - 1,
            position - W,
            position - W + 1,
            position - 1,
        ] {
            self.detonate_big_explosion_tile(neighbour, new_tile, new_state, timer);
        }
        self.set_tile(position, new_tile, new_state);
        for neighbour in [
            position + 1,
            position + W - 1,
            position + W,
            position + W + 1,
        ] {
            self.detonate_big_explosion_tile(neighbour, new_tile, new_state, timer);
        }

        self.sounds.play_explosion_sound();
    }

    fn detonate_big_explosion_tile(
        &mut self,
        position: usize,
        mut new_tile: u8,
        mut new_state: u8,
        mut timer: i8,
    ) {
        let tile = self.tile_at(position);

        match tile {
            ORANGE_DISK_TILE | YELLOW_DISK_TILE | SNIK_SNAK_TILE => {
                // Will explode in turn
                self.set_explosion_timer(position, timer);
            }
            ZONK => {
                self.detonate_falling_object(position, new_state, new_tile, true);
                return;
            }
            INFOTRON => {
                self.detonate_falling_object(position, new_state, new_tile, false);
                return;
            }
            ELECTRON_TILE => {
                timer = -timer;
                new_state = 0x80;
                new_tile = EXPLOSION_TILE;
                self.set_explosion_timer(position, timer);
            }
            MURPHY => {
                self.states.g_should_kill_murphy = true;
                self.set_explosion_timer(position, timer);
            }
            _ => (),
        }

        if tile != HARDWARE {
            self.set_tile(position, new_tile, new_state);
        }
    }

    /// Port of detonateZonk / sub_4AA34: a zonk or infotron caught in an explosion
    /// in the middle of a movement also frees the tiles it had reserved.
    fn detonate_falling_object(&mut self, position: usize, state: u8, tile: u8, is_zonk: bool) {
        let state_type = self.state_at(position) & 0xF0;
        self.set_tile(position, tile, state);

        let below = position + W;
        let below_reserved = self.state_at(below) == 0x99 && self.tile_at(below) == 0x99;

        match state_type {
            0x10 | 0x70 => {
                self.clear_reserved_tile(position - W);
                if below_reserved {
                    self.clear_reserved_tile(below);
                }
            }
            0x20 => {
                self.clear_reserved_tile(position + 1);
                if is_zonk || below_reserved {
                    self.clear_reserved_tile(below);
                }
            }
            0x30 => {
                self.clear_reserved_tile(position - 1);
                if is_zonk || below_reserved {
                    self.clear_reserved_tile(below);
                }
            }
            0x50 => self.clear_reserved_tile(position - 1),
            0x60 => self.clear_reserved_tile(position + 1),
            _ => (),
        }
    }

    /// Port of sub_4AAB4: empties a tile and erases it on screen.
    fn clear_reserved_tile(&mut self, position: usize) {
        if self.tile_at(position) == EXPLOSION_TILE {
            return;
        }
        self.set_tile(position, SPACE, 0);
        let dst_x = ((position % W) * K_TILE_SIZE) as i32;
        let dst_y = ((position / W) * K_TILE_SIZE) as i32;
        self.graphics.draw_moving_sprite_frame_in_level(
            0,
            32,
            K_TILE_SIZE,
            K_TILE_SIZE,
            dst_x,
            dst_y,
        );
    }

    /// Animates an explosion tile (one frame every 4 game iterations).
    pub(super) fn update_explosion_tiles(&mut self, position: usize) {
        if self.tile_at(position) != EXPLOSION_TILE {
            return;
        }
        if (self.states.g_frame_counter & 3) != 0 {
            return;
        }

        let state = self.state_at(position);
        if (state & 0x80) != 0 {
            // Electron explosion: ends with an infotron
            let next = state + 1;
            if next != 0x89 {
                self.set_state(position, next);
                let point =
                    &K_INFOTRON_EXPLOSION_ANIMATION_FRAME_COORDINATES[(state & 0xF) as usize];
                self.graphics
                    .draw_moving_frame(point.x as usize, point.y as usize, position);
            } else {
                self.set_tile(position, INFOTRON, 0);
                self.states.g_is_explosion_started = false;
            }
        } else {
            self.set_state(position, state + 1);
            let point = &K_REGULAR_EXPLOSION_ANIMATION_FRAME_COORDINATES[state as usize];
            self.graphics
                .draw_moving_frame(point.x as usize, point.y as usize, position);
            if state + 1 == 8 {
                self.set_tile(position, SPACE, 0);
                self.states.g_is_explosion_started = false;
            }
        }
    }

    /// Counts down the explosion timers set by previous explosions.
    /// Negative timers are electrons: they explode into infotrons.
    pub(super) fn update_explosion_timers(&mut self) {
        for i in 0..K_LEVEL_SIZE {
            let timer = self.explosion_timer(i);
            if timer == 0 {
                continue;
            }
            if timer < 0 {
                self.set_explosion_timer(i, timer + 1);
                if timer + 1 == 0 {
                    self.set_tile(i, ELECTRON_TILE, 0xFF);
                    self.detonate_big_explosion(i);
                }
            } else {
                self.set_explosion_timer(i, timer - 1);
                if timer - 1 == 0 {
                    self.detonate_big_explosion(i);
                }
            }
        }
    }

    /// A red disk planted by Murphy blinks, then explodes.
    pub(super) fn update_planted_red_disk(&mut self) {
        if self.states.g_planted_red_disk_countdown <= 1 {
            return;
        }

        let position = self.states.g_planted_red_disk_position;
        if self.is_idle(position, SPACE) {
            self.set_tile(position, RED_DISK, 0);
        }
        self.graphics.draw_moving_frame(256, 164, position);

        self.states.g_planted_red_disk_countdown += 1;
        if self.states.g_planted_red_disk_countdown >= 0x28 {
            self.detonate_big_explosion(position);
            self.states.g_planted_red_disk_countdown = 0;
        }
    }
}
