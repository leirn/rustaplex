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

pub fn swap16(value: u16) -> u16 {
    // SDL_Swap16(value) not found in crate interface
    value.swap_bytes()
}

/// Port of convert16LE (SDL_SwapLE16): the value as stored little-endian,
/// so unchanged on little-endian machines.
pub fn convert_16le(value: u16) -> u16 {
    value.to_le()
}

pub fn clamp<T: Ord>(v: T, a: T, b: T) -> T {
    std::cmp::min(std::cmp::max(a, v), b)
}
