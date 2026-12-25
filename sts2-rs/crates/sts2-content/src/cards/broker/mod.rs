//! Broker Mod cards (all 117 single-player cards: 4 Basic, 1 Curse, 80 Reward, 2 Ancient, 30 Shady Goods).
//!
//! Faithfully mirrors `StS2-miko-mod/Broker/BrokerCode/Cards/` using the
//! C#-audited parameter table in `params.rs` and bespoke handlers below.

pub mod params;
pub mod specs;

use sts2_core::broker::{
    self, add_debt, current_debt, debt_limit, max_durability, reduce_debt,
    spawn_shady_goods_to_hand, SHADY_GOODS_IDS,
};
use sts2_core::card_effects::{
    self, apply_power_to_creature_cardless, apply_power_to_enemy, deal_damage_player_to_enemy,
    deal_damage_to_all_alive_enemies, exhaust_card_uid, gain_block_player,
    gain_block_player_unpowered, spawn_card_into_hand, EffectResult, PlayCardFn,
};
use sts2_core::cards::{draw_via_state, CardId, CardType, VarKey};
use sts2_core::hooks::ValueProps;
use sts2_core::{CardUid, CombatState, CreatureUid, PowerKind};

use crate::cards::broker_pool::{BROKER_POOL_IDS, BROKER_SPECS};
use crate::cards::spec_index::card_pod_from_id;

/// Callback installed into `sts2-core::broker` to spawn random Shady Goods into hand.
fn spawn_shady_callback(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    cost_discount: i32,
    add_retain: bool,
) {
    let n = SHADY_GOODS_IDS.len();
    if n == 0 {
        return;
    }
    for _ in 0..count {
        if state.is_over {
            break;
        }
        let idx = state.rng.next_int_exclusive(0, n as i32) as usize;
        let mut cid = SHADY_GOODS_IDS[idx];
        // C# `Kaleidoscope` only appears when current energy >= 4.
        if cid == CardId::Kaleidoscope && state.player.energy < 4 && n > 1 {
            let alt = state.rng.next_int_exclusive(0, (n - 1) as i32) as usize;
            cid = SHADY_GOODS_IDS
                .iter()
                .copied()
                .filter(|&id| id != CardId::Kaleidoscope)
                .nth(alt)
                .unwrap_or(SHADY_GOODS_IDS[0]);
        }
        if let Some(mut card) = card_pod_from_id(cid, upgraded) {
            if cost_discount > 0 {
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
            apply_tsukumogami_enchantment(state, &mut card);
            let _ = spawn_card_into_hand(state, card);
        }
    }
}

/// `TsukumogamiPower` (`BrokerRarePowers.cs:89-155`): when a Shady Goods card is
/// generated without an enchantment, apply a weighted random eligible enchantment.
fn apply_tsukumogami_enchantment(state: &mut CombatState, card: &mut sts2_core::cards::Card) {
    if sts2_core::broker::player_power_amount(state, PowerKind::Tsukumogami) <= 0
        || !card.enchantments.is_empty()
    {
        return;
    }
    use sts2_core::cards::{CardType, EnchantmentId, KeywordOverride};
    let kw = card
        .keyword_override
        .unwrap_or_else(|| card_effects::registry_keyword_override(card.card_id));
    let is_retain = kw.contains(KeywordOverride::RETAIN);
    let is_exhaust = kw.contains(KeywordOverride::EXHAUST);
    let gains_block = card.base_block > 0;
    let is_attack = card.card_type == CardType::Attack;
    let is_power = card.card_type == CardType::Power;
    let is_targeted = crate::cards::spec_index::spec_for_card_id(card.card_id)
        .is_some_and(|s| s.target_type == sts2_core::cards::TargetType::Enemy);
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
    let total_weight: i32 = choices.iter().filter(|c| c.3).map(|c| c.2).sum();
    if total_weight <= 0 {
        return;
    }
    let mut roll = state.rng.next_int_exclusive(0, total_weight);
    for &(eid, amt, w, ok) in &choices {
        if !ok {
            continue;
        }
        if roll < w {
            card.add_enchantment(eid, amt);
            break;
        }
        roll -= w;
    }
}

/// Callback installed into `sts2-core::broker` to spawn random Broker reward cards into hand.
fn spawn_broker_card_callback(
    state: &mut CombatState,
    count: usize,
    upgraded: bool,
    zero_cost_this_turn: bool,
) {
    let n = BROKER_POOL_IDS.len();
    if n == 0 {
        return;
    }
    for _ in 0..count {
        if state.is_over {
            break;
        }
        let idx = state.rng.next_int_exclusive(0, n as i32) as usize;
        let cid = BROKER_POOL_IDS[idx];
        if let Some(mut card) = card_pod_from_id(cid, upgraded) {
            if zero_cost_this_turn && card.local_cost() > 0 {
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
            let card = state.cards.get((uid.0.get() as usize).checked_sub(1)?)?;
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
    let (card_id, card_type, upgraded, mut base_dmg, base_blk, eff_cost) = {
        let Some(c) = state.cards.get(card_uid.0.get() as usize - 1) else {
            return EffectResult::Resolved;
        };
        (
            c.card_id,
            c.card_type,
            c.upgraded,
            c.base_damage,
            c.base_block,
            c.local_cost().max(0),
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
    match card_id {
        CardId::RipOff => {
            base_dmg += state.combat_log.cards_exhausted_this_turn as i32 * extra;
        }
        CardId::MassCollection => {
            base_dmg += state.player.broker.debt_gained_this_combat as i32 * extra;
        }
        CardId::Patchwork => {
            let curse_cnt = state
                .player
                .hand
                .iter()
                .chain(state.player.draw.iter())
                .chain(state.player.discard.iter())
                .filter(|&&uid| {
                    state
                        .cards
                        .get(uid.0.get() as usize - 1)
                        .is_some_and(|c| c.card_type == CardType::Curse)
                })
                .count() as i32;
            base_dmg += curse_cnt * extra;
        }
        CardId::JunkStorm => {
            let shady_cnt = state
                .cards
                .iter()
                .filter(|c| broker::is_shady_goods(c.card_id))
                .count() as i32;
            base_dmg += shady_cnt * extra;
        }
        CardId::NightFlight => {
            let d = current_debt(state);
            base_dmg = d * extra;
            let _ = reduce_debt(state, d);
        }
        CardId::ScatterShot => {
            hits = eff_cost + fill_debt(state);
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

    let durable = max_durability(card_id) > 0;
    let rough_pct = if durable {
        broker::player_power_amount(state, PowerKind::RoughHandling).max(0)
    } else {
        0
    };
    if rough_pct > 0 {
        base_dmg = base_dmg * (100 + rough_pct) / 100;
    }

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

    if base_blk > 0 {
        let blk = if rough_pct > 0 {
            base_blk * (100 + rough_pct) / 100
        } else {
            base_blk
        };
        let _ = gain_block_player(state, blk);
    }
    if next_blk > 0 {
        if let Some(pid) = pid {
            let _ = apply_power_to_creature_cardless(state, pid, PowerKind::BlockNextTurn, next_blk);
        }
    }

    if vuln > 0 || weak > 0 {
        let apply_all = p.is_aoe || card_id == CardId::HushMoney;
        if apply_all {
            let enemies: Vec<CreatureUid> = state.enemy_uids.to_vec();
            for tid in enemies {
                if sts2_core::creature_by_id(&state.creatures, tid.0).is_some_and(|c| c.current_hp > 0) {
                    if vuln > 0 {
                        let _ = apply_power_to_enemy(state, tid, PowerKind::Vulnerable, vuln);
                    }
                    if weak > 0 {
                        let _ = apply_power_to_enemy(state, tid, PowerKind::Weak, weak);
                    }
                }
            }
        } else if let Some(tid) = target.or_else(|| random_alive_enemy(state)) {
            if vuln > 0 {
                let _ = apply_power_to_enemy(state, tid, PowerKind::Vulnerable, vuln);
            }
            if weak > 0 {
                let _ = apply_power_to_enemy(state, tid, PowerKind::Weak, weak);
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
        CardId::AllIn if kills > 0 => {
            state.combat_log.extra_card_rewards_this_combat = state
                .combat_log
                .extra_card_rewards_this_combat
                .saturating_add(1);
            apply_self_power(state, PowerKind::TheHunt, 1);
        }
        CardId::JointLiability => {
            let _ = reduce_debt(state, before_living as i32);
        }
        CardId::CashAdvance => {
            apply_self_power(state, PowerKind::CashAdvance, energy.max(1));
        }
        CardId::CashOut | CardId::PriceTag => {
            state.player.energy = state.player.energy.saturating_add(energy);
        }
        CardId::ExtraTab => {
            state.player.energy = state.player.energy.saturating_add(energy);
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            if p.added > 0 {
                add_debt(state, p.added);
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
        CardId::UnlimitedTab => apply_self_power(state, PowerKind::UnlimitedTab, 1),
        CardId::BlackCard => apply_self_power(state, PowerKind::BlackCard, 1),
        CardId::Tsukumogami => apply_self_power(state, PowerKind::Tsukumogami, 1),
        CardId::RoughHandling => apply_self_power(state, PowerKind::RoughHandling, effect.max(100)),
        CardId::FireSale => apply_self_power(state, PowerKind::FireSale, effect.max(1)),
        CardId::SpecialOrder => apply_self_power(state, PowerKind::SpecialOrder, 1),
        CardId::ReturnStock => {
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            apply_self_power(state, PowerKind::ReturnStock, p.returns.max(1));
        }
        CardId::Backyard => apply_self_power(state, PowerKind::Backyard, effect.max(1)),
        CardId::SupplyRoute => apply_self_power(state, PowerKind::SupplyRoute, effect.max(1)),
        CardId::BreakageInsurance => {
            apply_self_power(state, PowerKind::BreakageInsurance, effect.max(1))
        }
        CardId::Connoisseur => apply_self_power(state, PowerKind::Connoisseur, effect.max(1)),
        CardId::ChainOfCurses => apply_self_power(state, PowerKind::ChainOfCurses, effect.max(1)),
        CardId::CurseBurst => apply_self_power(state, PowerKind::CurseBurst, effect.max(1)),
        CardId::DoubleContract => apply_self_power(state, PowerKind::DoubleContract, effect.max(1)),
        CardId::CompoundInterest => {
            apply_self_power(state, PowerKind::CompoundInterest, effect.max(1))
        }
        CardId::HiddenLedger => apply_self_power(state, PowerKind::HiddenLedger, effect.max(1)),
        CardId::GrandMerchant => apply_self_power(state, PowerKind::GrandMerchant, effect.max(1)),
        CardId::OnARoll => apply_self_power(state, PowerKind::OnARoll, effect.max(1)),
        CardId::VipTreatment => {
            if sts2_core::broker::player_power_amount(state, PowerKind::VipTreatment) == 0 {
                state.player.broker.vip_treatment_used_this_turn = u8::MAX;
            }
            apply_self_power(state, PowerKind::VipTreatment, effect.max(1));
        }
        CardId::MarginTrading => apply_self_power(state, PowerKind::MarginTrading, effect.max(1)),
        CardId::HaggleDown => apply_self_power(state, PowerKind::HaggleDown, effect.max(1)),

        CardId::BulkPurchase => {
            let best_uid = state
                .player
                .hand
                .iter()
                .copied()
                .filter_map(|uid| {
                    let c = state.cards.get(uid.0.get() as usize - 1)?;
                    if c.card_id == CardId::ScatterShot {
                        return None;
                    }
                    let lc = c.local_cost();
                    (lc > 0).then_some((lc, uid))
                })
                .max_by_key(|&(lc, _)| lc)
                .map(|(_, uid)| uid);
            if let Some(uid) = best_uid {
                state.add_card_cost_this_combat(uid, -1);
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
            let discount = i32::from(card_id == CardId::TrickBox);
            if draw > 0 {
                spawn_shady_goods_to_hand(state, draw as usize, upg_goods, discount, false);
            }
            if card_id == CardId::TrickBox {
                for &uid in &state.player.hand {
                    if let Some(c) = state.cards.get_mut(uid.0.get() as usize - 1) {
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
            let slots = 10usize.saturating_sub(state.player.hand.len());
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
        CardId::LuckyMallet => apply_self_power(state, PowerKind::LuckyMallet, draw.max(1)),
        CardId::Kaleidoscope => {
            apply_self_power(state, PowerKind::KaleidoscopeFree, 1);
            let count = draw.max(1) as usize;
            let all_ids = CardId::all();
            let n = all_ids.len();
            if n > 0 {
                let mut spawned = 0usize;
                let mut attempts = 0usize;
                while spawned < count && attempts < count * 16 && !state.is_over {
                    attempts += 1;
                    let idx = state.rng.next_int_exclusive(0, n as i32) as usize;
                    let cid = all_ids[idx];
                    if matches!(
                        cid,
                        CardId::Kaleidoscope | CardId::MasterRepair | CardId::BrokerCurse
                    ) {
                        continue;
                    }
                    if let Some(mut c) = card_pod_from_id(cid, false) {
                        if matches!(
                            c.card_type,
                            sts2_core::cards::CardType::Curse | sts2_core::cards::CardType::Status
                        ) {
                            continue;
                        }
                        c.cost = sts2_core::CardEnergyCost::new(0);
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
            let before = state.player.hand.len();
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
            for &uid in state.player.hand.iter().skip(before) {
                if let Some(c) = state.cards.get_mut(uid.0.get() as usize - 1) {
                    if c.local_cost() > 0 {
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
                && state.player.hand.len() < 10
                && !state.is_over
            {
                let len = state.player.discard.len();
                let idx = state.rng.next_int_exclusive(0, len as i32) as usize;
                let uid = state.player.discard.remove(idx);
                state.player.hand.push(uid);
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
            let cnt = p.exhaust_count.max(1).min(u8::MAX as i32) as u8;
            let post = (draw > 0).then_some(sts2_core::PostChoiceEffect::DrawCards(draw));
            open_hand_exhaust_choice(state, cnt, post);
        }
        CardId::WardOff | CardId::Stocktaking | CardId::IncenseWood => {
            let targets: Vec<sts2_core::CardUid> = if card_id == CardId::Stocktaking {
                state
                    .player
                    .draw
                    .iter()
                    .copied()
                    .filter(|&uid| {
                        state
                            .cards
                            .get(uid.0.get() as usize - 1)
                            .is_some_and(|c| c.card_type == CardType::Curse)
                    })
                    .take(1)
                    .collect()
            } else {
                let iter = state.player.hand.iter().copied().filter(|&uid| {
                    state
                        .cards
                        .get(uid.0.get() as usize - 1)
                        .is_some_and(|c| c.card_type == CardType::Curse)
                });
                if card_id == CardId::IncenseWood {
                    iter.collect()
                } else {
                    iter.take(1).collect()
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
            // C# UncommonCardsPart2.cs PawnRedemption: return a random BrokerCurse
            // from Exhaust pile to Hand (if hand has room).
            if state.player.hand.len() < 10 {
                let curses: Vec<usize> = state
                    .player
                    .exhaust
                    .iter()
                    .enumerate()
                    .filter_map(|(i, &uid)| {
                        state
                            .cards
                            .get((uid.0.get() as usize).checked_sub(1)?)
                            .filter(|c| c.card_id == CardId::BrokerCurse)
                            .map(|_| i)
                    })
                    .collect();
                if !curses.is_empty() {
                    let pick_i =
                        state.rng.next_int_exclusive(0, curses.len() as i32) as usize;
                    let uid = state.player.exhaust.remove(curses[pick_i]);
                    state.player.hand.push(uid);
                }
            }
        }
        CardId::ReturnToSender => {
            for pile_idx in 0..3 {
                while state.player.hand.len() < 10 {
                    let pile = match pile_idx {
                        0 => &mut state.player.exhaust,
                        1 => &mut state.player.discard,
                        _ => &mut state.player.draw,
                    };
                    let pos = pile.iter().position(|&uid| {
                        state
                            .cards
                            .get(uid.0.get() as usize - 1)
                            .is_some_and(|c| c.card_id == CardId::BrokerCurse)
                    });
                    let Some(i) = pos else { break };
                    let uid = pile.remove(i);
                    state.player.hand.push(uid);
                }
            }
        }
        CardId::ClearanceSale => {
            for _ in 0..10 {
                if state.player.hand.len() >= 10 || state.is_over {
                    break;
                }
                let before = state.player.hand.len();
                let _ = draw_via_state(state, 1);
                if state.player.hand.len() == before {
                    break;
                }
                let drawn = state.player.hand[before];
                let is_curse = state
                    .cards
                    .get(drawn.0.get() as usize - 1)
                    .is_some_and(|c| c.card_id == CardId::BrokerCurse);
                if !is_curse {
                    break;
                }
            }
        }
        CardId::PolishUp => {
            let options = hand_choice_options(state, |c| !c.upgraded && c.card_id != CardId::BrokerCurse);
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
        CardId::PolishingCloth => {
            if upgraded {
                let hand_uids: Vec<sts2_core::CardUid> = state.player.hand.to_vec();
                for uid in hand_uids {
                    let _ = sts2_core::card_effects::upgrade_card_uid(state, uid);
                }
            } else {
                let options = hand_choice_options(state, |c| !c.upgraded && c.card_id != CardId::BrokerCurse);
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
                        let card = state.cards.get((uid.0.get() as usize).checked_sub(1)?)?;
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
                    if let Some(c) = state.cards.get_mut(uid.0.get() as usize - 1) {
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
                            if let Some(c) = state.cards.get_mut(uid.0.get() as usize - 1) {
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
            open_hand_exhaust_choice(state, 1, Some(sts2_core::PostChoiceEffect::BrokerCashInEnergy));
        }
        CardId::Replica | CardId::Imitation => {
            let copies = draw.max(1).min(u8::MAX as i32) as u8;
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
                            if let Some(base_clone) = state
                                .cards
                                .get(uid.0.get() as usize - 1)
                                .map(sts2_core::cards::Card::create_clone)
                            {
                                let _ = exhaust_card_uid(state, uid);
                                for _ in 0..copies {
                                    let mut copy = base_clone.create_clone();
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
            // C# `MasterRepair` (`名匠の修理`): player chooses which durability card to repair.
            // Expose all in-combat durability cards as a native MCTS choice (no hardcoded
            // priority) so the AI can choose to let a card break into `BrokerCurse` when desired.
            let mut options: Vec<sts2_core::ChoiceOption> = Vec::new();
            for &uid in state
                .player
                .hand
                .iter()
                .chain(state.player.draw.iter())
                .chain(state.player.discard.iter())
                .chain(state.player.exhaust.iter())
            {
                if let Some(c) = state.cards.get((uid.0.get() as usize).saturating_sub(1)) {
                    if max_durability(c.card_id) > 0 && c.combat_var(VarKey::BrokerDurability) > 0 {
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
                            let cur = c.combat_var(VarKey::BrokerDurability);
                            c.set_combat_var(VarKey::BrokerDurability, cur + rep);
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
        CardId::GlassKnife | CardId::NightParade | CardId::WriteOff => {
            if draw > 0 {
                let _ = draw_via_state(state, draw);
            }
        }
        CardId::FranticEscape => {
            let _ = gain_block_player_unpowered(state, 0);
        }
        _ => {}
    }

    EffectResult::Resolved
}

#[inline]
fn apply_self_power(state: &mut CombatState, kind: PowerKind, amount: i32) {
    if amount <= 0 {
        return;
    }
    if let Some(pid) = state.player.creature_uid {
        let _ = apply_power_to_creature_cardless(state, pid, kind, amount);
    }
}

/// Register all 117 Broker single-player cards and spawn callbacks into the engine.
pub fn install_pool() {
    broker::register_spawn_callbacks(spawn_shady_callback, spawn_broker_card_callback);

    for spec in BROKER_SPECS {
        card_effects::register(spec().id, play_broker_card as PlayCardFn);
    }

    for &id in &[
        CardId::CashIn,
        CardId::FlipOver,
        CardId::PawnRedemption,
        CardId::ReturnToSender,
        CardId::MasterRepair,
        CardId::Replica,
        CardId::Imitation,
        CardId::Extravaganza,
        CardId::AllIn,
        CardId::UnlimitedTab,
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
    ] {
        card_effects::register_card_exhausts(id);
    }

    for &id in &[CardId::KeepStrike, CardId::Replica, CardId::Safety] {
        card_effects::register_card_retain(id);
    }
    card_effects::register_card_ethereal(CardId::Extravaganza);
    card_effects::register_card_unplayable(CardId::BrokerCurse);
}
