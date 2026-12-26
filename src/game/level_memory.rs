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

//! The level as the game keeps it in memory: 344 tiles of padding, the 60x24
//! level, then the explosion timers (port of open-supaplex LevelMemory).
//!
//! Like the original, the game logic reads neighbours without bounds checks:
//! a tile left of the first one is in the padding, one past the last tile is in
//! the explosion timers. Recorded demos depend on what those reads return, so
//! positions are offsets from the first level tile, and a position computed
//! below 0 (wrapped around in a usize) reaches the padding, and beyond it the
//! memory that precedes it.

use crate::game::globals::{
    K_LEVEL_DATA_LENGTH, K_SIZE_OF_LEVEL_STATE_PRECEDING_PADDING, StatefulLevelTile,
};
use std::ops::{Index, IndexMut};

const PADDING: usize = K_SIZE_OF_LEVEL_STATE_PRECEDING_PADDING;
/// Memory before the padding. In the original it holds other game data (the
/// padding starts at offset 0x1584 of the data segment); levels without a top
/// border let Murphy reach it. It is kept zeroed here, so it reads as empty
/// space.
const OUTSIDE: usize = 0x1584 / 2;
/// Offset of the padding
const START: usize = OUTSIDE;
/// Offset of the first level tile
const LEVEL: usize = START + PADDING;
/// Outside memory, padding, level, then the explosion timers (one byte per
/// level tile, so half as many tiles)
const TOTAL: usize = LEVEL + K_LEVEL_DATA_LENGTH + K_LEVEL_DATA_LENGTH / 2;

pub struct LevelMemory {
    tiles: Box<[StatefulLevelTile; TOTAL]>,
}

impl LevelMemory {
    pub fn new() -> LevelMemory {
        LevelMemory {
            tiles: Box::new([StatefulLevelTile::default(); TOTAL]),
        }
    }

    /// Slot of a level position (an offset from the first level tile).
    fn slot(position: usize) -> usize {
        (LEVEL as isize).wrapping_add(position as isize) as usize
    }

    /// The tiles preceding the level, which hold fixed data.
    pub fn padding_mut(&mut self) -> &mut [StatefulLevelTile] {
        &mut self.tiles[START..LEVEL]
    }

    /// The level tiles, in order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut StatefulLevelTile> {
        self.tiles[LEVEL..LEVEL + K_LEVEL_DATA_LENGTH].iter_mut()
    }

    /// Byte `index` of the memory, as tile / state pairs.
    fn byte(&self, index: usize) -> u8 {
        let tile = &self.tiles[index / 2];
        if index % 2 == 0 {
            tile.tile
        } else {
            tile.state
        }
    }

    fn byte_mut(&mut self, index: usize) -> &mut u8 {
        let tile = &mut self.tiles[index / 2];
        if index % 2 == 0 {
            &mut tile.tile
        } else {
            &mut tile.state
        }
    }

    /// Byte offset of the explosion timer of `position`.
    fn timer_byte(position: usize) -> usize {
        (2 * (LEVEL + K_LEVEL_DATA_LENGTH) as isize).wrapping_add(position as isize) as usize
    }

    pub fn explosion_timer(&self, position: usize) -> i8 {
        self.byte(Self::timer_byte(position)) as i8
    }

    pub fn set_explosion_timer(&mut self, position: usize, timer: i8) {
        *self.byte_mut(Self::timer_byte(position)) = timer as u8;
    }

    /// The padding and the level tiles as tile / state bytes, like
    /// open-supaplex gCurrentLevelStateWithPadding (what savegames hold).
    pub fn state_bytes(&self) -> Vec<u8> {
        self.tiles[START..LEVEL + K_LEVEL_DATA_LENGTH]
            .iter()
            .flat_map(|t| [t.tile, t.state])
            .collect()
    }

    /// Restores what [`Self::state_bytes`] returned. False if the size is wrong.
    pub fn set_state_bytes(&mut self, bytes: &[u8]) -> bool {
        let tiles = &mut self.tiles[START..LEVEL + K_LEVEL_DATA_LENGTH];
        if bytes.len() != tiles.len() * 2 {
            return false;
        }
        for (tile, pair) in tiles.iter_mut().zip(bytes.chunks(2)) {
            tile.tile = pair[0];
            tile.state = pair[1];
        }
        true
    }

    /// The explosion timers as bytes.
    pub fn timer_bytes(&self) -> Vec<u8> {
        (0..K_LEVEL_DATA_LENGTH)
            .map(|i| self.explosion_timer(i) as u8)
            .collect()
    }

    /// Restores what [`Self::timer_bytes`] returned. False if the size is wrong.
    pub fn set_timer_bytes(&mut self, bytes: &[u8]) -> bool {
        if bytes.len() != K_LEVEL_DATA_LENGTH {
            return false;
        }
        for (i, byte) in bytes.iter().enumerate() {
            self.set_explosion_timer(i, *byte as i8);
        }
        true
    }

    /// Clears the explosion timers (they follow the level).
    pub fn clear_explosion_timers(&mut self) {
        for tile in &mut self.tiles[LEVEL + K_LEVEL_DATA_LENGTH..] {
            *tile = StatefulLevelTile::default();
        }
    }
}

impl Default for LevelMemory {
    fn default() -> Self {
        Self::new()
    }
}

impl Index<usize> for LevelMemory {
    type Output = StatefulLevelTile;

    fn index(&self, position: usize) -> &StatefulLevelTile {
        &self.tiles[Self::slot(position)]
    }
}

impl IndexMut<usize> for LevelMemory {
    fn index_mut(&mut self, position: usize) -> &mut StatefulLevelTile {
        &mut self.tiles[Self::slot(position)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_around_the_level() {
        let mut memory = LevelMemory::new();
        memory.padding_mut()[PADDING - 1].tile = 7;
        memory[0].tile = 1;
        memory.set_explosion_timer(0, 5);
        memory.set_explosion_timer(1, -3);
        // Left of the first tile: last padding tile
        assert_eq!(memory[0usize.wrapping_sub(1)].tile, 7);
        // Past the last tile: the first two timers, as a tile / state pair
        assert_eq!(memory[K_LEVEL_DATA_LENGTH].tile, 5);
        assert_eq!(memory[K_LEVEL_DATA_LENGTH].state, (-3i8) as u8);
        assert_eq!(memory.explosion_timer(1), -3);
    }

    #[test]
    fn saves_and_restores_bytes() {
        let mut memory = LevelMemory::new();
        memory.padding_mut()[3].state = 9;
        memory[100].tile = 4;
        memory.set_explosion_timer(7, -13);
        let state = memory.state_bytes();
        let timers = memory.timer_bytes();
        assert_eq!(state.len(), 2 * (PADDING + K_LEVEL_DATA_LENGTH));

        let mut copy = LevelMemory::new();
        assert!(copy.set_state_bytes(&state));
        assert!(copy.set_timer_bytes(&timers));
        assert_eq!(copy.padding_mut()[3].state, 9);
        assert_eq!(copy[100].tile, 4);
        assert_eq!(copy.explosion_timer(7), -13);
        assert!(!copy.set_state_bytes(&state[1..]));
    }
}
