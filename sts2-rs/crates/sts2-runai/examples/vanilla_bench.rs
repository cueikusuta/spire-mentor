use std::env;
use std::time::Instant;
use sts2_core::potions::CharacterId;
use sts2_core::{GameMode, GameVersion};
use sts2_runai::arena::{run_panel, Act1Choice, CellSpec, CombatBudgetKind, PolicyKind};

fn bench_char(
    name: &str,
    ch: CharacterId,
    ascension: u8,
    n: i32,
    policy: PolicyKind,
    sims: Option<u32>,
    boss_sims: Option<u32>,
) {
    let t0 = Instant::now();
    let cells: Vec<CellSpec> = (1..=n)
        .map(|seed| CellSpec {
            seed,
            character: ch,
            ascension,
            policy,
            combat: CombatBudgetKind::EvalStrong,
            sims_override: sims,
            boss_sims_override: boss_sims,
            max_steps: 4000,
            livelock_stall_limit: 200,
            act1: Act1Choice::Roll,
            game_version: GameVersion::default(),
            game_mode: GameMode::Standard,
            audit: false,
            ablate: None,
        })
        .collect();
    let results = run_panel(&cells, 0);
    let rows: Vec<_> = results.into_iter().map(|(r, _)| r).collect();
    let completed = rows
        .iter()
        .filter(|r| r.outcome == "won" || r.outcome == "lost")
        .count();
    let wins = rows.iter().filter(|r| r.won).count();
    let act1_pass = rows.iter().filter(|r| r.won || r.act_index >= 1).count();
    let act2_pass = rows.iter().filter(|r| r.won || r.act_index >= 2).count();
    let avg_relics =
        rows.iter().map(|r| r.final_relics as f64).sum::<f64>() / rows.len().max(1) as f64;
    let avg_hp_won = if wins > 0 {
        rows.iter()
            .filter(|r| r.won)
            .map(|r| r.final_hp as f64)
            .sum::<f64>()
            / wins as f64
    } else {
        0.0
    };
    println!(
        "[{name} A{ascension} {:?} sims={:?}/{:?}] n={n} elapsed={:.1}s | completed={completed} won={wins} ({:.1}%) | Act1={:.1}% Act2={:.1}% | relics={:.1} won_hp={:.1}",
        policy, sims, boss_sims,
        t0.elapsed().as_secs_f64(),
        100.0 * (wins as f64) / (completed.max(1) as f64),
        100.0 * (act1_pass as f64) / (rows.len().max(1) as f64),
        100.0 * (act2_pass as f64) / (rows.len().max(1) as f64),
        avg_relics,
        avg_hp_won,
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: i32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(16);
    let sims: u32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(500);
    let boss_sims: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1500);
    let asc: u8 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0);
    let tiered = args.get(5).map(|s| s == "tiered").unwrap_or(false);
    let pol = if tiered {
        PolicyKind::Tiered
    } else {
        PolicyKind::Heuristic
    };
    bench_char(
        "Ironclad",
        CharacterId::Ironclad,
        asc,
        n,
        pol,
        Some(sims),
        Some(boss_sims),
    );
    bench_char(
        "Silent",
        CharacterId::Silent,
        asc,
        n,
        pol,
        Some(sims),
        Some(boss_sims),
    );
    bench_char(
        "Defect",
        CharacterId::Defect,
        asc,
        n,
        pol,
        Some(sims),
        Some(boss_sims),
    );
}
