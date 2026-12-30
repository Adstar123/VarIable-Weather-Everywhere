//! Shows what the weather does over hours of play, without the game.
//!
//! `cargo run --release --example simulate -- [variance] [hours of play] [seed] [fair_share]`

use std::collections::HashMap;

use VarIableWeather::brain::{Engine, Holder, Kind, Look, SpellKind, Tuning, Variance, WEATHER_MINUTES_PER_REAL_MINUTE, hash};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let variance = args.get(1).and_then(|v| Variance::parse(v)).unwrap_or(Variance::High);
    let play_hours: i64 = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(8);
    let per = WEATHER_MINUTES_PER_REAL_MINUTE as i64;
    let days = play_hours * 60 * per / 1440;
    let seed: u64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(42);
    let fair: u64 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(40).min(100);
    let mut e = Engine::new(Tuning::new(variance, true, fair, (10 * per as u64, 90 * per as u64), false), seed, Kind::ALL.to_vec());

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
            persist: None,
            hour: ((min / 60) % 24) as u32,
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

    println!("variance {}, fair_share {fair}, {play_hours} hours of play, seed {seed}\n", variance.name());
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
