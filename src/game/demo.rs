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

pub const K_NUMBER_OF_DEMOS: usize = 10;

use crate::game::globals::*;
use crate::game::level::Level;

use crate::game::UserInput;
use std::fs::File;
use std::io::Read;

// word_5A33C keeps its name of the original game
#[allow(non_snake_case)]
pub struct DemoManager {
    pub g_levels_dat_filename: String,
    pub g_sp_demo_filename: String,
    pub g_is_sp_demo_available_to_run: u8,
    pub file_is_demo: bool,
    pub g_is_playing_demo: bool,
    pub g_demo_current_input: UserInput,
    pub g_demo_current_input_index: u16,
    pub g_demo_current_input_repeater_count: u16,

    k_original_demo_file_sizes: [u16; K_NUMBER_OF_DEMOS],
    k_original_demo_first_file_chunks: [FirstOriginalDemoFileChunk; K_NUMBER_OF_DEMOS],

    pub g_demo_random_seeds: [u16; K_NUMBER_OF_DEMOS],

    pub g_demos: Box<Demos>,

    pub g_current_demo_level_name: String,

    recording_demo_message: String,
    pub g_demo_recording_just_started: bool,

    pub g_selected_original_demo_level_number: usize,
    pub g_selected_original_demo_index: u16,
    pub demo_file_name: String,
    pub g_demo0_bin_filename: String,

    pub g_demo_index_or_demo_level_number: u16,

    pub word_5A33C: u16,
}
impl DemoManager {
    /// Port of handlePlayDemoFile(): prepares an SP file given on the command
    /// line: a demo (level, then inputs) or a level alone, which can only be
    /// played (not in fast mode). Demo files of the original game (inputs
    /// only) are refused here: their level is in LEVELS.DAT, play them from
    /// the menu.
    pub fn handle_play_demo_file(
        &mut self,
        filename: &str,
        fast_mode: FastModeType,
    ) -> Result<(), String> {
        let length = std::fs::metadata(filename)
            .map_err(|err| format!("Bad or missing file {}. {}", filename, err))?
            .len() as usize;
        if length > K_MAX_BASE_DEMO_SIZE + K_MAX_DEMO_SIGNATURE_SIZE + K_LEVEL_DATA_LENGTH {
            return Err(format!("File >> Demo: {}", filename));
        }
        if length < K_LEVEL_DATA_LENGTH {
            return Err(format!("File < Level: {}", filename));
        }
        let is_demo = length > K_LEVEL_DATA_LENGTH;
        if !is_demo && fast_mode != FastModeType::None {
            return Err(format!("SP without demo: {}", filename));
        }
        self.demo_file_name = filename.to_string();
        self.file_is_demo = is_demo;
        self.g_is_sp_demo_available_to_run = 2;
        Ok(())
    }

    /// The level at the start of the SP file given on the command line
    pub fn read_sp_file_level(&self) -> [u8; K_LEVEL_DATA_LENGTH] {
        let mut raw = [0; K_LEVEL_DATA_LENGTH];
        if let Err(e) = File::open(&self.demo_file_name).and_then(|mut f| f.read_exact(&mut raw)) {
            log::warn!("Can't read the level of {}: {}", self.demo_file_name, e);
        }
        raw
    }

    pub fn new() -> DemoManager {
        DemoManager {
            g_levels_dat_filename: String::from("LEVELS.DAT"),
            g_sp_demo_filename: String::from("00S001-0.SP"),
            g_is_sp_demo_available_to_run: 0,
            file_is_demo: false,
            g_is_playing_demo: false,
            g_demo_current_input: UserInput::None,
            g_demo_current_input_index: 0,
            g_demo_current_input_repeater_count: 0,
            g_current_demo_level_name: String::from(".SP\0----- DEMO LEVEL! -----"),
            g_demo_random_seeds: [0; K_NUMBER_OF_DEMOS],
            g_demos: Box::new(Demos::new()),
            k_original_demo_file_sizes: [
                0x00ce, 0x016a, 0x0146, 0x00cd, 0x024d, 0x012c, 0x01a7, 0x01fb, 0x01d2, 0x02fd,
            ],
            k_original_demo_first_file_chunks: [
                FirstOriginalDemoFileChunk {
                    level_number: 0x01,
                    first_user_inputs: [0xf0, 0xf0, 0xf1],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x03,
                    first_user_inputs: [0xf0, 0x50, 0xf3],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x07,
                    first_user_inputs: [0xf0, 0x60, 0xf4],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x0B,
                    first_user_inputs: [0xf0, 0xf0, 0xf0],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x1D,
                    first_user_inputs: [0xf0, 0xf0, 0xf0],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x26,
                    first_user_inputs: [0xf0, 0xf0, 0x50],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x37,
                    first_user_inputs: [0xf0, 0xd0, 0x41],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x5F,
                    first_user_inputs: [0x10, 0xf3, 0xf3],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x68,
                    first_user_inputs: [0xf0, 0xf0, 0x10],
                },
                FirstOriginalDemoFileChunk {
                    level_number: 0x6C,
                    first_user_inputs: [0x10, 0xf4, 0x94],
                },
            ],
            recording_demo_message: String::from("--- RECORDING DEMO0 ---"),

            g_demo_recording_just_started: false,
            g_selected_original_demo_level_number: 0,
            g_selected_original_demo_index: 0,
            demo_file_name: String::new(),
            g_demo0_bin_filename: String::from("DEMO0.BIN"),
            g_demo_index_or_demo_level_number: 0,

            word_5A33C: 0,
        }
    }

    /// Level number of a demo recorded with the original game (before the
    /// speed fix mods): those files hold no level, only its number. They are
    /// recognised by their size and their first 4 bytes. Returns 0 for other
    /// files.
    pub fn get_level_number_from_original_demo_file(&self, data: &[u8]) -> usize {
        let Some(index) = self
            .k_original_demo_file_sizes
            .iter()
            .position(|&size| size as usize == data.len())
        else {
            return 0;
        };
        let reference = self.k_original_demo_first_file_chunks[index];
        if data.len() < 4
            || data[0] != reference.level_number
            || data[1..4] != reference.first_user_inputs
        {
            return 0;
        }
        reference.level_number as usize
    }

    /// Port of prepareDemoRecordingFilename(): recorded SP demos start with
    /// the level set number ("00" for the original one, "--" for set 00)
    pub fn prepare_demo_recording_filename(&mut self) {
        let suffix = match &self.g_levels_dat_filename[8..10] {
            "00" => "--",
            "AT" => "00",
            other => other,
        }
        .to_string();
        self.g_sp_demo_filename.replace_range(0..2, &suffix);
    }

    pub fn read_demo_files(&mut self) -> u8 {
        self.g_demo_current_input_index = 0;

        self.g_demos.demo_first_indices = [0xffff; K_NUMBER_OF_DEMOS + 1];
        self.word_5A33C = 0;

        for i in 0..K_NUMBER_OF_DEMOS {
            self.g_selected_original_demo_level_number = 0;
            let filename = if self.g_is_sp_demo_available_to_run == 1 {
                self.demo_file_name.clone()
            } else {
                // "DEMO0.BIN" with the right number, in the resources folder
                let value = (b'0' + i as u8) as char;
                self.g_demo0_bin_filename
                    .replace_range(4..5, String::from(value).as_str());
                format!("{}/{}", RESSOURCES_PATH, self.g_demo0_bin_filename)
            };

            let Ok(data) = std::fs::read(&filename) else {
                return i as u8;
            };
            let mut demo = data.as_slice();

            if self.g_is_sp_demo_available_to_run == 1 {
                // Demo file given on the command line: its own level, then
                // the inputs
                let Some(level_data) = data.get(..K_LEVEL_DATA_LENGTH) else {
                    return i as u8;
                };
                let raw: [u8; K_LEVEL_DATA_LENGTH] = level_data.try_into().unwrap();
                let level = Level::from_raw(1, raw);
                self.g_demo_random_seeds[i] = level.random_seed;
                self.g_demos.level[i] = level;
                self.g_demos.level_raw[i] = raw;
                demo = &data[K_LEVEL_DATA_LENGTH..];
            } else {
                // Demos of the original game only hold the level number
                if data.len() < K_LEVEL_DATA_LENGTH {
                    self.g_selected_original_demo_level_number =
                        self.get_level_number_from_original_demo_file(&data);
                }
                if self.g_selected_original_demo_level_number == 0 {
                    let Some(level_data) = data.get(..K_LEVEL_DATA_LENGTH) else {
                        return i as u8;
                    };
                    let raw: [u8; K_LEVEL_DATA_LENGTH] = level_data.try_into().unwrap();
                    let level = Level::from_raw(1, raw);
                    self.g_demos.level[i] = level.clone();
                    self.g_demos.level_raw[i] = raw;
                    self.g_demo_random_seeds[i] = level.random_seed;
                    demo = &data[K_LEVEL_DATA_LENGTH..];
                }
            }

            // Level number and input steps, as much as fits
            let start = self.g_demo_current_input_index as usize;
            let room = (K_MAX_DEMO_INPUT_STEPS + 1).saturating_sub(start);
            let number_of_demo_bytes_read = demo.len().min(room);
            if room > 0 && number_of_demo_bytes_read == 0 {
                return i as u8;
            }
            self.g_demos.demo_data[start..start + number_of_demo_bytes_read]
                .copy_from_slice(&demo[..number_of_demo_bytes_read]);
            let mut number_of_demo_bytes_read = number_of_demo_bytes_read;

            self.g_demos.demo_data[start] &= 0x7f; // this removes the MSB from the levelNumber that was added in the speed fix mods
            let is_zero = self.g_selected_original_demo_level_number == 0;
            self.g_selected_original_demo_level_number = 0;
            if is_zero {
                self.g_demos.demo_data[start] |= 0x80;
                // This sets the MSB?? maybe the "interpreter" later needs it
            }

            // Make sure the demo ends with 0xFF
            let demo_last_byte_index = (start + number_of_demo_bytes_read).wrapping_sub(1);
            if (number_of_demo_bytes_read <= 1
                || self.g_demos.demo_data[demo_last_byte_index] != 0xff)
                && demo_last_byte_index < K_MAX_BASE_DEMO_SIZE - 1
            {
                number_of_demo_bytes_read += 1;
                self.g_demos.demo_data[demo_last_byte_index.wrapping_add(1)] = 0xff;
            }

            self.g_demos.demo_first_indices[i] = self.g_demo_current_input_index;
            self.g_demo_current_input_index += number_of_demo_bytes_read as u16;

            if self.g_is_sp_demo_available_to_run == 1 {
                // Only the demo given on the command line
                return 1;
            }
        }

        K_NUMBER_OF_DEMOS as u8
    }
}

// These are literally the first 4 bytes of the original files, used by the spfix version to detect when a demo from
// the original game was being parsed (since those had a different format).

#[derive(Default, Clone, Copy)]
struct FirstOriginalDemoFileChunk {
    pub level_number: u8,
    pub first_user_inputs: [u8; 3],
}

const K_MAX_DEMO_INPUT_STEPS: usize = 48648;
const K_MAX_BASE_DEMO_SIZE: usize = 1 + K_MAX_DEMO_INPUT_STEPS + 1;

// This struct defines the demo format of the original game (previous to the speed fix mods)
#[derive(Clone, Copy)]
struct BaseDemo {
    // In demos recorded with the original game (not speed fix versions), it was the level number. After the speed fix
    // versions, the level itself was included in the demo file, so they set the MSB to 1 to mark them and this byte
    // loses its original function.
    //
    pub level_number: u8,
    pub input_steps: [u8; K_MAX_DEMO_INPUT_STEPS + 1], // of UserInput, finishes with 0xFF
}

const K_MAX_DEMO_SIGNATURE_LENGTH: usize = 511;
const K_MAX_DEMO_SIGNATURE_SIZE: usize = K_MAX_DEMO_SIGNATURE_LENGTH + 1;

// This struct defines the demo format of the game after the speed fix mods (which includes a demo of the original
// format inside).
#[derive(Clone)]
struct DemoFile {
    pub level: Level,
    pub base_demo: BaseDemo,
    pub signature: [u8; K_MAX_DEMO_SIGNATURE_SIZE], // text that ends with 0xFF
}

#[derive(Clone)]
pub struct Demos {
    pub demo_first_indices: [u16; K_NUMBER_OF_DEMOS + 1], // index of the last byte of all demos (starting at demo-segment:0000). there are 11 words because the end of this "list" is marked with 0xFFFF
    pub demo_data: [u8; 1 + K_MAX_DEMO_INPUT_STEPS + 1], // to fit at least one huge demo with 1 byte for level number, then all the possible steps, then 0xFF
    pub level: Box<[Level; K_NUMBER_OF_DEMOS]>,
    /// The same levels as read from the demo files
    pub level_raw: Box<[[u8; K_LEVEL_DATA_LENGTH]; K_NUMBER_OF_DEMOS]>,
}

impl Demos {
    pub fn new() -> Demos {
        Demos {
            demo_first_indices: [0xff; K_NUMBER_OF_DEMOS + 1],
            demo_data: [(); 1 + K_MAX_DEMO_INPUT_STEPS + 1].map(|_| 0),
            level: Box::new([(); K_NUMBER_OF_DEMOS].map(|_| Level::new())),
            level_raw: Box::new([[0; K_LEVEL_DATA_LENGTH]; K_NUMBER_OF_DEMOS]),
        }
    }
}
