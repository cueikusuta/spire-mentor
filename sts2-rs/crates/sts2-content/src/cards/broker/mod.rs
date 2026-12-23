//! HeavyRamp Mod cards v2 (83 live cards: 3 Basic + C20 / U35 / R25, C#-exact & zero-alloc).
pub mod params;
pub mod specs;

use sts2_core::broker::{hr_fire_turret, hr_force_shuffle, hr_on_discard};
use sts2_core::card_effects::{self, EffectResult, PlayCardFn};
use sts2_core::cards::{draw_via_state, CardId};
use sts2_core::hooks::ValueProps;
use sts2_core::{CombatState, CreatureUid, PowerKind};

use crate::cards::broker_pool::BROKER_SPECS;

#[inline]
fn first_alive_enemy(state: &CombatState) -> Option<CreatureUid> {
    state
        .enemy_uids
        .iter()
        .copied()
        .find(|&u| sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0))
}

#[inline]
fn effective_attack_dmg(state: &CombatState, base_dmg: i32) -> i32 {
    if state.player.broker.hr_citadel_double > 0 {
        base_dmg.saturating_mul(2)
    } else {
        base_dmg
    }
}

#[inline]
fn deal_single(state: &mut CombatState, target: Option<CreatureUid>, base_dmg: i32) {
    if base_dmg <= 0 {
        return;
    }
    let d = effective_attack_dmg(state, base_dmg);
    let tid = target.or_else(|| first_alive_enemy(state));
    if let Some(t) = tid {
        let _ = card_effects::deal_damage_player_to_enemy(state, t, d);
    }
}

#[inline]
fn deal_aoe(state: &mut CombatState, base_dmg: i32, cid: CardId) {
    if base_dmg <= 0 {
        return;
    }
    let d = effective_attack_dmg(state, base_dmg);
    let _ = card_effects::deal_damage_to_all_alive_enemies(state, d, ValueProps::MOVE, Some(cid));
}

#[inline]
fn apply_power_target(state: &mut CombatState, target: Option<CreatureUid>, kind: PowerKind, amt: i32) {
    if amt <= 0 {
        return;
    }
    let tid = target.or_else(|| first_alive_enemy(state));
    if let Some(t) = tid {
        let _ = card_effects::apply_power_to_creature_cardless(state, t, kind, amt);
    }
}

#[inline]
fn apply_power_all_enemies(state: &mut CombatState, kind: PowerKind, amt: i32) {
    if amt <= 0 {
        return;
    }
    let mut buf = [None; 16];
    let mut n = 0usize;
    for &u in &state.enemy_uids {
        if n < 16 && sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0) {
            buf[n] = Some(u);
            n += 1;
        }
    }
    for u in buf[..n].iter().flatten() {
        let _ = card_effects::apply_power_to_creature_cardless(state, *u, kind, amt);
    }
}

#[inline]
fn discard_random_hand(state: &mut CombatState, count: usize) {
    for _ in 0..count {
        if let Some(uid) = state.player.hand.pop() {
            state.player.discard.push(uid);
            hr_on_discard(state);
        }
    }
}

pub fn spawn_shady_goods_to_hand(_state: &mut CombatState, _count: usize) {}

fn play_broker_card(state: &mut CombatState, target: Option<CreatureUid>) -> EffectResult {
    let Some(card_uid) = state.resolving_card else {
        return EffectResult::Resolved;
    };
    let (cid, upg, dmg, blk) = {
        let Some(card) = state.cards.get(card_uid.0.get() as usize - 1) else {
            return EffectResult::Resolved;
        };
        (card.card_id, card.upgraded, card.base_damage, card.base_block)
    };
    let tid = target;

    match cid {
        CardId::StrikeBroker => {
            // HeavyStrike (HeavyStrike)
            deal_single(state, tid, dmg);
        }
        CardId::DefendBroker => {
            // HeavyDefend (HeavyDefend)
            card_effects::gain_block_player(state, blk);
        }
        CardId::JunkDagger => {
            // HeavyBlow (HeavyBlow)
            deal_single(state, tid, dmg);
            apply_power_target(state, tid, PowerKind::Vulnerable, 2);
        }
        CardId::KeepStrike => {
            // LevelGround (LevelGround)
            deal_aoe(state, dmg, cid);
            apply_power_all_enemies(state, PowerKind::Weak, 1);
        }
        CardId::SawBlade => {
            // RecycleBin (RecycleBin)
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::SwingBell => {
            // HeavyCannon (HeavyCannon)
            deal_single(state, tid, dmg);
            state.player.broker.hr_heavy_supply += 1;
        }
        CardId::GlassKnife => {
            // IronJuggernaut (IronJuggernaut)
            state.player.broker.hr_iron_juggernaut += 2;
        }
        CardId::MassSeizure => {
            // GravityCollapse (GravityCollapse)
            let mult = if upg { 7 } else { 5 };
            let bonus = state.player.broker.hr_heavy_energy.max(0) * mult;
            deal_aoe(state, dmg + bonus, cid);
        }
        CardId::StockSort => {
            // CitadelIgnition (CitadelIgnition)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_citadel_double += if upg { 3 } else { 2 };
        }
        CardId::Restock => {
            // HeavyGamble (HeavyGamble)
            let _ = draw_via_state(state, 1);
            state.player.broker.hr_heavy_energy += 1;
            discard_random_hand(state, 1);
        }
        CardId::Shakedown => {
            // FoundryWork (FoundryWork)
            state.player.broker.hr_heavy_supply += (if upg { 2 } else { 1 });
            state.player.broker.hr_turret_up += (if upg { 3 } else { 2 });
        }
        CardId::CashOut => {
            // DeckPeekGuard (DeckPeekGuard)
            let top_heavy = state.player.draw.last().and_then(|u| state.cards.get(u.0.get() as usize - 1)).is_some_and(|c| c.base_cost() >= 3);
            let extra = if top_heavy { if upg { 10 } else { 7 } } else { 0 };
            card_effects::gain_block_player(state, blk + extra);
        }
        CardId::BlackDeal => {
            // DiscardCycle (DiscardCycle)
            discard_random_hand(state, 1);
            let _ = draw_via_state(state, if upg { 3 } else { 2 });
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::LoanStrike => {
            // MomentumWheel (MomentumWheel)
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::Installment => {
            // SecondLapStrike (SecondLapStrike)
            deal_single(state, tid, dmg);
            let _ = draw_via_state(state, (if upg { 2 } else { 1 }));
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::HushMoney => {
            // ShuffleBarrier (ShuffleBarrier)
            state.player.broker.hr_shuffle_block += (if upg { 12 } else { 8 });
            state.player.broker.hr_shuffle_draw += 1;
        }
        CardId::QuickRush => {
            // SolidSlash (SolidSlash)
            deal_single(state, tid, dmg);
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::StopLoss => {
            // GuardStep (GuardStep)
            let extra = if state.player.broker.hr_heavy_energy > 0 { if upg { 3 } else { 2 } } else { 0 };
            card_effects::gain_block_player(state, blk + extra);
        }
        CardId::WardOff => {
            // TwinStrike (TwinStrike)
            let hits = if state.player.draw.len() <= 5 { 3 } else { 2 };
            for _ in 0..hits { deal_single(state, tid, dmg); }
        }
        CardId::Stocktaking => {
            // TurretShield (TurretShield)
            let tur = state.player.broker.hr_turret.max(0);
            let bonus = tur * (if upg { 4 } else { 3 });
            card_effects::gain_block_player(state, blk + bonus);
        }
        CardId::PolishUp => {
            // WarBanner (WarBanner)
            state.player.broker.hr_heavy_turret += 1;
        }
        CardId::TripleLoan => {
            // Breakthrough (Breakthrough)
            let bonus = state.player.broker.hr_shuffled_combat * (if upg { 12 } else { 8 });
            deal_single(state, tid, dmg + bonus);
        }
        CardId::Layaway => {
            // DiscardBolt (DiscardBolt)
            deal_single(state, tid, dmg);
            state.player.broker.hr_turret += 1;
        }
        CardId::SupplyRoute => {
            // RiskyBrace (RiskyBrace)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_next_eloss += 1;
            state.player.broker.hr_next_heavy += 1;
        }
        CardId::BreakageInsurance => {
            // SteamBurst (SteamBurst)
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::RoughHandling => {
            // ColossusSlam (ColossusSlam)
            deal_single(state, tid, dmg);
        }
        CardId::RustyFlurry => {
            // TopDeckSmash (TopDeckSmash)
            deal_single(state, tid, dmg);
            let _ = draw_via_state(state, 1);
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::Patchwork => {
            // ShuffleLottery (ShuffleLottery)
            let _ = draw_via_state(state, if upg { 3 } else { 2 });
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::DoubleDown => {
            // AvalancheDrop (AvalancheDrop)
            deal_aoe(state, dmg, cid);
        }
        CardId::SilkVeil => {
            // OverdriveWheel (OverdriveWheel)
            let _ = draw_via_state(state, (if upg { 4 } else { 3 }));
            state.player.broker.hr_heavy_energy += (if upg { 3 } else { 2 });
        }
        CardId::MasterBlade => {
            // HeavyJab (HeavyJab)
            deal_single(state, tid, dmg);
            let _ = draw_via_state(state, 1);
        }
        CardId::TrickBox => {
            // OverloadGuard (OverloadGuard)
            card_effects::gain_block_player(state, blk);
        }
        CardId::BargainBlitz => {
            // SteelGuard (SteelGuard)
            card_effects::gain_block_player(state, blk);
        }
        CardId::Replica => {
            // ArmorBreak (ArmorBreak)
            deal_single(state, tid, dmg);
            apply_power_target(state, tid, PowerKind::Vulnerable, 2);
            hr_fire_turret(state, 1);
        }
        CardId::ClearanceSale => {
            // EmergencyOverdrive (EmergencyOverdrive)
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::Sorting => {
            // IronHammer (IronHammer)
            deal_single(state, tid, dmg);
        }
        CardId::Safety => {
            // DelayedSweep (DelayedSweep)
            state.player.broker.hr_next_aoe += dmg;
        }
        CardId::Connoisseur => {
            // RecoilVent (RecoilVent)
            let he = state.player.broker.hr_heavy_energy.max(0).min(2);
            let bonus = he * (if upg { 5 } else { 3 });
            deal_single(state, tid, dmg + bonus);
        }
        CardId::BulkPurchase => {
            // PistonShield (PistonShield)
            let he = state.player.broker.hr_heavy_energy.max(0);
            let bonus = he * (if upg { 5 } else { 3 });
            card_effects::gain_block_player(state, blk + bonus);
        }
        CardId::ExtraTab => {
            // SolidGuard (SolidGuard)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::CompoundInterest => {
            // TwinCannon (TwinCannon)
            for _ in 0..(2) { deal_single(state, tid, dmg); }
            state.player.broker.hr_turret_up += (if upg { 2 } else { 1 });
            hr_fire_turret(state, 1);
        }
        CardId::WriteOff => {
            // SiegeRam (SiegeRam)
            deal_single(state, tid, dmg);
            discard_random_hand(state, 1);
        }
        CardId::Futures => {
            // EchoSlam (EchoSlam)
            deal_single(state, tid, dmg);
            state.player.broker.hr_echo_dmg += dmg;
        }
        CardId::GuardSlash => {
            // SalvageShot (SalvageShot)
            deal_single(state, tid, dmg);
            if state.player.discard.len() >= 3 { state.player.broker.hr_heavy_energy += 1; }
        }
        CardId::Deposit => {
            // FlurryStrike (FlurryStrike)
            deal_single(state, tid, dmg);
        }
        CardId::ChainOfCurses => {
            // SteamWall (SteamWall)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_turret += (if upg { 3 } else { 2 });
        }
        CardId::ReturnStock => {
            // BloodBoiler (BloodBoiler)
            if let Some(pid) = state.player.creature_uid { if let Some(p) = state.creatures.iter_mut().find(|c| c.id == pid.0) { p.current_hp = (p.current_hp - 3).max(1); } }
            state.player.broker.hr_heavy_energy += if upg { 3 } else { 2 };
            let _ = draw_via_state(state, 1);
        }
        CardId::PawnRedemption => {
            // SurgeDraw (SurgeDraw)
            let _ = draw_via_state(state, (if upg { 4 } else { 3 }));
        }
        CardId::HaggleDown => {
            // LapReset (LapReset)
            let _ = draw_via_state(state, 2);
        }
        CardId::HiddenLedger => {
            // CounterWeight (CounterWeight)
            state.player.broker.hr_heavy_energy += if upg { 3 } else { 2 };
            let _ = draw_via_state(state, 1);
        }
        CardId::CurseReturn => {
            // DelayedCharge (DelayedCharge)
            let _ = draw_via_state(state, (if upg { 2 } else { 1 }));
            state.player.broker.hr_next_draw += 1;
            state.player.broker.hr_next_heavy += 1;
        }
        CardId::MasterRepair => {
            // BoilerPressure (BoilerPressure)
            state.player.broker.hr_heavy_supply += (if upg { 2 } else { 1 });
        }
        CardId::CashIn => {
            // ScrapReactor (ScrapReactor)
            state.player.broker.hr_scrap_reactor += 4;
        }
        CardId::Overflow => {
            // ShuffleSurge (ShuffleSurge)
            state.player.broker.hr_shuffle_damage += (if upg { 8 } else { 5 });
        }
        CardId::MassCollection => {
            // GyroDrive (GyroDrive)
            state.player.broker.hr_shuffle_strength += (if upg { 2 } else { 1 });
        }
        CardId::RipOff => {
            // OverclockCore (OverclockCore)
            state.player.broker.hr_heavy_first_play += 1;
        }
        CardId::EarlyRepayment => {
            // Earthshaker (Earthshaker)
            deal_aoe(state, dmg, cid);
            let _ = draw_via_state(state, 1);
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::JointLiability => {
            // MeteorHammer (MeteorHammer)
            deal_single(state, tid, dmg);
        }
        CardId::JunkStorm => {
            // CycloneBreak (CycloneBreak)
            let bonus = state.player.broker.hr_shuffled_combat * (if upg { 4 } else { 3 });
            deal_aoe(state, dmg + bonus, cid);
        }
        CardId::ClosedToday => {
            // ExecutionCannon (ExecutionCannon)
            let bonus = if let Some(t) = tid {
                let half = sts2_core::creature_by_id(&state.creatures, t.0).is_some_and(|e| e.current_hp * 2 <= e.max_hp);
                if half { if upg { 14 } else { 10 } } else { 0 }
            } else { 0 };
            deal_single(state, tid, dmg + bonus);
        }
        CardId::OnARoll => {
            // CoreIgnite (CoreIgnite)
            state.player.broker.hr_heavy_energy += 1;
            state.player.broker.hr_turret += (if upg { 2 } else { 1 });
        }
        CardId::Backyard => {
            // BastionOrder (BastionOrder)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_turret_up += 1;
        }
        CardId::AllIn => {
            // FullRewind (FullRewind)
            hr_force_shuffle(state);
            let _ = draw_via_state(state, if upg { 3 } else { 2 });
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::UnlimitedTab => {
            // ReserveFuel (ReserveFuel)
            state.player.broker.hr_heavy_energy += 1;
        }
        CardId::DoubleContract => {
            // SteelMirage (SteelMirage)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_zero_cost_heavy += (if upg { 2 } else { 1 });
        }
        CardId::PreOpen => {
            // TwinTurnEngine (TwinTurnEngine)
            state.player.broker.hr_twin_engine += 1;
        }
        CardId::NightFlight => {
            // PerpetualMotion (PerpetualMotion)
            state.player.broker.hr_shuffle_turret += (if upg { 3 } else { 2 });
            state.player.broker.hr_shuffle_damage += (if upg { 10 } else { 6 });
        }
        CardId::MoneyLaundering => {
            // CitadelEngine (CitadelEngine)
            state.player.broker.hr_retain_heavy += 1;
        }
        CardId::FlipOver => {
            // SupportFire (SupportFire)
            deal_single(state, tid, dmg);
            state.player.broker.hr_turret += (if upg { 2 } else { 1 });
        }
        CardId::CurseBurst => {
            // ChainIgnition (ChainIgnition)
            state.player.broker.hr_turret += 1;
            if state.player.broker.hr_skills_turn >= 2 { hr_fire_turret(state, if upg { 2 } else { 1 }); }
        }
        CardId::Extravaganza => {
            // BunkerTurret (BunkerTurret)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_turret += (if upg { 2 } else { 1 });
        }
        CardId::Imitation => {
            // TestShot (TestShot)
            let _ = draw_via_state(state, (if upg { 2 } else { 1 }));
            state.player.broker.hr_turret += 1;
        }
        CardId::GrandMerchant => {
            // RicochetBuster (RicochetBuster)
            let hp_before = tid.and_then(|t| sts2_core::creature_by_id(&state.creatures, t.0)).map(|e| e.current_hp + e.block).unwrap_or(999);
            deal_single(state, tid, dmg);
            let alive_after = tid.and_then(|t| sts2_core::creature_by_id(&state.creatures, t.0)).is_some_and(|e| e.current_hp > 0);
            if !alive_after && hp_before < 999 { hr_fire_turret(state, if upg { 2 } else { 1 }); }
        }
        CardId::LastShot => {
            // CaliberUp (CaliberUp)
            deal_single(state, tid, dmg);
            state.player.broker.hr_turret_up += (if upg { 3 } else { 2 });
        }
        CardId::ScatterShot => {
            // MirrorArmor (MirrorArmor)
            card_effects::gain_block_player(state, blk);
            state.player.broker.hr_counter_turret += if upg { 2 } else { 1 };
        }
        CardId::NightParade => {
            // VolleyOrder (VolleyOrder)
            hr_fire_turret(state, if upg { 2 } else { 1 });
        }
        CardId::ReturnToSender => {
            // FieldUpgrade (FieldUpgrade)
            state.player.broker.hr_turret_up += if upg { 2 } else { 1 };
            let _ = draw_via_state(state, 1);
        }
        CardId::CashAdvance => {
            // AutoLoader (AutoLoader)
            state.player.broker.hr_turret_supply += (if upg { 2 } else { 1 });
            state.player.broker.hr_turret += 1;
        }
        CardId::FireSale => {
            // CycleLoader (CycleLoader)
            state.player.broker.hr_shuffle_turret += (if upg { 3 } else { 2 });
        }
        CardId::MarginTrading => {
            // FullSalvo (FullSalvo)
            deal_aoe(state, dmg, cid);
            hr_fire_turret(state, 1);
        }
        CardId::SpecialOrder => {
            // OverloadSalvo (OverloadSalvo)
            let cur = state.player.broker.hr_turret.max(0);
            if cur > 0 { state.player.broker.hr_turret += cur; }
            if upg { hr_fire_turret(state, 1); }
        }
        CardId::Tsukumogami => {
            // HeavyBattery (HeavyBattery)
            state.player.broker.hr_turret += (if upg { 4 } else { 3 });
            state.player.broker.hr_turret_up += (if upg { 3 } else { 2 });
        }
        CardId::VipTreatment => {
            // EndlessBarrage (EndlessBarrage)
            state.player.broker.hr_endless_barrage += 1;
        }
        _ => {}
    }
    EffectResult::Resolved
}

pub fn install_pool() {
    for spec in BROKER_SPECS {
        card_effects::register(spec().id, play_broker_card as PlayCardFn);
    }
    for &id in &[
        CardId::StockSort,
        CardId::BreakageInsurance,
        CardId::SilkVeil,
        CardId::ClearanceSale,
        CardId::ReturnStock,
        CardId::OnARoll,
        CardId::Backyard,
        CardId::AllIn,
        CardId::UnlimitedTab,
        CardId::ReturnToSender,
        CardId::SpecialOrder,
    ] {
        card_effects::register_card_exhausts(id);
    }
    for &id in &[

    ] {
        card_effects::register_card_retain(id);
    }
    for &id in &[

    ] {
        card_effects::register_card_innate(id);
    }
}
