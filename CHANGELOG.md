# Changelog

## 1.0.0

Written anew as one small program. Python, Pillow and `texconv.exe` are no longer needed.

- **Changes reach the game.** The game reads `sprite.stb`; the Python version could save
  only `sprite.txt`, which the game never opens. Now one button puts the changed frames into
  the game and another takes them out. The files of the game stay as they are.
- The game is found by itself, and all of its 436 sprites are there. The Python version
  showed 178 and left out the letters from `bzone.lst`.
- The whole sheet with all its frames: click one to choose it, drag it or its sides to
  change it, `Ctrl+Z` takes a change back.
- Tables of mods: `sprite.stb` or `sprite.txt`, or simply the folder of the mod.
- `Ctrl+C` copies the picture with its transparency, and its name for a text.
- Two languages: English and Russian.

Repaired since the Python version:

- Contrast depended on the average of each sprite, invisible pixels included. Now all
  sprites change alike.
- *Save all* wrote over files that were there and lost one of two sprites whose names
  differ only in capitals.
- Changes were lost without a question when the window was closed or the list refreshed.
- A changed table keeps its columns and comments.
- Settings are kept in the folder of the user instead of beside the program.
