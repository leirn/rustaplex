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
use super::graphics::{G_BLACK_PALETTE, K_SCREEN_HEIGHT, K_SCREEN_WIDTH};
use crate::game::K_FULL_SCREEN_FRAMEBUFFER_LENGTH;
use crate::game::globals;
use crate::game::graphics::ColorPalette;
use log::error;
use retro_render::{Frame, Palette, PixelAspect, Renderer, ScalingMode, compute_viewport};
use sdl2::video::{FullscreenType, Window};
use std::cell::RefCell;
use std::rc::Rc;

/// Initial window size, as a multiple of the game resolution
const WINDOW_SCALE: u32 = 3;

/// Game screen: a 320x200 buffer of palette indices, displayed with retro-render (wgpu)
pub struct Video {
    // Field order matters: the renderer must be dropped before the window it draws into
    /// None when running headless (ultra-quick demo test)
    renderer: Option<Renderer<'static>>,
    window: Window,
    /// One palette index (0-15) per pixel
    pixels: Vec<u8>,
    g_color_palette: ColorPalette,
    /// The 256 colors of the screen: the game palette (16 colors) and the
    /// colors set with set_global_palette_color (the advanced menu's text)
    colors: Vec<[u8; 3]>,
    palette: Palette,
    /// Index of the scaling mode, see set_scaling_mode_index
    scaling_mode: u8,
}

impl Video {
    /// Creates the window and its GPU renderer; `headless` skips the renderer,
    /// for demo tests without a display or a GPU.
    pub fn init(sdl_context: Rc<RefCell<sdl2::Sdl>>, headless: bool) -> Video {
        let video_subsystem = sdl_context.borrow_mut().video().unwrap();
        let window = video_subsystem
            .window(
                globals::WINDOW_TITLE,
                WINDOW_SCALE * K_SCREEN_WIDTH as u32,
                WINDOW_SCALE * K_SCREEN_HEIGHT as u32,
            )
            .position_centered()
            .resizable()
            .build()
            .unwrap();
        let (width, height) = window.drawable_size();
        // SAFETY: the window is stored in the same struct and dropped after the renderer
        let renderer = (!headless).then(|| {
            unsafe { Renderer::new_unchecked(&window, width, height) }
                .expect("Cannot initialise the GPU renderer")
        });

        Video {
            renderer,
            window,
            pixels: vec![0; K_FULL_SCREEN_FRAMEBUFFER_LENGTH],
            g_color_palette: G_BLACK_PALETTE,
            colors: vec![[0; 3]; 256],
            palette: Palette::new(&[[0; 3]; 256]).expect("256 colors"),
            scaling_mode: 0,
        }
    }

    /// To call when the window is resized: uses its size in pixels (HiDPI screens)
    pub fn resize(&mut self) {
        let (width, height) = self.window.drawable_size();
        if let Some(renderer) = &mut self.renderer {
            renderer.resize(width, height);
        }
    }

    /// Fit with black bars (default), integer factor, fill or stretch
    #[allow(dead_code)]
    pub fn set_scaling_mode(&mut self, mode: ScalingMode) {
        if let Some(renderer) = &mut self.renderer {
            renderer.set_scaling_mode(mode);
        }
    }

    /// Display the 320x200 picture at 4:3, as on the CRT screens of the time
    #[allow(dead_code)]
    pub fn set_aspect_correction(&mut self, enabled: bool) {
        if let Some(renderer) = &mut self.renderer {
            renderer.set_pixel_aspect(if enabled {
                PixelAspect::display_ratio(4.0, 3.0)
            } else {
                PixelAspect::Square
            });
        }
    }

    #[allow(dead_code)]
    pub fn toggle_fullscreen(&mut self) {
        // Desktop fullscreen: the screen resolution is not changed
        let fullscreen_type = match self.window.fullscreen_state() {
            FullscreenType::Off => FullscreenType::Desktop,
            _ => FullscreenType::Off,
        };
        if let Err(err) = self.window.set_fullscreen(fullscreen_type) {
            error!("Cannot change the fullscreen mode: {}", err);
        }
        self.resize();
    }

    pub fn set_pixel(&mut self, address: usize, color: u8) {
        self.pixels[address] = color;
    }

    pub fn get_pixel(&mut self, address: usize) -> u8 {
        self.pixels[address]
    }

    pub fn set_color_palette(&mut self, palette: ColorPalette) {
        self.g_color_palette = palette;
        for (color, entry) in palette.iter().zip(self.colors.iter_mut()) {
            *entry = [color.r, color.g, color.b];
        }
        self.palette = Palette::new(&self.colors).expect("256 colors");
    }

    /// Port of setGlobalPaletteColor(): a screen color outside the game
    /// palette
    pub fn set_global_palette_color(&mut self, index: u8, color: [u8; 3]) {
        self.colors[index as usize] = color;
        self.palette = Palette::new(&self.colors).expect("256 colors");
    }

    /// Scaling mode of open-supaplex: 0 fit (default), 1 zoom, 2 integer
    /// factor, 3 stretch to the window, 4 fit at 4:3
    pub fn set_scaling_mode_index(&mut self, mode: u8) {
        self.scaling_mode = mode;
        let (scaling, aspect_correction) = match mode {
            1 => (ScalingMode::AspectFill, false),
            2 => (ScalingMode::IntegerFactor, false),
            3 => (ScalingMode::Stretch, false),
            4 => (ScalingMode::AspectFit, true),
            _ => (ScalingMode::AspectFit, false),
        };
        self.set_scaling_mode(scaling);
        self.set_aspect_correction(aspect_correction);
    }

    pub fn scaling_mode(&self) -> u8 {
        self.scaling_mode
    }

    /// Size of the window, in the units of mouse positions
    pub fn window_size(&self) -> (u32, u32) {
        self.window.size()
    }

    /// Moves the mouse cursor in the window
    pub fn warp_mouse(&self, mouse: &sdl2::mouse::MouseUtil, x: i32, y: i32) {
        mouse.warp_mouse_in_window(&self.window, x, y);
    }

    pub fn is_fullscreen(&self) -> bool {
        self.window.fullscreen_state() != FullscreenType::Off
    }

    pub fn set_fullscreen(&mut self, fullscreen: bool) {
        if fullscreen != self.is_fullscreen() {
            self.toggle_fullscreen();
        }
    }

    /// Display the current picture (waits for VSync)
    pub fn render(&mut self) {
        let Some(renderer) = &mut self.renderer else {
            return;
        };
        let frame = Frame::new(
            K_SCREEN_WIDTH as u32,
            K_SCREEN_HEIGHT as u32,
            &self.pixels,
            &self.palette,
        )
        .expect("The game screen has a fixed size");
        if let Err(err) = renderer.render(&frame) {
            error!("Cannot display the picture: {}", err);
        }
    }

    pub fn get_screen_pixels(&self) -> [u8; K_FULL_SCREEN_FRAMEBUFFER_LENGTH] {
        self.pixels
            .as_slice()
            .try_into()
            .expect("The game screen has a fixed size")
    }

    pub fn set_screen_pixels(&mut self, pixels: [u8; K_FULL_SCREEN_FRAMEBUFFER_LENGTH]) {
        self.pixels.copy_from_slice(&pixels);
    }

    /// Convert a position in the window (e.g. the mouse) into game screen coordinates,
    /// taking the black bars and the scaling mode into account
    pub fn window_to_screen(&self, x: i32, y: i32) -> (i32, i32) {
        let (window_width, window_height) = self.window.size();
        let settings = self
            .renderer
            .as_ref()
            .map(|r| r.settings())
            .unwrap_or_default();
        let viewport = compute_viewport(
            window_width,
            window_height,
            K_SCREEN_WIDTH as u32,
            K_SCREEN_HEIGHT as u32,
            settings.scaling_mode,
            settings.pixel_aspect,
        );
        if viewport.width <= 0.0 || viewport.height <= 0.0 {
            return (x, y);
        }
        let screen_x = (x as f32 - viewport.x) * K_SCREEN_WIDTH as f32 / viewport.width;
        let screen_y = (y as f32 - viewport.y) * K_SCREEN_HEIGHT as f32 / viewport.height;
        (screen_x.floor() as i32, screen_y.floor() as i32)
    }
}
