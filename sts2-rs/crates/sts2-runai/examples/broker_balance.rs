//! Phase 3: Broker Mod Diagnostic, Fair Vanilla Benchmark, ML Policy Optimization & Card Balance Analysis.
//! (v1.4.1 100-Loop Campaign Finalized: Broker MCTS leaf eval + 7-epoch recency-weighted 3-epoch replay +
//!  64-seed disjoint validation + Top-3 SWA + Stage-2 high-sim Refine + Post-Refine SWA.)
//!
//! Modes (CLI arg 1):
//!   diag              - Turn-by-turn sanity trace of Broker seed 1 + 8-seed deck/death audit.
//!   bench [N] [sims]  - Fair head-to-head on identical seeds: Ironclad, Silent, Defect, Broker.
//!   ml [N_train] [N_eval] [sims] - Iterative Broker policy optimization + held-out test + full card/synergy/UG balance report.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::Instant;

#[cfg(not(target_arch = "wasm32"))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use rayon::prelude::*;
use sts2_content::cards::broker_pool::BROKER_POOL_IDS;
use sts2_core::broker::current_debt;
use sts2_core::cards::CardId;
use sts2_core::events::EventId;
use sts2_core::full_run::{drive_full_run, FullRunConfig, RunPolicy};
use sts2_core::potions::CharacterId;
use sts2_core::run_manager::{Phase, RunAction, RunManager};
use sts2_core::{GameMode, GameVersion, RelicId};
use sts2_runai::arena::{
    new_arena_run_manager_in_mode, run_panel, Act1Choice, CellSpec, CombatBudgetKind, PolicyKind,
};
use sts2_runai::policy::{HeuristicPolicy, MctsCombatPolicy};
use sts2_runai::view::VisibleRunView;

fn progress_score(won: bool, act_index: u8, floor: u32) -> f64 {
    if won {
        100.0
    } else {
        // act_index is 1-based (1=Act1, 2=Act2, 3=Act3); floor is 0..~17 per act
        let act_base = (act_index.saturating_sub(1) as f64) * 30.0;
        act_base + (floor.min(20) as f64) * 1.4
    }
}

/// Training-only reward shaping: gives Act 3 Boss victories a sharper gradient
/// (+34.2 over Act 3 floor-17 death) while keeping reported `progress_score`
/// apples-to-apples across all loops.
fn train_reward(won: bool, act_index: u8, floor: u32) -> f64 {
    if won {
        120.0
    } else {
        let base = progress_score(false, act_index, floor);
        if act_index >= 3 {
            base + 4.0
        } else {
            base
        }
    }
}

#[derive(Clone, Default)]
struct BrokerWeights {
    card_bonus: HashMap<CardId, f64>,
    /// Learned Act-stratified card timing adjustments (`0=Act1, 1=Act2, 2=Act3`).
    act_card_bonus: [HashMap<CardId, f64>; 3],
    upg_bonus: HashMap<CardId, f64>,
    /// Learned pairwise excess-synergy bonus for canonical ordered pairs `(min, max)`.
    pair_bonus: HashMap<(CardId, CardId), f64>,
    /// Learned relic value bonus (Boss Relics & Shop Relics).
    relic_bonus: HashMap<RelicId, f64>,
    /// Learned event-option value bonus `(EventId, option_idx)` (covers Neow + all 74 events).
    event_bonus: HashMap<(EventId, usize), f64>,
    skip_bias: f64,
    /// Per-card skip-threshold scaling above 18 cards to prevent deck bloat.
    deck_size_penalty: f64,
    shady_synergy: f64,
    debt_synergy: f64,
    curse_synergy: f64,
    durability_synergy: f64,
}

impl BrokerWeights {
    fn save_to_file(&self, path: &Path) -> std::io::Result<()> {
        let mut out = String::new();
        out.push_str(&format!("SCALAR\tskip_bias\t{:.6}\n", self.skip_bias));
        out.push_str(&format!(
            "SCALAR\tdeck_size_penalty\t{:.6}\n",
            self.deck_size_penalty
        ));
        out.push_str(&format!(
            "SCALAR\tshady_synergy\t{:.6}\n",
            self.shady_synergy
        ));
        out.push_str(&format!("SCALAR\tdebt_synergy\t{:.6}\n", self.debt_synergy));
        out.push_str(&format!(
            "SCALAR\tcurse_synergy\t{:.6}\n",
            self.curse_synergy
        ));
        out.push_str(&format!(
            "SCALAR\tdurability_synergy\t{:.6}\n",
            self.durability_synergy
        ));
        let mut cards: Vec<(String, f64)> = self
            .card_bonus
            .iter()
            .map(|(k, v)| (format!("{k:?}"), *v))
            .collect();
        cards.sort_by(|a, b| a.0.cmp(&b.0));
        for (k, v) in cards {
            out.push_str(&format!("CARD\t{k}\t{v:.6}\n"));
        }
        for act in 0..3 {
            let mut ac: Vec<(String, f64)> = self.act_card_bonus[act]
                .iter()
                .map(|(k, v)| (format!("{k:?}"), *v))
                .collect();
            ac.sort_by(|a, b| a.0.cmp(&b.0));
            for (k, v) in ac {
                out.push_str(&format!("ACT_CARD\t{act}\t{k}\t{v:.6}\n"));
            }
        }
        let mut upgs: Vec<(String, f64)> = self
            .upg_bonus
            .iter()
            .map(|(k, v)| (format!("{k:?}"), *v))
            .collect();
        upgs.sort_by(|a, b| a.0.cmp(&b.0));
        for (k, v) in upgs {
            out.push_str(&format!("UPG\t{k}\t{v:.6}\n"));
        }
        let mut pairs: Vec<(String, String, f64)> = self
            .pair_bonus
            .iter()
            .map(|((a, b), v)| (format!("{a:?}"), format!("{b:?}"), *v))
            .collect();
        pairs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        for (a, b, v) in pairs {
            out.push_str(&format!("PAIR\t{a}\t{b}\t{v:.6}\n"));
        }
        let mut relics: Vec<(String, f64)> = self
            .relic_bonus
            .iter()
            .map(|(k, v)| (format!("{k:?}"), *v))
            .collect();
        relics.sort_by(|a, b| a.0.cmp(&b.0));
        for (k, v) in relics {
            out.push_str(&format!("RELIC\t{k}\t{v:.6}\n"));
        }
        let mut events: Vec<(String, usize, f64)> = self
            .event_bonus
            .iter()
            .map(|((eid, idx), v)| (format!("{eid:?}"), *idx, *v))
            .collect();
        events.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        for (e, idx, v) in events {
            out.push_str(&format!("EVENT\t{e}\t{idx}\t{v:.6}\n"));
        }
        fs::write(path, out)
    }

    fn load_from_file(path: &Path) -> Option<Self> {
        let content = fs::read_to_string(path).ok()?;
        let card_map: HashMap<String, CardId> = BROKER_POOL_IDS
            .iter()
            .copied()
            .chain([
                CardId::StrikeBroker,
                CardId::DefendBroker,
                CardId::BrokerCurse,
            ])
            .map(|id| (format!("{id:?}"), id))
            .collect();
        let relic_map: HashMap<String, RelicId> = RelicId::all()
            .iter()
            .copied()
            .map(|r| (format!("{r:?}"), r))
            .collect();
        let event_map: HashMap<String, EventId> = EventId::all()
            .iter()
            .copied()
            .map(|e| (format!("{e:?}"), e))
            .collect();
        let mut w = Self::default();
        for line in content.lines() {
            let cols: Vec<&str> = line.split('\t').collect();
            match cols.as_slice() {
                ["SCALAR", "skip_bias", v] => {
                    if let Ok(x) = v.parse() {
                        w.skip_bias = x;
                    }
                }
                ["SCALAR", "deck_size_penalty", v] => {
                    if let Ok(x) = v.parse() {
                        w.deck_size_penalty = x;
                    }
                }
                ["SCALAR", "shady_synergy", v] => {
                    if let Ok(x) = v.parse() {
                        w.shady_synergy = x;
                    }
                }
                ["SCALAR", "debt_synergy", v] => {
                    if let Ok(x) = v.parse() {
                        w.debt_synergy = x;
                    }
                }
                ["SCALAR", "curse_synergy", v] => {
                    if let Ok(x) = v.parse() {
                        w.curse_synergy = x;
                    }
                }
                ["SCALAR", "durability_synergy", v] => {
                    if let Ok(x) = v.parse() {
                        w.durability_synergy = x;
                    }
                }
                ["CARD", name, v] => {
                    if let (Some(&cid), Ok(x)) = (card_map.get(*name), v.parse()) {
                        w.card_bonus.insert(cid, x);
                    }
                }
                ["ACT_CARD", act_s, name, v] => {
                    if let (Ok(act), Some(&cid), Ok(x)) =
                        (act_s.parse::<usize>(), card_map.get(*name), v.parse())
                    {
                        if act < 3 {
                            w.act_card_bonus[act].insert(cid, x);
                        }
                    }
                }
                ["UPG", name, v] => {
                    if let (Some(&cid), Ok(x)) = (card_map.get(*name), v.parse()) {
                        w.upg_bonus.insert(cid, x);
                    }
                }
                ["PAIR", a, b, v] => {
                    if let (Some(&ca), Some(&cb), Ok(x)) =
                        (card_map.get(*a), card_map.get(*b), v.parse())
                    {
                        w.pair_bonus.insert(pair_key(ca, cb), x);
                    }
                }
                ["RELIC", name, v] => {
                    if let (Some(&rid), Ok(x)) = (relic_map.get(*name), v.parse()) {
                        w.relic_bonus.insert(rid, x);
                    }
                }
                ["EVENT", name, idx_s, v] => {
                    if let (Some(&eid), Ok(idx), Ok(x)) =
                        (event_map.get(*name), idx_s.parse::<usize>(), v.parse())
                    {
                        w.event_bonus.insert((eid, idx), x);
                    }
                }
                _ => {}
            }
        }
        Some(w)
    }
}

#[inline]
fn pair_key(a: CardId, b: CardId) -> (CardId, CardId) {
    if a <= b {
        (a, b)
    } else {
        (b, a)
    }
}

fn is_shady_gen(id: CardId) -> bool {
    matches!(
        id,
        CardId::Shakedown
            | CardId::BlackDeal
            | CardId::Safety
            | CardId::TrickBox
            | CardId::BargainBlitz
            | CardId::MoneyLaundering
            | CardId::SpecialOrder
            | CardId::SupplyRoute
            | CardId::Extravaganza
            | CardId::Masterpiece
    )
}

fn is_shady_payoff(id: CardId) -> bool {
    matches!(
        id,
        CardId::Connoisseur
            | CardId::MoneyLaundering
            | CardId::BargainBlitz
            | CardId::Replica
            | CardId::Tsukumogami
            | CardId::JunkStorm
            | CardId::SupplyRoute
            | CardId::TrickBox
    )
}

fn is_debt_gen(id: CardId) -> bool {
    matches!(
        id,
        CardId::LoanStrike
            | CardId::Installment
            | CardId::HushMoney
            | CardId::TripleLoan
            | CardId::ExtraTab
            | CardId::ScatterShot
            | CardId::CashAdvance
            | CardId::JointLiability
            | CardId::BlackDeal
    )
}

fn is_debt_payoff(id: CardId) -> bool {
    matches!(
        id,
        CardId::CompoundInterest
            | CardId::HiddenLedger
            | CardId::BlackCard
            | CardId::Deposit
            | CardId::NightFlight
            | CardId::MassCollection
            | CardId::EarlyRepayment
            | CardId::WriteOff
            | CardId::CashOut
    )
}

fn is_curse_or_exhaust_payoff(id: CardId) -> bool {
    matches!(
        id,
        CardId::CurseBurst
            | CardId::ChainOfCurses
            | CardId::CurseReturn
            | CardId::Patchwork
            | CardId::PawnRedemption
            | CardId::ReturnToSender
            | CardId::RipOff
            | CardId::Sorting
            | CardId::WardOff
            | CardId::Stocktaking
            | CardId::StockSort
            | CardId::StopLoss
            | CardId::FlipOver
    )
}

fn is_durability_payoff(id: CardId) -> bool {
    matches!(
        id,
        CardId::SilkVeil
            | CardId::MasterRepair
            | CardId::BreakageInsurance
            | CardId::RoughHandling
            | CardId::MasterBlade
    )
}

const VN_GLOBAL_FEATS: usize = 20;
const VN_FEAT_DIM: usize = VN_GLOBAL_FEATS + 80; // 20 global state/archetype features + 80 Broker pool cards

struct BrokerValueNet {
    d_in: usize,
    d_h1: usize,
    d_h2: usize,
    w1: Vec<f32>,
    b1: Vec<f32>,
    w2: Vec<f32>,
    b2: Vec<f32>,
    w3: Vec<f32>,
    b3: Vec<f32>,
}

impl BrokerValueNet {
    fn load_from_file(path: &str) -> Option<Self> {
        let text = fs::read_to_string(path).ok()?;
        let mut toks = text.split_whitespace();
        if toks.next()? != "VN1" {
            return None;
        }
        let d_in: usize = toks.next()?.parse().ok()?;
        let d_h1: usize = toks.next()?.parse().ok()?;
        let d_h2: usize = toks.next()?.parse().ok()?;
        let d_out: usize = toks.next()?.parse().ok()?;
        if d_in != VN_FEAT_DIM || d_out != 2 {
            return None;
        }
        let mut take_vec = |n: usize| -> Option<Vec<f32>> {
            let mut v = Vec::with_capacity(n);
            for _ in 0..n {
                v.push(toks.next()?.parse::<f32>().ok()?);
            }
            Some(v)
        };
        let w1 = take_vec(d_h1 * d_in)?;
        let b1 = take_vec(d_h1)?;
        let w2 = take_vec(d_h2 * d_h1)?;
        let b2 = take_vec(d_h2)?;
        let w3 = take_vec(2 * d_h2)?;
        let b3 = take_vec(2)?;
        Some(Self {
            d_in,
            d_h1,
            d_h2,
            w1,
            b1,
            w2,
            b2,
            w3,
            b3,
        })
    }

    fn predict(&self, x: &[f32; VN_FEAT_DIM]) -> f64 {
        const MAX_H: usize = 256;
        if self.d_h1 <= MAX_H && self.d_h2 <= MAX_H {
            let mut h1 = [0.0f32; MAX_H];
            for i in 0..self.d_h1 {
                let row = &self.w1[i * self.d_in..(i + 1) * self.d_in];
                let mut s = self.b1[i];
                for (&w, &v) in row.iter().zip(x.iter()) {
                    s += w * v;
                }
                h1[i] = s.max(0.0);
            }
            let h1_sl = &h1[..self.d_h1];
            let mut h2 = [0.0f32; MAX_H];
            for i in 0..self.d_h2 {
                let row = &self.w2[i * self.d_h1..(i + 1) * self.d_h1];
                let mut s = self.b2[i];
                for (&w, &v) in row.iter().zip(h1_sl.iter()) {
                    s += w * v;
                }
                h2[i] = s.max(0.0);
            }
            let h2_sl = &h2[..self.d_h2];
            let mut out = [self.b3[0], self.b3[1]];
            for o in 0..2 {
                let row = &self.w3[o * self.d_h2..(o + 1) * self.d_h2];
                let mut s = out[o];
                for (&w, &v) in row.iter().zip(h2_sl.iter()) {
                    s += w * v;
                }
                out[o] = s;
            }
            let p_win = 1.0 / (1.0 + (-out[0] as f64).exp());
            let prog = (out[1] as f64).clamp(0.0, 1.2);
            return 0.65 * p_win + 0.35 * prog;
        }
        let mut h1 = vec![0.0f32; self.d_h1];
        for i in 0..self.d_h1 {
            let row = &self.w1[i * self.d_in..(i + 1) * self.d_in];
            let mut s = self.b1[i];
            for (&w, &v) in row.iter().zip(x.iter()) {
                s += w * v;
            }
            h1[i] = s.max(0.0);
        }
        let mut h2 = vec![0.0f32; self.d_h2];
        for i in 0..self.d_h2 {
            let row = &self.w2[i * self.d_h1..(i + 1) * self.d_h1];
            let mut s = self.b2[i];
            for (&w, &v) in row.iter().zip(h1.iter()) {
                s += w * v;
            }
            h2[i] = s.max(0.0);
        }
        let mut out = [self.b3[0], self.b3[1]];
        for o in 0..2 {
            let row = &self.w3[o * self.d_h2..(o + 1) * self.d_h2];
            let mut s = out[o];
            for (&w, &v) in row.iter().zip(h2.iter()) {
                s += w * v;
            }
            out[o] = s;
        }
        let p_win = 1.0 / (1.0 + (-out[0] as f64).exp());
        let prog = (out[1] as f64).clamp(0.0, 1.2);
        0.65 * p_win + 0.35 * prog
    }
}

fn global_valuenet() -> Option<&'static BrokerValueNet> {
    static CELL: std::sync::OnceLock<Option<BrokerValueNet>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        let path = env::var("BROKER_VALUENET_PATH").ok()?;
        let trimmed = path.trim();
        if trimmed.is_empty() {
            return None;
        }
        let net = BrokerValueNet::load_from_file(trimmed);
        if net.is_some() {
            eprintln!("[BrokerValueNet] Loaded neural value network from {trimmed}");
        }
        net
    })
    .as_ref()
}

fn traj_recording_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| env::var("BROKER_TRAJ_OUT").is_ok_and(|s| !s.trim().is_empty()))
}

fn broker_pool_index_map() -> &'static HashMap<CardId, usize> {
    static MAP: std::sync::OnceLock<HashMap<CardId, usize>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        BROKER_POOL_IDS
            .iter()
            .enumerate()
            .map(|(i, &id)| (id, i))
            .collect()
    })
}

/// Strongly-typed 0-based Act index (`0=Act 1, 1=Act 2, 2=Act 3`) to prevent
/// accidental mixing with 1-based `RunState::act_index` (`1..=3`).
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ActIndex0(u8);

impl ActIndex0 {
    #[inline]
    fn from_zero_based(v: u8) -> Self {
        Self(v.min(2))
    }
    #[inline]
    fn from_one_based(v: u8) -> Self {
        Self(v.saturating_sub(1).min(2))
    }
    #[inline]
    fn as_u8(self) -> u8 {
        self.0
    }
    #[inline]
    fn as_usize(self) -> usize {
        self.0 as usize
    }
}

fn extract_state_features(
    deck: &[(CardId, bool)],
    hp: i32,
    max_hp: i32,
    gold: i32,
    act_index: u8,
    floor: i32,
    relic_count: usize,
) -> [f32; VN_FEAT_DIM] {
    let mut f = [0.0f32; VN_FEAT_DIM];
    let dlen = deck.len().max(1) as f32;
    let pool_idx = broker_pool_index_map();
    let mut curse_cnt = 0.0f32;
    let mut upg_cnt = 0.0f32;
    let mut shady_gen_cnt = 0.0f32;
    let mut shady_payoff_cnt = 0.0f32;
    let mut debt_gen_cnt = 0.0f32;
    let mut debt_payoff_cnt = 0.0f32;
    let mut dur_cnt = 0.0f32;
    let mut dur_payoff_cnt = 0.0f32;
    let mut curse_payoff_cnt = 0.0f32;
    let mut scaling_cnt = 0.0f32;
    let mut draw_energy_cnt = 0.0f32;
    for &(cid, upg) in deck {
        if cid == CardId::BrokerCurse {
            curse_cnt += 1.0;
        }
        if upg {
            upg_cnt += 1.0;
        }
        if is_shady_gen(cid) {
            shady_gen_cnt += 1.0;
        }
        if is_shady_payoff(cid) {
            shady_payoff_cnt += 1.0;
        }
        if is_debt_gen(cid) {
            debt_gen_cnt += 1.0;
        }
        if is_debt_payoff(cid) {
            debt_payoff_cnt += 1.0;
        }
        if sts2_core::broker::max_durability(cid) > 0 {
            dur_cnt += 1.0;
        }
        if is_durability_payoff(cid) {
            dur_payoff_cnt += 1.0;
        }
        if is_curse_or_exhaust_payoff(cid) {
            curse_payoff_cnt += 1.0;
        }
        let st = sts2_runai::eval::card_stats::card_stats(cid, upg);
        if st.scaling {
            scaling_cnt += 1.0;
        }
        if st.draw > 0.0 || st.energy > 0.0 {
            draw_energy_cnt += 1.0;
        }
        if let Some(&pos) = pool_idx.get(&cid) {
            if VN_GLOBAL_FEATS + pos < VN_FEAT_DIM {
                f[VN_GLOBAL_FEATS + pos] += if upg { 0.42 } else { 0.33 };
            }
        }
    }
    f[0] = (hp as f32) / (max_hp.max(1) as f32);
    f[1] = (max_hp as f32) / 100.0;
    f[2] = (gold as f32).min(800.0) / 400.0;
    f[3] = if act_index == 0 { 1.0 } else { 0.0 };
    f[4] = if act_index == 1 { 1.0 } else { 0.0 };
    f[5] = if act_index >= 2 { 1.0 } else { 0.0 };
    f[6] = (floor.max(0) as f32) / 17.0;
    f[7] = (deck.len() as f32) / 40.0;
    f[8] = curse_cnt / 6.0;
    f[9] = upg_cnt / dlen;
    f[10] = (relic_count as f32) / 15.0;
    f[11] = shady_gen_cnt / 6.0;
    f[12] = debt_gen_cnt / 6.0;
    f[13] = dur_cnt / 6.0;
    f[14] = shady_payoff_cnt / 5.0;
    f[15] = (debt_payoff_cnt / (debt_gen_cnt + 1.0)).min(2.0);
    f[16] = (dur_payoff_cnt / (dur_cnt + 1.0)).min(2.0);
    f[17] = curse_payoff_cnt / 5.0;
    f[18] = scaling_cnt / 8.0;
    f[19] = draw_energy_cnt / 8.0;
    f
}

#[derive(Clone, Default)]
struct RunTelemetry {
    seed: i32,
    won: bool,
    act_index: u8,
    floor: u32,
    final_hp: i32,
    final_relics: usize,
    final_relic_ids: Vec<RelicId>,
    final_deck: Vec<(CardId, bool)>,
    ever_owned: HashMap<CardId, (bool, bool, u8)>, // (ever_base, ever_upg, first_act_0based) across entire run (captures broken durability cards!)
    offered_cards: Vec<(CardId, bool)>,            // (card_id, was_picked)
    event_choices: Vec<(EventId, usize)>, // (event_id, chosen_option_idx) across Neow & all 74 events
    traj_samples: Vec<[f32; VN_FEAT_DIM]>,
    steps: usize,
    outcome_ok: bool,
}

struct BrokerMetaPolicy {
    inner: HeuristicPolicy,
    weights: BrokerWeights,
    epsilon: f64,
    rng_state: u64,
    ever_owned_shared: std::sync::Arc<std::sync::Mutex<HashMap<CardId, (bool, bool, u8)>>>,
    offered_cards_shared: std::sync::Arc<std::sync::Mutex<Vec<(CardId, bool)>>>,
    event_choices_shared: std::sync::Arc<std::sync::Mutex<Vec<(EventId, usize)>>>,
    traj_shared: std::sync::Arc<std::sync::Mutex<Vec<[f32; VN_FEAT_DIM]>>>,
    trace_enabled: bool,
    trace_lines: Vec<String>,
}

impl BrokerMetaPolicy {
    fn new(
        weights: BrokerWeights,
        epsilon: f64,
        seed: i32,
        trace_enabled: bool,
        ever_owned_shared: std::sync::Arc<std::sync::Mutex<HashMap<CardId, (bool, bool, u8)>>>,
        offered_cards_shared: std::sync::Arc<std::sync::Mutex<Vec<(CardId, bool)>>>,
        event_choices_shared: std::sync::Arc<std::sync::Mutex<Vec<(EventId, usize)>>>,
        traj_shared: std::sync::Arc<std::sync::Mutex<Vec<[f32; VN_FEAT_DIM]>>>,
    ) -> Self {
        Self {
            inner: HeuristicPolicy::new(),
            weights,
            epsilon,
            rng_state: (seed as u64)
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407),
            ever_owned_shared,
            offered_cards_shared,
            event_choices_shared,
            traj_shared,
            trace_enabled,
            trace_lines: Vec::new(),
        }
    }

    fn next_f64(&mut self) -> f64 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1);
        ((self.rng_state >> 11) as f64) / ((1u64 << 53) as f64)
    }

    fn next_usize(&mut self, n: usize) -> usize {
        if n <= 1 {
            return 0;
        }
        ((self.next_f64() * (n as f64)) as usize).min(n - 1)
    }

    fn card_score(&self, cid: CardId, deck: &[(CardId, bool)], act_index: u8) -> f64 {
        let act_slot = (act_index as usize).min(2);
        let mut s = *self.weights.card_bonus.get(&cid).unwrap_or(&0.0)
            + *self.weights.act_card_bonus[act_slot]
                .get(&cid)
                .unwrap_or(&0.0);
        // Card-type-aware duplicate penalty: only truly non-stacking Powers suffer sharp 2nd-copy penalty;
        // stackable engine Powers (CompoundInterest, Backyard, Connoisseur, HaggleDown, FireSale, VipTreatment, etc.) stay lightly penalized.
        let copies = deck.iter().filter(|(id, _)| *id == cid).count();
        let is_non_stacking_power = matches!(
            cid,
            CardId::HiddenLedger
                | CardId::DoubleContract
                | CardId::ForbiddenTome
                | CardId::BlackCard
        );
        let st = sts2_runai::eval::card_stats::card_stats(cid, false);
        if is_non_stacking_power && copies >= 1 {
            s -= 0.22 * (copies as f64);
        } else if copies >= 2 {
            let dup_pen = if st.cost <= 0.0 || st.draw >= 2.0 {
                0.05
            } else {
                0.12
            };
            s -= dup_pen * (copies as f64 - 1.0);
        }
        // Deck-size pressure is handled solely in PickCardReward::Skip / ShopBuyCard
        // (avoids double-penalizing 24–33 card Broker decks that thrive with durability/curse buffer).

        // Act-phase curve guidance using real Broker card_stats
        if act_index == 0 {
            // Act 1 values frontloaded damage & efficient block; extra urgency if deck lacks early floor
            let mut frontload_atks = 0usize;
            let mut strong_blks = 0usize;
            for &(did, dupg) in deck {
                let ds = sts2_runai::eval::card_stats::card_stats(did, dupg);
                if ds.damage_per_play >= 10.0 {
                    frontload_atks += 1;
                }
                if ds.block_per_play >= 8.0 {
                    strong_blks += 1;
                }
            }
            if st.damage_per_play >= 10.0 {
                let atk_scale = if frontload_atks >= 4 && strong_blks < 2 {
                    0.05
                } else {
                    0.08
                };
                s += atk_scale * (st.frontload() / 8.0).min(1.5);
                if frontload_atks < 2 {
                    s += 0.06;
                }
            }
            if st.block_per_play >= 8.0 {
                s += 0.05;
                if strong_blks < 2 {
                    s += 0.05;
                }
            }
        } else {
            // Act 2/3 values scaling & draw engines, plus a minimum strong-block floor against heavy multi-hits
            if st.scaling || st.draw >= 2.0 {
                s += 0.08;
            }
            if act_index >= 2 && (st.scaling || st.block_per_play >= 12.0) {
                s += 0.07;
            }
            if act_index >= 2 && st.scaling {
                let scaling_cnt = deck
                    .iter()
                    .filter(|(did, dupg)| {
                        sts2_runai::eval::card_stats::card_stats(*did, *dupg).scaling
                    })
                    .count();
                if scaling_cnt < 3 {
                    s += 0.08;
                }
            }
            if st.block_per_play >= 8.0 {
                let strong_blks = deck
                    .iter()
                    .filter(|(did, dupg)| {
                        sts2_runai::eval::card_stats::card_stats(*did, *dupg).block_per_play >= 8.0
                    })
                    .count();
                if strong_blks < 4 {
                    s += 0.09;
                }
            }
        }
        // Act 1/2 AoE readiness floor for multi-enemy hallways and Act 2 elites
        if act_index <= 1 && st.aoe {
            let aoe_cnt = deck
                .iter()
                .filter(|(did, dupg)| sts2_runai::eval::card_stats::card_stats(*did, *dupg).aoe)
                .count();
            if aoe_cnt < 2 {
                s += 0.07;
            }
        }
        // Maintain brisk cycle speed in thicker (24+) Broker decks
        if deck.len() >= 24 && (st.draw >= 2.0 || st.energy >= 1.0) {
            s += 0.06;
        }

        // Energy-curve guard: discourage clunky non-Debt 2+ cost bloat when deck already has many heavy cards
        if st.cost >= 2.0 && !is_debt_gen(cid) {
            let heavy_cnt = deck
                .iter()
                .filter(|(id, upg)| {
                    !is_debt_gen(*id)
                        && sts2_runai::eval::card_stats::card_stats(*id, *upg).cost >= 2.0
                })
                .count();
            if heavy_cnt >= 5 {
                s -= 0.07 * ((heavy_cnt - 4).min(4) as f64);
            }
        }

        // Exact Broker mechanic synergy counters (replaces brittle string matching)
        let shady_cnt = deck.iter().filter(|(id, _)| is_shady_gen(*id)).count();
        if is_shady_payoff(cid) && shady_cnt > 0 {
            s += self.weights.shady_synergy * (shady_cnt.min(4) as f64);
        } else if is_shady_gen(cid) && shady_cnt > 0 {
            let damp = if shady_cnt >= 3 { 0.40 } else { 0.70 };
            s += self.weights.shady_synergy * damp * (shady_cnt.min(3) as f64);
        }
        let debt_cnt = deck.iter().filter(|(id, _)| is_debt_gen(*id)).count();
        if is_debt_payoff(cid) && debt_cnt > 0 {
            s += self.weights.debt_synergy * (debt_cnt.min(4) as f64);
        } else if is_debt_gen(cid) && deck.iter().any(|(id, _)| is_debt_payoff(*id)) {
            s += self.weights.debt_synergy * 0.8;
        }
        let dur_cnt = deck
            .iter()
            .filter(|(id, _)| sts2_core::broker::max_durability(*id) > 0)
            .count();
        let curse_cnt = deck
            .iter()
            .filter(|(id, _)| *id == CardId::BrokerCurse)
            .count();
        if is_curse_or_exhaust_payoff(cid) && (curse_cnt > 0 || dur_cnt >= 3) {
            let eff = (curse_cnt + (dur_cnt / 2)).min(4) as f64;
            s += self.weights.curse_synergy * eff;
        }
        if is_durability_payoff(cid) && dur_cnt >= 2 {
            s += self.weights.durability_synergy * (dur_cnt.min(5) as f64);
        }
        // Act 2/3 archetype concentration: reward leaning into an established Shady or Debt core
        // and reduce off-archetype dilution once committed.
        if act_index >= 1 {
            let has_sp = deck.iter().any(|(id, _)| is_shady_payoff(*id));
            let has_dp = deck.iter().any(|(id, _)| is_debt_payoff(*id));
            let shady_core = shady_cnt >= 3 && has_sp;
            let debt_core = debt_cnt >= 3 && has_dp;
            if shady_core && !debt_core {
                if is_shady_gen(cid) || is_shady_payoff(cid) || cid == CardId::Replica {
                    s += 0.08;
                } else if is_debt_gen(cid) && !is_shady_gen(cid) {
                    s -= 0.05;
                }
            } else if debt_core && !shady_core {
                if is_debt_gen(cid) || is_debt_payoff(cid) {
                    s += 0.08;
                } else if is_shady_gen(cid) && !is_debt_gen(cid) {
                    s -= 0.05;
                }
            }
            let has_durp = deck.iter().any(|(id, _)| is_durability_payoff(*id));
            if dur_cnt >= 5 && has_durp {
                if is_durability_payoff(cid) || sts2_core::broker::max_durability(cid) > 0 {
                    s += 0.06;
                }
            }
        }
        // v1.4.1 Replica (0-cost, generates 2(3) Shady Goods) synergy with hand/shady engines
        if cid == CardId::Replica
            && deck.iter().any(|(id, _)| {
                matches!(
                    *id,
                    CardId::Connoisseur
                        | CardId::MoneyLaundering
                        | CardId::BargainBlitz
                        | CardId::Backyard
                )
            })
        {
            s += 0.08;
        }
        // Combo cloner (Imitation) loves high-impact/scaling cards in deck
        if cid == CardId::Imitation {
            let targets = deck
                .iter()
                .filter(|(id, upg)| {
                    let cs = sts2_runai::eval::card_stats::card_stats(*id, *upg);
                    cs.damage_per_play >= 14.0
                        || cs.block_per_play >= 12.0
                        || cs.scaling
                        || cs.energy >= 2.0
                })
                .count();
            s += 0.06 * (targets.min(4) as f64);
        }

        // Learned empirical-Bayes pair-synergy bonus across unique cards already in deck
        if !self.weights.pair_bonus.is_empty() {
            let mut seen = HashSet::new();
            let mut syn_sum = 0.0;
            let mut syn_hits = 0usize;
            for &(other, _) in deck {
                if other != cid && seen.insert(other) {
                    if let Some(&pb) = self.weights.pair_bonus.get(&pair_key(cid, other)) {
                        syn_sum += pb;
                        syn_hits += 1;
                    }
                }
            }
            if syn_hits > 0 {
                // Damped sum so large decks don't drown out single-card quality
                s += (syn_sum / (syn_hits as f64).sqrt()).clamp(-0.6, 0.8);
            }
        }
        s
    }
}

impl RunPolicy for BrokerMetaPolicy {
    fn prepare(&mut self, rm: &mut RunManager) {
        self.inner.prepare(rm);
    }

    fn choose(&mut self, rm: &RunManager, actions: &[RunAction]) -> Option<usize> {
        let base_idx = self.inner.choose(rm, actions)?;
        let phase = rm.phase();

        // Record all cards currently in master_deck so durability cards that later break
        // into BrokerCurse are still accurately tracked for ML & balance analytics.
        if let Ok(mut map) = self.ever_owned_shared.lock() {
            let cur_act = ActIndex0::from_one_based(rm.run_state.act_index as u8).as_u8();
            for c in &rm.run_state.master_deck {
                let entry = map.entry(c.card_id).or_insert((false, false, cur_act));
                if c.upgraded {
                    entry.1 = true;
                } else {
                    entry.0 = true;
                }
                entry.2 = entry.2.min(cur_act);
            }
        }

        if self.trace_enabled && self.trace_lines.len() < 60 {
            if let Some(cs) = rm.combat.as_ref() {
                let p_hp = cs.player.current_hp;
                let p_e = cs.player.energy;
                let debt = current_debt(cs);
                let act = &actions[base_idx];
                self.trace_lines.push(format!(
                    "R{} HP={}/{} E={} Debt={} Hand={} -> {:?}",
                    cs.round,
                    p_hp,
                    cs.player.max_hp,
                    p_e,
                    debt,
                    cs.player.hand.len(),
                    act
                ));
            }
        }

        // Phase-agnostic interactive deck selections from Events / Neow / Relics
        // (RemoveDeckCard, UpgradeDeckCard, TransformDeckCard) using Broker learned weights + ValueNet.
        if matches!(actions.first(), Some(RunAction::RemoveDeckCard { .. })) {
            let view = VisibleRunView::from_run_manager(rm);
            let deck_pairs: Vec<(CardId, bool)> =
                view.deck.iter().map(|d| (d.card_id, d.upgraded)).collect();
            let vn_opt = global_valuenet();
            let v_base = vn_opt.map(|vn| {
                let f0 = extract_state_features(
                    &deck_pairs,
                    view.hp,
                    view.max_hp,
                    view.gold,
                    view.act_index,
                    view.act_floor,
                    view.relics.len(),
                );
                vn.predict(&f0)
            });
            let curse_synergy_deck = view
                .deck
                .iter()
                .any(|c| is_curse_or_exhaust_payoff(c.card_id));
            let mut best_a = base_idx;
            let mut best_val = f64::NEG_INFINITY;
            for (ai, act) in actions.iter().enumerate() {
                if let RunAction::RemoveDeckCard { idx } = act {
                    if let Some(c) = view.deck.get(*idx) {
                        let base_anchor = if ai == base_idx { 0.08 } else { 0.0 };
                        let is_other_curse = c.card_id != CardId::BrokerCurse
                            && sts2_runai::eval::card_stats::card_stats(c.card_id, c.upgraded)
                                .curse_like;
                        let vn_delta = match (vn_opt, v_base) {
                            (Some(vn), Some(v0)) if *idx < deck_pairs.len() => {
                                let mut cand = deck_pairs.clone();
                                cand.remove(*idx);
                                let f1 = extract_state_features(
                                    &cand,
                                    view.hp,
                                    view.max_hp,
                                    view.gold,
                                    view.act_index,
                                    view.act_floor,
                                    view.relics.len(),
                                );
                                2.5 * (vn.predict(&f1) - v0)
                            }
                            _ => 0.0,
                        };
                        let val = base_anchor
                            + vn_delta
                            + if is_other_curse {
                                1.50
                            } else if c.card_id == CardId::BrokerCurse && !curse_synergy_deck {
                                1.40
                            } else if c.card_id == CardId::StrikeBroker && !c.upgraded {
                                1.00
                            } else if c.card_id == CardId::DefendBroker && !c.upgraded {
                                0.82
                            } else {
                                let cb = self
                                    .weights
                                    .card_bonus
                                    .get(&c.card_id)
                                    .copied()
                                    .unwrap_or(0.0);
                                -cb - if c.upgraded { 0.35 } else { 0.0 }
                            };
                        if val > best_val {
                            best_val = val;
                            best_a = ai;
                        }
                    }
                }
            }
            return Some(best_a);
        }

        if matches!(actions.first(), Some(RunAction::UpgradeDeckCard { .. })) {
            let view = VisibleRunView::from_run_manager(rm);
            let deck_pairs: Vec<(CardId, bool)> =
                view.deck.iter().map(|d| (d.card_id, d.upgraded)).collect();
            let vn_opt = global_valuenet();
            let v_base = vn_opt.map(|vn| {
                let f0 = extract_state_features(
                    &deck_pairs,
                    view.hp,
                    view.max_hp,
                    view.gold,
                    view.act_index,
                    view.act_floor,
                    view.relics.len(),
                );
                vn.predict(&f0)
            });
            let unupg: Vec<(usize, CardId)> = view
                .deck
                .iter()
                .enumerate()
                .filter(|(_, c)| !c.upgraded)
                .map(|(pos, c)| (pos, c.card_id))
                .collect();
            let mut best_a = base_idx;
            let mut best_val = f64::NEG_INFINITY;
            for (ai, act) in actions.iter().enumerate() {
                if let RunAction::UpgradeDeckCard { idx } = act {
                    if let Some(&(deck_pos, cid)) = unupg.get(*idx) {
                        let base_anchor = if ai == base_idx { 0.10 } else { 0.0 };
                        let upg_b = self.weights.upg_bonus.get(&cid).copied().unwrap_or(0.0);
                        let card_b =
                            self.weights.card_bonus.get(&cid).copied().unwrap_or(0.0) * 0.25;
                        let key_upg = match cid {
                            CardId::SpecialOrder
                            | CardId::Extravaganza
                            | CardId::VipTreatment
                            | CardId::Backyard => 0.22,
                            CardId::Deposit
                            | CardId::MasterBlade
                            | CardId::PreOpen
                            | CardId::Replica => 0.14,
                            CardId::CompoundInterest
                            | CardId::Connoisseur
                            | CardId::MoneyLaundering
                            | CardId::BreakageInsurance => 0.10,
                            _ => 0.0,
                        };
                        let vn_delta = match (vn_opt, v_base) {
                            (Some(vn), Some(v0)) if deck_pos < deck_pairs.len() => {
                                let mut cand = deck_pairs.clone();
                                cand[deck_pos].1 = true;
                                let f1 = extract_state_features(
                                    &cand,
                                    view.hp,
                                    view.max_hp,
                                    view.gold,
                                    view.act_index,
                                    view.act_floor,
                                    view.relics.len(),
                                );
                                3.0 * (vn.predict(&f1) - v0)
                            }
                            _ => 0.0,
                        };
                        let val = base_anchor + upg_b + card_b + key_upg + vn_delta;
                        if val > best_val {
                            best_val = val;
                            best_a = ai;
                        }
                    }
                }
            }
            return Some(best_a);
        }

        if matches!(actions.first(), Some(RunAction::TransformDeckCard { .. }))
            && !actions.contains(&RunAction::ConfirmDeckSelection)
        {
            let view = VisibleRunView::from_run_manager(rm);
            let deck_pairs: Vec<(CardId, bool)> =
                view.deck.iter().map(|d| (d.card_id, d.upgraded)).collect();
            let vn_opt = global_valuenet();
            let v_base = vn_opt.map(|vn| {
                let f0 = extract_state_features(
                    &deck_pairs,
                    view.hp,
                    view.max_hp,
                    view.gold,
                    view.act_index,
                    view.act_floor,
                    view.relics.len(),
                );
                vn.predict(&f0)
            });
            let eligible = rm.transform_eligible_deck_indices();
            let mut best_a = base_idx;
            let mut best_val = f64::NEG_INFINITY;
            for (ai, act) in actions.iter().enumerate() {
                if let RunAction::TransformDeckCard { idx } = act {
                    if let Some(&deck_pos) = eligible.get(*idx) {
                        if let Some(c) = view.deck.get(deck_pos) {
                            let base_anchor = if ai == base_idx { 0.08 } else { 0.0 };
                            let vn_delta = match (vn_opt, v_base) {
                                (Some(vn), Some(v0)) if deck_pos < deck_pairs.len() => {
                                    let mut cand = deck_pairs.clone();
                                    cand.remove(deck_pos);
                                    let f1 = extract_state_features(
                                        &cand,
                                        view.hp,
                                        view.max_hp,
                                        view.gold,
                                        view.act_index,
                                        view.act_floor,
                                        view.relics.len(),
                                    );
                                    1.5 * (vn.predict(&f1) - v0)
                                }
                                _ => 0.0,
                            };
                            let val = base_anchor
                                + vn_delta
                                + if c.card_id == CardId::StrikeBroker && !c.upgraded {
                                    1.00
                                } else if c.card_id == CardId::DefendBroker && !c.upgraded {
                                    0.85
                                } else {
                                    let cb = self
                                        .weights
                                        .card_bonus
                                        .get(&c.card_id)
                                        .copied()
                                        .unwrap_or(0.0);
                                    -cb - if c.upgraded { 0.35 } else { 0.0 }
                                };
                            if val > best_val {
                                best_val = val;
                                best_a = ai;
                            }
                        }
                    }
                }
            }
            return Some(best_a);
        }

        // Phase::Event (Neow + all 74 events) with learned event_bonus + epsilon exploration
        // (MctsCombatPolicy still applies veto_lethal_event_choice on top for HP safety).
        if phase == Phase::Event && actions.len() > 1 {
            let view = VisibleRunView::from_run_manager(rm);
            if let Some(eid) = view.current_event {
                let chosen_idx = if self.epsilon > 0.0 && self.next_f64() < self.epsilon {
                    self.next_usize(actions.len())
                } else if !self.weights.event_bonus.is_empty() {
                    let mut best_a = base_idx;
                    let mut best_val = f64::NEG_INFINITY;
                    for (ai, act) in actions.iter().enumerate() {
                        let base_anchor = if ai == base_idx { 0.06 } else { 0.0 };
                        let val = match act {
                            RunAction::EventChoice { idx } => {
                                base_anchor
                                    + self
                                        .weights
                                        .event_bonus
                                        .get(&(eid, *idx))
                                        .copied()
                                        .unwrap_or(0.0)
                            }
                            _ => base_anchor - 5.0,
                        };
                        if val > best_val {
                            best_val = val;
                            best_a = ai;
                        }
                    }
                    best_a
                } else {
                    base_idx
                };
                if let RunAction::EventChoice { idx } = actions[chosen_idx] {
                    if let Ok(mut guard) = self.event_choices_shared.lock() {
                        guard.push((eid, idx));
                    }
                }
                return Some(chosen_idx);
            }
        }

        // Card reward override with learned weights + optional exploration
        if phase == Phase::CardReward {
            let view = VisibleRunView::from_run_manager(rm);
            let offers = &view.offers.card_rewards;
            if !offers.is_empty() {
                let deck_pairs: Vec<(CardId, bool)> =
                    view.deck.iter().map(|d| (d.card_id, d.upgraded)).collect();
                let vn_opt = global_valuenet();
                let base_feat_opt = if vn_opt.is_some() || traj_recording_enabled() {
                    let bf = extract_state_features(
                        &deck_pairs,
                        view.hp,
                        view.max_hp,
                        view.gold,
                        view.act_index,
                        view.act_floor,
                        view.relics.len(),
                    );
                    if traj_recording_enabled() {
                        if let Ok(mut tg) = self.traj_shared.lock() {
                            tg.push(bf);
                        }
                    }
                    Some(bf)
                } else {
                    None
                };
                let v_base = match (vn_opt, base_feat_opt.as_ref()) {
                    (Some(vn), Some(bf)) => vn.predict(bf),
                    _ => 0.0,
                };
                let chosen_idx = if self.epsilon > 0.0 && self.next_f64() < self.epsilon {
                    self.next_usize(actions.len())
                } else if !self.weights.card_bonus.is_empty()
                    || self.weights.skip_bias.abs() > 1e-6
                    || vn_opt.is_some()
                {
                    // Small tie-breaker anchor (+0.05) to HeuristicPolicy, letting learned card_score + BrokerValueNet drive picks
                    let mut best_a = base_idx;
                    let mut best_val = f64::NEG_INFINITY;
                    for (ai, act) in actions.iter().enumerate() {
                        let base_anchor = if ai == base_idx { 0.05 } else { 0.0 };
                        let val = match act {
                            RunAction::PickCardReward { idx: Some(oi) } => offers
                                .get(*oi)
                                .map(|c| {
                                    let learned_upg = self
                                        .weights
                                        .upg_bonus
                                        .get(&c.card_id)
                                        .copied()
                                        .unwrap_or(0.0);
                                    let upg_add = if c.upgraded {
                                        0.14 + learned_upg.max(0.0) * 0.55
                                    } else if view.act_index <= 1 && learned_upg >= 0.25 {
                                        0.04
                                    } else {
                                        0.0
                                    };
                                    let vn_delta = if let Some(vn) = vn_opt {
                                        let mut plus_deck = deck_pairs.clone();
                                        plus_deck.push((c.card_id, c.upgraded));
                                        let pf = extract_state_features(
                                            &plus_deck,
                                            view.hp,
                                            view.max_hp,
                                            view.gold,
                                            view.act_index,
                                            view.act_floor,
                                            view.relics.len(),
                                        );
                                        3.5 * (vn.predict(&pf) - v_base)
                                    } else {
                                        0.0
                                    };
                                    base_anchor
                                        + self.card_score(c.card_id, &deck_pairs, view.act_index)
                                        + upg_add
                                        + vn_delta
                                        + ucb_explore_bonus(c.card_id)
                                })
                                .unwrap_or(-9.0),
                            RunAction::PickCardReward { idx: None } => {
                                let excess = (deck_pairs.len() as f64 - 20.0).max(0.0);
                                let deck_pressure = excess * self.weights.deck_size_penalty
                                    + 0.0045 * excess * excess;
                                let act_skip_adj = if view.act_index == 0 && deck_pairs.len() < 15 {
                                    -0.55
                                } else if view.act_index == 0 && deck_pairs.len() < 18 {
                                    -0.28
                                } else if view.act_index >= 1 && deck_pairs.len() >= 30 {
                                    0.75
                                } else if view.act_index >= 1 && deck_pairs.len() >= 27 {
                                    0.48
                                } else if view.act_index >= 1 && deck_pairs.len() >= 24 {
                                    0.24
                                } else if view.act_index >= 1 && deck_pairs.len() >= 21 {
                                    0.10
                                } else {
                                    0.0
                                };
                                self.weights.skip_bias + deck_pressure + act_skip_adj
                            }
                            _ => base_anchor - 5.0,
                        };
                        if val > best_val {
                            best_val = val;
                            best_a = ai;
                        }
                    }
                    // Driftwood relic: if Skip wins and RerollCardReward is available, reroll once to see a fresh set of cards
                    if matches!(actions[best_a], RunAction::PickCardReward { idx: None }) {
                        if let Some(reroll_i) = actions
                            .iter()
                            .position(|a| matches!(a, RunAction::RerollCardReward))
                        {
                            best_a = reroll_i;
                        }
                    }
                    best_a
                } else {
                    base_idx
                };

                let picked_oi = match actions[chosen_idx] {
                    RunAction::PickCardReward { idx } => idx,
                    _ => None,
                };
                if let Some(oi) = picked_oi {
                    if let Some(c) = offers.get(oi) {
                        ucb_record_pick(c.card_id);
                    }
                }
                if let Ok(mut guard) = self.offered_cards_shared.lock() {
                    for (oi, c) in offers.iter().enumerate() {
                        guard.push((c.card_id, picked_oi == Some(oi)));
                    }
                }
                return Some(chosen_idx);
            }
        }

        // Broker-aware MapChoice nudge: prioritize Shop when rich/cursed, RestSite for key upgrades/low HP,
        // and adjust Elite risk by HP & deck readiness while keeping HeuristicV full-act pathing as anchor.
        if phase == Phase::MapChoice && actions.len() > 1 {
            let view = VisibleRunView::from_run_manager(rm);
            if let Some(map) = &view.map {
                let hp_ratio = view.hp as f64 / view.max_hp.max(1) as f64;
                let curse_cnt = view
                    .deck
                    .iter()
                    .filter(|c| c.card_id == CardId::BrokerCurse)
                    .count();
                let has_key_upg = view.deck.iter().any(|c| {
                    !c.upgraded
                        && matches!(
                            c.card_id,
                            CardId::CashAdvance
                                | CardId::Extravaganza
                                | CardId::VipTreatment
                                | CardId::Backyard
                                | CardId::Deposit
                                | CardId::MasterBlade
                                | CardId::PreOpen
                                | CardId::Replica
                                | CardId::CompoundInterest
                                | CardId::Connoisseur
                                | CardId::MoneyLaundering
                                | CardId::BreakageInsurance
                        )
                });
                let children: &[sts2_core::map::MapCoord] = match map.current {
                    Some(cur) => map.nodes.get(&cur).map_or(&[], |n| n.children.as_slice()),
                    None => map.start_children.as_slice(),
                };
                let mut best_a = base_idx;
                let mut best_val = f64::NEG_INFINITY;
                let room_bonus = |room: sts2_core::map::MapPointType| -> f64 {
                    use sts2_core::map::MapPointType;
                    match room {
                        MapPointType::Shop => {
                            if view.gold >= 300 {
                                0.62
                            } else if view.gold >= 220 || (curse_cnt >= 2 && view.gold >= 90) {
                                0.55
                            } else if view.gold < 75 {
                                -0.25
                            } else {
                                0.0
                            }
                        }
                        MapPointType::RestSite => {
                            if (view.act_index >= 2 && hp_ratio <= 0.62) || hp_ratio <= 0.45 {
                                0.55
                            } else if has_key_upg {
                                0.48
                            } else {
                                0.10
                            }
                        }
                        MapPointType::Elite => {
                            if hp_ratio <= 0.42 || (view.act_index >= 2 && hp_ratio <= 0.60) {
                                -0.65
                            } else if ((view.act_index >= 2 && hp_ratio >= 0.78)
                                || (view.act_index < 2 && hp_ratio >= 0.72))
                                && view.deck.len() >= 14
                            {
                                0.35
                            } else {
                                0.0
                            }
                        }
                        _ => 0.0,
                    }
                };
                for (ai, act) in actions.iter().enumerate() {
                    let base_anchor = if ai == base_idx { 0.45 } else { 0.0 };
                    let mut bonus = 0.0;
                    if let RunAction::Move { col } = act {
                        if let Some(coord) = children.iter().find(|c| c.col == *col) {
                            if let Some(node) = map.nodes.get(coord) {
                                bonus = room_bonus(node.room);
                            }
                        }
                    }
                    let val = base_anchor + bonus;
                    if val > best_val {
                        best_val = val;
                        best_a = ai;
                    }
                }
                return Some(best_a);
            }
        }

        // Campfire Rest vs Smith override: Broker-aware upgrade snowball vs survival HP threshold
        if phase == Phase::RestSite
            && actions
                .iter()
                .any(|a| matches!(a, RunAction::RestOption { idx: 1 }))
        {
            let view = VisibleRunView::from_run_manager(rm);
            let hp_ratio = view.hp as f64 / view.max_hp.max(1) as f64;
            let has_key_upg = view.deck.iter().any(|c| {
                !c.upgraded
                    && (matches!(
                        c.card_id,
                        CardId::SpecialOrder
                            | CardId::Extravaganza
                            | CardId::VipTreatment
                            | CardId::Backyard
                            | CardId::Deposit
                            | CardId::MasterBlade
                            | CardId::PreOpen
                            | CardId::Replica
                            | CardId::CompoundInterest
                            | CardId::Connoisseur
                            | CardId::MoneyLaundering
                            | CardId::BreakageInsurance
                    ) || self
                        .weights
                        .upg_bonus
                        .get(&c.card_id)
                        .copied()
                        .unwrap_or(0.0)
                        >= 0.18)
            });
            let base_rest = if view.act_index >= 1 { 0.34 } else { 0.28 };
            let rest_threshold = if view.act_index >= 2 && view.act_floor >= 13 {
                0.50
            } else if view.act_floor >= 13 {
                base_rest + 0.10
            } else {
                base_rest
            };
            let smith_hp_min = if view.act_floor < 13 { 0.60 } else { 0.68 };
            if hp_ratio <= rest_threshold {
                if let Some(pos) = actions
                    .iter()
                    .position(|a| matches!(a, RunAction::RestOption { idx: 0 }))
                {
                    return Some(pos);
                }
            } else if let Some(vn) = global_valuenet() {
                // Phase 2.5: AlphaZero 1-ply ValueNet lookahead for Rest vs Smith
                let deck_pairs: Vec<(CardId, bool)> =
                    view.deck.iter().map(|d| (d.card_id, d.upgraded)).collect();
                let healed_hp = (view.hp + (view.max_hp * 3 / 10).max(1)).min(view.max_hp);
                let f_rest = extract_state_features(
                    &deck_pairs,
                    healed_hp,
                    view.max_hp,
                    view.gold,
                    view.act_index,
                    view.act_floor as i32,
                    view.relics.len(),
                );
                let v_rest = vn.predict(&f_rest);
                let mut best_smith_v = f64::NEG_INFINITY;
                for (di, &(cid, upg)) in deck_pairs.iter().enumerate() {
                    if !upg && cid != CardId::BrokerCurse {
                        let mut cand = deck_pairs.clone();
                        cand[di].1 = true;
                        let f_sm = extract_state_features(
                            &cand,
                            view.hp,
                            view.max_hp,
                            view.gold,
                            view.act_index,
                            view.act_floor as i32,
                            view.relics.len(),
                        );
                        let v_sm = vn.predict(&f_sm);
                        if v_sm > best_smith_v {
                            best_smith_v = v_sm;
                        }
                    }
                }
                if best_smith_v > f64::NEG_INFINITY {
                    let want_idx = if v_rest > best_smith_v { 0 } else { 1 };
                    if let Some(pos) = actions.iter().position(
                        |a| matches!(a, RunAction::RestOption { idx } if *idx == want_idx),
                    ) {
                        return Some(pos);
                    }
                }
            } else if has_key_upg && hp_ratio >= smith_hp_min {
                if let Some(pos) = actions
                    .iter()
                    .position(|a| matches!(a, RunAction::RestOption { idx: 1 }))
                {
                    return Some(pos);
                }
            }
        }

        // Campfire SmithCard override with learned upgrade weights + key v1.4.1 upgrade awareness
        if phase == Phase::RestSite && matches!(actions.first(), Some(RunAction::SmithCard { .. }))
        {
            if self.epsilon > 0.0 && self.next_f64() < self.epsilon {
                return Some(self.next_usize(actions.len()));
            }
            if !self.weights.upg_bonus.is_empty() || !self.weights.card_bonus.is_empty() {
                let view = VisibleRunView::from_run_manager(rm);
                let has_shady_payoff = view.deck.iter().any(|c| is_shady_payoff(c.card_id));
                let has_debt_payoff = view.deck.iter().any(|c| is_debt_payoff(c.card_id));
                let mut best_a = base_idx;
                let mut best_val = f64::NEG_INFINITY;
                for (ai, act) in actions.iter().enumerate() {
                    if let RunAction::SmithCard { idx } = act {
                        let base_anchor = if ai == base_idx { 0.12 } else { 0.0 };
                        let cid = view.deck.get(*idx).map(|c| c.card_id);
                        let upg_b = cid
                            .and_then(|id| self.weights.upg_bonus.get(&id).copied())
                            .unwrap_or(0.0);
                        let card_b = cid
                            .and_then(|id| self.weights.card_bonus.get(&id).copied())
                            .unwrap_or(0.0)
                            * 0.25;
                        // Key cost-reduction / Innate / Retain / Engine upgrades in v1.4.1
                        let key_upg = match cid {
                            Some(
                                CardId::SpecialOrder
                                | CardId::Extravaganza
                                | CardId::VipTreatment
                                | CardId::Backyard,
                            ) => 0.22,
                            Some(
                                CardId::Deposit
                                | CardId::MasterBlade
                                | CardId::PreOpen
                                | CardId::Replica,
                            ) => 0.14,
                            Some(
                                CardId::CompoundInterest
                                | CardId::Connoisseur
                                | CardId::MoneyLaundering
                                | CardId::BreakageInsurance,
                            ) => 0.10,
                            _ => 0.0,
                        };
                        let mut ctx_upg = 0.0;
                        if let Some(id) = cid {
                            if has_shady_payoff
                                && (is_shady_gen(id)
                                    || is_shady_payoff(id)
                                    || id == CardId::Replica)
                            {
                                ctx_upg += 0.10;
                            }
                            if has_debt_payoff
                                && (is_debt_gen(id)
                                    || is_debt_payoff(id)
                                    || id == CardId::VipTreatment)
                            {
                                ctx_upg += 0.08;
                            }
                            if view.act_index == 0
                                && matches!(
                                    id,
                                    CardId::MasterBlade | CardId::Deposit | CardId::Backyard
                                )
                            {
                                ctx_upg += 0.06;
                            }
                        }
                        let val = base_anchor + upg_b + card_b + key_upg + ctx_upg;
                        if val > best_val {
                            best_val = val;
                            best_a = ai;
                        }
                    }
                }
                return Some(best_a);
            }
        }

        // Boss Relic selection override with learned relic_bonus
        if phase == Phase::BossRelic {
            let view = VisibleRunView::from_run_manager(rm);
            let offers = &view.offers.boss_relics;
            if !offers.is_empty() && !self.weights.relic_bonus.is_empty() {
                if self.epsilon > 0.0 && self.next_f64() < self.epsilon {
                    return Some(self.next_usize(actions.len()));
                }
                let mut best_a = base_idx;
                let mut best_val = f64::NEG_INFINITY;
                for (ai, act) in actions.iter().enumerate() {
                    if let RunAction::PickBossRelic { idx } = act {
                        let base_anchor = if ai == base_idx { 0.24 } else { 0.0 };
                        let bonus = offers
                            .get(*idx)
                            .and_then(|rid| self.weights.relic_bonus.get(rid).copied())
                            .unwrap_or(0.0);
                        let val = base_anchor + bonus;
                        if val > best_val {
                            best_val = val;
                            best_a = ai;
                        }
                    }
                }
                return Some(best_a);
            }
        }

        // Shop override: smart BrokerCurse / starter removal + ML-scored card & relic buys
        if phase == Phase::Shop && !self.weights.card_bonus.is_empty() {
            let view = VisibleRunView::from_run_manager(rm);
            if let Some(shop) = &view.offers.shop {
                let deck_pairs: Vec<(CardId, bool)> =
                    view.deck.iter().map(|d| (d.card_id, d.upgraded)).collect();
                let curse_synergy_deck = deck_pairs.iter().any(|(id, _)| {
                    matches!(
                        *id,
                        CardId::CurseBurst | CardId::ChainOfCurses | CardId::CurseReturn
                    )
                });
                let mut best_a = base_idx;
                let mut best_val = f64::NEG_INFINITY;
                let act3_spend = if view.act_index >= 2 { 0.16 } else { 0.0 };
                let vn_base = global_valuenet().map(|vn| {
                    let f0 = extract_state_features(
                        &deck_pairs,
                        view.hp,
                        view.max_hp,
                        view.gold,
                        view.act_index,
                        view.act_floor as i32,
                        view.relics.len(),
                    );
                    vn.predict(&f0)
                });
                for (ai, act) in actions.iter().enumerate() {
                    let base_anchor = if ai == base_idx { 0.14 } else { 0.0 };
                    let val = match act {
                        RunAction::ShopRemoveCard { deck_idx } => {
                            if let Some((cid, upg)) = deck_pairs.get(*deck_idx) {
                                let act_bonus = if view.act_index >= 1 { 0.18 } else { 0.0 };
                                let basic_cnt = deck_pairs
                                    .iter()
                                    .filter(|(id, u)| {
                                        !*u && matches!(
                                            *id,
                                            CardId::StrikeBroker | CardId::DefendBroker
                                        )
                                    })
                                    .count();
                                let basic_bloat_bonus = if basic_cnt >= 7 { 0.10 } else { 0.0 };
                                let is_other_curse = *cid != CardId::BrokerCurse
                                    && sts2_runai::eval::card_stats::card_stats(*cid, *upg)
                                        .curse_like;
                                let remove_val = if is_other_curse {
                                    1.45
                                } else if *cid == CardId::BrokerCurse && !curse_synergy_deck {
                                    1.35
                                } else if *cid == CardId::StrikeBroker
                                    && !*upg
                                    && deck_pairs.len() >= 12
                                {
                                    0.95 + act_bonus + basic_bloat_bonus
                                } else if *cid == CardId::DefendBroker
                                    && !*upg
                                    && deck_pairs.len() >= 14
                                {
                                    0.78 + act_bonus + basic_bloat_bonus
                                } else if !*upg
                                    && self.weights.card_bonus.get(cid).copied().unwrap_or(0.0)
                                        <= -0.45
                                    && deck_pairs.len() >= 16
                                {
                                    0.55 + act_bonus
                                } else {
                                    -0.50
                                };
                                let vn_delta = match (global_valuenet(), vn_base) {
                                    (Some(vn), Some(v0)) => {
                                        let mut cand = deck_pairs.clone();
                                        cand.remove(*deck_idx);
                                        let f1 = extract_state_features(
                                            &cand,
                                            view.hp,
                                            view.max_hp,
                                            (view.gold - shop.removal_cost as i32).max(0),
                                            view.act_index,
                                            view.act_floor as i32,
                                            view.relics.len(),
                                        );
                                        (vn.predict(&f1) - v0) * 4.5
                                    }
                                    _ => 0.0,
                                };
                                base_anchor + remove_val + act3_spend + vn_delta
                                    - (shop.removal_cost as f64 / 450.0)
                            } else {
                                -9.0
                            }
                        }
                        RunAction::ShopBuyCard { idx } => {
                            if let Some(Some(offer)) = shop.cards.get(*idx) {
                                let learned_upg = self
                                    .weights
                                    .upg_bonus
                                    .get(&offer.card.card_id)
                                    .copied()
                                    .unwrap_or(0.0);
                                let upg_add = if offer.card.upgraded {
                                    0.14 + learned_upg.max(0.0) * 0.55
                                } else if view.act_index <= 1 && learned_upg >= 0.25 {
                                    0.04
                                } else {
                                    0.0
                                };
                                let sc = self.card_score(
                                    offer.card.card_id,
                                    &deck_pairs,
                                    view.act_index,
                                ) + upg_add;
                                let excess = (deck_pairs.len() as f64 - 20.0).max(0.0);
                                let deck_pressure = excess * (self.weights.deck_size_penalty * 1.2)
                                    + 0.0045 * excess * excess;
                                let price_div = if view.gold >= 300 { 380.0 } else { 260.0 };
                                let vn_delta = match (global_valuenet(), vn_base) {
                                    (Some(vn), Some(v0)) => {
                                        let mut cand = deck_pairs.clone();
                                        cand.push((offer.card.card_id, offer.card.upgraded));
                                        let f1 = extract_state_features(
                                            &cand,
                                            view.hp,
                                            view.max_hp,
                                            (view.gold - offer.price as i32).max(0),
                                            view.act_index,
                                            view.act_floor as i32,
                                            view.relics.len(),
                                        );
                                        (vn.predict(&f1) - v0) * 4.5
                                    }
                                    _ => 0.0,
                                };
                                base_anchor + sc + act3_spend + vn_delta
                                    - deck_pressure
                                    - (offer.price as f64 / price_div)
                            } else {
                                -9.0
                            }
                        }
                        RunAction::ShopBuyRelic { idx } => {
                            if let Some(Some(offer)) = shop.relics.get(*idx) {
                                let rb = self
                                    .weights
                                    .relic_bonus
                                    .get(&offer.relic_id)
                                    .copied()
                                    .unwrap_or(0.0);
                                let price_div = if view.gold >= 300 { 650.0 } else { 480.0 };
                                let early_relic = if view.act_index <= 1 { 0.08 } else { 0.0 };
                                base_anchor + 0.65 + early_relic + rb + act3_spend
                                    - (offer.price as f64 / price_div)
                            } else {
                                -9.0
                            }
                        }
                        RunAction::ShopBuyPotion { idx } => {
                            if let Some(Some(offer)) = shop.potions.get(*idx) {
                                let hp_ratio = view.hp as f64 / view.max_hp.max(1) as f64;
                                let open_slots = (view.max_potion_slots.max(0) as usize)
                                    .saturating_sub(view.potions.len());
                                if open_slots == 0 {
                                    -1.0
                                } else {
                                    let need = if hp_ratio < 0.65 || view.act_index >= 1 {
                                        0.62
                                    } else if view.act_index == 0 && hp_ratio > 0.70 {
                                        0.23
                                    } else {
                                        0.38
                                    };
                                    let boss_pot_boost =
                                        if view.act_floor >= 12 && view.potions.len() < 2 {
                                            0.14
                                        } else {
                                            0.0
                                        };
                                    base_anchor + need + boss_pot_boost
                                        - (offer.price as f64 / 220.0)
                                }
                            } else {
                                -9.0
                            }
                        }
                        RunAction::LeaveShop => {
                            let gold_pressure = if view.gold >= 260 {
                                0.16
                            } else if view.act_index >= 2 && view.gold >= 120 {
                                0.12
                            } else if view.gold >= 180 {
                                0.08
                            } else {
                                0.0
                            };
                            (if ai == base_idx { 0.58 } else { 0.52 }) - gold_pressure
                        }
                        _ => base_anchor,
                    };
                    if val > best_val {
                        best_val = val;
                        best_a = ai;
                    }
                }
                return Some(best_a);
            }
        }

        Some(base_idx)
    }
}

fn ucb_explore_weight() -> f64 {
    static WEIGHT: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *WEIGHT.get_or_init(|| {
        env::var("BROKER_UCB_EXPLORE")
            .ok()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|v| v.is_finite() && *v > 0.0)
            .unwrap_or(0.0)
    })
}

fn ucb_pick_counts() -> &'static std::sync::Mutex<HashMap<CardId, u32>> {
    static COUNTS: std::sync::OnceLock<std::sync::Mutex<HashMap<CardId, u32>>> =
        std::sync::OnceLock::new();
    COUNTS.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

fn ucb_explore_bonus(cid: CardId) -> f64 {
    let w = ucb_explore_weight();
    if w <= 0.0 {
        return 0.0;
    }
    let cnt = ucb_pick_counts()
        .lock()
        .ok()
        .and_then(|m| m.get(&cid).copied())
        .unwrap_or(0);
    w / (1.0 + cnt as f64).sqrt()
}

fn ucb_record_pick(cid: CardId) {
    if ucb_explore_weight() <= 0.0 {
        return;
    }
    if let Ok(mut m) = ucb_pick_counts().lock() {
        *m.entry(cid).or_insert(0) += 1;
    }
}

fn run_single_broker(
    seed: i32,
    weights: &BrokerWeights,
    epsilon: f64,
    sims: u32,
    boss_sims: u32,
    trace: bool,
) -> (RunTelemetry, Vec<String>) {
    sts2_runai::rollout::ensure_content_installed();
    let mut rm = new_arena_run_manager_in_mode(
        seed,
        CharacterId::Broker,
        0,
        Act1Choice::Roll,
        GameVersion::default(),
        GameMode::Standard,
    );
    let mut budget = CombatBudgetKind::EvalStrong
        .budget(Some(sims), Some(boss_sims))
        .unwrap();
    if let Ok(s) = env::var("BROKER_ELITE_SIMS") {
        if let Ok(v) = s.parse::<u32>() {
            budget.elite_sims = Some(v);
        }
    }
    if let Ok(s) = env::var("BROKER_BOSS_SIMS") {
        if let Ok(v) = s.parse::<u32>() {
            budget.boss_sims = v;
        }
    }
    if let Ok(s) = env::var("BROKER_MOTIF_SIMS") {
        if let Ok(v) = s.parse::<u32>() {
            budget.motif_sims = Some(v);
        }
    }
    let ever_owned_shared = std::sync::Arc::new(std::sync::Mutex::new(HashMap::<
        CardId,
        (bool, bool, u8),
    >::new()));
    let offered_cards_shared =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::<(CardId, bool)>::new()));
    let event_choices_shared =
        std::sync::Arc::new(std::sync::Mutex::new(Vec::<(EventId, usize)>::new()));
    let traj_shared = std::sync::Arc::new(std::sync::Mutex::new(Vec::<[f32; VN_FEAT_DIM]>::new()));
    let meta = BrokerMetaPolicy::new(
        weights.clone(),
        epsilon,
        seed,
        trace,
        std::sync::Arc::clone(&ever_owned_shared),
        std::sync::Arc::clone(&offered_cards_shared),
        std::sync::Arc::clone(&event_choices_shared),
        std::sync::Arc::clone(&traj_shared),
    );
    let mut pol = MctsCombatPolicy::new(meta, budget, seed);
    let cfg = FullRunConfig {
        max_steps: 12000,
        livelock_stall_limit: 350,
        invincible: false,
        record_trace: false,
    };
    let report = drive_full_run(&mut rm, &mut pol, &cfg);
    let view = VisibleRunView::from_run_manager(&rm);
    let won = matches!(report.outcome, sts2_core::full_run::RunOutcome::Won);
    let outcome_ok = matches!(
        report.outcome,
        sts2_core::full_run::RunOutcome::Won | sts2_core::full_run::RunOutcome::Lost
    );
    let final_deck: Vec<(CardId, bool)> =
        view.deck.iter().map(|c| (c.card_id, c.upgraded)).collect();
    let mut ever_owned = ever_owned_shared
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    let end_act = ActIndex0::from_zero_based(view.act_index).as_u8();
    for &(cid, upg) in &final_deck {
        let entry = ever_owned.entry(cid).or_insert((false, false, end_act));
        if upg {
            entry.1 = true;
        } else {
            entry.0 = true;
        }
    }
    let offered = offered_cards_shared
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    let event_choices = event_choices_shared
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();
    let traj_samples = traj_shared.lock().map(|g| g.clone()).unwrap_or_default();
    let trace_lines = Vec::new();
    let tel = RunTelemetry {
        seed,
        won,
        act_index: view.act_index + 1,
        floor: view.act_floor.max(0) as u32,
        final_hp: view.hp,
        final_relics: view.relics.len(),
        final_relic_ids: view.relics.clone(),
        final_deck,
        ever_owned,
        offered_cards: offered,
        event_choices,
        traj_samples,
        steps: report.steps,
        outcome_ok,
    };
    (tel, trace_lines)
}

fn mode_diag() {
    sts2_runai::rollout::ensure_content_installed();
    println!("=== BROKER DIAGNOSTIC (8 seeds A0, sims=100/200) ===");
    let w = BrokerWeights::default();
    for seed in 1..=8 {
        let (t, _) = run_single_broker(seed, &w, 0.0, 100, 200, false);
        let curses = t
            .final_deck
            .iter()
            .filter(|(id, _)| *id == CardId::BrokerCurse)
            .count();
        let upgs = t.final_deck.iter().filter(|(_, u)| *u).count();
        println!(
            "seed={seed:2} ok={} won={:5} Act={} Fl={:2} HP={:3} relics={:2} deck={:2} (upg={:2}, curse={:2}) steps={}",
            t.outcome_ok, t.won, t.act_index, t.floor, t.final_hp, t.final_relics, t.final_deck.len(), upgs, curses, t.steps
        );
    }
}

fn bench_char(name: &str, ch: CharacterId, n: i32, sims: u32, boss_sims: u32) {
    let t0 = Instant::now();
    let cells: Vec<CellSpec> = (1..=n)
        .map(|seed| CellSpec {
            seed,
            character: ch,
            ascension: 0,
            policy: PolicyKind::Heuristic,
            combat: CombatBudgetKind::EvalStrong,
            sims_override: Some(sims),
            boss_sims_override: Some(boss_sims),
            max_steps: 12000,
            livelock_stall_limit: 350,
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
    // NOTE: act_index is 1-based (1=Act1, 2=Act2, 3=Act3)
    let act1_pass = rows.iter().filter(|r| r.won || r.act_index >= 2).count();
    let act2_pass = rows.iter().filter(|r| r.won || r.act_index >= 3).count();
    let avg_relics =
        rows.iter().map(|r| r.final_relics as f64).sum::<f64>() / rows.len().max(1) as f64;
    let avg_steps = rows.iter().map(|r| r.steps as f64).sum::<f64>() / rows.len().max(1) as f64;
    println!(
        "[{name:<9} A0 sims={sims}/{boss_sims}] n={n} ({:5.1}s) | ok={completed}/{n} | Act1={:5.1}% | Act2={:5.1}% | Win={:5.1}% | relics={avg_relics:.1} | steps={avg_steps:.0}",
        t0.elapsed().as_secs_f64(),
        100.0 * act1_pass as f64 / n as f64,
        100.0 * act2_pass as f64 / n as f64,
        100.0 * wins as f64 / n as f64,
    );
}

fn mode_bench(n: i32, sims: u32) {
    let boss_sims = sims * 2;
    println!("=== FAIR HEAD-TO-HEAD BENCHMARK (identical seeds 1..={n}, A0, Heuristic+MCTS {sims}/{boss_sims}) ===");
    bench_char("Ironclad", CharacterId::Ironclad, n, sims, boss_sims);
    bench_char("Silent", CharacterId::Silent, n, sims, boss_sims);
    bench_char("Defect", CharacterId::Defect, n, sims, boss_sims);
    bench_char("Broker", CharacterId::Broker, n, sims, boss_sims);
}

fn eval_batch(
    seeds: &[i32],
    weights: &BrokerWeights,
    epsilon: f64,
    sims: u32,
    boss_sims: u32,
) -> Vec<RunTelemetry> {
    seeds
        .par_iter()
        .map(|&s| run_single_broker(s, weights, epsilon, sims, boss_sims, false).0)
        .collect()
}

fn summarize_runs(label: &str, runs: &[RunTelemetry], elapsed: f64) -> f64 {
    let n = runs.len().max(1) as f64;
    let ok = runs.iter().filter(|r| r.outcome_ok).count();
    let act1 = runs.iter().filter(|r| r.won || r.act_index >= 2).count();
    let act2 = runs.iter().filter(|r| r.won || r.act_index >= 3).count();
    let wins = runs.iter().filter(|r| r.won).count();
    let avg_score = runs
        .iter()
        .map(|r| progress_score(r.won, r.act_index, r.floor))
        .sum::<f64>()
        / n;
    let avg_relics = runs.iter().map(|r| r.final_relics as f64).sum::<f64>() / n;
    let avg_deck = runs.iter().map(|r| r.final_deck.len() as f64).sum::<f64>() / n;
    println!(
        "[{label:<26}] n={} ({elapsed:5.1}s) | ok={ok} | Act1={:5.1}% | Act2={:5.1}% | Win={:5.1}% | score={avg_score:5.2} | relics={avg_relics:.1} | deck={avg_deck:.1}",
        runs.len(),
        100.0 * act1 as f64 / n,
        100.0 * act2 as f64 / n,
        100.0 * wins as f64 / n,
    );
    let _ = std::io::stdout().flush();
    avg_score
}

fn update_weights_from_runs(weights: &mut BrokerWeights, runs: &[RunTelemetry], lr: f64) {
    // Differential L2 weight decay: for large multi-shard AlphaZero batches (1,000+ runs),
    // refresh more aggressively so noisy early seeds wash out quickly while smoothing across gens.
    let (core_decay, aux_decay) = if runs.len() >= 1000 {
        (0.65, 0.60)
    } else {
        (0.97, 0.94)
    };
    for v in weights.card_bonus.values_mut() {
        *v *= core_decay;
    }
    for v in weights.pair_bonus.values_mut() {
        *v *= aux_decay;
    }
    for v in weights.relic_bonus.values_mut() {
        *v *= core_decay;
    }
    for v in weights.event_bonus.values_mut() {
        *v *= aux_decay;
    }
    for v in weights.upg_bonus.values_mut() {
        *v *= core_decay;
    }
    for act_map in &mut weights.act_card_bonus {
        for v in act_map.values_mut() {
            *v *= aux_decay;
        }
    }

    let n = runs.len().max(1) as f64;
    let base_score = runs
        .iter()
        .map(|r| train_reward(r.won, r.act_index, r.floor))
        .sum::<f64>()
        / n;
    let mut sum_present: HashMap<CardId, (f64, usize)> = HashMap::new();
    let mut sum_present_act: [HashMap<CardId, (f64, usize)>; 3] = Default::default();
    let mut act_reach_sum = [0.0f64; 3];
    let mut act_reach_cnt = [0usize; 3];
    let mut sum_upg: HashMap<CardId, (f64, usize)> = HashMap::new();
    let mut sum_base: HashMap<CardId, (f64, usize)> = HashMap::new();
    let mut offer_picked: HashMap<CardId, (f64, usize)> = HashMap::new();
    let mut offer_skipped: HashMap<CardId, (f64, usize)> = HashMap::new();

    for r in runs {
        let sc = train_reward(r.won, r.act_index, r.floor);
        for a in 0..3 {
            if r.act_index >= (a as u8 + 1) {
                act_reach_sum[a] += sc;
                act_reach_cnt[a] += 1;
            }
        }
        let mut seen: HashSet<CardId> = HashSet::new();
        let mut seen_upg: HashSet<CardId> = HashSet::new();
        let mut seen_base: HashSet<CardId> = HashSet::new();
        for (&cid, &(hb, hu, first_act)) in &r.ever_owned {
            seen.insert(cid);
            if hu {
                seen_upg.insert(cid);
            }
            if hb {
                seen_base.insert(cid);
            }
            let a = ActIndex0::from_zero_based(first_act).as_usize();
            let ae = sum_present_act[a].entry(cid).or_default();
            ae.0 += sc;
            ae.1 += 1;
        }
        for cid in seen {
            let e = sum_present.entry(cid).or_default();
            e.0 += sc;
            e.1 += 1;
        }
        for cid in seen_upg {
            let e = sum_upg.entry(cid).or_default();
            e.0 += sc;
            e.1 += 1;
        }
        for cid in seen_base {
            let e = sum_base.entry(cid).or_default();
            e.0 += sc;
            e.1 += 1;
        }
        // Counterfactual offer-controlled tracking (deduplicated per run per card)
        let mut seen_picked: HashSet<CardId> = HashSet::new();
        let mut seen_skipped: HashSet<CardId> = HashSet::new();
        for &(cid, picked) in &r.offered_cards {
            if picked {
                seen_picked.insert(cid);
            } else {
                seen_skipped.insert(cid);
            }
        }
        for cid in &seen_picked {
            let e = offer_picked.entry(*cid).or_default();
            e.0 += sc;
            e.1 += 1;
        }
        for cid in &seen_skipped {
            if !seen_picked.contains(cid) {
                let e = offer_skipped.entry(*cid).or_default();
                e.0 += sc;
                e.1 += 1;
            }
        }
    }

    // Empirical-Bayes shrunk lift update (prior weight m = 8), survivorship-debiased:
    // 1) Center raw presence lift around the 80-card pool mean so Act-survival does not inflate every card.
    // 2) Blend strongly (55%) with counterfactual offer-controlled lift (picked vs skipped on offered runs).
    let m = 8.0;
    let mut raw_pres_lifts: HashMap<CardId, f64> = HashMap::new();
    for &cid in BROKER_POOL_IDS {
        if let Some(&(s, c)) = sum_present.get(&cid) {
            raw_pres_lifts.insert(cid, (s - base_score * c as f64) / (c as f64 + m));
        }
    }
    let mean_pres_lift = if raw_pres_lifts.is_empty() {
        0.0
    } else {
        raw_pres_lifts.values().sum::<f64>() / raw_pres_lifts.len() as f64
    };
    let mut single_lift: HashMap<CardId, f64> = HashMap::new();
    for &cid in BROKER_POOL_IDS {
        if let Some(&raw_l) = raw_pres_lifts.get(&cid) {
            let centered_pres = raw_l - mean_pres_lift;
            let mut lift = centered_pres;
            if let (Some(&(sp, cp)), Some(&(ss, cs))) =
                (offer_picked.get(&cid), offer_skipped.get(&cid))
            {
                if cp >= 6 && cs >= 8 {
                    let cf_raw = (sp / cp as f64) - (ss / cs as f64);
                    let cf_shrink = (cp.min(cs) as f64) / (cp.min(cs) as f64 + 12.0);
                    lift = 0.45 * centered_pres + 0.55 * (cf_raw * cf_shrink);
                }
            }
            single_lift.insert(cid, raw_l);
            let cur = weights.card_bonus.entry(cid).or_insert(0.0);
            *cur = (*cur + lr * (lift / 12.0)).clamp(-1.4, 1.4);
        }
        // Act-stratified survivorship-controlled lift adjustment (stronger shrinkage in Act 2/3 to prevent small-n noise)
        for a in 0..3 {
            let (min_cnt, m_act, act_lr, clamp_lim) = if a == 0 {
                (4usize, 10.0, 0.45, 0.65)
            } else {
                (6usize, 16.0, 0.38, 0.55)
            };
            if act_reach_cnt[a] >= 10 {
                let act_base = act_reach_sum[a] / act_reach_cnt[a] as f64;
                if let Some(&(sa, ca)) = sum_present_act[a].get(&cid) {
                    if ca >= min_cnt {
                        let act_lift = (sa - act_base * ca as f64) / (ca as f64 + m_act);
                        let cur = weights.act_card_bonus[a].entry(cid).or_insert(0.0);
                        *cur =
                            (*cur + lr * act_lr * (act_lift / 14.0)).clamp(-clamp_lim, clamp_lim);
                    }
                }
            }
        }
        if let (Some(&(su, cu)), Some(&(sb, cb))) = (sum_upg.get(&cid), sum_base.get(&cid)) {
            if cu >= 3 && cb >= 3 {
                let u_delta = (su / cu as f64) - (sb / cb as f64);
                let shrink = (cu.min(cb) as f64) / (cu.min(cb) as f64 + 6.0);
                let cur = weights.upg_bonus.entry(cid).or_insert(0.0);
                *cur = (*cur + lr * shrink * (u_delta / 15.0)).clamp(-1.2, 1.2);
            }
        }
    }
    // Zero-center card_bonus across the 80-card pool so skip_bias & deck_size_penalty stay calibrated
    // rather than fighting a +1.0 survivorship offset.
    if !weights.card_bonus.is_empty() {
        let pool_vals: Vec<f64> = BROKER_POOL_IDS
            .iter()
            .filter_map(|cid| weights.card_bonus.get(cid).copied())
            .collect();
        if !pool_vals.is_empty() {
            let mean_cb = pool_vals.iter().sum::<f64>() / pool_vals.len() as f64;
            for &cid in BROKER_POOL_IDS {
                if let Some(v) = weights.card_bonus.get_mut(&cid) {
                    *v = (*v - mean_cb).clamp(-1.4, 1.4);
                }
            }
        }
    }
    for act_map in &mut weights.act_card_bonus {
        if act_map.len() >= 10 {
            let mean_ab = act_map.values().sum::<f64>() / act_map.len() as f64;
            for v in act_map.values_mut() {
                *v = (*v - mean_ab).clamp(-0.65, 0.65);
            }
        }
    }

    // Empirical-Bayes pair-synergy excess lift learning across Broker reward cards
    let mut pair_stats: HashMap<(CardId, CardId), (f64, usize)> = HashMap::new();
    for r in runs {
        let sc = train_reward(r.won, r.act_index, r.floor);
        let mut owned: Vec<CardId> = r
            .ever_owned
            .keys()
            .copied()
            .filter(|cid| BROKER_POOL_IDS.contains(cid))
            .collect();
        owned.sort();
        owned.dedup();
        for i in 0..owned.len() {
            for j in (i + 1)..owned.len() {
                let e = pair_stats.entry((owned[i], owned[j])).or_default();
                e.0 += sc;
                e.1 += 1;
            }
        }
    }
    let m_pair = 12.0;
    for ((a, b), (sum_sc, cnt)) in pair_stats {
        if cnt < 6 {
            continue;
        }
        let expected = base_score
            + single_lift.get(&a).copied().unwrap_or(0.0)
            + single_lift.get(&b).copied().unwrap_or(0.0);
        let excess = (sum_sc - expected * cnt as f64) / (cnt as f64 + m_pair);
        let step = (excess / 14.0).clamp(-0.9, 0.9);
        let cur = weights.pair_bonus.entry((a, b)).or_insert(0.0);
        *cur = (*cur + lr * 0.42 * step).clamp(-0.6, 0.6);
    }

    // Empirical-Bayes relic lift learning (Boss Relics & Shop Relics)
    let mut relic_stats: HashMap<RelicId, (f64, usize)> = HashMap::new();
    for r in runs {
        let sc = train_reward(r.won, r.act_index, r.floor);
        let mut seen: Vec<RelicId> = r.final_relic_ids.clone();
        seen.sort();
        seen.dedup();
        for rid in seen {
            let e = relic_stats.entry(rid).or_default();
            e.0 += sc;
            e.1 += 1;
        }
    }
    let m_relic = 7.0;
    for (rid, (sum_sc, cnt)) in relic_stats {
        if cnt < 4 {
            continue;
        }
        let lift = (sum_sc - base_score * cnt as f64) / (cnt as f64 + m_relic);
        let step = (lift / 14.0).clamp(-0.9, 0.9);
        let cur = weights.relic_bonus.entry(rid).or_insert(0.0);
        *cur = (*cur + lr * 0.50 * step).clamp(-0.9, 1.1);
    }

    // Event-option bonus learning (Neow + all 74 events): event-conditioned Empirical Bayes lift
    // compares each (EventId, opt_idx) against the mean outcome of all runs that encountered the same EventId,
    // avoiding Act-survivorship bias between Act 1 and Act 3 events.
    let mut event_totals: HashMap<EventId, (f64, usize)> = HashMap::new();
    let mut event_opt_stats: HashMap<(EventId, usize), (f64, usize)> = HashMap::new();
    for r in runs {
        let sc = train_reward(r.won, r.act_index, r.floor);
        let mut seen_events: Vec<EventId> = Vec::new();
        let mut seen_opts: Vec<(EventId, usize)> = Vec::new();
        for &(eid, opt_idx) in &r.event_choices {
            if !seen_events.contains(&eid) {
                seen_events.push(eid);
            }
            if !seen_opts.contains(&(eid, opt_idx)) {
                seen_opts.push((eid, opt_idx));
            }
        }
        for eid in seen_events {
            let e = event_totals.entry(eid).or_default();
            e.0 += sc;
            e.1 += 1;
        }
        for key in seen_opts {
            let e = event_opt_stats.entry(key).or_default();
            e.0 += sc;
            e.1 += 1;
        }
    }
    let m_event = 6.0;
    for ((eid, opt_idx), (sum_sc, cnt)) in event_opt_stats {
        if cnt < 3 {
            continue;
        }
        let ev_base = event_totals
            .get(&eid)
            .filter(|(_, n)| *n > 0)
            .map(|(s, n)| s / (*n as f64))
            .unwrap_or(base_score);
        let lift = (sum_sc - ev_base * cnt as f64) / (cnt as f64 + m_event);
        let step = (lift / 14.0).clamp(-0.75, 0.75);
        let cur = weights.event_bonus.entry((eid, opt_idx)).or_insert(0.0);
        *cur = (*cur + lr * 0.45 * step).clamp(-0.85, 0.85);
    }

    // Dynamic skip_bias & deck_size_penalty learning (stage-controlled on Act 3 runs
    // to eliminate survivorship bias from early deaths having smaller decks).
    let mut lean_sum = 0.0;
    let mut lean_n = 0usize;
    let mut bloat_sum = 0.0;
    let mut bloat_n = 0usize;
    for r in runs {
        if r.act_index >= 3 {
            let sc = train_reward(r.won, r.act_index, r.floor);
            if r.final_deck.len() <= 24 {
                lean_sum += sc;
                lean_n += 1;
            } else if r.final_deck.len() >= 29 {
                bloat_sum += sc;
                bloat_n += 1;
            }
        }
    }
    if lean_n >= 3 && bloat_n >= 3 {
        let lean_avg = lean_sum / lean_n as f64;
        let bloat_avg = bloat_sum / bloat_n as f64;
        let delta = ((lean_avg - bloat_avg) / 18.0).clamp(-0.08, 0.12);
        weights.deck_size_penalty =
            (weights.deck_size_penalty + lr * 0.25 * delta).clamp(0.020, 0.085);
        weights.skip_bias = (weights.skip_bias + lr * 0.25 * delta).clamp(-0.05, 0.45);
    }

    // Data-driven archetype synergy learning (enabler + payoff co-occurrence lift)
    let mut arch_sum = [0.0f64; 4];
    let mut arch_cnt = [0usize; 4];
    for r in runs {
        let sc = train_reward(r.won, r.act_index, r.floor);
        let has_sg = r.ever_owned.keys().any(|&c| is_shady_gen(c));
        let has_sp = r.ever_owned.keys().any(|&c| is_shady_payoff(c));
        if has_sg && has_sp {
            arch_sum[0] += sc;
            arch_cnt[0] += 1;
        }
        let has_dg = r.ever_owned.keys().any(|&c| is_debt_gen(c));
        let has_dp = r.ever_owned.keys().any(|&c| is_debt_payoff(c));
        if has_dg && has_dp {
            arch_sum[1] += sc;
            arch_cnt[1] += 1;
        }
        let has_cp = r.ever_owned.keys().any(|&c| is_curse_or_exhaust_payoff(c));
        let has_c_src = r.ever_owned.contains_key(&CardId::BrokerCurse)
            || r.ever_owned
                .keys()
                .filter(|&&c| sts2_core::broker::max_durability(c) > 0)
                .count()
                >= 3;
        if has_cp && has_c_src {
            arch_sum[2] += sc;
            arch_cnt[2] += 1;
        }
        let has_durp = r.ever_owned.keys().any(|&c| is_durability_payoff(c));
        let dur_n = r
            .ever_owned
            .keys()
            .filter(|&&c| sts2_core::broker::max_durability(c) > 0)
            .count();
        if has_durp && dur_n >= 2 {
            arch_sum[3] += sc;
            arch_cnt[3] += 1;
        }
    }
    let update_arch = |cur: f64, sum: f64, cnt: usize, cap: f64| -> f64 {
        if cnt < 4 {
            return cur;
        }
        let lift = (sum - base_score * cnt as f64) / (cnt as f64 + 10.0);
        (cur + lr * 0.20 * (lift / 15.0)).clamp(0.0, cap)
    };
    weights.shady_synergy = update_arch(weights.shady_synergy, arch_sum[0], arch_cnt[0], 0.22);
    weights.debt_synergy = update_arch(weights.debt_synergy, arch_sum[1], arch_cnt[1], 0.18);
    weights.curse_synergy = update_arch(weights.curse_synergy, arch_sum[2], arch_cnt[2], 0.18);
    weights.durability_synergy =
        update_arch(weights.durability_synergy, arch_sum[3], arch_cnt[3], 0.18);
}

fn parse_eval_seed_range() -> Vec<i32> {
    std::env::var("BROKER_EVAL_SEED_RANGE")
        .ok()
        .and_then(|s| {
            let (a, b) = s.split_once("..=")?;
            let start: i32 = a.trim().parse().ok()?;
            let end: i32 = b.trim().parse().ok()?;
            (start <= end).then(|| (start..=end).collect())
        })
        .unwrap_or_else(|| (1001..=1064).collect())
}

fn mode_vanilla_heldout(char_name: &str, sims: u32, boss_sims: u32) {
    let ch = match char_name.to_ascii_lowercase().as_str() {
        "ironclad" => CharacterId::Ironclad,
        "silent" => CharacterId::Silent,
        "defect" => CharacterId::Defect,
        "regent" => CharacterId::Regent,
        "necrobinder" => CharacterId::Necrobinder,
        other => panic!("unknown vanilla character: {other}"),
    };
    let seeds = parse_eval_seed_range();
    let t0 = Instant::now();
    let rows: Vec<(bool, u8, u32, usize, usize, bool)> = seeds
        .par_iter()
        .map(|&seed| {
            sts2_runai::rollout::ensure_content_installed();
            let mut rm = new_arena_run_manager_in_mode(
                seed,
                ch,
                0,
                Act1Choice::Roll,
                GameVersion::default(),
                GameMode::Standard,
            );
            let budget = CombatBudgetKind::EvalStrong
                .budget(Some(sims), Some(boss_sims))
                .unwrap();
            let mut pol = MctsCombatPolicy::new(HeuristicPolicy::new(), budget, seed);
            let cfg = FullRunConfig {
                max_steps: 12000,
                livelock_stall_limit: 350,
                invincible: false,
                record_trace: false,
            };
            let report = drive_full_run(&mut rm, &mut pol, &cfg);
            let view = VisibleRunView::from_run_manager(&rm);
            let won = matches!(report.outcome, sts2_core::full_run::RunOutcome::Won);
            let ok = matches!(
                report.outcome,
                sts2_core::full_run::RunOutcome::Won | sts2_core::full_run::RunOutcome::Lost
            );
            (
                won,
                view.act_index + 1,
                view.act_floor.max(0) as u32,
                view.relics.len(),
                view.deck.len(),
                ok,
            )
        })
        .collect();
    let elapsed = t0.elapsed().as_secs_f64();
    let n = rows.len().max(1) as f64;
    let ok = rows.iter().filter(|r| r.5).count();
    let act1 = rows.iter().filter(|r| r.0 || r.1 >= 2).count();
    let act2 = rows.iter().filter(|r| r.0 || r.1 >= 3).count();
    let wins = rows.iter().filter(|r| r.0).count();
    let avg_score = rows
        .iter()
        .map(|r| progress_score(r.0, r.1, r.2))
        .sum::<f64>()
        / n;
    let avg_relics = rows.iter().map(|r| r.3 as f64).sum::<f64>() / n;
    let avg_deck = rows.iter().map(|r| r.4 as f64).sum::<f64>() / n;
    let label = format!("{char_name} (Vanilla {sims}/{boss_sims})");
    println!(
        "[{label:<26}] n={} ({elapsed:5.1}s) | ok={ok} | Act1={:5.1}% | Act2={:5.1}% | Win={:5.1}% | score={avg_score:5.2} | relics={avg_relics:.1} | deck={avg_deck:.1}",
        rows.len(),
        100.0 * act1 as f64 / n,
        100.0 * act2 as f64 / n,
        100.0 * wins as f64 / n,
    );
}

fn mode_ml(n_train: i32, n_eval: i32, sims: u32, eval_eps: f64, skip_vanilla: bool) {
    let boss_sims = sims * 2;
    let test_seeds: Vec<i32> = parse_eval_seed_range();
    let skip_heldout = std::env::var("BROKER_SKIP_HELDOUT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let skip_pre_ml = std::env::var("BROKER_SKIP_PRE_ML")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let skip_30_eval = std::env::var("BROKER_SKIP_30_EVAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let skip_100_eval = std::env::var("BROKER_SKIP_100_EVAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);
    let skip_500_eval = std::env::var("BROKER_SKIP_500_EVAL")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false);

    println!("=== PHASE 3: BROKER FULL-GAME ML OPTIMIZATION & CARD BALANCE (sims={sims}/{boss_sims}) ===");
    let mut weights = BrokerWeights::default();

    // 1. Pre-training baseline on held-out test seeds
    let pre_score = if skip_heldout || skip_pre_ml {
        0.0
    } else {
        let t0 = Instant::now();
        let pre_runs = eval_batch(&test_seeds, &weights, 0.0, sims, boss_sims);
        summarize_runs(
            "Held-out Test (Pre-ML)",
            &pre_runs,
            t0.elapsed().as_secs_f64(),
        )
    };

    // 2. 5-epoch iterative policy learning + Stage-2 high-sim refinement epoch
    weights.skip_bias = 0.04;
    weights.deck_size_penalty = 0.045;
    let weights_path_buf =
        std::env::var("BROKER_WEIGHTS_PATH").unwrap_or_else(|_| "broker_weights.tsv".to_string());
    let weights_path = Path::new(&weights_path_buf);
    if n_train == 0 {
        if let Some(loaded) = BrokerWeights::load_from_file(weights_path) {
            weights = loaded;
            println!(
                "  [Loaded saved weights from {} (cards={}, pairs={}, relics={}, skip={:.3}, deck_pen={:.3})]",
                weights_path.display(),
                weights.card_bonus.len(),
                weights.pair_bonus.len(),
                weights.relic_bonus.len(),
                weights.skip_bias,
                weights.deck_size_penalty,
            );
        }
    } else {
        // Internal validation split (64 seeds, strictly disjoint from training/refine 1..=1024 and held-out test 1001..=1064)
        let val_seeds: Vec<i32> = (1501..=1564).collect();
        let mut best_weights = weights.clone();
        let mut best_val_score = f64::NEG_INFINITY;
        let mut val_pool: Vec<(f64, BrokerWeights)> = Vec::new();
        let num_epochs = 7;
        let mut prev2_tr: Vec<RunTelemetry> = Vec::new();
        let mut prev_tr: Vec<RunTelemetry> = Vec::new();
        for epoch in 1..=num_epochs {
            let t = (epoch - 1) as f64 / (num_epochs - 1) as f64;
            let eps = 0.02 + 0.5 * (0.42 - 0.02) * (1.0 + (std::f64::consts::PI * t).cos());
            let epoch_lr = 0.62 - 0.24 * t;
            let train_seeds: Vec<i32> = ((epoch - 1) * n_train + 1..=epoch * n_train).collect();
            let te = Instant::now();
            let tr = eval_batch(&train_seeds, &weights, eps, sims, boss_sims);
            summarize_runs(
                &format!("Train Epoch {epoch} (eps={eps:.2})"),
                &tr,
                te.elapsed().as_secs_f64(),
            );
            // Recency-weighted 3-epoch replay buffer (1:1:2): keeps 3-epoch stability while doubling freshest on-policy weight
            if prev_tr.is_empty() {
                update_weights_from_runs(&mut weights, &tr, epoch_lr);
            } else {
                let mut combined =
                    Vec::with_capacity(prev2_tr.len() + prev_tr.len() + tr.len() * 2);
                combined.extend_from_slice(&prev2_tr);
                combined.extend_from_slice(&prev_tr);
                combined.extend_from_slice(&tr);
                combined.extend_from_slice(&tr);
                let buf_lr = if prev2_tr.is_empty() {
                    epoch_lr * 0.85
                } else {
                    epoch_lr * 0.78
                };
                update_weights_from_runs(&mut weights, &combined, buf_lr);
            }
            prev2_tr = prev_tr;
            prev_tr = tr;
            if epoch >= 3 {
                let tv = Instant::now();
                let vr = eval_batch(&val_seeds, &weights, 0.0, sims, boss_sims);
                let vs = summarize_runs(
                    &format!("Val Epoch {epoch}"),
                    &vr,
                    tv.elapsed().as_secs_f64(),
                );
                val_pool.push((vs, weights.clone()));
                if vs > best_val_score {
                    best_val_score = vs;
                    best_weights = weights.clone();
                }
            }
        }
        // Helper: linear weight-space blend (1-alpha)*a + alpha*b
        let blend_weights = |a: &BrokerWeights, b: &BrokerWeights, alpha: f64| -> BrokerWeights {
            let keep = 1.0 - alpha;
            let mut blended = a.clone();
            let blend_map = |dst: &mut HashMap<CardId, f64>, src: &HashMap<CardId, f64>| {
                for (&k, &v) in src {
                    let e = dst.entry(k).or_insert(0.0);
                    *e = keep * (*e) + alpha * v;
                }
            };
            blend_map(&mut blended.card_bonus, &b.card_bonus);
            blend_map(&mut blended.upg_bonus, &b.upg_bonus);
            for act in 0..3 {
                blend_map(&mut blended.act_card_bonus[act], &b.act_card_bonus[act]);
            }
            for (&k, &v) in &b.pair_bonus {
                let e = blended.pair_bonus.entry(k).or_insert(0.0);
                *e = keep * (*e) + alpha * v;
            }
            for (&k, &v) in &b.relic_bonus {
                let e = blended.relic_bonus.entry(k).or_insert(0.0);
                *e = keep * (*e) + alpha * v;
            }
            for (&k, &v) in &b.event_bonus {
                let e = blended.event_bonus.entry(k).or_insert(0.0);
                *e = keep * (*e) + alpha * v;
            }
            blended.skip_bias = keep * blended.skip_bias + alpha * b.skip_bias;
            blended.deck_size_penalty =
                keep * blended.deck_size_penalty + alpha * b.deck_size_penalty;
            blended.shady_synergy = keep * blended.shady_synergy + alpha * b.shady_synergy;
            blended.debt_synergy = keep * blended.debt_synergy + alpha * b.debt_synergy;
            blended.curse_synergy = keep * blended.curse_synergy + alpha * b.curse_synergy;
            blended.durability_synergy =
                keep * blended.durability_synergy + alpha * b.durability_synergy;
            blended
        };
        // SWA candidates: Top-2 (50/50) and Top-3 (33/33/33) averages of best validation checkpoints
        val_pool.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        if val_pool.len() >= 2 {
            let swa2 = blend_weights(&val_pool[0].1, &val_pool[1].1, 0.50);
            let tv_swa2 = Instant::now();
            let vr_swa2 = eval_batch(&val_seeds, &swa2, 0.0, sims, boss_sims);
            let vs_swa2 =
                summarize_runs("Val SWA(top2)", &vr_swa2, tv_swa2.elapsed().as_secs_f64());
            if vs_swa2 > best_val_score {
                best_val_score = vs_swa2;
                best_weights = swa2.clone();
            }
            if val_pool.len() >= 3 {
                let swa3 = blend_weights(&swa2, &val_pool[2].1, 1.0 / 3.0);
                let tv_swa3 = Instant::now();
                let vr_swa3 = eval_batch(&val_seeds, &swa3, 0.0, sims, boss_sims);
                let vs_swa3 =
                    summarize_runs("Val SWA(top3)", &vr_swa3, tv_swa3.elapsed().as_secs_f64());
                if vs_swa3 > best_val_score {
                    best_val_score = vs_swa3;
                    best_weights = swa3;
                }
            }
        }
        // Stage-2 high-sim refinement epoch starting from best validation checkpoint
        let anchor_weights = best_weights.clone();
        weights = anchor_weights.clone();
        let ref_n = (n_train / 2).clamp(32, 128);
        let ref_sims = sims.max(80);
        let ref_boss_sims = boss_sims.max(160);
        let ref_seeds: Vec<i32> =
            (num_epochs * n_train + 1..=num_epochs * n_train + ref_n).collect();
        let tr_ref_t = Instant::now();
        let tr_ref = eval_batch(&ref_seeds, &weights, 0.03, ref_sims, ref_boss_sims);
        summarize_runs(
            &format!("Refine Epoch 7 ({ref_sims}/{ref_boss_sims})"),
            &tr_ref,
            tr_ref_t.elapsed().as_secs_f64(),
        );
        update_weights_from_runs(&mut weights, &tr_ref, 0.36);
        let tv_ref = Instant::now();
        let vr_ref = eval_batch(&val_seeds, &weights, 0.0, sims, boss_sims);
        let vs_ref = summarize_runs(
            "Val Refine Epoch 7",
            &vr_ref,
            tv_ref.elapsed().as_secs_f64(),
        );
        if vs_ref >= best_val_score {
            best_val_score = vs_ref;
            best_weights = weights.clone();
            if let Some(top_ep) = val_pool.first() {
                let post_swa = blend_weights(&best_weights, &top_ep.1, 0.35);
                let tv_pswa = Instant::now();
                let vr_pswa = eval_batch(&val_seeds, &post_swa, 0.0, sims, boss_sims);
                let vs_pswa =
                    summarize_runs("Val PostRef SWA", &vr_pswa, tv_pswa.elapsed().as_secs_f64());
                if vs_pswa > best_val_score {
                    best_val_score = vs_pswa;
                    best_weights = post_swa;
                }
            }
        } else {
            // Multi-alpha weight-space EMA blend grid (0.25, 0.40, 0.55, 0.70) against fixed anchor_weights
            for &alpha in &[0.25f64, 0.40, 0.55, 0.70] {
                let blended = blend_weights(&anchor_weights, &weights, alpha);
                let tv_ema = Instant::now();
                let vr_ema = eval_batch(&val_seeds, &blended, 0.0, sims, boss_sims);
                let vs_ema = summarize_runs(
                    &format!("Val Refine EMA({alpha:.2})"),
                    &vr_ema,
                    tv_ema.elapsed().as_secs_f64(),
                );
                if vs_ema > best_val_score {
                    best_val_score = vs_ema;
                    best_weights = blended;
                }
            }
        }
        weights = best_weights;
        println!("  [Selected best validation checkpoint: val_score={best_val_score:.2}]");
        if let Err(e) = weights.save_to_file(weights_path) {
            eprintln!("  [WARN] failed to save {}: {e}", weights_path.display());
        } else {
            println!(
                "  [Saved weights to {} (cards={}, pairs={}, relics={}, skip={:.3}, deck_pen={:.3})]",
                weights_path.display(),
                weights.card_bonus.len(),
                weights.pair_bonus.len(),
                weights.relic_bonus.len(),
                weights.skip_bias,
                weights.deck_size_penalty,
            );
        }
    }

    // 3. Post-training evaluation on same held-out test seeds (1001..=1064 or BROKER_EVAL_SEED_RANGE)
    if !skip_heldout {
        if !skip_30_eval {
            let t1 = Instant::now();
            let post_runs = eval_batch(&test_seeds, &weights, 0.0, sims, boss_sims);
            let post_score = summarize_runs(
                "Held-out Test (Post-ML)",
                &post_runs,
                t1.elapsed().as_secs_f64(),
            );
            println!(
                "  => Held-out ML lift: {:+.2} progress score",
                post_score - pre_score
            );
        }

        // 3b. Higher-budget MCTS (100/200) comparison on same held-out seeds (1001..=1064):
        //     Post-ML Broker vs Vanilla Ironclad / Silent / Defect
        println!("\n=== HELD-OUT HEAD-TO-HEAD (seeds 1001..=1064, n=64, A0, MCTS 100/200) ===");
        if !skip_100_eval {
            let t_b = Instant::now();
            let post_runs_100 = eval_batch(&test_seeds, &weights, 0.0, 100, 200);
            summarize_runs(
                "Broker (Post-ML 100/200)",
                &post_runs_100,
                t_b.elapsed().as_secs_f64(),
            );
        }
        let t_b250 = Instant::now();
        let post_runs_250 = eval_batch(&test_seeds, &weights, 0.0, 250, 600);
        summarize_runs(
            "Broker (Post-ML 250/600)",
            &post_runs_250,
            t_b250.elapsed().as_secs_f64(),
        );
        if global_valuenet().is_some() && !skip_500_eval {
            let t_b500 = Instant::now();
            let post_runs_500 = eval_batch(&test_seeds, &weights, 0.0, 500, 1200);
            summarize_runs(
                "Broker (Post-ML 500/1200)",
                &post_runs_500,
                t_b500.elapsed().as_secs_f64(),
            );
        }
        if !skip_vanilla {
            for (vname, vch) in [
                ("Ironclad", CharacterId::Ironclad),
                ("Silent", CharacterId::Silent),
                ("Defect", CharacterId::Defect),
                ("Regent", CharacterId::Regent),
                ("Necrobinder", CharacterId::Necrobinder),
            ] {
                let tv = Instant::now();
                let cells: Vec<CellSpec> = test_seeds
                    .iter()
                    .map(|&seed| CellSpec {
                        seed,
                        character: vch,
                        ascension: 0,
                        policy: PolicyKind::Heuristic,
                        combat: CombatBudgetKind::EvalStrong,
                        sims_override: Some(100),
                        boss_sims_override: Some(200),
                        max_steps: 12000,
                        livelock_stall_limit: 350,
                        act1: Act1Choice::Roll,
                        game_version: GameVersion::default(),
                        game_mode: GameMode::Standard,
                        audit: false,
                        ablate: None,
                    })
                    .collect();
                let res = run_panel(&cells, 0);
                let rows: Vec<_> = res.into_iter().map(|(r, _)| r).collect();
                let ok = rows
                    .iter()
                    .filter(|r| r.outcome == "won" || r.outcome == "lost")
                    .count();
                let a1 = rows.iter().filter(|r| r.won || r.act_index >= 2).count();
                let a2 = rows.iter().filter(|r| r.won || r.act_index >= 3).count();
                let wn = rows.iter().filter(|r| r.won).count();
                let avg_r = rows.iter().map(|r| r.final_relics as f64).sum::<f64>()
                    / rows.len().max(1) as f64;
                println!(
                "[{:<26}] n={} ({:5.1}s) | ok={ok} | Act1={:5.1}% | Act2={:5.1}% | Win={:5.1}% | relics={avg_r:.1}",
                format!("{vname} (Vanilla 100/200)"),
                rows.len(),
                tv.elapsed().as_secs_f64(),
                100.0 * a1 as f64 / rows.len().max(1) as f64,
                100.0 * a2 as f64 / rows.len().max(1) as f64,
                100.0 * wn as f64 / rows.len().max(1) as f64,
            );
            }
        }
    }

    // 4. Large card-balance dataset with learned policy + exploration for full 80-card coverage.
    //    If `n_eval < 0`, treat `-n_eval` as `target_min_n` and run 4096-run chunks until EVERY
    //    one of the 80 reward cards has been acquired at least `target_min_n` times.
    let t2 = Instant::now();
    let eval_runs: Vec<RunTelemetry> = if n_eval < 0 {
        let target_min_n = (-n_eval) as usize;
        let eval_sims = sims.min(8).max(1);
        let eval_boss_sims = eval_sims * 2;
        let chunk_size: i32 = 4096;
        let mut all_runs: Vec<RunTelemetry> = Vec::new();
        let mut counts: HashMap<CardId, usize> =
            BROKER_POOL_IDS.iter().map(|&c| (c, 0usize)).collect();
        let mut next_seed: i32 = 2001;
        let mut chunk_idx = 0usize;
        loop {
            chunk_idx += 1;
            let tc = Instant::now();
            let seeds: Vec<i32> = (next_seed..next_seed + chunk_size).collect();
            next_seed += chunk_size;
            let batch = eval_batch(&seeds, &weights, eval_eps, eval_sims, eval_boss_sims);
            for r in &batch {
                for &cid in r.ever_owned.keys() {
                    if let Some(c) = counts.get_mut(&cid) {
                        *c += 1;
                    }
                }
            }
            all_runs.extend(batch);
            let (&worst_cid, &min_n) = counts.iter().min_by_key(|&(_, v)| *v).unwrap();
            let max_n = *counts.values().max().unwrap_or(&0);
            println!(
                "[Cover Chunk #{chunk_idx:2}] total_runs={} ({:5.1}s, cum {:5.1}s) | min_n={min_n:4}/{target_min_n} ({worst_cid:?}) max_n={max_n}",
                all_runs.len(),
                tc.elapsed().as_secs_f64(),
                t2.elapsed().as_secs_f64(),
            );
            let _ = std::io::stdout().flush();
            if min_n >= target_min_n || all_runs.len() >= 120_000 {
                break;
            }
        }
        all_runs
    } else {
        let seed_offset: i32 = std::env::var("BROKER_SEED_OFFSET")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let seed_stride: i32 = std::env::var("BROKER_SEED_STRIDE")
            .ok()
            .and_then(|s| s.parse().ok())
            .filter(|&v| v > 0)
            .unwrap_or(1);
        let eval_seeds: Vec<i32> = (0..n_eval)
            .map(|i| 2001 + seed_offset + i * seed_stride)
            .collect();
        eval_batch(&eval_seeds, &weights, eval_eps, sims, boss_sims)
    };
    summarize_runs(
        &format!("Balance Dataset (eps={eval_eps:.2})"),
        &eval_runs,
        t2.elapsed().as_secs_f64(),
    );

    // Compute card stats, synergy pairs, and pre-UG vs post-UG stats
    let n_all = eval_runs.len().max(1) as f64;
    let base_score = eval_runs
        .iter()
        .map(|r| progress_score(r.won, r.act_index, r.floor))
        .sum::<f64>()
        / n_all;
    let base_act1 = eval_runs
        .iter()
        .filter(|r| r.won || r.act_index >= 2)
        .count() as f64
        / n_all;
    let base_act2 = eval_runs
        .iter()
        .filter(|r| r.won || r.act_index >= 3)
        .count() as f64
        / n_all;
    let base_win = eval_runs.iter().filter(|r| r.won).count() as f64 / n_all;

    #[derive(Default)]
    struct CardAgg {
        n: usize,
        act1: usize,
        act2: usize,
        win: usize,
        score_sum: f64,
        score_sq_sum: f64,
        a1_win: usize,
        a1_score_sum: f64,
        a1_score_sq_sum: f64,
        base_n: usize,
        base_score_sum: f64,
        upg_n: usize,
        upg_score_sum: f64,
        single_n: usize,
        single_win: usize,
        single_score_sum: f64,
        multi_n: usize,
        multi_win: usize,
        multi_score_sum: f64,
        offered_n: usize,
        picked_n: usize,
    }
    #[derive(Default)]
    struct PairAgg {
        n: usize,
        win: usize,
        score_sum: f64,
        score_sq_sum: f64,
        a1_n: usize,
        a1_win: usize,
        a1_score_sum: f64,
        a1_score_sq_sum: f64,
    }
    let mut agg: BTreeMap<CardId, CardAgg> = BTreeMap::new();
    let mut pair_agg: HashMap<(CardId, CardId), PairAgg> = HashMap::new();
    let reward_set: HashSet<CardId> = BROKER_POOL_IDS.iter().copied().collect();

    for r in &eval_runs {
        let sc = progress_score(r.won, r.act_index, r.floor);
        let sc_sq = sc * sc;
        let a1 = usize::from(r.won || r.act_index >= 2);
        let a2 = usize::from(r.won || r.act_index >= 3);
        let wn = usize::from(r.won);

        for &(cid, picked) in &r.offered_cards {
            if reward_set.contains(&cid) {
                let a = agg.entry(cid).or_default();
                a.offered_n += 1;
                if picked {
                    a.picked_n += 1;
                }
            }
        }

        let mut final_copies: HashMap<CardId, usize> = HashMap::new();
        for &(cid, _) in &r.final_deck {
            if reward_set.contains(&cid) {
                *final_copies.entry(cid).or_insert(0) += 1;
            }
        }
        for (&cid, &copies) in &final_copies {
            let a = agg.entry(cid).or_default();
            if copies >= 2 {
                a.multi_n += 1;
                a.multi_win += wn;
                a.multi_score_sum += sc;
            } else if copies == 1 {
                a.single_n += 1;
                a.single_win += wn;
                a.single_score_sum += sc;
            }
        }

        let mut present: HashMap<CardId, (bool, bool)> = HashMap::new(); // (has_base, has_upg)
        for (&cid, &(hb, hu, _)) in &r.ever_owned {
            if !reward_set.contains(&cid) {
                continue;
            }
            let e = present.entry(cid).or_default();
            e.0 |= hb;
            e.1 |= hu;
        }
        let mut keys: Vec<CardId> = present.keys().copied().collect();
        keys.sort();
        for &cid in &keys {
            let (hb, hu) = present[&cid];
            let a = agg.entry(cid).or_default();
            a.n += 1;
            a.act1 += a1;
            a.act2 += a2;
            a.win += wn;
            a.score_sum += sc;
            a.score_sq_sum += sc_sq;
            if a1 > 0 {
                a.a1_win += wn;
                a.a1_score_sum += sc;
                a.a1_score_sq_sum += sc_sq;
            }
            if hu {
                a.upg_n += 1;
                a.upg_score_sum += sc;
            } else if hb {
                a.base_n += 1;
                a.base_score_sum += sc;
            }
        }
        for i in 0..keys.len() {
            for j in (i + 1)..keys.len() {
                let p = pair_agg.entry((keys[i], keys[j])).or_default();
                p.n += 1;
                p.win += wn;
                p.score_sum += sc;
                p.score_sq_sum += sc_sq;
                if a1 > 0 {
                    p.a1_n += 1;
                    p.a1_win += wn;
                    p.a1_score_sum += sc;
                    p.a1_score_sq_sum += sc_sq;
                }
            }
        }
    }

    // Rank cards by Empirical-Bayes shrunk score lift
    let mut card_rows: Vec<(CardId, usize, f64, f64, f64, f64, f64)> = Vec::new();
    let mut single_lift: HashMap<CardId, f64> = HashMap::new();
    for &cid in BROKER_POOL_IDS {
        let a = agg.get(&cid);
        let n = a.map(|x| x.n).unwrap_or(0);
        let mean_sc = a
            .filter(|x| x.n > 0)
            .map(|x| x.score_sum / x.n as f64)
            .unwrap_or(base_score);
        let lift = (mean_sc - base_score) * (n as f64 / (n as f64 + 8.0));
        let act1_r = a
            .filter(|x| x.n > 0)
            .map(|x| x.act1 as f64 / x.n as f64)
            .unwrap_or(base_act1);
        let act2_r = a
            .filter(|x| x.n > 0)
            .map(|x| x.act2 as f64 / x.n as f64)
            .unwrap_or(base_act2);
        let win_r = a
            .filter(|x| x.n > 0)
            .map(|x| x.win as f64 / x.n as f64)
            .unwrap_or(base_win);
        single_lift.insert(cid, lift);
        card_rows.push((cid, n, lift, mean_sc - base_score, act1_r, act2_r, win_r));
    }
    card_rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());

    println!("\n--- TOP 10 STRONGEST CARDS (shrunk progress lift) ---");
    for (cid, n, lift, raw, a1, a2, wn) in card_rows.iter().take(10) {
        println!(
            "  {:<22} n={:3} shrunk_lift={:+6.2} raw={:+6.2} Act1={:5.1}% Act2={:5.1}% Win={:5.1}%",
            format!("{cid:?}"),
            n,
            lift,
            raw,
            a1 * 100.0,
            a2 * 100.0,
            wn * 100.0
        );
    }
    println!("\n--- BOTTOM 10 WEAKEST CARDS (shrunk progress lift) ---");
    for (cid, n, lift, raw, a1, a2, wn) in card_rows.iter().rev().take(10) {
        println!(
            "  {:<22} n={:3} shrunk_lift={:+6.2} raw={:+6.2} Act1={:5.1}% Act2={:5.1}% Win={:5.1}%",
            format!("{cid:?}"),
            n,
            lift,
            raw,
            a1 * 100.0,
            a2 * 100.0,
            wn * 100.0
        );
    }

    // Synergy pairs (compute local preview; write ALL pairs with additive stats for exact shard merging)
    let mut syn_rows: Vec<(CardId, CardId, usize, f64)> = Vec::new();
    for ((a, b), p) in &pair_agg {
        if p.n >= 8 {
            let pair_lift = (p.score_sum / p.n as f64) - base_score;
            let expected = single_lift.get(a).copied().unwrap_or(0.0)
                + single_lift.get(b).copied().unwrap_or(0.0);
            let excess = (pair_lift - expected) * (p.n as f64 / (p.n as f64 + 8.0));
            syn_rows.push((*a, *b, p.n, excess));
        }
    }
    syn_rows.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    println!("\n--- TOP 8 SYNERGY PAIRS (excess lift above sum of singles) ---");
    for (a, b, cnt, ex) in syn_rows.iter().take(8) {
        println!(
            "  {:<20} x {:<20} n={:3} excess={:+6.2}",
            format!("{a:?}"),
            format!("{b:?}"),
            cnt,
            ex
        );
    }

    // Pre-UG vs Post-UG value
    let mut upg_rows: Vec<(CardId, usize, usize, f64, f64)> = Vec::new();
    for &cid in BROKER_POOL_IDS {
        if let Some(a) = agg.get(&cid) {
            if a.upg_n >= 4 && a.base_n >= 4 {
                let u_mean = a.upg_score_sum / a.upg_n as f64;
                let b_mean = a.base_score_sum / a.base_n as f64;
                let raw = u_mean - b_mean;
                let shrunk =
                    raw * (a.upg_n.min(a.base_n) as f64 / (a.upg_n.min(a.base_n) as f64 + 6.0));
                upg_rows.push((cid, a.base_n, a.upg_n, shrunk, raw));
            }
        }
    }
    upg_rows.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    println!("\n--- TOP 8 UPGRADE VALUE (Post-UG vs Pre-UG progress delta) ---");
    for (cid, bn, un, shrunk, raw) in upg_rows.iter().take(8) {
        println!(
            "  {:<22} base_n={:3} upg_n={:3} shrunk_ug_delta={:+6.2} raw={:+6.2}",
            format!("{cid:?}"),
            bn,
            un,
            shrunk,
            raw
        );
    }

    // Write CSV outputs (override via BROKER_OUT_DIR on Linux / GitHub Actions runners)
    let out_dir_str = std::env::var("BROKER_OUT_DIR").unwrap_or_else(|_| {
        r"C:\Users\cue\codex_private_project\StS2-miko-mod\broker-sim\out\spire_mentor_balance"
            .to_string()
    });
    let out_dir = Path::new(&out_dir_str);
    let _ = fs::create_dir_all(out_dir);
    if let Ok(mut f) = fs::File::create(out_dir.join("card_balance.csv")) {
        let _ = writeln!(
            f,
            "card_id,n,shrunk_lift,raw_lift,act1_pct,act2_pct,win_pct,base_n,upg_n,upg_delta,act1,act2,wins,score_sum,score_sq_sum,a1_wins,a1_score_sum,a1_score_sq_sum,base_score_sum,upg_score_sum,single_n,single_wins,single_score_sum,multi_n,multi_wins,multi_score_sum,offered_n,picked_n"
        );
        for (cid, n, lift, raw, a1, a2, wn) in &card_rows {
            let d = agg.get(cid);
            let bn = d.map(|x| x.base_n).unwrap_or(0);
            let un = d.map(|x| x.upg_n).unwrap_or(0);
            let ud = d
                .filter(|x| x.upg_n > 0 && x.base_n > 0)
                .map(|x| (x.upg_score_sum / x.upg_n as f64) - (x.base_score_sum / x.base_n as f64))
                .unwrap_or(0.0);
            let act1_c = d.map(|x| x.act1).unwrap_or(0);
            let act2_c = d.map(|x| x.act2).unwrap_or(0);
            let win_c = d.map(|x| x.win).unwrap_or(0);
            let sc_sum = d.map(|x| x.score_sum).unwrap_or(0.0);
            let sc_sq = d.map(|x| x.score_sq_sum).unwrap_or(0.0);
            let a1_w = d.map(|x| x.a1_win).unwrap_or(0);
            let a1_sc = d.map(|x| x.a1_score_sum).unwrap_or(0.0);
            let a1_sq = d.map(|x| x.a1_score_sq_sum).unwrap_or(0.0);
            let b_sc = d.map(|x| x.base_score_sum).unwrap_or(0.0);
            let u_sc = d.map(|x| x.upg_score_sum).unwrap_or(0.0);
            let s_n = d.map(|x| x.single_n).unwrap_or(0);
            let s_w = d.map(|x| x.single_win).unwrap_or(0);
            let s_sc = d.map(|x| x.single_score_sum).unwrap_or(0.0);
            let m_n = d.map(|x| x.multi_n).unwrap_or(0);
            let m_w = d.map(|x| x.multi_win).unwrap_or(0);
            let m_sc = d.map(|x| x.multi_score_sum).unwrap_or(0.0);
            let off_n = d.map(|x| x.offered_n).unwrap_or(0);
            let pick_n = d.map(|x| x.picked_n).unwrap_or(0);
            let _ = writeln!(
                f,
                "{cid:?},{n},{lift:.3},{raw:.3},{:.2},{:.2},{:.2},{bn},{un},{ud:.3},{act1_c},{act2_c},{win_c},{sc_sum:.4},{sc_sq:.4},{a1_w},{a1_sc:.4},{a1_sq:.4},{b_sc:.4},{u_sc:.4},{s_n},{s_w},{s_sc:.4},{m_n},{m_w},{m_sc:.4},{off_n},{pick_n}",
                a1 * 100.0,
                a2 * 100.0,
                wn * 100.0
            );
        }
    }
    if let Ok(mut f) = fs::File::create(out_dir.join("synergy_pairs.csv")) {
        let _ = writeln!(
            f,
            "card_a,card_b,co_count,excess_lift,co_wins,co_score_sum,co_score_sq_sum,a1_co_n,a1_co_wins,a1_co_score_sum,a1_co_score_sq_sum"
        );
        let mut all_pairs: Vec<(&(CardId, CardId), &PairAgg)> = pair_agg.iter().collect();
        all_pairs.sort_by_key(|(&(a, b), _)| (a, b));
        for (&(a, b), p) in all_pairs {
            let pair_lift = (p.score_sum / p.n.max(1) as f64) - base_score;
            let expected = single_lift.get(&a).copied().unwrap_or(0.0)
                + single_lift.get(&b).copied().unwrap_or(0.0);
            let ex = (pair_lift - expected) * (p.n as f64 / (p.n as f64 + 8.0));
            let _ = writeln!(
                f,
                "{a:?},{b:?},{},{ex:.3},{},{:.4},{:.4},{},{},{:.4},{:.4}",
                p.n,
                p.win,
                p.score_sum,
                p.score_sq_sum,
                p.a1_n,
                p.a1_win,
                p.a1_score_sum,
                p.a1_score_sq_sum
            );
        }
    }
    if let Ok(mut f) = fs::File::create(out_dir.join("run_summary.csv")) {
        let n = eval_runs.len();
        let ok = eval_runs.iter().filter(|r| r.outcome_ok).count();
        let act1 = eval_runs
            .iter()
            .filter(|r| r.won || r.act_index >= 2)
            .count();
        let act2 = eval_runs
            .iter()
            .filter(|r| r.won || r.act_index >= 3)
            .count();
        let wins = eval_runs.iter().filter(|r| r.won).count();
        let score_sum: f64 = eval_runs
            .iter()
            .map(|r| progress_score(r.won, r.act_index, r.floor))
            .sum();
        let deck_sum: usize = eval_runs.iter().map(|r| r.final_deck.len()).sum();
        let relic_sum: usize = eval_runs.iter().map(|r| r.final_relics).sum();
        let _ = writeln!(f, "n,ok,act1,act2,wins,score_sum,deck_sum,relic_sum");
        let _ = writeln!(
            f,
            "{n},{ok},{act1},{act2},{wins},{score_sum:.4},{deck_sum},{relic_sum}"
        );
    }
    if let Ok(mut f) = fs::File::create(out_dir.join("per_run.csv")) {
        let _ = writeln!(f, "seed,ok,act1,act2,won,score");
        let mut by_seed: Vec<&RunTelemetry> = eval_runs.iter().collect();
        by_seed.sort_by_key(|r| r.seed);
        for r in by_seed {
            let ok = u8::from(r.outcome_ok);
            let a1 = u8::from(r.won || r.act_index >= 2);
            let a2 = u8::from(r.won || r.act_index >= 3);
            let w = u8::from(r.won);
            let sc = progress_score(r.won, r.act_index, r.floor);
            let _ = writeln!(f, "{},{ok},{a1},{a2},{w},{sc:.4}", r.seed);
        }
    }
    if let Ok(mut f) = fs::File::create(out_dir.join("archetype_summary.csv")) {
        let mut arch_acc: HashMap<&str, (usize, usize, usize, usize, f64)> = HashMap::new();
        let mut bump = |k: &'static str, r: &RunTelemetry| {
            let e = arch_acc.entry(k).or_insert((0, 0, 0, 0, 0.0));
            e.0 += 1;
            if r.won || r.act_index >= 2 {
                e.1 += 1;
            }
            if r.won || r.act_index >= 3 {
                e.2 += 1;
            }
            if r.won {
                e.3 += 1;
            }
            e.4 += progress_score(r.won, r.act_index, r.floor);
        };
        for r in &eval_runs {
            let sg = r.ever_owned.keys().filter(|&&c| is_shady_gen(c)).count();
            let sp = r.ever_owned.keys().any(|&c| is_shady_payoff(c));
            let has_shady = sg >= 2 && sp;
            let dg = r.ever_owned.keys().filter(|&&c| is_debt_gen(c)).count();
            let dp = r.ever_owned.keys().any(|&c| is_debt_payoff(c));
            let has_debt = dg >= 2 && dp;
            let dur_n = r
                .ever_owned
                .keys()
                .filter(|&&c| sts2_core::broker::max_durability(c) > 0)
                .count();
            let cp = r.ever_owned.keys().any(|&c| is_curse_or_exhaust_payoff(c));
            let has_curse = cp && (r.ever_owned.contains_key(&CardId::BrokerCurse) || dur_n >= 3);
            let durp = r.ever_owned.keys().any(|&c| is_durability_payoff(c));
            let has_dur = durp && dur_n >= 3;
            if has_shady {
                bump("Tag_ShadyGoods", r);
            }
            if has_debt {
                bump("Tag_Debt", r);
            }
            if has_curse {
                bump("Tag_CurseExhaust", r);
            }
            if has_dur {
                bump("Tag_Durability", r);
            }
            let active = (has_shady as u8) + (has_debt as u8) + (has_curse as u8) + (has_dur as u8);
            let primary = if active >= 2 {
                "Primary_Hybrid"
            } else if has_shady {
                "Primary_ShadyGoods"
            } else if has_debt {
                "Primary_Debt"
            } else if has_curse {
                "Primary_CurseExhaust"
            } else if has_dur {
                "Primary_Durability"
            } else {
                "Primary_Goodstuff"
            };
            bump(primary, r);
        }
        let _ = writeln!(f, "archetype,n,act1,act2,wins,score_sum");
        let mut keys: Vec<&str> = arch_acc.keys().copied().collect();
        keys.sort();
        for k in keys {
            let (n, a1, a2, w, sc) = arch_acc[k];
            let _ = writeln!(f, "{k},{n},{a1},{a2},{w},{sc:.4}");
        }
    }
    println!("\n--- DURABILITY CARDS (acquisition-time tracked) ---");
    let mut dur_rows: Vec<_> = card_rows
        .iter()
        .filter(|(cid, ..)| sts2_core::broker::max_durability(*cid) > 0)
        .collect();
    dur_rows.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap());
    for (cid, n, sl, _raw, a1, a2, wn) in dur_rows {
        let final_n = eval_runs
            .iter()
            .filter(|r| r.final_deck.iter().any(|(c, _)| c == cid))
            .count();
        let max_d = sts2_core::broker::max_durability(*cid);
        println!(
            "  {:<22} dur={max_d} ever_n={n:3} final_n={final_n:3} | Act1={:5.1}% Act2={:5.1}% Win={:5.1}% | lift={sl:+6.2}",
            format!("{cid:?}"), a1 * 100.0, a2 * 100.0, wn * 100.0
        );
    }

    if let Ok(traj_path) = env::var("BROKER_TRAJ_OUT") {
        if !traj_path.trim().is_empty() {
            if let Ok(mut f) = fs::File::create(traj_path.trim()) {
                let mut rows_written = 0usize;
                for r in &eval_runs {
                    let won_f = if r.won { 1.0f32 } else { 0.0f32 };
                    let prog_f = (progress_score(r.won, r.act_index, r.floor) / 100.0) as f32;
                    for feat in &r.traj_samples {
                        for (i, &val) in feat.iter().enumerate() {
                            if i > 0 {
                                let _ = write!(f, ",");
                            }
                            let _ = write!(f, "{val:.4}");
                        }
                        let _ = writeln!(f, ",{won_f:.1},{prog_f:.4}");
                        rows_written += 1;
                    }
                }
                println!(
                    "Saved {rows_written} trajectory rows to {}",
                    traj_path.trim()
                );
            }
        }
    }

    if let Ok(tel_path) = env::var("BROKER_TEL_OUT") {
        if !tel_path.trim().is_empty() {
            match save_run_telemetry_tsv(Path::new(tel_path.trim()), &eval_runs) {
                Ok(n) => println!("Saved {n} run telemetry rows to {}", tel_path.trim()),
                Err(e) => eprintln!("Failed to save run telemetry to {}: {e}", tel_path.trim()),
            }
        }
    }

    println!("\nSaved CSV reports to {}", out_dir.display());
}

fn save_run_telemetry_tsv(path: &Path, runs: &[RunTelemetry]) -> std::io::Result<usize> {
    let mut f = fs::File::create(path)?;
    for r in runs {
        let mut ever = Vec::with_capacity(r.ever_owned.len());
        for (&cid, &(hb, hu, fa)) in &r.ever_owned {
            ever.push(format!(
                "{cid:?}:{}:{}:{fa}",
                usize::from(hb),
                usize::from(hu)
            ));
        }
        let mut offers = Vec::with_capacity(r.offered_cards.len());
        for &(cid, picked) in &r.offered_cards {
            offers.push(format!("{cid:?}:{}", usize::from(picked)));
        }
        let mut relics = Vec::with_capacity(r.final_relic_ids.len());
        for &rid in &r.final_relic_ids {
            relics.push(format!("{rid:?}"));
        }
        let mut events = Vec::with_capacity(r.event_choices.len());
        for &(eid, idx) in &r.event_choices {
            events.push(format!("{eid:?}:{idx}"));
        }
        writeln!(
            f,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            usize::from(r.won),
            r.act_index,
            r.floor,
            r.final_deck.len(),
            ever.join(","),
            offers.join(","),
            relics.join(","),
            events.join(","),
        )?;
    }
    Ok(runs.len())
}

fn load_run_telemetry_tsv(paths: &[String]) -> Vec<RunTelemetry> {
    let card_map: HashMap<String, CardId> = BROKER_POOL_IDS
        .iter()
        .copied()
        .chain([
            CardId::StrikeBroker,
            CardId::DefendBroker,
            CardId::BrokerCurse,
        ])
        .map(|id| (format!("{id:?}"), id))
        .collect();
    let relic_map: HashMap<String, RelicId> = RelicId::all()
        .iter()
        .copied()
        .map(|r| (format!("{r:?}"), r))
        .collect();
    let event_map: HashMap<String, EventId> = EventId::all()
        .iter()
        .copied()
        .map(|e| (format!("{e:?}"), e))
        .collect();

    let mut runs = Vec::new();
    for path in paths {
        let Ok(content) = fs::read_to_string(path) else {
            continue;
        };
        for line in content.lines() {
            if line.trim().is_empty() {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() < 8 {
                continue;
            }
            let won = cols[0] == "1";
            let act_index: u8 = cols[1].parse().unwrap_or(1);
            let floor: u32 = cols[2].parse().unwrap_or(0);
            let deck_len: usize = cols[3].parse().unwrap_or(0);
            let mut ever_owned: HashMap<CardId, (bool, bool, u8)> = HashMap::new();
            if !cols[4].is_empty() {
                for item in cols[4].split(',') {
                    let mut it = item.split(':');
                    if let (Some(cn), Some(hb), Some(hu), Some(fa)) =
                        (it.next(), it.next(), it.next(), it.next())
                    {
                        if let Some(&cid) = card_map.get(cn) {
                            ever_owned.insert(cid, (hb == "1", hu == "1", fa.parse().unwrap_or(0)));
                        }
                    }
                }
            }
            let mut offered_cards: Vec<(CardId, bool)> = Vec::new();
            if !cols[5].is_empty() {
                for item in cols[5].split(',') {
                    if let Some((cn, pk)) = item.split_once(':') {
                        if let Some(&cid) = card_map.get(cn) {
                            offered_cards.push((cid, pk == "1"));
                        }
                    }
                }
            }
            let mut final_relic_ids: Vec<RelicId> = Vec::new();
            if !cols[6].is_empty() {
                for rn in cols[6].split(',') {
                    if let Some(&rid) = relic_map.get(rn) {
                        final_relic_ids.push(rid);
                    }
                }
            }
            let mut event_choices: Vec<(EventId, usize)> = Vec::new();
            if !cols[7].is_empty() {
                for item in cols[7].split(',') {
                    if let Some((en, idx_s)) = item.split_once(':') {
                        if let (Some(&eid), Ok(idx)) = (event_map.get(en), idx_s.parse::<usize>()) {
                            event_choices.push((eid, idx));
                        }
                    }
                }
            }
            runs.push(RunTelemetry {
                seed: 0,
                won,
                act_index,
                floor,
                final_hp: 0,
                final_relics: final_relic_ids.len(),
                final_relic_ids,
                final_deck: vec![(CardId::StrikeBroker, false); deck_len],
                ever_owned,
                offered_cards,
                event_choices,
                traj_samples: Vec::new(),
                steps: 0,
                outcome_ok: true,
            });
        }
    }
    runs
}

fn mode_update_weights(in_path: &str, out_path: &str, lr: f64, tel_paths: &[String]) {
    let mut weights = BrokerWeights::load_from_file(Path::new(in_path)).unwrap_or_else(|| {
        let mut w = BrokerWeights::default();
        w.skip_bias = 0.08;
        w.deck_size_penalty = 0.045;
        w
    });
    let runs = load_run_telemetry_tsv(tel_paths);
    if runs.is_empty() {
        eprintln!(
            "update_weights: no telemetry rows loaded from {} file(s); saving unchanged weights",
            tel_paths.len()
        );
    } else {
        let n = runs.len() as f64;
        let wins = runs.iter().filter(|r| r.won).count();
        let a1 = runs.iter().filter(|r| r.won || r.act_index >= 2).count();
        let a2 = runs.iter().filter(|r| r.won || r.act_index >= 3).count();
        let avg_sc = runs
            .iter()
            .map(|r| progress_score(r.won, r.act_index, r.floor))
            .sum::<f64>()
            / n;
        let avg_dk = runs.iter().map(|r| r.final_deck.len() as f64).sum::<f64>() / n;
        update_weights_from_runs(&mut weights, &runs, lr);
        let mut cb_vals: Vec<f64> = BROKER_POOL_IDS
            .iter()
            .filter_map(|c| weights.card_bonus.get(c).copied())
            .collect();
        cb_vals.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let cb_min = cb_vals.first().copied().unwrap_or(0.0);
        let cb_max = cb_vals.last().copied().unwrap_or(0.0);
        let cb_med = cb_vals.get(cb_vals.len() / 2).copied().unwrap_or(0.0);
        let cb_mean = if cb_vals.is_empty() {
            0.0
        } else {
            cb_vals.iter().sum::<f64>() / cb_vals.len() as f64
        };
        println!(
            "update_weights: n={} (files={}) | Act1={:.1}% Act2={:.1}% Win={:.2}% score={:.2} deck={:.1} | card_bonus min={:+.3} med={:+.3} mean={:+.3} max={:+.3} | skip_bias={:.4} deck_pen={:.4} | upg={} pairs={} relics={} events={}",
            runs.len(),
            tel_paths.len(),
            100.0 * a1 as f64 / n,
            100.0 * a2 as f64 / n,
            100.0 * wins as f64 / n,
            avg_sc,
            avg_dk,
            cb_min,
            cb_med,
            cb_mean,
            cb_max,
            weights.skip_bias,
            weights.deck_size_penalty,
            weights.upg_bonus.len(),
            weights.pair_bonus.len(),
            weights.relic_bonus.len(),
            weights.event_bonus.len(),
        );
    }
    if let Err(e) = weights.save_to_file(Path::new(out_path)) {
        panic!("Failed to save updated weights to {out_path}: {e}");
    }
}

fn mode_speedbench(n_runs: i32, sims: u32, eval_eps: f64) {
    let weights_path =
        env::var("BROKER_WEIGHTS_PATH").unwrap_or_else(|_| "broker_weights.tsv".to_string());
    let weights = BrokerWeights::load_from_file(Path::new(&weights_path)).unwrap_or_default();
    let boss_sims = sims.saturating_mul(2);
    let t0 = Instant::now();
    let runs: Vec<RunTelemetry> = (1..=n_runs)
        .into_par_iter()
        .map(|s| run_single_broker(1000 + s, &weights, eval_eps, sims, boss_sims, false).0)
        .collect();
    let wall_s = t0.elapsed().as_secs_f64();
    let n = runs.len().max(1) as f64;
    let a1 = runs.iter().filter(|r| r.act_index >= 2 || r.won).count() as f64 * 100.0 / n;
    let a2 = runs.iter().filter(|r| r.act_index >= 3 || r.won).count() as f64 * 100.0 / n;
    let wn = runs.iter().filter(|r| r.won).count() as f64 * 100.0 / n;
    let avg_sc = runs
        .iter()
        .map(|r| progress_score(r.won, r.act_index, r.floor))
        .sum::<f64>()
        / n;
    let mut card_counts: HashMap<CardId, usize> = HashMap::new();
    for r in &runs {
        for &cid in r.ever_owned.keys() {
            *card_counts.entry(cid).or_insert(0) += 1;
        }
    }
    let distinct_cards = card_counts.len();
    let cards_ge5 = card_counts.values().filter(|&&c| c >= 5).count();
    let rps = n / wall_s.max(1e-6);
    println!(
        "SPEEDBENCH runs={n_runs} sims={sims}/{boss_sims} eps={eval_eps:.2} wall_s={wall_s:.2} runs_per_s={rps:.2} ms_per_run={:.1} | Act1={a1:.1}% Act2={a2:.1}% Win={wn:.1}% score={avg_sc:.2} | cards={distinct_cards} ge5={cards_ge5}",
        (wall_s * 1000.0) / n
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("diag");
    match mode {
        "diag" => mode_diag(),
        "bench" => {
            let n: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(32);
            let sims: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(100);
            mode_bench(n, sims);
        }
        "speedbench" => {
            let n: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(64);
            let sims: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(30);
            let eps: f64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.0);
            mode_speedbench(n, sims, eps);
        }
        "vanilla_heldout" => {
            let char_name = args.get(2).map(|s| s.as_str()).unwrap_or("Ironclad");
            let sims: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(250);
            let boss_sims: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(600);
            mode_vanilla_heldout(char_name, sims, boss_sims);
        }
        "update_weights" => {
            let in_path = args
                .get(2)
                .map(|s| s.as_str())
                .unwrap_or("broker_weights.tsv");
            let out_path = args
                .get(3)
                .map(|s| s.as_str())
                .unwrap_or("broker_weights.tsv");
            let lr: f64 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(0.55);
            let tel_paths: Vec<String> = args.iter().skip(5).cloned().collect();
            mode_update_weights(in_path, out_path, lr, &tel_paths);
        }
        "ml" => {
            let n_train: i32 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(128);
            let n_eval: i32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(384);
            let sims: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(50);
            let eval_eps: f64 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(0.20);
            let skip_vanilla = args.get(6).is_some_and(|s| s == "skip_vanilla");
            mode_ml(n_train, n_eval, sims, eval_eps, skip_vanilla);
        }
        other => eprintln!("unknown mode '{other}' (expected diag | bench | speedbench | ml)"),
    }
}
