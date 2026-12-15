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
pub struct Mouse {
    pub x: i32,
    pub y: i32,
    pub button_status: u8,
}

pub const MOUSE_BUTTON_LEFT: u8 = 1;
pub const MOUSE_BUTTON_RIGHT: u8 = 2;
