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

use crate::game::button_borders::{ButtonBorderLineDescriptor, ButtonBorderLineType};
use crate::game::globals::*;
use crate::game::video::Video;
use sdl2::pixels::Color;
use std::cell::RefCell;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::rc::Rc;

pub struct Graphics {
    pub video: Rc<RefCell<Video>>,
    g_menu_bitmap_data: Box<[u8; K_FULL_SCREEN_BITMAP_LENGTH]>,
    g_back_bitmap_data: Box<[u8; K_FULL_SCREEN_BITMAP_LENGTH]>,
    g_controls_bitmap_data: Box<[u8; K_FULL_SCREEN_BITMAP_LENGTH]>,
    g_gfx_bitmap_data: Box<[u8; K_FULL_SCREEN_BITMAP_LENGTH]>,
    g_chars_6_bitmap_font: Box<[u8; K_BITMAP_FONT_LENGTH]>,
    g_chars_8_bitmap_font: Box<[u8; K_BITMAP_FONT_LENGTH]>,
    g_moving_decoded_bitmap_data: Box<[u8; K_MOVING_BITMAP_HEIGHT * K_MOVING_BITMAP_WIDTH]>,
    g_fixed_decoded_bitmap_data: Box<[u8; K_MOVING_BITMAP_HEIGHT * K_MOVING_BITMAP_WIDTH]>,
    g_panel_decoded_bitmap_data: Box<[u8; K_PANEL_BITMAP_HEIGHT * K_PANEL_BITMAP_WIDTH]>,
    g_panel_rendered_bitmap_data: Box<[u8; K_PANEL_BITMAP_HEIGHT * K_PANEL_BITMAP_WIDTH]>,
    g_title2_decoded_bitmap_data: Box<[u8; K_FULL_SCREEN_FRAMEBUFFER_LENGTH]>,
    g_scroll_destination_screen_bitmap_data: Box<[u8; K_FULL_SCREEN_FRAMEBUFFER_LENGTH]>,
    g_level_bitmap_data: Box<[u8; K_LEVEL_BITMAP_WIDTH * K_LEVEL_BITMAP_HEIGHT]>,
    g_palettes: Box<[ColorPalette; K_NUMBER_OF_PALETTES]>,
    g_current_palette: ColorPalette,
    pub g_should_show_fps: bool,
    pub g_should_limit_fps: bool,
    s_number_of_frames: u32,
    g_frame_rate_reference_time: u32,
    g_frame_rate: f32,
    s_last_frame_time: u32,
    sdl_context: Rc<RefCell<sdl2::Sdl>>,
    g_render_delta_time: u32,
    pub fast_mode: FastModeType,
    timer: sdl2::TimerSubsystem,
    pub g_scroll_offset_x: i32,
    pub g_scroll_offset_y: i32,
    pub g_additional_scroll_offset_x: i32,
    pub g_additional_scroll_offset_y: i32,
}

impl Graphics {
    pub fn init(video: Rc<RefCell<Video>>, sdl_context: Rc<RefCell<sdl2::Sdl>>) -> Graphics {
        let timer = sdl_context.borrow().timer().unwrap();
        let mut graphics = Graphics {
            timer,
            video,
            g_menu_bitmap_data: Box::new([0; K_FULL_SCREEN_BITMAP_LENGTH]),
            g_back_bitmap_data: Box::new([0; K_FULL_SCREEN_BITMAP_LENGTH]),
            g_controls_bitmap_data: Box::new([0; K_FULL_SCREEN_BITMAP_LENGTH]),
            g_gfx_bitmap_data: Box::new([0; K_FULL_SCREEN_BITMAP_LENGTH]),
            g_chars_6_bitmap_font: Box::new([0; K_BITMAP_FONT_LENGTH]),
            g_chars_8_bitmap_font: Box::new([0; K_BITMAP_FONT_LENGTH]),
            g_moving_decoded_bitmap_data: Box::new(
                [0; K_MOVING_BITMAP_HEIGHT * K_MOVING_BITMAP_WIDTH],
            ),
            g_fixed_decoded_bitmap_data: Box::new(
                [0; K_MOVING_BITMAP_HEIGHT * K_MOVING_BITMAP_WIDTH],
            ),
            g_panel_decoded_bitmap_data: Box::new(
                [0; K_PANEL_BITMAP_HEIGHT * K_PANEL_BITMAP_WIDTH],
            ),
            g_panel_rendered_bitmap_data: Box::new(
                [0; K_PANEL_BITMAP_HEIGHT * K_PANEL_BITMAP_WIDTH],
            ),
            g_scroll_destination_screen_bitmap_data: Box::new(
                [0; K_FULL_SCREEN_FRAMEBUFFER_LENGTH],
            ),
            g_level_bitmap_data: Box::new([0; K_LEVEL_BITMAP_WIDTH * K_LEVEL_BITMAP_HEIGHT]),
            g_title2_decoded_bitmap_data: Box::new([0; K_FULL_SCREEN_FRAMEBUFFER_LENGTH]),
            g_palettes: Box::new([G_BLACK_PALETTE; K_NUMBER_OF_PALETTES]),
            g_current_palette: G_BLACK_PALETTE,
            g_should_show_fps: false,
            g_should_limit_fps: true,
            s_number_of_frames: 0,
            g_frame_rate_reference_time: 0,
            g_frame_rate: 0.0,
            s_last_frame_time: 0,
            sdl_context,
            g_render_delta_time: 0,
            fast_mode: FastModeType::None,

            g_scroll_offset_x: 0,
            g_scroll_offset_y: 0,
            g_additional_scroll_offset_x: 0,
            g_additional_scroll_offset_y: 0,
        };
        graphics.load_murphy_sprites();
        graphics.read_palettes_dat();
        graphics.read_bitmap_fonts();
        graphics.read_panel_dat();
        graphics.read_menu_dat();
        graphics.read_controls_dat();
        graphics.read_back_dat();
        graphics.read_gfx_dat();
        graphics.read_title2_dat();
        graphics
    }

    /// Load MENU.DAT file
    fn read_menu_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_MENU_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_MENU_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_MENU_DAT_FILENAME));
        let mut data = Vec::new();
        match file.read_to_end(&mut data) {
            Ok(number_of_bytes_read) => {
                if number_of_bytes_read < K_FULL_SCREEN_BITMAP_LENGTH {
                    panic!("{} has not the right size", G_MENU_DAT_FILENAME);
                }
            }
            Err(err) => panic!("Error while opening {} : {}", G_MENU_DAT_FILENAME, err),
        }

        *self.g_menu_bitmap_data = data[0..K_FULL_SCREEN_BITMAP_LENGTH].try_into().unwrap();
    }

    /// Load MOVING.DAT and FIXED.DAT
    /// IMPORTANT IMPORTANT IMPORTANT IMPORTANT IMPORTANT
    /// MOVING.DAT bitmap size is 320x462
    /// FIXED.DAT bitmap size is 640x16
    fn load_murphy_sprites(&mut self) {
        {
            // File scope for MOVING.DAT
            let path = format!("{}/{}", RESSOURCES_PATH, G_MOVING_DAT_FILENAME);
            let menu_file_path = Path::new(&path);
            match menu_file_path.try_exists().unwrap_or_else(|_| {
                panic!("Can't check existence of file {}", G_MOVING_DAT_FILENAME)
            }) {
                true => (),
                false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
            }
            let mut file = File::open(menu_file_path)
                .unwrap_or_else(|_| panic!("Error while opening {}", G_MOVING_DAT_FILENAME));

            for y in 0..K_MOVING_BITMAP_HEIGHT {
                let mut file_data = [0_u8; K_MOVING_BITMAP_WIDTH / 2];
                file.read_exact(&mut file_data)
                    .unwrap_or_else(|_| panic!("Error while reading {}", G_MOVING_DAT_FILENAME));

                for x in 0..K_MOVING_BITMAP_WIDTH {
                    let dest_pixels_address = y * K_MOVING_BITMAP_WIDTH + x;
                    let source_pixel_address = x / 8;
                    let source_pixel_bit_position = 7 - (x % 8);

                    let b: u8 =
                        (file_data[source_pixel_address] >> source_pixel_bit_position) & 0x1;
                    let g: u8 =
                        (file_data[source_pixel_address + 40] >> source_pixel_bit_position) & 0x1;
                    let r: u8 =
                        (file_data[source_pixel_address + 80] >> source_pixel_bit_position) & 0x1;
                    let i: u8 =
                        (file_data[source_pixel_address + 120] >> source_pixel_bit_position) & 0x1;

                    let final_color = b | (g << 1) | (r << 2) | (i << 3);

                    self.g_moving_decoded_bitmap_data[dest_pixels_address] = final_color;
                }
            }
        }

        {
            // File scope for FIXED.DAT
            let path = format!("{}/FIXED.DAT", RESSOURCES_PATH);
            let menu_file_path = Path::new(&path);
            match menu_file_path.try_exists().unwrap_or_else(|_| {
                panic!("Can't check existence of file {}", G_FIXED_DAT_FILENAME)
            }) {
                true => (),
                false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
            }
            let mut file = File::open(menu_file_path)
                .unwrap_or_else(|_| panic!("Error while opening {}", G_FIXED_DAT_FILENAME));

            let mut bitmap_data = [0_u8; K_FIXED_BITMAP_WIDTH * K_FIXED_BITMAP_HEIGHT / 2];
            file.read_exact(&mut bitmap_data)
                .unwrap_or_else(|_| panic!("Error while reading {}", G_FIXED_DAT_FILENAME));
            for y in 0..K_FIXED_BITMAP_HEIGHT {
                for x in 0..K_FIXED_BITMAP_WIDTH {
                    let dest_pixels_address = y * K_FIXED_BITMAP_WIDTH + x;
                    let source_pixel_address = y * K_FIXED_BITMAP_WIDTH / 2 + x / 8;
                    let source_pixel_bit_position = 7 - (x % 8);

                    let b: u8 =
                        (bitmap_data[source_pixel_address] >> source_pixel_bit_position) & 0x1;
                    let g: u8 = (bitmap_data[source_pixel_address + K_FIXED_BITMAP_WIDTH / 8]
                        >> source_pixel_bit_position)
                        & 0x1;
                    let r: u8 = (bitmap_data[source_pixel_address + 2 * K_FIXED_BITMAP_WIDTH / 8]
                        >> source_pixel_bit_position)
                        & 0x1;
                    let i: u8 = (bitmap_data[source_pixel_address + 3 * K_FIXED_BITMAP_WIDTH / 8]
                        >> source_pixel_bit_position)
                        & 0x1;

                    let final_color = b | (g << 1) | (r << 2) | (i << 3);

                    self.g_fixed_decoded_bitmap_data[dest_pixels_address] = final_color;
                }
            }
        }
    }

    fn read_panel_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_PANEL_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_PANEL_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_PANEL_DAT_FILENAME));

        let mut bitmap_data = [0_u8; K_PANEL_BITMAP_WIDTH * K_PANEL_BITMAP_HEIGHT / 2];
        file.read_exact(&mut bitmap_data)
            .unwrap_or_else(|_| panic!("Error while reading {}", G_PANEL_DAT_FILENAME));
        for y in 0..K_PANEL_BITMAP_HEIGHT {
            for x in 0..K_PANEL_BITMAP_WIDTH {
                let dest_pixels_address = y * K_PANEL_BITMAP_WIDTH + x;
                let source_pixel_address = y * K_PANEL_BITMAP_WIDTH / 2 + x / 8;
                let source_pixel_bit_position = 7 - (x % 8);

                let b: u8 = (bitmap_data[source_pixel_address] >> source_pixel_bit_position) & 0x1;
                let g: u8 =
                    (bitmap_data[source_pixel_address + 40] >> source_pixel_bit_position) & 0x1;
                let r: u8 =
                    (bitmap_data[source_pixel_address + 80] >> source_pixel_bit_position) & 0x1;
                let i: u8 =
                    (bitmap_data[source_pixel_address + 120] >> source_pixel_bit_position) & 0x1;

                let final_color = b | (g << 1) | (r << 2) | (i << 3);

                self.g_panel_decoded_bitmap_data[dest_pixels_address] = final_color;
            }
        }
    }

    /// Load BACK.DAT file
    fn read_back_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_BACK_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_BACK_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_BACK_DAT_FILENAME));
        let mut data = Vec::new();
        match file.read_to_end(&mut data) {
            Ok(number_of_bytes_read) => {
                if number_of_bytes_read < K_FULL_SCREEN_BITMAP_LENGTH {
                    panic!("{} has not the right size", G_BACK_DAT_FILENAME);
                }
            }
            Err(err) => panic!("Error while opening {} : {}", G_BACK_DAT_FILENAME, err),
        }

        *self.g_back_bitmap_data = data[0..K_FULL_SCREEN_BITMAP_LENGTH].try_into().unwrap();
    }

    /// Load chars bitmap
    fn read_bitmap_fonts(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_CHARS6_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_CHARS6_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_CHARS6_DAT_FILENAME));
        let mut data = Vec::new();
        match file.read_to_end(&mut data) {
            Ok(number_of_bytes_read) => {
                if number_of_bytes_read < K_BITMAP_FONT_LENGTH {
                    panic!("{} has not the right size", G_CHARS6_DAT_FILENAME);
                }
            }
            Err(err) => panic!("Error while opening CHAR6.DAT : {}", err),
        }
        *self.g_chars_6_bitmap_font = data[0..K_BITMAP_FONT_LENGTH].try_into().unwrap();

        let path = format!("{}/{}", RESSOURCES_PATH, G_CHARS8_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_CHARS8_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_CHARS8_DAT_FILENAME));
        let mut data = Vec::new();
        match file.read_to_end(&mut data) {
            Ok(number_of_bytes_read) => {
                if number_of_bytes_read < K_BITMAP_FONT_LENGTH {
                    panic!("{} has not the right size", G_CHARS8_DAT_FILENAME);
                }
            }
            Err(err) => panic!("Error while opening CHARS8.DAT : {}", err),
        }
        *self.g_chars_8_bitmap_font = data[0..K_BITMAP_FONT_LENGTH].try_into().unwrap();
    }

    pub fn read_and_render_title_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_TITLE_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_TITLE_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_TITLE_DAT_FILENAME));

        const K_BYTES_PER_ROW: usize = K_SCREEN_WIDTH / 2;
        let mut file_data = [0_u8; K_BYTES_PER_ROW];

        for y in 0..K_SCREEN_HEIGHT {
            file.read_exact(&mut file_data)
                .unwrap_or_else(|_| panic!("Error while reading {}", G_TITLE_DAT_FILENAME));

            for x in 0..K_SCREEN_WIDTH {
                let dest_pixels_address = y * K_SCREEN_WIDTH + x;
                let source_pixel_address = x / 8;
                let source_pixel_bit_position = 7 - (x % 8);

                let b: u8 = (file_data[source_pixel_address] >> source_pixel_bit_position) & 0x1;
                let g: u8 =
                    (file_data[source_pixel_address + 40] >> source_pixel_bit_position) & 0x1;
                let r: u8 =
                    (file_data[source_pixel_address + 80] >> source_pixel_bit_position) & 0x1;
                let i: u8 =
                    (file_data[source_pixel_address + 120] >> source_pixel_bit_position) & 0x1;

                let final_color = b | (g << 1) | (r << 2) | (i << 3);

                self.video
                    .borrow_mut()
                    .set_pixel(dest_pixels_address, final_color);
            }
        }
    }

    pub fn read_and_render_title1_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_TITLE1_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_TITLE1_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_TITLE1_DAT_FILENAME));

        const K_BYTES_PER_ROW: usize = K_SCREEN_WIDTH / 2;
        let mut file_data = [0_u8; K_BYTES_PER_ROW];

        for y in 0..K_SCREEN_HEIGHT {
            file.read_exact(&mut file_data)
                .unwrap_or_else(|_| panic!("Error while reading {}", G_TITLE1_DAT_FILENAME));

            for x in 0..K_SCREEN_WIDTH {
                let dest_pixels_address = y * K_SCREEN_WIDTH + x;
                let source_pixel_address = x / 8;
                let source_pixel_bit_position = 7 - (x % 8);

                let b: u8 = (file_data[source_pixel_address] >> source_pixel_bit_position) & 0x1;
                let g: u8 =
                    (file_data[source_pixel_address + 40] >> source_pixel_bit_position) & 0x1;
                let r: u8 =
                    (file_data[source_pixel_address + 80] >> source_pixel_bit_position) & 0x1;
                let i: u8 =
                    (file_data[source_pixel_address + 120] >> source_pixel_bit_position) & 0x1;

                let final_color = b | (g << 1) | (r << 2) | (i << 3);

                self.video
                    .borrow_mut()
                    .set_pixel(dest_pixels_address, final_color);
            }
        }
    }

    /// Load TITLE2.DAT
    pub fn read_title2_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_TITLE2_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_TITLE2_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_TITLE2_DAT_FILENAME));

        const K_BYTES_PER_ROW: usize = K_SCREEN_WIDTH / 2;
        let mut file_data = [0_u8; K_BYTES_PER_ROW];

        for y in 0..K_SCREEN_HEIGHT {
            file.read_exact(&mut file_data)
                .unwrap_or_else(|_| panic!("Error while reading {}", G_TITLE2_DAT_FILENAME));

            for x in 0..K_SCREEN_WIDTH {
                let dest_pixels_address = y * K_SCREEN_WIDTH + x;
                let source_pixel_address = x / 8;
                let source_pixel_bit_position = 7 - (x % 8);

                let b: u8 = (file_data[source_pixel_address] >> source_pixel_bit_position) & 0x1;
                let g: u8 =
                    (file_data[source_pixel_address + 40] >> source_pixel_bit_position) & 0x1;
                let r: u8 =
                    (file_data[source_pixel_address + 80] >> source_pixel_bit_position) & 0x1;
                let i: u8 =
                    (file_data[source_pixel_address + 120] >> source_pixel_bit_position) & 0x1;

                let final_color = b | (g << 1) | (r << 2) | (i << 3);

                self.g_title2_decoded_bitmap_data[dest_pixels_address] = final_color;
            }
        }
    }

    /// Load GFX.DAT
    fn read_gfx_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_GFX_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_GFX_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_GFX_DAT_FILENAME));
        let mut data = Vec::new();
        match file.read_to_end(&mut data) {
            Ok(number_of_bytes_read) => {
                if number_of_bytes_read < K_FULL_SCREEN_BITMAP_LENGTH {
                    panic!("{} has not the right size", G_GFX_DAT_FILENAME);
                }
            }
            Err(err) => panic!("Error while opening {} : {}", G_GFX_DAT_FILENAME, err),
        }

        *self.g_gfx_bitmap_data = data[0..K_FULL_SCREEN_BITMAP_LENGTH].try_into().unwrap();
    }

    pub fn convert_palette_data_to_palette(palette_data: ColorPaletteData) -> ColorPalette {
        let k_exponent = 4;

        let mut palette: ColorPalette = [Color {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        }; K_NUMBER_OF_COLORS];
        for i in 0..K_NUMBER_OF_COLORS {
            palette[i].r = palette_data[i * 4] << k_exponent;
            palette[i].g = palette_data[i * 4 + 1] << k_exponent;
            palette[i].b = palette_data[i * 4 + 2] << k_exponent;
            palette[i].a = palette_data[i * 4 + 3] << k_exponent;
        }
        palette
    }

    /// Load PALETTES.DAT
    fn read_palettes_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_PALETTES_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_PALETTES_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }

        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_PALETTES_DAT_FILENAME));

        for i in 0..K_NUMBER_OF_PALETTES {
            let mut palette: ColorPaletteData = [0; K_PALETTE_DATA_SIZE];
            match file.read(&mut palette) {
                Ok(number_of_bytes_read) => {
                    if number_of_bytes_read < K_PALETTE_DATA_SIZE {
                        panic!("{} has not the right size", G_PALETTES_DAT_FILENAME);
                    }
                }
                Err(err) => panic!("Error while opening {} : {}", G_PALETTES_DAT_FILENAME, err),
            }

            self.g_palettes[i] = Graphics::convert_palette_data_to_palette(palette);
        }
    }

    pub fn fade_to_palette(&mut self, palette_type: PaletteType) {
        // Parameters:
        // si -> points to the first color of the palette to fade to

        let palette = self.get_palette(palette_type);

        if self.fast_mode == FastModeType::Ultra {
            // Nothing is shown: no fade animation, which runs on real time
            self.set_palette_data(palette);
            return;
        }

        let mut intermediate_palette: ColorPalette = G_BLACK_PALETTE;

        // The original animation had 64 steps, and the game was written to run in 70Hz displays
        const K_FADE_DURATION: u32 = 64 * 1000 / 70; // ~914 ms
        let mut fade_time: u32 = 0;

        self.start_tracking_tender_delta_time();

        // for (uint8_t step = 0; step < totalSteps; ++step)
        while fade_time < K_FADE_DURATION {
            fade_time += self.update_render_delta_time();
            fade_time = std::cmp::min(fade_time, K_FADE_DURATION);

            let animation_factor = fade_time as f64 / K_FADE_DURATION as f64;
            let complementary_animation_factor = 1.0 - animation_factor;

            for i in 0..K_NUMBER_OF_COLORS {
                let r = (palette[i].r as f64 * animation_factor)
                    + (self.g_current_palette[i].r as f64 * complementary_animation_factor);
                let g = (palette[i].g as f64 * animation_factor)
                    + (self.g_current_palette[i].g as f64 * complementary_animation_factor);
                let b = (palette[i].b as f64 * animation_factor)
                    + (self.g_current_palette[i].b as f64 * complementary_animation_factor);

                intermediate_palette[i] = Color {
                    r: r as u8,
                    g: g as u8,
                    b: b as u8,
                    a: 255,
                };
            }

            self.video
                .borrow_mut()
                .set_color_palette(intermediate_palette);

            self.video_loop();
        }

        self.set_palette_data(palette);
    }

    /// Load CONTROLS.DAT
    fn read_controls_dat(&mut self) {
        let path = format!("{}/{}", RESSOURCES_PATH, G_CONTROLS_DAT_FILENAME);
        let menu_file_path = Path::new(&path);
        match menu_file_path
            .try_exists()
            .unwrap_or_else(|_| panic!("Can't check existence of file {}", G_CONTROLS_DAT_FILENAME))
        {
            true => (),
            false => panic!("{:?} doesn't exists", menu_file_path.canonicalize()),
        }
        let mut file = File::open(menu_file_path)
            .unwrap_or_else(|_| panic!("Error while opening {}", G_CONTROLS_DAT_FILENAME));
        let mut data = Vec::new();
        match file.read_to_end(&mut data) {
            Ok(number_of_bytes_read) => {
                if number_of_bytes_read < K_FULL_SCREEN_BITMAP_LENGTH {
                    panic!("{} has not the right size", G_CONTROLS_DAT_FILENAME);
                }
            }
            Err(err) => panic!("Error while opening {} : {}", G_CONTROLS_DAT_FILENAME, err),
        }

        *self.g_controls_bitmap_data = data[0..K_FULL_SCREEN_BITMAP_LENGTH].try_into().unwrap();
    }

    pub fn video_loop(&mut self) {
        if self.g_should_show_fps {
            // No more than 999.9 FPS, not necessary
            let frame_rate = format!("{:4.1}", self.g_frame_rate.min(999.9));
            self.draw_text_with_chars6_font_with_opaque_background(0, 0, 6, frame_rate);
        }

        //handleSystemEvents(); // Make sure the app stays responsive

        self.video.borrow_mut().render();

        if self.g_should_limit_fps {
            self.limit_fps();
        }

        self.s_number_of_frames += 1;

        if self.g_frame_rate_reference_time == 0 {
            self.g_frame_rate_reference_time = self.get_time();
        } else {
            let difference = (self.get_time() - self.g_frame_rate_reference_time) as f32;

            if difference > 1000.0 {
                self.g_frame_rate = self.s_number_of_frames as f32 * 1000_f32 / difference;
                self.s_number_of_frames = 0;
                self.g_frame_rate_reference_time = self.get_time();
            }
        }
    }

    /// Port of limitFPS(): caps rendering at 70 FPS (the VGA refresh rate of the
    /// original game). With the default game speed (10, time factor 1/70),
    /// handleGameIterationFinished() barely waits, so this cap is what gives the
    /// game its pace. `s_last_frame_time` is a `static` local in the C code: it
    /// must keep its value between calls.
    fn limit_fps(&mut self) {
        const K_MAXIMUM_FPS: f32 = 70.0;
        const K_FRAME_DURATION: f32 = 1000.0 / K_MAXIMUM_FPS;

        if self.fast_mode != FastModeType::None {
            return;
        }

        if self.s_last_frame_time != 0 {
            let duration = self.get_time().wrapping_sub(self.s_last_frame_time) as f32;
            if duration < K_FRAME_DURATION {
                // Like waitTime(uint32_t) in C, the wait is truncated to whole milliseconds.
                let sleep_duration =
                    std::time::Duration::from_millis((K_FRAME_DURATION - duration) as u64);
                std::thread::sleep(sleep_duration);
            }
        }

        self.s_last_frame_time = self.get_time();
    }

    /// Milliseconds since SDL started. The timer subsystem is kept open:
    /// opening it at each call started and stopped a thread every time.
    fn get_time(&self) -> u32 {
        self.timer.ticks()
    }

    /// Milliseconds since SDL started.
    pub fn ticks(&self) -> u32 {
        self.get_time()
    }

    pub fn start_tracking_tender_delta_time(&mut self) {
        self.g_render_delta_time = self.get_time();
    }

    pub fn update_render_delta_time(&mut self) -> u32 {
        let duration = self.get_time() - self.g_render_delta_time;
        self.g_render_delta_time = self.get_time();
        duration
    }

    pub fn draw_text_with_chars6_font_with_opaque_background(
        &mut self,
        dest_x: usize,
        dest_y: usize,
        color: u8,
        text: String,
    ) {
        if text.is_empty() {
            return;
        }
        for idx in 0..text.len() {
            //for character in text.bytes().into_iter() {
            let character = text.as_bytes()[idx];
            if character == 0x0a {
                // equivalent to '\n'
                return;
            }
            // ' ' = 0x20 = 32, and is first ascii that can be represented.
            // This line converts the ascii from the string to the index in the font
            let bitmap_character_index = character - 0x20;

            for y in 0..K_BITMAP_FONT_CHARACTER_HEIGHT {
                for x in 0..K_BITMAP_FONT_CHARACTER_6_WIDTH {
                    let bitmap_character_row = self.g_chars_6_bitmap_font[bitmap_character_index
                        as usize
                        + y * K_NUMBER_OF_CHARACTERS_IN_BITMAP_FONT];
                    let pixel_value = (bitmap_character_row >> (7 - x)) & 0x1;

                    // 6 is the wide (in pixels) of this font
                    let dest_address = (dest_y + y) * K_SCREEN_WIDTH
                        + (idx * K_BITMAP_FONT_CHARACTER_6_WIDTH + dest_x + x);
                    self.video
                        .borrow_mut()
                        .set_pixel(dest_address, color * pixel_value);
                }
            }
        }
    }

    pub fn draw_text_with_chars6_font_with_transparent_background(
        &mut self,
        dest_x: usize,
        dest_y: usize,
        color: u8,
        text: String,
    ) {
        if text.is_empty() {
            return;
        }
        for idx in 0..text.len() {
            //for character in text.bytes().into_iter() {
            let character = text.as_bytes()[idx];
            if character == 0x0a {
                // equivalent to '\n'
                return;
            }
            // ' ' = 0x20 = 32, and is first ascii that can be represented.
            // This line converts the ascii from the string to the index in the font
            let bitmap_character_index = character - 0x20;

            for y in 0..K_BITMAP_FONT_CHARACTER_HEIGHT {
                for x in 0..K_BITMAP_FONT_CHARACTER_6_WIDTH {
                    let bitmap_character_row = self.g_chars_6_bitmap_font[bitmap_character_index
                        as usize
                        + y * K_NUMBER_OF_CHARACTERS_IN_BITMAP_FONT];
                    let pixel_value = (bitmap_character_row >> (7 - x)) & 0x1;

                    if pixel_value == 1 {
                        // 6 is the wide (in pixels) of this font
                        let dest_address = (dest_y + y) * K_SCREEN_WIDTH
                            + (idx * K_BITMAP_FONT_CHARACTER_6_WIDTH + dest_x + x);
                        self.video
                            .borrow_mut()
                            .set_pixel(dest_address, color * pixel_value);
                    }
                }
            }
        }
    }

    pub fn draw_text_with_chars8_font_to_buffer(
        &mut self,
        buffer: DrawTextBuffer,
        dest_x: usize,
        dest_y: usize,
        color: u8,
        text: String,
    ) {
        if text.is_empty() {
            return;
        }

        for idx in 0..text.len() {
            let character = text.as_bytes()[idx];

            if character == 0x0a {
                // equivalent to '\n'
                return;
            }

            // ' ' = 0x20 = 32, and is first ascii that can be represented.
            // This line converts the ascii from the string to the index in the font
            //
            let bitmap_character_index = character - 0x20;

            for y in 0..K_BITMAP_FONT_CHARACTER_HEIGHT {
                for x in 0..K_BITMAP_FONT_CHARACTER_8_WIDTH {
                    let bitmap_character_row = self.g_chars_8_bitmap_font[bitmap_character_index
                        as usize
                        + y * K_NUMBER_OF_CHARACTERS_IN_BITMAP_FONT];
                    let pixel_value = (bitmap_character_row >> (7 - x)) & 0x1;

                    // 6 is the wide (in pixels) of this font
                    let dest_address = (dest_y + y) * K_SCREEN_WIDTH
                        + (idx * K_BITMAP_FONT_CHARACTER_8_WIDTH + dest_x + x);
                    // Both buffers are as wide as the screen, as in open-supaplex
                    match buffer {
                        DrawTextBuffer::ScreenPixel => self.set_pixel(
                            DestinationSurface::Screen,
                            dest_address,
                            color * pixel_value,
                        ),
                        DrawTextBuffer::PanelRenderedBitmapData => self.set_pixel(
                            DestinationSurface::RenderedBitmap,
                            dest_address,
                            color * pixel_value,
                        ), //buffer[dest_address] = color * pixel_value;
                    }
                }
            }
        }
    }

    pub fn draw_text_with_chars8_font(
        &mut self,
        dest_x: usize,
        dest_y: usize,
        color: u8,
        text: String,
    ) {
        self.draw_text_with_chars8_font_to_buffer(
            DrawTextBuffer::ScreenPixel,
            dest_x,
            dest_y,
            color,
            text,
        );
    }

    pub fn draw_text_with_chars8_font_to_game_panel(
        &mut self,
        dest_x: usize,
        dest_y: usize,
        color: u8,
        text: String,
    ) {
        self.draw_text_with_chars8_font_to_buffer(
            DrawTextBuffer::PanelRenderedBitmapData,
            dest_x,
            dest_y,
            color,
            text,
        );
    }

    pub fn open_credits_block(&mut self) {
        const K_EDGE_WIDTH: u32 = 13;
        const K_EDGE_HEIGHT: u32 = 148;
        const K_EDGE_STEP: u32 = 4;
        const K_EDGE_TOP_Y: u32 = 26;
        const K_NUMBER_OF_FRAMES: u32 = 60;

        const K_ANIMATION_DURATION: u32 = K_NUMBER_OF_FRAMES * 1000 / 70; // ~429 ms

        let mut animation_time: u32 = 0;

        const K_INITIAL_LEFT_EDGE_X: u32 = 147;
        const K_INITIAL_RIGHT_EDGE_X: u32 = K_INITIAL_LEFT_EDGE_X + K_EDGE_WIDTH + 1;

        const K_EDGE_ANIMATION_DISTANCE: u32 = (K_EDGE_STEP * K_NUMBER_OF_FRAMES) / 2 + 1;

        let mut left_edge_x = K_INITIAL_LEFT_EDGE_X;
        let mut right_edge_x = K_INITIAL_RIGHT_EDGE_X;

        self.start_tracking_tender_delta_time();

        while animation_time < K_ANIMATION_DURATION {
            animation_time += self.update_render_delta_time();
            animation_time = std::cmp::min(animation_time, K_ANIMATION_DURATION);

            let animation_factor = animation_time as f64 / K_ANIMATION_DURATION as f64;

            let previous_left_edge_x = left_edge_x;
            let previous_right_edge_x = right_edge_x;

            let distance = (K_EDGE_ANIMATION_DISTANCE as f64 * animation_factor) as u32;

            left_edge_x = K_INITIAL_LEFT_EDGE_X - distance;
            right_edge_x = K_INITIAL_RIGHT_EDGE_X + distance;

            let left_edge_step = previous_left_edge_x - left_edge_x;
            let right_edge_step = right_edge_x - previous_right_edge_x;

            // This loop moves both edges of the panel, and fills the inside of the panel with the contents of TITLE2.DAT
            for y in K_EDGE_TOP_Y..(K_EDGE_TOP_Y + K_EDGE_HEIGHT) {
                // Left edge
                for x in left_edge_x..(previous_left_edge_x + K_EDGE_WIDTH - left_edge_step) {
                    let addr = y as usize * K_SCREEN_WIDTH + x as usize;
                    let color = self
                        .video
                        .borrow_mut()
                        .get_pixel(addr + left_edge_step as usize);
                    self.video.borrow_mut().set_pixel(addr, color); // Move panel edge
                }

                // Content of visible panel unveiled by left edge
                for x in (left_edge_x + K_EDGE_WIDTH)..(previous_left_edge_x + K_EDGE_WIDTH + 1) {
                    let addr = y as usize * K_SCREEN_WIDTH + x as usize;
                    self.video
                        .borrow_mut()
                        .set_pixel(addr, self.g_title2_decoded_bitmap_data[addr]);
                }

                // Right edge
                let mut x = previous_right_edge_x;
                while x > right_edge_x + K_EDGE_WIDTH
                //for x in (rightEdgeX + kEdgeWidth)..previousRightEdgeX // --
                {
                    x -= 1;
                    let addr = y as usize * K_SCREEN_WIDTH + x as usize;
                    let color = self
                        .video
                        .borrow_mut()
                        .get_pixel(addr - right_edge_step as usize);
                    self.video.borrow_mut().set_pixel(addr, color); // Move panel edge
                }

                // Content of visible panel unveiled by right edge
                for x in previous_right_edge_x..right_edge_x {
                    let addr = y as usize * K_SCREEN_WIDTH + x as usize;
                    self.video
                        .borrow_mut()
                        .set_pixel(addr, self.g_title2_decoded_bitmap_data[addr]);
                }
            }

            self.video_loop();
        }

        let copy_offset = K_EDGE_TOP_Y as usize * K_SCREEN_WIDTH;
        //memcpy(gScreenPixels + copyOffset, gTitle2DecodedBitmapData + copyOffset, sizeof(gTitle2DecodedBitmapData) - copyOffset);
        for _i in 0..(K_FULL_SCREEN_FRAMEBUFFER_LENGTH - copy_offset) {
            let color = self.video.borrow_mut().get_pixel(copy_offset);
            self.video.borrow_mut().set_pixel(copy_offset, color); // Move panel edge
        }

        let _title2_palette = Graphics::convert_palette_data_to_palette(G_TITLE2_PALETTE_DATA);
        self.fade_to_palette(PaletteType::Title2);
    }

    pub fn draw_menu_background(&mut self) {
        for y in 0..K_SCREEN_HEIGHT {
            for x in 0..K_SCREEN_WIDTH {
                let dest_pixel_address = y * K_SCREEN_WIDTH + x;

                let source_pixel_address = y * K_SCREEN_WIDTH / 2 + x / 8;
                let source_pixel_bit_position = 7 - (x % 8);

                let b = (self.g_menu_bitmap_data[source_pixel_address]
                    >> source_pixel_bit_position)
                    & 0x1;
                let g = (self.g_menu_bitmap_data[source_pixel_address + 40]
                    >> source_pixel_bit_position)
                    & 0x1;
                let r = (self.g_menu_bitmap_data[source_pixel_address + 80]
                    >> source_pixel_bit_position)
                    & 0x1;
                let i = (self.g_menu_bitmap_data[source_pixel_address + 120]
                    >> source_pixel_bit_position)
                    & 0x1;

                let final_color = b | (g << 1) | (r << 2) | (i << 3);

                self.video
                    .borrow_mut()
                    .set_pixel(dest_pixel_address, final_color);
            }
        }
    }

    fn get_palette(&mut self, palette: PaletteType) -> ColorPalette {
        match palette {
            PaletteType::Black => G_BLACK_PALETTE,
            PaletteType::Title => Graphics::convert_palette_data_to_palette(G_TITLE_PALETTE_DATA),
            PaletteType::Title1 => Graphics::convert_palette_data_to_palette(G_TITLE1_PALETTE_DATA),
            PaletteType::Title2 => Graphics::convert_palette_data_to_palette(G_TITLE2_PALETTE_DATA),
            PaletteType::InformationScreenPalette => self.g_palettes[0],
            PaletteType::GamePalette => self.g_palettes[1],
            PaletteType::ControlsPalette => self.g_palettes[2],
            PaletteType::GameDimmedPalette => self.g_palettes[3],
        }
    }

    /// Port of replaceCurrentPaletteColor(): changes one color of the
    /// current palette (the flashing background of the debug mode)
    pub fn replace_current_palette_color(&mut self, index: usize, r: u8, g: u8, b: u8) {
        let mut palette = self.g_current_palette;
        palette[index] = Color { r, g, b, a: 255 };
        self.set_palette_data(palette);
    }

    pub fn set_palette(&mut self, palette: PaletteType) {
        let palette = self.get_palette(palette);
        self.set_palette_data(palette);
    }

    fn set_palette_data(&mut self, palette: ColorPalette) {
        self.video.borrow_mut().set_color_palette(palette);
        self.g_current_palette = palette;
    }

    pub fn draw_back_background(&mut self) {
        self.draw_full_screen_bitmap(BitmapType::Background, DestinationSurface::Screen);
    }

    pub fn draw_gfx_tutor_background(&mut self, dest: DestinationSurface) {
        self.draw_full_screen_bitmap(BitmapType::Gfx, dest);
    }

    pub fn draw_options_background(&mut self, dest: DestinationSurface) // vgaloadcontrolsseg
    {
        self.draw_full_screen_bitmap(BitmapType::Control, dest);
    }

    pub fn get_pixel_from_bitmap(&mut self, bitmap: BitmapType, address: usize) -> u8 {
        match bitmap {
            BitmapType::Background => self.g_back_bitmap_data[address],
            BitmapType::Control => self.g_controls_bitmap_data[address],
            BitmapType::Gfx => self.g_gfx_bitmap_data[address],
            BitmapType::Menu => self.g_menu_bitmap_data[address],
            BitmapType::MovingDecoded => self.g_moving_decoded_bitmap_data[address],
            BitmapType::FixedDecoded => self.g_fixed_decoded_bitmap_data[address],
        }
    }

    fn draw_full_screen_bitmap(&mut self, bitmap: BitmapType, dest: DestinationSurface) {
        for y in 0..K_SCREEN_HEIGHT {
            for x in 0..K_SCREEN_WIDTH {
                let dest_pixel_address = y * K_SCREEN_WIDTH + x;

                let source_pixel_address = y * K_SCREEN_WIDTH / 2 + x / 8;
                let source_pixel_bit_position = 7 - (x % 8);

                let b = (self.get_pixel_from_bitmap(bitmap, source_pixel_address)
                    >> source_pixel_bit_position)
                    & 0x1;
                let g = (self.get_pixel_from_bitmap(bitmap, source_pixel_address + 40)
                    >> source_pixel_bit_position)
                    & 0x1;
                let r = (self.get_pixel_from_bitmap(bitmap, source_pixel_address + 80)
                    >> source_pixel_bit_position)
                    & 0x1;
                let i = (self.get_pixel_from_bitmap(bitmap, source_pixel_address + 120)
                    >> source_pixel_bit_position)
                    & 0x1;

                let final_color = b | (g << 1) | (r << 2) | (i << 3);

                self.set_pixel(dest, dest_pixel_address, final_color);
            }
        }
    }

    pub fn set_pixel(&mut self, dest: DestinationSurface, pixel_address: usize, color: u8) {
        match dest {
            DestinationSurface::Screen => self.video.borrow_mut().set_pixel(pixel_address, color),
            DestinationSurface::Scroll => {
                self.g_scroll_destination_screen_bitmap_data[pixel_address] = color
            }
            DestinationSurface::Level => self.g_level_bitmap_data[pixel_address] = color,

            DestinationSurface::RenderedBitmap => {
                self.g_panel_rendered_bitmap_data[pixel_address] = color
            }
        }
    }

    pub fn get_pixel(&mut self, dest: DestinationSurface, pixel_address: usize) -> u8 {
        match dest {
            DestinationSurface::Screen => self.video.borrow_mut().get_pixel(pixel_address),
            DestinationSurface::Scroll => {
                self.g_scroll_destination_screen_bitmap_data[pixel_address]
            }
            DestinationSurface::Level => self.g_level_bitmap_data[pixel_address],
            DestinationSurface::RenderedBitmap => self.g_panel_rendered_bitmap_data[pixel_address],
        }
    }

    pub fn draw_main_menu_button_border(
        &mut self,
        border: &[ButtonBorderLineDescriptor],
        color: u8,
    ) {
        for i in 0..border.len() {
            let line = &border[i];

            for j in 0..line.length {
                let mut dest_address = 0;
                if line.button_type == ButtonBorderLineType::Horizontal {
                    dest_address = line.y * K_SCREEN_WIDTH as u16 + line.x + j;
                } else if line.button_type == ButtonBorderLineType::Vertical {
                    dest_address = (line.y - j) * K_SCREEN_WIDTH as u16 + line.x;
                } else if line.button_type == ButtonBorderLineType::LeftToTopRightDiagonal {
                    dest_address = (line.y - j) * K_SCREEN_WIDTH as u16 + line.x + j;
                } else if line.button_type == ButtonBorderLineType::TopLeftToBottomRightDiagonal {
                    dest_address = (line.y + j) * K_SCREEN_WIDTH as u16 + line.x + j;
                }
                self.video
                    .borrow_mut()
                    .set_pixel(dest_address as usize, color);
            }
        }

        //saveLastMouseAreaBitmap();
        //drawMouseCursor();
    }

    /// Scrolls the screen of a terminal by one line (scrollTerminalScreen).
    pub fn scroll_terminal_screen(&mut self, position: usize) {
        if self.fast_mode == FastModeType::Ultra {
            return;
        }

        let tile_x = position % K_LEVEL_WIDTH - 1;
        let tile_y = position / K_LEVEL_WIDTH - 1;
        let x = K_LEVEL_EDGE_SIZE + tile_x * K_TILE_SIZE;
        let y = K_LEVEL_EDGE_SIZE + tile_y * K_TILE_SIZE;

        let mut source = y * K_LEVEL_BITMAP_WIDTH + x;
        let mut dest = source;

        // The second line goes to the bottom, the 9 lines below it move up
        dest += K_LEVEL_BITMAP_WIDTH * 10;
        source += K_LEVEL_BITMAP_WIDTH * 2;
        self.g_level_bitmap_data
            .copy_within(source..source + K_TILE_SIZE, dest);

        dest -= K_LEVEL_BITMAP_WIDTH * 8;
        source += K_LEVEL_BITMAP_WIDTH;

        for _ in 0..9 {
            self.g_level_bitmap_data
                .copy_within(source..source + K_TILE_SIZE, dest);
            dest += K_LEVEL_BITMAP_WIDTH;
            source += K_LEVEL_BITMAP_WIDTH;
        }
    }

    /// Erases the red disk counter area of the game panel (clearAdditionalInfoInGamePanel).
    pub fn clear_additional_info_in_game_panel(&mut self) {
        const SPRITE_HEIGHT: usize = 7;
        const SRC_X: usize = 272;
        const SRC_Y: usize = 388;
        const DST_X: usize = 304;
        const DST_Y: usize = 14;

        for y in 0..SPRITE_HEIGHT {
            let src_address = (SRC_Y + y) * K_MOVING_BITMAP_WIDTH + SRC_X;
            let dst_address = (DST_Y + y) * K_SCREEN_WIDTH + DST_X;
            for x in 0..K_TILE_SIZE {
                let color = self.get_pixel_from_bitmap(BitmapType::MovingDecoded, src_address + x);
                self.set_pixel(DestinationSurface::RenderedBitmap, dst_address + x, color);
            }
        }
    }

    pub fn clear_game_panel(&mut self) {
        self.g_panel_rendered_bitmap_data = self.g_panel_decoded_bitmap_data.clone();
    }

    fn draw_level_viewport(&mut self, x: i32, y: i32, width: usize, height: usize) {
        if self.fast_mode == FastModeType::Ultra {
            return;
        }

        let scroll_x = std::cmp::max(0, std::cmp::min(x, (K_LEVEL_BITMAP_WIDTH - width) as i32));
        let scroll_y = std::cmp::max(0, std::cmp::min(y, (K_LEVEL_BITMAP_HEIGHT - height) as i32));

        for y in 0..height {
            let dst_address = y * K_SCREEN_WIDTH;
            let src_address =
                ((scroll_y + y as i32) * K_LEVEL_BITMAP_WIDTH as i32 + scroll_x as i32) as usize;
            for i in 0..width {
                let color = self.get_pixel(DestinationSurface::Level, src_address + i);
                self.set_pixel(DestinationSurface::Screen, dst_address + i, color);
            }
        }
    }

    pub fn draw_current_level_viewport(&mut self, panel_height: usize) {
        if self.fast_mode == FastModeType::Ultra {
            return;
        }

        let viewport_height = K_SCREEN_HEIGHT - panel_height;

        self.draw_level_viewport(
            self.g_scroll_offset_x,
            self.g_scroll_offset_y,
            K_SCREEN_WIDTH,
            viewport_height,
        );

        for y in 0..panel_height {
            let src_address = y * K_PANEL_BITMAP_WIDTH;
            let dst_address = (viewport_height + y) * K_SCREEN_WIDTH;

            for i in 0..K_PANEL_BITMAP_WIDTH {
                let color = self.get_pixel(DestinationSurface::RenderedBitmap, src_address + i);
                self.set_pixel(DestinationSurface::Screen, dst_address + i, color);
            }
        }
    }

    pub fn draw_moving_sprite_frame_in_level(
        &mut self,
        src_x: usize,
        src_y: usize,
        width: usize,
        height: usize,
        dst_x: i32,
        dst_y: i32,
    ) {
        if self.fast_mode == FastModeType::Ultra {
            return;
        }

        assert!((width % K_TILE_SIZE) == 0);

        for y in 0..height {
            let final_y = dst_y + y as i32 - K_LEVEL_EDGE_SIZE as i32;

            if final_y < 0 || final_y >= K_LEVEL_BITMAP_HEIGHT.try_into().unwrap() {
                continue;
            }

            let final_x = dst_x - K_LEVEL_EDGE_SIZE as i32;
            let final_width =
                std::cmp::min(width as i32, K_LEVEL_BITMAP_WIDTH as i32 - final_x).max(0) as usize;
            let src_address = (src_y + y) * K_MOVING_BITMAP_WIDTH + src_x;
            let dst_address = final_y * K_LEVEL_BITMAP_WIDTH as i32 + final_x;

            for i in 0..final_width {
                let dst = dst_address + i as i32;
                if dst < 0 {
                    continue;
                }
                let color = self.get_pixel_from_bitmap(BitmapType::MovingDecoded, src_address + i);
                self.set_pixel(DestinationSurface::Level, dst as usize, color);
            }
        }
    }

    pub fn draw_moving_frame(&mut self, src_x: usize, src_y: usize, dest_position: usize) {
        if self.fast_mode == FastModeType::Ultra {
            return;
        }

        // Draws a frame from MOVING.DAT on the screen
        // Parameters:
        // - di: coordinates on the screen
        // - si: coordinates on the MOVING.DAT bitmap to draw from?

        let dest_x = ((dest_position % K_LEVEL_WIDTH) * K_TILE_SIZE) as i32;
        let dest_y = ((dest_position / K_LEVEL_WIDTH) * K_TILE_SIZE) as i32;

        self.draw_moving_sprite_frame_in_level(
            src_x,
            src_y,
            K_TILE_SIZE,
            K_TILE_SIZE,
            dest_x,
            dest_y,
        );
    }
}

#[derive(Clone, Copy)]
pub enum DestinationSurface {
    Screen,
    Scroll,
    Level,
    RenderedBitmap,
}

#[derive(Clone, Copy)]
pub enum BitmapType {
    Background,
    Menu,
    Control,
    Gfx,
    MovingDecoded,
    FixedDecoded,
}

/*
#[derive(Copy, Clone, Default)]
#[repr(C)]
pub struct Color {
    r: u8,
    g: u8,
    b: u8,
    a: u8,
}
impl Color {
    pub const fn new() -> Color {
        Color {
            r: 0,
            g: 0,
            b: 0,
            a: 0,
        }
    }
}*/

pub const K_SCREEN_WIDTH: usize = 320;
pub const K_SCREEN_HEIGHT: usize = 200;
pub const K_FULL_SCREEN_FRAMEBUFFER_LENGTH: usize = K_SCREEN_WIDTH * K_SCREEN_HEIGHT;
const K_FULL_SCREEN_BITMAP_LENGTH: usize = K_SCREEN_WIDTH * K_SCREEN_HEIGHT / 2; // They use 4 bits to encode pixels

const K_NUMBER_OF_CHARACTERS_IN_BITMAP_FONT: usize = 64;
const K_BITMAP_FONT_LENGTH: usize = K_NUMBER_OF_CHARACTERS_IN_BITMAP_FONT * 8;
pub const K_NUMBER_OF_COLORS: usize = 16;

const K_NUMBER_OF_PALETTES: usize = 4;
const K_PALETTE_DATA_SIZE: usize = 64;

pub const K_MOVING_BITMAP_WIDTH: usize = 320;
const K_MOVING_BITMAP_HEIGHT: usize = 462;
pub const K_FIXED_BITMAP_WIDTH: usize = 640;
const K_FIXED_BITMAP_HEIGHT: usize = 16;
const K_PANEL_BITMAP_WIDTH: usize = 320;
pub const K_PANEL_BITMAP_HEIGHT: usize = 24;

const K_BITMAP_FONT_CHARACTER_HEIGHT: usize = 7;
const K_BITMAP_FONT_CHARACTER_6_WIDTH: usize = 6;
const K_BITMAP_FONT_CHARACTER_8_WIDTH: usize = 8;

pub type ColorPalette = [Color; K_NUMBER_OF_COLORS];
type ColorPaletteData = [u8; K_PALETTE_DATA_SIZE];

pub const K_LEVEL_EDGE_SIZE: usize = 8;
pub const K_TILE_SIZE: usize = 16;
pub const K_LEVEL_BITMAP_WIDTH: usize =
    K_TILE_SIZE * (K_LEVEL_WIDTH - 2) + K_LEVEL_EDGE_SIZE + K_LEVEL_EDGE_SIZE;
pub const K_LEVEL_BITMAP_HEIGHT: usize =
    K_TILE_SIZE * (K_LEVEL_HEIGHT - 2) + K_LEVEL_EDGE_SIZE + K_LEVEL_EDGE_SIZE;

pub const G_BLACK_PALETTE: ColorPalette = [Color {
    r: 0,
    g: 0,
    b: 0,
    a: 0,
}; K_NUMBER_OF_COLORS];

pub const G_TITLE_PALETTE_DATA: ColorPaletteData = [
    0x02, 0x03, 0x05, 0x00, 0x0D, 0x0A, 0x04, 0x0C, 0x02, 0x06, 0x06, 0x02, 0x03, 0x09, 0x09, 0x03,
    0x0B, 0x08, 0x03, 0x06, 0x02, 0x07, 0x07, 0x0A, 0x08, 0x06, 0x0D, 0x09, 0x06, 0x04, 0x0B, 0x01,
    0x09, 0x01, 0x00, 0x04, 0x0B, 0x01, 0x00, 0x04, 0x0D, 0x01, 0x00, 0x0C, 0x0F, 0x01, 0x00, 0x0C,
    0x0F, 0x06, 0x04, 0x0C, 0x02, 0x05, 0x06, 0x08, 0x0F, 0x0C, 0x06, 0x0E, 0x0C, 0x0C, 0x0D, 0x0E,
];

pub const G_TITLE1_PALETTE_DATA: ColorPaletteData = [
    0x00, 0x00, 0x00, 0x00, 0x0F, 0x0F, 0x0F, 0x0F, 0x08, 0x08, 0x08, 0x08, 0x0A, 0x0A, 0x0A, 0x07,
    0x0A, 0x0A, 0x0A, 0x07, 0x0B, 0x0B, 0x0B, 0x07, 0x0E, 0x01, 0x01, 0x04, 0x09, 0x09, 0x09, 0x07,
    0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x08, 0x09, 0x00, 0x00, 0x04, 0x0B, 0x00, 0x00, 0x0C,
    0x08, 0x08, 0x08, 0x08, 0x05, 0x05, 0x05, 0x08, 0x06, 0x06, 0x06, 0x08, 0x08, 0x08, 0x08, 0x08,
];

pub const G_TITLE2_PALETTE_DATA: ColorPaletteData = [
    0x00, 0x00, 0x00, 0x00, 0x0F, 0x0F, 0x0F, 0x0F, 0x06, 0x06, 0x06, 0x08, 0x0A, 0x0A, 0x0A, 0x07,
    0x0A, 0x0A, 0x0A, 0x07, 0x0B, 0x0B, 0x0B, 0x07, 0x0E, 0x01, 0x01, 0x04, 0x09, 0x09, 0x09, 0x07,
    0x01, 0x03, 0x07, 0x00, 0x08, 0x08, 0x08, 0x08, 0x09, 0x00, 0x00, 0x04, 0x0B, 0x00, 0x00, 0x0C,
    0x00, 0x02, 0x0A, 0x01, 0x05, 0x05, 0x05, 0x08, 0x06, 0x06, 0x06, 0x08, 0x08, 0x08, 0x08, 0x07,
];

pub enum DrawTextBuffer {
    ScreenPixel,
    PanelRenderedBitmapData,
}

pub enum PaletteType {
    Black,
    Title,
    Title1,
    Title2,
    GamePalette,
    ControlsPalette,
    GameDimmedPalette,
    InformationScreenPalette,
}
