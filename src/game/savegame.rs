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

//! Game state snapshots (port of open-supaplex savegame.c): Ctrl+W saves the
//! level being played to SAVEGAME.SAV, Ctrl+L loads it back, and `-v` starts
//! from it.
//!
//! The file is the same INI file as open-supaplex's: an `[OSPX]` section with
//! the same keys, binary data in base64.

use crate::game::Game;
use crate::game::globals::*;
use crate::game::graphics::K_PANEL_BITMAP_HEIGHT;
use crate::game::keyboard::UserInput;
use std::collections::HashMap;
use std::path::PathBuf;

/// Section holding the snapshot (open-supaplex kSaveGameMagicNumber)
const K_SAVE_GAME_MAGIC_NUMBER: &str = "OSPX";
/// Snapshots from another version are refused (open-supaplex kGameVersion)
const K_GAME_VERSION: i64 = 0x71;

const K_MURPHY_ANIMATION_KEY_BASE: &str = "MurphyAnimation";
const K_CURRENT_LEVEL_KEY_BASE: &str = "CurrentLevel";
const K_CURRENT_LEVEL_SPECIAL_PORTS_KEY_BASE: &str = "CurrentLevel_specialPortsInfo";

/// Integer values of a snapshot, as stored in the file.
trait IntField {
    fn get(&self) -> i64;
    fn set(&mut self, value: i64);
}

macro_rules! int_field {
    ($($t:ty),*) => {$(
        impl IntField for $t {
            fn get(&self) -> i64 { *self as i64 }
            fn set(&mut self, value: i64) { *self = value as $t; }
        }
    )*};
}
int_field!(u8, u16, i16, i32);

impl IntField for bool {
    fn get(&self) -> i64 {
        *self as i64
    }
    fn set(&mut self, value: i64) {
        *self = value != 0;
    }
}

/// Positions can be negative (left of the level), as in the original.
impl IntField for usize {
    fn get(&self) -> i64 {
        *self as isize as i64
    }
    fn set(&mut self, value: i64) {
        *self = value as isize as usize;
    }
}

impl IntField for UserInput {
    fn get(&self) -> i64 {
        *self as i64
    }
    fn set(&mut self, value: i64) {
        *self = UserInput::from_demo(value as u8);
    }
}

impl IntField for PlayerLevelState {
    fn get(&self) -> i64 {
        *self as i64
    }
    fn set(&mut self, value: i64) {
        if let Ok(state) = PlayerLevelState::try_from(value as u8) {
            *self = state;
        }
    }
}

/// Reads or writes the snapshot values: `visit` gets each key with its value,
/// and may change it.
type Visitor<'v> = dyn FnMut(&str, &mut dyn IntField) + 'v;

impl Game<'_> {
    fn snapshot_path(&self) -> PathBuf {
        PathBuf::from(RESSOURCES_PATH).join(&self.files.savegame)
    }

    /// Every integer value of the snapshot, in the order of open-supaplex.
    fn visit_snapshot_ints(&mut self, visit: &mut Visitor) {
        let s = &mut self.states;
        visit("IsGravityEnabled", &mut s.g_is_gravity_enabled);
        visit("AreZonksFrozen", &mut s.g_are_zonks_frozen);
        visit("NumberOfInfoTrons", &mut s.g_number_of_info_trons);
        visit("NumberOfSpecialPorts", &mut s.g_number_of_special_ports);
        visit("RandomSeed", &mut s.g_random_seed);
        visit(
            "AuxGameSeconds20msAccumulator",
            &mut s.g_aux_game_seconds_20ms_accumulator,
        );
        visit("GameSeconds", &mut s.g_game_seconds);
        visit("GameMinutes", &mut s.g_game_minutes);
        visit("GameHours", &mut s.g_game_hours);
        visit(
            "ShouldUpdateTotalLevelTime",
            &mut s.g_should_update_total_level_time,
        );
        visit("LevelFailed", &mut s.g_level_failed);
        visit(
            "CurrentPlayerLevelState",
            &mut s.g_current_player_level_state,
        );
        visit("IsExplosionStarted", &mut s.g_is_explosion_started);
        visit("ShouldShowGamePanel", &mut s.g_should_show_game_panel);
        visit(
            "ToggleGamePanelKeyAutoRepeatCounter",
            &mut s.g_toggle_game_panel_key_auto_repeat_counter,
        );
        visit("MurphyTileX", &mut s.g_murphy_tile_x);
        visit("MurphyTileY", &mut s.g_murphy_tile_y);
        visit("MurphyPreviousLocation", &mut s.g_murphy_previous_location);
        visit("MurphyLocation", &mut s.g_murphy_location);
        visit("IsMurphyLookingLeft", &mut s.g_is_murphy_looking_left);
        visit(
            "MurphyYawnAndSleepCounter",
            &mut s.g_murphy_yawn_and_sleep_counter,
        );
        visit("IsMurphyUpdated", &mut s.g_is_murphy_updated);
        visit("ShouldKillMurphy", &mut s.g_should_kill_murphy);
        visit(
            "PreviousUserInputWasNone",
            &mut s.g_previous_user_input_was_none,
        );
        visit("AreEnemiesFrozen", &mut s.g_are_enemies_frozen);
        visit("ScratchGravity", &mut s.g_scratch_gravity);
        visit(
            "IsMurphyGoingThroughPortal",
            &mut s.g_is_murphy_going_through_portal,
        );
        visit(
            "PlantedRedDiskCountdown",
            &mut s.g_planted_red_disk_countdown,
        );
        visit("PlantedRedDiskPosition", &mut s.g_planted_red_disk_position);
        let d = &mut self.demo_manager;
        visit("DemoCurrentInputIndex", &mut d.g_demo_current_input_index);
        visit("DemoCurrentInput", &mut d.g_demo_current_input);
        visit(
            "DemoCurrentInputRepeatCounter",
            &mut d.g_demo_current_input_repeater_count,
        );
        visit(
            "DemoIndexOrDemoLevelNumber",
            &mut d.g_demo_index_or_demo_level_number,
        );
        let s = &mut self.states;
        visit("MurphyPositionX", &mut s.g_murphy_position_x);
        visit("MurphyPositionY", &mut s.g_murphy_position_y);
        visit(
            "MurphyCounterToStartPushAnimation",
            &mut s.g_murphy_counter_to_start_push_animation,
        );
        let a = &mut s.g_current_murphy_animation;
        let k = |name: &str| format!("{}_{}", K_MURPHY_ANIMATION_KEY_BASE, name);
        visit(
            &k("animationCoordinatesOffset"),
            &mut a.animation_coordinates_offset,
        );
        visit(
            &k("animationCoordinatesOffsetIncrement"),
            &mut a.animation_coordinates_offset_increment,
        );
        visit(&k("width"), &mut a.width);
        visit(&k("height"), &mut a.height);
        visit(&k("animationIndex"), &mut a.animation_index);
        visit(&k("speedX"), &mut a.speed_x);
        visit(&k("speedY"), &mut a.speed_y);
        visit(&k("currentFrame"), &mut a.current_frame);
        visit(
            "NumberOfRemainingInfotrons",
            &mut s.g_number_of_remaining_infotrons,
        );
        visit("TotalNumberOfInfotrons", &mut s.g_total_number_of_infotrons);
        visit(
            "NumberOfRemainingRedDisks",
            &mut s.g_number_of_remaining_red_disks,
        );
        visit("FrameCounter", &mut s.g_frame_counter);
        visit(
            "TerminalMaxFramesToNextScroll",
            &mut s.g_terminal_max_frames_to_next_scroll,
        );
        visit(
            "AreYellowDisksDetonated",
            &mut s.g_are_yellow_disks_detonated,
        );
        visit("ShouldLeaveMainMenu", &mut s.g_should_leave_main_menu);
        visit("ShouldExitLevel", &mut s.g_should_exit_level);
        visit("QuitLevelCountdown", &mut s.g_quit_level_countdown);
        visit(
            "AdditionalInfoInGamePanelFrameCounter",
            &mut s.g_additional_info_in_game_panel_frame_counter,
        );

        let l = &mut s.g_current_level;
        let k = |name: &str| format!("{}_{}", K_CURRENT_LEVEL_KEY_BASE, name);
        visit(&k("initialGravitation"), &mut l.initial_gravitation);
        visit(&k("speedFixMagicNumber"), &mut l.speed_fix_magic_number);
        visit(&k("freezeZonks"), &mut l.freeze_zonks);
        visit(&k("numberOfInfotrons"), &mut l.number_of_infotrons);
        visit(&k("numberOfSpecialPorts"), &mut l.number_of_special_ports);
        for (idx, port) in l.special_ports_info.iter_mut().enumerate() {
            let k = |name: &str| {
                format!(
                    "{}_{}_{}",
                    K_CURRENT_LEVEL_SPECIAL_PORTS_KEY_BASE, idx, name
                )
            };
            // open-supaplex keeps the position as read from the file (big-endian)
            let mut position = port.position.swap_bytes();
            visit(&k("position"), &mut position);
            port.position = position.swap_bytes();
            visit(&k("gravity"), &mut port.gravity);
            visit(&k("freezeZonks"), &mut port.freeze_zonks);
            visit(&k("freezeEnemies"), &mut port.freeze_enemies);
            visit(&k("unused"), &mut port.unused);
        }
        visit(&k("scrambledSpeed"), &mut l.scrambled_speed);
        visit(&k("scrambledChecksum"), &mut l.scrambled_checksum);
        visit(&k("randomSeed"), &mut l.random_seed);
    }

    /// The binary values of the snapshot.
    fn snapshot_blobs(&self) -> Vec<(String, Vec<u8>)> {
        let level_name = if self.g_is_playing_demo {
            &self.demo_manager.g_current_demo_level_name
        } else {
            &self.states.g_current_level_name
        };
        let level = &self.states.g_current_level;
        let k = |name: &str| format!("{}_{}", K_CURRENT_LEVEL_KEY_BASE, name);
        vec![
            (
                "LevelName".into(),
                fixed_bytes(level_name, K_LIST_LEVEL_NAME_LENGTH),
            ),
            (
                "LevelState".into(),
                self.states.g_current_level_state.state_bytes(),
            ),
            (
                "ExplosionTimers".into(),
                self.states.g_current_level_state.timer_bytes(),
            ),
            (k("tiles"), level.tiles.to_vec()),
            (k("unused"), level.unused.to_vec()),
            (k("name"), fixed_bytes(&level.name, K_LEVEL_NAME_LENGTH - 1)),
        ]
    }

    /// Port of saveGameState(): writes the snapshot file.
    pub(super) fn save_game_state(&mut self) -> Result<(), String> {
        let mut text = format!("\n[{}]\n", K_SAVE_GAME_MAGIC_NUMBER);
        text += &format!("Version={}\n", K_GAME_VERSION);
        let blobs = self.snapshot_blobs();
        // Same order as open-supaplex: name, level state and timers first
        for (key, data) in &blobs[..3] {
            text += &format!("{}={}\n", key, encode_base64(data));
        }
        let mut ints = Vec::new();
        self.visit_snapshot_ints(&mut |key, value| ints.push((key.to_string(), value.get())));
        for (key, value) in ints {
            text += &format!("{}={}\n", key, value);
        }
        for (key, data) in &blobs[3..] {
            text += &format!("{}={}\n", key, encode_base64(data));
        }
        std::fs::write(self.snapshot_path(), text).map_err(|e| e.to_string())
    }

    /// Port of canLoadGameState()
    pub(super) fn can_load_game_state(&self) -> bool {
        self.snapshot_path().is_file()
    }

    /// Port of loadGameState(): reads the snapshot file into the game state.
    /// Nothing changes if the file can't be used.
    pub(super) fn load_game_state(&mut self) -> Result<(), String> {
        let text = std::fs::read_to_string(self.snapshot_path()).map_err(|e| e.to_string())?;
        let values = parse_ini_section(&text, K_SAVE_GAME_MAGIC_NUMBER);
        let int = |key: &str| values.get(key).and_then(|v| v.trim().parse::<i64>().ok());
        if int("Version") != Some(K_GAME_VERSION) {
            return Err("not a snapshot of this version".into());
        }

        let blob = |key: &str| -> Result<Vec<u8>, String> {
            values
                .get(key)
                .and_then(|v| decode_base64(v.trim()))
                .ok_or(format!("missing or invalid {}", key))
        };
        let k = |name: &str| format!("{}_{}", K_CURRENT_LEVEL_KEY_BASE, name);
        let level_name = blob("LevelName")?;
        let state = blob("LevelState")?;
        let timers = blob("ExplosionTimers")?;
        let tiles = blob(&k("tiles"))?;
        let unused = blob(&k("unused"))?;
        let name = blob(&k("name"))?;
        let level = &self.states.g_current_level;
        if state.len() != 2 * (K_SIZE_OF_LEVEL_STATE_PRECEDING_PADDING + K_LEVEL_DATA_LENGTH)
            || timers.len() != K_LEVEL_DATA_LENGTH
            || tiles.len() != level.tiles.len()
            || unused.len() != level.unused.len()
        {
            return Err("wrong data size".into());
        }

        // Everything checked: apply
        self.states.g_current_level_name = text_from_bytes(&level_name);
        self.states.g_current_level_state.set_state_bytes(&state);
        self.states.g_current_level_state.set_timer_bytes(&timers);
        let level = &mut self.states.g_current_level;
        level.tiles.copy_from_slice(&tiles);
        level.unused.copy_from_slice(&unused);
        level.name = text_from_bytes(&name);
        // Values missing from the file keep their current value
        self.visit_snapshot_ints(&mut |key, value| {
            if let Some(v) = int(key) {
                value.set(v);
            }
        });
        Ok(())
    }

    /// Port of saveGameSnapshot()
    pub(super) fn save_game_snapshot(&mut self) {
        match self.save_game_state() {
            Ok(()) => self.show_game_panel_info("WR"),
            Err(e) => {
                log::warn!("Can't save {}: {}", self.snapshot_path().display(), e);
                self.show_game_panel_info("XX");
            }
        }
    }

    /// Port of loadGameSnapshot()
    pub(super) fn load_game_snapshot(&mut self) {
        if !self.can_load_game_state() {
            self.show_game_panel_info("XX");
            return;
        }
        if let Err(e) = self.load_game_state() {
            log::warn!("Can't load {}: {}", self.snapshot_path().display(), e);
            self.show_game_panel_info("XX");
            return;
        }

        self.force_restore_original_fancy_tiles();
        self.g_is_playing_demo = false;
        self.keyboard.borrow_mut().g_current_user_input = UserInput::None;
        self.generate_random_seed_from_clock();
        self.generate_random_number();
        self.draw_fixed_level();
        self.draw_game_panel();
        self.convert_to_easy_tiles();
        self.scroll_to_murphy();
        self.states.g_last_drawn_minutes_and_seconds = 0xFFFF;
        self.states.g_last_drawn_hours = 0xFF;
        self.draw_game_time();
        self.g_has_user_cheated = true;

        self.show_game_panel_info("LD");

        self.states.g_current_panel_height = if self.states.g_should_show_game_panel {
            K_PANEL_BITMAP_HEIGHT
        } else {
            0
        };
        self.graphics
            .draw_current_level_viewport(self.states.g_current_panel_height);
    }

    /// Port of loc_49C2C: a two-letter status in the game panel ("WR" saved,
    /// "LD" loaded, "XX" error).
    fn show_game_panel_info(&mut self, text: &str) {
        self.graphics
            .draw_text_with_chars8_font_to_game_panel(304, 14, 6, text.to_string());
        self.states.g_additional_info_in_game_panel_frame_counter = 0x46;
    }

    /// Port of checkDebugKeys(), the snapshot part: start from the snapshot
    /// when asked on the command line, Ctrl+W saves, Ctrl+L loads.
    /// Returns true when it handled a snapshot key.
    pub(super) fn check_snapshot_keys(&mut self) -> bool {
        if self.g_should_start_from_saved_snapshot {
            self.g_should_start_from_saved_snapshot = false;
            self.load_game_snapshot();
            return true;
        }
        let keyboard = self.keyboard.borrow();
        if !keyboard.g_is_left_control_key_pressed {
            return false;
        }
        let (save, load) = (keyboard.g_is_w_key_pressed, keyboard.g_is_l_key_pressed);
        drop(keyboard);
        if save {
            self.save_game_snapshot();
        } else if load {
            self.load_game_snapshot();
        }
        save || load
    }

    /// Port of forceRestoreOriginalFancyTiles()
    fn force_restore_original_fancy_tiles(&mut self) {
        self.states.g_is_showing_fancy_tiles = false;
        self.restore_original_fancy_tiles();
    }

    /// Port of restoreOriginalFancyTiles(): undoes convert_to_easy_tiles.
    fn restore_original_fancy_tiles(&mut self) {
        const HARDWARE: u8 = LevelTileType::Hardware as u8;
        const CHIP: u8 = LevelTileType::Chip as u8;
        const HARDWARE_2: u8 = LevelTileType::Hardware2 as u8;
        for i in 0..K_LEVEL_SIZE {
            if self.states.g_current_level_state[i].tile == LevelTileType::Explosion as u8 {
                self.states.g_current_level_state[i].tile = 0xF1;
            }
        }

        let was_showing_fancy_tiles = self.states.g_is_showing_fancy_tiles;
        self.states.g_is_showing_fancy_tiles = false;
        if was_showing_fancy_tiles {
            return;
        }

        for i in 0..K_LEVEL_SIZE {
            let tile = self.states.g_current_level_state[i];
            if tile.state != 0 || tile.tile != HARDWARE {
                continue;
            }
            let original = self.states.g_current_level.tiles[i];
            if (HARDWARE_2..=LevelTileType::Hardware11 as u8).contains(&original) {
                self.states.g_current_level_state[i].tile = original;
            }
        }

        for i in 0..K_LEVEL_SIZE {
            let tile = self.states.g_current_level_state[i];
            if tile.state != 0 || tile.tile != CHIP {
                continue;
            }
            let original = self.states.g_current_level.tiles[i];
            if (LevelTileType::HorizontalChipLeft as u8..=LevelTileType::HorizontalChipBottom as u8)
                .contains(&original)
                && original - HARDWARE_2 >= LevelTileType::PortDown as u8
            {
                self.states.g_current_level_state[i].tile = original;
            }
        }

        self.states.g_is_showing_fancy_tiles = true;
    }
}

/// `text` as `length` bytes, padded with zeros (C char arrays).
fn fixed_bytes(text: &str, length: usize) -> Vec<u8> {
    let mut bytes = text.as_bytes().to_vec();
    bytes.resize(length, 0);
    bytes
}

/// A C string from its bytes: up to the first zero.
fn text_from_bytes(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|b| *b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

/// The `key=value` lines of `[section]`.
fn parse_ini_section(text: &str, section: &str) -> HashMap<String, String> {
    let mut values = HashMap::new();
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            in_section = name == section;
        } else if in_section && let Some((key, value)) = line.split_once('=') {
            values.insert(key.trim().to_string(), value.to_string());
        }
    }
    values
}

const BASE64_CHARS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// Standard base64 with padding (open-supaplex encodeBase64)
fn encode_base64(input: &[u8]) -> String {
    let mut output = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let v = (chunk[0] as u32) << 16
            | (*chunk.get(1).unwrap_or(&0) as u32) << 8
            | *chunk.get(2).unwrap_or(&0) as u32;
        output.push(BASE64_CHARS[(v >> 18) as usize & 0x3F] as char);
        output.push(BASE64_CHARS[(v >> 12) as usize & 0x3F] as char);
        output.push(if chunk.len() > 1 {
            BASE64_CHARS[(v >> 6) as usize & 0x3F] as char
        } else {
            '='
        });
        output.push(if chunk.len() > 2 {
            BASE64_CHARS[v as usize & 0x3F] as char
        } else {
            '='
        });
    }
    output
}

/// Decodes [`encode_base64`]'s output; None if it is not valid base64.
fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    if bytes.len() % 4 != 0 {
        return None;
    }
    let value = |c: u8| BASE64_CHARS.iter().position(|b| *b == c).map(|p| p as u32);
    let mut output = Vec::with_capacity(bytes.len() / 4 * 3);
    for (i, quad) in bytes.chunks(4).enumerate() {
        let last = i == bytes.len() / 4 - 1;
        let padding = quad.iter().rev().take_while(|c| **c == b'=').count();
        if padding > 2 || (padding > 0 && !last) {
            return None;
        }
        let mut v = 0;
        for c in &quad[..4 - padding] {
            v = v << 6 | value(*c)?;
        }
        v <<= 6 * padding;
        output.push((v >> 16) as u8);
        if padding < 2 {
            output.push((v >> 8) as u8);
        }
        if padding < 1 {
            output.push(v as u8);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_round_trip() {
        for data in [&b""[..], b"f", b"fo", b"foo", b"foob", b"fooba", b"foobar"] {
            assert_eq!(decode_base64(&encode_base64(data)).unwrap(), data);
        }
        assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(encode_base64(b"fo"), "Zm8=");
        assert!(decode_base64("Zm8").is_none());
        assert!(decode_base64("Z=8=").is_none());
    }

    #[test]
    fn reads_the_snapshot_section() {
        let values = parse_ini_section(
            "\n[Other]\nVersion=1\n\n[OSPX]\nVersion=113\nLevelName=AA==\n",
            "OSPX",
        );
        assert_eq!(values.get("Version").unwrap(), "113");
        assert_eq!(values.get("LevelName").unwrap(), "AA==");
    }

    #[test]
    fn c_strings() {
        assert_eq!(fixed_bytes("ab", 4), vec![b'a', b'b', 0, 0]);
        assert_eq!(text_from_bytes(b"ab\0cd"), "ab");
    }
}
