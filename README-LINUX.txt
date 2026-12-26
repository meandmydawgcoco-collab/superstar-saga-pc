Mario & Luigi: Superstar Saga + Bowser's Minions (3DS) on PC  --  Linux  --  BRING YOUR OWN GAME
================================================================================================

THIS BUILD IS NEW AND UNTESTED. It is built automatically and starts on a build machine, but nobody has played the
game on Linux with it yet. Please try it and tell us how it goes, good or bad:
  https://github.com/meandmydawgcoco-collab/superstar-saga-pc/issues
Attach zakuro.log (see "Where things are"). Never attach game files or save states.

This contains NO game files. You need your own decrypted copy of the game (.cia, .3ds, .cci or .cxi),
dumped from your own 3DS with GodMode9.

1. AppImage: let it run, then start it. In a file manager: right-click, Properties, allow running as a program. Or:
     chmod +x Play-Superstar-Saga-linux-x86_64.AppImage
     ./Play-Superstar-Saga-linux-x86_64.AppImage
   Or unpack the .tar.gz and start ./zakuro
   (64-bit PC, made on Ubuntu 22.04: it needs the ALSA sound library that desktop systems have.)
2. A graphics driver with Vulkan makes the 3D fast (mesa-vulkan-drivers for AMD and Intel).
3. Pick the folder your decrypted game is in and click the game.
4. Take "Recompile" when it's offered. It turns the game into code for your computer once, about 20 minutes, and the
   game runs much faster after. Without a C compiler (gcc or clang) it offers to download Zig, a free one.

Controls: a controller works like the 3DS's buttons.
  Keyboard: arrows = d-pad, X/Z = A/B, S/A = X/Y, Q/W = L/R,
            Enter = Start, Backspace = Select, mouse = 3DS touch screen
  Esc ........ Zakuro's menu (settings, controls, save states)
  F5 / F8 .... save state / load state
  Tab ........ fast forward (held)
  F2 ......... the menu: settings, buttons, save states (or hold the left stick in)
  F9 / F10 ... arrange the two screens
  F3 ......... map size over the top screen
  F11 ........ full screen on / off

Where things are (saves, backups, mods, zakuro.log)
  ~/.local/share/zakuro   (or in $XDG_DATA_HOME)
Portable mode: make a folder named "portable" next to the zakuro program (unpack the .tar.gz for this) and
everything stays in it.

Zakuro and 3dsrecomp are by fearkov (MIT, LICENSE-zakuro.txt).
Mario & Luigi: Superstar Saga + Bowser's Minions is (c) Nintendo. Not affiliated with Nintendo.
