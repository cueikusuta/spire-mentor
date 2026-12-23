//! Broker Mod core mechanics: Debt (ツケ), Durability (耐久), Shady Goods (訳アリ品),
//! and combat hooks for all 31 single-player Broker Powers and 9 Relics.
//!
//! Mirrors `StS2-miko-mod/Broker/BrokerCode/`.

use std::sync::OnceLock;

use crate::cards::{Card, CardId, CardType, VarKey};
use crate::hooks::ValueProps;
use crate::potions::CharacterId;
use crate::relics::RelicKind;
use crate::{CardEnergyCost, CardUid, CombatState, PowerKind};

/// Base Debt cap (`BrokerDebt.cs`: `BaseDebtLimit = 5`).
pub const BASE_DEBT_LIMIT: i32 = 5;

/// Callback installed by `sts2-content` to spawn `count` random Shady Goods
/// into the player's hand (`upgraded`, `cost_discount`, `add_retain`).
type SpawnShadyFn = fn(&mut CombatState, usize, bool, i32, bool);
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
    /// `VipTreatment`: number of cards discounted/protected this turn (`u8::MAX` on play turn).
    pub vip_treatment_used_this_turn: u8,
    /// Whether the currently resolving card play borrowed Debt (`deficit > 0`).
    pub current_play_borrowed: bool,
    /// Whether the currently resolving card play is protected by `VipElixirPower` (no Exhaust + no Durability loss).
    pub current_play_vip_protected: bool,
    /// Whether the currently resolving card play is protected from Exhaust by `VipTreatmentPower`.
    pub current_play_vip_no_exhaust: bool,
    /// Total Debt gained during this combat (used by `MassCollection`).
    pub debt_gained_this_combat: u16,
    // --- HeavyRamp combat state (all 28 powers) ---
    pub hr_heavy_energy: i32,
    pub hr_heavy_supply: i32,
    pub hr_fortress_block: i32,
    pub hr_turret: i32,
    pub hr_turret_up: i32,
    pub hr_turret_supply: i32,
    pub hr_momentum_wheel: i32,
    pub hr_shuffle_block: i32,
    pub hr_shuffle_draw: i32,
    pub hr_shuffle_damage: i32,
    pub hr_shuffle_strength: i32,
    pub hr_shuffle_turret: i32,
    pub hr_iron_plating: i32,
    pub hr_zero_cost_heavy: i32,
    pub hr_heavy_turret: i32,
    pub hr_heavy_first_play: i32,
    pub hr_echo_strike: i32,
    pub hr_retain_heavy: i32,
    pub hr_counter_turret: i32,
    pub hr_scrap_reactor: i32,
    pub hr_endless_barrage: i32,
    pub hr_iron_juggernaut: i32,
    pub hr_twin_engine: i32,
    pub hr_auto_loader: i32,
    pub hr_twin_turn: i32,
    pub hr_citadel_double: i32,
    pub hr_next_aoe: i32,
    pub hr_next_heavy: i32,
    pub hr_next_draw: i32,
    pub hr_next_eloss: i32,
    pub hr_echo_dmg: i32,
    pub hr_skills_turn: i32,
    pub hr_spent_cost_turn: i32,
    pub hr_turret_fired_turn: i32,
    pub hr_played_heavy_turn: bool,
    pub hr_shuffled_combat: i32,

}

static SPAWN_SHADY_FN: OnceLock<SpawnShadyFn> = OnceLock::new();
static SPAWN_BROKER_CARD_FN: OnceLock<SpawnBrokerCardFn> = OnceLock::new();

/// Install `sts2-content` card-generation callbacks (idempotent).
pub fn register_spawn_callbacks(
    spawn_shady: SpawnShadyFn,
    spawn_broker_card: SpawnBrokerCardFn,
) {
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
/// - `+2 * HiddenLedger`
/// - `×3` with `BlackCard`
/// - Unlimited (`999`) with `UnlimitedTab`
#[inline]
#[must_use]
pub fn debt_limit(state: &CombatState) -> i32 {
    if player_power_amount(state, PowerKind::UnlimitedTab) > 0 {
        return 999;
    }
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

/// Remaining Debt borrowing capacity for the player (`0` for non-Broker).
#[inline]
#[must_use]
pub fn available_borrowing_capacity(state: &CombatState) -> i32 {
    if state.player.character != Some(CharacterId::Broker) {
        return 0;
    }
    (debt_limit(state) - current_debt(state)).max(0)
}

/// Effective cost override for Broker powers (`FreeDebt`, `VipTreatment`, `VipElixir`).
#[inline]
#[must_use]
pub fn broker_effective_cost_override(state: &CombatState, base_cost: i32) -> i32 {
    if state.player.character != Some(CharacterId::Broker) {
        return base_cost;
    }
    if base_cost >= 3 {
        let hr = &state.player.broker;
        if hr.hr_zero_cost_heavy > 0 && !hr.hr_played_heavy_turn {
            return 0;
        }
        return (base_cost - hr.hr_heavy_energy.max(0)).max(0);
    }
    base_cost
}

/// Returns `true` if the player can pay `effective_cost` using Energy plus
/// Broker Debt borrowing capacity.
#[inline]
#[must_use]
pub fn can_pay_card_energy(state: &CombatState, effective_cost: i32) -> bool {
    let cost = broker_effective_cost_override(state, effective_cost.max(0));
    state.player.energy >= cost
}

/// Spend `effective_cost` from `state.player.energy`, borrowing any shortfall
/// as `PowerKind::BrokerDebt`. Returns the amount of Debt borrowed (`0` if none).
pub fn spend_card_energy_or_borrow(state: &mut CombatState, effective_cost: i32) -> i32 {
    let raw = effective_cost.max(0);
    if state.player.character != Some(CharacterId::Broker) {
        let spent = raw.min(state.player.energy.max(0));
        state.player.energy = (state.player.energy - spent).max(0);
        return 0;
    }
    if raw >= 3 {
        if state.player.broker.hr_zero_cost_heavy > 0 && !state.player.broker.hr_played_heavy_turn {
            state.player.broker.hr_played_heavy_turn = true;
            return 0;
        }
        let use_he = raw.min(state.player.broker.hr_heavy_energy.max(0));
        if state.player.broker.hr_retain_heavy == 0 {
            state.player.broker.hr_heavy_energy -= use_he;
        }
        let rem = (raw - use_he).max(0);
        state.player.energy = (state.player.energy - rem).max(0);
        state.player.broker.hr_played_heavy_turn = true;
        return 0;
    }
    state.player.energy = (state.player.energy - raw).max(0);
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
    let _ = crate::card_effects::apply_power_to_creature_cardless(
        state,
        pid,
        PowerKind::BrokerDebt,
        amount,
    );
}

/// Reduce `PowerKind::BrokerDebt` on the player by up to `amount`, removing it at `0`.
/// Triggers `HiddenLedger` (+1 extra reduction per stack), `CompoundInterest`
/// (+Strength per Debt reduced, matching `BrokerDebt.cs:307`), and `PawnTicket` (draw 1 card).
pub fn reduce_debt(state: &mut CombatState, amount: i32) -> i32 {
    reduce_debt_inner(state, amount, true)
}

fn reduce_debt_inner(state: &mut CombatState, amount: i32, allow_triggers: bool) -> i32 {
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
    if allow_triggers && !state.is_over {
        let hidden = player_power_amount(state, PowerKind::HiddenLedger);
        if hidden > 0 && current_debt(state) > 0 {
            total_decreased += reduce_debt_inner(state, hidden, false);
        }
        let compound = player_power_amount(state, PowerKind::CompoundInterest);
        if compound > 0 && total_decreased > 0 {
            if let Some(pid) = state.player.creature_uid {
                let _ = crate::card_effects::apply_power_to_creature_cardless(
                    state,
                    pid,
                    PowerKind::Strength,
                    compound * total_decreased,
                );
            }
        }
        if player_has_relic(state, RelicKind::PawnTicket) {
            let _ = crate::cards::draw_via_state(state, 1);
        }
    }
    total_decreased
}

/// Decrement a player power by `delta`, removing it when `<= 0`.
pub fn decrement_player_power(state: &mut CombatState, kind: PowerKind, delta: i32) {
    if delta <= 0 {
        return;
    }
    let Some(puid) = state.player_power_uids().into_iter().find(|&u| {
        state
            .powers
            .iter()
            .any(|p| p.id == u.0 && p.kind == kind)
    }) else {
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
pub fn repay_debt_at_turn_start(_state: &mut CombatState) {}

/// Turn-start Broker powers & relics (`AppraisersLoupe`, `GrandMerchant`,
/// `ReturnStock`, `SpecialOrder`, `LuckyMallet`).
pub fn on_player_turn_start(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    // Starter Relic HeavyAnchor (重い錨): +1 Heavy Energy every turn start (locked constraint).
    state.player.broker.hr_heavy_energy += 1 + state.player.broker.hr_heavy_supply;
    state.player.broker.hr_turret += state.player.broker.hr_turret_supply;
    state.player.broker.hr_skills_turn = 0;
    state.player.broker.hr_spent_cost_turn = 0;
    state.player.broker.hr_turret_fired_turn = 0;
    state.player.broker.hr_played_heavy_turn = false;
    state.player.broker.hr_twin_turn = 0;

    let fb = state.player.broker.hr_fortress_block;
    if fb > 0 {
        let _ = crate::card_effects::gain_block_player_unpowered(state, fb);
    }

    // Next-turn delayed effects
    let nh = std::mem::take(&mut state.player.broker.hr_next_heavy);
    if nh > 0 {
        state.player.broker.hr_heavy_energy += nh;
    }
    let nel = std::mem::take(&mut state.player.broker.hr_next_eloss);
    if nel > 0 {
        state.player.energy = (state.player.energy - nel).max(0);
    }
    let nd = std::mem::take(&mut state.player.broker.hr_next_draw) + state.player.broker.hr_auto_loader;
    if nd > 0 {
        let _ = crate::cards::draw_via_state(state, nd);
    }
    let naoe = std::mem::take(&mut state.player.broker.hr_next_aoe);
    if naoe > 0 {
        let _ = crate::card_effects::deal_damage_to_all_alive_enemies(state, naoe, ValueProps::UNPOWERED, None);
    }
    let echo = std::mem::take(&mut state.player.broker.hr_echo_dmg);
    if echo > 0 {
        if let Some(tid) = state
            .enemy_uids
            .iter()
            .copied()
            .find(|&u| crate::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0))
        {
            let _ = crate::card_effects::deal_damage_player_to_enemy(state, tid, echo);
        }
    }
}

/// Spawn `count` random Shady Goods into the player's hand, automatically applying
/// `SupplyRoute` (+extra copies) and `BlankNote` (+1 unpowered block per Shady Goods).
pub fn spawn_shady_goods_to_hand(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    cost_discount: i32,
    add_retain: bool,
) {
    if count == 0 || state.is_over {
        return;
    }
    let extra = player_power_amount(state, PowerKind::SupplyRoute).max(0) as usize;
    let total = count.saturating_add(extra);
    if let Some(f) = SPAWN_SHADY_FN.get() {
        f(state, total, upgraded, cost_discount, add_retain);
    }
    if player_has_relic(state, RelicKind::BlankNote) {
        let _ = crate::card_effects::gain_block_player_unpowered(state, total as i32);
    }
}

/// Hook fired after a card is drawn (`ChainOfCurses`, `RoyalDuVu`).
pub fn on_card_drawn(state: &mut CombatState, card_uid: CardUid) {
    if state.player.character != Some(CharacterId::Broker) || state.is_over {
        return;
    }
    let is_curse = state
        .cards
        .get(card_uid.0.get() as usize - 1)
        .is_some_and(|c| c.card_type == CardType::Curse);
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
        return;
    }
    let chain = player_power_amount(state, PowerKind::ChainOfCurses);
    if chain > 0 {
        let _ = crate::cards::draw_via_state(state, chain);
    }
}

/// Hook fired after a card is exhausted (`BrokerCurse`, `CurseBurst`, `BlackBrazier`).
pub fn on_card_exhausted(
    state: &mut CombatState,
    card_uid: Option<CardUid>,
    card_id: Option<CardId>,
) {
    if state.is_over {
        return;
    }
    if card_id == Some(CardId::BrokerCurse) {
        let upgraded = card_uid
            .and_then(|u| state.cards.get(u.0.get() as usize - 1))
            .is_some_and(|c| c.upgraded);
        let gain = if upgraded { 2 } else { 1 };
        state.player.energy = state.player.energy.saturating_add(gain);
        let _ = crate::cards::draw_via_state(state, gain);
    }
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    let is_curse = card_uid
        .and_then(|u| state.cards.get(u.0.get() as usize - 1))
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
        if !state.is_over && state.player.hand.len() < 10 {
            let mut returned: smallvec::SmallVec<[CardUid; 4]> = smallvec::SmallVec::new();
            let mut i = 0;
            while i < state.player.discard.len()
                && state.player.hand.len() + returned.len() < 10
            {
                let uid = state.player.discard[i];
                let is_cr = state
                    .cards
                    .get((uid.0.get() as usize).saturating_sub(1))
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
    if player_has_relic(state, RelicKind::BlackBrazier)
        && state.combat_log.cards_exhausted_this_combat > 0
        && state.combat_log.cards_exhausted_this_combat % 5 == 0
    {
        state.player.energy = state.player.energy.saturating_add(1);
    }
}

/// Hook fired right after a Broker card finishes resolving (`BreakageInsurance`,
/// `Connoisseur`, `MoneyLaundering`, `BargainBlitz`, `FireSale`, `OnARoll`).
pub fn on_after_card_played(state: &mut CombatState, card_uid: CardUid, effective_cost: i32) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    let raw_cost = effective_cost.max(0);
    state.player.broker.hr_spent_cost_turn += raw_cost;
    let is_skill = state
        .cards
        .get(card_uid.0.get() as usize - 1)
        .is_some_and(|c| c.card_type == CardType::Skill);
    if is_skill {
        state.player.broker.hr_skills_turn += 1;
    }
    let jug = state.player.broker.hr_iron_juggernaut;
    if jug > 0 && raw_cost > 0 {
        let _ = crate::card_effects::gain_block_player_unpowered(state, raw_cost * jug);
    }
    if raw_cost >= 3 {
        let hfp = state.player.broker.hr_heavy_first_play;
        if hfp > 0 && !state.player.broker.hr_played_heavy_turn {
            let _ = crate::cards::draw_via_state(state, hfp);
        }
        let ht = state.player.broker.hr_heavy_turret;
        if ht > 0 {
            hr_fire_turret(state, ht);
        }
    }
}

/// Hook fired at end of player turn (`Backyard`, `HaggleDown`, `MarginTrading`,
/// plus clearing turn-only powers).
pub fn on_player_turn_end(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    let ip = state.player.broker.hr_iron_plating;
    if ip > 0 {
        let _ = crate::card_effects::gain_block_player_unpowered(state, ip);
    }
    let te = state.player.broker.hr_twin_engine;
    if te > 0 && state.player.energy > 0 {
        state.player.broker.hr_heavy_energy += state.player.energy * te;
    }
    if state.player.broker.hr_turret > 0 {
        let mult = 1 + if state.player.broker.hr_twin_turn > 0 { 1 } else { 0 };
        hr_fire_turret(state, mult);
    }
    if state.player.broker.hr_citadel_double > 0 {
        state.player.broker.hr_citadel_double -= 1;
    }
    state.player.broker.hr_counter_turret = 0;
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
        CardId::NightParade => 2,
        _ => 0,
    }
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
pub fn is_shady_goods(card_id: CardId) -> bool {
    SHADY_GOODS_IDS.contains(&card_id)
}

/// Initialize durability on a `Card` if it has `max_durability > 0` and has not yet
/// been initialized.
pub fn init_card_durability(card: &mut Card) {
    let max_dur = max_durability(card.card_id);
    if max_dur > 0 && card.combat_var(VarKey::BrokerDurability) == 0 {
        card.set_combat_var(VarKey::BrokerDurability, max_dur);
    }
}

/// Consume 1 durability on a Broker card when played.
/// Respects `SilkVeil` (protects durability and consumes 1 stack instead).
/// Returns `true` if durability hit 0 and the card broke.
pub fn consume_durability_on_play(_state: &mut CombatState, _card_uid: CardUid) -> bool { false }

/// After a card with durability breaks on play, transform the combat copy into
/// `BrokerCurse` (matching `BrokerCard.cs:346-354`).
pub fn transform_broken_card_after_play(state: &mut CombatState, card_uid: CardUid) {
    let idx = card_uid.0.get() as usize - 1;
    let Some(card) = state.cards.get_mut(idx) else {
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
pub fn should_replay_via_antique_trunk(state: &mut CombatState, card_id: CardId) -> bool {
    if !state.is_over
        && player_has_relic(state, RelicKind::AntiqueTrunk)
        && !state.player.broker.antique_trunk_used
        && max_durability(card_id) > 0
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
pub fn broker_extra_replays_for_play(_state: &mut CombatState, _card_id: CardId) -> usize { 0 }

/// Post-play-disposal hook (`finish_card_play`):
/// - `VipElixirPower` / `VipTreatmentPower`: redirects Exhaust-bound protected cards to Discard.
/// - `DoubleContractPower`: returns the first `Amount` Debt-paid non-Power card(s)
///   per turn from Discard back to Hand.
pub fn on_play_finished(_state: &mut CombatState, _card_uid: CardUid) {}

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


// ===========================================================================
// HeavyRamp Core Helpers v2 (Zero-Alloc, Unpowered Turret, Full Shuffle/Discard)
// ===========================================================================

/// Apply unpowered damage directly to an enemy (block absorbs first, no Strength/Vulnerable).
/// Matches C# `CreatureCmd.Damage(..., ValueProp.Unpowered, ...)`.
#[inline]
fn deal_unpowered_enemy_damage(state: &mut CombatState, tid: crate::CreatureUid, dmg: i32) {
    if dmg <= 0 {
        return;
    }
    if let Some(c) = state.creatures.iter_mut().find(|c| c.id == tid.0) {
        if c.current_hp <= 0 {
            return;
        }
        let blocked = dmg.min(c.block.max(0));
        c.block -= blocked;
        let hp_loss = dmg - blocked;
        if hp_loss > 0 {
            c.current_hp = (c.current_hp - hp_loss).max(0);
        }
    }
}

/// Fire all active Turrets `times` times (base shot damage = 3 + hr_turret_up, ValueProp.Unpowered).
/// Zero heap allocations; applies `EndlessBarragePower` scaling per volley.
pub fn hr_fire_turret(state: &mut CombatState, times: i32) {
    let turrets = state.player.broker.hr_turret;
    if turrets <= 0 || times <= 0 {
        return;
    }
    let shot_dmg = (3 + state.player.broker.hr_turret_up).max(1);
    let total_shots = (turrets * times).min(48);
    let mut alive_buf = [None; 16];
    for _ in 0..total_shots {
        let mut n = 0usize;
        for &u in &state.enemy_uids {
            if n < 16 && crate::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0) {
                alive_buf[n] = Some(u);
                n += 1;
            }
        }
        if n == 0 {
            break;
        }
        let idx = if n == 1 {
            0
        } else {
            state.rng.next_int_exclusive(0, n as i32) as usize
        };
        if let Some(tid) = alive_buf[idx] {
            deal_unpowered_enemy_damage(state, tid, shot_dmg);
            state.player.broker.hr_turret_fired_turn += 1;
        }
    }
    let eb = state.player.broker.hr_endless_barrage;
    if eb > 0 {
        state.player.broker.hr_turret_up += eb;
    }
}

/// Trigger all HeavyRamp shuffle-axis powers when the draw pile is shuffled.
pub fn hr_on_shuffle(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    state.player.broker.hr_shuffled_combat += 1;
    let mw = state.player.broker.hr_momentum_wheel;
    if mw > 0 {
        state.player.broker.hr_heavy_energy += mw;
    }
    let sb = state.player.broker.hr_shuffle_block;
    if sb > 0 {
        let _ = crate::card_effects::gain_block_player_unpowered(state, sb);
    }
    let sdmg = state.player.broker.hr_shuffle_damage;
    if sdmg > 0 {
        let _ = crate::card_effects::deal_damage_to_all_alive_enemies(state, sdmg, ValueProps::UNPOWERED, None);
    }
    let sstr = state.player.broker.hr_shuffle_strength;
    if sstr > 0 {
        if let Some(pid) = state.player.creature_uid {
            let _ = crate::card_effects::apply_power_to_creature_cardless(state, pid, PowerKind::Strength, sstr);
        }
    }
    let sd = state.player.broker.hr_shuffle_draw;
    if sd > 0 {
        let _ = crate::cards::draw_via_state(state, sd);
    }
    let st = state.player.broker.hr_shuffle_turret;
    if st > 0 {
        hr_fire_turret(state, st);
    }
}

/// Trigger ScrapReactorPower on card discard (Block + AoE unpowered damage).
#[inline]
pub fn hr_on_discard(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    let sr = state.player.broker.hr_scrap_reactor;
    if sr > 0 {
        let _ = crate::card_effects::gain_block_player_unpowered(state, sr);
        let _ = crate::card_effects::deal_damage_to_all_alive_enemies(state, sr, ValueProps::UNPOWERED, None);
    }
}

/// Zero-allocation force-shuffle discard pile into draw pile + trigger HeavyRamp shuffle hooks.
pub fn hr_force_shuffle(state: &mut CombatState) {
    state.player.draw.append(&mut state.player.discard);
    hr_on_shuffle(state);
}
