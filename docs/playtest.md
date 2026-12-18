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
| 8 | Late game (a player's finished save, level 99, Beanbean Castle Town): the map and the board of all 10 Bros. moves on the touch screen | Both shown over the top screen; clicking Hammer picked it (the action icon changed), clicking Mini Map and MOVES switched between them; F3 cycled Medium, Large, Off, Small; 60 fps |
| 9 | Shop (Castle Town) | Both screens shown, as they should be |

Over 110,000 frames (about 30 minutes of game time) were run without a crash.

If you find a problem, please [open an issue](https://github.com/meandmydawgcoco-collab/superstar-saga-pc/issues).
