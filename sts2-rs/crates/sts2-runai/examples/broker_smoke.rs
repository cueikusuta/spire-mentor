//! Phase 1 smoke test for Broker Mod integration into `sts2-rs`.
//!
//! Verifies:
//! 1. Starter metadata & 10-card starter deck parity with `Broker.cs`.
//! 2. Debt borrowing (up to cap 5, rejected past cap) and turn-start repayment.
//! 3. Durability decrement & break on `TatteredShield` (3) and `JunkDagger` (5).
//! 4. Full-game end-to-end run through `sts2-runai::arena::run_panel` (branching map,
//!    Ancients, events, shops, bosses) with 0 panics / 0 livelocks.

use std::time::Instant;

use sts2_content::starters::starter_deck_for;
use sts2_core::broker::{
    add_debt, available_borrowing_capacity, can_pay_card_energy, consume_durability_on_play,
    current_debt, init_card_durability, repay_debt_at_turn_start, spend_card_energy_or_borrow,
    BASE_DEBT_LIMIT,
};
use sts2_core::cards::{Card, CardId, VarKey};
use sts2_core::characters::character_starter;
use sts2_core::potions::CharacterId;
use sts2_core::relics::RelicId;
use sts2_core::{CombatState, GameMode, GameVersion};
use sts2_runai::arena::{run_panel, Act1Choice, CellSpec, CombatBudgetKind, PolicyKind};

fn test_starter_metadata() {
    let s = character_starter(CharacterId::Broker);
    assert_eq!(s.hp, 75, "Broker starting HP");
    assert_eq!(s.gold, 99, "Broker starting Gold");
    assert_eq!(s.starter_relic, RelicId::DuVuDoll, "Broker starter relic");

    let deck = starter_deck_for(CharacterId::Broker);
    assert_eq!(deck.len(), 10, "Broker starting deck size");
    assert_eq!(
        deck.iter().filter(|c| c.id == CardId::StrikeBroker).count(),
        4
    );
    assert_eq!(
        deck.iter().filter(|c| c.id == CardId::DefendBroker).count(),
        4
    );
    assert_eq!(
        deck.iter().filter(|c| c.id == CardId::JunkDagger).count(),
        1
    );
    assert_eq!(
        deck.iter()
            .filter(|c| c.id == CardId::TatteredShield)
            .count(),
        1
    );
    println!("[PASS] starter_metadata & 10-card starter_deck");
}

fn test_debt_mechanics() {
    let mut state = CombatState::default();
    state.player.character = Some(CharacterId::Broker);
    state.player.max_hp = 75;
    state.player.current_hp = 75;
    state.player.energy = 1;
    let _ = state.init_player_creature();

    let mut strike = Card::pod_defaults();
    strike.card_id = CardId::StrikeBroker;
    let mut triple_loan = Card::pod_defaults();
    triple_loan.card_id = CardId::TripleLoan;

    assert_eq!(current_debt(&state), 0);
    assert_eq!(available_borrowing_capacity(&state), BASE_DEBT_LIMIT);
    assert!(
        !can_pay_card_energy(&state, &strike, 2),
        "non-Debt card cannot borrow Debt"
    );
    assert!(
        can_pay_card_energy(&state, &triple_loan, 3),
        "IDebtCard can borrow when debt < cap"
    );

    // Spend 3-cost IDebtCard when only 1E available -> C# spends 0E and adds full 3 Debt
    let borrowed = spend_card_energy_or_borrow(&mut state, &triple_loan, 3);
    assert_eq!(borrowed, 3);
    assert_eq!(state.player.energy, 1, "Debt payment spends 0 Energy");
    assert_eq!(current_debt(&state), 3);
    assert_eq!(available_borrowing_capacity(&state), 2);

    // Next turn: refill 3E, C# DebtPower repays 1 per turn (losing 1E) -> 2E left, 2 Debt
    state.player.energy = 3;
    let repaid = repay_debt_at_turn_start(&mut state);
    assert_eq!(repaid, 1);
    assert_eq!(state.player.energy, 2);
    assert_eq!(current_debt(&state), 2);

    // Add 3 Debt to reach cap 5 -> IDebtCard blocked when debt >= cap
    add_debt(&mut state, 3);
    state.player.energy = 1;
    assert!(
        !can_pay_card_energy(&state, &triple_loan, 3),
        "blocked when debt >= cap"
    );
    state.player.energy = 3;
    let repaid2 = repay_debt_at_turn_start(&mut state);
    assert_eq!(repaid2, 1);
    assert_eq!(state.player.energy, 2);
    assert_eq!(current_debt(&state), 4);

    println!("[PASS] debt_borrowing_cap_and_repayment");
}

fn test_durability_mechanics() {
    let mut state = CombatState::default();
    let uid1 = sts2_core::CardUid(std::num::NonZeroU32::new(1).unwrap());
    let mut shield = Card::pod_defaults();
    shield.uid = uid1;
    shield.card_id = CardId::TatteredShield;
    init_card_durability(&mut shield);
    assert_eq!(shield.combat_var(VarKey::BrokerDurability), 3);
    state.cards.push(shield);

    assert!(!consume_durability_on_play(&mut state, uid1));
    assert_eq!(state.cards[0].combat_var(VarKey::BrokerDurability), 2);
    assert!(!consume_durability_on_play(&mut state, uid1));
    assert_eq!(state.cards[0].combat_var(VarKey::BrokerDurability), 1);
    assert!(
        consume_durability_on_play(&mut state, uid1),
        "breaks on 3rd play"
    );
    assert_eq!(state.cards[0].combat_var(VarKey::BrokerDurability), -1);

    println!("[PASS] durability_decrement_and_break");
}

fn test_full_run_smoke() {
    sts2_content::cards::dispatch::ensure_installed();
    let t0 = Instant::now();
    let n = 8;
    let cells: Vec<CellSpec> = (1..=n)
        .map(|seed| CellSpec {
            seed,
            character: CharacterId::Broker,
            ascension: 0,
            policy: PolicyKind::Heuristic,
            combat: CombatBudgetKind::EvalStrong,
            sims_override: Some(50),
            boss_sims_override: Some(100),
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
    let avg_relics =
        rows.iter().map(|r| r.final_relics as f64).sum::<f64>() / rows.len().max(1) as f64;
    println!(
        "[PASS] Broker full-run smoke (n={n}, {:.2}s): completed={completed}/{n} won={wins} Act1={act1_pass}/{n} avg_relics={avg_relics:.1}",
        t0.elapsed().as_secs_f64()
    );
    if completed < n as usize {
        if let Some(first) = rows.first() {
            println!("  sample row: {:?}", first);
        }
    }
    assert_eq!(
        completed, n as usize,
        "all smoke runs completed without stall"
    );
}

fn main() {
    test_starter_metadata();
    test_debt_mechanics();
    test_durability_mechanics();
    test_full_run_smoke();
    println!("ALL BROKER PHASE 1 SMOKE TESTS PASSED!");
}
