# Rustaplex

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Rust](https://github.com/leirn/rustaplex/actions/workflows/rust.yml/badge.svg)](https://github.com/leirn/rustaplex/actions/workflows/rust.yml)

A Rust port of Supaplex. The game is playable: levels, music and sound
effects, saved games, demos (playing and recording), the options and
advanced menus, keyboard, mouse and game controllers.

It is a port to Rust of [OpenSupaplex](https://github.com/sergiou87/open-supaplex) by Sergio Padrino, itself a reimplementation in C of the original game. Most of the game logic is translated from OpenSupaplex.

## Licence

Rustaplex is a derivative work of OpenSupaplex (Copyright (c) 2020 Sergio Padrino, GPL v3).
It is distributed under the GNU General Public License, version 3 only. See [LICENSE](LICENSE).

The files in `resources/` come from the original Supaplex game, now distributed as freeware.
They belong to their original authors and are not covered by the GPL.

The Windows packages include binaries of [SDL2](https://www.libsdl.org/),
[SDL2_mixer](https://github.com/libsdl-org/SDL_mixer) (zlib license) and
[libxmp](https://github.com/libxmp/libxmp) (MIT license), with their licenses in `licenses/`.

## Build

On Linux, install SDL2 and SDL2_mixer (`libsdl2-dev libsdl2-mixer-dev` on Debian/Ubuntu),
then `cargo run`.

On Windows, SDL2 is not stored in this repository. Download the official development
libraries once, from PowerShell:

```
./scripts/setup-sdl2-windows.ps1
```

The script checks the archive checksums, puts the import libraries in `sdl2/` (used by
`build.rs`) and the DLLs (`SDL2.dll`, `SDL2_mixer.dll`, `libxmp.dll` for the music) next
to `Cargo.toml`, where `cargo run` finds them. They are all ignored by git.

## Command line

The options of OpenSupaplex (`rustaplex --help`):

| Option | |
|---|---|
| `-z NN`, `--level-set` | level set 0 to 99 instead of the original one |
| `-l NNN`, `--level` | start directly in level 1 to 111 |
| `-n NN`, `--player` | player 1 to 20 at start |
| `-g NN`, `--game-speed` | game speed 0 to 10 at start |
| `-t`, `--test-mode` | every level skipped, no score saved |
| `-d`, `--debug` | debug mode at start |
| `-v`, `--load-savegame` | start from the saved game |
| `-e` / `-s` | never / always shake the screen on explosions |
| `-k`, `--red-disk-cheat` | the infinite red disk trick of the original game |
| `-f`, `--force-savegame-sav` | one SAVEGAME.SAV whatever the level set |
| `-o`, `--original-demos` | record demos as DEMOx.BIN |
| `-p FILE`, `--play-sp-file` | play an SP file (demo or level alone) at start, and with F12 in the menu |
| `-q FILE` / `-u FILE` | quick / headless demo test, prints the result |
| `--loglevel LEVEL` | log level (trace, debug, info, warn, error, off) |

Rustaplex reads the level names from LEVELS.DAT directly, so the `-r` option
of OpenSupaplex (recreate LEVEL.LST) is not needed.

## Sound

Music and sound effects come from `resources/audio` (XM music, WAV effects),
played through SDL2_mixer like OpenSupaplex. The sound card chosen in the
options menu (internal, samples, AdLib, Sound Blaster, Roland, combined)
picks the files; the choice and the music/effects switches are saved in
`SUPAPLEX.CFG`. Without an audio device the game runs silently.

## Keys

In a level: arrows and Space move Murphy, Enter shows or hides the panel,
right Shift shows the red disks left, NumLock pauses, Escape (or P) opens the
advanced options menu (resume, restart, game speed, volumes, scaling mode,
demo recording, debug options, exit level). Escape also opens it from the
main menu (level set, volumes, scaling mode, play a demo, exit the game). Its
settings are saved in `resources/ADVANCED.CFG`.

Debug mode, as in OpenSupaplex: Ctrl+ScrollLock enables it (`DB` in the
panel), Alt+ScrollLock disables it. In debug mode:

- Ctrl+F1 to Ctrl+F10 restart the level and record it as demo 0 to 9
  (`resources/00S001-0.SP`, or `DEMO0.BIN` with `-o`), Ctrl+F12 stops;
- F1 toggles gravity, F2 frozen zonks, F3 frozen enemies;
- Z, B, H, C, S remove zonks, base, hardware, chips, snik snaks; R restarts;
- M moves the view freely (arrows, Q to leave), D flashes the background,
  1 to 0 slow the game down, - and = go to the previous or next level.

Ctrl+F12 during a demo lets the player take over.

## Game controller

The first controller plugged in is used (another one is picked up when it is
unplugged). Buttons go by their position on the pad, as in OpenSupaplex; on a
PlayStation pad:

| Button | In a level | In the menus |
|---|---|---|
| Stick / D-pad | move Murphy | move the cursor |
| Square | action (like Space) | |
| Cross | | click / confirm |
| Circle | show the red disks left | right click / cancel |
| Triangle | show or hide the panel | |
| Options | advanced options menu | start the level |
| Share | leave the level | advanced options menu |
| L1 / R1 | | previous / next level set |

## Saving a game

In a level, Ctrl+W saves the game state to `resources/SAVEGAME.SAV` and Ctrl+L
loads it back; the panel shows `WR` (saved), `LD` (loaded) or `XX` (error).
`cargo run -- -v` starts directly from the saved game. As in the original, a
level finished after loading a saved game does not count in the player's
progress.

The file has the same format and keys as OpenSupaplex's (`[OSPX]` section,
version 113).

## Releases

Pushing a tag `v*` runs the `Release` workflow: it builds a Windows package (executable,
DLLs, game resources and licenses) and a Linux package (executable and game resources,
using the system `libsdl2-2.0-0` and `libsdl2-mixer-2.0-0`) and attaches them to a
GitHub release.

## Demo tests

`rustaplex -u <file.sp>` plays a demo in the SP format headless and as fast as
possible, prints `Demo successful` or `Demo failed` and exits with 0 or 1, like
`open-supaplex -u`. `scripts/run-demo-tests.py` replays the ~6900 demos of the
open-supaplex test suite with it; CI runs it on every pull request:

```sh
git clone --depth 1 https://github.com/sergiou87/open-supaplex /tmp/open-supaplex
cargo build --release
python3 scripts/run-demo-tests.py target/release/rustaplex /tmp/open-supaplex/tests
```

All 6908 demos replay like open-supaplex. A demo that stops doing so fails
the run; one that cannot be fixed right away can be listed in
`scripts/demo-known-failures.txt`.

## Known limitations

- No touch screen support, unlike OpenSupaplex.
- The display filters of retro-render (scanlines, CRT, xBR...) are not
  offered yet.
