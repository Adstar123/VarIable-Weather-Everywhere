//! What a hotkey did, in one line for the player (a PengVIn toast) and for the log: pure text, so
//! every message is tested on the host.

use crate::brain::{self, Act, Kind, Look, SpellKind};

fn say(text: impl std::fmt::Display) -> String {
    format!("VarIable Weather: {text}")
}

/// A weather key that changed something: `act` is the engine's answer, `spell` the spell it is in
/// now, and `fresh` whether the key started that spell. `None`: nothing changed.
pub fn changed(act: Act, spell: Option<SpellKind>, fresh: bool) -> Option<String> {
    let lead = match spell {
        Some(SpellKind::Mixed) if fresh => "Unsettled: ",
        Some(SpellKind::StormSystem) if fresh => "Storm: ",
        _ => "",
    };
    match act {
        Act::Step { to, len_ms, .. } => {
            let secs = (len_ms + 500) / 1000;
            if lead.is_empty() {
                Some(say(format_args!("blending to {} ({secs}s)", to.name())))
            } else {
                Some(say(format_args!("{lead}{} ({secs}s)", to.name())))
            }
        }
        Act::Hold(k) => Some(say(format_args!("{lead}now {}", k.name()))),
        Act::Fair { .. } => Some(say("fair weather (title's own)")),
        Act::Nothing | Act::Release => None,
    }
}

/// Why a weather key did nothing. Off comes first: nothing else matters then.
pub fn blocked_reason(on: bool, l: &Look) -> &'static str {
    if !on {
        "the mod is switched off"
    } else if l.busy {
        "a mission has the weather"
    } else if l.quiet {
        "the screen is loading or faded"
    } else {
        "no such weather available here"
    }
}

pub fn blocked(reason: &str) -> String {
    say(reason)
}

pub fn toggled(on: bool) -> String {
    say(if on { "ON" } else { "OFF (manual weather allowed)" })
}

/// The status key: the spell and the weather in it, or what the title shows when the mod's own
/// weather isn't the one playing. `manual`: a weather set by hand has its time.
pub fn status(on: bool, manual: bool, l: &Look, spell: Option<SpellKind>, current: Option<Kind>) -> String {
    let what = match spell {
        _ if !on => "off",
        _ if l.busy => "mission",
        _ if manual => "manual",
        Some(SpellKind::Fair) => "fair",
        Some(SpellKind::Mixed) => "unsettled",
        Some(SpellKind::StormSystem) => "storm system",
        None => "starting",
    };
    let shown = || Kind::from_hash(l.shown()).map_or_else(|| brain::hash_name(l.shown()), |k| k.name().into());
    let weather = match current {
        Some(k) if on && !l.busy && !manual && spell != Some(SpellKind::Fair) => k.name().into(),
        _ => shown(),
    };
    say(format_args!("{what} / {weather} (logged)"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brain::Holder;

    fn look() -> Look {
        Look {
            now_ms: 0,
            clock_min: 0,
            busy: false,
            quiet: false,
            from: Kind::Clear.hash(),
            to: Kind::Clear.hash(),
            blend: 0.0,
            holder: Holder::Nobody,
            persist: None,
            hour: 12,
        }
    }

    fn step(to: Kind, len_ms: u64) -> Act {
        Act::Step { from: Kind::Clear.hash(), to, t: 0.0, len_ms }
    }

    #[test]
    fn a_change_names_the_weather_and_how_long_it_blends() {
        let s = |k, fresh| changed(step(Kind::Overcast, 61_700), Some(k), fresh).unwrap();
        assert_eq!(s(SpellKind::Mixed, false), "VarIable Weather: blending to Overcast (62s)");
        assert_eq!(s(SpellKind::StormSystem, false), "VarIable Weather: blending to Overcast (62s)");
        assert_eq!(s(SpellKind::Mixed, true), "VarIable Weather: Unsettled: Overcast (62s)");
        let storm = changed(step(Kind::TropicalStorm, 45_000), Some(SpellKind::StormSystem), true).unwrap();
        assert_eq!(storm, "VarIable Weather: Storm: Tropical storm (45s)");
        assert!(storm.is_ascii() && storm.len() <= 54);
        let dark = changed(step(Kind::DarkOvercast, 61_700), Some(SpellKind::Mixed), true).unwrap();
        assert_eq!(dark, "VarIable Weather: Unsettled: Dark overcast (62s)");
        assert!(dark.is_ascii() && dark.len() <= 54);
        assert_eq!(changed(Act::Hold(Kind::Rain), Some(SpellKind::Mixed), false).unwrap(), "VarIable Weather: now Rain");
    }

    #[test]
    fn fair_weather_is_the_titles_own() {
        for release in [false, true] {
            assert_eq!(
                changed(Act::Fair { release }, Some(SpellKind::Fair), true).unwrap(),
                "VarIable Weather: fair weather (title's own)"
            );
        }
        assert_eq!(changed(Act::Nothing, Some(SpellKind::Mixed), false), None);
    }

    #[test]
    fn a_key_that_did_nothing_says_why() {
        let say = |on, busy, quiet| blocked(blocked_reason(on, &Look { busy, quiet, ..look() }));
        assert_eq!(say(false, false, false), "VarIable Weather: the mod is switched off");
        assert_eq!(say(false, true, true), "VarIable Weather: the mod is switched off");
        assert_eq!(say(true, true, false), "VarIable Weather: a mission has the weather");
        assert_eq!(say(true, false, true), "VarIable Weather: the screen is loading or faded");
        assert_eq!(say(true, false, false), "VarIable Weather: no such weather available here");
    }

    #[test]
    fn the_toggle_says_which_way_it_went() {
        assert_eq!(toggled(true), "VarIable Weather: ON");
        assert_eq!(toggled(false), "VarIable Weather: OFF (manual weather allowed)");
    }

    #[test]
    fn the_status_names_the_spell_and_the_weather() {
        let l = look();
        assert_eq!(status(true, false, &l, Some(SpellKind::Mixed), Some(Kind::Rain)), "VarIable Weather: unsettled / Rain (logged)");
        assert_eq!(
            status(true, false, &l, Some(SpellKind::StormSystem), Some(Kind::Thunder)),
            "VarIable Weather: storm system / Thunder (logged)"
        );
        assert_eq!(status(true, false, &l, Some(SpellKind::Fair), None), "VarIable Weather: fair / Clear (logged)");
        assert_eq!(status(true, false, &l, None, None), "VarIable Weather: starting / Clear (logged)");
        // Off or in a mission, the weather is the title's, not the one the spell left off at.
        assert_eq!(status(false, false, &l, Some(SpellKind::Mixed), Some(Kind::Rain)), "VarIable Weather: off / Clear (logged)");
        let m = Look { busy: true, ..l };
        assert_eq!(status(true, false, &m, Some(SpellKind::Mixed), Some(Kind::Rain)), "VarIable Weather: mission / Clear (logged)");
        // So it is while a weather set by hand has its time.
        assert_eq!(status(true, true, &l, Some(SpellKind::Mixed), Some(Kind::Rain)), "VarIable Weather: manual / Clear (logged)");
        // A type of the title's own, by its data name.
        let haze = brain::joaat("am_haze");
        let l = Look { from: haze, to: haze, ..l };
        assert_eq!(status(true, false, &l, Some(SpellKind::Fair), None), "VarIable Weather: fair / am_haze (logged)");
    }
}
