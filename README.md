<div align="center">

<img src="assets/icon.png" width="96" height="96" alt="">

# BZCC Sprite Viewer

**See and change the crosshairs, numbers and marks of Battlezone: Combat Commander.**

[![Build](https://github.com/vacterro/BZCC-Sprite-Viewer/actions/workflows/release.yml/badge.svg)](https://github.com/vacterro/BZCC-Sprite-Viewer/actions/workflows/release.yml)

### [Download BZCC_Sprite_Viewer.exe](https://github.com/vacterro/BZCC-Sprite-Viewer/releases/latest/download/BZCC_Sprite_Viewer.exe)

Windows 10 and 11, 64-bit. One file, nothing to install.

![The window: a list of sheets, a sheet with its frames, the numbers of one frame](assets/window-en.png)

</div>

## What it is for

The game cuts its crosshairs, HUD numbers and marks out of a few pictures. A table says
where each one lies. This program finds the game, shows every picture with its frames, and
lets you

- **look**: click a frame on the sheet or type a name to search;
- **save** one sprite, all of them, or a whole sheet as PNG, TGA or BMP;
- **change** a frame with the mouse or by its numbers, and try it in the game.

## Changing a sprite

1. Choose a sprite and drag its frame or the sides of it. The numbers below can be typed too.
2. Press **Put it into the game**.
3. Start the game again.

**Take it out** brings the game's own sprites back.

![The crosshair of the machine gun before and after](assets/in-game.png)

*The crosshair of the machine gun, before and after its frame was moved.*

Windows may warn about an unknown publisher the first time, because the file has no paid
certificate: **More info → Run anyway**.

| | |
| --- | --- |
| **U V** | left top corner of the frame |
| **W H** | its size, and the size of the sprite in the game |
| **TW TH** | size of the whole sheet in the same units; the picture itself may be bigger |
| **Flags** | how the game mixes the sprite with the picture |
| **Brightness … Invert** | colours of the pictures you save; the game keeps its own |

`Ctrl+Z` takes a change back, `Ctrl+C` copies the picture and its name, `F5` reads the
picture again after you have painted in it, arrows go through the list.

## Is it safe

The files of the game are never changed. The new table goes into a folder of its own,
`Documents\My Games\Battlezone Combat Commander\addon\BZCC Sprite Viewer`, which the game
reads first. If another folder in `addon` already has a `sprite.stb`, the program says which
one and does nothing, because the game does not take a name twice.

## For authors of mods

Drop the folder of a mod on the window, or open its table. **Save the table…** writes

- `sprite.stb`, which the game reads;
- `sprite.txt`, which people read. Only the changed numbers change in it: columns and
  comments stay.

One becomes the other: open one and save the other.

## Building it

Needs [Rust](https://rustup.rs) and the C++ build tools of Visual Studio.

```powershell
./build.ps1        # makes BZCC_Sprite_Viewer.exe
cargo test
```

To release: write the new version into `Cargo.toml` and `CHANGELOG.md`, and push to `main`.
The program is built, tested and released by itself.

| Path | |
| --- | --- |
| `src/table.rs` | `sprite.stb` and `sprite.txt`, read and written |
| `src/picture.rs` | DDS and other pictures, and frames cut out of them |
| `src/colours.rs` | brightness, hue and the rest |
| `src/game.rs` | into the game and out again |
| `src/ui/` | the window |

It contains Rust libraries: [third-party notices](THIRD-PARTY-NOTICES.md).

## Project network

Part of the broader **SAIPEN / vacterro** project ecosystem.

[**Author hub**](https://github.com/vacterro) · [**SAIPEN HQ**](https://github.com/saipenhq) · [**SAIPEN Core**](https://github.com/vacterro/saipen) · [**ZAICODE**](https://github.com/vacterro/zaicode) · [**FastPrompter**](https://github.com/vacterro/FastPrompter) · [**SAIPEN Community**](https://discord.gg/SEYaYkuVgN)

For reproducible bugs and durable feature requests, use [GitHub Issues](https://github.com/vacterro/BZCC-Sprite-Viewer/issues).

<!-- VACTERRO_SUPPORT:BEGIN -->
---
<sub>If BZCC Sprite Viewer is useful to you, optional support: [Buy Me a Coffee](https://buymeacoffee.com/vacuum34) · [Boosty](https://boosty.to/vacuum34/donate) · [PayPal](https://paypal.me/AlexNelin) · [Revolut](https://revolut.me/alexnf7xb) · [other ways](https://github.com/vacterro/vacterro/blob/main/SUPPORT.md)</sub>
<!-- VACTERRO_SUPPORT:END -->
