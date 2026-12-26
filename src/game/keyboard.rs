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

use std::ops::AddAssign;

use sdl2::keyboard::{Keycode, PressedScancodeIterator, Scancode};

#[derive(Clone, Default)]
pub struct Keys {
    pub g_is_up_key_pressed: bool,
    pub g_is_down_key_pressed: bool,
    pub g_is_left_key_pressed: bool,
    pub g_is_right_key_pressed: bool,
    pub g_is_insert_key_pressed: bool,
    pub g_is_end_key_pressed: bool,
    pub g_is_av_page_key_pressed: bool,
    pub g_is_re_page_key_pressed: bool,
    pub g_is_numpad_5_key_pressed: bool,
    pub g_is_home_key_pressed: bool,
    pub g_is_del_key_pressed: bool,
    pub g_is_numpad_divide_pressed: bool,
    pub g_is_numpad_multiply_pressed: bool,
    pub g_is_numpad_plus_pressed: bool,
    pub g_is_numpad_minus_pressed: bool,
    pub g_is_num_lock_pressed: bool,
    pub g_is_scroll_lock_pressed: bool,
    pub g_is_q_key_pressed: bool,
    pub g_is_w_key_pressed: bool,
    pub g_is_r_key_pressed: bool,
    pub g_is_p_key_pressed: bool,
    pub g_is_s_key_pressed: bool,
    pub g_is_d_key_pressed: bool,
    pub g_is_h_key_pressed: bool,
    pub g_is_j_key_pressed: bool,
    pub g_is_l_key_pressed: bool,
    pub g_is_z_key_pressed: bool,
    pub g_is_x_key_pressed: bool,
    pub g_is_c_key_pressed: bool,
    pub g_is_b_key_pressed: bool,
    pub g_is_m_key_pressed: bool,
    pub g_is_1_key_pressed: bool,
    pub g_is_2_key_pressed: bool,
    pub g_is_3_key_pressed: bool,
    pub g_is_4_key_pressed: bool,
    pub g_is_5_key_pressed: bool,
    pub g_is_6_key_pressed: bool,
    pub g_is_7_key_pressed: bool,
    pub g_is_8_key_pressed: bool,
    pub g_is_9_key_pressed: bool,
    pub g_is_0_key_pressed: bool,
    pub g_is_f1_key_pressed: bool,
    pub g_is_f2_key_pressed: bool,
    pub g_is_f3_key_pressed: bool,
    pub g_is_f4_key_pressed: bool,
    pub g_is_f5_key_pressed: bool,
    pub g_is_f6_key_pressed: bool,
    pub g_is_f7_key_pressed: bool,
    pub g_is_f8_key_pressed: bool,
    pub g_is_f9_key_pressed: bool,
    pub g_is_f10_key_pressed: bool,
    pub g_is_f11_key_pressed: bool,
    pub g_is_f12_key_pressed: bool,
    pub g_is_minus_key_pressed: bool,
    pub g_is_equals_key_pressed: bool,
    pub g_is_escape_key_pressed: bool,
    pub g_is_space_key_pressed: bool,
    pub g_is_enter_key_pressed: bool,
    pub g_is_left_control_key_pressed: bool,
    pub g_is_left_alt_pressed: bool,
    pub g_is_left_shift_pressed: bool,
    pub g_is_right_shift_pressed: bool,
    pub g_current_user_input: UserInput,
    pub g_key_pressed: Option<Scancode>,
}

impl Keys {
    fn reset_pressed_keys(&mut self) {
        self.g_is_up_key_pressed = false;
        self.g_is_down_key_pressed = false;
        self.g_is_left_key_pressed = false;
        self.g_is_right_key_pressed = false;
        self.g_is_insert_key_pressed = false;
        self.g_is_end_key_pressed = false;
        self.g_is_av_page_key_pressed = false;
        self.g_is_re_page_key_pressed = false;
        self.g_is_numpad_5_key_pressed = false;
        self.g_is_home_key_pressed = false;
        self.g_is_del_key_pressed = false;
        self.g_is_numpad_divide_pressed = false;
        self.g_is_numpad_multiply_pressed = false;
        self.g_is_numpad_plus_pressed = false;
        self.g_is_numpad_minus_pressed = false;
        self.g_is_num_lock_pressed = false;
        self.g_is_scroll_lock_pressed = false;
        self.g_is_q_key_pressed = false;
        self.g_is_w_key_pressed = false;
        self.g_is_r_key_pressed = false;
        self.g_is_p_key_pressed = false;
        self.g_is_s_key_pressed = false;
        self.g_is_d_key_pressed = false;
        self.g_is_h_key_pressed = false;
        self.g_is_j_key_pressed = false;
        self.g_is_l_key_pressed = false;
        self.g_is_z_key_pressed = false;
        self.g_is_x_key_pressed = false;
        self.g_is_c_key_pressed = false;
        self.g_is_b_key_pressed = false;
        self.g_is_m_key_pressed = false;
        self.g_is_1_key_pressed = false;
        self.g_is_2_key_pressed = false;
        self.g_is_3_key_pressed = false;
        self.g_is_4_key_pressed = false;
        self.g_is_5_key_pressed = false;
        self.g_is_6_key_pressed = false;
        self.g_is_7_key_pressed = false;
        self.g_is_8_key_pressed = false;
        self.g_is_9_key_pressed = false;
        self.g_is_0_key_pressed = false;
        self.g_is_f1_key_pressed = false;
        self.g_is_f2_key_pressed = false;
        self.g_is_f3_key_pressed = false;
        self.g_is_f4_key_pressed = false;
        self.g_is_f5_key_pressed = false;
        self.g_is_f6_key_pressed = false;
        self.g_is_f7_key_pressed = false;
        self.g_is_f8_key_pressed = false;
        self.g_is_f9_key_pressed = false;
        self.g_is_f10_key_pressed = false;
        self.g_is_f11_key_pressed = false;
        self.g_is_f12_key_pressed = false;
        self.g_is_minus_key_pressed = false;
        self.g_is_equals_key_pressed = false;
        self.g_is_escape_key_pressed = false;
        self.g_is_space_key_pressed = false;
        self.g_is_enter_key_pressed = false;
        self.g_is_left_control_key_pressed = false;
        self.g_is_left_alt_pressed = false;
        self.g_is_left_shift_pressed = false;
        self.g_is_right_shift_pressed = false;
        self.g_key_pressed = None;
    }

    pub fn update_keyboard_state(&mut self, keys: PressedScancodeIterator) {
        self.reset_pressed_keys();

        for key in keys {
            if self.g_key_pressed.is_none() {
                self.g_key_pressed = Some(key);
            }
            match key {
                Scancode::Escape => self.g_is_escape_key_pressed = true,
                Scancode::Space => self.g_is_space_key_pressed = true,
                Scancode::Up | Scancode::Kp8 => self.g_is_up_key_pressed = true,
                Scancode::Down | Scancode::Kp2 => self.g_is_down_key_pressed = true,
                Scancode::Left | Scancode::Kp4 => self.g_is_left_key_pressed = true,
                Scancode::Right | Scancode::Kp6 => self.g_is_right_key_pressed = true,
                Scancode::Insert | Scancode::Kp0 => self.g_is_insert_key_pressed = true,
                Scancode::End | Scancode::Kp1 => self.g_is_end_key_pressed = true,
                Scancode::PageUp | Scancode::Kp9 => self.g_is_re_page_key_pressed = true,
                Scancode::PageDown | Scancode::Kp3 => self.g_is_av_page_key_pressed = true,
                Scancode::Kp5 => self.g_is_numpad_5_key_pressed = true,
                Scancode::Home | Scancode::Kp7 => self.g_is_home_key_pressed = true,
                Scancode::Delete | Scancode::KpPeriod => self.g_is_del_key_pressed = true,
                Scancode::KpDivide => self.g_is_numpad_divide_pressed = true,
                Scancode::KpMultiply => self.g_is_numpad_multiply_pressed = true,
                Scancode::KpPlus => self.g_is_numpad_plus_pressed = true,
                Scancode::KpMinus => self.g_is_numpad_minus_pressed = true,
                Scancode::NumLockClear => self.g_is_num_lock_pressed = true,
                Scancode::ScrollLock => self.g_is_scroll_lock_pressed = true,
                Scancode::LAlt => self.g_is_left_alt_pressed = true,
                Scancode::LShift => self.g_is_left_shift_pressed = true,
                Scancode::RShift => self.g_is_right_shift_pressed = true,
                Scancode::LCtrl => self.g_is_left_control_key_pressed = true,
                Scancode::Return => self.g_is_enter_key_pressed = true,
                Scancode::Num1 => self.g_is_1_key_pressed = true,
                Scancode::Num2 => self.g_is_2_key_pressed = true,
                Scancode::Num3 => self.g_is_3_key_pressed = true,
                Scancode::Num4 => self.g_is_4_key_pressed = true,
                Scancode::Num5 => self.g_is_5_key_pressed = true,
                Scancode::Num6 => self.g_is_6_key_pressed = true,
                Scancode::Num7 => self.g_is_7_key_pressed = true,
                Scancode::Num8 => self.g_is_8_key_pressed = true,
                Scancode::Num9 => self.g_is_9_key_pressed = true,
                Scancode::Num0 => self.g_is_0_key_pressed = true,
                Scancode::Minus => self.g_is_minus_key_pressed = true,
                Scancode::Equals => self.g_is_equals_key_pressed = true,
                Scancode::F1 => self.g_is_f1_key_pressed = true,
                Scancode::F2 => self.g_is_f2_key_pressed = true,
                Scancode::F3 => self.g_is_f3_key_pressed = true,
                Scancode::F4 => self.g_is_f4_key_pressed = true,
                Scancode::F5 => self.g_is_f5_key_pressed = true,
                Scancode::F6 => self.g_is_f6_key_pressed = true,
                Scancode::F7 => self.g_is_f7_key_pressed = true,
                Scancode::F8 => self.g_is_f8_key_pressed = true,
                Scancode::F9 => self.g_is_f9_key_pressed = true,
                Scancode::F10 => self.g_is_f10_key_pressed = true,
                Scancode::F11 => self.g_is_f11_key_pressed = true,
                Scancode::F12 => self.g_is_f12_key_pressed = true,
                Scancode::Q => self.g_is_q_key_pressed = true,
                Scancode::W => self.g_is_w_key_pressed = true,
                Scancode::R => self.g_is_r_key_pressed = true,
                Scancode::P => self.g_is_p_key_pressed = true,
                Scancode::S => self.g_is_s_key_pressed = true,
                Scancode::D => self.g_is_d_key_pressed = true,
                Scancode::H => self.g_is_h_key_pressed = true,
                Scancode::J => self.g_is_j_key_pressed = true,
                Scancode::L => self.g_is_l_key_pressed = true,
                Scancode::Z => self.g_is_z_key_pressed = true,
                Scancode::X => self.g_is_x_key_pressed = true,
                Scancode::C => self.g_is_c_key_pressed = true,
                Scancode::B => self.g_is_b_key_pressed = true,
                Scancode::M => self.g_is_m_key_pressed = true,
                _ => (),
            }
        }
    }

    pub fn is_any_key_pressed(&mut self) -> bool {
        self.g_key_pressed.is_some()
    }

    /// Character typed by the last key pressed, for the player name.
    ///
    /// Gameplay keys go by position (scancodes), but letters must follow the
    /// keyboard layout: on an AZERTY keyboard the key at the place of the
    /// QWERTY Q types an A.
    pub fn character_for_last_key_pressed(&mut self) -> char {
        let Some(scancode) = self.g_key_pressed else {
            return '\0';
        };
        match scancode {
            Scancode::Return | Scancode::Return2 | Scancode::KpEnter => return '\n',
            Scancode::Backspace => return '%',
            Scancode::Space | Scancode::KpSpace => return ' ',
            Scancode::KpMinus => return '-',
            _ => {}
        }
        let Some(keycode) = Keycode::from_scancode(scancode) else {
            return '\0';
        };
        Self::character_for_keycode(keycode)
    }

    /// Letters, digits, space and minus, as the bitmap fonts can draw them.
    fn character_for_keycode(keycode: Keycode) -> char {
        let name = keycode.name();
        let mut chars = name.chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) if c.is_ascii_alphanumeric() => c.to_ascii_uppercase(),
            _ if keycode == Keycode::Space => ' ',
            _ if keycode == Keycode::Minus => '-',
            _ => '\0',
        }
    }

    pub fn is_any_f1_to_f10_keys_pressed(&mut self) -> bool {
        self.g_is_f1_key_pressed
            || self.g_is_f2_key_pressed
            || self.g_is_f3_key_pressed
            || self.g_is_f4_key_pressed
            || self.g_is_f5_key_pressed
            || self.g_is_f6_key_pressed
            || self.g_is_f7_key_pressed
            || self.g_is_f8_key_pressed
            || self.g_is_f9_key_pressed
            || self.g_is_f10_key_pressed
    }
}

#[derive(Default, Clone, Copy, PartialEq, PartialOrd)]
pub enum UserInput {
    #[default]
    None = 0,
    Up = 1,
    Left = 2,
    Down = 3,
    Right = 4,
    SpaceUp = 5,
    SpaceLeft = 6,
    SpaceDown = 7,
    SpaceRight = 8,
    SpaceOnly = 9,
}

impl UserInput {
    /// Input recorded in a demo (low nibble of a demo byte). Values past
    /// SpaceOnly are not produced by the game; they count as no input.
    pub fn from_demo(value: u8) -> UserInput {
        match value {
            1 => UserInput::Up,
            2 => UserInput::Left,
            3 => UserInput::Down,
            4 => UserInput::Right,
            5 => UserInput::SpaceUp,
            6 => UserInput::SpaceLeft,
            7 => UserInput::SpaceDown,
            8 => UserInput::SpaceRight,
            9 => UserInput::SpaceOnly,
            _ => UserInput::None,
        }
    }
}

impl AddAssign<UserInput> for UserInput {
    fn add_assign(&mut self, other: Self) {
        let value = *self as u8 + other as u8;
        if value == 0 {
            *self = UserInput::None;
        } else if value == 1 {
            *self = UserInput::Up;
        } else if value == 2 {
            *self = UserInput::Left;
        } else if value == 3 {
            *self = UserInput::Down;
        } else if value == 4 {
            *self = UserInput::Right;
        } else if value == 5 {
            *self = UserInput::SpaceUp;
        } else if value == 6 {
            *self = UserInput::SpaceLeft;
        } else if value == 7 {
            *self = UserInput::SpaceDown;
        } else if value == 8 {
            *self = UserInput::SpaceRight;
        } else if value == 9 {
            *self = UserInput::SpaceOnly;
        }
    }
}

pub const K_USER_INPUT_SPACE_AND_DIRECTION_OFFSET: UserInput = UserInput::Right;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keycodes_to_name_characters() {
        assert_eq!(Keys::character_for_keycode(Keycode::A), 'A');
        assert_eq!(Keys::character_for_keycode(Keycode::Q), 'Q');
        assert_eq!(Keys::character_for_keycode(Keycode::Num7), '7');
        assert_eq!(Keys::character_for_keycode(Keycode::Minus), '-');
        assert_eq!(Keys::character_for_keycode(Keycode::F1), '\0');
        assert_eq!(Keys::character_for_keycode(Keycode::Semicolon), '\0');
    }
}
