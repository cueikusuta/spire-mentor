//! Broker Mod potions (`BrokerPotions.cs`): JunkPotion, TaintedAsh, BankruptcyBrew.
use super::prelude::*;
use sts2_core::cards::{CardId, CardType};
use sts2_core::powers::PowerKind;
use sts2_core::CardUid;

/// 1. JunkPotion (Common): add 2 random Shady Goods to hand (-1 cost this turn).
pub(crate) fn drink_junk_potion(state: &mut CombatState, _target: Option<u8>) -> EffectResult {
    sts2_core::broker::spawn_shady_goods_to_hand(state, 2, false, 1, false);
    EffectResult::Resolved
}

/// 2. TaintedAsh (Uncommon): add 1 BrokerCurse to hand, then exhaust all Curses in hand.
pub(crate) fn drink_tainted_ash(state: &mut CombatState, _target: Option<u8>) -> EffectResult {
    if state.is_over {
        return EffectResult::Resolved;
    }
    if let Some(curse) = crate::cards::spec_index::card_pod_from_id(CardId::BrokerCurse, false) {
        let _ = sts2_core::card_effects::spawn_card_into_hand(state, curse);
    }
    let curses: Vec<CardUid> = state
        .player
        .hand
        .iter()
        .copied()
        .filter(|&u| {
            state
                .cards
                .get(u.0.get() as usize - 1)
                .is_some_and(|c| c.card_type == CardType::Curse)
        })
        .collect();
    for uid in curses {
        if state.is_over {
            break;
        }
        let _ = sts2_core::card_effects::exhaust_card_uid(state, uid);
    }
    EffectResult::Resolved
}

/// 3. BankruptcyBrew (Rare): gain 2 VipElixir (next 2 cards this turn cost 0 and
/// don't exhaust or consume durability).
pub(crate) fn drink_bankruptcy_brew(state: &mut CombatState, _target: Option<u8>) -> EffectResult {
    if let Some(pid) = state.player.creature_uid {
        let _ = sts2_core::card_effects::apply_power_to_creature_cardless(
            state,
            pid,
            PowerKind::VipElixir,
            2,
        );
    }
    EffectResult::Resolved
}
