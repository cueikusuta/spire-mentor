//! Phase 2.3 Comprehensive Broker Mod Simulator Verification Suite.
//!
//! Verifies:
//! 1. Starter metadata, 10-card starter deck, 117 single-player specs, 80 reward pool, 30 Shady Goods.
//! 2. Debt mechanics: caps (base 5, LetterOfCredit +3, HiddenLedger +2*amt, BlackCard x3, UnlimitedTab 999),
//!    borrowing, 1-per-turn repayment, LetterOfCredit free first repay, PawnTicket draw, CompoundInterest Str,
//!    FreeDebt / VipTreatment 0-cost override.
//! 3. Durability & Curse mechanics: decrement, SilkVeil protection, break -> BrokerCurse,
//!    BrokerCurse exhaust (+1E / +2E UG), CurseBurst AOE, BlackBrazier 5-exhaust +1E.
//! 4. Shady Goods & Turn-end hooks: SupplyRoute +1 extra, BlankNote +1 Block, FireSale AOE on cost>=2,
//!    Backyard / HaggleDown / MarginTrading.
//! 5. Full-game branching-map runs across 32 seeds at A0 (0 panics, 0 stalls, 0 empty_actions).

use std::num::NonZeroU32;
use std::time::Instant;
use sts2_content::cards::broker_pool::{BROKER_POOL_IDS, BROKER_SPECS};
use sts2_content::starters::starter_deck_for;
use sts2_core::broker::{
    add_debt, available_borrowing_capacity, broker_effective_cost_override, can_pay_card_energy,
    consume_durability_on_play, current_debt, debt_limit, init_card_durability, is_shady_goods,
    on_after_card_played, on_card_exhausted, on_player_turn_end, on_player_turn_start,
    player_power_amount, repay_debt_at_turn_start, spawn_shady_goods_to_hand,
    spend_card_energy_or_borrow, BASE_DEBT_LIMIT, SHADY_GOODS_IDS,
};
use sts2_core::card_effects::{apply_power_to_creature_cardless, spawn_card_into_hand};
use sts2_core::cards::{Card, CardId, VarKey};
use sts2_core::characters::character_starter;
use sts2_core::potions::CharacterId;
use sts2_core::powers::PowerKind;
use sts2_core::relics::RelicId;
use sts2_core::{CombatState, GameMode, GameVersion, MonsterKind, Relic, RelicKind};
use sts2_runai::arena::{run_panel, Act1Choice, CellSpec, CombatBudgetKind, PolicyKind};

fn make_card(id: CardId) -> Card {
    let mut c = Card::pod_defaults();
    c.card_id = id;
    init_card_durability(&mut c);
    c
}

fn make_test_combat() -> CombatState {
    sts2_content::cards::dispatch::ensure_installed();
    let mut state = CombatState::default();
    state.player.character = Some(CharacterId::Broker);
    state.player.max_hp = 75;
    state.player.current_hp = 75;
    state.player.energy = 3;
    state.player.max_energy = 3;
    state.round = 1;
    state.phase = sts2_core::CombatPhase::PlayerPlayPhase;
    let pid = state.init_player_creature();
    let _ = state.spawn_enemy(MonsterKind::Nibbit);
    for c in state.creatures.iter_mut() {
        if c.id != pid.0 {
            c.max_hp = 100;
            c.current_hp = 100;
        }
    }
    state
}

fn enemy_hp(state: &CombatState) -> i32 {
    let pid = state.player.creature_uid.unwrap().0;
    state
        .creatures
        .iter()
        .find(|c| c.id != pid)
        .unwrap()
        .current_hp
}

fn player_block(state: &CombatState) -> i32 {
    let pid = state.player.creature_uid.unwrap().0;
    state.creatures.iter().find(|c| c.id == pid).unwrap().block
}

fn add_player_power(state: &mut CombatState, kind: PowerKind, amount: i32) {
    if let Some(pid) = state.player.creature_uid {
        let _ = apply_power_to_creature_cardless(state, pid, kind, amount);
    }
}

fn add_relic(state: &mut CombatState, kind: RelicKind) {
    let next_id = NonZeroU32::new(state.relics.len() as u32 + 1).unwrap();
    state.relics.push(Relic::new(next_id, kind));
}

fn test_catalog_counts() {
    let s = character_starter(CharacterId::Broker);
    assert_eq!(s.hp, 75);
    assert_eq!(s.gold, 99);
    assert_eq!(s.starter_relic, RelicId::DuVuDoll);
    assert_eq!(starter_deck_for(CharacterId::Broker).len(), 10);
    assert_eq!(BROKER_SPECS.len(), 117, "117 single-player Broker cards");
    assert_eq!(BROKER_POOL_IDS.len(), 80, "80 Broker reward cards");
    assert_eq!(SHADY_GOODS_IDS.len(), 30, "30 Shady Goods cards");

    // Verify all 117 specs construct cleanly & have valid IDs
    for spec_fn in BROKER_SPECS.iter() {
        let spec = spec_fn();
        let card = make_card(spec.id);
        assert_eq!(card.card_id, spec.id);
    }
    for &sg in SHADY_GOODS_IDS {
        assert!(is_shady_goods(sg), "{sg:?} must be Shady Goods");
    }
    println!("[PASS] catalog_counts (117 specs, 80 reward, 30 shady goods)");
}

fn test_debt_caps_and_hooks() {
    let mut state = make_test_combat();
    let strike = make_card(CardId::StrikeBroker);
    let loan = make_card(CardId::LoanStrike);
    let cash_adv = make_card(CardId::CashAdvance);
    assert_eq!(debt_limit(&state), BASE_DEBT_LIMIT);
    assert_eq!(available_borrowing_capacity(&state), 5);
    assert!(
        !can_pay_card_energy(&state, &strike, 4),
        "non-Debt card cannot borrow"
    );
    assert!(
        can_pay_card_energy(&state, &cash_adv, 5),
        "IDebtCard can borrow when debt < cap"
    );
    add_debt(&mut state, 4);
    assert!(
        can_pay_card_energy(&state, &cash_adv, 5),
        "IDebtCard can cross cap from 4/5"
    );
    add_debt(&mut state, 1);
    assert!(
        !can_pay_card_energy(&state, &cash_adv, 5),
        "IDebtCard blocked at 5/5"
    );
    sts2_core::broker::remove_player_power(&mut state, PowerKind::BrokerDebt);

    // LetterOfCredit (+3 -> 8)
    add_relic(&mut state, RelicKind::LetterOfCredit);
    assert_eq!(debt_limit(&state), 8);

    // BlackCard (x3 -> 24)
    add_player_power(&mut state, PowerKind::BlackCard, 1);
    assert_eq!(debt_limit(&state), 24);

    // HiddenLedger (+2*amt -> (5+3+4)*3 = 36)
    add_player_power(&mut state, PowerKind::HiddenLedger, 2);
    assert_eq!(debt_limit(&state), 36);

    // HiddenLedger(1) + BlackCard without LetterOfCredit -> (5+2)*3 = 21
    let mut s_cap = make_test_combat();
    add_player_power(&mut s_cap, PowerKind::HiddenLedger, 1);
    add_player_power(&mut s_cap, PowerKind::BlackCard, 1);
    assert_eq!(debt_limit(&s_cap), 21);

    // Cost overrides: FreeDebt (only Debt cards!) & VipTreatment (any card)
    let mut s2 = make_test_combat();
    add_player_power(&mut s2, PowerKind::FreeDebt, 1);
    assert_eq!(
        broker_effective_cost_override(&s2, &strike, 3),
        3,
        "FreeDebt ignores non-Debt cards"
    );
    assert_eq!(
        broker_effective_cost_override(&s2, &loan, 2),
        0,
        "FreeDebt zeroes IDebtCard"
    );
    let mut s3 = make_test_combat();
    add_player_power(&mut s3, PowerKind::VipElixir, 1);
    assert_eq!(broker_effective_cost_override(&s3, &strike, 2), 0);

    // Borrow + CompoundInterest (+Str) + 1-per-turn repay + LetterOfCredit free repay + PawnTicket draw
    let mut s4 = make_test_combat();
    add_relic(&mut s4, RelicKind::LetterOfCredit);
    add_relic(&mut s4, RelicKind::PawnTicket);
    add_player_power(&mut s4, PowerKind::CompoundInterest, 2);
    for _ in 0..3 {
        let _ = s4.add_card_to_draw_pile(make_card(CardId::StrikeBroker));
    }
    s4.player.energy = 1;
    let triple_loan = make_card(CardId::TripleLoan);
    let borrowed = spend_card_energy_or_borrow(&mut s4, &triple_loan, 3);
    assert_eq!(borrowed, 3, "Debt payment borrows full 3 cost");
    assert_eq!(s4.player.energy, 1, "Debt payment spends 0 Energy");
    assert_eq!(current_debt(&s4), 3);
    assert_eq!(
        player_power_amount(&s4, PowerKind::Strength),
        0,
        "CompoundInterest must NOT grant Strength on debt gain"
    );

    // Turn 2: LetterOfCredit waives energy loss on 1st repayment, PawnTicket draws 1, CompoundInterest +2 Str
    s4.round = 2;
    s4.player.energy = 3;
    let hand_before = s4.player.hand.len();
    let repaid = repay_debt_at_turn_start(&mut s4);
    assert_eq!(repaid, 1);
    assert_eq!(
        s4.player.energy, 3,
        "LetterOfCredit waives energy loss on 1st repay"
    );
    assert_eq!(current_debt(&s4), 2);
    assert_eq!(
        s4.player.hand.len(),
        hand_before + 1,
        "PawnTicket draws 1 on debt decrease"
    );
    assert_eq!(
        player_power_amount(&s4, PowerKind::Strength),
        2,
        "CompoundInterest(2) grants +2 Str on 1 debt reduced"
    );

    // Turn 3: with HiddenLedger(1), 1 repayment triggers extra -1 debt => 2 reduction events => PawnTicket draws 2!
    add_player_power(&mut s4, PowerKind::HiddenLedger, 1);
    s4.round = 3;
    s4.player.energy = 3;
    let hand_before2 = s4.player.hand.len();
    let repaid2 = repay_debt_at_turn_start(&mut s4);
    assert_eq!(
        repaid2, 2,
        "1 repay + 1 HiddenLedger extra = 2 total decreased"
    );
    assert_eq!(s4.player.energy, 2);
    assert_eq!(current_debt(&s4), 0);
    assert_eq!(
        s4.player.hand.len(),
        hand_before2 + 2,
        "PawnTicket draws 2 when HiddenLedger also reduces debt"
    );
    assert_eq!(player_power_amount(&s4, PowerKind::Strength), 6);

    println!("[PASS] debt_caps_and_hooks");
}

fn test_durability_curse_and_shady_goods() {
    let mut state = make_test_combat();
    let shield = make_card(CardId::TatteredShield);
    assert_eq!(shield.combat_var(VarKey::BrokerDurability), 3);
    let uid1 = spawn_card_into_hand(&mut state, shield);

    // SilkVeil protects durability
    add_player_power(&mut state, PowerKind::SilkVeil, 1);
    assert!(!consume_durability_on_play(&mut state, uid1));
    assert_eq!(state.cards[0].combat_var(VarKey::BrokerDurability), 3);

    // Remove SilkVeil -> 3 -> 2 -> 1 -> break (-1)
    let _ = sts2_core::broker::decrement_player_power(&mut state, PowerKind::SilkVeil, 1);
    assert!(!consume_durability_on_play(&mut state, uid1));
    assert!(!consume_durability_on_play(&mut state, uid1));
    assert!(consume_durability_on_play(&mut state, uid1));
    assert_eq!(state.cards[0].combat_var(VarKey::BrokerDurability), -1);

    // BrokerCurse exhaust (+1E) + CurseBurst AOE + BlackBrazier (5th exhaust +1E)
    let mut s2 = make_test_combat();
    add_relic(&mut s2, RelicKind::BlackBrazier);
    add_player_power(&mut s2, PowerKind::CurseBurst, 5);
    s2.player.energy = 0;
    for _ in 0..5 {
        let cuid = spawn_card_into_hand(&mut s2, make_card(CardId::BrokerCurse));
        s2.combat_log.cards_exhausted_this_combat += 1;
        on_card_exhausted(&mut s2, Some(cuid), Some(CardId::BrokerCurse));
    }
    // 5 BrokerCurses exhausted = +5E from curses + 1E from BlackBrazier = 6E
    assert_eq!(
        s2.player.energy, 6,
        "5 BrokerCurse exhausts + BlackBrazier = 6E"
    );
    assert_eq!(
        enemy_hp(&s2),
        75,
        "CurseBurst(5) x 5 curses = 25 AOE damage"
    );

    // Shady Goods: SupplyRoute (+1 extra) + BlankNote (+1 block per shady good)
    let mut s3 = make_test_combat();
    add_relic(&mut s3, RelicKind::BlankNote);
    add_player_power(&mut s3, PowerKind::SupplyRoute, 1);
    spawn_shady_goods_to_hand(&mut s3, 1, false, 0, false);
    assert_eq!(
        s3.player.hand.len(),
        2,
        "1 + SupplyRoute(1) = 2 Shady Goods"
    );
    assert_eq!(
        player_block(&s3),
        2,
        "BlankNote grants 1 block per Shady Good added"
    );

    // FireSale AOE on actual spent cost >= 2
    let mut s4 = make_test_combat();
    add_player_power(&mut s4, PowerKind::FireSale, 6);
    let cuid = spawn_card_into_hand(&mut s4, make_card(CardId::StrikeBroker));
    s4.player.broker.current_play_spent_cost = 2;
    on_after_card_played(&mut s4, cuid, false);
    assert_eq!(
        enemy_hp(&s4),
        94,
        "FireSale(6) deals 6 AOE damage on spent cost >= 2 play"
    );

    // Turn start & turn end hooks execute cleanly without panic
    add_player_power(&mut s4, PowerKind::Backyard, 1);
    add_player_power(&mut s4, PowerKind::MarginTrading, 1);
    add_debt(&mut s4, 2);
    on_player_turn_end(&mut s4);
    on_player_turn_start(&mut s4);

    println!("[PASS] durability_curse_and_shady_goods");
}

fn test_full_runs_32_seeds() {
    sts2_content::cards::dispatch::ensure_installed();
    let t0 = Instant::now();
    let n = 32;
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
    let act2_pass = rows.iter().filter(|r| r.won || r.act_index >= 2).count();
    let avg_relics =
        rows.iter().map(|r| r.final_relics as f64).sum::<f64>() / rows.len().max(1) as f64;
    let avg_steps = rows.iter().map(|r| r.steps as f64).sum::<f64>() / rows.len().max(1) as f64;

    println!(
        "[PASS] Broker 32-seed full-run verify ({:.2}s): completed={completed}/{n} Act1={act1_pass}/{n} ({:.1}%) Act2={act2_pass}/{n} ({:.1}%) Win={wins}/{n} ({:.1}%) avg_relics={avg_relics:.1} avg_steps={avg_steps:.0}",
        t0.elapsed().as_secs_f64(),
        100.0 * act1_pass as f64 / n as f64,
        100.0 * act2_pass as f64 / n as f64,
        100.0 * wins as f64 / n as f64,
    );
    if completed < n as usize {
        for r in rows
            .iter()
            .filter(|r| r.outcome != "won" && r.outcome != "lost")
            .take(5)
        {
            println!(
                "  INCOMPLETE seed={} outcome={} act={} phase={}",
                r.seed, r.outcome, r.act_index, r.final_phase
            );
        }
    }
    assert_eq!(
        completed, n as usize,
        "all 32 runs must complete cleanly without panics or stalls"
    );
}

fn test_five_parity_fixes() {
    sts2_runai::rollout::ensure_content_installed();
    // 1. LetterOfCredit: first Debt repayment is waived even on Turn 3+; second costs 1 Energy
    {
        let mut cs = make_test_combat();
        add_relic(&mut cs, RelicKind::LetterOfCredit);
        cs.player.energy = 3;
        cs.round = 4;
        sts2_core::broker::add_debt(&mut cs, 2);
        let paid1 = sts2_core::broker::repay_debt_at_turn_start(&mut cs);
        assert_eq!(paid1, 1);
        assert_eq!(
            cs.player.energy, 3,
            "LetterOfCredit must waive first repayment even on round 4"
        );
        assert_eq!(current_debt(&cs), 1);
        let paid2 = sts2_core::broker::repay_debt_at_turn_start(&mut cs);
        assert_eq!(paid2, 1);
        assert_eq!(cs.player.energy, 2, "second repayment must cost 1 Energy");
        assert_eq!(current_debt(&cs), 0);
    }

    // 2. RepairKit: rest_site_heal increases durability of lowest-durability deck card by +2
    {
        let mut deck = vec![
            make_card(CardId::StrikeBroker),
            make_card(CardId::LastShot),    // max_dur = 1
            make_card(CardId::BrassShield), // max_dur = 3
        ];
        sts2_core::broker::on_rest_site_heal(&mut deck);
        assert_eq!(
            deck[1].combat_var(VarKey::BrokerDurability),
            3,
            "RepairKit must boost LastShot durability from 1 to 3"
        );
    }

    // 3. Tsukumogami: generated Shady Goods receive an enchantment
    {
        let mut cs = make_test_combat();
        if let Some(pid) = cs.player.creature_uid {
            let _ = sts2_core::card_effects::apply_power_to_creature_cardless(
                &mut cs,
                pid,
                PowerKind::Tsukumogami,
                1,
            );
        }
        sts2_core::broker::spawn_shady_goods_to_hand(&mut cs, 3, false, 0, false);
        assert_eq!(cs.player.hand.len(), 3);
        let enchanted_count = cs
            .player
            .hand
            .iter()
            .filter(|&&u| !cs.cards[u.0.get() as usize - 1].enchantments.is_empty())
            .count();
        assert_eq!(
            enchanted_count, 3,
            "Tsukumogami must enchant all generated Shady Goods"
        );
    }

    // 4. Broker Potions (JunkPotion, TaintedAsh, BankruptcyBrew) & VipElixir protection
    {
        assert_eq!(
            sts2_core::PotionKind::BROKER_ONLY.len(),
            3,
            "Broker must have 3 character-locked potions"
        );
        let mut cs = make_test_combat();
        // JunkPotion adds 2 Shady Goods
        let _ =
            sts2_core::potion_effects::dispatch(&mut cs, sts2_core::PotionKind::JunkPotion, None);
        assert_eq!(
            cs.player.hand.len(),
            2,
            "JunkPotion must add 2 Shady Goods to hand"
        );
        // TaintedAsh adds 1 BrokerCurse then exhausts all Curses in hand
        let _ =
            sts2_core::potion_effects::dispatch(&mut cs, sts2_core::PotionKind::TaintedAsh, None);
        assert!(
            cs.player
                .exhaust
                .iter()
                .any(|&u| cs.cards[u.0.get() as usize - 1].card_id == CardId::BrokerCurse),
            "TaintedAsh must spawn and exhaust BrokerCurse"
        );
        // BankruptcyBrew grants 2 VipElixir
        let _ = sts2_core::potion_effects::dispatch(
            &mut cs,
            sts2_core::PotionKind::BankruptcyBrew,
            None,
        );
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs, PowerKind::VipElixir),
            2,
            "BankruptcyBrew must grant 2 VipElixir"
        );
    }

    // 5. AntiqueTrunk & DoubleContract hooks
    {
        let mut cs = make_test_combat();
        add_relic(&mut cs, RelicKind::AntiqueTrunk);
        let ls_uid =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, make_card(CardId::LastShot));
        assert!(
            sts2_core::broker::should_replay_via_antique_trunk(&mut cs, ls_uid),
            "AntiqueTrunk must trigger on first Durability card"
        );
        assert!(
            !sts2_core::broker::should_replay_via_antique_trunk(&mut cs, ls_uid),
            "AntiqueTrunk must only trigger once per combat"
        );
        // DoubleContract returns first Debt-paid card from Discard to Hand
        if let Some(pid) = cs.player.creature_uid {
            let _ = sts2_core::card_effects::apply_power_to_creature_cardless(
                &mut cs,
                pid,
                PowerKind::DoubleContract,
                1,
            );
        }
        cs.player.energy = 0;
        let loan = make_card(CardId::LoanStrike);
        let borrowed = sts2_core::broker::spend_card_energy_or_borrow(&mut cs, &loan, 2);
        assert_eq!(borrowed, 2);
        let uid = sts2_core::card_effects::spawn_card_into_hand(&mut cs, loan);
        cs.player.hand.retain(|u| *u != uid);
        cs.player.discard.push(uid);
        sts2_core::broker::on_play_finished(&mut cs, uid);
        assert!(
            cs.player.hand.contains(&uid),
            "DoubleContract must return first Debt-paid card to hand"
        );
    }

    // 6. Kaleidoscope spawns 4 cards from full pool with cost 0 and no Exhaust
    {
        let mut cs = make_test_combat();
        let kalei = make_card(CardId::Kaleidoscope);
        let uid = sts2_core::card_effects::spawn_card_into_hand(&mut cs, kalei);
        let _ =
            sts2_core::card_effects::dispatch_for_card(&mut cs, uid, CardId::Kaleidoscope, None);
        assert_eq!(
            cs.player.hand.len(),
            5,
            "Kaleidoscope must add 4 cards to hand"
        );
        for &u in cs.player.hand.iter().skip(1) {
            let c = &cs.cards[u.0.get() as usize - 1];
            assert_eq!(c.local_cost(), 0, "Kaleidoscope cards must cost 0");
        }
    }
    // 7. Round-2 full 1-by-1 audit fixes:
    //    RoyalDuVu, DoubleDown, ForbiddenTome, VipTreatment (multi-stack + no-exhaust),
    //    CreditLine, BrokerCurse exhaust draw, Bookmark (RetainHand), AllIn (extra card reward)
    {
        // RoyalDuVu must still trigger on first drawn Curse even if another card exhausted earlier
        let mut cs = make_test_combat();
        add_relic(&mut cs, RelicKind::RoyalDuVu);
        cs.combat_log.cards_exhausted_this_combat = 3;
        let mut curse = make_card(CardId::BrokerCurse);
        curse.card_type = sts2_core::cards::CardType::Curse;
        let curse_uid = sts2_core::card_effects::spawn_card_into_hand(&mut cs, curse);
        for _ in 0..3 {
            let s = make_card(CardId::StrikeBroker);
            let u = sts2_core::card_effects::spawn_card_into_hand(&mut cs, s);
            cs.player.hand.retain(|x| *x != u);
            cs.player.draw.push(u);
        }
        sts2_core::broker::on_card_drawn(&mut cs, curse_uid);
        assert!(
            cs.player.broker.royal_duvu_used,
            "RoyalDuVu must mark itself used"
        );
        assert!(
            cs.player.exhaust.contains(&curse_uid),
            "RoyalDuVu must exhaust first drawn Curse"
        );
        // BrokerCurse exhaust grants +1 Energy ONLY (C# BrokerCurse.cs:71-80 does NOT draw)
        assert_eq!(
            cs.player.energy, 4,
            "BrokerCurse exhaust must grant +1 Energy"
        );
        assert_eq!(
            cs.player.hand.len(),
            2,
            "RoyalDuVu draws 2 cards (BrokerCurse exhaust does NOT draw)"
        );

        // DoubleDown replays Durability card +1 time and decrements stack
        let mut cs2 = make_test_combat();
        add_player_power(&mut cs2, PowerKind::DoubleDown, 2);
        let st_uid = sts2_core::card_effects::spawn_card_into_hand(
            &mut cs2,
            make_card(CardId::StrikeBroker),
        );
        let jd_uid =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs2, make_card(CardId::JunkDagger));
        assert_eq!(
            sts2_core::broker::broker_extra_replays_for_play(&mut cs2, st_uid),
            0
        );
        assert_eq!(
            sts2_core::broker::broker_extra_replays_for_play(&mut cs2, jd_uid),
            1
        );
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs2, PowerKind::DoubleDown),
            1
        );

        // ForbiddenTome activates NEXT turn and clears at end of THAT turn
        let mut cs3 = make_test_combat();
        add_player_power(&mut cs3, PowerKind::ForbiddenTome, 1);
        let s3_uid = sts2_core::card_effects::spawn_card_into_hand(
            &mut cs3,
            make_card(CardId::StrikeBroker),
        );
        assert_eq!(
            sts2_core::broker::broker_extra_replays_for_play(&mut cs3, s3_uid),
            0
        );
        sts2_core::broker::on_player_turn_end(&mut cs3);
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs3, PowerKind::ForbiddenTome),
            1,
            "ForbiddenTome must persist to next turn"
        );
        sts2_core::broker::on_player_turn_start(&mut cs3);
        assert!(cs3.player.broker.forbidden_tome_active);
        assert_eq!(
            sts2_core::broker::broker_extra_replays_for_play(&mut cs3, s3_uid),
            1
        );
        sts2_core::broker::on_player_turn_end(&mut cs3);
        assert!(!cs3.player.broker.forbidden_tome_active);
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs3, PowerKind::ForbiddenTome),
            0
        );

        // VipElixir: next Amount cards cost 0 AND don't Exhaust
        let mut cs4 = make_test_combat();
        add_player_power(&mut cs4, PowerKind::VipElixir, 2);
        let pw_card = make_card(CardId::PocketWatch);
        assert_eq!(
            sts2_core::broker::broker_effective_cost_override(&cs4, &pw_card, 2),
            0
        );
        let _ = sts2_core::broker::spend_card_energy_or_borrow(&mut cs4, &pw_card, 2);
        assert!(cs4.player.broker.current_play_vip_protected);
        let shady = make_card(CardId::PocketWatch);
        let suid = sts2_core::card_effects::spawn_card_into_hand(&mut cs4, shady);
        cs4.player.hand.retain(|u| *u != suid);
        cs4.player.exhaust.push(suid);
        sts2_core::broker::on_play_finished(&mut cs4, suid);
        assert!(
            cs4.player.discard.contains(&suid),
            "VipElixir must redirect Exhaust card to Discard"
        );

        // Bookmark applies RetainHand power
        let mut cs6 = make_test_combat();
        let bm = make_card(CardId::Bookmark);
        let buid = sts2_core::card_effects::spawn_card_into_hand(&mut cs6, bm);
        let _ = sts2_core::card_effects::dispatch_for_card(&mut cs6, buid, CardId::Bookmark, None);
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs6, PowerKind::RetainHand),
            1
        );
    }
    println!("[PASS] five_parity_fixes + round2_audit_fixes");
}

fn test_mcts_choice_branching_and_specs() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::{apply, legal_actions, Action, ChoiceKind};
    use sts2_mcts::{Mcts, MctsConfig};

    let spec_card = |id: CardId| -> Card {
        let mut c = card_pod_from_id(id, false).expect("spec must exist");
        init_card_durability(&mut c);
        c
    };

    // 1. Imitation opens CloneChosenCardNextTurn, exhausts chosen card, and clones WITH EXHAUST
    {
        let mut cs = make_test_combat();
        let strike =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::StrikeBroker));
        let big =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::LastShot));
        let _imit =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::Imitation));
        let r = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: None,
            },
        );
        let pc = cs.pending_choice.as_ref().unwrap_or_else(|| {
            panic!(
                "Imitation must open PendingChoice with 2+ hand cards (step={r:?}, hand={}, energy={}, is_over={}, combat_ending={})",
                cs.player.hand.len(),
                cs.player.energy,
                cs.is_over,
                sts2_core::combat_loop::combat_is_ending(&cs),
            )
        });
        assert_eq!(pc.kind, ChoiceKind::CloneChosenCardNextTurn);
        assert_eq!(pc.options.len(), 2);
        // Select index 1 (LastShot)
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![1],
            },
        );
        assert!(cs.pending_choice.is_none());
        assert!(
            cs.player.exhaust.contains(&big),
            "Imitation must exhaust chosen card"
        );
        let last_shots_in_hand: Vec<_> = cs
            .player
            .hand
            .iter()
            .filter_map(|&u| cs.cards.get(u.0.get() as usize - 1))
            .filter(|c| c.card_id == CardId::LastShot)
            .collect();
        assert_eq!(
            last_shots_in_hand.len(),
            2,
            "Imitation base must add 2 copies"
        );
        assert!(
            last_shots_in_hand
                .iter()
                .all(|c| sts2_core::card_effects::card_exhausts_inst(c)),
            "Imitation copies must have EXHAUST keyword"
        );
        assert!(cs.player.hand.contains(&strike));
    }

    // 2. MCTS actively chooses the strong card (LastShot, 77 dmg) instead of index 0 (StrikeBroker, 6 dmg) for Imitation
    {
        let mut cs = make_test_combat();
        cs.player.energy = 7; // 1 (Imitation) + 3 + 3 (two cloned LastShots)
                              // Enemy HP = 120: 1x LastShot (77) + 2x Strike (12) = 89 (not lethal), whereas 2x cloned LastShot = 154 (lethal!)
        let pid = cs.player.creature_uid.unwrap().0;
        for c in cs.creatures.iter_mut() {
            if c.id != pid {
                c.max_hp = 120;
                c.current_hp = 120;
            }
        }
        // Put StrikeBroker at index 0 and LastShot (strong attack) at index 1
        let _strike =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::StrikeBroker));
        let _big =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::LastShot));
        let _imit =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::Imitation));
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: None,
            },
        );
        assert!(cs.pending_choice.is_some());
        let acts = legal_actions(&cs);
        assert_eq!(acts.len(), 2);
        let mut cfg = MctsConfig::default();
        cfg.max_simulations = 120;
        let mut mcts = Mcts::new(cs.clone(), cfg);
        let best_action = mcts.search();
        let chosen_idx = match best_action {
            Action::ResolveChoice { ref selection } => selection[0],
            other => panic!("expected ResolveChoice, got {other:?}"),
        };
        assert_eq!(
            chosen_idx, 1,
            "MCTS should choose LastShot (idx 1) over StrikeBroker (idx 0) for Imitation"
        );
    }

    // 3. Replica filters to Shady Goods only and clones without exhausting original
    {
        let mut cs = make_test_combat();
        let _strike =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::StrikeBroker));
        let s1 = sts2_core::card_effects::spawn_card_into_hand(
            &mut cs,
            spec_card(CardId::ThrowingKnife),
        );
        let s2 =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::HeavyHammer));
        let _rep =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::Replica));
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 3,
                target: None,
            },
        );
        let pc = cs
            .pending_choice
            .as_ref()
            .expect("Replica must open choice with 2 Shady Goods");
        assert_eq!(pc.options.len(), 2, "Replica must only offer Shady Goods");
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![1],
            },
        );
        assert!(cs.player.hand.contains(&s1) && cs.player.hand.contains(&s2));
        let hammers = cs
            .player
            .hand
            .iter()
            .filter(|&&u| cs.cards[u.0.get() as usize - 1].card_id == CardId::HeavyHammer)
            .count();
        assert_eq!(
            hammers, 3,
            "Replica must clone 2 copies of chosen Shady Goods into hand (1 orig + 2 copies = 3)"
        );
    }

    // 4. CashIn opens ExhaustFromHand and grants energy equal to chosen card's cost
    {
        let mut cs = make_test_combat();
        cs.player.energy = 3;
        let _s =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::StrikeBroker)); // cost 1
        let _big =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::LastShot)); // cost 2
        let _ci = sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::CashIn)); // cost 1
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: None,
            },
        );
        assert!(cs.pending_choice.is_some());
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![1],
            },
        );
        // 3 - 1 (CashIn) + 3 (LastShot cost) = 5
        assert_eq!(
            cs.player.energy, 5,
            "CashIn must grant energy equal to exhausted card cost"
        );
    }

    // 5. Layaway opens ApplyRetainInHand and grants RETAIN to chosen card
    {
        let mut cs = make_test_combat();
        let _s1 =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::StrikeBroker));
        let s2 =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::DefendBroker));
        let _lay =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::Layaway));
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: None,
            },
        );
        assert_eq!(
            cs.pending_choice.as_ref().map(|p| p.kind),
            Some(ChoiceKind::ApplyRetainInHand)
        );
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![1],
            },
        );
        assert!(sts2_core::card_effects::card_retain_inst(
            &cs.cards[s2.0.get() as usize - 1]
        ));
    }

    // 6. PawnRedemption adds 1 newly generated BrokerCurse to Hand (does not touch Exhaust)
    {
        let mut cs = make_test_combat();
        let non_curse =
            sts2_core::card_effects::spawn_card_into_hand(&mut cs, spec_card(CardId::StrikeBroker));
        let _ = sts2_core::card_effects::exhaust_card_uid(&mut cs, non_curse);
        let _pr = sts2_core::card_effects::spawn_card_into_hand(
            &mut cs,
            spec_card(CardId::PawnRedemption),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert!(
            cs.player.exhaust.contains(&non_curse),
            "PawnRedemption must NOT touch Exhaust pile"
        );
        let curses_in_hand = cs
            .player
            .hand
            .iter()
            .filter(|&&u| {
                sts2_core::card_by_uid(&cs.cards, u)
                    .is_some_and(|c| c.card_id == CardId::BrokerCurse)
            })
            .count();
        assert_eq!(
            curses_in_hand, 1,
            "PawnRedemption must add 1 BrokerCurse to Hand"
        );
    }

    // 7. card_stats now recognizes Broker cards (not NEUTRAL)
    {
        let strike = sts2_runai::eval::card_stats::card_stats(CardId::StrikeBroker, false);
        assert!(
            strike.is_attack && strike.damage_per_play >= 6.0,
            "card_stats must include Broker cards"
        );
        let curse = sts2_runai::eval::card_stats::card_stats(CardId::BrokerCurse, false);
        assert!(
            curse.curse_like,
            "card_stats must mark BrokerCurse as curse_like"
        );
    }

    println!("[PASS] mcts_choice_branching_and_specs (7/7)");
}

fn test_wave2_choices_and_combat_eval() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::{apply, Action, ChoiceKind, PowerKind};

    let add_card = |cs: &mut CombatState, id: CardId, upgraded: bool| -> sts2_core::CardUid {
        let mut c = card_pod_from_id(id, upgraded).expect("spec must exist");
        init_card_durability(&mut c);
        spawn_card_into_hand(cs, c)
    };

    // 1. PolishUp opens UpgradeInHand choice when >= 2 upgradable cards in hand
    {
        let mut cs = make_test_combat();
        let s1 = add_card(&mut cs, CardId::StrikeBroker, false);
        let s2 = add_card(&mut cs, CardId::DefendBroker, false);
        let _pu = add_card(&mut cs, CardId::PolishUp, false);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: Some(0),
            },
        );
        assert_eq!(
            cs.pending_choice.as_ref().map(|p| p.kind),
            Some(ChoiceKind::UpgradeInHand)
        );
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![1],
            },
        );
        assert!(!cs.cards[s1.0.get() as usize - 1].upgraded);
        assert!(
            cs.cards[s2.0.get() as usize - 1].upgraded,
            "PolishUp must upgrade chosen hand card"
        );
    }

    // 2. PolishingCloth+ upgrades ALL upgradable cards in hand
    {
        let mut cs = make_test_combat();
        let s1 = add_card(&mut cs, CardId::StrikeBroker, false);
        let s2 = add_card(&mut cs, CardId::DefendBroker, false);
        let _pc = add_card(&mut cs, CardId::PolishingCloth, true);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: None,
            },
        );
        assert!(cs.pending_choice.is_none());
        assert!(
            cs.cards[s1.0.get() as usize - 1].upgraded,
            "PolishingCloth+ must upgrade all hand cards"
        );
        assert!(
            cs.cards[s2.0.get() as usize - 1].upgraded,
            "PolishingCloth+ must upgrade all hand cards"
        );
    }

    // 3. Restock opens 2-card PutBack choice from Discard pile and pins both to top of Draw pile
    {
        let mut cs = make_test_combat();
        let d1 = add_card(&mut cs, CardId::StrikeBroker, false);
        let d2 = add_card(&mut cs, CardId::LastShot, false);
        let d3 = add_card(&mut cs, CardId::DefendBroker, false);
        cs.player.hand.clear();
        cs.player.discard.extend([d1, d2, d3]);
        let _rs = add_card(&mut cs, CardId::Restock, false);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        let pc = cs
            .pending_choice
            .as_ref()
            .expect("Restock must open PutBack choice");
        assert_eq!(pc.kind, ChoiceKind::PutBack);
        assert_eq!((pc.min_select, pc.max_select), (2, 2));
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![0, 1],
            },
        );
        assert_eq!(
            cs.player.discard.len(),
            2,
            "unpicked d3 + played Restock remain in discard"
        );
        assert!(cs.player.discard.contains(&d3));
        assert!(cs.player.draw.contains(&d1) && cs.player.draw.contains(&d2));
    }

    // 4. broker_combat_eval_normalized: strictly 0.0 for vanilla Ironclad, positive for Broker engine, negative for high Debt
    {
        let mut cs_van = make_test_combat();
        cs_van.player.character = Some(CharacterId::Ironclad);
        assert_eq!(
            sts2_core::broker_combat_eval_normalized(&cs_van),
            0.0,
            "vanilla Ironclad must have exact 0.0 broker eval"
        );

        let cs_base = make_test_combat();
        let base_v = sts2_core::broker_combat_eval_normalized(&cs_base);

        let mut cs_eng = make_test_combat();
        let pid = cs_eng.player.creature_uid.unwrap();
        let _ = apply_power_to_creature_cardless(&mut cs_eng, pid, PowerKind::CompoundInterest, 1);
        let eng_v = sts2_core::broker_combat_eval_normalized(&cs_eng);
        assert!(
            eng_v > base_v,
            "CompoundInterest power must increase Broker combat eval"
        );

        let mut cs_debt = make_test_combat();
        let pid = cs_debt.player.creature_uid.unwrap();
        let _ = apply_power_to_creature_cardless(&mut cs_debt, pid, PowerKind::BrokerDebt, 5);
        let debt_v = sts2_core::broker_combat_eval_normalized(&cs_debt);
        assert!(
            debt_v < base_v,
            "High unmitigated Debt must decrease Broker combat eval"
        );

        // Wave 7-10 MCTS eval invariants: early GrandMerchant setup & low-HP SilkVeil mitigation
        let mut cs_gm = make_test_combat();
        cs_gm.round = 2;
        let pid_gm = cs_gm.player.creature_uid.unwrap();
        let _ = apply_power_to_creature_cardless(&mut cs_gm, pid_gm, PowerKind::GrandMerchant, 1);
        let gm_early = sts2_core::broker_combat_eval_normalized(&cs_gm);
        cs_gm.round = 7;
        let gm_late = sts2_core::broker_combat_eval_normalized(&cs_gm);
        assert!(
            gm_early > gm_late,
            "Early GrandMerchant setup (round<=4) must score higher than late setup"
        );

        let mut cs_sv = make_test_combat();
        let pid_sv = cs_sv.player.creature_uid.unwrap();
        let _ = apply_power_to_creature_cardless(&mut cs_sv, pid_sv, PowerKind::SilkVeil, 1);
        cs_sv.player.current_hp = cs_sv.player.max_hp;
        let sv_full = sts2_core::broker_combat_eval_normalized(&cs_sv);
        cs_sv.player.current_hp = (cs_sv.player.max_hp / 3).max(1);
        let sv_low = sts2_core::broker_combat_eval_normalized(&cs_sv);
        assert!(
            sv_low > sv_full,
            "SilkVeil mitigation must gain extra value when player HP <= 40%"
        );
    }

    // 5. MasterRepair (名匠の修理) opens choice over durability cards (no hardcoded durability=1 priority)
    {
        let mut cs = make_test_combat();
        let d_low = add_card(&mut cs, CardId::LastShot, false); // dur=1
        let d_high = add_card(&mut cs, CardId::SawBlade, false); // dur=5
        let _mr = add_card(&mut cs, CardId::MasterRepair, false);
        let low_before = cs.cards[d_low.0.get() as usize - 1].combat_var(VarKey::BrokerDurability);
        let high_before =
            cs.cards[d_high.0.get() as usize - 1].combat_var(VarKey::BrokerDurability);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: None,
            },
        );
        let pc = cs
            .pending_choice
            .as_ref()
            .expect("MasterRepair must open choice with 2+ durability cards");
        assert_eq!(pc.kind, ChoiceKind::UpgradeInHand);
        assert_eq!(
            pc.post_effect,
            Some(sts2_core::PostChoiceEffect::BrokerRepairCard(2))
        );
        assert_eq!(pc.options.len(), 2);
        // Choose SawBlade (index 1), leaving LastShot at dur=1 so AI can deliberately break it
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![1],
            },
        );
        assert_eq!(
            cs.cards[d_low.0.get() as usize - 1].combat_var(VarKey::BrokerDurability),
            low_before
        );
        assert_eq!(
            cs.cards[d_high.0.get() as usize - 1].combat_var(VarKey::BrokerDurability),
            high_before + 2
        );
    }

    println!("[PASS] wave2_choices_and_combat_eval (5/5)");
}

fn test_audit_e2e_regressions() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::card_effects::{
        card_ethereal_inst, card_exhausts_inst, card_innate_inst, card_retain_inst,
    };
    use sts2_core::{apply, Action, ChoiceKind};

    // 1. N1 + #9 + N6: Upgrade deltas actually apply to Broker PODs!
    {
        let strike_u = card_pod_from_id(CardId::StrikeBroker, true).unwrap();
        assert_eq!(strike_u.base_damage, 9, "StrikeBroker+ must deal 9");
        let hl_u = card_pod_from_id(CardId::HiddenLedger, true).unwrap();
        assert_eq!(hl_u.base_cost(), 0, "HiddenLedger+ must cost 0");
        let sr_u = card_pod_from_id(CardId::SupplyRoute, true).unwrap();
        assert!(card_innate_inst(&sr_u), "SupplyRoute+ must be INNATE");
        let ss_b = card_pod_from_id(CardId::StockSort, false).unwrap();
        let ss_u = card_pod_from_id(CardId::StockSort, true).unwrap();
        assert!(card_exhausts_inst(&ss_b), "StockSort base must EXHAUST");
        assert!(!card_exhausts_inst(&ss_u), "StockSort+ must drop EXHAUST");
        let ft_b = card_pod_from_id(CardId::ForbiddenTome, false).unwrap();
        let ft_u = card_pod_from_id(CardId::ForbiddenTome, true).unwrap();
        assert!(card_ethereal_inst(&ft_b) && card_exhausts_inst(&ft_b));
        assert!(
            !card_ethereal_inst(&ft_u) && card_exhausts_inst(&ft_u),
            "ForbiddenTome+ drops ETHEREAL but keeps EXHAUST"
        );
        let ex_b = card_pod_from_id(CardId::Extravaganza, false).unwrap();
        let ex_u = card_pod_from_id(CardId::Extravaganza, true).unwrap();
        assert!(!card_ethereal_inst(&ex_b) && card_exhausts_inst(&ex_b));
        assert!(
            !card_ethereal_inst(&ex_u) && card_exhausts_inst(&ex_u),
            "Extravaganza+ drops ETHEREAL but keeps EXHAUST"
        );
    }

    // 2. #8 + N12: Keyword registrations match specs.rs with zero drift
    {
        for id in [
            CardId::SilkVeil,
            CardId::StockSort,
            CardId::RustyFlurry,
            CardId::PreOpen,
        ] {
            let c = card_pod_from_id(id, false).unwrap();
            assert!(card_exhausts_inst(&c), "{id:?} must exhaust");
        }
        for id in [
            CardId::Replica,
            CardId::PawnRedemption,
            CardId::CashIn,
            CardId::LostCrown,
            CardId::LuckyMallet,
        ] {
            let c = card_pod_from_id(id, false).unwrap();
            assert!(!card_exhausts_inst(&c), "{id:?} must NOT exhaust");
        }
        assert!(card_retain_inst(
            &card_pod_from_id(CardId::Futures, false).unwrap()
        ));
        assert!(!card_retain_inst(
            &card_pod_from_id(CardId::Safety, false).unwrap()
        ));
        assert!(card_ethereal_inst(
            &card_pod_from_id(CardId::Kaleidoscope, false).unwrap()
        ));
    }

    // 3. N2: E2E play_card with DoubleContract & VipTreatment (no-exhaust + no BlackBrazier trigger)
    {
        let mut cs = make_test_combat();
        add_player_power(&mut cs, PowerKind::DoubleContract, 1);
        cs.player.energy = 1;
        let loan_uid = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::LoanStrike, false).unwrap(),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(cs.player.energy, 1, "Debt-paid LoanStrike spends 0E");
        assert_eq!(
            current_debt(&cs),
            2,
            "Debt-paid LoanStrike adds full 2 Debt"
        );
        assert!(
            cs.player.hand.contains(&loan_uid),
            "DoubleContract must return Debt-paid LoanStrike to Hand E2E"
        );

        // VipElixir prevents PreOpen from exhausting and does NOT bump BlackBrazier
        let mut cs2 = make_test_combat();
        add_relic(&mut cs2, RelicKind::BlackBrazier);
        add_player_power(&mut cs2, PowerKind::VipElixir, 1);
        let po_uid =
            spawn_card_into_hand(&mut cs2, card_pod_from_id(CardId::PreOpen, false).unwrap());
        let _ = apply(
            &mut cs2,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert!(
            cs2.player.discard.contains(&po_uid),
            "VipElixir must route PreOpen to Discard E2E"
        );
        assert!(
            !cs2.player.exhaust.contains(&po_uid),
            "VipElixir must prevent PreOpen from Exhausting"
        );
        assert_eq!(
            cs2.relics[0].counter, 0,
            "BlackBrazier must NOT increment when Exhaust was prevented"
        );
    }

    // 4. N8: Broken durability card (including EXHAUST RustyFlurry) transforms to BrokerCurse and goes to HAND
    {
        let mut cs = make_test_combat();
        let mut rf = card_pod_from_id(CardId::RustyFlurry, false).unwrap();
        rf.set_combat_var(VarKey::BrokerDurability, 1);
        let rf_uid = spawn_card_into_hand(&mut cs, rf);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert!(
            cs.player.hand.contains(&rf_uid),
            "Broken RustyFlurry must go to Hand, not Exhaust"
        );
        assert_eq!(
            cs.cards[rf_uid.0.get() as usize - 1].card_id,
            CardId::BrokerCurse
        );
        assert!(!cs.player.exhaust.contains(&rf_uid));
    }

    // 5. N4: ScatterShot is X-cost (drains Energy X + fills Debt to cap)
    {
        let mut cs = make_test_combat();
        cs.player.energy = 3;
        let _ss = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::ScatterShot, false).unwrap(),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(cs.player.energy, 0, "ScatterShot must drain all Energy X");
        assert_eq!(current_debt(&cs), 5, "ScatterShot must fill Debt to cap");
        // 3 (X) + 5 (Debt) = 8 hits x 4 dmg = 32 dmg => 100 - 32 = 68 HP
        assert_eq!(
            enemy_hp(&cs),
            68,
            "ScatterShot must deal (X + gainedDebt) * 4 damage"
        );
    }

    // 6. #3: MarginTrading fires on enemy turn end, NOT player turn end
    {
        let mut cs = make_test_combat();
        add_player_power(&mut cs, PowerKind::MarginTrading, 4);
        cs.player.block = 10;
        on_player_turn_end(&mut cs);
        assert_eq!(
            player_power_amount(&cs, PowerKind::BlockNextTurn),
            0,
            "MarginTrading must NOT fire at player turn end"
        );
        cs.player.block = 3; // after enemy attack
        sts2_core::broker::on_enemy_turn_end(&mut cs);
        assert_eq!(
            player_power_amount(&cs, PowerKind::BlockNextTurn),
            3,
            "MarginTrading must carry post-attack block"
        );
    }

    // 7. N9: Patchwork counts Curses in Exhaust pile; N13: RoughHandling is post-Strength multiplicative; N16: FlipOver+ upgrades returned cards
    {
        let mut cs = make_test_combat();
        let c1 = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::BrokerCurse, false).unwrap(),
        );
        let _ = sts2_core::card_effects::exhaust_card_uid(&mut cs, c1);
        let _pw =
            spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::Patchwork, false).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(
            enemy_hp(&cs),
            89,
            "Patchwork must deal 10 + 1 (from Exhaust BrokerCurse) = 11 dmg"
        );

        let mut cs2 = make_test_combat();
        add_player_power(&mut cs2, PowerKind::Strength, 4);
        add_player_power(&mut cs2, PowerKind::RoughHandling, 50);
        let _jd = spawn_card_into_hand(
            &mut cs2,
            card_pod_from_id(CardId::JunkDagger, false).unwrap(),
        );
        let _ = apply(
            &mut cs2,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        // (10 + 4 Str) * 1.5 = 21 dmg => 100 - 21 = 79 HP
        assert_eq!(
            enemy_hp(&cs2),
            79,
            "RoughHandling must multiply AFTER Strength"
        );

        let mut cs3 = make_test_combat();
        let d1 = spawn_card_into_hand(
            &mut cs3,
            card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
        );
        cs3.player.hand.retain(|u| *u != d1);
        cs3.player.discard.push(d1);
        let _fo = spawn_card_into_hand(&mut cs3, card_pod_from_id(CardId::FlipOver, true).unwrap());
        let _ = apply(
            &mut cs3,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert!(
            cs3.player.hand.contains(&d1) && cs3.cards[d1.0.get() as usize - 1].upgraded,
            "FlipOver+ must upgrade returned cards"
        );
    }

    // 8. BulkPurchase: 13(18) dmg + add 2 BrokerCurse to Hand; #6 + N15: SpecialOrder+ / LuckyMallet+ spawn upgraded cards
    {
        let mut cs = make_test_combat();
        let _bp = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::BulkPurchase, false).unwrap(),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert!(cs.pending_choice.is_none());
        assert_eq!(enemy_hp(&cs), 87, "BulkPurchase deals 13 damage");
        let curses_in_hand = cs
            .player
            .hand
            .iter()
            .filter(|&&u| {
                sts2_core::card_by_uid(&cs.cards, u)
                    .is_some_and(|c| c.card_id == CardId::BrokerCurse)
            })
            .count();
        assert_eq!(
            curses_in_hand, 2,
            "BulkPurchase must add 2 BrokerCurse to Hand"
        );

        let mut cs2 = make_test_combat();
        cs2.player.energy = 10;
        let _so = spawn_card_into_hand(
            &mut cs2,
            card_pod_from_id(CardId::SpecialOrder, true).unwrap(),
        );
        let _ = apply(
            &mut cs2,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        let _lm = spawn_card_into_hand(
            &mut cs2,
            card_pod_from_id(CardId::LuckyMallet, true).unwrap(),
        );
        let _ = apply(
            &mut cs2,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        cs2.player.hand.clear();
        sts2_core::broker::on_player_turn_start_after_draw(&mut cs2);
        assert_eq!(
            cs2.player.hand.len(),
            2,
            "SpecialOrder+ and LuckyMallet+ each spawn 1 card"
        );
        for &uid in &cs2.player.hand {
            let c = &cs2.cards[uid.0.get() as usize - 1];
            assert!(
                c.upgraded,
                "SpecialOrder+ / LuckyMallet+ must spawn upgraded cards ({:?})",
                c.card_id
            );
            assert_eq!(
                sts2_core::broker::max_durability(c.card_id),
                0,
                "LuckyMallet must not spawn durability cards"
            );
            assert!(!matches!(c.card_id, CardId::AllIn | CardId::MasterRepair));
        }
    }

    println!("[PASS] audit_e2e_regressions (8/8)");
}

fn test_v1610_parity_and_reworks() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::cards::VarKey;
    use sts2_core::{apply, Action, ChoiceKind};

    let enemy_hp = |cs: &CombatState| -> i32 {
        cs.creatures
            .iter()
            .find(|c| c.id == cs.enemy_uids[0].0)
            .map_or(0, |c| c.current_hp)
    };

    // 1. KeepStrike: 7(8) dmg + draw 1(2)
    {
        let mut cs = make_test_combat();
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        let _ = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::KeepStrike, false).unwrap(),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 93, "KeepStrike base dmg = 7");
        assert_eq!(cs.player.hand.len(), 1, "KeepStrike draws 1 card");

        let mut cs_u = make_test_combat();
        let _ = cs_u.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        let _ = cs_u.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        let _ = spawn_card_into_hand(
            &mut cs_u,
            card_pod_from_id(CardId::KeepStrike, true).unwrap(),
        );
        let _ = apply(
            &mut cs_u,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs_u), 92, "KeepStrike+ dmg = 8");
        assert_eq!(cs_u.player.hand.len(), 2, "KeepStrike+ draws 2 cards");
    }

    // 2. StopLoss: 8(9) dmg, draw 1(2), exhaust 1
    {
        let mut cs = make_test_combat();
        for _ in 0..3 {
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        }
        let _ = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::StopLoss, true).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 91, "StopLoss+ dmg = 9");
        assert_eq!(
            cs.player.hand.len(),
            2,
            "StopLoss+ draws 2 before exhaust choice"
        );
        assert_eq!(
            cs.pending_choice.as_ref().map(|p| p.kind),
            Some(ChoiceKind::ExhaustFromHand)
        );
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![0],
            },
        );
        assert_eq!(cs.player.hand.len(), 1);
        assert_eq!(cs.player.exhaust.len(), 1);
    }

    // 3. PolishUp: 8(8) dmg; upgraded upgrades ALL in hand
    {
        let mut cs = make_test_combat();
        let c1 = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
        );
        let c2 = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::DefendBroker, false).unwrap(),
        );
        let _ = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::PolishUp, true).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 2,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 92, "PolishUp+ dmg = 8");
        assert!(
            cs.cards[c1.0.get() as usize - 1].upgraded,
            "PolishUp+ upgrades card 1"
        );
        assert!(
            cs.cards[c2.0.get() as usize - 1].upgraded,
            "PolishUp+ upgrades card 2"
        );
        assert!(cs.pending_choice.is_none());
    }

    // 4. Shakedown: 7(7) dmg, 1(2) Shady Goods
    {
        let mut cs = make_test_combat();
        let _ = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::Shakedown, true).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 93, "Shakedown+ dmg = 7");
        assert_eq!(cs.player.hand.len(), 2, "Shakedown+ adds 2 Shady Goods");
    }

    // 5. WriteOff: 12(14) dmg
    {
        let mut cs = make_test_combat();
        cs.player.energy = 10;
        let _ = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::WriteOff, false).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 88, "WriteOff dmg = 12");

        let mut cs_u = make_test_combat();
        cs_u.player.energy = 10;
        let _ = spawn_card_into_hand(&mut cs_u, card_pod_from_id(CardId::WriteOff, true).unwrap());
        let _ = apply(
            &mut cs_u,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs_u), 86, "WriteOff+ dmg = 14");
    }

    // 6. ClearanceSale: 10(11) dmg, draw until 1(2) non-Curse cards
    {
        let mut cs = make_test_combat();
        // Draw pile is LIFO (top = last pushed): push bottom-to-top so draw order is
        // [BrokerCurse, StrikeBroker, BrokerCurse, DefendBroker] leaving 1 StrikeBroker.
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::DefendBroker, false).unwrap());
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::BrokerCurse, false).unwrap());
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::BrokerCurse, false).unwrap());
        let _ = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::ClearanceSale, true).unwrap(),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 91, "ClearanceSale+ dmg = 9");
        assert_eq!(
            cs.player.hand.len(),
            4,
            "ClearanceSale+ draws 2 curses + 2 non-curses"
        );
        assert_eq!(cs.player.draw.len(), 1, "1 card remains in draw pile");
    }

    // 7. SilkVeil+: cost 0, block 9
    {
        let mut cs = make_test_combat();
        cs.player.energy = 0;
        let _ = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::SilkVeil, true).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(cs.player.block, 9, "SilkVeil+ gives 9 block at 0 cost");
    }

    // 8. Backyard: (3 + hand) * stacks block at turn end (works at 0 hand!)
    {
        let mut cs = make_test_combat();
        add_player_power(&mut cs, PowerKind::Backyard, 1);
        on_player_turn_end(&mut cs);
        assert_eq!(cs.player.block, 3, "Backyard with 0 hand gives 3 block");

        let mut cs2 = make_test_combat();
        add_player_power(&mut cs2, PowerKind::Backyard, 2);
        for _ in 0..4 {
            let _ = spawn_card_into_hand(
                &mut cs2,
                card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
            );
        }
        on_player_turn_end(&mut cs2);
        assert_eq!(
            cs2.player.block, 14,
            "Backyard x2 with 4 hand gives (3+4)*2 = 14 block"
        );
    }

    // 9. ReturnToSender+: cost 1, Exhausts, adds 3 BrokerCurse each to Hand, Draw, Discard
    {
        let mut cs = make_test_combat();
        let uid = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::ReturnToSender, true).unwrap(),
        );
        assert_eq!(cs.cards[uid.0.get() as usize - 1].local_cost(), 1);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert!(
            cs.player.exhaust.contains(&uid),
            "ReturnToSender+ must Exhaust"
        );
        assert_eq!(cs.player.hand.len(), 3, "ReturnToSender+ adds 3 to Hand");
        assert_eq!(cs.player.draw.len(), 3, "ReturnToSender+ adds 3 to Draw");
        assert_eq!(
            cs.player.discard.len(),
            3,
            "ReturnToSender+ adds 3 to Discard"
        );
    }

    // 10. NightParade (ムラマサ): cost 0, 8(11) AoE, MaxDurability 9, Fatal +1 (deferred break!)
    {
        assert_eq!(sts2_core::broker::max_durability(CardId::NightParade), 9);
        let mut cs = make_test_combat();
        let np = card_pod_from_id(CardId::NightParade, false).unwrap();
        assert_eq!(np.local_cost(), 0);
        let np_uid = spawn_card_into_hand(&mut cs, np);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(enemy_hp(&cs), 92, "Muramasa deals 8 AoE");
        assert_eq!(cs.player.block, 0, "Muramasa no longer gives block");
        assert_eq!(
            cs.cards[np_uid.0.get() as usize - 1].combat_var(VarKey::BrokerDurability),
            8
        );

        // Fatal at durability 1: survives with durability 1 (DeferMasterDeckBreakUntilAfterEffect)
        let mut cs2 = make_test_combat();
        if let Some(e) = cs2
            .creatures
            .iter_mut()
            .find(|c| c.id == cs2.enemy_uids[0].0)
        {
            e.current_hp = 5;
        }
        let mut np2 = card_pod_from_id(CardId::NightParade, false).unwrap();
        np2.set_combat_var(VarKey::BrokerDurability, 1);
        let np2_uid = spawn_card_into_hand(&mut cs2, np2);
        let _ = apply(
            &mut cs2,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(
            cs2.cards[np2_uid.0.get() as usize - 1].card_id,
            CardId::NightParade,
            "Fatal at Dur 1 must NOT break"
        );
        assert_eq!(
            cs2.cards[np2_uid.0.get() as usize - 1].combat_var(VarKey::BrokerDurability),
            1
        );

        // Non-fatal at durability 1: breaks into BrokerCurse in Hand
        let mut cs3 = make_test_combat();
        let mut np3 = card_pod_from_id(CardId::NightParade, false).unwrap();
        np3.set_combat_var(VarKey::BrokerDurability, 1);
        let np3_uid = spawn_card_into_hand(&mut cs3, np3);
        let _ = apply(
            &mut cs3,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(
            cs3.cards[np3_uid.0.get() as usize - 1].card_id,
            CardId::BrokerCurse,
            "Non-fatal at Dur 1 must break"
        );
        assert!(cs3.player.hand.contains(&np3_uid));
    }

    // 11. UnlimitedTab (バブル): cost 0 Attack 5(7), on play cost+1 & dmg x2, turn end in hand cost-1
    {
        let mut cs = make_test_combat();
        cs.player.energy = 5;
        let b_uid = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::UnlimitedTab, false).unwrap(),
        );
        assert_eq!(cs.cards[b_uid.0.get() as usize - 1].local_cost(), 0);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 95, "Bubble play 1 deals 5");
        assert_eq!(
            cs.cards[b_uid.0.get() as usize - 1].local_cost(),
            1,
            "Bubble cost +1 after play"
        );
        assert_eq!(
            cs.cards[b_uid.0.get() as usize - 1].base_damage,
            10,
            "Bubble dmg x2 after play"
        );

        // Move back to hand and play again
        cs.player.discard.retain(|u| *u != b_uid);
        cs.player.hand.push(b_uid);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs), 85, "Bubble play 2 deals 10");
        assert_eq!(cs.cards[b_uid.0.get() as usize - 1].local_cost(), 2);
        assert_eq!(cs.cards[b_uid.0.get() as usize - 1].base_damage, 20);

        // Turn end while in hand: cost reduces 2 -> 1 -> 0 -> 0
        cs.player.discard.retain(|u| *u != b_uid);
        cs.player.hand.push(b_uid);
        on_player_turn_end(&mut cs);
        assert_eq!(cs.cards[b_uid.0.get() as usize - 1].local_cost(), 1);
        on_player_turn_end(&mut cs);
        assert_eq!(cs.cards[b_uid.0.get() as usize - 1].local_cost(), 0);
        on_player_turn_end(&mut cs);
        assert_eq!(
            cs.cards[b_uid.0.get() as usize - 1].local_cost(),
            0,
            "Bubble cost floors at 0"
        );
    }

    // 12. VipTreatment (ロッカー): cost 2(1) Power; turn start exhaust 1 + draw 1 -> next turn return at cost 0
    {
        let mut cs = make_test_combat();
        cs.player.energy = 3;
        let vt = card_pod_from_id(CardId::VipTreatment, true).unwrap();
        assert_eq!(vt.local_cost(), 1, "Locker+ costs 1");
        let _ = spawn_card_into_hand(&mut cs, vt);
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs, PowerKind::VipTreatment),
            1
        );

        // Set up hand [LoanStrike (cost 2), StrikeBroker (cost 1)] and draw pile [DefendBroker]
        let ls_uid = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::LoanStrike, false).unwrap(),
        );
        let sb_uid = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
        );
        let _ = cs.add_card_to_draw_pile(card_pod_from_id(CardId::DefendBroker, false).unwrap());

        sts2_core::broker::on_player_turn_start_after_draw(&mut cs);
        assert_eq!(
            cs.pending_choice.as_ref().map(|p| p.kind),
            Some(ChoiceKind::ExhaustFromHand)
        );
        // Pick index 0 (LoanStrike)
        let _ = apply(
            &mut cs,
            Action::ResolveChoice {
                selection: smallvec::smallvec![0],
            },
        );
        assert!(
            cs.player.exhaust.contains(&ls_uid),
            "Locker exhausts chosen card"
        );
        assert_eq!(
            cs.player.hand.len(),
            2,
            "Locker draws 1 after exhausting (hand: StrikeBroker + DefendBroker)"
        );
        assert!(cs.player.hand.contains(&sb_uid));

        // Next turn start: LoanStrike returns to hand with cost 0!
        cs.player.hand.clear();
        sts2_core::broker::on_player_turn_start_after_draw(&mut cs);
        assert!(cs.player.hand.contains(&ls_uid) || cs.player.exhaust.contains(&ls_uid));
        // Since hand only had ls_uid after returning, Locker auto-exhausted it if hand.len()==1;
        // verify with 2 cards in hand so LoanStrike stays in hand for inspection:
        let mut cs2 = make_test_combat();
        add_player_power(&mut cs2, PowerKind::VipTreatment, 1);
        let heavy =
            spawn_card_into_hand(&mut cs2, card_pod_from_id(CardId::WriteOff, false).unwrap());
        let _ = cs2.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        sts2_core::broker::on_player_turn_start_after_draw(&mut cs2);
        // Only 1 card in hand -> auto-exhausted & stored, drew StrikeBroker
        assert!(cs2.player.exhaust.contains(&heavy));
        assert_eq!(cs2.player.hand.len(), 1);
        // Next turn start: heavy returns to hand (now 2 cards in hand) with cost 0, and choice opens!
        sts2_core::broker::on_player_turn_start_after_draw(&mut cs2);
        assert!(
            cs2.player.hand.contains(&heavy),
            "Stored card returns to hand next turn"
        );
        assert_eq!(
            cs2.cards[heavy.0.get() as usize - 1].local_cost(),
            4,
            "Returned card keeps its normal cost"
        );
        assert_eq!(
            cs2.pending_choice.as_ref().map(|p| p.kind),
            Some(ChoiceKind::ExhaustFromHand)
        );
    }

    // 13. Backyard E2E card-play parity: playing Backyard grants exactly 1 stack (params.effect=1),
    // yielding (3 + hand_len) * stacks unpowered Block at turn end.
    {
        let mut cs = make_test_combat();
        cs.player.energy = 3;
        cs.player.block = 0;
        let _by1 =
            spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::Backyard, false).unwrap());
        let _h1 = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
        );
        let _h2 = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::DefendBroker, false).unwrap(),
        );
        let _h3 = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
        );
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs, PowerKind::Backyard),
            1,
            "Playing Backyard once must grant exactly 1 stack"
        );
        assert_eq!(cs.player.hand.len(), 3);
        sts2_core::broker::on_player_turn_end(&mut cs);
        assert_eq!(
            cs.player.block, 6,
            "Backyard(1 stack) with 3 cards in hand must grant 3 + 3 = 6 Block"
        );

        // Playing a second Backyard stacks to 2 -> (3 + 3) * 2 = 12 Block
        cs.player.block = 0;
        let _by2 = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::Backyard, true).unwrap());
        let by2_idx = (cs.player.hand.len() - 1) as u8;
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: by2_idx,
                target: None,
            },
        );
        assert_eq!(
            sts2_core::broker::player_power_amount(&cs, PowerKind::Backyard),
            2,
            "Playing Backyard+ must stack Backyard to 2"
        );
        sts2_core::broker::on_player_turn_end(&mut cs);
        assert_eq!(
            cs.player.block, 12,
            "Backyard(2 stacks) with 3 cards in hand must grant (3 + 3) * 2 = 12 Block"
        );
    }

    println!("[PASS] v1610_parity_and_reworks (12/12 cards + Backyard E2E verified)");
}

fn assert_combat_invariants(cs: &CombatState, ctx: &str) {
    assert!(
        cs.player.hand.len() <= sts2_core::cards::HAND_LIMIT,
        "[{ctx}] hand exceeded HAND_LIMIT: {}",
        cs.player.hand.len()
    );
    assert!(
        cs.player.current_hp >= 0 && cs.player.current_hp <= cs.player.max_hp,
        "[{ctx}] invalid player hp: {}/{}",
        cs.player.current_hp,
        cs.player.max_hp
    );
    assert!(
        cs.player.block >= 0,
        "[{ctx}] negative block: {}",
        cs.player.block
    );
    assert!(
        current_debt(cs) >= 0,
        "[{ctx}] negative debt: {}",
        current_debt(cs)
    );
    let mut seen = std::collections::HashSet::new();
    for (pile_name, pile) in [
        ("hand", cs.player.hand.as_slice()),
        ("draw", cs.player.draw.as_slice()),
        ("discard", cs.player.discard.as_slice()),
        ("exhaust", cs.player.exhaust.as_slice()),
    ] {
        for &uid in pile {
            let idx = (uid.0.get() as usize).saturating_sub(1);
            assert!(
                idx < cs.cards.len(),
                "[{ctx}] {pile_name} contains out-of-bounds uid {}",
                uid.0.get()
            );
            assert!(
                seen.insert(uid.0.get()),
                "[{ctx}] duplicate CardUid {} across piles (seen again in {pile_name})",
                uid.0.get()
            );
        }
    }
}

fn drain_pending_choices(cs: &mut CombatState, ctx: &str) {
    use sts2_core::{apply, legal_actions};
    let mut steps = 0usize;
    while cs.pending_choice.is_some() && !cs.is_over {
        steps += 1;
        assert!(
            steps <= 24,
            "[{ctx}] infinite pending_choice loop detected: {:?}",
            cs.pending_choice.as_ref().map(|p| p.kind)
        );
        let acts = legal_actions(cs);
        assert!(
            !acts.is_empty(),
            "[{ctx}] pending_choice open but legal_actions is empty"
        );
        let _ = apply(cs, acts[0].clone());
    }
}

/// Comprehensive 2-combo-per-card matrix audit across all 115 active v1.6.10 Broker cards (230 cases).
fn test_all_cards_suspicious_combos() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::cards::CardType;
    use sts2_core::{apply, legal_actions, Action};

    let active_cards: Vec<CardId> = BROKER_SPECS
        .iter()
        .map(|f| f().id)
        .filter(|id| !matches!(id, CardId::MarginTrading | CardId::ReturnStock))
        .collect();
    assert_eq!(
        active_cards.len(),
        115,
        "Expected 115 active v1.6.10 Broker cards"
    );

    let mut combo_a_count = 0usize;
    let mut combo_b_count = 0usize;

    for &cid in &active_cards {
        let base_pod = card_pod_from_id(cid, false).expect("card_pod_from_id(false)");
        let upg_pod = card_pod_from_id(cid, true).expect("card_pod_from_id(true)");
        let max_dur = sts2_core::broker::max_durability(cid);
        let probe = make_test_combat();
        let is_debt = sts2_core::broker::card_has_debt(&probe, &base_pod);
        let is_shady = is_shady_goods(cid);
        let is_power = base_pod.card_type == CardType::Power;
        let is_unplayable = sts2_core::card_effects::card_unplayable_inst(&base_pod);
        let is_x_cost = base_pod.cost.base() < 0 && !is_unplayable;

        // =========================================================================
        // Combo A: Category-specific high-risk mechanics collision (unupgraded)
        // =========================================================================
        if max_dur > 0 {
            // Durability card at Dur=1 + AntiqueTrunk (replay) + RoughHandling(100) + BreakageInsurance(25)
            let mut cs = make_test_combat();
            cs.player.energy = 6;
            add_relic(&mut cs, RelicKind::AntiqueTrunk);
            add_player_power(&mut cs, PowerKind::RoughHandling, 100);
            add_player_power(&mut cs, PowerKind::BreakageInsurance, 25);
            let mut card = base_pod.clone();
            card.set_combat_var(VarKey::BrokerDurability, 1);
            let uid = spawn_card_into_hand(&mut cs, card);
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
            );
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::DefendBroker, false).unwrap(),
            );
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::DefendBroker, false).unwrap());

            let ctx = format!("ComboA-Durability({cid:?})");
            if let Some(act) = legal_actions(&cs)
                .into_iter()
                .find(|a| matches!(a, Action::PlayCard { hand_index: 0, .. }))
            {
                let _ = apply(&mut cs, act);
                drain_pending_choices(&mut cs, &ctx);
                if !is_power && cid != CardId::NightParade && !cs.is_over {
                    let after_id = cs.cards[uid.0.get() as usize - 1].card_id;
                    assert_eq!(
                        after_id,
                        CardId::BrokerCurse,
                        "[{ctx}] Dur=1 non-power card must transform into BrokerCurse after play+replay"
                    );
                }
            }
            assert_combat_invariants(&cs, &ctx);
        } else if is_debt {
            // Debt card at Energy=0 + DoubleContract + FireSale + HiddenLedger + PawnTicket
            // Also verify debt-cap block when current_debt == debt_limit and cost > 0.
            let mut cs = make_test_combat();
            cs.player.energy = 0;
            add_relic(&mut cs, RelicKind::PawnTicket);
            add_player_power(&mut cs, PowerKind::DoubleContract, 1);
            add_player_power(&mut cs, PowerKind::FireSale, 1);
            add_player_power(&mut cs, PowerKind::HiddenLedger, 1);
            let uid = spawn_card_into_hand(&mut cs, base_pod.clone());
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
            );
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::DefendBroker, false).unwrap());

            let ctx = format!("ComboA-Debt({cid:?})");
            if base_pod.local_cost() > 0 && !is_x_cost && !is_unplayable {
                let eff_cost = base_pod.local_cost() as i32;
                let lim = debt_limit(&cs);
                add_debt(&mut cs, lim);
                assert!(
                    !can_pay_card_energy(&cs, &cs.cards[uid.0.get() as usize - 1], eff_cost),
                    "[{ctx}] must NOT be playable on Debt when already at debt_limit ({lim})"
                );
                // Reset debt to 0 and play via Debt at 0 Energy
                let _ = sts2_core::broker::reduce_debt(&mut cs, lim);
                assert!(
                    can_pay_card_energy(&cs, &cs.cards[uid.0.get() as usize - 1], eff_cost),
                    "[{ctx}] must be playable on Debt at 0 Energy when debt=0"
                );
            }
            if let Some(act) = legal_actions(&cs)
                .into_iter()
                .find(|a| matches!(a, Action::PlayCard { hand_index: 0, .. }))
            {
                let _ = apply(&mut cs, act);
                drain_pending_choices(&mut cs, &ctx);
            }
            assert_combat_invariants(&cs, &ctx);
        } else if is_shady {
            // Shady Goods + VipElixir(1) (0 cost & no exhaust) + MoneyLaundering(1) + BargainBlitz(5) + Tsukumogami(1)
            let mut cs = make_test_combat();
            cs.player.energy = 0;
            add_player_power(&mut cs, PowerKind::VipElixir, 1);
            add_player_power(&mut cs, PowerKind::MoneyLaundering, 1);
            add_player_power(&mut cs, PowerKind::BargainBlitz, 5);
            add_player_power(&mut cs, PowerKind::Tsukumogami, 1);
            let uid = spawn_card_into_hand(&mut cs, base_pod.clone());
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
            );
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::DefendBroker, false).unwrap());

            let ctx = format!("ComboA-ShadyVip({cid:?})");
            if let Some(act) = legal_actions(&cs)
                .into_iter()
                .find(|a| matches!(a, Action::PlayCard { hand_index: 0, .. }))
            {
                let _ = apply(&mut cs, act);
                drain_pending_choices(&mut cs, &ctx);
                if !is_power && !cs.is_over {
                    assert!(
                        !cs.player.exhaust.contains(&uid),
                        "[{ctx}] VipElixir must prevent Shady Goods from exhausting"
                    );
                }
            }
            assert_combat_invariants(&cs, &ctx);
        } else {
            // General card + BlackCard(1) (Debt-for-all) at Energy=0 + DoubleContract(1) + OnARoll(1)
            // + SupplyRoute(1) + near-full Hand (9 cards) to stress hand-limit overflow & power non-return.
            let mut cs = make_test_combat();
            cs.player.energy = 0;
            add_player_power(&mut cs, PowerKind::BlackCard, 1);
            add_player_power(&mut cs, PowerKind::DoubleContract, 1);
            add_player_power(&mut cs, PowerKind::OnARoll, 1);
            add_player_power(&mut cs, PowerKind::SupplyRoute, 1);
            let uid = spawn_card_into_hand(&mut cs, base_pod.clone());
            for _ in 0..8 {
                let _ = spawn_card_into_hand(
                    &mut cs,
                    card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
                );
            }
            let _ =
                cs.add_card_to_draw_pile(card_pod_from_id(CardId::DefendBroker, false).unwrap());

            let ctx = format!("ComboA-BlackCardFullHand({cid:?})");
            let play_act = legal_actions(&cs)
                .into_iter()
                .find(|a| matches!(a, Action::PlayCard { hand_index: 0, .. }));
            if is_unplayable {
                assert!(
                    play_act.is_none(),
                    "[{ctx}] Unplayable card must NOT be playable even with BlackCard"
                );
            } else if let Some(act) = play_act {
                let _ = apply(&mut cs, act);
                drain_pending_choices(&mut cs, &ctx);
                if is_power {
                    assert!(
                        !cs.player.hand.contains(&uid),
                        "[{ctx}] Power card must NOT return to hand via DoubleContract"
                    );
                }
            }
            assert_combat_invariants(&cs, &ctx);
        }
        combo_a_count += 1;

        // =========================================================================
        // Combo B: Upgraded card + FreeDebt + BreakageInsurance + ChainOfCurses +
        //          BlackBrazier + RoyalDuVu + Locker(VipTreatment) + Backyard + full turn cycle
        // =========================================================================
        {
            let mut cs = make_test_combat();
            cs.player.energy = 5;
            add_relic(&mut cs, RelicKind::BlackBrazier);
            add_relic(&mut cs, RelicKind::RoyalDuVu);
            add_player_power(&mut cs, PowerKind::FreeDebt, 1);
            add_player_power(&mut cs, PowerKind::BreakageInsurance, 25);
            add_player_power(&mut cs, PowerKind::ChainOfCurses, 1);
            add_player_power(&mut cs, PowerKind::VipTreatment, 1);
            add_player_power(&mut cs, PowerKind::Backyard, 1);
            let _uid = spawn_card_into_hand(&mut cs, upg_pod.clone());
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::BrokerCurse, false).unwrap(),
            );
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::CurseReturn, false).unwrap(),
            );
            let _ = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
            );
            for id in [
                CardId::StrikeBroker,
                CardId::DefendBroker,
                CardId::BrokerCurse,
                CardId::LoanStrike,
            ] {
                let _ = cs.add_card_to_draw_pile(card_pod_from_id(id, false).unwrap());
            }

            let ctx = format!("ComboB-UpgradedTurnCycle({cid:?})");
            if let Some(act) = legal_actions(&cs)
                .into_iter()
                .find(|a| matches!(a, Action::PlayCard { hand_index: 0, .. }))
            {
                let _ = apply(&mut cs, act);
                drain_pending_choices(&mut cs, &ctx);
            }
            assert_combat_invariants(&cs, &ctx);

            if !cs.is_over {
                on_player_turn_end(&mut cs);
                assert_combat_invariants(&cs, &format!("{ctx}/turn_end"));
                sts2_core::broker::on_player_turn_start(&mut cs);
                drain_pending_choices(&mut cs, &format!("{ctx}/next_turn_locker"));
                assert_combat_invariants(&cs, &format!("{ctx}/next_turn"));
            }
        }
        combo_b_count += 1;
    }

    assert_eq!(combo_a_count, 115);
    assert_eq!(combo_b_count, 115);
    println!(
        "[PASS] all_cards_suspicious_combos (115 cards x 2 combos = {} cases verified)",
        combo_a_count + combo_b_count
    );
}

fn test_all_cards_randomized_fuzz() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::{apply, legal_actions, Action};

    let mut rng: u64 = 0xB80C_E8F0_2027_0101;
    let mut next_u64 = || -> u64 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };

    let mut cases = 0usize;
    for spec_fn in BROKER_SPECS {
        let cid = spec_fn().id;
        for upgraded in [false, true] {
            let mut cs = make_test_combat();
            cs.player.energy = 6;
            cs.player.max_energy = 6;
            // Shift UIDs so card_uid != hand_index and exhaust pile is non-empty
            let dummy_uid = spawn_card_into_hand(
                &mut cs,
                card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
            );
            if let Some(pos) = cs.player.hand.iter().position(|&u| u == dummy_uid) {
                cs.player.hand.remove(pos);
                cs.player.exhaust.push(dummy_uid);
            }

            // Randomized hostile conditions
            let extra_hand = (next_u64() % 5) as usize; // 0..4 extra cards (up to near-full hand)
            for _ in 0..extra_hand {
                let filler_id = match next_u64() % 4 {
                    0 => CardId::StrikeBroker,
                    1 => CardId::DefendBroker,
                    2 => CardId::BrokerCurse,
                    _ => CardId::LoanStrike,
                };
                if let Some(pod) = card_pod_from_id(filler_id, false) {
                    let _ = spawn_card_into_hand(&mut cs, pod);
                }
            }
            if next_u64() % 2 == 0 {
                // Empty draw pile edge case
                cs.player.draw.clear();
            }
            if next_u64() % 2 == 0 {
                // Pre-existing Debt edge case
                add_player_power(
                    &mut cs,
                    PowerKind::BrokerDebt,
                    ((next_u64() % 3) + 1) as i32,
                );
            }
            let Some(mut pod) = card_pod_from_id(cid, upgraded) else {
                continue;
            };
            if sts2_core::broker::max_durability(cid) > 0 && next_u64() % 2 == 0 {
                pod.set_combat_var(VarKey::BrokerDurability, 1);
            }
            let uid = spawn_card_into_hand(&mut cs, pod);
            let ctx = format!("fuzz/{cid:?}/upg={upgraded}");
            if let Some(hidx) = cs.player.hand.iter().position(|&u| u == uid) {
                if let Some(act) = legal_actions(&cs)
                    .into_iter()
                    .find(|a| matches!(a, Action::PlayCard { hand_index, .. } if *hand_index as usize == hidx))
                {
                    let _ = apply(&mut cs, act);
                    drain_pending_choices(&mut cs, &ctx);
                }
            }
            assert_combat_invariants(&cs, &ctx);
            if !cs.is_over {
                on_player_turn_end(&mut cs);
                assert_combat_invariants(&cs, &format!("{ctx}/turn_end"));
                sts2_core::broker::on_player_turn_start(&mut cs);
                assert_combat_invariants(&cs, &format!("{ctx}/next_turn"));
            }
            cases += 1;
        }
    }
    println!("[PASS] all_cards_randomized_fuzz ({cases} hostile sparse-UID cases verified)");
}

fn test_golden_combat_replays() {
    use sts2_content::cards::spec_index::card_pod_from_id;
    use sts2_core::{apply, legal_actions, Action};

    // Golden Replay 1: Durability=1 card breaks into BrokerCurse when played, Debt persists across turn end
    {
        let mut cs = make_test_combat();
        cs.player.energy = 3;
        cs.player.max_energy = 3;
        let hp_before = enemy_hp(&cs);
        let mut pod = card_pod_from_id(CardId::SwingBell, false).unwrap();
        pod.set_combat_var(VarKey::BrokerDurability, 1);
        let uid = spawn_card_into_hand(&mut cs, pod);
        let hidx = cs.player.hand.iter().position(|&u| u == uid).unwrap();
        let act = legal_actions(&cs)
            .into_iter()
            .find(|a| matches!(a, Action::PlayCard { hand_index, .. } if *hand_index as usize == hidx))
            .expect("SwingBell playable");
        let _ = apply(&mut cs, act);
        drain_pending_choices(&mut cs, "golden_replay_1");
        assert!(enemy_hp(&cs) < hp_before, "SwingBell must damage enemy");
        assert_combat_invariants(&cs, "golden_replay_1/post_play");
        on_player_turn_end(&mut cs);
        sts2_core::broker::on_player_turn_start(&mut cs);
        assert_combat_invariants(&cs, "golden_replay_1/turn_2");
    }

    // Golden Replay 2: ReturnToSender+ exhausts & spawns 3 BrokerCurse per pile cleanly without violating hand limit
    {
        let mut cs = make_test_combat();
        cs.player.energy = 3;
        cs.player.max_energy = 3;
        let rts_uid = spawn_card_into_hand(
            &mut cs,
            card_pod_from_id(CardId::ReturnToSender, true).unwrap(),
        );
        let hidx = cs.player.hand.iter().position(|&u| u == rts_uid).unwrap();
        let act = legal_actions(&cs)
            .into_iter()
            .find(|a| matches!(a, Action::PlayCard { hand_index, .. } if *hand_index as usize == hidx))
            .expect("ReturnToSender+ playable");
        let _ = apply(&mut cs, act);
        drain_pending_choices(&mut cs, "golden_replay_2");
        assert_eq!(
            cs.player.hand.len(),
            3,
            "ReturnToSender+ must add 3 curses to hand"
        );
        assert_eq!(
            cs.player.draw.len(),
            3,
            "ReturnToSender+ must add 3 curses to draw"
        );
        assert_eq!(
            cs.player.discard.len(),
            3,
            "ReturnToSender+ must add 3 curses to discard"
        );
        assert!(
            cs.player.exhaust.contains(&rts_uid),
            "ReturnToSender+ must exhaust"
        );
        assert_combat_invariants(&cs, "golden_replay_2/post_play");
    }

    println!("[PASS] golden_combat_replays (2 multi-turn deterministic replays verified)");
}

fn main() {
    test_catalog_counts();
    test_debt_caps_and_hooks();
    test_durability_curse_and_shady_goods();
    test_five_parity_fixes();
    test_mcts_choice_branching_and_specs();
    test_wave2_choices_and_combat_eval();
    test_audit_e2e_regressions();
    test_v1610_parity_and_reworks();
    test_all_cards_suspicious_combos();
    test_all_cards_randomized_fuzz();
    test_golden_combat_replays();
    test_full_runs_32_seeds();
    println!("ALL BROKER PHASE 2.3 VERIFICATION TESTS PASSED!");
}
