# VarIable Weather Everywhere

![A forced hurricane: flooded street, debris in the wind, dark storm sky](docs/hurricane.jpg)

More weather, and more varied weather, for a game running on PC
under **larp** and its forks (LarpCity and others). One DLL dropped into larp's `mods` folder: no
launcher, no script hook, no mod menu. On Linux it is a native `.so` for **PengVIn**.

On the games version the weather barely changes. The game picks each day's weather from a *season*, and the
season comes from the story chapter you've reached. Chapter 1 is a mostly clear winter, and on this
build the story never moves the season on, so most playthroughs see sun, sun and more sun.

This mod fixes that, without making you play further into the story. The weather comes in
**spells**, timed in minutes of play:

* **Fair spells** take about 40% of the time (`fair_share`), leaned by the season under
  `climate = florida` (see below). The mod lets go completely and the game plays its own weather
  for the chapter you've reached (in chapter 1, mostly sun and clear skies), as before.
* **Unsettled spells** take the rest. This is the mod's own weather, never plain sun. Within a
  spell it moves around freely, not in a line: clouds → overcast → thunder → rain → storm → rain →
  overcast → storm... Nearby changes are likelier, but anything can follow anything. Some
  unsettled spells are **storm systems** that stay on the stormy end (rain, heavy rain, thunder,
  thunderstorms, tropical storms, a hurricane).
* **The weather follows the Florida year.** With `climate = florida` (the default) the weather
  changes with the season of the chapter you are on: winter is the dry season, spring is bright,
  summer is the wet season with afternoon thunderstorms, autumn is the hurricane season. It uses
  the game's own weather types for each season. See [The Florida year](#the-florida-year-climate--florida).
* A spell lasts **10 to 90 minutes of play** (about 35 on average). Within an unsettled spell a
  weather usually lasts 4 to 12 minutes (`variance = high`), now and then up to about 45, storms
  most of all. A fair spell is always followed by an unsettled one, and one stretch of rain and
  storms never outlasts about an hour and a half.
* **The weather carries on.** Loading a save, a mission setting the time, or quitting and
  restarting the game doesn't start it over: it picks up where it was (`VarIableWeather.state`,
  next to the DLL, remembers it). When you load in, the weather is there straight away instead
  of building up from clear skies. The very first time, it starts partway through a spell, so
  you may load straight into a storm.
* Every change is a transition the game runs itself, over a minute or so, and the result is held
  just before it ends, so nothing snaps (only loading in is instant). Thunder and storms add
  lightning flashes now and then.
* **Rain that falls.** Under larp most of the game's rain weathers bring the clouds but no rain,
  because the precipitation presets they point at are dry. The mod gives each of them the game's
  own rainy preset of its kind (drizzle, rain, shower, thunderstorm, hurricane), so rain weather
  rains, the game's own rain in fair spells included (`rain_fix`).
* **Missions are left alone.** When a mission starts, the mod hands the weather back so the
  mission plays with its own weather. It takes over again about 20 seconds after the
  mission ends. Loading screens, fades and character switches pause it without undoing anything.

The game's weather drifts across the map: after a change, the new clouds and rain form nearby and
roll over you within a couple of real minutes, so each weather lasts long enough for its clouds
to arrive. Before the rain fix, a tour of the rain and storm types (development mode, `tour = 1`)
found that only the tropical storm and the hurricane put real rain on the player: rain, heavy
rain and thunder brought clouds and nothing else.

### The Florida year (`climate = florida`)

The game already names a weather type for each season: its `am_*` types for winter (the plain
ones), `am_*_sp` for spring, `am_*_su` for summer and `am_*_au` for autumn. Those types already
tell southern Florida's year, and the mod follows them: with `climate = florida` (the default)
the weather depends on the season of the chapter the save has reached.

* **Winter (chapter 1) is the dry season.** Mostly fair: `fair_share` +28 points, up to 95.
  Unsettled spells are cold-front weather: clouds, overcast, drizzle, rain, heavy rain, showers,
  and mist and fog in the morning; thunder only now and then, and the very rare off-season
  tropical storm.
* **Spring (chapters 2 and 3) is bright and breezy.** Early spring +22 points of fair weather,
  late spring +12. Showers, mixed showers, sun showers, rain, heavy rain and dawn fog; the game
  has no spring thunder type at all, so there is none here. Late spring is the wetter of the two,
  with more afternoon showers and heavy rain in its storm systems.
* **Summer (chapter 4) is the wet season.** +5 points. Heat haze, sun showers, mixed showers,
  heavy rain, thunderstorms and tropical storms. Thunder builds through the afternoon: from 13:00
  to 19:00 it is more than four times likelier than at eight in the morning, and the night is
  quiet. The game has no summer fog or hurricane type, so summer has neither.
* **Autumn (chapter 5) is the hurricane season.** No fair-weather bonus, and the most storm
  systems (130% of the variance's share, at most 60%). Hurricanes come with its storm systems
  (when `hurricanes = 1`), with tropical storms, thunderstorms, thunder and lightning, and fog
  and mist are back in the small hours.

The season also scales how often storm systems come (winter 35% of what `variance` says, early
spring 45%, late spring 60%, summer 90%, autumn 130%) and how long a weather lasts (winter's
fronts linger, 115%; summer's showers pass quicker, 90%). A season only draws weathers the game
has a type for in it, and every change uses that season's type (`am_rain_su` in summer, and so
on): the clouds, the light and the rain are the season's own. A storm system in autumn can turn
into a hurricane; in winter it stays a front. Set `climate = off` for one set of weather all
year, as before.

Over 600 simulated in-game days of play at `variance = high` and `fair_share = 40` (`cargo run
--release --example simulate -- high 480 42 40 all`), the mod's own rain and storms (drizzle to
hurricane) take: winter 10% of the time, early spring 24%, late spring 33%, summer 36%, autumn
41%; fair spells take 70%, 63%, 51%, 45% and 39%. In summer, thunderstorms, thunder and lightning
and thunder make up 12% and tropical storms 4%; winter's rain is mostly drizzle, rain and
showers. Hurricanes take 0.9% of autumn. With `climate = off` the time comes out as before: fair
40%, overcast 10%, dark overcast 8%, rain 8%, clouds 7%, showers 6%, thunder 6%, drizzle 5%,
thunderstorms 5%, tropical storms 2%, mist and fog 4%, hurricanes 0.4% (the mod's own rain and
storms about a third of the time; with `fair_share = 0`, about two thirds).

## Install

1. Copy `VarIableWeather.dll` and `VarIableWeather.ini` into larp's `mods` folder. That is the
   folder beside `bin`, `series-x.cmd` and `options.ini` (create it if it isn't there). larp loads
   every DLL in it at start.
2. Start the game as usual.

To uninstall, delete `VarIableWeather.dll`, `VarIableWeather.ini` and `VarIableWeather.state`.
Your saves keep whatever season they were last on. To start the weather afresh, delete
`VarIableWeather.state` alone.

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

### Under larp-more-better

The mods folder is the usual one, beside `bin` and `options.ini`. **Turn off its built-in weather
fix**: it is the same one as VODKA's Weather Fix and lets go of held weather after two minutes.
`weather_fix = off` in `options.ini` (Weather correction in its Desktop Launcher) does it, but its
presets turn it back on, so the sure way is this line in `env.ini`, beside `options.ini` (create
the file if it isn't there):

```
LARP_WEATHER_FIX = 0
```

### Under PengVIn (Linux)

This needs a PengVIn with native mods.

1. Unpack `VarIableWeather-<version>-pengvin.zip` and copy the `VarIableWeather` folder (`libVarIableWeather.so`, `mod.toml` and
   `VarIableWeather.ini`) into your mods folder.
2. Turn the mod on in **PengVIn Launcher → Mods** (new mods start off), then start the game.

The settings are in the `VarIableWeather.ini` in that folder. The log is in `.pengvin/logs/` in the
mods folder, and `VarIableWeather.state` in `.pengvin/data/`, so it stays when you replace the mod's
folder. The development keys show a short message instead of a beep.

## Settings (`VarIableWeather.ini`)

| Setting | Default | |
|---|---|---|
| `enabled` | `1` | `0` turns the whole mod off. |
| `fair_share` | `40` | Percent of the time in fair spells (the game's own weather for your chapter). With `climate = florida` the season leans it: winter +28 points, early spring +22, late spring +12, summer +5, autumn as set (0 and 100 stay as they are). |
| `climate` | `florida` | `florida`: the weather follows the season of the chapter you are on (winter, spring, summer, autumn: see above). `off`: one set of weather all year, as before. |
| `spell_minutes_min` / `spell_minutes_max` | `10` / `90` | How long a spell lasts, in real minutes of play. |
| `variance` | `high` | How restless unsettled spells are: `low` (each weather lasts 6–16 minutes, few storm systems), `medium` (5–14), `high` (4–12, storm systems often), `extreme` (3–8, storm systems half the time). With `climate = florida` the season scales how often storm systems come (winter 35% of that, early spring 45%, late spring 60%, summer 90%, autumn 130%, at most 60%). |
| `hurricanes` | `1` | Hurricanes in storm systems. With `climate = florida`: autumn's storm systems (and very rarely winter's); the game has no summer or spring hurricane type. |
| `rain_fix` | `1` | Rain weathers whose precipitation preset is dry get the game's own rainy one, so the rain falls. Story missions keep the game's presets. |
| `force` | `none` | One weather all the time instead of the spells, e.g. `Thunderstorm`. The season must have it too (with `climate = florida`: no `Hurricane` in summer, no `Sun shower` in winter). |
| `dev` | `0` | Development mode (below). |

## Development mode

Set `dev = 1` to see it working straight away:

* With `fast = 1`, the mod's timing runs twice as fast, and blends take 20–30 seconds.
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

Under PengVIn the mod host does most of this: it says where the game is, looks script commands up by
ID, and calls the mod every frame on the game's script thread, so there is no detour. The engine
sites are checked the same way. `src/os/` holds what differs between the two.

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

Spells are timed on the mod's own clock: play time from the game timer, counted only in the world
(not in menus, on loading screens or while paused) and saved with the spell and weather to
`VarIableWeather.state`. The game's own date and clock aren't used for timing, because they jump
whenever a save, a checkpoint or a mission sets them, and run at different speeds through the
day. A fair spell lets go and,
with `SET_SEASON_AND_CYCLE` (the command the game's own season script uses), keeps the game on the
season of the chapter the save has reached (from the game's story flags, read with the read-only
`IS_STORY_FLAG_SET`), as the game's own season script would. Story missions are
recognised by their controller script being in the script thread table, and missions without
it by the game's mission flag (`GET_MISSION_FLAG`, the flag missions set with `SET_MISSION_FLAG`
while they run). The flag counts only once it has been seen off in the session, and not for
more than an hour on end, since only scripts clear it.

Every call into the game is wrapped in structured exception handling (`src/guard.c`), or under
PengVIn made through its guarded calls. A command
that faults is logged instead of crashing the game, and after 20 faults the mod stops itself.

The weather logic in `src/brain.rs` makes no game calls, so it is unit-tested: `cargo test`.
`examples/simulate.rs` shows a timeline and the time shares over any number of hours of play
(`cargo run --release --example simulate -- [variance] [hours] [seed] [fair_share] [season|all] [florida|off]`).
`examples/offline_check.rs` runs the binding and site checks against a `game_scarlett_master.exe`
on disk without starting it.

Under `climate = florida` the runtime reads the season the game is on (after putting it on the
chapter's season in a fair spell) and looks up the game's weather type for each of the mod's
weathers in that season: `am_rain_sp` in spring, `am_rain_su` in summer, `am_rain_au` in autumn,
the plain `am_rain` in winter (`kind_hash` in `src/brain.rs`). All changes use the season's type,
and the weathers a season has no type for are left out of its spells. When the season changes (a
chapter is reached), the weathers on offer and the weights follow: a weather the new season has no
type for is dropped, and the next spell starts in the new season.

## Build

```powershell
cargo test --release
cargo build --release          # target\release\VarIableWeather.dll
powershell -ExecutionPolicy Bypass -File scripts\package.ps1   # dist\ with the files to copy
cargo run --release --example offline_check -- "G:\game_scarlett_master.exe"
```

This needs Rust (MSVC toolchain) and the Visual Studio C++ build tools (for MinHook and
`guard.c`).

On Linux it needs only Rust. `scripts/package.sh` tests, builds `target/release/libVarIableWeather.so`
and puts the folder to copy in `dist/`. `.github/workflows/pengvin.yml` does the same for each
published release and adds the ZIP to it.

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
