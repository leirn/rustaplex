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

//! The advanced options menu (port of open-supaplex runAdvancedOptionsRootMenu
//! and menu.c), opened with Escape or P in a level or in the main menu, and
//! its settings file ADVANCED.CFG.

use crate::game::Game;
use crate::game::demo::K_NUMBER_OF_DEMOS;
use crate::game::globals::*;
use crate::game::graphics::{K_SCREEN_WIDTH, PaletteType};
use crate::game::savegame::parse_ini_section;
use std::path::PathBuf;

const K_ADVANCED_CONFIG_FILENAME: &str = "ADVANCED.CFG";
const K_GENERAL_SECTION: &str = "general";
const K_DEBUG_SECTION: &str = "debug";

/// Volumes go from 0 to 10
const K_MAX_VOLUME: u8 = 10;
/// Scaling modes: fit (default), zoom, integer factor, stretch, 4:3
pub const K_NUMBER_OF_SCALING_MODES: u8 = 5;

type TitleBuilder = fn(&Game) -> String;
type Action = fn(&mut Game);

/// One line of the menu: a fixed title or one built from a setting, and what
/// Enter, Left and Right do on it.
#[derive(Clone)]
struct MenuEntry {
    title: &'static str,
    title_builder: Option<TitleBuilder>,
    select: Option<Action>,
    decrement: Option<Action>,
    increment: Option<Action>,
}

impl MenuEntry {
    fn action(title: &'static str, select: Action) -> MenuEntry {
        MenuEntry {
            title,
            title_builder: None,
            select: Some(select),
            decrement: None,
            increment: None,
        }
    }

    fn setting(title_builder: TitleBuilder, decrement: Action, increment: Action) -> MenuEntry {
        MenuEntry {
            title: "",
            title_builder: Some(title_builder),
            select: None,
            decrement: Some(decrement),
            increment: Some(increment),
        }
    }

    fn toggle(title_builder: TitleBuilder, toggle: Action) -> MenuEntry {
        MenuEntry {
            title: "",
            title_builder: Some(title_builder),
            select: Some(toggle),
            decrement: Some(toggle),
            increment: Some(toggle),
        }
    }

    fn title(&self, game: &Game) -> String {
        match self.title_builder {
            Some(builder) => builder(game),
            None => self.title.to_string(),
        }
    }
}

/// Port of AdvancedOptionsMenu (menu.c)
struct Menu {
    title: String,
    entries: Vec<MenuEntry>,
    selected: usize,
}

impl Menu {
    fn new(title: &str) -> Menu {
        Menu {
            title: title.to_string(),
            entries: Vec::new(),
            selected: 0,
        }
    }

    fn add(&mut self, entry: MenuEntry) {
        self.entries.push(entry);
    }

    fn move_up(&mut self) {
        self.selected = if self.selected == 0 {
            self.entries.len() - 1
        } else {
            self.selected - 1
        };
    }

    fn move_down(&mut self) {
        self.selected = (self.selected + 1) % self.entries.len();
    }
}

impl Game<'_> {
    /// Port of runAdvancedOptionsRootMenu()
    pub(super) fn run_advanced_options_root_menu(&mut self) {
        let in_main_menu = self.g_is_main_menu;
        let playing_demo = self.g_is_playing_demo;
        let mut menu = Menu::new(&format!("{} {}", GAME_NAME, VERSION_STRING));

        menu.add(MenuEntry::action(
            if playing_demo {
                "RESUME DEMO"
            } else {
                "RESUME GAME"
            },
            |game| game.g_should_close_advanced_menu = true,
        ));
        if in_main_menu {
            menu.add(MenuEntry::setting(
                level_set_title,
                |game| game.change_level_set_from_advanced_menu(true),
                |game| game.change_level_set_from_advanced_menu(false),
            ));
        }
        if playing_demo && !in_main_menu {
            menu.add(MenuEntry::action("STOP DEMO AND PLAY", |game| {
                game.stop_demo_and_play();
                game.g_should_close_advanced_menu = true;
            }));
        }
        if !in_main_menu {
            menu.add(MenuEntry::action(
                if playing_demo {
                    "RESTART DEMO"
                } else {
                    "RESTART LEVEL"
                },
                |game| {
                    game.restart_level();
                    game.g_should_close_advanced_menu = true;
                },
            ));
            menu.add(MenuEntry::setting(
                |game| format!("GAME SPEED: {}", game.g_game_speed),
                |game| game.decrease_game_speed(),
                |game| game.increase_game_speed(),
            ));
        }
        menu.add(MenuEntry::setting(
            |game| format!("MUSIC VOLUME: {}", game.sounds.music_volume()),
            |game| {
                let volume = game.sounds.music_volume();
                game.sounds.set_music_volume(volume.saturating_sub(1));
            },
            |game| {
                let volume = game.sounds.music_volume();
                if volume < K_MAX_VOLUME {
                    game.sounds.set_music_volume(volume + 1);
                }
            },
        ));
        menu.add(MenuEntry::setting(
            |game| format!("FX VOLUME: {}", game.sounds.sound_effects_volume()),
            |game| {
                let volume = game.sounds.sound_effects_volume();
                game.sounds
                    .set_sound_effects_volume(volume.saturating_sub(1));
            },
            |game| {
                let volume = game.sounds.sound_effects_volume();
                if volume < K_MAX_VOLUME {
                    game.sounds.set_sound_effects_volume(volume + 1);
                }
            },
        ));
        menu.add(MenuEntry::setting(
            scaling_mode_title,
            |game| {
                let mode = game.video.borrow().scaling_mode();
                let mode = (mode + K_NUMBER_OF_SCALING_MODES - 1) % K_NUMBER_OF_SCALING_MODES;
                game.video.borrow_mut().set_scaling_mode_index(mode);
            },
            |game| {
                let mode = game.video.borrow().scaling_mode();
                let mode = (mode + 1) % K_NUMBER_OF_SCALING_MODES;
                game.video.borrow_mut().set_scaling_mode_index(mode);
            },
        ));
        if in_main_menu {
            menu.add(MenuEntry {
                title: "",
                title_builder: Some(|game| {
                    format!("PLAY DEMO: {}", game.g_advanced_menu_play_demo_index)
                }),
                select: Some(|game| {
                    let index = game.g_advanced_menu_play_demo_index as u16;
                    game.play_demo(index);
                    game.g_should_close_advanced_menu = true;
                }),
                decrement: Some(|game| {
                    game.g_advanced_menu_play_demo_index =
                        game.g_advanced_menu_play_demo_index.saturating_sub(1);
                }),
                increment: Some(|game| {
                    if (game.g_advanced_menu_play_demo_index as usize) < K_NUMBER_OF_DEMOS - 1 {
                        game.g_advanced_menu_play_demo_index += 1;
                    }
                }),
            });
        }
        if !in_main_menu && !playing_demo {
            if self.g_is_recording_demo {
                menu.add(MenuEntry::action("STOP RECORDING DEMO", |game| {
                    game.stop_recording_demo();
                    game.g_should_close_advanced_menu = true;
                }));
            } else {
                menu.add(MenuEntry {
                    title: "",
                    title_builder: Some(|game| {
                        format!("RECORD DEMO: {}", game.g_advanced_menu_record_demo_index)
                    }),
                    select: Some(|game| {
                        let index = game.g_advanced_menu_record_demo_index;
                        game.record_demo(index);
                        game.g_should_close_advanced_menu = true;
                    }),
                    decrement: Some(|game| {
                        game.g_advanced_menu_record_demo_index =
                            game.g_advanced_menu_record_demo_index.saturating_sub(1);
                    }),
                    increment: Some(|game| {
                        if (game.g_advanced_menu_record_demo_index as usize) < K_NUMBER_OF_DEMOS - 1
                        {
                            game.g_advanced_menu_record_demo_index += 1;
                        }
                    }),
                });
            }
        }
        menu.add(MenuEntry::action("DEBUG (DANGER)", |game| {
            game.run_debug_options_menu()
        }));
        if !in_main_menu {
            menu.add(MenuEntry::action("EXIT LEVEL", |game| {
                game.states.g_should_kill_murphy = true;
                game.g_should_close_advanced_menu = true;
            }));
        } else {
            menu.add(MenuEntry::action("EXIT GAME", |game| {
                game.g_should_exit_game = true;
                game.g_should_close_advanced_menu = true;
            }));
        }

        self.g_should_close_advanced_menu = false;
        let screen = self.video.borrow().get_screen_pixels();
        self.g_advanced_menu_base_bitmap = Some(screen);
        self.graphics.set_palette(PaletteType::GameDimmedPalette);

        self.run_advanced_options_menu(&mut menu);

        self.write_advanced_config();

        if let Some(screen) = self.g_advanced_menu_base_bitmap.take() {
            self.video.borrow_mut().set_screen_pixels(screen);
        }
        self.graphics.video_loop();
        self.graphics.set_palette(PaletteType::GamePalette);

        if self.g_has_changed_level_set_from_advanced_menu {
            self.update_menu_after_level_set_changed();
            self.g_has_changed_level_set_from_advanced_menu = false;
        }
    }

    /// Port of handleDebugOptionSelection(): the debug submenu
    fn run_debug_options_menu(&mut self) {
        let mut menu = Menu::new("DEBUG (DANGER)");
        menu.add(MenuEntry::toggle(
            |game| on_off("DISPLAY FPS", game.graphics.g_should_show_fps),
            |game| game.graphics.g_should_show_fps = !game.graphics.g_should_show_fps,
        ));
        menu.add(MenuEntry::toggle(
            |game| on_off("LIMIT FPS", game.graphics.g_should_limit_fps),
            |game| game.graphics.g_should_limit_fps = !game.graphics.g_should_limit_fps,
        ));
        if !self.g_is_main_menu {
            menu.add(MenuEntry::action("LOAD GAME STATE", |game| {
                game.load_game_snapshot()
            }));
            menu.add(MenuEntry::action("SAVE GAME STATE", |game| {
                game.save_game_snapshot()
            }));
            menu.add(MenuEntry::action("MOVE FREELY", |game| {
                game.states.g_is_move_scroll_mode_enabled = true;
                game.g_should_close_advanced_menu = true;
            }));
            // Same list as open-supaplex, "REMOVE HARDWARE" twice included
            let removals: [(&'static str, Action); 6] = [
                ("REMOVE ZONKS", |game| {
                    game.remove_tiles_from_menu(LevelTileType::Zonk)
                }),
                ("REMOVE HARDWARE", |game| {
                    game.remove_tiles_from_menu(LevelTileType::Hardware)
                }),
                ("REMOVE SNIK SNAKS", |game| {
                    game.remove_tiles_from_menu(LevelTileType::SnikSnak)
                }),
                ("REMOVE CHIPS", |game| {
                    game.remove_tiles_from_menu(LevelTileType::Chip)
                }),
                ("REMOVE HARDWARE", |game| {
                    game.remove_tiles_from_menu(LevelTileType::Hardware)
                }),
                ("REMOVE BASE", |game| {
                    game.remove_tiles_from_menu(LevelTileType::Base)
                }),
            ];
            for (title, action) in removals {
                menu.add(MenuEntry::action(title, action));
            }
        }
        self.run_advanced_options_menu(&mut menu);
    }

    fn remove_tiles_from_menu(&mut self, tile_type: LevelTileType) {
        self.remove_tiles(tile_type);
        self.g_should_close_advanced_menu = true;
    }

    fn change_level_set_from_advanced_menu(&mut self, descending: bool) {
        self.rotate_level_set(descending);
        self.g_has_changed_level_set_from_advanced_menu = true;
    }

    fn increase_game_speed(&mut self) {
        if (self.g_game_speed as usize) < K_NUMBER_OF_GAME_SPEEDS - 1 {
            self.g_game_speed += 1;
        }
        self.update_demo_recording_lowest_speed();
    }

    fn decrease_game_speed(&mut self) {
        self.g_game_speed = self.g_game_speed.saturating_sub(1);
        self.update_demo_recording_lowest_speed();
    }

    /// A demo keeps the lowest speed it was played at
    fn update_demo_recording_lowest_speed(&mut self) {
        if self.g_game_speed < self.g_demo_recording_lowest_speed {
            self.g_demo_recording_lowest_speed = self.g_game_speed;
        }
    }

    /// Port of runAdvancedOptionsMenu(): one action per key press
    fn run_advanced_options_menu(&mut self, menu: &mut Menu) {
        self.sounds.play_fall_sound();
        self.advanced_options_menu_wait_for_key_release();
        loop {
            if self.handle_advanced_options_menu_input(menu) {
                break;
            }
            self.render_advanced_options_menu(menu);
            self.advanced_options_menu_wait_for_key_release();
            self.advanced_options_menu_wait_for_key_press();
            if self.g_should_exit_game {
                break;
            }
        }
        self.advanced_options_menu_wait_for_key_release();
    }

    /// Port of handleAdvancedOptionsMenuInput(): true to close the menu
    fn handle_advanced_options_menu_input(&mut self, menu: &mut Menu) -> bool {
        if self.input.is_up_button_pressed() {
            self.sounds.play_base_sound();
            menu.move_up();
        }
        if self.input.is_down_button_pressed() {
            self.sounds.play_base_sound();
            menu.move_down();
        }
        if self.input.is_left_button_pressed() {
            self.sounds.play_base_sound();
            if let Some(action) = menu.entries[menu.selected].decrement {
                action(self);
            }
        }
        if self.input.is_right_button_pressed() {
            self.sounds.play_base_sound();
            if let Some(action) = menu.entries[menu.selected].increment {
                action(self);
            }
        }
        if self.input.is_menu_confirm_button_pressed() {
            self.sounds.play_infotron_sound();
            if let Some(action) = menu.entries[menu.selected].select {
                action(self);
            }
        }
        if self.input.is_menu_cancel_button_pressed() {
            self.sounds.play_push_sound();
            return true;
        }
        if self.input.is_pause_button_pressed() {
            self.sounds.play_push_sound();
            self.g_should_close_advanced_menu = true;
            return true;
        }
        self.g_should_close_advanced_menu || self.g_should_exit_game
    }

    fn any_menu_button_pressed(&mut self) -> bool {
        self.input.is_up_button_pressed()
            || self.input.is_down_button_pressed()
            || self.input.is_left_button_pressed()
            || self.input.is_right_button_pressed()
            || self.input.is_menu_back_button_pressed()
            || self.input.is_menu_confirm_button_pressed()
            || self.input.is_menu_cancel_button_pressed()
            || self.input.is_pause_button_pressed()
    }

    fn advanced_options_menu_wait_for_key_press(&mut self) {
        loop {
            self.int9handler_yielding();
            if self.any_menu_button_pressed() || self.g_should_exit_game {
                break;
            }
        }
    }

    fn advanced_options_menu_wait_for_key_release(&mut self) {
        loop {
            self.int9handler_yielding();
            if !self.any_menu_button_pressed() || self.g_should_exit_game {
                break;
            }
        }
    }

    /// Port of renderAdvancedOptionsMenu(): the menu over the dimmed screen
    fn render_advanced_options_menu(&mut self, menu: &Menu) {
        const K_INITIAL_MENU_X: usize = 104;
        const K_INITIAL_MENU_Y: usize = 16;
        const K_LINES_BELOW_TITLE: usize = 2;
        const K_LINE_HEIGHT: usize = 8;
        const K_CHARACTER_WIDTH: usize = 6;
        const K_TITLE_TEXT_COLOR_INDEX: u8 = 253;
        const K_ENTRY_TEXT_COLOR_INDEX: u8 = 254;
        const K_SELECTED_ENTRY_TEXT_COLOR_INDEX: u8 = 255;

        if let Some(screen) = self.g_advanced_menu_base_bitmap {
            self.video.borrow_mut().set_screen_pixels(screen);
        }
        {
            let mut video = self.video.borrow_mut();
            video.set_global_palette_color(K_TITLE_TEXT_COLOR_INDEX, [255, 255, 255]);
            video.set_global_palette_color(K_ENTRY_TEXT_COLOR_INDEX, [180, 180, 180]);
            video.set_global_palette_color(K_SELECTED_ENTRY_TEXT_COLOR_INDEX, [224, 16, 16]);
        }

        let title_x = K_SCREEN_WIDTH.saturating_sub(menu.title.len() * K_CHARACTER_WIDTH) / 2;
        self.graphics
            .draw_text_with_chars6_font_with_transparent_background(
                title_x,
                K_INITIAL_MENU_Y,
                K_TITLE_TEXT_COLOR_INDEX,
                menu.title.clone(),
            );
        for (i, entry) in menu.entries.iter().enumerate() {
            let color = if i == menu.selected {
                K_SELECTED_ENTRY_TEXT_COLOR_INDEX
            } else {
                K_ENTRY_TEXT_COLOR_INDEX
            };
            let title = entry.title(self);
            self.graphics
                .draw_text_with_chars6_font_with_transparent_background(
                    K_INITIAL_MENU_X,
                    K_INITIAL_MENU_Y + (i + K_LINES_BELOW_TITLE) * (K_LINE_HEIGHT + 1),
                    color,
                    title,
                );
        }
        self.graphics.video_loop();
    }

    fn advanced_config_path() -> PathBuf {
        PathBuf::from(RESSOURCES_PATH).join(K_ADVANCED_CONFIG_FILENAME)
    }

    /// Port of readAdvancedConfig(): player, level set, speed, volumes and
    /// display settings saved by the advanced menu.
    pub(super) fn read_advanced_config(&mut self) {
        let Ok(text) = std::fs::read_to_string(Self::advanced_config_path()) else {
            log::info!("Couldn't read advanced config");
            return;
        };
        let general = parse_ini_section(&text, K_GENERAL_SECTION);
        let debug = parse_ini_section(&text, K_DEBUG_SECTION);
        let int = |section: &std::collections::HashMap<String, String>, key: &str| {
            section.get(key).and_then(|v| v.trim().parse::<i64>().ok())
        };

        if let Some(player) = int(&general, "player") {
            self.states.g_current_player_index =
                player.clamp(0, K_NUMBER_OF_PLAYERS as i64 - 1) as usize;
        }

        // The level set comes from the config only when the original one is used
        if self.level_manager.g_levels_dat_filename.get(8..) == Some("AT")
            && let Some(level_set) = int(&general, "levelSet")
            && (1..=99).contains(&level_set)
        {
            self.set_level_set_suffix(&format!("{:02}", level_set));
        }

        if let Some(speed) = int(&general, "gameSpeed") {
            self.g_game_speed = speed.clamp(0, K_NUMBER_OF_GAME_SPEEDS as i64 - 1) as u8;
        }
        if let Some(volume) = int(&general, "musicVolume") {
            self.sounds
                .set_music_volume(volume.clamp(0, K_MAX_VOLUME as i64) as u8);
        }
        if let Some(volume) = int(&general, "fxVolume") {
            self.sounds
                .set_sound_effects_volume(volume.clamp(0, K_MAX_VOLUME as i64) as u8);
        }
        if let Some(mode) = int(&general, "scalingMode") {
            let mode = mode.clamp(0, K_NUMBER_OF_SCALING_MODES as i64 - 1) as u8;
            self.video.borrow_mut().set_scaling_mode_index(mode);
        }
        if let Some(show) = int(&debug, "displayFPS") {
            self.graphics.g_should_show_fps = show != 0;
        }
        if let Some(limit) = int(&debug, "limitFPS") {
            self.graphics.g_should_limit_fps = limit != 0;
        }
        if let Some(fullscreen) = int(&general, "fullscreen") {
            self.video.borrow_mut().set_fullscreen(fullscreen != 0);
        }
    }

    /// Port of writeAdvancedConfig()
    fn write_advanced_config(&mut self) {
        let suffix = self
            .level_manager
            .g_levels_dat_filename
            .get(8..)
            .unwrap_or("AT");
        let level_set = if suffix == "AT" {
            0
        } else {
            suffix.parse::<i64>().unwrap_or(0)
        };
        let video = self.video.borrow();
        let text = format!(
            "[{}]\nplayer={}\nlevelSet={}\ngameSpeed={}\nmusicVolume={}\nfxVolume={}\nscalingMode={}\nfullscreen={}\n\n[{}]\ndisplayFPS={}\nlimitFPS={}\n",
            K_GENERAL_SECTION,
            self.states.g_current_player_index,
            level_set,
            self.g_game_speed,
            self.sounds.music_volume(),
            self.sounds.sound_effects_volume(),
            video.scaling_mode(),
            video.is_fullscreen() as u8,
            K_DEBUG_SECTION,
            self.graphics.g_should_show_fps as u8,
            self.graphics.g_should_limit_fps as u8,
        );
        drop(video);
        if let Err(e) = std::fs::write(Self::advanced_config_path(), text) {
            log::warn!("Couldn't write advanced config: {}", e);
        }
    }

    /// Uses the level set with this suffix ("AT" for the original one, "00"
    /// to "99"): LEVELS.Dxx and its players, hall of fame and demos.
    pub(super) fn set_level_set_suffix(&mut self, suffix: &str) {
        let base = self.level_manager.g_levels_dat_filename[..8].to_string();
        self.level_manager.g_levels_dat_filename = format!("{}{}", base, suffix);
        self.demo_manager.g_levels_dat_filename = self.level_manager.g_levels_dat_filename.clone();
        self.files.change_suffix(suffix);
    }
}

fn level_set_title(game: &Game) -> String {
    let suffix = game
        .level_manager
        .g_levels_dat_filename
        .get(8..)
        .unwrap_or("AT");
    let name = if suffix == "AT" { "ORIGINAL" } else { suffix };
    format!("LEVEL SET: {}", name)
}

fn scaling_mode_title(game: &Game) -> String {
    let mode = match game.video.borrow().scaling_mode() {
        1 => "ZOOM",
        2 => "INTEGER FACTOR",
        3 => "FULLSCREEN",
        4 => "4:3",
        _ => "NORMAL",
    };
    format!("SCALING MODE: {}", mode)
}

fn on_off(title: &str, value: bool) -> String {
    format!("{}: {}", title, if value { "ON" } else { "OFF" })
}
