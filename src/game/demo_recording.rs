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

//! Demo recording (port of open-supaplex recordDemo, saveInputForDemo and
//! stopRecordingDemo): Ctrl+F1 to Ctrl+F10 in a level restart it and record
//! the player's inputs, Ctrl+F12 stops.
//!
//! The file is an SP demo: the level (1536 bytes), the level number | 0x80,
//! one byte per input (direction in the low nibble, number of frames - 1 in
//! the high nibble), 0xFF, then an optional signature from MYSPSIG.TXT.

use crate::game::Game;
use crate::game::globals::*;
use crate::game::keyboard::UserInput;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

/// Offset of the level's speed fix magic number
const K_SPEED_FIX_MAGIC_NUMBER_OFFSET: usize = 1445;
/// Offset of the scrambled speed, followed by the random seed
const K_SCRAMBLED_SPEED_OFFSET: u64 = 1532;
/// Longest demo signature (open-supaplex kMaxDemoSignatureLength)
const K_MAX_DEMO_SIGNATURE_LENGTH: usize = 511;
/// Signature appended to the demos, when byte_5A19B is set
const K_DEMO_SIGNATURE_FILENAME: &str = "MYSPSIG.TXT";

impl Game<'_> {
    /// Port of recordDemo(): restarts the level and records it as demo
    /// `demo_index` (0 to 9).
    pub(super) fn record_demo(&mut self, demo_index: u8) {
        self.reset_debug_display();

        if self.g_is_recording_demo {
            self.stop_recording_demo();
        }

        let index_character = (b'0' + demo_index) as char;
        let bin_name = &mut self.demo_manager.g_demo0_bin_filename;
        bin_name.replace_range(4..5, &index_character.to_string());
        let filename = if self.g_should_record_with_original_demo_filenames {
            bin_name.clone()
        } else {
            let sp_name = &mut self.demo_manager.g_sp_demo_filename;
            sp_name.replace_range(7..8, &index_character.to_string());
            sp_name.clone()
        };
        self.g_recording_demo_message = format!("--- RECORDING DEMO{} ---", index_character);

        let path = PathBuf::from(RESSOURCES_PATH).join(&filename);
        let mut file = match File::create(&path) {
            Ok(file) => file,
            Err(e) => {
                log::warn!("Can't record the demo in {}: {}", path.display(), e);
                return;
            }
        };

        let speed_fix_magic_number = 0x20 + K_GAME_VERSION;
        self.states.g_current_level.speed_fix_magic_number = speed_fix_magic_number;
        self.g_current_level_raw[K_SPEED_FIX_MAGIC_NUMBER_OFFSET] = speed_fix_magic_number;
        self.g_demo_recording_lowest_speed = self.g_game_speed;

        let level_number = self.states.g_current_selected_level_index | 0x80;
        if let Err(e) = file
            .write_all(&self.g_current_level_raw)
            .and_then(|_| file.write_all(&[level_number]))
        {
            log::warn!("Can't record the demo in {}: {}", path.display(), e);
            return;
        }
        log::info!("Recording demo {}", path.display());
        self.g_current_recording_demo_file = Some(file);

        self.g_recording_demo_input = UserInput::None as u8;
        self.demo_manager.g_demo_recording_just_started = true;
        self.g_is_playing_demo = false;
        self.g_recording_demo_repeat_counter = 0xFE;
        self.g_debug_extra_render_delay = 1;
        if self.demo_manager.g_is_sp_demo_available_to_run == 0 {
            // The demo panel shows the level number
            let number: String = self.states.g_current_level_name.chars().take(3).collect();
            let rest: String = self
                .demo_manager
                .g_current_demo_level_name
                .chars()
                .skip(3)
                .collect();
            self.demo_manager.g_current_demo_level_name = number + &rest;
        }

        self.g_is_recording_demo = true;
        if self.g_has_user_interrupted_demo {
            self.g_is_playing_demo = true;
        }
        self.fetch_and_initialize_level();
        self.g_is_playing_demo = false;
    }

    /// Port of saveInputForDemo(): called every game iteration while
    /// recording. Writes an input once it changes or lasted 16 iterations.
    pub(super) fn save_input_for_demo(&mut self) {
        let current_input = self.keyboard.borrow().g_current_user_input as u8;
        self.g_recording_demo_repeat_counter = self.g_recording_demo_repeat_counter.wrapping_add(1);

        if self.g_recording_demo_repeat_counter == 0xFF {
            // First input of the demo
            self.g_recording_demo_input = current_input;
            self.g_demo_recording_random_generator_seed = self.g_random_generator_seed;
            self.g_demo_recording_random_generator_seed_low =
                (self.g_demo_recording_random_generator_seed >> 8) as u8;
            self.g_demo_recording_random_generator_seed_high =
                (self.g_demo_recording_random_generator_seed & 0xFF) as u8;
        }

        if self.g_recording_demo_input == current_input
            && self.g_recording_demo_repeat_counter != 0xF
        {
            return;
        }

        let byte = self.g_recording_demo_input | (self.g_recording_demo_repeat_counter << 4);
        self.g_demo_recording_random_generator_seed_high = self
            .g_demo_recording_random_generator_seed_high
            .wrapping_add(self.g_recording_demo_repeat_counter)
            .wrapping_add(1);

        if let Some(file) = &mut self.g_current_recording_demo_file
            && let Err(e) = file.write_all(&[byte])
        {
            log::warn!("Can't write the demo: {}", e);
        }
        self.g_recording_demo_repeat_counter = 0xFF;
        self.g_recording_demo_input = current_input;
    }

    /// Port of stopRecordingDemo(): writes the speed and the random seed in
    /// the level, the end marker and the signature, and closes the file.
    pub(super) fn stop_recording_demo(&mut self) {
        let speed = self.g_demo_recording_lowest_speed;
        let scramble_speed_low = speed ^ self.g_demo_recording_random_generator_seed_low;
        let scramble_speed_high = speed ^ self.g_demo_recording_random_generator_seed_high;
        let scramble_speed = u16::from_le_bytes([scramble_speed_low, scramble_speed_high]);
        let signature = if self.byte_5A19B {
            read_demo_signature()
        } else {
            Vec::new()
        };

        if let Some(mut file) = self.g_current_recording_demo_file.take() {
            let result = file
                .seek(SeekFrom::Start(K_SCRAMBLED_SPEED_OFFSET))
                .and_then(|_| file.write_all(&scramble_speed.to_le_bytes()))
                .and_then(|_| {
                    file.write_all(&self.g_demo_recording_random_generator_seed.to_le_bytes())
                })
                .and_then(|_| file.seek(SeekFrom::End(0)))
                .and_then(|_| file.write_all(&[0xFF]))
                .and_then(|_| file.write_all(&signature));
            if let Err(e) = result {
                log::warn!("Can't finish the demo: {}", e);
            }
        }
        self.g_recording_demo_input = 0xFF;

        self.g_is_recording_demo = false;
        if self.g_has_user_interrupted_demo {
            self.g_is_playing_demo = true;
        }
        self.draw_game_panel_text();
        self.g_is_game_busy = true;
        self.g_is_playing_demo = false;
    }
}

/// The signature from MYSPSIG.TXT, up to its first 0xFF and ending with
/// 0xFF; empty without the file.
fn read_demo_signature() -> Vec<u8> {
    let path = PathBuf::from(RESSOURCES_PATH).join(K_DEMO_SIGNATURE_FILENAME);
    let mut data = Vec::new();
    if File::open(path)
        .and_then(|mut file| file.read_to_end(&mut data))
        .is_err()
        || data.is_empty()
    {
        return Vec::new();
    }
    signature_from(&data)
}

fn signature_from(data: &[u8]) -> Vec<u8> {
    let data = &data[..data.len().min(K_MAX_DEMO_SIGNATURE_LENGTH)];
    let end = data.iter().position(|b| *b == 0xFF).unwrap_or(data.len());
    let mut signature = data[..end].to_vec();
    signature.push(0xFF);
    signature
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signature_ends_with_ff() {
        assert_eq!(signature_from(b"HELLO"), b"HELLO\xff");
        assert_eq!(signature_from(b"AB\xffCD"), b"AB\xff");
        assert_eq!(
            signature_from(&[b'X'; 600]).len(),
            K_MAX_DEMO_SIGNATURE_LENGTH + 1
        );
    }
}
