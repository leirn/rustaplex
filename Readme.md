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

`SDL2.dll` and `SDL2_mixer.dll` are binaries of [SDL2](https://www.libsdl.org/) and
[SDL2_mixer](https://github.com/libsdl-org/SDL_mixer), distributed under the zlib license.

## Known limitations

The development is currently ongoing and the game is not playable yet.
Nevertheless, some limitation will remain for version 1:

- Rustaplex 0.1 will only support real keyboard and will not support touch screen, unlike open-supaplex. This feature may be added in a later version. We are currently focusing of having a functional game.
