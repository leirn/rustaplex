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

//! Game controller support (port of open-supaplex sdl2/controller.c): the
//! first controller plugged in is used, and another one is picked up when it
//! is unplugged. The buttons follow their position on the pad, so on a PS4
//! pad Cross confirms (A), Circle cancels (B), Square is the action button
//! (X), Triangle toggles the panel (Y), Options pauses (Start) and Share
//! leaves the level (Back).

use sdl2::GameControllerSubsystem;
use sdl2::controller::{Axis, Button, GameController as SdlController};

/// Part of a full stick push below which the stick is ignored
const K_JOYSTICK_DEADZONE: f32 = 0.5;
/// Stick push below which the menu cursor doesn't move
const K_JOYSTICK_MOUSE_THRESHOLD: i16 = 8192;
/// How fast the directional pad moves the menu cursor, in the same units as
/// the stick (a full push is 9)
const K_DPAD_MOUSE_SPEED: f32 = 5.0;

#[derive(Default)]
pub struct GameController {
    /// None when SDL can't handle controllers (and in tests)
    subsystem: Option<GameControllerSubsystem>,
    controller: Option<SdlController>,
}

impl GameController {
    pub fn new(subsystem: Option<GameControllerSubsystem>) -> GameController {
        GameController {
            subsystem,
            controller: None,
        }
    }

    /// Port of getGameController(): the controller in use, or the first one
    /// plugged in
    fn controller(&mut self) -> Option<&SdlController> {
        if self.controller.as_ref().is_some_and(|c| !c.attached()) {
            log::info!("Game controller disconnected");
            self.controller = None;
        }
        if self.controller.is_none() {
            let subsystem = self.subsystem.as_ref()?;
            let count = subsystem.num_joysticks().unwrap_or(0);
            for index in 0..count {
                if !subsystem.is_game_controller(index) {
                    continue;
                }
                if let Ok(controller) = subsystem.open(index) {
                    log::info!("Game controller: {}", controller.name());
                    self.controller = Some(controller);
                    break;
                }
            }
        }
        self.controller.as_ref()
    }

    fn button(&mut self, button: Button) -> bool {
        self.controller().is_some_and(|c| c.button(button))
    }

    /// Port of getGameControllerAxis(): -1, 0 or 1 from the stick, or from
    /// the directional pad when the stick is not pushed
    fn axis(&mut self, axis: Axis, min_button: Button, max_button: Button) -> i32 {
        let Some(controller) = self.controller() else {
            return 0;
        };
        let value = controller.axis(axis);
        let threshold = (i16::MAX as f32 * K_JOYSTICK_DEADZONE) as i16;
        if value > threshold {
            1
        } else if value < -threshold {
            -1
        } else if controller.button(max_button) {
            1
        } else if controller.button(min_button) {
            -1
        } else {
            0
        }
    }

    pub fn get_game_controller_y(&mut self) -> i32 {
        self.axis(Axis::LeftY, Button::DPadUp, Button::DPadDown)
    }
    pub fn get_game_controller_x(&mut self) -> i32 {
        self.axis(Axis::LeftX, Button::DPadLeft, Button::DPadRight)
    }
    pub fn get_game_controller_button_a(&mut self) -> bool {
        self.button(Button::A)
    }
    pub fn get_game_controller_button_b(&mut self) -> bool {
        self.button(Button::B)
    }
    pub fn get_game_controller_button_y(&mut self) -> bool {
        self.button(Button::Y)
    }
    pub fn get_game_controller_button_x(&mut self) -> bool {
        self.button(Button::X)
    }
    pub fn get_game_controller_button_back(&mut self) -> bool {
        self.button(Button::Back)
    }
    pub fn get_game_controller_confirm_button(&mut self) -> bool {
        self.get_game_controller_button_a()
    }
    pub fn get_game_controller_cancel_button(&mut self) -> bool {
        self.get_game_controller_button_b()
    }
    pub fn get_game_controller_button_start(&mut self) -> bool {
        self.button(Button::Start)
    }
    pub fn get_game_controller_button_right_shoulder(&mut self) -> bool {
        self.button(Button::RightShoulder)
    }
    pub fn get_game_controller_button_left_shoulder(&mut self) -> bool {
        self.button(Button::LeftShoulder)
    }

    /// Port of isAnyGameControllerButtonPressed(): A to Start
    pub fn is_any_game_controller_button_pressed(&mut self) -> bool {
        let Some(controller) = self.controller() else {
            return false;
        };
        [
            Button::A,
            Button::B,
            Button::X,
            Button::Y,
            Button::Back,
            Button::Guide,
            Button::Start,
        ]
        .iter()
        .any(|button| controller.button(*button))
    }

    /// Port of gameControllerEmulateMouse(): how far to move the menu cursor
    /// (stick or directional pad) and the confirm / cancel buttons as the
    /// left and right mouse buttons
    pub fn emulate_mouse(&mut self) -> (f32, f32, bool, bool) {
        let Some(controller) = self.controller() else {
            return (0.0, 0.0, false, false);
        };
        let speed = |value: i16| {
            if value.unsigned_abs() < K_JOYSTICK_MOUSE_THRESHOLD as u16 {
                return 0.0;
            }
            let speed = value.unsigned_abs() as f32 * 8.0 / i16::MAX as f32 + 1.0;
            if value < 0 { -speed } else { speed }
        };
        let mut x = speed(controller.axis(Axis::LeftX));
        let mut y = speed(controller.axis(Axis::LeftY));
        // Controllers without a stick move the cursor with the pad; the stick
        // wins when it is pushed
        if x == 0.0 {
            if controller.button(Button::DPadLeft) {
                x = -K_DPAD_MOUSE_SPEED;
            } else if controller.button(Button::DPadRight) {
                x = K_DPAD_MOUSE_SPEED;
            }
        }
        if y == 0.0 {
            if controller.button(Button::DPadUp) {
                y = -K_DPAD_MOUSE_SPEED;
            } else if controller.button(Button::DPadDown) {
                y = K_DPAD_MOUSE_SPEED;
            }
        }
        let confirm = controller.button(Button::A);
        let cancel = controller.button(Button::B);
        (x, y, confirm, cancel)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_pressed_without_controller() {
        let mut controller = GameController::default();
        assert_eq!(controller.get_game_controller_x(), 0);
        assert!(!controller.get_game_controller_button_start());
        assert!(!controller.is_any_game_controller_button_pressed());
        assert_eq!(controller.emulate_mouse(), (0.0, 0.0, false, false));
    }

    /// A virtual pad laid out like a game controller: SDL maps its buttons
    /// and axes in the order of SDL_GameControllerButton / Axis.
    #[test]
    fn reads_a_virtual_pad() {
        use sdl2::sys;

        let sdl = sdl2::init().unwrap();
        let subsystem = sdl.game_controller().unwrap();
        let mut controller = GameController::new(Some(subsystem));
        assert!(!controller.get_game_controller_button_start());

        let joystick = unsafe {
            let index = sys::SDL_JoystickAttachVirtual(
                sys::SDL_JoystickType::SDL_JOYSTICK_TYPE_GAMECONTROLLER,
                sys::SDL_GameControllerAxis::SDL_CONTROLLER_AXIS_MAX as i32,
                sys::SDL_GameControllerButton::SDL_CONTROLLER_BUTTON_MAX as i32,
                0,
            );
            assert!(index >= 0);
            sys::SDL_JoystickOpen(index)
        };
        assert!(!joystick.is_null());
        let set_button = |button: Button, pressed: bool| unsafe {
            sys::SDL_JoystickSetVirtualButton(joystick, button as i32, pressed as u8);
            sys::SDL_GameControllerUpdate();
        };
        let set_axis = |axis: Axis, value: i16| unsafe {
            sys::SDL_JoystickSetVirtualAxis(joystick, axis as i32, value);
            sys::SDL_GameControllerUpdate();
        };

        // The pad is picked up when it is plugged in
        set_button(Button::Start, true);
        assert!(controller.get_game_controller_button_start());
        assert!(controller.is_any_game_controller_button_pressed());
        set_button(Button::Start, false);
        assert!(!controller.is_any_game_controller_button_pressed());

        // PS4 Cross / Circle: confirm / cancel
        set_button(Button::A, true);
        assert!(controller.get_game_controller_confirm_button());
        assert!(!controller.get_game_controller_cancel_button());
        assert_eq!(controller.emulate_mouse(), (0.0, 0.0, true, false));
        set_button(Button::A, false);

        // Directions from the stick, or the pad when the stick is centered
        set_axis(Axis::LeftX, i16::MAX);
        assert_eq!(controller.get_game_controller_x(), 1);
        assert_eq!(controller.emulate_mouse().0, 9.0);
        set_axis(Axis::LeftX, 10000);
        assert_eq!(controller.get_game_controller_x(), 0);
        set_axis(Axis::LeftX, 0);
        set_button(Button::DPadUp, true);
        assert_eq!(controller.get_game_controller_y(), -1);
        assert_eq!(controller.emulate_mouse().1, -K_DPAD_MOUSE_SPEED);
        set_button(Button::DPadUp, false);
        assert_eq!(controller.get_game_controller_y(), 0);

        // Unplugged: no more input, without crashing
        unsafe {
            sys::SDL_JoystickClose(joystick);
            sys::SDL_JoystickDetachVirtual(0);
            sys::SDL_GameControllerUpdate();
        }
        assert!(!controller.get_game_controller_button_a());
    }
}
