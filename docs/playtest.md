# Playtest

European game (`00040000001B9000`), Windows 11, recompiled with this repo's build. Played with
Zakuro's test harness (no window, scripted and random button presses, pictures of both screens
saved along the way) and in the normal window with a mouse.

| # | Part | Result |
|---|---|---|
| 1 | Boot, opening theatre scene, title screen, new game | All correct |
| 2 | Story intro in Peach's castle | Plays correctly, text right |
| 3 | Mario's house, Luigi and Toad | Plays correctly |
| 4 | First battle, against Bowser (tutorial) | Jumps, action commands and HP shown correctly |
| 5 | Castle courtyard, about 30 minutes of random wandering, talking and jumping | No crashes, no graphics faults, 0.02% of instructions interpreted |
| 6 | Field menu (MENU: Items, Gear, Status, Guide, Options) | Opens and shows correctly |
| 7 | One-screen layout: board with Jump, SAVE, MENU; black story scenes with R ▶▶ | Buttons shown over the top screen; clicking MENU opened the menu and both screens came back |

Over 110,000 frames (about 30 minutes of game time) were run without a crash.

If you find a problem, please [open an issue](https://github.com/meandmydawgcoco-collab/superstar-saga-pc/issues).
