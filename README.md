# VarIable Weather Everywhere

More weather, and more varied weather, for GTA VI (the Xbox Series build **1.0.2.1**) running on PC
under **larp** and its forks (LarpCity and others). One DLL dropped into larp's `mods` folder: no
launcher, no script hook, no mod menu.

On 1.0.2.1 the weather barely changes. The game picks each day's weather from a *season*, and the
season comes from the story chapter you've reached. Chapter 1 is a mostly clear winter, and on this
build the story never moves the season on, so most playthroughs see sun, sun and more sun.

This mod fixes that, without making you play further into the story:

* **Seasons, not tied to the chapter.** Every in-game day (configurable) it hands the game's own
  weather system a new season: winter, early or late spring, summer, or autumn, never the same
  twice in a row. The game then plays Rockstar's own day patterns for that season. This is what the
  VIper *Weather Fix* does, minus the chapter lock.
* **Dynamic weather on top.** In free roam it also makes changes of its own, using a weather graph:
  fair → clouds → overcast → showers → rain → thunder → storm, and back again. Each change blends
  smoothly over a minute or so and is held until the next one. How often it changes, and how stormy
  it gets, is set by `variance`.
* **Story missions are left alone.** When a story mission starts, it hands the weather back to the
  game so the mission plays with its own weather. It takes over again about 20 seconds after the
  mission ends. Loading screens, fades and character switches pause it without undoing anything.

## Install

1. Copy `VarIableWeather.dll` and `VarIableWeather.ini` into larp's `mods` folder. That is the
   folder beside `bin`, `series-x.cmd` and `options.ini` (create it if it isn't there). larp loads
   every DLL in it at start.
2. Start the game as usual.

To uninstall, delete the two files. Your saves keep whatever season they were last on.

`VarIableWeather.log`, written next to the DLL, says what the mod found and everything it changes.
Look there first if something seems off.

## Settings (`VarIableWeather.ini`)

| Setting | Default | |
|---|---|---|
| `enabled` | `1` | `0` turns the whole mod off. |
| `dynamic` | `1` | The mod's own weather changes. `0` = seasons only. |
| `variance` | `high` | `low` (every 20–40 min, mostly fair), `medium` (10–20 min), `high` (5–12 min, rain and storms often), `extreme` (2–6 min, can jump straight to anything). |
| `hurricanes` | `1` | A rare hurricane at `high` and `extreme`. |
| `seasons` | `1` | A new season every `season_days` in-game days. |
| `season_days` | `1` | In-game days between new seasons. |
| `dev` | `0` | Development mode (below). |

## Development mode

Set `dev = 1` to see it working straight away instead of waiting:

* The weather changes every 40–80 seconds, with quick 10–15 second blends. `fast = 0` keeps
  the normal pace.
* A new season every `season_seconds` (180 by default).
* Keys (they work only while the game window is in front, and beep when pressed):

  | Key | |
  |---|---|
  | Page Up | Change the weather now |
  | Page Down | Blend to a storm now (`storm =` sets which weather) |
  | Home | New season now |
  | End | Dynamic weather off / on (off = the game's own weather) |
  | Delete | Write a status line to the log |

* The log records the game's weather whenever it changes, plus a status line every 30 seconds.

Set `dev = 0` again for normal play.

## How it works

larp loads the DLL before the game starts. A thread waits for larp to map the game's image, then:

1. **Binds the game's own script commands by their IDs.** Every command handler starts with a
   check whose cold path stores the command's 64-bit ID, so reading that back maps IDs to handlers
   without any address table. This is ViceHook's method: on 1.0.2.1 it binds 6,820 of 6,829.
2. **Checks the engine sites it reads, byte for byte.** These are the weather type table, the held
   weather, the script thread table and the season table, from VIper's verified layout for
   1.0.2.1. The globals are computed from the checked instructions themselves. Anything that
   doesn't match is left alone, and the feature that needs it switches off.
3. **Detours `PLAYER_PED_ID`.** Nearly every game script calls it every frame, so about 30 times a
   second the mod runs on a game script thread, where the script commands may be called.

Weather changes go through the game's own commands, each of which takes the game's weather lock:

* A blend is driven step by step with `SET_CURR_WEATHER_STATE`. Both weathers are checked against
  the game's type table first, because the game stores their indices unchecked.
* The result is held with `SET_WEATHER_TYPE(now, hold)`.
* The weather is handed back with `CLEAR_WEATHER_TYPE_PERSIST`, which blends back to the natural
  cycle.

Seasons use `SET_SEASON_AND_CYCLE`, the command the game's own season script uses, with the
(season, cycle) pairs it uses for chapters 1 to 5. Story missions are recognised by their
controller script being in the script thread table.

Every call into the game is wrapped in structured exception handling (`src/guard.c`). A command
that faults is logged instead of crashing the game, and after 20 faults the mod stops itself.

The weather logic in `src/brain.rs` makes no game calls, so it is unit-tested: `cargo test`.
`examples/offline_check.rs` runs the binding and site checks against a `game_scarlett_master.exe`
on disk without starting it.

## Build

```powershell
cargo test --release
cargo build --release          # target\release\VarIableWeather.dll
powershell -ExecutionPolicy Bypass -File scripts\package.ps1   # dist\ with the files to copy
cargo run --release --example offline_check -- "G:\GTA6.Xbox.v1.0.2.1\game_scarlett_master.exe"
```

This needs Rust (MSVC toolchain) and the Visual Studio C++ build tools (for MinHook and
`guard.c`).

## Credits

* **VIper community Weather Fix** (GPL-3.0-or-later, github.com/viper-mods/mod-weather-fix): the
  seasons approach, and the chapter season table it credits to the PS5 VI-Patch "Weather fix"
  authors (ZiZc3, TaPiOn-, idarius). Its former v0.1 weather graph is the base of `brain.rs`, and
  its notes on how 1.0.2.1 hands blends back to the cycle shaped how blends are driven here.
* **VIper** (GPL-3.0-or-later, github.com/viper-community/viper): the verified 1.0.2.1 layout
  (engine sites, the weather and script thread tables, the mission controller's script hash) and
  the command signatures.
* **ViceHook** by Ethan Aldrich (MIT, github.com/0x000NULL/vicehook): finding the image under the
  layer, binding commands by their IDs, and ticking from `PLAYER_PED_ID`.
* **MinHook** by Tsuda Kageyu (BSD-2-Clause), via the `minhook` crate (MIT).

## Licence

GPL-3.0-or-later (see `LICENSE`), as the VIper work it builds on.

Offline story mode only. This contains no game files or game code.
