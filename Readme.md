# Rustaplex

[![License: GPL v3](https://img.shields.io/badge/License-GPLv3-blue.svg)](https://www.gnu.org/licenses/gpl-3.0)
[![Rust](https://github.com/leirn/rustaplex/actions/workflows/rust.yml/badge.svg)](https://github.com/leirn/rustaplex/actions/workflows/rust.yml)

This project aims at creating a Rust port of Supaplex.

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

## Sound

Music and sound effects come from `resources/audio` (XM music, WAV effects),
played through SDL2_mixer like OpenSupaplex. The sound card chosen in the
options menu (internal, samples, AdLib, Sound Blaster, Roland, combined)
picks the files; the choice and the music/effects switches are saved in
`SUPAPLEX.CFG`. Without an audio device the game runs silently.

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

The development is currently ongoing and the game is not playable yet.
Nevertheless, some limitation will remain for version 1:

- Rustaplex 0.1 will only support real keyboard and will not support touch screen, unlike open-supaplex. This feature may be added in a later version. We are currently focusing of having a functional game.
