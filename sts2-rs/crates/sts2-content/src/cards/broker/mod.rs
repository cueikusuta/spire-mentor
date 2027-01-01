//! Broker Mod cards (all 117 single-player cards: 4 Basic, 1 Curse, 80 Reward, 2 Ancient, 30 Shady Goods).
//!
//! Faithfully mirrors `StS2-miko-mod/Broker/BrokerCode/Cards/` using the
//! C#-audited parameter table in `params.rs` and bespoke handlers below.

pub mod params;
pub mod specs;

use sts2_core::broker::{
    self, add_debt, current_debt, debt_limit, max_durability, reduce_debt,
    spawn_shady_goods_to_hand, spawn_shady_goods_to_hand_roll_budget, MASTER_REPAIR_CONSUMED,
};
use sts2_core::card_effects::{
    self, apply_power_to_creature_cardless, apply_power_to_enemy, deal_damage_player_to_enemy,
    deal_damage_to_all_alive_enemies, exhaust_card_uid, gain_block_player, spawn_card_into_hand,
    EffectResult, PlayCardFn,
};
use sts2_core::cards::{draw_via_state, CardId, CardType, VarKey};
use sts2_core::hooks::{self, BlockCtx, CreatureRef, ValueProps};
use sts2_core::{CardUid, CombatState, CreatureUid, PowerKind};

use crate::cards::broker_pool::{BROKER_POOL_IDS, BROKER_SPECS};
use crate::cards::spec_index::card_pod_from_id;
use crate::cards::types::CardKeywords;

// ---------------------------------------------------------------------------
// Hybrid situational weighted Shady Goods roll (mirrors C# `ShadyGoodsFactory`)
// ---------------------------------------------------------------------------

const ROLE_UTILITY: u8 = 0;
const ROLE_ATTACK: u8 = 1 << 0;
const ROLE_BLOCK: u8 = 1 << 1;
const ROLE_AOE: u8 = 1 << 2;
const ROLE_PURE_BLOCK: u8 = 1 << 3;

#[derive(Clone, Copy)]
enum ShadyCond {
    None,
    CurseOrStatusInHand,
    CurseInHand,
    DebtAtLeast2,
    MultipleEnemies,
    EnergyAtLeast3,
    EnergyAtLeast4,
}

#[derive(Clone, Copy)]
struct ShadyEntry {
    id: CardId,
    cost: i32,
    role: u8,
    base_dmg: i32,
    upg_dmg: i32,
    hits: i32,
    strips_block: bool,
    random_target: bool,
    dup_mul: f64,
    def_lethal_mul: f64,
    cond: ShadyCond,
}

const SHADY_ENTRIES: [ShadyEntry; 30] = [
    // [0-cost, 11 cards]
    ShadyEntry {
        id: CardId::PocketWatch,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::CurseOrStatusInHand,
    },
    ShadyEntry {
        id: CardId::BloodDagger,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::MirrorShield,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::HeavyWeight,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::PolishingCloth,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.00,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::Bookmark,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.00,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::ThrowingKnife,
        cost: 0,
        role: ROLE_ATTACK,
        base_dmg: 6,
        upg_dmg: 8,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.85,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::Amulet,
        cost: 0,
        role: ROLE_BLOCK | ROLE_PURE_BLOCK,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.85,
        def_lethal_mul: 2.2,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::PriceTag,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 1.00,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::Receipt,
        cost: 0,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::DebtAtLeast2,
    },
    ShadyEntry {
        id: CardId::Firecracker,
        cost: 0,
        role: ROLE_ATTACK | ROLE_AOE,
        base_dmg: 4,
        upg_dmg: 6,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::MultipleEnemies,
    },
    // [1-cost, 7 cards]
    ShadyEntry {
        id: CardId::IncenseWood,
        cost: 1,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::CurseInHand,
    },
    ShadyEntry {
        id: CardId::BalanceScale,
        cost: 1,
        role: ROLE_ATTACK | ROLE_BLOCK,
        base_dmg: 7,
        upg_dmg: 9,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 2.2,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::Hourglass,
        cost: 1,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::TripleNeedles,
        cost: 1,
        role: ROLE_ATTACK,
        base_dmg: 4,
        upg_dmg: 5,
        hits: 3,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::Chime,
        cost: 1,
        role: ROLE_ATTACK | ROLE_AOE,
        base_dmg: 10,
        upg_dmg: 12,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::BrassShield,
        cost: 1,
        role: ROLE_BLOCK | ROLE_PURE_BLOCK,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 2.2,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::ForgedDeed,
        cost: 1,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    // [2-cost, 8 cards]
    ShadyEntry {
        id: CardId::SkullUrn,
        cost: 2,
        role: ROLE_ATTACK,
        base_dmg: 5,
        upg_dmg: 6,
        hits: 4,
        strips_block: false,
        random_target: true,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::TreasureChest,
        cost: 2,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::LostCrown,
        cost: 2,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::GuardianStatue,
        cost: 2,
        role: ROLE_BLOCK | ROLE_PURE_BLOCK,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.35,
        def_lethal_mul: 2.8,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::PowderKeg,
        cost: 2,
        role: ROLE_ATTACK | ROLE_AOE,
        base_dmg: 20,
        upg_dmg: 23,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::HeavyHammer,
        cost: 2,
        role: ROLE_ATTACK,
        base_dmg: 14,
        upg_dmg: 16,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::ScapegoatDoll,
        cost: 2,
        role: ROLE_BLOCK | ROLE_PURE_BLOCK,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 2.8,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::LuckyMallet,
        cost: 2,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    // [3-cost, 3 cards]
    ShadyEntry {
        id: CardId::Guillotine,
        cost: 3,
        role: ROLE_ATTACK,
        base_dmg: 32,
        upg_dmg: 42,
        hits: 1,
        strips_block: true,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::ChainBomb,
        cost: 3,
        role: ROLE_ATTACK | ROLE_AOE,
        base_dmg: 24,
        upg_dmg: 28,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.50,
        def_lethal_mul: 1.0,
        cond: ShadyCond::None,
    },
    ShadyEntry {
        id: CardId::ForbiddenTome,
        cost: 3,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.00,
        def_lethal_mul: 1.0,
        cond: ShadyCond::EnergyAtLeast3,
    },
    // [4-cost, 1 card]
    ShadyEntry {
        id: CardId::Kaleidoscope,
        cost: 4,
        role: ROLE_UTILITY,
        base_dmg: 0,
        upg_dmg: 0,
        hits: 1,
        strips_block: false,
        random_target: false,
        dup_mul: 0.25,
        def_lethal_mul: 1.0,
        cond: ShadyCond::EnergyAtLeast4,
    },
];

const CARD_INDEX_DECAY: [f64; 4] = [1.0, 0.55, 0.30, 0.15];

fn hand_has_curse_or_status(state: &CombatState) -> bool {
    state.player.hand.iter().any(|&uid| {
        sts2_core::card_by_uid(&state.cards, uid)
            .is_some_and(|c| matches!(c.card_type, CardType::Curse | CardType::Status))
    })
}

fn hand_has_curse(state: &CombatState) -> bool {
    state.player.hand.iter().any(|&uid| {
        sts2_core::card_by_uid(&state.cards, uid).is_some_and(|c| c.card_type == CardType::Curse)
    })
}

fn hand_has_upgradable(state: &CombatState) -> bool {
    state.player.hand.iter().any(|&uid| {
        sts2_core::card_by_uid(&state.cards, uid)
            .is_some_and(|c| !c.upgraded && c.card_type != CardType::Status)
    })
}

fn shady_cond_ok(state: &CombatState, cond: ShadyCond, living_enemies: usize) -> bool {
    match cond {
        ShadyCond::None => true,
        ShadyCond::CurseOrStatusInHand => hand_has_curse_or_status(state),
        ShadyCond::CurseInHand => hand_has_curse(state),
        ShadyCond::DebtAtLeast2 => current_debt(state) >= 2,
        ShadyCond::MultipleEnemies => living_enemies >= 2,
        ShadyCond::EnergyAtLeast3 => state.player.energy >= 3,
        ShadyCond::EnergyAtLeast4 => state.player.energy >= 4,
    }
}

fn enemy_intent_summary(state: &CombatState) -> (bool, bool) {
    let mut any_attack = false;
    let mut any_intent_known = false;
    let mut total_incoming = 0i32;
    for &uid in &state.enemy_uids {
        let Some(c) = sts2_core::creature_by_id(&state.creatures, uid.0) else {
            continue;
        };
        if c.current_hp <= 0 {
            continue;
        }
        if let Some(intent) = c.intent {
            any_intent_known = true;
            let dmg = intent.damage();
            if dmg > 0 {
                any_attack = true;
                total_incoming =
                    total_incoming.saturating_add(dmg.saturating_mul(i32::from(intent.hits())));
            }
        }
    }
    if !any_intent_known {
        any_attack = true;
    }
    let eff_hp = state.player.current_hp + state.player.block;
    let incoming_lethal = eff_hp > 0 && total_incoming >= eff_hp;
    (any_attack, incoming_lethal)
}

fn can_entry_score_lethal(
    state: &CombatState,
    entry: &ShadyEntry,
    energy_budget: i32,
    upgraded: bool,
    cost_discount: i32,
    living_enemies: usize,
) -> bool {
    let base_dmg = if upgraded && entry.upg_dmg > 0 {
        entry.upg_dmg
    } else {
        entry.base_dmg
    };
    if (entry.role & ROLE_ATTACK) == 0 || base_dmg <= 0 {
        return false;
    }
    if (entry.cost - cost_discount.max(0)).max(0) > energy_budget {
        return false;
    }
    if entry.random_target && living_enemies > 1 {
        return false;
    }
    let strength = broker::player_power_amount(state, PowerKind::Strength);
    let vigor = broker::player_power_amount(state, PowerKind::Vigor).max(0);
    let per_hit = (base_dmg + strength).max(0);
    for &uid in &state.enemy_uids {
        let Some(e) = sts2_core::creature_by_id(&state.creatures, uid.0) else {
            continue;
        };
        if e.current_hp <= 0 {
            continue;
        }
        let vuln = e.powers.iter().any(|puid| {
            state
                .powers
                .iter()
                .any(|p| p.id == puid.0 && p.kind == PowerKind::Vulnerable && p.amount > 0)
        });
        let raw = per_hit * entry.hits + vigor;
        let total_dmg = if vuln { (raw * 3) / 2 } else { raw };
        let eff_hp = e.current_hp + if entry.strips_block { 0 } else { e.block };
        if eff_hp > 0 && total_dmg >= eff_hp {
            return true;
        }
    }
    false
}

fn roll_shady_goods_entries(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    cost_discount: i32,
) -> smallvec::SmallVec<[CardId; 8]> {
    let mut rolled = smallvec::SmallVec::with_capacity(count);
    let living = living_enemy_count(state);
    let energy_budget = state.player.energy.max(0);
    let (any_attack, incoming_lethal) = enemy_intent_summary(state);
    let has_curse_or_status = hand_has_curse_or_status(state);
    let has_debt2 = current_debt(state) >= 2;
    let has_upg_hand = hand_has_upgradable(state);
    let mut picked_counts = [0u8; 30];

    for card_index in 0..count {
        let max_cost = if card_index == 0 {
            Some(energy_budget)
        } else {
            None
        };
        let mut eligible: smallvec::SmallVec<[usize; 30]> = smallvec::SmallVec::new();
        for (idx, e) in SHADY_ENTRIES.iter().enumerate() {
            let eff_c = (e.cost - cost_discount.max(0)).max(0);
            if max_cost.is_some_and(|cap| eff_c > cap) {
                continue;
            }
            if !shady_cond_ok(state, e.cond, living) {
                continue;
            }
            if !any_attack && (e.role & ROLE_PURE_BLOCK) != 0 {
                continue;
            }
            eligible.push(idx);
        }
        if eligible.is_empty() {
            for (idx, e) in SHADY_ENTRIES.iter().enumerate() {
                let eff_c = (e.cost - cost_discount.max(0)).max(0);
                if max_cost.is_none_or(|cap| eff_c <= cap) && shady_cond_ok(state, e.cond, living) {
                    eligible.push(idx);
                }
            }
        }
        if eligible.is_empty() {
            for (idx, e) in SHADY_ENTRIES.iter().enumerate() {
                if e.cost == 0 && matches!(e.cond, ShadyCond::None) {
                    eligible.push(idx);
                }
            }
        }
        if eligible.is_empty() {
            break;
        }
        let chosen_idx = if eligible.len() == 1 {
            eligible[0]
        } else {
            let decay = CARD_INDEX_DECAY[card_index.min(CARD_INDEX_DECAY.len() - 1)];
            let mut weights: smallvec::SmallVec<[f64; 30]> = smallvec::SmallVec::new();
            let mut total_w = 0.0f64;
            for &idx in &eligible {
                let e = &SHADY_ENTRIES[idx];
                let eff_c = (e.cost - cost_discount.max(0)).max(0);
                let unplayable = eff_c > energy_budget;
                let mut w = if (e.role & (ROLE_ATTACK | ROLE_BLOCK)) != 0 {
                    2.2
                } else {
                    1.0
                };
                if !unplayable {
                    let is_aoe_boost = living >= 2 && (e.role & ROLE_AOE) != 0;
                    if is_aoe_boost {
                        w *= 2.5;
                    }
                    if can_entry_score_lethal(
                        state,
                        e,
                        energy_budget,
                        upgraded,
                        cost_discount,
                        living,
                    ) {
                        w *= if is_aoe_boost { 1.5 } else { 3.5 };
                    }
                    if incoming_lethal && (e.role & ROLE_BLOCK) != 0 && e.def_lethal_mul > 1.0 {
                        w *= e.def_lethal_mul;
                    }
                    if has_curse_or_status {
                        if e.id == CardId::PocketWatch {
                            w *= 1.8;
                        } else if e.id == CardId::IncenseWood {
                            w *= 1.5;
                        }
                    }
                    if has_debt2 {
                        if e.id == CardId::Receipt {
                            w *= 1.8;
                        } else if e.id == CardId::ForgedDeed {
                            w *= 1.5;
                        }
                    }
                }
                if e.id == CardId::PolishingCloth && !has_upg_hand {
                    w *= 0.20;
                }
                if w > 1.0 {
                    w = 1.0 + (w - 1.0) * decay;
                }
                if unplayable {
                    w *= 0.25;
                }
                let prev = picked_counts[idx];
                if prev > 0 {
                    w *= e.dup_mul.powi(i32::from(prev));
                }
                weights.push(w);
                total_w += w;
            }
            if total_w <= 0.0 {
                let pick = state.rng.next_int_exclusive(0, eligible.len() as i32) as usize;
                eligible[pick]
            } else {
                let roll =
                    (f64::from(state.rng.next_int_exclusive(0, 1_000_000)) / 1_000_000.0) * total_w;
                let mut acc = 0.0f64;
                let mut found = *eligible.last().unwrap_or(&0);
                for (i, &idx) in eligible.iter().enumerate() {
                    if weights[i] <= 0.0 {
                        continue;
                    }
                    acc += weights[i];
                    if roll <= acc {
                        found = idx;
                        break;
                    }
                }
                found
            }
        };
        picked_counts[chosen_idx] = picked_counts[chosen_idx].saturating_add(1);
        rolled.push(SHADY_ENTRIES[chosen_idx].id);
    }
    rolled
}

/// Callback installed into `sts2-core::broker` to spawn random Shady Goods into hand
/// using C# `ShadyGoodsFactory`'s hybrid situational weighted roll.
fn spawn_shady_callback(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    cost_discount: i32,
    add_retain: bool,
    roll_discount_only: bool,
) {
    let rolled = roll_shady_goods_entries(state, count, upgraded, cost_discount);
    for cid in rolled {
        if state.is_over {
            break;
        }
        if let Some(mut card) = card_pod_from_id(cid, upgraded) {
            if cost_discount > 0 && !roll_discount_only {
                let cur = card.local_cost();
                if cur > 0 {
                    if cur <= cost_discount {
                        card.set_to_free_this_turn();
                    } else {
                        card.cost.add_this_turn(-cost_discount);
                    }
                }
            }
            if add_retain {
                let base = card
                    .keyword_override
                    .unwrap_or_else(|| card_effects::registry_keyword_override(card.card_id));
                card.keyword_override = Some(base.with(sts2_core::cards::KeywordOverride::RETAIN));
            }
            // Note: `BlankNote` and `Tsukumogami` fire automatically in `spawn_card_into_hand`
            // via `broker::on_card_entered_hand`.
            let _ = spawn_card_into_hand(state, card);
            // Match C# `ShadyGoodsFactory.AddRandomToHand` (`ShadyGoodsCards.cs:595-596`):
            // increment per actually generated card inside the loop (respecting `state.is_over`
            // and `rolled.len()`).
            state.player.broker.shady_goods_generated_this_combat = state
                .player
                .broker
                .shady_goods_generated_this_combat
                .saturating_add(1);
        }
    }
}

/// Callback installed into `sts2-core::broker` to spawn random Broker reward cards into hand.
/// Excludes `CanBeGeneratedInCombat => false` cards (`AllIn`, `MasterRepair`, and all
/// 11 durability reward cards, matching C# `BrokerCard.cs:54`).
fn spawn_broker_card_callback(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    zero_cost_this_turn: bool,
) {
    let eligible: smallvec::SmallVec<[CardId; 80]> = BROKER_POOL_IDS
        .iter()
        .copied()
        .filter(|&cid| {
            !matches!(cid, CardId::AllIn | CardId::MasterRepair) && max_durability(cid) == 0
        })
        .collect();
    let n = eligible.len();
    if n == 0 {
        return;
    }
    for _ in 0..count {
        if state.is_over {
            break;
        }
        let idx = state.rng.next_int_exclusive(0, n as i32) as usize;
        let cid = eligible[idx];
        if let Some(mut card) = card_pod_from_id(cid, upgraded) {
            let is_x_cost = card.base_cost() < 0
                && !matches!(card.card_type, CardType::Curse | CardType::Status);
            if zero_cost_this_turn
                && !is_x_cost
                && !card_effects::card_unplayable_inst(&card)
                && card.local_cost() > 0
            {
                card.set_to_free_this_turn();
            }
            let _ = spawn_card_into_hand(state, card);
        }
    }
}

/// Pick a random alive enemy UID.
fn random_alive_enemy(state: &mut CombatState) -> Option<CreatureUid> {
    let alive: Vec<CreatureUid> = state
        .enemy_uids
        .iter()
        .copied()
        .filter(|&u| {
            sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0)
        })
        .collect();
    if alive.is_empty() {
        return None;
    }
    let idx = state.rng.next_int_exclusive(0, alive.len() as i32) as usize;
    Some(alive[idx])
}

/// Count living enemies.
fn living_enemy_count(state: &CombatState) -> usize {
    state
        .enemy_uids
        .iter()
        .filter(|&&u| {
            sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0)
        })
        .count()
}

/// Count living non-Minion enemies (for `AllIn` Fatal check).
fn living_non_minion_enemy_count(state: &CombatState) -> usize {
    state
        .enemy_uids
        .iter()
        .filter(|&&u| {
            sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| {
                c.current_hp > 0
                    && !c.powers.iter().any(|puid| {
                        state
                            .powers
                            .iter()
                            .any(|p| p.id == puid.0 && p.kind == PowerKind::Minion)
                    })
            })
        })
        .count()
}

/// Fill Debt up to `debt_limit(state)` and return how much Debt was added.
fn fill_debt(state: &mut CombatState) -> i32 {
    let room = (debt_limit(state) - current_debt(state)).max(0);
    if room > 0 {
        add_debt(state, room);
    }
    room
}

/// Build `ChoiceOption` list from current hand cards matching `pred`.
fn hand_choice_options(
    state: &CombatState,
    mut pred: impl FnMut(&sts2_core::cards::Card) -> bool,
) -> Vec<sts2_core::ChoiceOption> {
    state
        .player
        .hand
        .iter()
        .filter_map(|&uid| {
            let card = sts2_core::card_by_uid(&state.cards, uid)?;
            if !pred(card) {
                return None;
            }
            Some(sts2_core::ChoiceOption {
                card_id: card.card_id,
                upgraded: card.upgraded,
                card_uid: Some(uid),
                source_pile: Some(sts2_core::cards::PileKind::Hand),
            })
        })
        .collect()
}

/// Open a native MCTS-branching `ExhaustFromHand` choice (auto-resolving when
/// forced or when hand is empty).
fn open_hand_exhaust_choice(
    state: &mut CombatState,
    count: u8,
    post_effect: Option<sts2_core::PostChoiceEffect>,
) {
    let options = hand_choice_options(state, |_| true);
    let sel = count.min(options.len() as u8);
    if sel == 0 {
        if let Some(sts2_core::PostChoiceEffect::DrawCards(d)) = post_effect {
            if d > 0 {
                let _ = draw_via_state(state, d);
            }
        }
        return;
    }
    state.open_hand_choice(sts2_core::PendingChoice {
        kind: sts2_core::ChoiceKind::ExhaustFromHand,
        options,
        min_select: sel,
        max_select: sel,
        can_skip: false,
        post_effect,
        picked: smallvec::SmallVec::new(),
    });
}

/// Unified, C#-faithful dispatcher for all 117 Broker cards.
fn play_broker_card(state: &mut CombatState, target: Option<CreatureUid>) -> EffectResult {
    let Some(card_uid) = state.resolving_card else {
        return EffectResult::Resolved;
    };
    let (card_id, card_type, upgraded, mut base_dmg, base_blk, x_spent) = {
        let Some(c) = sts2_core::card_by_uid(&state.cards, card_uid) else {
            return EffectResult::Resolved;
        };
        (
            c.card_id,
            c.card_type,
            c.upgraded,
            c.base_damage,
            c.base_block,
            c.energy_spent.max(0),
        )
    };

    let p = params::params_for(card_id);
    let u = i32::from(upgraded);
    let mut hits = (p.hits + p.upg_hits * u).max(0);
    let draw = (p.draw + p.upg_draw * u).max(0);
    let vuln = (p.vuln + p.upg_vuln * u).max(0);
    let weak = (p.weak + p.upg_weak * u).max(0);
    let energy = (p.energy + p.upg_energy * u).max(0);
    let extra = (p.extra + p.upg_extra * u).max(0);
    let effect = (p.effect + p.upg_effect * u).max(0);
    let next_blk = (p.next_blk + p.upg_next_blk * u).max(0);
    let vigor = (p.vigor + p.upg_vigor * u).max(0);
    let clear = (p.clear + p.upg_clear * u).max(0);
    let pid = state.player.creature_uid;

    let before_living = living_enemy_count(state);
    let before_non_minion = living_non_minion_enemy_count(state);
    match card_id {
        CardId::RipOff => {
            base_dmg += state.combat_log.cards_exhausted_this_turn as i32 * extra;
        }
        CardId::MassCollection => {
            base_dmg += i32::from(state.player.broker.debt_gained_this_combat) * extra;
        }
        CardId::Patchwork => {
            // C# `BrokerCombatTracker.CountCursesInAllCombatPiles`: Hand + Draw + Discard + Exhaust + Play.
            let curse_cnt = state
                .player
                .hand
                .iter()
                .chain(state.player.draw.iter())
                .chain(state.player.discard.iter())
                .chain(state.player.exhaust.iter())
                .chain(state.player.play.iter())
                .filter(|&&uid| {
                    sts2_core::card_by_uid(&state.cards, uid)
                        .is_some_and(|c| c.card_type == CardType::Curse)
                })
                .count() as i32;
            base_dmg += curse_cnt * extra;
        }
        CardId::JunkStorm => {
            base_dmg += i32::from(state.player.broker.shady_goods_generated_this_combat) * extra;
        }
        CardId::NightFlight => {
            let d = current_debt(state);
            let _ = reduce_debt(state, d);
        }
        CardId::ScatterShot => {
            // C# `ScatterShot`: X-cost (`c.energy_spent`) + Debt gained filling to cap.
            hits = x_spent + fill_debt(state);
        }
        CardId::Guillotine => {
            if let Some(tid) = target {
                if let Some(e) = sts2_core::creature_by_id_mut(&mut state.creatures, tid.0) {
                    e.block = 0;
                }
            }
        }
        _ => {}
    }

    // Note: `RoughHandling` multiplicative scaling is applied in `sts2-core::hooks`
    // (`modify_damage_multiplicative` / `modify_block_multiplicative`) so it composes
    // after Strength/Vigor/Dexterity and checks `card_has_durability`.

    if card_type == CardType::Attack && hits > 0 && base_dmg > 0 {
        let is_random = matches!(card_id, CardId::ScatterShot | CardId::SkullUrn);
        for _ in 0..hits {
            if state.is_over {
                break;
            }
            if p.is_aoe {
                let _ = deal_damage_to_all_alive_enemies(
                    state,
                    base_dmg,
                    ValueProps::MOVE,
                    Some(card_id),
                );
            } else if is_random {
                if let Some(tid) = random_alive_enemy(state) {
                    let _ = deal_damage_player_to_enemy(state, tid, base_dmg);
                }
            } else if let Some(tid) = target.or_else(|| random_alive_enemy(state)) {
                let _ = deal_damage_player_to_enemy(state, tid, base_dmg);
            }
        }
    }

    let kills = before_living.saturating_sub(living_enemy_count(state)) as i32;
    let fatal_kills = before_non_minion.saturating_sub(living_non_minion_enemy_count(state)) as i32;

    if base_blk > 0 {
        let _ = gain_block_player(state, base_blk);
    }
    if next_blk > 0 {
        if let Some(pid) = pid {
            // C# `Installment` / `GuardSlash`: run `next_blk` through `Hook.ModifyBlock`
            // (Dexterity / Frail / RoughHandling) before applying `BlockNextTurnPower`.
            let block_ctx = BlockCtx {
                target: CreatureRef::Player,
                props: ValueProps::MOVE,
                card_source: Some(card_uid),
            };
            let modified_blk = hooks::modify_block(state, next_blk, &block_ctx);
            if modified_blk > 0 {
                apply_power_to_creature_cardless(
                    state,
                    pid,
                    PowerKind::BlockNextTurn,
                    modified_blk,
                );
            }
        }
    }

    if vuln > 0 || weak > 0 {
        let apply_all = p.is_aoe || card_id == CardId::HushMoney;
        if apply_all {
            let enemies: Vec<CreatureUid> = state.enemy_uids.to_vec();
            for tid in enemies {
                if sts2_core::creature_by_id(&state.creatures, tid.0)
                    .is_some_and(|c| c.current_hp > 0)
                {
                    if vuln > 0 {
                        apply_power_to_enemy(state, tid, PowerKind::Vulnerable, vuln);
                    }
                    if weak > 0 {
                        apply_power_to_enemy(state, tid, PowerKind::Weak, weak);
                    }
                }
            }
        } else if let Some(tid) = target.or_else(|| random_alive_enemy(state)) {
            if vuln > 0 {
                apply_power_to_enemy(state, tid, PowerKind::Vulnerable, vuln);
            }
            if weak > 0 {
                apply_power_to_enemy(state, tid, PowerKind::Weak, weak);
            }
        }
    }

    if clear > 0 {
        let _ = reduce_debt(state, clear);
    }
    if vigor > 0 {
        apply_self_power(state, PowerKind::Vigor, vigor);
    }

    match card_id {
        CardId::AllIn if fatal_kills > 0 => {
            state.combat_log.extra_card_rewards_this_combat = state
                .combat_log
                .extra_card_rewards_this_combat
                .saturating_add(1);
            apply_self_power(state, PowerKind::TheHunt, 1);
        }
        CardId::JointLiability => {
            let _ = reduce_debt(state, before_living as i32);
        }
        CardId::MassSeizure => {
            let str_loss = if upgraded { 2 } else { 1 };
            let enemies: Vec<CreatureUid> = state.enemy_uids.to_vec();
            for tid in enemies {
                if state.is_over {
                    break;
                }
                if sts2_core::creature_by_id(&state.creatures, tid.0)
                    .is_some_and(|c| c.current_hp > 0)
                {
                    card_effects::apply_temporary_strength_debuff(
                        state,
                        tid,
                        PowerKind::PiercingWail,
                        str_loss,
                    );
                }
            }
        }
        CardId::SawBlade => {
            for _ in 0..2 {
                if state.is_over {
                    break;
                }
                if let Some(curse) = card_pod_from_id(CardId::BrokerCurse, false) {
                    let _ = card_effects::spawn_card_into_draw_pile_random(state, curse);
                }
            }
        }
        CardId::CashAdvance => {
            apply_self_power(state, PowerKind::CashAdvance, energy.max(1));
        }
        CardId::CashOut | CardId::PriceTag => {
            state.player.energy = state.player.energy.saturating_add(energy);
        }
        CardId::ExtraTab => {
            // X-cost: add X (X+1 if upgraded) random Shady Goods to Draw pile with cost 0 this combat.
            let count = (x_spent + i32::from(upgraded)).max(0) as usize;
            if count > 0 {
                let rolled = roll_shady_goods_entries(state, count, false, 0);
                for cid in rolled {
                    if state.is_over {
                        break;
                    }
                    if let Some(mut card) = card_pod_from_id(cid, false) {
                        let is_x = card.base_cost() < 0
                            && !matches!(card.card_type, CardType::Curse | CardType::Status);
                        if !is_x && !card_effects::card_unplayable_inst(&card) {
                            card.cost.set_this_combat(0, false);
                        }
                        let _ = card_effects::spawn_card_into_draw_pile_random(state, card);
                        state.player.broker.shady_goods_generated_this_combat = state
                            .player
                            .broker
                            .shady_goods_generated_this_combat
                            .saturating_add(1);
                    }
                }
            }
        }
        CardId::DoubleDown => apply_self_power(state, PowerKind::DoubleDown, draw.max(1)),
        CardId::SilkVeil => apply_self_power(state, PowerKind::SilkVeil, 1),
        CardId::Futures | CardId::PreOpen | CardId::Hourglass => {
            if energy > 0 {
                apply_self_power(state, PowerKind::EnergyNextTurn, energy);
            }
            if draw > 0 {
                apply_self_power(state, PowerKind::DrawCardsNextTurn, draw);
            }
        }
        CardId::UnlimitedTab => {
            // C# `UnlimitedTab` (バブル / Bubble): +1 cost this combat and double damage this combat.
            if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, card_uid) {
                c.cost.add_this_combat(1);
                c.base_damage = c.base_damage.saturating_mul(2);
            }
        }
        CardId::NightParade if fatal_kills > 0 && broker::card_has_durability(state, card_uid) => {
            // C# `NightParade` (ムラマサ / Muramasa): on Fatal, +1 permanent Durability
            // (with `DeferMasterDeckBreakUntilAfterEffect`: survives if Durability just hit 0).
            if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, card_uid) {
                if state.player.broker.current_play_broke_durability {
                    state.player.broker.current_play_broke_durability = false;
                    c.set_combat_var(VarKey::BrokerDurability, 1);
                } else {
                    let cur = c.combat_var(VarKey::BrokerDurability);
                    let eff = if cur <= 0 {
                        max_durability(CardId::NightParade)
                    } else {
                        cur
                    };
                    c.set_combat_var(VarKey::BrokerDurability, eff + 1);
                }
            }
        }
        CardId::BlackCard => apply_self_power(state, PowerKind::BlackCard, 1),
        CardId::Tsukumogami => apply_self_power(state, PowerKind::Tsukumogami, 1),
        CardId::RoughHandling => apply_self_power(state, PowerKind::RoughHandling, effect.max(50)),
        CardId::FireSale => apply_self_power(state, PowerKind::FireSale, effect.max(1)),
        CardId::SpecialOrder => {
            if upgraded {
                state.player.broker.special_order_upgraded =
                    state.player.broker.special_order_upgraded.saturating_add(1);
            }
            apply_self_power(state, PowerKind::SpecialOrder, 1);
        }
        CardId::ReturnStock => {
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            apply_self_power(state, PowerKind::ReturnStock, p.returns.max(1));
        }
        CardId::Backyard => apply_self_power(state, PowerKind::Backyard, effect.max(1)),
        CardId::SupplyRoute => apply_self_power(state, PowerKind::SupplyRoute, effect.max(1)),
        CardId::BreakageInsurance => {
            apply_self_power(state, PowerKind::BreakageInsurance, effect.max(1));
        }
        CardId::Connoisseur => apply_self_power(state, PowerKind::Connoisseur, effect.max(1)),
        CardId::ChainOfCurses => apply_self_power(state, PowerKind::ChainOfCurses, effect.max(1)),
        CardId::CurseBurst => apply_self_power(state, PowerKind::CurseBurst, effect.max(1)),
        CardId::DoubleContract => apply_self_power(state, PowerKind::DoubleContract, effect.max(1)),
        CardId::CompoundInterest => {
            apply_self_power(state, PowerKind::CompoundInterest, effect.max(1));
        }
        CardId::HiddenLedger => apply_self_power(state, PowerKind::HiddenLedger, effect.max(1)),
        CardId::GrandMerchant => apply_self_power(state, PowerKind::GrandMerchant, effect.max(1)),
        CardId::OnARoll => {
            if broker::player_power_amount(state, PowerKind::OnARoll) == 0 {
                state.player.broker.on_a_roll_ignore_current = true;
            }
            apply_self_power(state, PowerKind::OnARoll, effect.max(1));
        }
        CardId::VipTreatment => apply_self_power(state, PowerKind::VipTreatment, effect.max(1)),
        CardId::MarginTrading => apply_self_power(state, PowerKind::MarginTrading, effect.max(1)),
        CardId::HaggleDown => apply_self_power(state, PowerKind::HaggleDown, effect.max(1)),

        CardId::BulkPurchase => {
            // Add 2 `BrokerCurse` to Hand.
            for _ in 0..2 {
                if state.player.hand.len() >= sts2_core::cards::HAND_LIMIT || state.is_over {
                    break;
                }
                if let Some(curse) = card_pod_from_id(CardId::BrokerCurse, false) {
                    let _ = spawn_card_into_hand(state, curse);
                }
            }
        }
        CardId::Masterpiece
        | CardId::TrickBox
        | CardId::BargainBlitz
        | CardId::MoneyLaundering
        | CardId::BlackDeal
        | CardId::Shakedown
        | CardId::Safety => {
            let upg_goods =
                card_id == CardId::Masterpiece || (card_id == CardId::TrickBox && upgraded);
            if draw > 0 {
                if card_id == CardId::TrickBox {
                    // C# `TrickBox`: bias roll with `costDiscount: 1`, then apply -1 ONCE below.
                    spawn_shady_goods_to_hand_roll_budget(
                        state,
                        draw as usize,
                        upg_goods,
                        1,
                        false,
                    );
                } else {
                    spawn_shady_goods_to_hand(state, draw as usize, upg_goods, 0, false);
                }
            }
            if card_id == CardId::TrickBox {
                for &uid in &state.player.hand {
                    if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, uid) {
                        if broker::is_shady_goods(c.card_id) {
                            let cur = c.local_cost();
                            if cur > 0 {
                                if cur == 1 {
                                    c.set_to_free_this_turn();
                                } else {
                                    c.cost.add_this_turn(-1);
                                }
                            }
                        }
                    }
                }
            }
            if effect > 0 {
                apply_self_power(state, PowerKind::BargainBlitz, effect);
            }
            if energy > 0 {
                apply_self_power(state, PowerKind::MoneyLaundering, energy);
            }
        }
        CardId::Extravaganza => {
            let slots = sts2_core::cards::HAND_LIMIT.saturating_sub(state.player.hand.len());
            if slots > 0 {
                spawn_shady_goods_to_hand(state, slots, false, 0, false);
            }
        }
        CardId::ChainBomb if kills > 0 => {
            state.player.energy = state.player.energy.saturating_add(kills * energy.max(1));
            spawn_shady_goods_to_hand(state, kills as usize, upgraded, 0, false);
        }

        CardId::LostCrown | CardId::HeavyWeight => {
            let str_gain = p.strength + p.upg_str * u;
            let dex_gain = p.dex + p.upg_dex * u;
            if str_gain > 0 {
                apply_self_power(state, PowerKind::Strength, str_gain);
                if card_id == CardId::HeavyWeight {
                    apply_self_power(state, PowerKind::FlexPotion, str_gain);
                }
            }
            if dex_gain > 0 {
                apply_self_power(state, PowerKind::Dexterity, dex_gain);
            }
        }
        CardId::Bookmark => {
            if upgraded {
                let _ = draw_via_state(state, 1);
            }
            apply_self_power(state, PowerKind::RetainHand, 1);
        }
        CardId::GuardianStatue => {
            if p.blur > 0 {
                apply_self_power(state, PowerKind::Blur, p.blur);
            }
        }
        CardId::ScapegoatDoll => {
            let buf = p.buffer + p.upg_buffer * u;
            if buf > 0 {
                apply_self_power(state, PowerKind::Buffer, buf);
            }
        }
        CardId::ForbiddenTome => apply_self_power(state, PowerKind::ForbiddenTome, 1),
        CardId::LuckyMallet => {
            let stacks = draw.max(1);
            if upgraded {
                state.player.broker.lucky_mallet_upgraded = state
                    .player
                    .broker
                    .lucky_mallet_upgraded
                    .saturating_add(stacks as u8);
            }
            apply_self_power(state, PowerKind::LuckyMallet, stacks);
        }
        CardId::Kaleidoscope => {
            // C# `Kaleidoscope` (`ShadyGoodsCards.cs:1100-1135`):
            // exclude Kaleidoscope, MasterRepair, Durability cards, Curse/Status, Unplayable;
            // make generated non-X cards cost 0 for this combat and strip Exhaust.
            let count = draw.max(1) as usize;
            let all_ids = CardId::all();
            let n = all_ids.len();
            if n > 0 {
                let mut spawned = 0usize;
                let mut attempts = 0usize;
                while spawned < count && attempts < count * 32 && !state.is_over {
                    attempts += 1;
                    let idx = state.rng.next_int_exclusive(0, n as i32) as usize;
                    let cid = all_ids[idx];
                    if matches!(
                        cid,
                        CardId::Kaleidoscope | CardId::MasterRepair | CardId::BrokerCurse
                    ) || max_durability(cid) > 0
                    {
                        continue;
                    }
                    if let Some(mut c) = card_pod_from_id(cid, false) {
                        if !matches!(
                            c.card_type,
                            CardType::Attack | CardType::Skill | CardType::Power
                        ) || card_effects::card_unplayable_inst(&c)
                        {
                            continue;
                        }
                        if c.base_cost() >= 0 {
                            c.set_to_free_this_combat();
                        }
                        let base = c
                            .keyword_override
                            .unwrap_or_else(|| card_effects::registry_keyword_override(c.card_id));
                        c.keyword_override =
                            Some(base.without(sts2_core::cards::KeywordOverride::EXHAUST));
                        let _ = spawn_card_into_hand(state, c);
                        spawned += 1;
                    }
                }
            }
        }
        CardId::TreasureChest => {
            let before_uids: smallvec::SmallVec<[CardUid; 10]> =
                state.player.hand.iter().copied().collect();
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            for &uid in &state.player.hand {
                if before_uids.contains(&uid) {
                    continue;
                }
                if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, uid) {
                    let is_x = c.base_cost() < 0
                        && !matches!(c.card_type, CardType::Curse | CardType::Status);
                    if !is_x && !card_effects::card_unplayable_inst(c) && c.local_cost() > 0 {
                        c.set_to_free_this_turn();
                    }
                }
            }
        }

        CardId::FlipOver => {
            let hand_snapshot: Vec<CardUid> = state.player.hand.to_vec();
            for uid in hand_snapshot {
                let _ = exhaust_card_uid(state, uid);
            }
            while !state.player.discard.is_empty()
                && state.player.hand.len() < sts2_core::cards::HAND_LIMIT
                && !state.is_over
            {
                let len = state.player.discard.len();
                let idx = state.rng.next_int_exclusive(0, len as i32) as usize;
                let uid = state.player.discard.remove(idx);
                if upgraded {
                    let _ = sts2_core::card_effects::upgrade_card_uid(state, uid);
                }
                state.player.hand.push(uid);
                broker::on_card_entered_hand(state, uid);
            }
        }
        CardId::StockSort => {
            open_hand_exhaust_choice(state, 1, None);
        }
        CardId::StopLoss => {
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            open_hand_exhaust_choice(state, 1, None);
        }
        CardId::Sorting | CardId::PocketWatch => {
            let cnt = p.exhaust_count.max(1).min(i32::from(u8::MAX)) as u8;
            let post = (draw > 0).then_some(sts2_core::PostChoiceEffect::DrawCards(draw));
            open_hand_exhaust_choice(state, cnt, post);
        }
        CardId::WardOff | CardId::Stocktaking | CardId::IncenseWood => {
            let targets: Vec<sts2_core::CardUid> = if card_id == CardId::Stocktaking {
                let curses: Vec<CardUid> = state
                    .player
                    .draw
                    .iter()
                    .copied()
                    .filter(|&uid| {
                        sts2_core::card_by_uid(&state.cards, uid)
                            .is_some_and(|c| c.card_type == CardType::Curse)
                    })
                    .collect();
                if curses.is_empty() {
                    Vec::new()
                } else {
                    let idx = state.rng.next_int_exclusive(0, curses.len() as i32) as usize;
                    vec![curses[idx]]
                }
            } else {
                let curses: Vec<CardUid> = state
                    .player
                    .hand
                    .iter()
                    .copied()
                    .filter(|&uid| {
                        sts2_core::card_by_uid(&state.cards, uid)
                            .is_some_and(|c| c.card_type == CardType::Curse)
                    })
                    .collect();
                if card_id == CardId::IncenseWood {
                    curses
                } else if curses.is_empty() {
                    Vec::new()
                } else {
                    let idx = state.rng.next_int_exclusive(0, curses.len() as i32) as usize;
                    vec![curses[idx]]
                }
            };
            for uid in targets {
                if state.is_over {
                    break;
                }
                let _ = exhaust_card_uid(state, uid);
            }
            let total_draw = draw + i32::from(card_id == CardId::IncenseWood && upgraded);
            if total_draw > 0 && !state.is_over {
                let _ = draw_via_state(state, total_draw);
            }
        }
        CardId::PawnRedemption => {
            if state.player.hand.len() < sts2_core::cards::HAND_LIMIT && !state.is_over {
                if let Some(curse) = card_pod_from_id(CardId::BrokerCurse, false) {
                    let _ = spawn_card_into_hand(state, curse);
                }
            }
        }
        CardId::ReturnToSender => {
            let count = if upgraded { 3 } else { 2 };
            for _ in 0..count {
                if state.player.hand.len() >= sts2_core::cards::HAND_LIMIT || state.is_over {
                    break;
                }
                if let Some(curse) = card_pod_from_id(CardId::BrokerCurse, false) {
                    let _ = spawn_card_into_hand(state, curse);
                }
            }
            for _ in 0..count {
                if state.is_over {
                    break;
                }
                if let Some(curse) = card_pod_from_id(CardId::BrokerCurse, false) {
                    let _ = card_effects::spawn_card_into_draw_pile_random(state, curse);
                }
            }
            for _ in 0..count {
                if state.is_over {
                    break;
                }
                if let Some(curse) = card_pod_from_id(CardId::BrokerCurse, false) {
                    let _ = card_effects::spawn_card_into_pile(
                        state,
                        curse,
                        card_effects::PileKind::Discard,
                    );
                }
            }
        }
        CardId::ClearanceSale => {
            // C# `ClearanceSale` (v1.6.7): draw until 1 (2 if upgraded) non-Curse
            // cards are drawn (handling `RoyalDuVu` auto-exhausting a drawn Curse).
            let target_non_curse = if upgraded { 2 } else { 1 };
            let mut non_curse_drawn = 0;
            for _ in 0..50 {
                if state.player.hand.len() >= sts2_core::cards::HAND_LIMIT || state.is_over {
                    break;
                }
                if state.player.draw.is_empty() && state.player.discard.is_empty() {
                    break;
                }
                let before_hand = state.player.hand.len();
                let before_exhaust = state.player.exhaust.len();
                let _ = draw_via_state(state, 1);
                if state.player.hand.len() > before_hand {
                    let drawn = state.player.hand[before_hand];
                    let is_curse = sts2_core::card_by_uid(&state.cards, drawn)
                        .is_some_and(|c| c.card_type == CardType::Curse);
                    if !is_curse {
                        non_curse_drawn += 1;
                        if non_curse_drawn >= target_non_curse {
                            break;
                        }
                    }
                } else if state.player.exhaust.len() <= before_exhaust {
                    break;
                }
            }
        }
        CardId::PolishUp => {
            // C# `PolishUp` (v1.6.7): upgrade 1 card in Hand (all cards in Hand when upgraded).
            if upgraded {
                let hand_uids: Vec<sts2_core::CardUid> = state.player.hand.to_vec();
                for uid in hand_uids {
                    let _ = sts2_core::card_effects::upgrade_card_uid(state, uid);
                }
            } else {
                // C# `BrokerCurse.cs:87-94`: unupgraded `BrokerCurse` IS upgradable to `BrokerCurse+`.
                let options =
                    hand_choice_options(state, |c| !c.upgraded && c.card_type != CardType::Status);
                match options.len() {
                    0 => {}
                    1 => {
                        if let Some(uid) = options[0].card_uid {
                            let _ = sts2_core::card_effects::upgrade_card_uid(state, uid);
                        }
                    }
                    _ => {
                        state.request_card_choice(
                            sts2_core::ChoiceKind::UpgradeInHand,
                            options,
                            1,
                            1,
                            false,
                        );
                    }
                }
            }
        }
        CardId::PolishingCloth => {
            if upgraded {
                let hand_uids: Vec<sts2_core::CardUid> = state.player.hand.to_vec();
                for uid in hand_uids {
                    let _ = sts2_core::card_effects::upgrade_card_uid(state, uid);
                }
            } else {
                let options =
                    hand_choice_options(state, |c| !c.upgraded && c.card_type != CardType::Status);
                match options.len() {
                    0 => {}
                    1 => {
                        if let Some(uid) = options[0].card_uid {
                            let _ = sts2_core::card_effects::upgrade_card_uid(state, uid);
                        }
                    }
                    _ => {
                        state.request_card_choice(
                            sts2_core::ChoiceKind::UpgradeInHand,
                            options,
                            1,
                            1,
                            false,
                        );
                    }
                }
            }
        }
        CardId::Restock => {
            let count = (draw.max(1) as usize).min(state.player.discard.len());
            if count == 0 {
                // No cards in discard pile.
            } else if state.player.discard.len() <= count {
                let uids: Vec<sts2_core::CardUid> = state.player.discard.drain(..).collect();
                for uid in uids {
                    state.player.draw.insert(0, uid);
                    sts2_core::cards::pin_top(&mut state.player, uid);
                }
            } else {
                let options: Vec<sts2_core::ChoiceOption> = state
                    .player
                    .discard
                    .iter()
                    .filter_map(|&uid| {
                        let card = sts2_core::card_by_uid(&state.cards, uid)?;
                        Some(sts2_core::ChoiceOption {
                            card_id: card.card_id,
                            upgraded: card.upgraded,
                            card_uid: Some(uid),
                            source_pile: Some(sts2_core::cards::PileKind::Discard),
                        })
                    })
                    .collect();
                if options.len() <= count {
                    let uids: Vec<sts2_core::CardUid> = state.player.discard.drain(..).collect();
                    for uid in uids {
                        state.player.draw.insert(0, uid);
                        sts2_core::cards::pin_top(&mut state.player, uid);
                    }
                } else {
                    state.request_card_choice(
                        sts2_core::ChoiceKind::PutBack,
                        options,
                        count as u8,
                        count as u8,
                        false,
                    );
                }
            }
        }
        CardId::Layaway => {
            if upgraded {
                for &uid in &state.player.hand {
                    if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, uid) {
                        card_effects::apply_retain_keyword(c);
                    }
                }
            } else {
                let mut options =
                    hand_choice_options(state, |c| !card_effects::card_retain_inst(c));
                if options.is_empty() {
                    options = hand_choice_options(state, |_| true);
                }
                match options.len() {
                    0 => {}
                    1 => {
                        if let Some(uid) = options[0].card_uid {
                            if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, uid) {
                                card_effects::apply_retain_keyword(c);
                            }
                        }
                    }
                    _ => {
                        state.request_card_choice(
                            sts2_core::ChoiceKind::ApplyRetainInHand,
                            options,
                            1,
                            1,
                            false,
                        );
                    }
                }
            }
        }
        CardId::CashIn => {
            open_hand_exhaust_choice(
                state,
                1,
                Some(sts2_core::PostChoiceEffect::BrokerCashInEnergy),
            );
        }
        CardId::Replica | CardId::Imitation => {
            let copies = draw.max(1).min(i32::from(u8::MAX)) as u8;
            let options = hand_choice_options(state, |c| {
                card_id == CardId::Imitation || broker::is_shady_goods(c.card_id)
            });
            if !options.is_empty() {
                let post_effect = if card_id == CardId::Imitation {
                    sts2_core::PostChoiceEffect::BrokerImitationClone(copies)
                } else {
                    sts2_core::PostChoiceEffect::CloneIntoHand(copies)
                };
                if options.len() == 1 {
                    if let Some(uid) = options[0].card_uid {
                        if card_id == CardId::Imitation {
                            if let Some(base_clone) = sts2_core::card_by_uid(&state.cards, uid)
                                .map(sts2_core::cards::Card::create_clone)
                            {
                                let _ = exhaust_card_uid(state, uid);
                                for _ in 0..copies {
                                    let mut copy = base_clone.create_clone();
                                    broker::strip_durability_for_combat_copy(&mut copy);
                                    let base_kw = copy.keyword_override.unwrap_or_else(|| {
                                        card_effects::registry_keyword_override(copy.card_id)
                                    });
                                    copy.keyword_override = Some(
                                        base_kw.with(sts2_core::cards::KeywordOverride::EXHAUST),
                                    );
                                    let new_uid = spawn_card_into_hand(state, copy);
                                    state.inherit_clone_flags(uid, new_uid);
                                }
                            }
                        } else {
                            state.clone_into_hand(uid, copies);
                        }
                    }
                } else {
                    state.open_hand_choice(sts2_core::PendingChoice {
                        kind: sts2_core::ChoiceKind::CloneChosenCardNextTurn,
                        options,
                        min_select: 1,
                        max_select: 1,
                        can_skip: false,
                        post_effect: Some(post_effect),
                        picked: smallvec::SmallVec::new(),
                    });
                }
            }
        }
        CardId::MasterRepair => {
            let rep = p.repair.max(2) + i32::from(upgraded);
            // C# `MasterRepair` (`オイル缶`): permanently removes itself from master deck.
            if let Some(c) = sts2_core::card_by_uid_mut(&mut state.cards, card_uid) {
                if state
                    .deck_link
                    .is_none_or(|link| link.deck_index_of(card_uid).is_some())
                {
                    c.set_combat_var(VarKey::BrokerDurability, MASTER_REPAIR_CONSUMED);
                }
            }
            // Include all non-broken durability cards (including unplayed ones whose var == 0).
            let mut options: Vec<sts2_core::ChoiceOption> = Vec::new();
            for &uid in state
                .player
                .hand
                .iter()
                .chain(state.player.draw.iter())
                .chain(state.player.discard.iter())
                .chain(state.player.exhaust.iter())
            {
                if !broker::card_has_durability(state, uid) {
                    continue;
                }
                if let Some(c) = sts2_core::card_by_uid(&state.cards, uid) {
                    if c.combat_var(VarKey::BrokerDurability) != -1 {
                        let source_pile = if state.player.hand.contains(&uid) {
                            sts2_core::cards::PileKind::Hand
                        } else if state.player.draw.contains(&uid) {
                            sts2_core::cards::PileKind::Draw
                        } else if state.player.discard.contains(&uid) {
                            sts2_core::cards::PileKind::Discard
                        } else {
                            sts2_core::cards::PileKind::Exhaust
                        };
                        options.push(sts2_core::ChoiceOption {
                            card_id: c.card_id,
                            upgraded: c.upgraded,
                            card_uid: Some(uid),
                            source_pile: Some(source_pile),
                        });
                    }
                }
            }
            match options.len() {
                0 => {}
                1 => {
                    if let Some(uid) = options[0].card_uid {
                        if let Some(c) = state.cards.iter_mut().find(|c| c.uid == uid) {
                            let max_d = max_durability(c.card_id);
                            let cur = c.combat_var(VarKey::BrokerDurability);
                            let eff = if cur <= 0 { max_d } else { cur };
                            c.set_combat_var(VarKey::BrokerDurability, (eff + rep).max(1));
                        }
                    }
                }
                _ => {
                    state.open_hand_choice(sts2_core::PendingChoice {
                        kind: sts2_core::ChoiceKind::UpgradeInHand,
                        options,
                        min_select: 1,
                        max_select: 1,
                        can_skip: false,
                        post_effect: Some(sts2_core::PostChoiceEffect::BrokerRepairCard(rep)),
                        picked: smallvec::SmallVec::new(),
                    });
                }
            }
        }
        CardId::GlassKnife | CardId::KeepStrike if draw > 0 => {
            let _ = draw_via_state(state, draw);
        }
        CardId::WriteOff => {
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            state.player.broker.next_turn_draw_penalty =
                state.player.broker.next_turn_draw_penalty.saturating_add(1);
        }
        _ => {}
    }

    // `Tsukumogami` can enchant targeted Shady Goods with `Inky` (v0.111.0+: apply Weak
    // to target; `enchantment_hooks.rs` only handles the pre-v0.111.0 +1 damage).
    if state.game_version >= sts2_core::GameVersion::V0_111_0 && !state.is_over {
        if let Some(tid) = target {
            let inky_amt = sts2_core::card_by_uid(&state.cards, card_uid)
                .map_or(0, |c| c.enchantment(sts2_core::cards::EnchantmentId::Inky));
            if inky_amt > 0
                && sts2_core::creature_by_id(&state.creatures, tid.0)
                    .is_some_and(|e| e.current_hp > 0)
            {
                apply_power_to_enemy(state, tid, PowerKind::Weak, inky_amt);
            }
        }
    }

    EffectResult::Resolved
}

#[inline]
fn apply_self_power(state: &mut CombatState, kind: PowerKind, amount: i32) {
    if amount <= 0 {
        return;
    }
    if let Some(pid) = state.player.creature_uid {
        apply_power_to_creature_cardless(state, pid, kind, amount);
    }
}

/// Register all 117 Broker single-player cards, spawn callbacks, and keyword
/// registries automatically derived from `BROKER_SPECS` (eliminating drift).
pub fn install_pool() {
    broker::register_spawn_callbacks(spawn_shady_callback, spawn_broker_card_callback);

    for spec_fn in BROKER_SPECS {
        let spec = spec_fn();
        card_effects::register(spec.id, play_broker_card as PlayCardFn);
        if spec.keywords.contains(CardKeywords::EXHAUST) {
            card_effects::register_card_exhausts(spec.id);
        }
        if spec.keywords.contains(CardKeywords::RETAIN) {
            card_effects::register_card_retain(spec.id);
        }
        if spec.keywords.contains(CardKeywords::ETHEREAL) {
            card_effects::register_card_ethereal(spec.id);
        }
        if spec.keywords.contains(CardKeywords::UNPLAYABLE) {
            card_effects::register_card_unplayable(spec.id);
        }
        if spec.keywords.contains(CardKeywords::INNATE) {
            card_effects::register_card_innate(spec.id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU32;
    use sts2_core::broker::{
        add_debt, broker_effective_cost_override, can_pay_card_energy, current_debt,
        on_enemy_turn_end, on_player_turn_end, on_player_turn_start_after_draw,
        player_power_amount, repay_debt_at_turn_start, spend_card_energy_or_borrow,
    };
    use sts2_core::card_effects::{
        apply_power_to_creature_cardless, card_ethereal_inst, card_exhausts_inst, card_innate_inst,
        card_retain_inst, exhaust_card_uid, spawn_card_into_hand,
    };
    use sts2_core::cards::{CardId, VarKey};
    use sts2_core::potions::CharacterId;
    use sts2_core::{
        apply, Action, CombatPhase, CombatState, MonsterKind, PowerKind, Relic, RelicKind,
    };

    use crate::cards::spec_index::card_pod_from_id;

    fn make_combat() -> CombatState {
        crate::cards::dispatch::ensure_installed();
        let mut state = CombatState::default();
        state.player.character = Some(CharacterId::Broker);
        state.player.max_hp = 75;
        state.player.current_hp = 75;
        state.player.energy = 3;
        state.player.max_energy = 3;
        state.round = 1;
        state.phase = CombatPhase::PlayerPlayPhase;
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

    fn add_power(state: &mut CombatState, kind: PowerKind, amount: i32) {
        let pid = state.player.creature_uid.unwrap();
        apply_power_to_creature_cardless(state, pid, kind, amount);
    }

    fn add_relic(state: &mut CombatState, kind: RelicKind) {
        let next_id = NonZeroU32::new(state.relics.len() as u32 + 1).unwrap();
        state.relics.push(Relic::new(next_id, kind));
    }

    #[test]
    fn broker_audit_upgrades_and_keywords() {
        crate::cards::dispatch::ensure_installed();
        // N1 + #9 + N6: upgrade deltas actually apply
        assert_eq!(
            card_pod_from_id(CardId::StrikeBroker, true)
                .unwrap()
                .base_damage,
            9
        );
        assert_eq!(
            card_pod_from_id(CardId::HiddenLedger, true)
                .unwrap()
                .base_cost(),
            0
        );
        assert!(card_innate_inst(
            &card_pod_from_id(CardId::SupplyRoute, true).unwrap()
        ));
        assert!(card_innate_inst(
            &card_pod_from_id(CardId::Backyard, true).unwrap()
        ));
        assert!(card_exhausts_inst(
            &card_pod_from_id(CardId::StockSort, false).unwrap()
        ));
        assert!(!card_exhausts_inst(
            &card_pod_from_id(CardId::StockSort, true).unwrap()
        ));
        let ft_u = card_pod_from_id(CardId::ForbiddenTome, true).unwrap();
        assert!(!card_ethereal_inst(&ft_u) && card_exhausts_inst(&ft_u));
        let ex_u = card_pod_from_id(CardId::Extravaganza, true).unwrap();
        assert!(!card_ethereal_inst(&ex_u) && card_exhausts_inst(&ex_u));

        // #8 + N12: zero drift between specs.rs and registry
        for id in [
            CardId::SilkVeil,
            CardId::StockSort,
            CardId::RustyFlurry,
            CardId::PreOpen,
        ] {
            assert!(
                card_exhausts_inst(&card_pod_from_id(id, false).unwrap()),
                "{id:?}"
            );
        }
        for id in [
            CardId::Replica,
            CardId::PawnRedemption,
            CardId::CashIn,
            CardId::LostCrown,
            CardId::LuckyMallet,
        ] {
            assert!(
                !card_exhausts_inst(&card_pod_from_id(id, false).unwrap()),
                "{id:?}"
            );
        }
        assert!(card_retain_inst(
            &card_pod_from_id(CardId::Futures, false).unwrap()
        ));
        assert!(!card_retain_inst(
            &card_pod_from_id(CardId::Safety, false).unwrap()
        ));
        assert!(card_ethereal_inst(
            &card_pod_from_id(CardId::ForbiddenTome, false).unwrap()
        ));
        assert!(card_ethereal_inst(
            &card_pod_from_id(CardId::Kaleidoscope, false).unwrap()
        ));
    }

    #[test]
    fn broker_audit_debt_rules_and_double_contract() {
        let mut cs = make_combat();
        let strike = card_pod_from_id(CardId::StrikeBroker, false).unwrap();
        let cash_adv = card_pod_from_id(CardId::CashAdvance, false).unwrap();
        let loan = card_pod_from_id(CardId::LoanStrike, false).unwrap();

        cs.player.energy = 1;
        // #1: non-Debt card cannot borrow
        assert!(!can_pay_card_energy(&cs, &strike, 2));
        // #2: IDebtCard can borrow across cap when debt < limit, spending 0E and adding full cost
        add_debt(&mut cs, 4);
        assert!(can_pay_card_energy(&cs, &cash_adv, 5));
        let borrowed = spend_card_energy_or_borrow(&mut cs, &cash_adv, 5);
        assert_eq!(borrowed, 5);
        assert_eq!(cs.player.energy, 1);
        assert_eq!(current_debt(&cs), 9);
        assert!(!can_pay_card_energy(&cs, &loan, 2));

        // #4: FreeDebt only applies to HasDebt cards
        let mut cs2 = make_combat();
        add_power(&mut cs2, PowerKind::FreeDebt, 1);
        assert_eq!(broker_effective_cost_override(&cs2, &strike, 1), 1);
        assert_eq!(broker_effective_cost_override(&cs2, &loan, 2), 0);

        // #7: PawnTicket x HiddenLedger draws 2 cards
        let mut cs3 = make_combat();
        add_relic(&mut cs3, RelicKind::PawnTicket);
        add_power(&mut cs3, PowerKind::HiddenLedger, 1);
        for _ in 0..4 {
            let _ =
                cs3.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        }
        add_debt(&mut cs3, 3);
        let hand_before = cs3.player.hand.len();
        let dec = repay_debt_at_turn_start(&mut cs3);
        assert_eq!(dec, 2);
        assert_eq!(cs3.player.hand.len(), hand_before + 2);

        // N2: DoubleContract returns Debt-paid card to Hand E2E via apply(PlayCard)
        let mut cs4 = make_combat();
        add_power(&mut cs4, PowerKind::DoubleContract, 1);
        cs4.player.energy = 1;
        let loan_uid = spawn_card_into_hand(
            &mut cs4,
            card_pod_from_id(CardId::LoanStrike, false).unwrap(),
        );
        let _ = apply(
            &mut cs4,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(cs4.player.energy, 1);
        assert_eq!(current_debt(&cs4), 2);
        assert!(cs4.player.hand.contains(&loan_uid));
    }

    #[test]
    fn broker_audit_e2e_mechanics() {
        // N2: VipElixir suppresses Exhaust without firing BlackBrazier
        let mut cs = make_combat();
        add_relic(&mut cs, RelicKind::BlackBrazier);
        add_power(&mut cs, PowerKind::VipElixir, 1);
        let po = spawn_card_into_hand(&mut cs, card_pod_from_id(CardId::PreOpen, false).unwrap());
        let _ = apply(
            &mut cs,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert!(cs.player.discard.contains(&po));
        assert!(!cs.player.exhaust.contains(&po));
        assert_eq!(cs.relics[0].counter, 0);

        // N3: BrokerCurse exhaust gives +1E ONLY (no draw)
        let mut cs2 = make_combat();
        for _ in 0..3 {
            let _ =
                cs2.add_card_to_draw_pile(card_pod_from_id(CardId::StrikeBroker, false).unwrap());
        }
        cs2.player.energy = 0;
        let bc = spawn_card_into_hand(
            &mut cs2,
            card_pod_from_id(CardId::BrokerCurse, false).unwrap(),
        );
        let _ = exhaust_card_uid(&mut cs2, bc);
        assert_eq!(cs2.player.energy, 1);
        assert_eq!(cs2.player.hand.len(), 0);

        // N4: ScatterShot X-cost
        let mut cs3 = make_combat();
        cs3.player.energy = 3;
        let _ = spawn_card_into_hand(
            &mut cs3,
            card_pod_from_id(CardId::ScatterShot, false).unwrap(),
        );
        let _ = apply(
            &mut cs3,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert_eq!(cs3.player.energy, 0);
        assert_eq!(current_debt(&cs3), 5);
        assert_eq!(enemy_hp(&cs3), 68);

        // N8: Broken RustyFlurry (EXHAUST) transforms to BrokerCurse and goes to HAND
        let mut cs4 = make_combat();
        let mut rf = card_pod_from_id(CardId::RustyFlurry, false).unwrap();
        rf.set_combat_var(VarKey::BrokerDurability, 1);
        let rf_uid = spawn_card_into_hand(&mut cs4, rf);
        let _ = apply(
            &mut cs4,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert!(cs4.player.hand.contains(&rf_uid));
        assert_eq!(
            cs4.cards[rf_uid.0.get() as usize - 1].card_id,
            CardId::BrokerCurse
        );

        // #3: MarginTrading fires on enemy turn end only
        let mut cs5 = make_combat();
        add_power(&mut cs5, PowerKind::MarginTrading, 4);
        cs5.player.block = 10;
        on_player_turn_end(&mut cs5);
        assert_eq!(player_power_amount(&cs5, PowerKind::BlockNextTurn), 0);
        cs5.player.block = 3;
        on_enemy_turn_end(&mut cs5);
        assert_eq!(player_power_amount(&cs5, PowerKind::BlockNextTurn), 3);

        // N9 + N13 + N16 + N20 + #6 + N15
        let mut cs6 = make_combat();
        let c1 = spawn_card_into_hand(
            &mut cs6,
            card_pod_from_id(CardId::BrokerCurse, false).unwrap(),
        );
        let _ = exhaust_card_uid(&mut cs6, c1);
        let _ = spawn_card_into_hand(
            &mut cs6,
            card_pod_from_id(CardId::Patchwork, false).unwrap(),
        );
        let _ = apply(
            &mut cs6,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs6), 89);

        let mut cs7 = make_combat();
        add_power(&mut cs7, PowerKind::Strength, 4);
        add_power(&mut cs7, PowerKind::RoughHandling, 50);
        let _ = spawn_card_into_hand(
            &mut cs7,
            card_pod_from_id(CardId::JunkDagger, false).unwrap(),
        );
        let _ = apply(
            &mut cs7,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert_eq!(enemy_hp(&cs7), 79);

        let mut cs8 = make_combat();
        let d1 = spawn_card_into_hand(
            &mut cs8,
            card_pod_from_id(CardId::StrikeBroker, false).unwrap(),
        );
        cs8.player.hand.retain(|u| *u != d1);
        cs8.player.discard.push(d1);
        let _ = spawn_card_into_hand(&mut cs8, card_pod_from_id(CardId::FlipOver, true).unwrap());
        let _ = apply(
            &mut cs8,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        assert!(cs8.player.hand.contains(&d1) && cs8.cards[d1.0.get() as usize - 1].upgraded);

        let mut cs9 = make_combat();
        let _ = spawn_card_into_hand(
            &mut cs9,
            card_pod_from_id(CardId::BulkPurchase, false).unwrap(),
        );
        let _ = apply(
            &mut cs9,
            Action::PlayCard {
                hand_index: 0,
                target: Some(0),
            },
        );
        assert!(cs9.pending_choice.is_none());
        assert_eq!(enemy_hp(&cs9), 87);
        let curses_in_hand = cs9
            .player
            .hand
            .iter()
            .filter(|&&u| {
                sts2_core::card_by_uid(&cs9.cards, u)
                    .is_some_and(|c| c.card_id == CardId::BrokerCurse)
            })
            .count();
        assert_eq!(curses_in_hand, 2);

        let mut cs10 = make_combat();
        cs10.player.energy = 10;
        let _ = spawn_card_into_hand(
            &mut cs10,
            card_pod_from_id(CardId::SpecialOrder, true).unwrap(),
        );
        let _ = apply(
            &mut cs10,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        let _ = spawn_card_into_hand(
            &mut cs10,
            card_pod_from_id(CardId::LuckyMallet, true).unwrap(),
        );
        let _ = apply(
            &mut cs10,
            Action::PlayCard {
                hand_index: 0,
                target: None,
            },
        );
        cs10.player.hand.clear();
        on_player_turn_start_after_draw(&mut cs10);
        assert_eq!(cs10.player.hand.len(), 2);
        for &uid in &cs10.player.hand {
            let c = &cs10.cards[uid.0.get() as usize - 1];
            assert!(c.upgraded);
            assert_eq!(sts2_core::broker::max_durability(c.card_id), 0);
            assert!(!matches!(c.card_id, CardId::AllIn | CardId::MasterRepair));
        }
    }
}
