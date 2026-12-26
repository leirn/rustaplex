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

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use sdl2::mixer::{Channel, Chunk, InitFlag, Music, Sdl2MixerContext};

use crate::game::globals::*;

const K_ROLAND_SOUND_FILENAME_SUFFIX: &str = "roland";
const K_ADLIB_SOUND_FILENAME_SUFFIX: &str = "adlib";
const K_BLASTER_SOUND_FILENAME_SUFFIX: &str = "blaster";
const K_SAMPLES_SOUND_FILENAME_SUFFIX: &str = "sample";
const K_STANDARD_SOUND_FILENAME_SUFFIX: &str = "beep";

const G_SOUND_EFFECT_NAMES: [&str; SOUND_EFFECT_COUNT] = [
    "explosion",
    "infotron",
    "push",
    "fall",
    "bug",
    "base",
    "exit",
];
const SOUND_EFFECT_COUNT: usize = 7;

/// As low as possible to prevent latency with sound effects
const K_AUDIO_BUFFER_SIZE: i32 = 512;

const K_SAMPLE_RATE: i32 = 44100;
const K_NUMBER_OF_CHANNELS: i32 = 2;

/// The original game counts sound durations in its 20 ms timer interrupt
const K_SOUND_CLOCK_INTERVAL: Duration = Duration::from_millis(20);

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum SoundType {
    None = 0,
    InternalStandard = 1,
    InternalSamples = 2,
    Adlib = 3,
    SoundBlaster = 4,
    Roland = 5,
}

#[derive(Clone, Copy, Debug)]
pub enum SoundEffect {
    Explosion,
    Infotron,
    Push,
    Fall,
    Bug,
    Base,
    Exit,
    Count,
}

pub struct Sounds<'a> {
    sdl_context: Rc<RefCell<sdl2::Sdl>>,
    pub is_music_enabled: bool,
    pub is_fx_enabled: bool,
    g_current_sound_priority: u8,
    g_current_sound_duration: u8,
    pub snd_type: SoundType,
    pub mus_type: SoundType,
    g_current_sound_channel: Option<Channel>,
    g_is_audio_initialized: bool,
    g_music: Option<Music<'a>>,
    g_sound_effect_chunks: [Option<Chunk>; SOUND_EFFECT_COUNT],
    /// Keeps SDL_mixer's decoders loaded
    mixer_context: Option<Sdl2MixerContext>,
    /// Last tick of the 20 ms sound clock
    last_clock_tick: Instant,
}

impl Sounds<'_> {
    pub fn new(sdl_context: Rc<RefCell<sdl2::Sdl>>) -> Sounds<'static> {
        // https://github.com/Rust-SDL2/rust-sdl2/blob/master/examples/mixer-demo.rs
        // https://lib.rs/crates/sdl2_mixer
        Sounds {
            sdl_context,
            is_music_enabled: false,
            is_fx_enabled: false,
            g_current_sound_priority: 0,
            g_current_sound_duration: 0,
            snd_type: SoundType::None,
            mus_type: SoundType::InternalStandard,
            g_current_sound_channel: None,
            g_is_audio_initialized: false,
            g_music: None,
            g_sound_effect_chunks: [(); SOUND_EFFECT_COUNT].map(|_| None),
            mixer_context: None,
            last_clock_tick: Instant::now(),
        }
    }

    /// Port of initializeAudio(). Without audio (no device, missing
    /// decoder) the game runs silently.
    pub fn initialize_audio(&mut self) {
        if let Err(e) = self.sdl_context.borrow().audio() {
            log::warn!("Can't initialize audio: {}", e);
            return;
        }
        if let Err(e) = sdl2::mixer::open_audio(
            K_SAMPLE_RATE,
            sdl2::mixer::DEFAULT_FORMAT,
            K_NUMBER_OF_CHANNELS,
            K_AUDIO_BUFFER_SIZE,
        ) {
            log::warn!("Mix_OpenAudio: failed to open audio: {}", e);
            return;
        }
        // The music is in XM files
        match sdl2::mixer::init(InitFlag::MOD) {
            Ok(context) => self.mixer_context = Some(context),
            Err(e) => {
                log::warn!("Mix_Init: failed to init mod support: {}", e);
                sdl2::mixer::close_audio();
                return;
            }
        }
        if let Ok((frequency, format, channels)) = sdl2::mixer::query_spec() {
            log::info!(
                "Audio initialized: {}Hz, {} channels, format {:?}, {} bytes buffer",
                frequency,
                channels,
                format,
                K_AUDIO_BUFFER_SIZE
            );
        }
        self.g_is_audio_initialized = true;
        // Loads the files of the sound type chosen before audio was there
        let (music_type, effects_type) = (self.mus_type, self.snd_type);
        self.set_sound_type(music_type, effects_type);
    }

    /// Port of destroyAudio()
    fn destroy_audio(&mut self) {
        if !self.g_is_audio_initialized {
            return;
        }
        self.destroy_music();
        self.destroy_sounds();
        self.mixer_context = None;
        sdl2::mixer::close_audio();
        self.g_is_audio_initialized = false;
    }

    /// Port of the sound part of int8handler(): every 20 ms the current
    /// sound gets closer to its end, and when it ends any sound can play.
    fn update_sound_clock(&mut self) {
        while self.last_clock_tick.elapsed() >= K_SOUND_CLOCK_INTERVAL {
            self.last_clock_tick += K_SOUND_CLOCK_INTERVAL;
            if self.g_current_sound_duration != 0 {
                self.g_current_sound_duration -= 1;
                if self.g_current_sound_duration == 0 {
                    self.g_current_sound_priority = 0;
                }
            }
        }
    }

    /// Music volume, 0 to 10 (port of getMusicVolume)
    pub fn music_volume(&self) -> u8 {
        if !self.g_is_audio_initialized {
            return 0;
        }
        (Music::get_volume() as f32 * 10.0 / sdl2::mixer::MAX_VOLUME as f32).round() as u8
    }

    /// Port of setMusicVolume: 0 to 10
    pub fn set_music_volume(&mut self, volume: u8) {
        if !self.g_is_audio_initialized {
            return;
        }
        Music::set_volume(volume.min(10) as i32 * sdl2::mixer::MAX_VOLUME / 10);
    }

    /// Sound effects volume, 0 to 10 (port of getSoundEffectsVolume)
    pub fn sound_effects_volume(&self) -> u8 {
        if !self.g_is_audio_initialized {
            return 0;
        }
        (Channel::all().get_volume() as f32 * 10.0 / sdl2::mixer::MAX_VOLUME as f32).round() as u8
    }

    /// Port of setSoundEffectsVolume: 0 to 10
    pub fn set_sound_effects_volume(&mut self, volume: u8) {
        if !self.g_is_audio_initialized {
            return;
        }
        Channel::all().set_volume(volume.min(10) as i32 * sdl2::mixer::MAX_VOLUME / 10);
    }
}

impl Drop for Sounds<'_> {
    fn drop(&mut self) {
        self.destroy_audio();
    }
}

impl Sounds<'_> {
    pub fn sound_shutdown(&mut self) {
        self.stop_music_and_sounds();
    }

    pub fn activate_internal_standard_sound(&mut self) {
        self.stop_music_and_sounds();
        self.set_sound_type(SoundType::InternalStandard, SoundType::InternalStandard);
        self.play_music_if_needed();
        self.g_current_sound_priority = 0;
        self.g_current_sound_duration = 0;
    }

    pub fn activate_internal_samples_sound(&mut self) {
        self.stop_music_and_sounds();
        self.set_sound_type(SoundType::InternalStandard, SoundType::InternalSamples);
        self.play_music_if_needed();
        self.g_current_sound_priority = 0;
        self.g_current_sound_duration = 0;
    }

    pub fn activate_adlib_sound(&mut self) {
        self.stop_music_and_sounds();
        self.set_sound_type(SoundType::Adlib, SoundType::Adlib);
        self.play_music_if_needed();
        self.g_current_sound_priority = 0;
        self.g_current_sound_duration = 0;
    }

    pub fn activate_sound_blaster_sound(&mut self) {
        self.stop_music_and_sounds();
        self.set_sound_type(SoundType::Adlib, SoundType::SoundBlaster);
        self.play_music_if_needed();
        self.g_current_sound_priority = 0;
        self.g_current_sound_duration = 0;
    }

    pub fn activate_roland_sound(&mut self) {
        self.stop_music_and_sounds();
        self.set_sound_type(SoundType::Roland, SoundType::Roland);
        self.play_music_if_needed();
        self.g_current_sound_priority = 0;
        self.g_current_sound_duration = 0;
    }

    pub fn activate_combined_sound(&mut self) {
        self.stop_music_and_sounds();
        self.set_sound_type(SoundType::Roland, SoundType::SoundBlaster);
        self.play_music_if_needed();
        self.g_current_sound_priority = 0;
        self.g_current_sound_duration = 0;
    }

    pub fn stop_music_and_sounds(&mut self) {
        self.set_sound_type(SoundType::None, SoundType::None);
    }

    pub fn play_music_if_needed(&mut self) {
        if !self.is_music_enabled {
            return;
        }

        self.play_music();
    }

    pub fn play_explosion_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        if self.g_current_sound_priority >= 5 {
            return;
        }

        self.g_current_sound_priority = 5;
        self.g_current_sound_duration = 0xf;

        self.play_sound_effect(SoundEffect::Explosion);
    }

    pub fn play_infotron_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        if self.g_current_sound_priority >= 5 {
            return;
        }

        self.g_current_sound_priority = 4;
        self.g_current_sound_duration = 0xf;

        self.play_sound_effect(SoundEffect::Infotron);
    }

    pub fn play_push_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        if self.g_current_sound_priority >= 2 {
            return;
        }

        self.g_current_sound_priority = 2;
        self.g_current_sound_duration = 7;

        self.play_sound_effect(SoundEffect::Push);
    }

    pub fn play_fall_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        if self.g_current_sound_priority >= 2 {
            return;
        }

        self.g_current_sound_priority = 2;
        self.g_current_sound_duration = 7;

        self.play_sound_effect(SoundEffect::Fall);
    }

    pub fn play_bug_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        if self.g_current_sound_priority >= 3 {
            return;
        }

        self.g_current_sound_priority = 3;
        self.g_current_sound_duration = 3;

        self.play_sound_effect(SoundEffect::Bug);
    }

    pub fn play_base_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        if self.g_current_sound_priority >= 1 {
            return;
        }

        self.g_current_sound_priority = 1;
        self.g_current_sound_duration = 3;

        self.play_sound_effect(SoundEffect::Base);
    }

    pub fn play_exit_sound(&mut self) {
        if !self.is_fx_enabled {
            return;
        }
        self.update_sound_clock();

        self.g_current_sound_priority = 0xa;
        self.g_current_sound_duration = 0xfa;
        self.stop_music();

        self.play_sound_effect(SoundEffect::Exit);
    }

    fn set_sound_type(&mut self, music_type: SoundType, effects_type: SoundType) {
        if !self.g_is_audio_initialized {
            return;
        }
        self.destroy_music();
        self.destroy_sounds();

        self.snd_type = effects_type;
        self.mus_type = music_type;

        self.load_music();
        self.load_sounds();
    }

    /// Port of playSoundEffect(): one effect at a time, the new one stops
    /// the previous one.
    fn play_sound_effect(&mut self, effect: SoundEffect) {
        if !self.g_is_audio_initialized {
            return;
        }
        let Some(chunk) = self
            .g_sound_effect_chunks
            .get(effect as usize)
            .and_then(|c| c.as_ref())
        else {
            return;
        };
        if let Some(channel) = self.g_current_sound_channel.take() {
            channel.halt();
        }
        self.g_current_sound_channel = Channel::all().play(chunk, 0).ok();
    }

    /// Port of playMusic(): loops the music
    fn play_music(&mut self) {
        let Some(music) = &self.g_music else {
            return;
        };
        if let Err(e) = music.play(-1) {
            log::warn!("Unable to play music file: {}", e);
            return;
        }
        Music::resume();
    }

    /// Port of stopMusic(): pauses it
    pub fn stop_music(&mut self) {
        if self.g_music.is_some() {
            Music::pause();
        }
    }

    fn load_music(&mut self) {
        if !self.g_is_audio_initialized {
            return;
        }

        let music_suffix = match self.mus_type {
            SoundType::Roland => K_ROLAND_SOUND_FILENAME_SUFFIX,
            SoundType::Adlib | SoundType::SoundBlaster => K_BLASTER_SOUND_FILENAME_SUFFIX,
            SoundType::InternalSamples | SoundType::InternalStandard => {
                K_STANDARD_SOUND_FILENAME_SUFFIX
            }
            SoundType::None => return,
        };

        let filename = format!(
            "{}/{}/music-{}.xm",
            RESSOURCES_PATH, K_BASE_AUDIO_FOLDER, music_suffix
        );
        match Music::from_file(&filename) {
            Ok(music) => self.g_music = Some(music),
            Err(e) => log::warn!("Unable to load music file {}: {}", filename, e),
        }
    }

    /// Port of destroyMusic()
    fn destroy_music(&mut self) {
        self.stop_music();
        self.g_music = None;
    }

    fn load_sounds(&mut self) {
        if !self.g_is_audio_initialized {
            return;
        }

        let effects_suffix = match self.snd_type {
            SoundType::Roland | SoundType::SoundBlaster => K_BLASTER_SOUND_FILENAME_SUFFIX,
            SoundType::Adlib => K_ADLIB_SOUND_FILENAME_SUFFIX,
            SoundType::InternalSamples => K_SAMPLES_SOUND_FILENAME_SUFFIX,
            SoundType::InternalStandard => K_STANDARD_SOUND_FILENAME_SUFFIX,
            SoundType::None => return,
        };

        for (chunk, name) in self
            .g_sound_effect_chunks
            .iter_mut()
            .zip(G_SOUND_EFFECT_NAMES)
        {
            let filename = format!(
                "{}/{}/{}-{}.wav",
                RESSOURCES_PATH, K_BASE_AUDIO_FOLDER, name, effects_suffix
            );
            *chunk = match Chunk::from_file(&filename) {
                Ok(chunk) => Some(chunk),
                Err(e) => {
                    log::warn!("Unable to load sound file {}: {}", filename, e);
                    None
                }
            };
        }
    }

    /// Port of destroySounds()
    fn destroy_sounds(&mut self) {
        if let Some(channel) = self.g_current_sound_channel.take() {
            channel.halt();
        }
        for chunk in &mut self.g_sound_effect_chunks {
            *chunk = None;
        }
    }
}
