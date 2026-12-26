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

//! What the game does with the keyboard while a level is played (port of
//! open-supaplex handleGameUserInput, checkDebugKeys and their helpers):
//! moving Murphy, the panel, demo recording keys, the debug mode, pausing and
//! the advanced options menu.

use crate::game::Game;
use crate::game::globals::*;
use crate::game::graphics::{K_PANEL_BITMAP_HEIGHT, PaletteType};
use crate::game::keyboard::{Keys, UserInput};

/// Extra frames drawn per game iteration in debug mode, for the keys 1 to 0
const K_DEBUG_EXTRA_RENDER_DELAYS: [u8; 10] = [1, 2, 3, 4, 6, 8, 0xC, 0x10, 0x18, 0x20];

/// Typed during a NumLock pause, leaves the debug mode (from the speed fix mod)
const K_MAGIC_DISABLE_DEBUG_MODE_CODE: &str = "CANT STO";

impl Game<'_> {
    /// The keys as they are now
    fn keys(&self) -> Keys {
        self.keyboard.borrow().clone()
    }

    /// Port of handleGameUserInput()
    pub(super) fn handle_game_user_input(&mut self) {
        if self.states.g_is_move_scroll_mode_enabled {
            self.update_user_input_in_scroll_movement_mode();
        } else if !self.g_is_playing_demo {
            self.update_user_input();
            if self.g_is_recording_demo {
                self.save_input_for_demo();
            }
        }

        if self.g_is_playing_demo {
            self.simulate_demo_input();
        }

        if self.states.g_toggle_game_panel_key_auto_repeat_counter != 0 {
            self.states.g_toggle_game_panel_key_auto_repeat_counter -= 1;
        }

        if !self.input.is_toggle_game_panel_button_pressed() {
            self.states.g_toggle_game_panel_key_auto_repeat_counter = 0;
        } else if self.states.g_toggle_game_panel_key_auto_repeat_counter == 0 {
            self.states.g_toggle_game_panel_key_auto_repeat_counter = 0x20;
            if self.states.g_should_show_game_panel {
                self.states.g_should_show_game_panel = false;
                self.states.g_current_panel_height = 0;
            } else {
                self.states.g_should_show_game_panel = true;
                self.states.g_current_panel_height = K_PANEL_BITMAP_HEIGHT;
            }
        }

        if !self.g_is_debug_mode_enabled {
            self.check_debug_keys();
            return;
        }

        let keys = self.keys();
        if !self.g_is_recording_demo {
            if keys.g_is_m_key_pressed {
                self.states.g_is_move_scroll_mode_enabled = true;
            }
            if keys.g_is_d_key_pressed {
                self.g_is_flashing_background_mode_enabled = true;
            }
            if keys.g_is_z_key_pressed {
                self.remove_tiles(LevelTileType::Zonk);
            }
            if keys.g_is_b_key_pressed {
                self.remove_tiles(LevelTileType::Base);
            }
            if keys.g_is_h_key_pressed {
                self.remove_tiles(LevelTileType::Hardware);
            }
            if keys.g_is_c_key_pressed {
                self.remove_tiles(LevelTileType::Chip);
            }
            if keys.g_is_s_key_pressed {
                self.remove_tiles(LevelTileType::SnikSnak);
            }
            if keys.g_is_r_key_pressed {
                self.graphics.video_loop();
                self.restart_level();
            }
            if !self.g_is_playing_demo {
                let digits = [
                    keys.g_is_1_key_pressed,
                    keys.g_is_2_key_pressed,
                    keys.g_is_3_key_pressed,
                    keys.g_is_4_key_pressed,
                    keys.g_is_5_key_pressed,
                    keys.g_is_6_key_pressed,
                    keys.g_is_7_key_pressed,
                    keys.g_is_8_key_pressed,
                    keys.g_is_9_key_pressed,
                    keys.g_is_0_key_pressed,
                ];
                // The last key held wins, as in the original
                for (pressed, delay) in digits.iter().zip(K_DEBUG_EXTRA_RENDER_DELAYS) {
                    if *pressed {
                        self.g_debug_extra_render_delay = delay;
                    }
                }
            }
        }

        if keys.g_is_left_control_key_pressed {
            if self.g_is_playing_demo {
                self.loc_4988e();
                return;
            }
            let function_keys = function_keys(&keys);
            if let Some(index) = function_keys.iter().position(|pressed| *pressed) {
                self.record_demo(index as u8);
            } else if keys.g_is_f12_key_pressed && self.g_is_recording_demo {
                self.stop_recording_demo();
            }
        } else if self.states.g_frame_counter & 7 == 0 && !self.g_is_recording_demo {
            self.toggle_level_rules(&keys);
        }

        self.loc_4988e();
    }

    /// F1 toggles the gravity, F2 frozen zonks, F3 frozen enemies (debug
    /// mode). A key must be released before it toggles again.
    fn toggle_level_rules(&mut self, keys: &Keys) {
        if !keys.g_is_f1_key_pressed {
            self.g_toggle_gravity_autorepeat_flag = 0;
        } else if self.g_toggle_gravity_autorepeat_flag == 0 {
            self.g_toggle_gravity_autorepeat_flag = 0xFF;
            self.states.g_is_gravity_enabled &= 1;
            self.states.g_is_gravity_enabled ^= 1;
        }

        if keys.g_is_f1_key_pressed && self.g_toggle_gravity_autorepeat_flag == 0 {
            return;
        }

        if !keys.g_is_f2_key_pressed {
            self.g_toggle_zonks_frozen_autorepeat_flag = 0;
        } else if self.g_toggle_zonks_frozen_autorepeat_flag == 0 {
            self.g_toggle_zonks_frozen_autorepeat_flag = 0xFF;
            self.states.g_are_zonks_frozen &= 2;
            self.states.g_are_zonks_frozen ^= 2;
        }

        if keys.g_is_f2_key_pressed && self.g_toggle_zonks_frozen_autorepeat_flag == 0 {
            return;
        }

        if !keys.g_is_f3_key_pressed {
            self.g_toggle_enemies_frozen_autorepeat_flag = 0;
        } else if self.g_toggle_enemies_frozen_autorepeat_flag == 0 {
            self.g_toggle_enemies_frozen_autorepeat_flag = 0xFF;
            self.states.g_are_enemies_frozen &= 1;
            self.states.g_are_enemies_frozen ^= 1;
        }
    }

    /// Port of loc_4988E: in debug mode, - and = go to the previous and next
    /// level (repeating while held).
    fn loc_4988e(&mut self) {
        if self.g_is_recording_demo || self.g_is_playing_demo {
            self.check_debug_keys();
            return;
        }

        let keys = self.keys();
        if !keys.g_is_minus_key_pressed {
            self.g_debug_skip_previous_level_autorepeat_flag_1 = 0;
            self.g_debug_skip_previous_level_autorepeat_flag_2 = 5;
        } else if self.g_debug_skip_previous_level_autorepeat_flag_1 != 0 {
            self.g_debug_skip_previous_level_autorepeat_flag_1 -= 1;
        } else {
            if self.g_debug_skip_previous_level_autorepeat_flag_2 != 0 {
                self.g_debug_skip_previous_level_autorepeat_flag_2 -= 1;
                self.g_debug_skip_previous_level_autorepeat_flag_1 = 0x10;
            }
            let level = &mut self.states.g_current_selected_level_index;
            if *level <= 1 {
                *level = 2;
            }
            *level -= 1;
            if *level as usize > K_NUMBER_OF_LEVELS {
                *level = K_NUMBER_OF_LEVELS as u8;
            }
            self.go_to_selected_level();
        }

        if !keys.g_is_equals_key_pressed {
            self.g_debug_skip_next_level_autorepeat_flag_1 = 0;
            self.g_debug_skip_next_level_autorepeat_flag_2 = 5;
        } else if self.g_debug_skip_next_level_autorepeat_flag_1 != 0 {
            self.g_debug_skip_next_level_autorepeat_flag_1 -= 1;
        } else {
            if self.g_debug_skip_next_level_autorepeat_flag_2 != 0 {
                self.g_debug_skip_next_level_autorepeat_flag_2 -= 1;
                self.g_debug_skip_next_level_autorepeat_flag_1 = 0x10;
            }
            let level = &mut self.states.g_current_selected_level_index;
            if *level as usize >= K_NUMBER_OF_LEVELS {
                *level = K_NUMBER_OF_LEVELS as u8 - 1;
            }
            *level += 1;
            self.go_to_selected_level();
        }

        self.check_debug_keys();
    }

    fn go_to_selected_level(&mut self) {
        let level = self.states.g_current_selected_level_index;
        self.convert_level_number_to_3_digit_string_with_padding_0(level);
        self.draw_level_list();
        self.debug_skip_level();
    }

    /// Port of checkDebugKeys(): the snapshot asked on the command line, then
    /// with Ctrl: F12 stops the demo and lets the player go on, ScrollLock
    /// enables the debug mode, W saves and L loads a snapshot.
    pub(super) fn check_debug_keys(&mut self) {
        if self.g_should_start_from_saved_snapshot {
            self.g_should_start_from_saved_snapshot = false;
            self.load_game_snapshot();
            return;
        }

        let keys = self.keys();
        if !keys.g_is_left_control_key_pressed {
            self.loc_49c41();
            return;
        }

        if keys.g_is_f12_key_pressed && self.g_is_playing_demo {
            self.stop_demo_and_play();
        }

        if keys.g_is_scroll_lock_pressed {
            self.g_is_debug_mode_enabled = true;
            self.show_game_panel_info("DB");
        }

        if keys.g_is_w_key_pressed {
            self.save_game_snapshot();
        } else if keys.g_is_l_key_pressed {
            self.load_game_snapshot();
        } else {
            self.loc_49c41();
        }
    }

    /// Port of loc_49C41: Alt+ScrollLock leaves the debug mode, Escape (or P)
    /// opens the advanced options menu, NumLock pauses, the controller's Back
    /// button leaves the level, Q stops moving freely and right Shift shows
    /// the red disks left.
    fn loc_49c41(&mut self) {
        let keys = self.keys();
        if keys.g_is_left_alt_pressed && keys.g_is_scroll_lock_pressed {
            self.g_is_debug_mode_enabled = false;
            self.reset_debug_display();
            self.show_game_panel_info("--");
        }

        if self.input.is_pause_button_pressed() {
            self.states.g_is_game_running = false;
            self.run_advanced_options_root_menu();
            self.states.g_is_game_running = true;
        }

        if self.keys().g_is_num_lock_pressed {
            self.num_lock_pause();
        }

        if self.input.is_exit_level_button_pressed() && self.states.g_quit_level_countdown == 0 {
            self.states.g_should_kill_murphy = true;
        }

        if self.keys().g_is_q_key_pressed || self.input.is_menu_cancel_controller_button_pressed() {
            self.states.g_is_move_scroll_mode_enabled = false;
            self.graphics.g_additional_scroll_offset_x = 0;
            self.graphics.g_additional_scroll_offset_y = 0;
            self.g_is_flashing_background_mode_enabled = false;
        }

        if self.input.is_show_number_of_red_disks_button_pressed() {
            self.draw_number_of_remaining_red_disks();
        }
    }

    /// NumLock pauses the game until it is pressed again; typing CANT STO
    /// meanwhile leaves the debug mode.
    fn num_lock_pause(&mut self) {
        self.states.g_is_game_running = false;
        self.graphics
            .fade_to_palette(PaletteType::GameDimmedPalette);
        self.wait_while(|keys| keys.g_is_num_lock_pressed);

        let code = K_MAGIC_DISABLE_DEBUG_MODE_CODE.as_bytes();
        let mut index = 0;
        loop {
            self.int9handler_yielding();
            if index >= code.len() {
                self.g_is_debug_mode_enabled = false;
                break;
            }
            let typed = self.keyboard.borrow_mut().character_for_last_key_pressed();
            if typed == code[index] as char {
                index += 1;
            }
            if self.keys().g_is_num_lock_pressed {
                break;
            }
        }

        self.wait_while(|keys| keys.g_is_num_lock_pressed);
        self.graphics.fade_to_palette(PaletteType::GamePalette);
        self.states.g_is_game_running = true;
    }

    /// Reads the keyboard until `condition` is false
    pub(super) fn wait_while(&mut self, condition: impl Fn(&Keys) -> bool) {
        loop {
            self.int9handler_yielding();
            if !condition(&self.keyboard.borrow()) {
                break;
            }
        }
    }

    /// int9handler(1): reads the keyboard, then lets other programs run
    pub(super) fn int9handler_yielding(&mut self) {
        self.int9handler();
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    /// Port of stopDemoAndPlay(): the player takes over the demo
    pub(super) fn stop_demo_and_play(&mut self) {
        self.g_is_playing_demo = false;
        self.states.g_should_update_total_level_time = false;
        self.g_has_user_cheated = true;
        self.g_has_user_interrupted_demo = true;
    }

    /// Port of updateUserInputInScrollMovementMode(): in debug mode, the
    /// arrows move the view instead of Murphy.
    fn update_user_input_in_scroll_movement_mode(&mut self) {
        let width = crate::game::graphics::K_LEVEL_BITMAP_WIDTH as i32;
        let height = crate::game::graphics::K_LEVEL_BITMAP_HEIGHT as i32;
        let murphy_x = self.states.g_murphy_scroll_offset_x;
        let murphy_y = self.states.g_murphy_scroll_offset_y;
        let keys = self.keys();
        let (left, right) = (
            self.input.is_left_button_pressed(),
            self.input.is_right_button_pressed(),
        );
        let (up, down) = (
            self.input.is_up_button_pressed(),
            self.input.is_down_button_pressed(),
        );
        let g = &mut self.graphics;
        if left {
            g.g_additional_scroll_offset_x -= 2;
        }
        if right {
            g.g_additional_scroll_offset_x += 2;
        }
        if up {
            g.g_additional_scroll_offset_y -= 2;
        }
        if down {
            g.g_additional_scroll_offset_y += 2;
        }
        let mut set = |x: i32, y: i32| {
            g.g_additional_scroll_offset_x = x;
            g.g_additional_scroll_offset_y = y;
        };
        if keys.g_is_numpad_5_key_pressed {
            set(0, 0);
        }
        if keys.g_is_insert_key_pressed {
            set(-murphy_x, -murphy_y);
        }
        if keys.g_is_home_key_pressed {
            set(width / 2 - murphy_x, -murphy_y);
        }
        if keys.g_is_re_page_key_pressed {
            set(width - murphy_x, -murphy_y);
        }
        if keys.g_is_del_key_pressed {
            set(-murphy_x, height - murphy_y);
        }
        if keys.g_is_end_key_pressed {
            set(width / 2 - murphy_x, height - murphy_y);
        }
        if keys.g_is_av_page_key_pressed {
            set(width - murphy_x, height - murphy_y);
        }
    }

    /// Port of removeTiles(): debug mode, removes every tile of a kind
    pub(super) fn remove_tiles(&mut self, tile_type: LevelTileType) {
        let wanted = tile_type as u8;
        for i in 0..K_LEVEL_SIZE {
            let tile = self.states.g_current_level_state[i].tile;
            // 0xBB: a snik snak turning, also removed with the snik snaks
            if tile != wanted && (tile_type != LevelTileType::SnikSnak || tile != 0xBB) {
                continue;
            }
            self.states.g_current_level_state[i].state = 0;
            self.states.g_current_level_state[i].tile = LevelTileType::Space as u8;
        }
        self.force_restore_original_fancy_tiles();
        self.draw_fixed_level();
        self.convert_to_easy_tiles();
        self.states.g_should_update_total_level_time = false;
        self.g_has_user_cheated = true;
    }

    /// Port of debugSkipLevel()
    fn debug_skip_level(&mut self) {
        self.demo_manager.g_is_sp_demo_available_to_run = 0;
        self.g_selected_original_demo_level_number = 0;
        self.demo_manager.g_selected_original_demo_level_number = 0;
        let was_interrupted = self.g_has_user_interrupted_demo;
        self.g_has_user_interrupted_demo = false;
        self.g_has_user_cheated = true;
        if was_interrupted {
            self.restart_level_without_adding_current_game_time_to_player();
        }
        self.restart_level();
    }

    /// Port of restartLevel()
    pub(super) fn restart_level(&mut self) {
        if !self.g_has_user_interrupted_demo {
            self.add_current_game_time_to_player();
        }
        if self.g_is_recording_demo {
            self.stop_recording_demo();
        }
        self.restart_level_without_adding_current_game_time_to_player();
    }

    /// Port of restartLevelWithoutAddingCurrentGameTimeToPlayer()
    fn restart_level_without_adding_current_game_time_to_player(&mut self) {
        self.reset_debug_display();

        if self.g_has_user_interrupted_demo {
            self.g_is_playing_demo = true;
        }

        self.g_is_game_busy = false;
        self.fetch_and_initialize_level();
        self.g_is_game_busy = true;
        if self.g_has_user_interrupted_demo {
            self.g_is_playing_demo = false;
        }

        self.keyboard.borrow_mut().g_current_user_input = UserInput::None;
        if !self.g_is_playing_demo {
            return;
        }

        self.demo_manager.g_demo_current_input_index = self.demo_manager.word_5A33C;
        self.demo_manager.g_demo_current_input_repeater_count = 1;
        self.simulate_demo_input();
    }

    /// Leaves the debug display modes: free scrolling, flashing background
    /// and extra delays.
    pub(super) fn reset_debug_display(&mut self) {
        self.states.g_is_move_scroll_mode_enabled = false;
        self.graphics.g_additional_scroll_offset_x = 0;
        self.graphics.g_additional_scroll_offset_y = 0;
        self.g_is_flashing_background_mode_enabled = false;
        self.g_debug_extra_render_delay = 1;
        self.graphics.replace_current_palette_color(0, 0, 0, 0);
    }

    /// Port of fetchAndInitializeLevel()
    pub(super) fn fetch_and_initialize_level(&mut self) {
        self.read_levels();
        self.draw_fixed_level();
        self.draw_game_panel();
        let number_of_infotrons = self.convert_to_easy_tiles();
        self.reset_number_of_infotrons(number_of_infotrons);
        self.states.g_is_showing_fancy_tiles = true;
        self.initialize_game_info();
        self.find_murphy();
    }
}

/// F1 to F10
pub(super) fn function_keys(keys: &Keys) -> [bool; 10] {
    [
        keys.g_is_f1_key_pressed,
        keys.g_is_f2_key_pressed,
        keys.g_is_f3_key_pressed,
        keys.g_is_f4_key_pressed,
        keys.g_is_f5_key_pressed,
        keys.g_is_f6_key_pressed,
        keys.g_is_f7_key_pressed,
        keys.g_is_f8_key_pressed,
        keys.g_is_f9_key_pressed,
        keys.g_is_f10_key_pressed,
    ]
}
