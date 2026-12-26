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

mod game;
use clap::{Parser, ValueEnum};
use game::globals::FastModeType;
use game::{CommandLine, Game};
use log::{LevelFilter, info};
use std::thread;

#[derive(Clone, Copy, Debug, ValueEnum)]
enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Off,
}

impl From<LogLevel> for LevelFilter {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Trace => LevelFilter::Trace,
            LogLevel::Debug => LevelFilter::Debug,
            LogLevel::Info => LevelFilter::Info,
            LogLevel::Warn => LevelFilter::Warn,
            LogLevel::Error => LevelFilter::Error,
            LogLevel::Off => LevelFilter::Off,
        }
    }
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Log level (overrides RUST_LOG when given)
    #[arg(long, value_enum)]
    loglevel: Option<LogLevel>,

    /// Level set at start (0 to 99), else the original set
    #[arg(short = 'z', long, value_name = "NN")]
    level_set: Option<u8>,

    /// Level to play at start (1 to 111)
    #[arg(short, long, value_name = "NNN")]
    level: Option<u8>,

    /// Player at start (1 to 20)
    #[arg(short = 'n', long, value_name = "NN")]
    player: Option<u8>,

    /// Game speed at start (0 to 10)
    #[arg(short, long, value_name = "NN")]
    game_speed: Option<u8>,

    /// Test mode: every level skipped, no score saved
    #[arg(short, long)]
    test_mode: bool,

    /// Debug mode at start: needed to record demos etc.
    #[arg(short, long)]
    debug: bool,

    /// Starts from the saved game (SAVEGAME.SAV, saved with Ctrl+W in a level)
    #[arg(short = 'v', long = "load-savegame")]
    load_savegame: bool,

    /// Never shakes the screen during explosions
    #[arg(short = 'e', long)]
    no_shake_explosions: bool,

    /// Shakes the screen during every explosion
    #[arg(short, long)]
    shake_explosions: bool,

    /// Allows the infinite red disk cheat trick of the original game
    #[arg(short = 'k', long)]
    red_disk_cheat: bool,

    /// Always writes SAVEGAME.SAV, whatever the level set
    #[arg(short, long)]
    force_savegame_sav: bool,

    /// Records demos as DEMOx.BIN instead of SP files
    #[arg(short, long = "original-demos")]
    original_demo_filenames: bool,

    /// SP file (demo or level) to play at start, and from the menu with F12
    #[arg(short, long, value_name = "FILE")]
    play_sp_file: Option<String>,

    /// Plays an SP demo file quickly, prints "Demo successful" or "Demo
    /// failed" and exits (0 on success, 1 otherwise)
    #[arg(short, long, value_name = "FILE")]
    quick_demo: Option<String>,

    /// Same as --quick-demo, headless and as fast as possible
    #[arg(short, long, value_name = "FILE")]
    ultra_quick_demo: Option<String>,
}

impl Args {
    fn command_line(&self) -> CommandLine {
        CommandLine {
            level_set: self.level_set,
            level: self.level,
            player: self.player,
            game_speed: self.game_speed,
            test_mode: self.test_mode,
            debug: self.debug,
            no_shake_explosions: self.no_shake_explosions,
            shake_explosions: self.shake_explosions,
            red_disk_cheat: self.red_disk_cheat,
            force_savegame_sav: self.force_savegame_sav,
            load_savegame: self.load_savegame,
            original_demo_filenames: self.original_demo_filenames,
        }
    }
}

fn main() {
    let args = Args::parse();

    // Demo tests only report their result, unless asked otherwise
    let demo_test = args.ultra_quick_demo.is_some() || args.quick_demo.is_some();
    let default_level = if demo_test { "warn" } else { "debug" };
    let mut logger =
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(default_level));
    if let Some(level) = args.loglevel {
        logger.filter_level(level.into());
    }
    logger.init();

    info!("Start Rustaplex {}", env!("CARGO_PKG_VERSION"));

    // The original game relies on large stack-allocated buffers.
    let child = thread::Builder::new()
        .stack_size(32 * 1024 * 1024)
        .spawn(move || {
            let options = args.command_line();
            if let Some(demo) = &args.ultra_quick_demo {
                return run_demo_test(demo, FastModeType::Ultra, &options);
            }
            if let Some(demo) = &args.quick_demo {
                return run_demo_test(demo, FastModeType::Normal, &options);
            }
            let mut game = Game::new(FastModeType::None);
            game.apply_command_line(&options);
            if let Some(file) = &args.play_sp_file
                && let Err(message) = game.set_demo_file(file)
            {
                // As in open-supaplex, the game starts without it
                log::warn!("{}", message);
            }
            game.start();
            0
        })
        .expect("failed to spawn game thread");

    let code = child.join().expect("game thread panicked");
    std::process::exit(code);
}

/// Plays `demo` in a fast mode; the exit code says whether it succeeded.
fn run_demo_test(demo: &str, fast_mode: FastModeType, options: &CommandLine) -> i32 {
    let mut game = Game::new(fast_mode);
    game.apply_command_line(options);
    if let Err(message) = game.set_demo_file(demo) {
        println!("\"@\"-ERROR: {}", message);
        return 1;
    }
    game.start();
    if game.demo_result() {
        println!("Demo successful: {}", demo);
        0
    } else {
        println!("Demo failed:     {}", demo);
        1
    }
}
