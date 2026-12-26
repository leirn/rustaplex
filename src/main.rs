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
use game::Game;
use game::globals::FastModeType;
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
    #[arg(short, long, value_enum)]
    loglevel: Option<LogLevel>,

    /// Plays an SP demo file headless and as fast as possible, prints
    /// "Demo successful" or "Demo failed" and exits (0 on success, 1
    /// otherwise), like open-supaplex -u
    #[arg(short, long, value_name = "FILE")]
    ultra_quick_demo: Option<String>,

    /// Starts from the saved snapshot (SAVEGAME.SAV, saved with Ctrl+W in a
    /// level), like open-supaplex -v
    #[arg(short = 'v', long)]
    load_snapshot: bool,

    /// Records demos (Ctrl+F1 to F10 in a level) as DEMOx.BIN instead of SP
    /// files, like open-supaplex -o
    #[arg(short = 'o', long)]
    original_demo_filenames: bool,
    // TODO : add custom level file
}

fn main() {
    let args = Args::parse();

    // Demo tests only report their result, unless asked otherwise
    let default_level = if args.ultra_quick_demo.is_some() {
        "warn"
    } else {
        "debug"
    };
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
        .spawn(move || match args.ultra_quick_demo {
            None => {
                let mut game = Game::new(FastModeType::None);
                if args.load_snapshot {
                    game.start_from_saved_snapshot();
                }
                if args.original_demo_filenames {
                    game.record_with_original_demo_filenames();
                }
                game.start();
                0
            }
            Some(demo) => run_demo_test(&demo),
        })
        .expect("failed to spawn game thread");

    let code = child.join().expect("game thread panicked");
    std::process::exit(code);
}

/// Plays `demo` headless; the exit code says whether it succeeded.
fn run_demo_test(demo: &str) -> i32 {
    let mut game = Game::new(FastModeType::Ultra);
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
