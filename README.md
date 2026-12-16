# VarIable Weather Everywhere

![A forced hurricane: flooded street, debris in the wind, dark storm sky](docs/hurricane.jpg)

More weather, and more varied weather, for a game running on PC
under **larp** and its forks (LarpCity and others). One DLL dropped into larp's `mods` folder: no
launcher, no script hook, no mod menu.

On the games version the weather barely changes. The game picks each day's weather from a *season*, and the
season comes from the story chapter you've reached. Chapter 1 is a mostly clear winter, and on this
build the story never moves the season on, so most playthroughs see sun, sun and more sun.

This mod fixes that, without making you play further into the story. The weather comes in
**spells**, timed on the game's own clock:

* **Fair spells** take about 40% of the time (`fair_share`). The mod lets go completely and the
  game plays its own weather for the chapter you've reached (in chapter 1, mostly sun and clear
  skies), as before.
* **Unsettled spells** take the rest. This is the mod's own weather, never plain sun. Within a
  spell it moves around freely, not in a line: clouds → overcast → thunder → rain → storm → rain →
  overcast → storm... Nearby changes are likelier, but anything can follow anything. Some
  unsettled spells are **storm systems** that stay on the stormy end (rain, thunder,
  thunderstorms, tropical storms, a rare hurricane).
* A spell lasts **4 to 48 in-game hours** (about 19 on average). Within an unsettled spell a weather
  usually lasts an hour or a few, but sometimes half a day or more, storms most of all. So sun can
  last up to about two days, and so can a storm. A fair spell is always followed by an unsettled
  one, and one stretch of rain and storms never outlasts two days.
* Every change is a transition the game runs itself, over a minute or so, and the result is held
  just before it ends, so nothing snaps. Thunder and storms add lightning flashes now and then.
* **Rain that falls.** Under larp most of the game's rain weathers bring the clouds but no rain,
  because the precipitation presets they point at are dry. The mod gives each of them the game's
  own rainy preset of its kind (drizzle, rain, shower, thunderstorm, hurricane), so rain weather
  rains, the game's own rain in fair spells included (`rain_fix`).
* **Story missions are left alone.** When a story mission starts, the mod hands the weather back
  so the mission plays with its own weather. It takes over again about 20 seconds after the
  mission ends. Loading screens, fades and character switches pause it without undoing anything.

The game's weather drifts across the map: after a change, the new clouds and rain form nearby and
roll over you within a couple of real minutes, so each weather lasts long enough for its clouds
to arrive. Before the rain fix, a tour of the rain and storm types (development mode, `tour = 1`)
found that only the tropical storm and the hurricane put real rain on the player: rain, heavy
rain and thunder brought clouds and nothing else.

Over 3,000 simulated in-game days at `variance = high` (`cargo run --release --example simulate`),
the time comes out as: fair 40%, overcast 10%, rain 9%, dark overcast 8%, showers 7%, thunder 6%,
clouds 6%, thunderstorms 5.5%, drizzle 5%, mist and fog 3%, hurricanes 0.4%.

## Install

1. Copy `VarIableWeather.dll` and `VarIableWeather.ini` into larp's `mods` folder. That is the
   folder beside `bin`, `series-x.cmd` and `options.ini` (create it if it isn't there). larp loads
   every DLL in it at start.
2. Start the game as usual.

To uninstall, delete the two files. Your saves keep whatever season they were last on.

`VarIableWeather.log`, written next to the DLL, says what the mod found and everything it changes.
Look there first if something seems off.

### Under VODKA (untested, should work)

VODKA is a fork of the same larp code, so the mod should work the same way. This is a best guess
from VODKA's source: it hasn't been tested under VODKA yet. Two things differ:

* **The mods folder is beside `vodka.exe`**, not beside a `bin` folder: put both files in
  `<your VODKA folder>\mods` (create it if it isn't there). VODKA's launcher can also point at
  another mods folder (`LARP_MODS_DIR`); then use that one.
* **Leave VODKA's "Weather Fix" toggle off** (it is off by default). It runs its own weather
  progression and season sync, and its watchdog lets go of any held weather after two minutes in
  free roam, which ends each of this mod's weathers early. The two would pull the weather in
  different directions.
* **VODKA's "Rain Fix" toggle can stay on or off.** It repairs the same dry rain presets as this
  mod's `rain_fix`, and the two take turns without fighting: each leaves alone a weather that
  already rains. VODKA's also sets the falling rain straight from the current weather, so with it
  on, rain can start falling before the clouds have arrived.

Everything else is the same: the game image is named the same way, the script commands are found
the same way, and the settings file and `VarIableWeather.log` sit next to the DLL. If it works (or
doesn't) for you under VODKA, please open an issue with your `VarIableWeather.log`.

## Settings (`VarIableWeather.ini`)

| Setting | Default | |
|---|---|---|
| `enabled` | `1` | `0` turns the whole mod off. |
| `fair_share` | `40` | Percent of the time in fair spells (the game's own weather for your chapter). |
| `spell_hours_min` / `spell_hours_max` | `4` / `48` | How long a spell lasts, in in-game hours. |
| `variance` | `high` | How restless unsettled spells are: `low` (each weather lasts 3–8 h, few storm systems), `medium` (2.5–7 h), `high` (2–6 h, storm systems often), `extreme` (1.5–4 h, storm systems half the time). |
| `hurricanes` | `1` | A rare hurricane in storm systems. |
| `rain_fix` | `1` | Rain weathers whose precipitation preset is dry get the game's own rainy one, so the rain falls. Story missions keep the game's presets. |
| `force` | `none` | One weather all the time instead of the spells, e.g. `Thunderstorm`. |
| `dev` | `0` | Development mode (below). |

## Development mode

Set `dev = 1` to see it working straight away instead of waiting in-game hours:

* With `fast = 1`, the mod's timing runs on a fast clock: an in-game hour lasts 60 real seconds,
  so a typical spell lasts about 20 minutes. Blends take 20–30 seconds.
* Keys (they work only while the game window is in front, and beep when pressed):

  | Key | |
  |---|---|
  | Page Up | The next weather now (starts an unsettled spell if it was fair) |
  | Page Down | A storm system now (`storm =` sets which weather it starts with) |
  | Home | End the spell now (fair ↔ unsettled) |
  | End | The mod off / on (off = the game's own weather) |
  | Delete | Write a status line to the log |

* With `tour = 1`, it first runs a tour of the game's rain and storm types (`am_rain`,
  `am_thunder_storm`, `am_tropical_storm`...): each is held 45 s while the log measures the rain
  that reaches the camera (the weather engine's rain value LarpCity measured in #5574). Stay
  outside in free roam for its 14 minutes.
* The log records every spell and change, the rain at the camera, the game's weather whenever it changes, and a status
  line every 30 seconds.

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

* A change starts the game's own timed transition (`SET_WEATHER_TYPE` with blend and seconds),
  which the game's weather update runs even while a weather is held. The result is held with
  `SET_WEATHER_TYPE(now, hold)` just before the transition ends. Both weathers are checked against
  the game's type table first, because the game stores their indices unchecked.
* The weather is handed back with `CLEAR_WEATHER_TYPE_PERSIST`, which blends back to the natural
  cycle.

The rain fix reads the weather type table (0x38-byte records): a type names its kind at +0x30 and
its precipitation preset at +0x28, and the preset's `f32` at +0x18 is how hard it rains. Every
rainy type whose preset is dry is pointed at the preset of the base type that rains like it: rain
and thunder at rain's, heavy rain and thunderstorms at the thunderstorm's, showers at the
shower's, drizzle at the drizzle's, tropical storms at the hurricane's. Nothing changes unless
those base presets are found by name and rain. Each change is an atomic compare-and-swap, so a
value the game wrote is never overwritten, and story missions get the game's presets back.

Spells are timed in in-game minutes, from the game's date and clock. A fair spell lets go and,
with `SET_SEASON_AND_CYCLE` (the command the game's own season script uses), keeps the game on the
season of the chapter the save has reached (from the game's story flags, read with the read-only
`IS_STORY_FLAG_SET`), as the game's own season script would. Story missions are
recognised by their controller script being in the script thread table.

Every call into the game is wrapped in structured exception handling (`src/guard.c`). A command
that faults is logged instead of crashing the game, and after 20 faults the mod stops itself.

The weather logic in `src/brain.rs` makes no game calls, so it is unit-tested: `cargo test`.
`examples/simulate.rs` shows a timeline and the time shares over any number of in-game days.
`examples/offline_check.rs` runs the binding and site checks against a `game_scarlett_master.exe`
on disk without starting it.

## Build

```powershell
cargo test --release
cargo build --release          # target\release\VarIableWeather.dll
powershell -ExecutionPolicy Bypass -File scripts\package.ps1   # dist\ with the files to copy
cargo run --release --example offline_check -- "G:\game_scarlett_master.exe"
```

This needs Rust (MSVC toolchain) and the Visual Studio C++ build tools (for MinHook and
`guard.c`).

## Credits

* **VIper community Weather Fix** (GPL-3.0-or-later, github.com/viper-mods/mod-weather-fix): the
  season commands, and the chapter season table it credits to the authors of a PS5 "Weather fix" patch
  authors (ZiZc3, TaPiOn-, idarius). Its former v0.1 dynamic weather (mission handling, weather
  kinds), and its notes on how 1.0.2.1 hands blends back to the cycle, shaped how blends are
  driven and held here.
* **VIper** (GPL-3.0-or-later, github.com/viper-community/viper): the verified 1.0.2.1 layout
  (engine sites, the weather and script thread tables, the mission controller's script hash) and
  the command signatures.
* **ViceHook** by Ethan Aldrich (MIT, github.com/0x000NULL/vicehook): finding the image under the
  layer, binding commands by their IDs, and ticking from `PLAYER_PED_ID`.
* **Larp Universal Rain Fix** by KetcappDev (MIT, github.com/KetcappDev/Larp-Universal-Rain-Fix):
  why the rain weathers don't rain (their presets are dry), the type and preset layout, and which
  of the game's presets each rainy kind takes.
* **VODKA's Rain Fix** (GPL-3.0-or-later, github.com/skuza-oss/vodka, #2326 by @kGierek, from
  Enlil's fix): the kinds it covers, and giving the game's presets back in missions.
* **MinHook** by Tsuda Kageyu (BSD-2-Clause), via the `minhook` crate (MIT).

## Licence

GPL-3.0-or-later (see `LICENSE`), as the VIper work it builds on.

Offline story mode only. This contains no game files or game code.
