# Remaster plan: what's in, what's being worked on

The remaster plan for this port lists many fixes and extras. This page says where each one stands,
honestly. "Works" means it was built and checked running the real game; nothing is listed as working
that wasn't.

## Works now

| Feature | How | Key / setting |
|---|---|---|
| One-click setup | `Play Superstar Saga.exe`: pick your game once, it recompiles itself, no questions; downloads the free Zig compiler when the PC has none | — |
| One-screen remaster layout (the default) | while exploring, in battles and in story scenes the top screen shows alone; the bottom screen's buttons (Jump and the other Bros. actions, SAVE, MENU, the R ▶▶ scene skip, GUIDE) are cut out of the wooden board and drawn over the top screen, in the same corner; the map and the board of Bros. moves (Spin, High, Jump, Hammer, Thunder, Fire...) show as a panel at the bottom left, every move clickable, with SAVE, MENU and MOVES / Mini Map along the foot; the menu, shops and anything else that fills the touch screen bring both screens back by themselves | **F2** or the Screens setting |
| Map size | the map over the top screen: Small, Medium (default), Large or Off (the board of moves still shows, small) | **F3**, Zakuro's menu, RecompLauncher |
| Buttons at the top right | every button and the map together in the top right corner, instead of each in its own | Zakuro's menu, RecompLauncher |
| Battles on one screen | the brothers' stat cards don't bring the second screen back, only what you pick from does (an attack's how-to, items); Assistance and GUIDE sit small at the top right | — |
| Clickable buttons on the top screen | clicking a button drawn over the top screen touches the real one on the bottom screen | mouse |
| Screen layouts | one screen (remaster), top over bottom, side by side, big top + small bottom, top only, bottom only | **F2** or F9 cycles, F10 swaps |
| Internal resolution 1x-8x | the picture drawn at a multiple of the 3DS's resolution (3x by default) | Esc menu |
| Smooth / Sharp / Pixels filters | how the picture is scaled | Esc menu |
| HD texture packs | Citra / Azahar packs, from `%APPDATA%\zakuro\mods\<title id>\textures` | Esc menu |
| Mods folder over the game's files | files in `mods\<title id>\romfs` replace the game's own, without touching your dump | — |
| Rolling save backups | the launcher copies your save to `backups\` before each start, keeps the last 10 | — |
| Save states | 9 slots | F5 / F8, Esc menu |
| Portable mode | a `portable` folder or a `portable.txt` file next to the exe keeps everything beside it | — |
| Fast forward (also for long scenes and Minion Quest battles) | hold to run faster | Tab, or a controller's right trigger |
| Key and controller remapping | every 3DS button | Esc menu |
| FPS counter | | Esc menu |
| Fullscreen | | F11 |
| Every region | the game is recognised by its product code (`CTR-P-BRM…`), read from your file, so the American and Japanese games get the same layout | — |
| No game files anywhere | the repo and the release are checked for game files on every build | — |

## Being worked on (game code has to be found and changed first)

These change how the game itself behaves, so the part of the game's code that does each thing has
to be found by reverse engineering first, then hooked. Each is added to the table above only once it
works in the game.

| Feature | What it needs |
|---|---|
| Your own soundtrack (`music/`, e.g. the GBA original) | find the music stream ids and swap the stream for a decoded file |
| Instant text, cutscene skip everywhere | find the message box's text speed and the scene player |
| Battle speed and XP multipliers for Minion Quest | find the Minion Quest battle timer and the XP award |
| Action command timing leniency | find the timing windows of jumps, hammers and counters |
| Hold instead of mash, one-button Bros. Attacks | find the Bros. Attack input checks |
| Enemy HP and damage multipliers, hard preset | find the enemy stat loader |
| Jukebox unlocked from the start | find its unlock flag |
| Bros. action quick swap on a key | find how the touch screen's action button changes the action |
| Colour grading presets, colourblind filters | new shader passes in the presenter |
| Separate window for each screen (two monitors) | a second window in Zakuro |
| Crash minidumps (.dmp) | Zakuro already writes a crash report; .dmp files are to come |
| Checkpoint save import/export | save file tools |
