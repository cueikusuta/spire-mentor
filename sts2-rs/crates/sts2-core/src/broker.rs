//! Broker Mod core mechanics: Debt (ツケ), Durability (耐久), Shady Goods (訳アリ品),
//! and combat hooks for all 31 single-player Broker Powers and 9 Relics.
//!
//! Mirrors `StS2-miko-mod/Broker/BrokerCode/`.

use std::sync::OnceLock;

use crate::cards::{Card, CardId, CardType, EnchantmentId, KeywordOverride, TargetType, VarKey};
use crate::hooks::ValueProps;
use crate::potions::CharacterId;
use crate::relics::RelicKind;
use crate::{CardEnergyCost, CardUid, CombatState, PowerKind};

/// Base Debt cap (`BrokerDebt.cs`: `BaseDebtLimit = 5`).
pub const BASE_DEBT_LIMIT: i32 = 5;

/// Sentinel value stored in `VarKey::BrokerDurability` for combat copies
/// whose durability was stripped (`Imitation` / generated copies).
pub const DURABILITY_STRIPPED: i32 = -2;

/// Sentinel value stored in `VarKey::BrokerDurability` on a played `MasterRepair`
/// card so `run_bridge::exit_combat` removes it permanently from `master_deck`.
pub const MASTER_REPAIR_CONSUMED: i32 = -3;

/// Callback installed by `sts2-content` to spawn `count` random Shady Goods
/// into the player's hand (`upgraded`, `cost_discount`, `add_retain`, `roll_discount_only`).
///
/// When `roll_discount_only` is true, `cost_discount` is used for the hybrid
/// weighted roll budget calculation (`TrickBox` / C# `ShadyGoodsFactory.AddRandomToHand`)
/// without applying an extra `-cost_discount` on the card itself.
type SpawnShadyFn = fn(&mut CombatState, usize, bool, i32, bool, bool);
/// Callback installed by `sts2-content` to spawn `count` random Broker reward
/// cards into the player's hand (`upgraded`, `zero_cost_this_turn`).
type SpawnBrokerCardFn = fn(&mut CombatState, usize, bool, bool);

/// Per-combat lightweight Broker Mod state (zero-alloc `Copy`).
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct BrokerCombatState {
    /// `LetterOfCredit`: whether this combat's first Debt repayment Energy waiver was used.
    pub letter_of_credit_used: bool,
    /// `AntiqueTrunk`: whether this combat's first Durability card replay was used.
    pub antique_trunk_used: bool,
    /// `RoyalDuVu`: whether this combat's first drawn Curse auto-exhaust+draw was used.
    pub royal_duvu_used: bool,
    /// `ForbiddenTomePower`: activated at the start of the NEXT turn after playing `ForbiddenTome`;
    /// replays every card played during that turn +1 time, then clears at turn end.
    pub forbidden_tome_active: bool,
    /// `DoubleContract`: number of Debt-paid cards returned to hand this turn.
    pub double_contract_returned_this_turn: u8,
    /// `VipTreatment` (ロッカー / Locker): `CardUid`s exiled this turn to return at next turn start with cost 0.
    pub locker_stored: [u32; 10],
    /// Number of valid entries in `locker_stored`.
    pub locker_stored_len: u8,
    /// Whether the currently resolving card play borrowed Debt (including `FreeDebt`).
    pub current_play_borrowed: bool,
    /// Actual cost spent on the currently resolving card play (Energy paid + Debt added;
    /// `0` when paid with `FreeDebt`/`VipElixir`). Read by `FireSale`.
    pub current_play_spent_cost: i32,
    /// Whether the currently resolving card play is protected by `VipElixirPower` (no Exhaust + no Durability loss).
    pub current_play_vip_protected: bool,
    /// Whether the currently resolving card play broke Durability (must transform to `BrokerCurse` and go to Hand).
    pub current_play_broke_durability: bool,
    /// `SpecialOrder+`: number of upgraded `SpecialOrder` stacks applied this combat.
    pub special_order_upgraded: u8,
    /// `LuckyMallet+`: number of upgraded `LuckyMallet` stacks applied this combat.
    pub lucky_mallet_upgraded: u8,
    /// `OnARoll`: independent per-turn play counter since `OnARoll` was applied.
    pub on_a_roll_counter: u8,
    /// `OnARoll`: ignore the initial `OnARoll` card play itself when first applied.
    pub on_a_roll_ignore_current: bool,
    /// Total Debt gained during this combat (used by `MassCollection`).
    pub debt_gained_this_combat: u16,
    /// Total Shady Goods generated via `ShadyGoodsFactory` this combat (used by `JunkStorm`).
    pub shady_goods_generated_this_combat: u16,
}

static SPAWN_SHADY_FN: OnceLock<SpawnShadyFn> = OnceLock::new();
static SPAWN_BROKER_CARD_FN: OnceLock<SpawnBrokerCardFn> = OnceLock::new();

/// Install `sts2-content` card-generation callbacks (idempotent).
pub fn register_spawn_callbacks(spawn_shady: SpawnShadyFn, spawn_broker_card: SpawnBrokerCardFn) {
    let _ = SPAWN_SHADY_FN.set(spawn_shady);
    let _ = SPAWN_BROKER_CARD_FN.set(spawn_broker_card);
}

#[inline]
pub fn player_has_relic(state: &CombatState, kind: RelicKind) -> bool {
    state.relics.iter().any(|r| r.kind == kind)
}

#[inline]
pub fn player_power_amount(state: &CombatState, kind: PowerKind) -> i32 {
    state.player_power_amount(kind)
}

/// Current Debt stacks (`PowerKind::BrokerDebt`) on the player.
#[inline]
#[must_use]
pub fn current_debt(state: &CombatState) -> i32 {
    state.player_power_amount(PowerKind::BrokerDebt).max(0)
}

/// Effective Debt cap for the player (`BrokerDebt.cs`):
/// - Base 5
/// - `+3` with `LetterOfCredit`
/// - `+2 * HiddenLedger` (folds C# `CreditLinePower(2)` granted by `HiddenLedger`)
/// - `×3` with `BlackCard`
#[inline]
#[must_use]
pub fn debt_limit(state: &CombatState) -> i32 {
    let mut cap = BASE_DEBT_LIMIT;
    if player_has_relic(state, RelicKind::LetterOfCredit) {
        cap += 3;
    }
    let hidden = player_power_amount(state, PowerKind::HiddenLedger);
    if hidden > 0 {
        cap += 2 * hidden;
    }
    if player_power_amount(state, PowerKind::BlackCard) > 0 {
        cap = cap.saturating_mul(3);
    }
    cap
}

/// Remaining Debt borrowing headroom for the player (`0` for non-Broker).
#[inline]
#[must_use]
pub fn available_borrowing_capacity(state: &CombatState) -> i32 {
    if state.player.character != Some(CharacterId::Broker) {
        return 0;
    }
    (debt_limit(state) - current_debt(state)).max(0)
}

/// Returns `true` if `card_id` implements C# `IDebtCard` (the 9 intrinsic Debt cards).
#[inline]
#[must_use]
pub const fn is_intrinsic_debt_card(card_id: CardId) -> bool {
    matches!(
        card_id,
        CardId::AllIn
            | CardId::CashAdvance
            | CardId::HushMoney
            | CardId::Installment
            | CardId::JointLiability
            | CardId::LoanStrike
            | CardId::MassSeizure
            | CardId::TripleLoan
            | CardId::WriteOff
    )
}

/// Returns `true` if `card` currently has Debt (`BrokerDebt.HasDebt`).
#[inline]
#[must_use]
pub fn card_has_debt(state: &CombatState, card: &Card) -> bool {
    if is_intrinsic_debt_card(card.card_id) {
        return true;
    }
    let is_x_cost =
        card.cost.base() < 0 && !matches!(card.card_type, CardType::Curse | CardType::Status);
    if is_x_cost || crate::card_effects::card_unplayable_inst(card) {
        return false;
    }
    if player_power_amount(state, PowerKind::BlackCard) > 0 {
        return true;
    }
    false
}

/// Returns `true` if `card` can be paid with Debt right now (`BrokerDebt.CanPlayWithDebt`):
/// requires `HasDebt(card)` AND `current_debt < debt_limit`.
/// Note: allows exceeding `debt_limit` on the play as long as `current_debt < debt_limit`.
#[inline]
#[must_use]
pub fn can_play_with_debt(state: &CombatState, card: &Card) -> bool {
    if !card_has_debt(state, card) {
        return false;
    }
    current_debt(state) < debt_limit(state)
}

/// Effective cost override for Broker powers (`FreeDebt`, `VipTreatment`, `VipElixir`).
#[inline]
#[must_use]
pub fn broker_effective_cost_override(state: &CombatState, card: &Card, base_cost: i32) -> i32 {
    if base_cost <= 0 {
        return base_cost;
    }
    if player_power_amount(state, PowerKind::FreeDebt) > 0 && card_has_debt(state, card) {
        return 0;
    }
    if state.player.character != Some(CharacterId::Broker) {
        return base_cost;
    }
    if player_power_amount(state, PowerKind::VipElixir) > 0 {
        return 0;
    }
    base_cost
}

/// Returns `true` if the player can pay `effective_cost` for `card` using Energy
/// or Broker Debt (`BrokerDebt.cs:139-151`).
#[inline]
#[must_use]
pub fn can_pay_card_energy(state: &CombatState, card: &Card, effective_cost: i32) -> bool {
    let cost = broker_effective_cost_override(state, card, effective_cost.max(0));
    if state.player.energy >= cost {
        return true;
    }
    can_play_with_debt(state, card)
}

/// Spend `effective_cost` for `card` from `state.player.energy`, or borrow the FULL
/// dynamic cost as `PowerKind::BrokerDebt` while spending `0` Energy
/// (matching C# `BrokerDebt.Spend` + `BrokerDebtEnergyCostPatch`).
/// Returns the amount of Debt added (`0` if paid with Energy or free buff).
pub fn spend_card_energy_or_borrow(
    state: &mut CombatState,
    card: &Card,
    effective_cost: i32,
) -> i32 {
    state.player.broker.current_play_borrowed = false;
    state.player.broker.current_play_spent_cost = 0;
    state.player.broker.current_play_vip_protected = false;
    state.player.broker.current_play_broke_durability = false;

    let raw_cost = effective_cost.max(0);
    let has_debt = card_has_debt(state, card);

    // C# `VipElixirPower.BeforeCardPlayed`: protects/consumes on every played card (including 0-cost).
    if state.player.character == Some(CharacterId::Broker)
        && player_power_amount(state, PowerKind::VipElixir) > 0
    {
        state.player.broker.current_play_vip_protected = true;
        decrement_player_power(state, PowerKind::VipElixir, 1);
    }

    // C# `BrokerDebt.Spend`: `useFreeDebt = freeDebtPower > 0 && HasDebt(card)`.
    // Sets `WasPlayedWithDebt = true` with `debtCost = 0` (triggers `DoubleContract`, not `FireSale`).
    let use_free_debt = player_power_amount(state, PowerKind::FreeDebt) > 0 && has_debt;
    if use_free_debt {
        decrement_player_power(state, PowerKind::FreeDebt, 1);
        state.player.broker.current_play_borrowed = true;
        state.player.broker.current_play_spent_cost = 0;
        return 0;
    }

    let free_by_vip = state.player.broker.current_play_vip_protected;
    if free_by_vip || raw_cost == 0 {
        state.player.broker.current_play_spent_cost = 0;
        return 0;
    }

    // Normal Energy payment if player has enough Energy.
    if state.player.energy >= raw_cost {
        state.player.energy -= raw_cost;
        state.player.broker.current_play_spent_cost = raw_cost;
        return 0;
    }

    // Debt payment (C# `BrokerDebt.Spend` + `BrokerDebtEnergyCostPatch`):
    // spends 0 Energy and adds the ENTIRE dynamic cost as Debt.
    if can_play_with_debt(state, card) {
        state.player.broker.current_play_borrowed = true;
        state.player.broker.current_play_spent_cost = raw_cost;
        add_debt(state, raw_cost);
        return raw_cost;
    }

    // Defensive fallback for non-Broker or forced plays.
    let paid = state.player.energy.max(0).min(raw_cost);
    state.player.energy -= paid;
    state.player.broker.current_play_spent_cost = paid;
    0
}

/// Add `amount` Debt (`PowerKind::BrokerDebt`) to the player and record cumulative
/// Debt gained this combat (`MassCollection`).
pub fn add_debt(state: &mut CombatState, amount: i32) {
    if amount <= 0 {
        return;
    }
    let Some(pid) = state.player.creature_uid else {
        return;
    };
    state.player.broker.debt_gained_this_combat = state
        .player
        .broker
        .debt_gained_this_combat
        .saturating_add(amount as u16);
    crate::card_effects::apply_power_to_creature_cardless(
        state,
        pid,
        PowerKind::BrokerDebt,
        amount,
    );
}

/// Reduce `PowerKind::BrokerDebt` on the player by up to `amount`, removing it at `0`.
/// Triggers `HiddenLedger` (+1 extra reduction per stack, non-reentrant),
/// `CompoundInterest` (+Strength per total Debt reduced), and `PawnTicket`
/// (draw 1 card per reduction event: 2 when `HiddenLedger` also reduced Debt,
/// matching `BrokerDebt.cs:244-316`).
pub fn reduce_debt(state: &mut CombatState, amount: i32) -> i32 {
    if amount <= 0 {
        return 0;
    }
    let cur = current_debt(state);
    if cur <= 0 {
        return 0;
    }
    let delta = amount.min(cur);
    decrement_player_power(state, PowerKind::BrokerDebt, delta);
    let mut total_decreased = delta;
    let mut reduction_events = 1i32;

    if !state.is_over {
        let hidden = player_power_amount(state, PowerKind::HiddenLedger);
        if hidden > 0 {
            let rem = current_debt(state);
            if rem > 0 {
                let extra = hidden.min(rem);
                decrement_player_power(state, PowerKind::BrokerDebt, extra);
                total_decreased += extra;
                reduction_events += 1;
            }
        }
        let compound = player_power_amount(state, PowerKind::CompoundInterest);
        if compound > 0 && total_decreased > 0 {
            if let Some(pid) = state.player.creature_uid {
                crate::card_effects::apply_power_to_creature_cardless(
                    state,
                    pid,
                    PowerKind::Strength,
                    compound * total_decreased,
                );
            }
        }
        let pawn_count = state
            .relics
            .iter()
            .filter(|r| r.kind == RelicKind::PawnTicket)
            .count() as i32;
        if pawn_count > 0 && reduction_events > 0 {
            let _ = crate::cards::draw_via_state(state, reduction_events * pawn_count);
        }
    }
    total_decreased
}

/// Decrement a player power by `delta`, removing it when `<= 0`.
pub fn decrement_player_power(state: &mut CombatState, kind: PowerKind, delta: i32) {
    if delta <= 0 {
        return;
    }
    let Some(puid) = state
        .player_power_uids()
        .into_iter()
        .find(|&u| state.powers.iter().any(|p| p.id == u.0 && p.kind == kind))
    else {
        return;
    };
    let cur = state
        .powers
        .iter()
        .find(|p| p.id == puid.0)
        .map_or(0, |p| p.amount);
    if cur <= delta {
        state.powers.retain(|p| p.id != puid.0);
        state.player.powers.retain(|u| *u != puid);
        if let Some(pid) = state.player.creature_uid {
            if let Some(c) = crate::creature_by_id_mut(&mut state.creatures, pid.0) {
                c.powers.retain(|u| *u != puid);
            }
        }
    } else if let Some(p) = state.powers.iter_mut().find(|p| p.id == puid.0) {
        p.amount = cur - delta;
    }
}

/// Remove a player power completely.
pub fn remove_player_power(state: &mut CombatState, kind: PowerKind) {
    let cur = player_power_amount(state, kind);
    if cur > 0 {
        decrement_player_power(state, kind, cur);
    }
}

/// Turn-start Debt auto-repayment (`BrokerDebtPower.AfterPlayerTurnStartEarly`):
/// repays 1 Debt and loses 1 Energy (0 Energy on first repayment with `LetterOfCredit`).
/// If the player has 0 Energy and no waiver, no Debt is repaid (`BrokerPowers.cs:46-54`).
pub fn repay_debt_at_turn_start(state: &mut CombatState) -> i32 {
    let debt = current_debt(state);
    if debt <= 0 {
        return 0;
    }
    let free_repay = player_has_relic(state, RelicKind::LetterOfCredit)
        && !state.player.broker.letter_of_credit_used;
    let repaid = if free_repay {
        1.min(debt)
    } else {
        1.min(debt.min(state.player.energy.max(0)))
    };
    if repaid <= 0 {
        return 0;
    }
    if free_repay {
        state.player.broker.letter_of_credit_used = true;
    } else {
        state.player.energy = (state.player.energy - repaid).max(0);
    }
    reduce_debt(state, repaid)
}

/// Early turn-start Broker hooks (`AfterPlayerTurnStartEarly`, before hand draw):
/// resets per-turn counters (`DoubleContract`, `VipTreatment`, `OnARoll`) and
/// arms `ForbiddenTome` for this turn.
pub fn on_player_turn_start_early(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    state.player.broker.double_contract_returned_this_turn = 0;
    state.player.broker.on_a_roll_counter = 0;
    state.player.broker.on_a_roll_ignore_current = false;
    if player_power_amount(state, PowerKind::ForbiddenTome) > 0 {
        state.player.broker.forbidden_tome_active = true;
    }
}

/// Post-draw turn-start Broker powers & relics (`AfterPlayerTurnStart` /
/// `AfterSideTurnStart`): `AppraisersLoupe`, `ReturnStock`, `SpecialOrder`,
/// `LuckyMallet`, `CashAdvance`.
/// (`GrandMerchant` rides `hooks::modify_hand_draw` so hand draw includes it.)
pub fn on_player_turn_start_after_draw(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    if state.round == 1 && player_has_relic(state, RelicKind::AppraisersLoupe) {
        spawn_shady_goods_to_hand(state, 2, true, 0, false);
    }
    let ret = player_power_amount(state, PowerKind::ReturnStock);
    if ret > 0 {
        for _ in 0..ret {
            if state.player.hand.len() >= crate::cards::HAND_LIMIT || state.is_over {
                break;
            }
            let candidates: smallvec::SmallVec<[usize; 8]> = state
                .player
                .exhaust
                .iter()
                .enumerate()
                .filter_map(|(i, &u)| {
                    crate::card_by_uid(&state.cards, u)
                        .filter(|c| c.card_id == CardId::BrokerCurse)
                        .map(|_| i)
                })
                .collect();
            if candidates.is_empty() {
                break;
            }
            let pick = state.rng.next_int_exclusive(0, candidates.len() as i32) as usize;
            let uid = state.player.exhaust.remove(candidates[pick]);
            state.player.hand.push(uid);
        }
    }
    let special = player_power_amount(state, PowerKind::SpecialOrder);
    if special > 0 {
        let upg_stacks = i32::from(state.player.broker.special_order_upgraded).min(special);
        for i in 0..special {
            if state.is_over {
                break;
            }
            spawn_shady_goods_to_hand(state, 1, i < upg_stacks, 0, true);
        }
    }
    let mallet = player_power_amount(state, PowerKind::LuckyMallet);
    if mallet > 0 {
        let upg_stacks = i32::from(state.player.broker.lucky_mallet_upgraded).min(mallet);
        if let Some(f) = SPAWN_BROKER_CARD_FN.get() {
            for i in 0..mallet {
                if state.is_over {
                    break;
                }
                f(state, 1, i < upg_stacks, true);
            }
        }
    }
    let cash_adv = player_power_amount(state, PowerKind::CashAdvance);
    if cash_adv > 0 {
        state.player.energy = state.player.energy.saturating_add(cash_adv);
    }
    // C# `VipTreatmentPower` (ロッカー / Locker):
    // 1. Return previously stored cards from Exhaust to Hand at cost 0 this turn.
    let stored_len = usize::from(state.player.broker.locker_stored_len)
        .min(state.player.broker.locker_stored.len());
    if stored_len > 0 {
        let mut stored = [0u32; 10];
        stored[..stored_len].copy_from_slice(&state.player.broker.locker_stored[..stored_len]);
        state.player.broker.locker_stored_len = 0;
        for &raw in &stored[..stored_len] {
            if state.player.hand.len() >= crate::cards::HAND_LIMIT || state.is_over {
                break;
            }
            let Some(nz) = std::num::NonZeroU32::new(raw) else {
                continue;
            };
            let uid = CardUid(nz);
            if let Some(pos) = state.player.exhaust.iter().position(|&u| u == uid) {
                state.player.exhaust.remove(pos);
                state.player.hand.push(uid);
                if let Some(card) = crate::card_by_uid_mut(&mut state.cards, uid) {
                    card.cost.set_this_turn(0, false);
                }
                on_card_entered_hand(state, uid);
            }
        }
    }
    // 2. For each Locker stack, choose 1 card in Hand to Exhaust (storing it for next turn) and draw 1.
    let locker = player_power_amount(state, PowerKind::VipTreatment);
    if locker > 0 && !state.player.hand.is_empty() && !state.is_over {
        trigger_locker_step(state, locker.min(i32::from(u8::MAX)) as u8);
    }
}

/// Record a card exiled by `VipTreatmentPower` (ロッカー / Locker) to return next turn at cost 0.
pub fn store_locker_card(state: &mut CombatState, card_uid: CardUid) {
    let len = usize::from(state.player.broker.locker_stored_len);
    if len < state.player.broker.locker_stored.len() {
        state.player.broker.locker_stored[len] = card_uid.0.get();
        state.player.broker.locker_stored_len = (len + 1) as u8;
    }
}

/// Execute remaining `VipTreatmentPower` (ロッカー / Locker) turn-start exhaust+draw steps.
/// When Hand has 1 card, auto-exhausts it without opening a choice; otherwise opens
/// [`crate::ChoiceKind::ExhaustFromHand`] with [`crate::PostChoiceEffect::BrokerLockerExhaust`].
pub fn trigger_locker_step(state: &mut CombatState, mut remaining: u8) {
    while remaining > 0 && !state.player.hand.is_empty() && !state.is_over {
        if state.pending_choice.is_some() {
            break;
        }
        if state.player.hand.len() == 1 {
            let uid = state.player.hand[0];
            let _ = crate::card_effects::exhaust_card_uid(state, uid);
            store_locker_card(state, uid);
            let _ = crate::cards::draw_via_state(state, 1);
            remaining -= 1;
        } else {
            let options: Vec<crate::ChoiceOption> = state
                .player
                .hand
                .iter()
                .filter_map(|&uid| {
                    let c = crate::card_by_uid(&state.cards, uid)?;
                    Some(crate::ChoiceOption {
                        card_id: c.card_id,
                        upgraded: c.upgraded,
                        card_uid: Some(uid),
                        source_pile: Some(crate::cards::PileKind::Hand),
                    })
                })
                .collect();
            if options.is_empty() {
                break;
            }
            state.open_hand_choice(crate::PendingChoice {
                kind: crate::ChoiceKind::ExhaustFromHand,
                options,
                min_select: 1,
                max_select: 1,
                can_skip: false,
                post_effect: Some(crate::PostChoiceEffect::BrokerLockerExhaust(remaining)),
                picked: smallvec::SmallVec::new(),
            });
            break;
        }
    }
}

/// Combined turn-start helper for direct unit tests (`broker_verify.rs`).
/// `combat_loop` calls [`on_player_turn_start_early`] before draw and
/// [`on_player_turn_start_after_draw`] after draw.
pub fn on_player_turn_start(state: &mut CombatState) {
    on_player_turn_start_early(state);
    let grand = player_power_amount(state, PowerKind::GrandMerchant);
    if grand > 0 && state.player.character == Some(CharacterId::Broker) && !state.is_over {
        let _ = crate::cards::draw_via_state(state, grand);
    }
    on_player_turn_start_after_draw(state);
}

/// Spawn `count` random Shady Goods into the player's hand, automatically applying
/// `SupplyRoute` (+extra copies, clamped to remaining hand space like C#
/// `ShadyGoodsFactory.ApplySupplyRouteBonus`) and tracking `shady_goods_generated_this_combat`.
/// (`BlankNote` and `Tsukumogami` fire automatically in [`on_card_entered_hand`].)
pub fn spawn_shady_goods_to_hand(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    cost_discount: i32,
    add_retain: bool,
) {
    spawn_shady_goods_to_hand_inner(state, count, upgraded, cost_discount, add_retain, false);
}

/// Variant for `TrickBox` where `cost_discount` biases the weighted roll without
/// mutating card cost twice (matching C# `TrickBox` + `ShadyGoodsFactory`).
pub fn spawn_shady_goods_to_hand_roll_budget(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    roll_discount: i32,
    add_retain: bool,
) {
    spawn_shady_goods_to_hand_inner(state, count, upgraded, roll_discount, add_retain, true);
}

fn spawn_shady_goods_to_hand_inner(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    cost_discount: i32,
    add_retain: bool,
    roll_discount_only: bool,
) {
    if count == 0 || state.is_over {
        return;
    }
    let extra = player_power_amount(state, PowerKind::SupplyRoute).max(0) as usize;
    let total = if extra > 0 {
        let hand_space = crate::cards::HAND_LIMIT.saturating_sub(state.player.hand.len());
        count.max(hand_space.min(count.saturating_add(extra)))
    } else {
        count
    };
    if let Some(f) = SPAWN_SHADY_FN.get() {
        f(
            state,
            total,
            upgraded,
            cost_discount,
            add_retain,
            roll_discount_only,
        );
    }
    state.player.broker.shady_goods_generated_this_combat = state
        .player
        .broker
        .shady_goods_generated_this_combat
        .saturating_add(total as u16);
}

/// Hook fired whenever ANY card enters the player's hand (`AfterCardChangedPiles`
/// -> `PileType.Hand`): triggers `Tsukumogami` (weighted random enchantment on
/// unenchanted Shady Goods) and `BlankNote` (+1 unpowered block per Shady Goods).
pub fn on_card_entered_hand(state: &mut CombatState, card_uid: CardUid) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    if !state.player.hand.contains(&card_uid) {
        return;
    }
    let idx = match (card_uid.0.get() as usize).checked_sub(1) {
        Some(i) if i < state.cards.len() => i,
        _ => return,
    };
    if !is_shady_goods(state.cards[idx].card_id) {
        return;
    }
    if player_power_amount(state, PowerKind::Tsukumogami) > 0
        && state.cards[idx].enchantments.is_empty()
    {
        apply_tsukumogami_to_card(state, idx);
    }
    if player_has_relic(state, RelicKind::BlankNote) {
        let _ = crate::card_effects::gain_block_player_unpowered(state, 1);
    }
}

/// `TsukumogamiPower` (`BrokerRarePowers.cs:89-155`): apply weighted random
/// eligible enchantment to an unenchanted Shady Goods card in `state.cards[idx]`.
fn apply_tsukumogami_to_card(state: &mut CombatState, idx: usize) {
    let c = &state.cards[idx];
    let kw = c
        .keyword_override
        .unwrap_or_else(|| crate::card_effects::registry_keyword_override(c.card_id));
    let is_retain = kw.contains(KeywordOverride::RETAIN);
    let is_exhaust = kw.contains(KeywordOverride::EXHAUST);
    let gains_block = c.base_block > 0;
    let is_attack = c.card_type == CardType::Attack;
    let is_power = c.card_type == CardType::Power;
    let is_targeted = c.target_type == TargetType::Enemy;
    let choices: [(EnchantmentId, i32, i32, bool); 11] = [
        (EnchantmentId::Adroit, 3, 4, true),
        (EnchantmentId::Swift, 1, 4, true),
        (EnchantmentId::Sown, 1, 4, true),
        (EnchantmentId::Glam, 1, 4, true),
        (EnchantmentId::Steady, 1, 4, !is_retain),
        (EnchantmentId::Sharp, 3, 4, is_attack),
        (EnchantmentId::Vigorous, 5, 4, is_attack),
        (EnchantmentId::Nimble, 3, 4, gains_block),
        (EnchantmentId::Inky, 1, 4, is_targeted && !is_power),
        (EnchantmentId::Instinct, 1, 1, is_attack),
        (EnchantmentId::SoulsPower, 1, 1, is_exhaust),
    ];
    let total_weight: i32 = choices.iter().filter(|ch| ch.3).map(|ch| ch.2).sum();
    if total_weight <= 0 {
        return;
    }
    let mut roll = state.rng.next_int_exclusive(0, total_weight);
    for &(eid, amt, w, ok) in &choices {
        if !ok {
            continue;
        }
        if roll < w {
            state.cards[idx].add_enchantment(eid, amt);
            break;
        }
        roll -= w;
    }
}

/// Hook fired after a card is drawn (`BlankNote`/`Tsukumogami`, `ChainOfCurses`, `RoyalDuVu`).
pub fn on_card_drawn(state: &mut CombatState, card_uid: CardUid) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    on_card_entered_hand(state, card_uid);
    let is_curse =
        crate::card_by_uid(&state.cards, card_uid).is_some_and(|c| c.card_type == CardType::Curse);
    if !is_curse {
        return;
    }
    if player_has_relic(state, RelicKind::RoyalDuVu)
        && !state.player.broker.royal_duvu_used
        && state.player.hand.contains(&card_uid)
    {
        state.player.broker.royal_duvu_used = true;
        let _ = crate::card_effects::exhaust_card_uid(state, card_uid);
        let _ = crate::cards::draw_via_state(state, 2);
    }
    if state.is_over {
        return;
    }
    // C# `ChainOfCursesPower.AfterCardDrawn` fires independently on every drawn Curse,
    // even when `RoyalDuVu` exhausted that Curse.
    let chain = player_power_amount(state, PowerKind::ChainOfCurses);
    if chain > 0 {
        let _ = crate::cards::draw_via_state(state, chain);
    }
}

/// Hook fired after a card is exhausted (`BrokerCurse`, `CurseBurst`, `CurseReturn`, `BlackBrazier`).
pub fn on_card_exhausted(
    state: &mut CombatState,
    card_uid: Option<CardUid>,
    card_id: Option<CardId>,
) {
    if state.is_over {
        return;
    }
    // C# `BrokerCurse.AfterCardExhausted` (`BrokerCurse.cs:71-80`):
    // grants +1 Energy (+2 if upgraded); does NOT draw cards.
    if card_id == Some(CardId::BrokerCurse) {
        let upgraded = card_uid
            .and_then(|u| crate::card_by_uid(&state.cards, u))
            .is_some_and(|c| c.upgraded);
        let gain = if upgraded { 2 } else { 1 };
        state.player.energy = state.player.energy.saturating_add(gain);
    }
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    let is_curse = card_uid
        .and_then(|u| crate::card_by_uid(&state.cards, u))
        .is_some_and(|c| c.card_type == CardType::Curse)
        || card_id == Some(CardId::BrokerCurse);
    if is_curse {
        let burst = player_power_amount(state, PowerKind::CurseBurst);
        if burst > 0 {
            let _ = crate::card_effects::deal_damage_to_all_alive_enemies(
                state,
                burst,
                ValueProps::UNPOWERED,
                None,
            );
        }
        // `CurseReturn` (`呪い返し`): whenever a Curse is exhausted, return
        // every `CurseReturn` in the discard pile to hand (up to max hand size 10).
        if !state.is_over && state.player.hand.len() < crate::cards::HAND_LIMIT {
            let mut returned: smallvec::SmallVec<[CardUid; 4]> = smallvec::SmallVec::new();
            let mut i = 0;
            while i < state.player.discard.len()
                && state.player.hand.len() + returned.len() < crate::cards::HAND_LIMIT
            {
                let uid = state.player.discard[i];
                let is_cr = crate::card_by_uid(&state.cards, uid)
                    .is_some_and(|c| c.card_id == CardId::CurseReturn);
                if is_cr {
                    state.player.discard.remove(i);
                    returned.push(uid);
                } else {
                    i += 1;
                }
            }
            for uid in returned {
                state.player.hand.push(uid);
            }
        }
    }
    // C# `BlackBrazier` (`BrokerRelics.cs:646-684`): persists ExhaustCount across
    // combats via `Relic.counter` (synced with `RunState.relic_counters` in `run_bridge`).
    if let Some(relic) = state
        .relics
        .iter_mut()
        .find(|r| r.kind == RelicKind::BlackBrazier)
    {
        relic.counter = relic.counter.max(0).saturating_add(1);
        if relic.counter >= 5 {
            relic.counter -= 5;
            state.player.energy = state.player.energy.saturating_add(1);
        }
    }
}

/// Hook fired after each Broker card play iteration finishes (`Connoisseur`,
/// `MoneyLaundering`, `BargainBlitz`, `FireSale`, `OnARoll`).
pub fn on_after_card_played(state: &mut CombatState, card_uid: CardUid, is_replay: bool) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    let Some(card_id) = crate::card_by_uid(&state.cards, card_uid).map(|c| c.card_id) else {
        return;
    };
    let is_shady = is_shady_goods(card_id);

    if is_shady {
        let conn = player_power_amount(state, PowerKind::Connoisseur);
        if conn > 0 {
            let _ = crate::card_effects::gain_block_player_unpowered(state, conn);
        }
        let ml = player_power_amount(state, PowerKind::MoneyLaundering);
        if ml > 0 {
            state.player.energy = state.player.energy.saturating_add(ml);
        }
        let bb = player_power_amount(state, PowerKind::BargainBlitz);
        if bb > 0 {
            if let Some(target_uid) = crate::card_effects::pick_random_alive_enemy(state) {
                let _ = crate::damage::apply_damage(
                    state,
                    crate::hooks::CreatureRef::Player,
                    target_uid,
                    bb,
                    ValueProps::UNPOWERED,
                    None,
                );
            }
        }
    }
    // C# `FireSalePower.AfterCardPlayed` (`BrokerRarePowers.cs:22-33`):
    // `spentCost = Resources.EnergyValue + (IsAutoPlay ? 0 : LastPlayDebtCost) >= 2`.
    let spent_cost = if is_replay {
        0
    } else {
        state.player.broker.current_play_spent_cost
    };
    if spent_cost >= 2 {
        let fs = player_power_amount(state, PowerKind::FireSale);
        if fs > 0 {
            let _ = crate::card_effects::deal_damage_to_all_alive_enemies(
                state,
                fs,
                ValueProps::UNPOWERED,
                None,
            );
        }
    }
    // C# `OnARollPower.AfterCardPlayed` (`BrokerRarePowers.cs:256-288`):
    // independent counter since power applied, ignoring the initial OnARoll card play.
    let roll = player_power_amount(state, PowerKind::OnARoll);
    if roll > 0 {
        if state.player.broker.on_a_roll_ignore_current {
            state.player.broker.on_a_roll_ignore_current = false;
        } else {
            state.player.broker.on_a_roll_counter =
                state.player.broker.on_a_roll_counter.saturating_add(1);
            if state.player.broker.on_a_roll_counter >= 5 {
                state.player.broker.on_a_roll_counter = 0;
                if let Some(pid) = state.player.creature_uid {
                    crate::card_effects::apply_power_to_creature_cardless(
                        state,
                        pid,
                        PowerKind::Strength,
                        roll,
                    );
                }
            }
        }
    }
}

/// Hook fired at end of player turn (`Backyard`, `HaggleDown`, plus clearing turn-only powers).
/// (`MarginTrading` fires at end of ENEMY turn in [`on_enemy_turn_end`].)
pub fn on_player_turn_end(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    let Some(pid) = state.player.creature_uid else {
        return;
    };
    let backyard = player_power_amount(state, PowerKind::Backyard);
    if backyard > 0 {
        let hand_cnt = state.player.hand.len() as i32;
        let total_block = backyard.saturating_mul(3i32.saturating_add(hand_cnt));
        if total_block > 0 {
            let _ = crate::card_effects::gain_block_player_unpowered(state, total_block);
        }
    }
    // C# `UnlimitedTab` (バブル / Bubble): while in Hand at player turn end, reduce cost by 1 this combat (floor 0).
    for &uid in &state.player.hand {
        if let Some(card) = crate::card_by_uid_mut(&mut state.cards, uid) {
            if card.card_id == CardId::UnlimitedTab && card.local_cost() > 0 {
                card.cost.add_this_combat(-1);
            }
        }
    }
    let haggle = player_power_amount(state, PowerKind::HaggleDown);
    if haggle > 0 && state.player.energy > 0 {
        let carry = state.player.energy.min(haggle);
        crate::card_effects::apply_power_to_creature_cardless(
            state,
            pid,
            PowerKind::EnergyNextTurn,
            carry,
        );
    }
    if state.player.broker.forbidden_tome_active {
        state.player.broker.forbidden_tome_active = false;
        remove_player_power(state, PowerKind::ForbiddenTome);
    }
    for kind in [
        PowerKind::DoubleDown,
        PowerKind::MoneyLaundering,
        PowerKind::BargainBlitz,
        PowerKind::VipElixir,
    ] {
        remove_player_power(state, kind);
    }
}

/// Hook fired at end of ENEMY turn (`MarginTradingPower.AfterSideTurnEnd`,
/// `BrokerRarePowers.cs:40-52`): carry up to `Amount` of remaining post-attack
/// Block into `BlockNextTurn`.
pub fn on_enemy_turn_end(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    if state.player.current_hp <= 0 || state.player.block <= 0 {
        return;
    }
    let Some(pid) = state.player.creature_uid else {
        return;
    };
    let margin = player_power_amount(state, PowerKind::MarginTrading);
    if margin > 0 {
        let carry = state.player.block.min(margin);
        crate::card_effects::apply_power_to_creature_cardless(
            state,
            pid,
            PowerKind::BlockNextTurn,
            carry,
        );
    }
}

/// Max durability for Broker cards that have durability (`MaxDurability > 0` in C#).
#[must_use]
pub const fn max_durability(card_id: CardId) -> i32 {
    match card_id {
        CardId::JunkDagger => 5,
        CardId::TatteredShield => 3,
        CardId::SawBlade => 5,
        CardId::SwingBell => 3,
        CardId::GlassKnife => 2,
        CardId::CashOut => 3,
        CardId::Layaway => 5,
        CardId::RustyFlurry => 5,
        CardId::MasterBlade => 3,
        CardId::TrickBox => 3,
        CardId::ClosedToday => 2,
        CardId::LastShot => 1,
        CardId::NightParade => 9,
        _ => 0,
    }
}

/// Returns `true` if the card instance `card_uid` currently has Durability
/// (matching C# `BrokerCard.HasDurability`: `MaxDurability > 0`, not a stripped
/// combat clone/dupe, and linked to master deck when `deck_link` is present).
#[inline]
#[must_use]
pub fn card_has_durability(state: &CombatState, card_uid: CardUid) -> bool {
    if let Some(link) = state.deck_link {
        if link.deck_index_of(card_uid).is_none() {
            return false;
        }
    }
    let Some(card) = crate::card_by_uid(&state.cards, card_uid) else {
        return false;
    };
    max_durability(card.card_id) > 0
        && card.combat_var(VarKey::IsDupe) == 0
        && card.combat_var(VarKey::BrokerDurability) != DURABILITY_STRIPPED
}

/// All 30 Shady Goods (訳アリ品) card IDs for random generation.
pub const SHADY_GOODS_IDS: &[CardId] = &[
    CardId::PocketWatch,
    CardId::BloodDagger,
    CardId::MirrorShield,
    CardId::HeavyWeight,
    CardId::PolishingCloth,
    CardId::Bookmark,
    CardId::ThrowingKnife,
    CardId::Amulet,
    CardId::PriceTag,
    CardId::Receipt,
    CardId::Firecracker,
    CardId::IncenseWood,
    CardId::BalanceScale,
    CardId::Hourglass,
    CardId::TripleNeedles,
    CardId::Chime,
    CardId::BrassShield,
    CardId::ForgedDeed,
    CardId::SkullUrn,
    CardId::TreasureChest,
    CardId::LostCrown,
    CardId::GuardianStatue,
    CardId::PowderKeg,
    CardId::HeavyHammer,
    CardId::ScapegoatDoll,
    CardId::LuckyMallet,
    CardId::Guillotine,
    CardId::ChainBomb,
    CardId::ForbiddenTome,
    CardId::Kaleidoscope,
];

#[inline]
#[must_use]
pub const fn is_shady_goods(card_id: CardId) -> bool {
    matches!(
        card_id,
        CardId::PocketWatch
            | CardId::BloodDagger
            | CardId::MirrorShield
            | CardId::HeavyWeight
            | CardId::PolishingCloth
            | CardId::Bookmark
            | CardId::ThrowingKnife
            | CardId::Amulet
            | CardId::PriceTag
            | CardId::Receipt
            | CardId::Firecracker
            | CardId::IncenseWood
            | CardId::BalanceScale
            | CardId::Hourglass
            | CardId::TripleNeedles
            | CardId::Chime
            | CardId::BrassShield
            | CardId::ForgedDeed
            | CardId::SkullUrn
            | CardId::TreasureChest
            | CardId::LostCrown
            | CardId::GuardianStatue
            | CardId::PowderKeg
            | CardId::HeavyHammer
            | CardId::ScapegoatDoll
            | CardId::LuckyMallet
            | CardId::Guillotine
            | CardId::ChainBomb
            | CardId::ForbiddenTome
            | CardId::Kaleidoscope
    )
}

/// Initialize durability on a `Card` if it has `max_durability > 0` and has not yet
/// been initialized.
pub fn init_card_durability(card: &mut Card) {
    let max_dur = max_durability(card.card_id);
    if max_dur > 0 && card.combat_var(VarKey::BrokerDurability) == 0 {
        card.set_combat_var(VarKey::BrokerDurability, max_dur);
    }
}

/// Restore durability to `max_durability` upon permanent upgrade (Smith / event),
/// matching `BrokerCard.RestoreDurabilityOnPermanentUpgrade`.
pub fn restore_durability_on_permanent_upgrade(card: &mut Card) {
    let max_dur = max_durability(card.card_id);
    if max_dur > 0 {
        let cur = card.combat_var(VarKey::BrokerDurability);
        if cur == 0 || (cur > 0 && cur < max_dur) {
            card.set_combat_var(VarKey::BrokerDurability, max_dur);
        }
    }
}

/// Strip durability from a combat-cloned or combat-generated copy
/// (`BrokerCard.StripDurabilityForCombatCopy`).
pub fn strip_durability_for_combat_copy(card: &mut Card) {
    if max_durability(card.card_id) > 0 {
        card.set_combat_var(VarKey::BrokerDurability, DURABILITY_STRIPPED);
    }
}

/// Consume 1 durability on a Broker card when played.
/// Respects `VipElixir` and `SilkVeil` (protects durability and consumes 1 stack instead).
/// Returns `true` if durability hit 0 and the card broke.
pub fn consume_durability_on_play(state: &mut CombatState, card_uid: CardUid) -> bool {
    if !card_has_durability(state, card_uid) {
        return false;
    }
    let max_dur = match crate::card_by_uid(&state.cards, card_uid) {
        Some(c) => max_durability(c.card_id),
        None => 0,
    };
    if max_dur <= 0 {
        return false;
    }
    if state.player.broker.current_play_vip_protected {
        return false;
    }
    if player_power_amount(state, PowerKind::SilkVeil) > 0 {
        decrement_player_power(state, PowerKind::SilkVeil, 1);
        return false;
    }
    let Some(card) = crate::card_by_uid_mut(&mut state.cards, card_uid) else {
        return false;
    };
    let cur = card.combat_var(VarKey::BrokerDurability);
    let cur = if cur <= 0 { max_dur } else { cur };
    let next = cur - 1;
    if next <= 0 {
        card.set_combat_var(VarKey::BrokerDurability, -1);
        true
    } else {
        card.set_combat_var(VarKey::BrokerDurability, next);
        false
    }
}

/// After a card with durability breaks on play, transform the combat copy into
/// `BrokerCurse` (matching `BrokerCard.cs:346-354`).
pub fn transform_broken_card_after_play(state: &mut CombatState, card_uid: CardUid) {
    let Some(card) = crate::card_by_uid_mut(&mut state.cards, card_uid) else {
        return;
    };
    if card.card_type == CardType::Power {
        return;
    }
    let upgraded = card.upgraded;
    card.card_id = CardId::BrokerCurse;
    card.card_type = CardType::Curse;
    card.cost = CardEnergyCost::new(-1);
    card.base_damage = 0;
    card.base_block = 0;
    card.upgraded = upgraded;
    card.keyword_override = None;
}

/// `AntiqueTrunk` (`BrokerRelics.cs`): the first card with Durability played each
/// combat is played an additional time (consuming Durability only once).
pub fn should_replay_via_antique_trunk(state: &mut CombatState, card_uid: CardUid) -> bool {
    if !state.is_over
        && player_has_relic(state, RelicKind::AntiqueTrunk)
        && !state.player.broker.antique_trunk_used
        && card_has_durability(state, card_uid)
    {
        state.player.broker.antique_trunk_used = true;
        true
    } else {
        false
    }
}

/// Number of Broker-specific extra replays for the currently resolving card play
/// (`AntiqueTrunk`, `DoubleDownPower`, `ForbiddenTomePower`).
/// Consumes `AntiqueTrunk` (once/combat) and `DoubleDown` (1 stack per Durability card).
/// Replays do NOT consume additional Durability (matching C# `ModifyCardPlayCount`).
pub fn broker_extra_replays_for_play(state: &mut CombatState, card_uid: CardUid) -> usize {
    if state.is_over {
        return 0;
    }
    let mut replays = 0usize;
    let has_dur = card_has_durability(state, card_uid);
    if should_replay_via_antique_trunk(state, card_uid) {
        replays += 1;
    }
    if has_dur && player_power_amount(state, PowerKind::DoubleDown) > 0 {
        decrement_player_power(state, PowerKind::DoubleDown, 1);
        replays += 1;
    }
    if state.player.broker.forbidden_tome_active {
        replays += 1;
    }
    replays
}

/// Snapshot & clear per-play disposal flags when the played card leaves `Play`
/// (in `finish_card_play` or `flush_played_cards_after_choice`).
/// Returns `(broke_durability, vip_no_exhaust, was_borrowed)`.
#[inline]
pub fn take_play_disposal_flags(state: &mut CombatState) -> (bool, bool, bool) {
    let broke = state.player.broker.current_play_broke_durability;
    let no_exh = state.player.broker.current_play_vip_protected;
    let borrowed = state.player.broker.current_play_borrowed;
    state.player.broker.current_play_broke_durability = false;
    state.player.broker.current_play_vip_protected = false;
    state.player.broker.current_play_borrowed = false;
    state.player.broker.current_play_spent_cost = 0;
    (broke, no_exh, borrowed)
}

/// `DoubleContractPower`: return the first `Amount` Debt-paid non-Power card(s)
/// per turn from Discard back to Hand (after disposal moves the card to Discard).
pub fn try_return_via_double_contract(state: &mut CombatState, card_uid: CardUid) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    let Some(card_type) = crate::card_by_uid(&state.cards, card_uid).map(|c| c.card_type) else {
        return;
    };
    if card_type == CardType::Power {
        return;
    }
    let dc = player_power_amount(state, PowerKind::DoubleContract);
    if dc > 0
        && i32::from(state.player.broker.double_contract_returned_this_turn) < dc
        && state.player.hand.len() < crate::cards::HAND_LIMIT
    {
        if let Some(pos) = state.player.discard.iter().position(|&u| u == card_uid) {
            state.player.discard.remove(pos);
            state.player.hand.push(card_uid);
            state.player.broker.double_contract_returned_this_turn = state
                .player
                .broker
                .double_contract_returned_this_turn
                .saturating_add(1);
            on_card_entered_hand(state, card_uid);
        }
    }
}

/// Post-play-disposal helper retained for direct unit tests (`broker_verify.rs`):
/// - `VipElixirPower` / `VipTreatmentPower`: redirects Exhaust-bound protected cards to Discard.
/// - `DoubleContractPower`: returns the first `Amount` Debt-paid non-Power card(s)
///   per turn from Discard back to Hand.
pub fn on_play_finished(state: &mut CombatState, card_uid: CardUid) {
    let (_broke, vip_no_exhaust, was_borrowed) = take_play_disposal_flags(state);
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    let Some(card_type) = crate::card_by_uid(&state.cards, card_uid).map(|c| c.card_type) else {
        return;
    };
    if vip_no_exhaust && card_type != CardType::Power {
        if let Some(pos) = state.player.exhaust.iter().position(|&u| u == card_uid) {
            state.player.exhaust.remove(pos);
            state.player.discard.push(card_uid);
        }
    }
    if was_borrowed && card_type != CardType::Power {
        try_return_via_double_contract(state, card_uid);
    }
}

/// `RepairKit` (`BrokerRelics.cs`): after healing at a Rest Site, increase
/// Durability by +2 on one deck card with Durability (chooses the lowest current
/// durability card).
pub fn on_rest_site_heal(master_deck: &mut [Card]) {
    let mut best_idx: Option<usize> = None;
    let mut best_dur = i32::MAX;
    for (i, card) in master_deck.iter().enumerate() {
        let max_d = max_durability(card.card_id);
        if max_d <= 0 {
            continue;
        }
        let cur = card.combat_var(VarKey::BrokerDurability);
        let eff = if cur <= 0 { max_d } else { cur };
        if eff < best_dur {
            best_dur = eff;
            best_idx = Some(i);
        }
    }
    if let Some(idx) = best_idx {
        master_deck[idx].set_combat_var(VarKey::BrokerDurability, best_dur + 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroU32;

    #[test]
    fn broker_combat_eval_handles_sparse_card_uids() {
        let mut state = CombatState::default();
        state.player.character = Some(crate::potions::CharacterId::Broker);
        state.player.current_hp = 70;
        state.player.max_hp = 70;

        let baseline = crate::broker_combat_eval_normalized(&state);

        // Place a BrokerCurse in hand with a sparse UID (9001) stored at index 0.
        let sparse_uid = CardUid(NonZeroU32::new(9001).expect("non-zero"));
        let mut curse = crate::cards::Card::pod_defaults();
        curse.uid = sparse_uid;
        curse.card_id = CardId::BrokerCurse;
        curse.card_type = crate::cards::CardType::Curse;
        state.cards.push(curse);
        state.player.hand.push(sparse_uid);

        let with_curse = crate::broker_combat_eval_normalized(&state);
        assert!(
            with_curse < baseline,
            "sparse-UID BrokerCurse must be penalized by leaf eval: with_curse={with_curse}, baseline={baseline}"
        );
    }

    #[test]
    fn consume_durability_and_transform_handles_sparse_uid() {
        let mut state = CombatState::default();
        state.player.character = Some(crate::potions::CharacterId::Broker);
        let sparse_uid = CardUid(NonZeroU32::new(9002).expect("non-zero"));
        let mut card = crate::cards::Card::pod_defaults();
        card.uid = sparse_uid;
        card.card_id = CardId::SawBlade;
        card.card_type = crate::cards::CardType::Attack;
        card.set_combat_var(VarKey::BrokerDurability, 1);
        state.cards.push(card);
        state.player.hand.push(sparse_uid);

        assert!(
            consume_durability_on_play(&mut state, sparse_uid),
            "durability=1 sparse-UID card must break on play"
        );
        transform_broken_card_after_play(&mut state, sparse_uid);
        let transformed = crate::card_by_uid(&state.cards, sparse_uid).expect("card present");
        assert_eq!(transformed.card_id, CardId::BrokerCurse);
        assert_eq!(transformed.card_type, crate::cards::CardType::Curse);
    }

    #[test]
    fn broker_hooks_handle_sparse_uids_and_royal_duvu_chain_of_curses() {
        let mut state = CombatState::default();
        state.player.character = Some(crate::potions::CharacterId::Broker);
        state.player.current_hp = 70;
        state.player.max_hp = 70;
        state.relics.push(crate::Relic::new(
            NonZeroU32::new(1).expect("non-zero"),
            RelicKind::RoyalDuVu,
        ));
        for (raw_id, kind, amt) in [
            (1u32, PowerKind::ChainOfCurses, 1),
            (2u32, PowerKind::Connoisseur, 4),
            (3u32, PowerKind::ReturnStock, 1),
        ] {
            let nz = NonZeroU32::new(raw_id).expect("non-zero");
            state.powers.push(crate::Power::new(nz, kind, amt));
            state.player.powers.push(crate::PowerUid(nz));
        }

        let curse_uid = CardUid(NonZeroU32::new(9010).expect("non-zero"));
        let mut curse = crate::cards::Card::pod_defaults();
        curse.uid = curse_uid;
        curse.card_id = CardId::BrokerCurse;
        curse.card_type = CardType::Curse;
        state.cards.push(curse);
        state.player.hand.push(curse_uid);

        let cr_uid = CardUid(NonZeroU32::new(9020).expect("non-zero"));
        let mut cr = crate::cards::Card::pod_defaults();
        cr.uid = cr_uid;
        cr.card_id = CardId::CurseReturn;
        cr.card_type = CardType::Attack;
        state.cards.push(cr);
        state.player.discard.push(cr_uid);

        for raw in [9031u32, 9032, 9033] {
            let u = CardUid(NonZeroU32::new(raw).expect("non-zero"));
            let mut c = crate::cards::Card::pod_defaults();
            c.uid = u;
            c.card_id = CardId::StrikeBroker;
            c.card_type = CardType::Attack;
            state.cards.push(c);
            state.player.draw.push(u);
        }

        // 1. on_card_drawn: RoyalDuVu exhausts curse_uid (+2 draw) AND ChainOfCurses draws +1,
        //    and exhausting the curse returns sparse-UID CurseReturn from discard to hand.
        on_card_drawn(&mut state, curse_uid);
        assert!(state.player.exhaust.contains(&curse_uid));
        assert!(state.player.hand.contains(&cr_uid));
        assert_eq!(
            state.player.draw.len(),
            0,
            "RoyalDuVu (+2) and ChainOfCurses (+1) must both draw on the first Curse"
        );

        // 2. on_after_card_played: sparse-UID Shady Goods card triggers Connoisseur (+4 Block).
        let shady_uid = CardUid(NonZeroU32::new(9040).expect("non-zero"));
        let mut shady = crate::cards::Card::pod_defaults();
        shady.uid = shady_uid;
        shady.card_id = CardId::ThrowingKnife;
        shady.card_type = CardType::Attack;
        state.cards.push(shady);
        let block_before = state.player.block;
        on_after_card_played(&mut state, shady_uid, false);
        assert_eq!(state.player.block, block_before + 4);

        // 3. on_player_turn_start_after_draw: ReturnStock returns sparse-UID BrokerCurse from exhaust.
        state.player.hand.clear();
        on_player_turn_start_after_draw(&mut state);
        assert!(state.player.hand.contains(&curse_uid));
    }
}
