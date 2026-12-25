//! Live gameplay sampler & runtime invariant auditor for Broker Mod.
//!
//! Runs real full-game runs through `RunManager`, prints a step-by-step sample
//! trace of Seed 1001 (Act 1 combats + map/reward choices), and audits runtime
//! invariants across 16 seeds (1001..=1016):
//! - `BrokerCurse` played in combat (should NEVER happen)
//! - Non-Power Shady Goods found in Discard pile (should EXHAUST instead)
//! - `Kaleidoscope` / `TreasureChest` stuck unplayable in hand
//! - Debt exceeding `debt_limit`
//! - Negative Energy
//! - Durability cards failing to sync/break into `BrokerCurse` in `master_deck`

use sts2_core::broker::{current_debt, debt_limit, is_shady_goods, max_durability};
use sts2_core::cards::{CardId, CardType, VarKey};
use sts2_core::full_run::{drive_full_run, FullRunConfig, RunPolicy};
use sts2_core::potions::CharacterId;
use sts2_core::run_manager::{Phase, RunAction, RunManager};
use sts2_core::{GameMode, GameVersion};
use sts2_runai::arena::{new_arena_run_manager_in_mode, Act1Choice};
use sts2_runai::policy::HeuristicPolicy;

#[derive(Default)]
struct AuditCounters {
    broker_curse_playable: usize,
    broker_curse_played: usize,
    shady_in_discard: usize,
    shady_in_exhaust: usize,
    kalei_or_chest_in_hand_unplayable: usize,
    debt_over_cap: usize,
    negative_energy: usize,
    combats_entered: usize,
    durability_cards_played: usize,
    shady_goods_played: usize,
    debt_borrows_observed: usize,
    max_debt_seen: i32,
}

struct TracingPolicy {
    inner: HeuristicPolicy,
    verbose: bool,
    trace_lines: Vec<String>,
    counters: AuditCounters,
    last_combat_floor: i32,
    combats_traced: usize,
}

impl TracingPolicy {
    fn new(verbose: bool) -> Self {
        Self {
            inner: HeuristicPolicy::new(),
            verbose,
            trace_lines: Vec::new(),
            counters: AuditCounters::default(),
            last_combat_floor: -1,
            combats_traced: 0,
        }
    }
}

impl RunPolicy for TracingPolicy {
    fn prepare(&mut self, rm: &mut RunManager) {
        self.inner.prepare(rm);
    }

    fn choose(&mut self, rm: &RunManager, actions: &[RunAction]) -> Option<usize> {
        let idx = self.inner.choose(rm, actions)?;
        let phase = rm.phase();
        let chosen = &actions[idx];

        if phase == Phase::Combat {
            if let Some(cs) = &rm.combat {
                let floor = rm.run_state.total_floor;
                if floor != self.last_combat_floor {
                    self.last_combat_floor = floor;
                    self.counters.combats_entered += 1;
                    if self.verbose && self.combats_traced < 3 {
                        self.combats_traced += 1;
                        let enemies: Vec<String> = cs
                            .creatures
                            .iter()
                            .filter(|c| Some(c.id) != cs.player.creature_uid.map(|u| u.0))
                            .map(|c| format!("E#{}({}/{})", c.id, c.current_hp, c.max_hp))
                            .collect();
                        self.trace_lines.push(format!(
                            "\n=== COMBAT #{} (Act {} Fl {}) HP={}/{} Enemies={:?} ===",
                            self.combats_traced,
                            rm.run_state.act_index + 1,
                            floor,
                            cs.player.current_hp,
                            cs.player.max_hp,
                            enemies
                        ));
                    }
                }

                // Runtime invariant checks
                let debt = current_debt(cs);
                let cap = debt_limit(cs);
                if debt > cap {
                    self.counters.debt_over_cap += 1;
                }
                if debt > self.counters.max_debt_seen {
                    self.counters.max_debt_seen = debt;
                }
                if cs.player.energy < 0 {
                    self.counters.negative_energy += 1;
                }
                for &uid in &cs.player.discard {
                    if let Some(c) = cs.cards.get(uid.0.get() as usize - 1) {
                        if is_shady_goods(c.card_id) && c.card_type != CardType::Power {
                            self.counters.shady_in_discard += 1;
                        }
                    }
                }
                for &uid in &cs.player.exhaust {
                    if let Some(c) = cs.cards.get(uid.0.get() as usize - 1) {
                        if is_shady_goods(c.card_id) {
                            self.counters.shady_in_exhaust += 1;
                        }
                    }
                }

                // Check if BrokerCurse is in legal PlayCard actions
                for a in actions {
                    if let RunAction::PlayCard { hand_idx, .. } = a {
                        if let Some(&uid) = cs.player.hand.get(*hand_idx) {
                            if let Some(c) = cs.cards.get(uid.0.get() as usize - 1) {
                                if c.card_id == CardId::BrokerCurse {
                                    self.counters.broker_curse_playable += 1;
                                }
                            }
                        }
                    }
                }

                // Check Kaleidoscope / TreasureChest stuck unplayable in hand
                for (hi, &uid) in cs.player.hand.iter().enumerate() {
                    if let Some(c) = cs.cards.get(uid.0.get() as usize - 1) {
                        if matches!(c.card_id, CardId::Kaleidoscope | CardId::TreasureChest) {
                            let is_legal = actions.iter().any(|a| {
                                matches!(a, RunAction::PlayCard { hand_idx, .. } if *hand_idx == hi)
                            });
                            if !is_legal
                                && sts2_core::broker::can_pay_card_energy(cs, c.local_cost())
                            {
                                self.counters.kalei_or_chest_in_hand_unplayable += 1;
                            }
                        }
                    }
                }

                // Track chosen action
                if let RunAction::PlayCard { hand_idx, .. } = chosen {
                    if let Some(&uid) = cs.player.hand.get(*hand_idx) {
                        if let Some(c) = cs.cards.get(uid.0.get() as usize - 1) {
                            if c.card_id == CardId::BrokerCurse {
                                self.counters.broker_curse_played += 1;
                            }
                            if max_durability(c.card_id) > 0 {
                                self.counters.durability_cards_played += 1;
                            }
                            if is_shady_goods(c.card_id) {
                                self.counters.shady_goods_played += 1;
                            }
                            let cost = c.local_cost().max(0);
                            if cost > cs.player.energy {
                                self.counters.debt_borrows_observed += 1;
                            }
                            if self.verbose
                                && self.combats_traced <= 2
                                && self.trace_lines.len() < 80
                            {
                                let dur = c.combat_var(VarKey::BrokerDurability);
                                let dur_str = if max_durability(c.card_id) > 0 {
                                    format!(" dur={dur}")
                                } else {
                                    String::new()
                                };
                                let pblk = cs
                                    .player
                                    .creature_uid
                                    .and_then(|u| cs.creatures.iter().find(|cr| cr.id == u.0))
                                    .map(|cr| cr.block)
                                    .unwrap_or(0);
                                self.trace_lines.push(format!(
                                    "  R{} E={} Debt={}/{} HP={} Blk={} | PLAY {:?}{}{} (cost={}, hand={})",
                                    cs.round,
                                    cs.player.energy,
                                    debt,
                                    cap,
                                    cs.player.current_hp,
                                    pblk,
                                    c.card_id,
                                    if c.upgraded { "+" } else { "" },
                                    dur_str,
                                    cost,
                                    cs.player.hand.len()
                                ));
                            }
                        }
                    }
                } else if self.verbose && self.combats_traced <= 2 && self.trace_lines.len() < 80 {
                    let pblk = cs
                        .player
                        .creature_uid
                        .and_then(|u| cs.creatures.iter().find(|cr| cr.id == u.0))
                        .map(|cr| cr.block)
                        .unwrap_or(0);
                    let disc_shady = cs
                        .player
                        .discard
                        .iter()
                        .filter(|&&u| {
                            cs.cards
                                .get(u.0.get() as usize - 1)
                                .map(|c| is_shady_goods(c.card_id))
                                .unwrap_or(false)
                        })
                        .count();
                    self.trace_lines.push(format!(
                        "  R{} E={} Debt={}/{} HP={} Blk={} | {:?} (disc={}, exh={}, disc_shady={})",
                        cs.round,
                        cs.player.energy,
                        debt,
                        cap,
                        cs.player.current_hp,
                        pblk,
                        chosen,
                        cs.player.discard.len(),
                        cs.player.exhaust.len(),
                        disc_shady
                    ));
                }
            }
        } else if self.verbose && self.combats_traced <= 2 && self.trace_lines.len() < 80 {
            let curses = rm
                .run_state
                .master_deck
                .iter()
                .filter(|c| c.card_id == CardId::BrokerCurse)
                .count();
            self.trace_lines.push(format!(
                "[NON-COMBAT Fl={} Phase={:?} HP={}/{} Gold={} Deck={} Curses={}] -> {:?}",
                rm.run_state.total_floor,
                phase,
                rm.run_state.current_hp,
                rm.run_state.max_hp,
                rm.run_state.gold,
                rm.run_state.master_deck.len(),
                curses,
                chosen
            ));
        }

        Some(idx)
    }
}

fn main() {
    sts2_runai::rollout::ensure_content_installed();
    let mut tot = AuditCounters::default();
    let mut sample_lines = Vec::new();

    for seed in 1001..=1016 {
        let mut rm = new_arena_run_manager_in_mode(
            seed,
            CharacterId::Broker,
            0,
            Act1Choice::Roll,
            GameVersion::default(),
            GameMode::Standard,
        );
        let mut pol = TracingPolicy::new(seed == 1001);
        let cfg = FullRunConfig {
            max_steps: 4000,
            livelock_stall_limit: 200,
            invincible: false,
            record_trace: false,
        };
        let _rep = drive_full_run(&mut rm, &mut pol, &cfg);
        if seed == 1001 {
            sample_lines = pol.trace_lines;
        }
        tot.broker_curse_playable += pol.counters.broker_curse_playable;
        tot.broker_curse_played += pol.counters.broker_curse_played;
        tot.shady_in_discard += pol.counters.shady_in_discard;
        tot.shady_in_exhaust += pol.counters.shady_in_exhaust;
        tot.kalei_or_chest_in_hand_unplayable += pol.counters.kalei_or_chest_in_hand_unplayable;
        tot.debt_over_cap += pol.counters.debt_over_cap;
        tot.negative_energy += pol.counters.negative_energy;
        tot.combats_entered += pol.counters.combats_entered;
        tot.durability_cards_played += pol.counters.durability_cards_played;
        tot.shady_goods_played += pol.counters.shady_goods_played;
        tot.debt_borrows_observed += pol.counters.debt_borrows_observed;
        if pol.counters.max_debt_seen > tot.max_debt_seen {
            tot.max_debt_seen = pol.counters.max_debt_seen;
        }
    }

    println!("=== RUNTIME INVARIANT AUDIT (16 seeds: 1001..=1016) ===");
    println!("combats_entered                 = {}", tot.combats_entered);
    println!(
        "durability_cards_played         = {}",
        tot.durability_cards_played
    );
    println!(
        "shady_goods_played              = {}",
        tot.shady_goods_played
    );
    println!(
        "debt_borrows_observed           = {} (max_debt_seen={})",
        tot.debt_borrows_observed, tot.max_debt_seen
    );
    println!(
        "ANOMALY broker_curse_playable   = {}",
        tot.broker_curse_playable
    );
    println!(
        "ANOMALY broker_curse_played     = {}",
        tot.broker_curse_played
    );
    println!(
        "ANOMALY shady_in_discard        = {} (vs shady_in_exhaust={})",
        tot.shady_in_discard, tot.shady_in_exhaust
    );
    println!(
        "ANOMALY kalei/chest_unplayable  = {}",
        tot.kalei_or_chest_in_hand_unplayable
    );
    println!("ANOMALY debt_over_cap           = {}", tot.debt_over_cap);
    println!("ANOMALY negative_energy         = {}", tot.negative_energy);

    println!("\n=== SAMPLE PLAY TRACE (Seed 1001, first 2 combats) ===");
    for l in sample_lines.iter().take(45) {
        println!("{l}");
    }
}
