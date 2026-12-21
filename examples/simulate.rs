//! Shows what the weather does over hours of play, without the game.
//!
//! `cargo run --release --example simulate -- [variance] [hours of play] [seed] [fair_share] [season] [climate]`
//!
//! `season`: winter (default), spring, springlate, summer, autumn, or all of them. `climate`:
//! florida (default: the season shapes the weather) or off (one set all year, as before).

use std::collections::HashMap;

use VarIableWeather::brain::{
    Climate, Engine, Holder, Kind, Look, SEASONS, Season, SeasonProfile, SpellKind, Tuning, Variance, WEATHER_MINUTES_PER_REAL_MINUTE, hash,
};

fn profile(s: &str) -> Option<SeasonProfile> {
    match s.to_ascii_lowercase().as_str() {
        "winter" | "1" => Some(SeasonProfile::Winter),
        "spring" | "2" | "earlyspring" => Some(SeasonProfile::SpringEarly),
        "springlate" | "3" | "late" => Some(SeasonProfile::SpringLate),
        "summer" | "4" => Some(SeasonProfile::Summer),
        "autumn" | "fall" | "5" => Some(SeasonProfile::Autumn),
        "classic" => Some(SeasonProfile::Classic),
        _ => None,
    }
}

/// The game's season for a profile.
fn season_of(p: SeasonProfile) -> Season {
    match p {
        SeasonProfile::Autumn => SEASONS[4],
        SeasonProfile::Summer => SEASONS[3],
        SeasonProfile::SpringLate => SEASONS[2],
        SeasonProfile::SpringEarly => SEASONS[1],
        _ => SEASONS[0],
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let variance = args.get(1).and_then(|v| Variance::parse(v)).unwrap_or(Variance::High);
    let play_hours: i64 = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(8);
    let seed: u64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(42);
    let fair: u64 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(40).min(100);
    let which = args.get(5).map(String::as_str).unwrap_or("winter").to_ascii_lowercase();
    let climate = match args.get(6).map(|c| c.to_ascii_lowercase()).as_deref() {
        Some("off") | Some("classic") => Climate::Off,
        _ => Climate::Florida,
    };
    let profiles: Vec<SeasonProfile> = if which == "all" {
        SeasonProfile::FLORIDA.to_vec()
    } else {
        vec![profile(&which).unwrap_or(SeasonProfile::Winter)]
    };
    for p in profiles {
        run(p, climate, variance, play_hours, fair, seed);
        println!();
    }
}

fn run(profile: SeasonProfile, climate: Climate, variance: Variance, play_hours: i64, fair: u64, seed: u64) {
    let per = WEATHER_MINUTES_PER_REAL_MINUTE as i64;
    let days = play_hours * 60 * per / 1440;
    let mut tuning = Tuning::new(variance, true, fair, (10 * per as u64, 90 * per as u64), false);
    tuning.climate = climate;
    let mut e = Engine::new(tuning, seed, Kind::ALL.to_vec());
    let season = season_of(profile);

    let start = 1_000_000i64;
    let (mut now, mut min) = (0u64, start);
    let mut shown: Option<(String, i64)> = None;
    let mut timeline: Vec<(i64, String, i64)> = Vec::new();
    let mut by: HashMap<String, i64> = HashMap::new();
    while min < start + days * 1440 {
        let holder = if e.held.is_some() { Holder::Us } else { Holder::Nobody };
        let l = Look {
            now_ms: now,
            clock_min: min,
            busy: false,
            quiet: false,
            from: hash::SUNNY,
            to: hash::SUNNY,
            blend: 0.0,
            holder,
            hour: ((min / 60) % 24) as u32,
            season,
        };
        e.tick(&l);
        if e.blend.is_some() {
            now += 200_000;
            e.tick(&Look { now_ms: now, ..l });
        }
        let spell = e.spell.unwrap();
        let label = match spell.kind {
            SpellKind::Fair => "Fair (the game's own weather for the chapter)".to_string(),
            k => format!("{} [{}]", e.current.map_or("-", |c| c.name()), if k == SpellKind::StormSystem { "storm system" } else { "unsettled" }),
        };
        *by.entry(match spell.kind {
            SpellKind::Fair => "fair".into(),
            _ => e.current.map_or("-".into(), |c| c.name().to_string()),
        })
        .or_insert(0) += 5;
        match &mut shown {
            Some((s, m)) if *s == label => *m += 5,
            _ => {
                if let Some((s, m)) = shown.take() {
                    timeline.push((min - m - start, s, m));
                }
                shown = Some((label, 5));
            }
        }
        min += 5;
        now += 1_000;
    }
    if let Some((s, m)) = shown {
        timeline.push((min - m - start, s, m));
    }

    match climate {
        Climate::Off => println!(
            "all year, climate off: variance {}, fair_share {fair}%, {} hours of play, seed {seed}\n",
            variance.name(),
            play_hours
        ),
        Climate::Florida => println!(
            "{}: variance {}, fair_share {fair} ({}% with the season's lean), {} hours of play, seed {seed}\n",
            profile.name(),
            variance.name(),
            profile.fair_share(fair),
            play_hours
        ),
    }
    if play_hours <= 24 {
        for (at, what, m) in &timeline {
            let r = at / per;
            println!("{:>2}h{:02}  {:>5.1} min  {what}", r / 60, r % 60, *m as f64 / per as f64);
        }
        println!();
    }
    let total: i64 = by.values().sum();
    let wet: i64 = by.iter().filter(|(k, _)| Kind::parse(k).is_some_and(|k| k.is_wet())).map(|(_, m)| m).sum();
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1));
    println!("share of the time:");
    for (k, m) in rows {
        println!("  {:<14} {:>5.1}%", k, m as f64 * 100.0 / total as f64);
    }
    println!("raining (drizzle to hurricane, the mod's own): {:.1}%", wet as f64 * 100.0 / total as f64);
}