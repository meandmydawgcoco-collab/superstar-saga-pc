# For nerds: how the Superstar Saga + Bowser's Minions 3DS port works

[README.md](README.md) tells you how to use it. This file explains what happens inside, what is
borrowed, what is new, and how it was tested. It assumes you know roughly what a CPU, a compiler and
a DLL are, and nothing about the 3DS.

> Ground rule that shapes everything below: **no game content is ever in this repository or its
> releases.** Everything made from the game (the translated C code, the compiled DLL, pictures,
> sounds, saves, save states) is made on the player's own PC from their own copy.

## 1. The big picture

```
 your decrypted .cia / .3ds
        │
        ▼
 zakuro.exe --recompile ──► 3dsrecomp: ARM code → C (186 files)
        │                         │
        │                         ▼
        │                   gcc / clang / zig → %APPDATA%\3dsrecomp\00040000001B9000.dll  (≈87 MB)
        ▼
 zakuro.exe game.cia ──► loads the DLL, runs the game's code as native x86-64,
                        emulates the 3DS's OS services, GPU (PICA200 → Vulkan) and DSP (sound)
```

Two programs by [fearkov](https://github.com/fearkov) do almost all of the work:

- **[3dsrecomp](https://github.com/fearkov/3dsrecomp)** is a static recompiler. It reads the game's
  ARM11 code, finds the functions, and writes each one out as C. A C compiler turns that into a
  normal Windows DLL. Code it couldn't find ahead of time (jumps through tables it couldn't follow,
  code made at runtime) falls back to an ARM interpreter.
- **[Zakuro](https://github.com/fearkov/zakuro)** is a high-level 3DS emulator written in Rust. It
  plays the part of the 3DS's operating system (file system, graphics, sound, buttons, saves),
  draws the PICA200 GPU's commands with Vulkan, and runs the recompiled DLL instead of
  interpreting ARM code.

This repo adds the glue that makes it one click, and checks that this game works.

## 2. Numbers (European version, `00040000001B9000`)

| | |
|---|---|
| Generated C | 186 files |
| Compile, 2 jobs at a time, 13.6 GB RAM PC | ≈18 minutes |
| Compiled DLL | ≈87 MB |
| Instructions still interpreted while playing | about 0.02% |
| Speed | the game's own 60 fps; without a window it runs about 11x faster than real time |

## 3. What the Zakuro patch adds

[`zakuro-patch/superstar-saga.patch`](zakuro-patch/superstar-saga.patch)
applies to Zakuro v0.2.33. This game needed no fixes inside the emulator: it ran correctly on
stock Zakuro. The patch adds:

- `zakuro.exe --recompile <game> [update] [--download-compiler]`: recompiles and exits, printing
  `progress <fraction> <what>` lines that the launcher and RecompLauncher show. It writes a
  `.built-with` stamp (Zakuro's version and the game file's size) next to the DLL, and skips the
  whole build when the stamp matches, so running it again costs nothing.
- `zakuro.exe --title-id <game>`: prints the game's title id. The launcher uses it to check the
  picked file is a readable, decrypted 3DS game before doing anything slow.
- Portable mode (`crates/zakuro/src/portable.rs`): when a folder named `portable` sits next to the
  exe, Zakuro points `APPDATA`, `LOCALAPPDATA`, `TEMP` and `TMP` at it before anything else starts,
  so Zakuro, 3dsrecomp and even the C compiler all write there.
- `zakuro_core::recompiled::library_path`: where the DLL for a title goes, there or not. The build
  also writes `recompiled.done` beside it, one name for every region, which RecompLauncher checks.
- `crates/zakuro/src/mlss.rs`, the one-screen remaster layout, on only for this game (its product
  code starts `CTR-P-BRM`, read from the game file, so every region works). Every 4 frames it looks
  at the bottom screen, 320 × 240, in 8 × 8 cells. A pixel is "backdrop" when it is black or one of
  the wooden board's browns (red over green over blue, the green at most about 3/5 of the red, dim
  seams included). A cell with 6 or more other pixels is part of a button; touching cells make one
  button. If more than 18% of the cells are buttons, or a piece is bigger than a button could be,
  or there are more than 6 pieces, the bottom screen is "busy" (a menu, the map) and both screens
  show. Otherwise the top screen shows alone, and each piece is cut out (the backdrop reached from
  its edges made see-through, kept 2 pixels off the button while searching so it cannot slip thru a
  gap in a greyed-out button's outline) and drawn over the top screen with egui, at the console's pixel size,
  the same gap from the nearest side and the same height as on the bottom screen. A change needs two
  looks in a row, so a one-frame flash doesn't flip the layout. A click on a drawn button sends a
  touch to the same spot of the real one. It never reads or writes the game's memory.
  Exploring, the touch screen has a strip along its foot: SAVE and MENU, gold, at fixed spots (x 8-87
  and 97-222, y 216-235), checked across their middle (lit or greyed out). With it, those two and the
  spot of MOVES / Mini Map (x 258-319, y 200-239) are cut out and drawn along the top screen's foot
  from the left, ending at x 288, clear of the hearts. Above the strip (y < 208) the usual rules run;
  when that's busy (the map, or the board of Bros. moves) all of it is cut out as one panel and drawn
  scaled (0.38, 0.5 or 0.66: the `map_size` setting, F3) just above SAVE, clicks scaled back. A panel
  that's at least 4/5 opaque is the map, so Off hides it; the board of moves (see-through) stays,
  small, since it's how moves are picked.
- `crates/zakuro/src/sonic.rs` comes along from the Sonic Generations port this patch grew from; it
  is on only for that game's title ids and does nothing here.
- `portable.txt` next to the exe makes the `portable` folder, for the remaster plan's convention.
- When RecompLauncher starts it (`RECOMPLAUNCHER_DATA` set), that folder is used the same way, ahead
  of portable mode, as RecompLauncher's guide asks: settings, saves, the recompiled game and the
  downloaded compiler all stay in the game's own `{data}` folder, temp files in `{data}/cache/temp`.
  The manifest shows Zakuro's main settings (resolution, screens, filter, smoother motion, texture
  packs, FPS) on the game's page in the launcher, and has a mods folder button.

These pieces come from the [Dream Team port](https://github.com/meandmydawgcoco-collab/dream-team-pc),
where they were written and tested first.

## 4. The launcher (`launcher/`)

`Play Superstar Saga.exe` is a small Rust program:

1. Finds the game: the file dragged onto it, or the one picked last time, or asks with a file
   picker. It runs `zakuro.exe --title-id` on it; an encrypted file gets a plain-English message
   about GodMode9 instead of a crash.
2. Recompiles once, without asking anything. It looks for gcc on PATH, then in
   `C:\msys64\ucrt64\bin`. With none, it passes `--download-compiler`, and Zakuro downloads the
   free Zig compiler into its own tools folder (the portable folder in portable mode). It remembers
   which game file the DLL was built from and only rebuilds for a different one.
3. Adds this game's settings to Zakuro's `settings.toml` once (`[per_game.00040000001B9000]`: 3x
   resolution, English, the one-screen remaster layout), and never touches
   them again, so changes made in Zakuro's menu stick.
4. Copies the save folder to `%APPDATA%\superstar-saga-pc\backups\<time>` and keeps the last 10.
5. Starts `zakuro.exe --fullscreen <game>`.

## 5. RecompLauncher

`recomplauncher.json` sits at the top of the release zip. Its `prepare` step runs
`zakuro.exe --recompile {input:game}` (with `--download-compiler` when the player ticks the Zig
option) and is done when `{config}/3dsrecomp/00040000001B9000.dll` exists. `start` runs
`zakuro.exe --fullscreen {input:game}`. Saves are listed so RecompLauncher can back them up.

## 6. Building on GitHub, not on your PC

[`.github/workflows/release.yml`](.github/workflows/release.yml) runs on every push:

1. **no-game-files**: fails the build if any file in the repo looks like a game file, a dump, a
   picture, a sound or a compiled program.
2. **windows**: downloads Zakuro v0.2.33, applies the patch, builds `zakuro.exe` and the launcher,
   packs the zip, then starts the packed `zakuro.exe` on a built-in test pattern (no game) to prove
   it runs, and checks the zip holds only `.exe`, `.json` and `.txt` files.
3. On a `v*` tag it puts the zip in a **draft** release to look over before publishing.

The game's own code is never compiled on GitHub: that needs the game, and the game never goes
there. Each player's PC does that one step for their own copy.

## 7. How it was playtested

- Zakuro's test harness (`examples/boot.rs`) can run without a window, press buttons and touch the
  screen on given frames (`ZAKURO_INPUT`), save and load the whole machine's state
  (`ZAKURO_SAVE_AT`, `ZAKURO_LOAD`), and write both screens out as pictures (`ZAKURO_DUMP_AT`).
  Without a window it runs about 11 times faster than real time.
- The story start was stepped through with scripted presses, then long stretches were played by a
  "random wanderer" (walk a direction for a second, press A and B now and then), with pictures every
  40 seconds of game time checked by eye and the log checked for errors.
- The one-screen layout's rules were checked against the saved bottom-screen pictures of every kind
  of screen seen (board, black scenes, menu, title), then in the real window with a mouse.
- The tools for this are kept outside the repo because their outputs are the game's content.

[docs/playtest.md](docs/playtest.md) lists what was played and what was seen.

## 8. Known gaps

- Only the European version has been played. The American and Japanese ones should work the same
  but haven't been tried.
- The one-screen layout decides by colour. A screen it hasn't seen may show both screens when one
  would do, or one when both would be better; **F2** always switches.
- Only Windows is built. Zakuro and 3dsrecomp run on Linux and macOS too; a build for them is
  future work.
- The 3D slider effect (stereoscopic 3D) isn't used; the game is shown in 2D.

## 9. File map

| Path | What |
|---|---|
| `launcher/src/main.rs` | the one-click launcher |
| `zakuro-patch/superstar-saga.patch` | changes to Zakuro v0.2.33 |
| `scripts/build-zakuro.ps1` | clone Zakuro, apply the patch, build |
| `scripts/make-release.ps1` | build everything and pack the zip |
| `recomplauncher.json` | RecompLauncher's install, setup and start steps |
| `.github/workflows/release.yml` | the GitHub build |
| `docs/playtest.md` | what was played |
| `docs/release-notes/` | per-version notes |
