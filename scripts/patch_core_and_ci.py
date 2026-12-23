"""
Patch sts2-core/src/broker.rs, sts2-core/src/lib.rs, sts2-runai/examples/broker_balance.rs,
and create .github/workflows/heavyramp-bench.yml for HeavyRamp CI benchmarking.
"""
from pathlib import Path
import re

REPO = Path(r"C:\Users\cue\codex_private_project\spire-mentor-heavyramp")
CRATES = REPO / "sts2-rs" / "crates"

# ---------------------------------------------------------------------------
# 1. Patch sts2-core/src/broker.rs
# ---------------------------------------------------------------------------
broker_rs = CRATES / "sts2-core" / "src" / "broker.rs"
btxt = broker_rs.read_text(encoding="utf-8")

# 1a. Add HeavyRamp fields to BrokerCombatState (if not already present)
hr_fields = """    // --- HeavyRamp combat state ---
    pub hr_heavy_energy: i32,
    pub hr_heavy_supply: i32,
    pub hr_turret: i32,
    pub hr_turret_up: i32,
    pub hr_shuffle_block: i32,
    pub hr_shuffle_draw: i32,
    pub hr_shuffle_turret: i32,
    pub hr_zero_cost_heavy: i32,
    pub hr_heavy_turret: i32,
    pub hr_retain_heavy: i32,
    pub hr_counter_turret: i32,
    pub hr_scrap_reactor: i32,
    pub hr_endless_barrage: i32,
    pub hr_iron_juggernaut: i32,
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
"""

if "pub hr_heavy_energy:" not in btxt:
    m_struct = re.search(r"(pub struct BrokerCombatState\s*\{.*?)(\n\})", btxt, re.S)
    assert m_struct, "Could not find BrokerCombatState struct"
    btxt = btxt[:m_struct.end(1)] + "\n" + hr_fields + btxt[m_struct.start(2):]

def replace_pub_fn(src: str, fn_name: str, new_impl: str) -> str:
    # Match pub fn <fn_name>(...) ... { ... } at top level (closing brace at col 0)
    pat = re.compile(rf"pub fn {fn_name}\b.*?\n\}}", re.S)
    m = pat.search(src)
    assert m, f"Could not find pub fn {fn_name}"
    return src[:m.start()] + new_impl.strip() + src[m.end():]

btxt = replace_pub_fn(btxt, "broker_effective_cost_override", """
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
""")

btxt = replace_pub_fn(btxt, "can_pay_card_energy", """
pub fn can_pay_card_energy(state: &CombatState, effective_cost: i32) -> bool {
    let cost = broker_effective_cost_override(state, effective_cost.max(0));
    state.player.energy >= cost
}
""")

btxt = replace_pub_fn(btxt, "spend_card_energy_or_borrow", """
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
""")

btxt = replace_pub_fn(btxt, "repay_debt_at_turn_start", """
pub fn repay_debt_at_turn_start(_state: &mut CombatState) {}
""")

btxt = replace_pub_fn(btxt, "consume_durability_on_play", """
pub fn consume_durability_on_play(_state: &mut CombatState, _card_uid: CardUid) -> bool {
    false
}
""")

btxt = replace_pub_fn(btxt, "broker_extra_replays_for_play", """
pub fn broker_extra_replays_for_play(_state: &mut CombatState, _card_id: CardId) -> usize {
    0
}
""")

btxt = replace_pub_fn(btxt, "on_player_turn_start", """
pub fn on_player_turn_start(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    // Starter Relic HeavyAnchor (重い錨): +1 Heavy Energy every turn start (locked constraint).
    state.player.broker.hr_heavy_energy += 1 + state.player.broker.hr_heavy_supply;
    state.player.broker.hr_skills_turn = 0;
    state.player.broker.hr_spent_cost_turn = 0;
    state.player.broker.hr_turret_fired_turn = 0;
    state.player.broker.hr_played_heavy_turn = false;
    state.player.broker.hr_twin_turn = 0;
    state.player.broker.hr_citadel_double = 0;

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
""")

btxt = replace_pub_fn(btxt, "on_player_turn_end", """
pub fn on_player_turn_end(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    if state.player.broker.hr_turret > 0 {
        let mult = 1
            + if state.player.broker.hr_endless_barrage > 0 { 1 } else { 0 }
            + if state.player.broker.hr_twin_turn > 0 { 1 } else { 0 }
            + if state.player.broker.hr_citadel_double > 0 { 1 } else { 0 };
        hr_fire_turret(state, mult);
    }
}
""")

btxt = replace_pub_fn(btxt, "on_after_card_played", """
pub fn on_after_card_played(state: &mut CombatState, card_uid: CardUid, effective_cost: i32) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    state.player.broker.hr_spent_cost_turn += effective_cost.max(0);
    let is_skill = state
        .cards
        .get(card_uid.0.get() as usize - 1)
        .is_some_and(|c| c.card_type == CardType::Skill);
    if is_skill {
        state.player.broker.hr_skills_turn += 1;
    }
    if effective_cost >= 3 {
        let jug = state.player.broker.hr_iron_juggernaut;
        if jug > 0 {
            let _ = crate::card_effects::gain_block_player_unpowered(state, jug);
        }
        let ht = state.player.broker.hr_heavy_turret;
        if ht > 0 {
            hr_fire_turret(state, ht);
        }
    }
}
""")

btxt = replace_pub_fn(btxt, "on_play_finished", """
pub fn on_play_finished(_state: &mut CombatState, _card_uid: CardUid) {}
""")

hr_helpers = """
// ===========================================================================
// HeavyRamp Core Helpers (Turret / Shuffle)
// ===========================================================================

/// Fire all active Turrets `times` times (base shot damage = 3 + hr_turret_up).
pub fn hr_fire_turret(state: &mut CombatState, times: i32) {
    let turrets = state.player.broker.hr_turret;
    if turrets <= 0 || times <= 0 {
        return;
    }
    let shot_dmg = (3 + state.player.broker.hr_turret_up).max(1);
    let total_shots = (turrets * times).min(40);
    for _ in 0..total_shots {
        let alive: Vec<crate::CreatureUid> = state
            .enemy_uids
            .iter()
            .copied()
            .filter(|&u| crate::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0))
            .collect();
        if alive.is_empty() {
            break;
        }
        let idx = state.rng.next_int_exclusive(0, alive.len() as i32) as usize;
        let tid = alive[idx];
        let _ = crate::card_effects::deal_damage_player_to_enemy(state, tid, shot_dmg);
        state.player.broker.hr_turret_fired_turn += 1;
    }
}

/// Trigger HeavyRamp shuffle-axis powers when the draw pile is shuffled.
pub fn hr_on_shuffle(state: &mut CombatState) {
    if state.player.character != Some(CharacterId::Broker) {
        return;
    }
    state.player.broker.hr_shuffled_combat += 1;
    let sb = state.player.broker.hr_shuffle_block;
    if sb > 0 {
        let _ = crate::card_effects::gain_block_player_unpowered(state, sb);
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

/// Force-shuffle discard pile into draw pile and trigger HeavyRamp shuffle hooks.
pub fn hr_force_shuffle(state: &mut CombatState) {
    let drained: Vec<CardUid> = state.player.discard.drain(..).collect();
    state.player.draw.extend(drained);
    hr_on_shuffle(state);
}
"""

if "pub fn hr_fire_turret(" not in btxt:
    btxt = btxt + "\n" + hr_helpers

broker_rs.write_text(btxt, encoding="utf-8")
print("Patched sts2-core/src/broker.rs")

# ---------------------------------------------------------------------------
# 2. Patch sts2-core/src/lib.rs shuffle hook
# ---------------------------------------------------------------------------
lib_rs = CRATES / "sts2-core" / "src" / "lib.rs"
ltxt = lib_rs.read_text(encoding="utf-8")
hook_line = "crate::broker::hr_on_shuffle(self);"
if hook_line not in ltxt:
    target = "let _ = crate::relic_effects::dispatch_after_shuffle_bus(self, &ctx);"
    assert ltxt.count(target) >= 3, f"Expected >=3 shuffle bus sites, got {ltxt.count(target)}"
    ltxt = ltxt.replace(
        target,
        target + "\n        if self.player.character == Some(crate::potions::CharacterId::Broker) { crate::broker::hr_on_shuffle(self); }",
    )
    lib_rs.write_text(ltxt, encoding="utf-8")
    print("Patched sts2-core/src/lib.rs shuffle hooks")

# ---------------------------------------------------------------------------
# 3. Create .github/workflows/heavyramp-bench.yml
# ---------------------------------------------------------------------------
wf_path = REPO / ".github" / "workflows" / "heavyramp-bench.yml"
wf_content = """name: HeavyRamp Balance & ML Benchmark

on:
  push:
    branches:
      - feat/heavyramp-sim
  workflow_dispatch:
    inputs:
      bench_runs:
        description: "Runs per character for fair MCTS vanilla vs HeavyRamp bench"
        required: false
        default: "64"
      ml_train:
        description: "ML training runs for HeavyRamp policy optimization"
        required: false
        default: "256"
      ml_eval:
        description: "ML held-out eval runs for HeavyRamp card win-rate report"
        required: false
        default: "256"
      sims:
        description: "MCTS simulations per combat decision"
        required: false
        default: "100"

jobs:
  heavyramp-bench:
    runs-on: ubuntu-latest
    timeout-minutes: 90
    steps:
      - uses: actions/checkout@v4

      - name: Install Rust toolchain
        uses: dtolnay/rust-toolchain@stable

      - name: Cache Cargo
        uses: actions/cache@v4
        with:
          path: |
            ~/.cargo/registry
            ~/.cargo/git
            sts2-rs/target
          key: ${{ runner.os }}-cargo-heavyramp-${{ hashFiles('sts2-rs/Cargo.lock') }}
          restore-keys: |
            ${{ runner.os }}-cargo-heavyramp-
            ${{ runner.os }}-cargo-

      - name: Build broker_balance (HeavyRamp port)
        working-directory: sts2-rs
        run: cargo build --release -p sts2-runai --example broker_balance

      - name: Run Fair MCTS Vanilla vs HeavyRamp Benchmark
        working-directory: sts2-rs
        run: |
          mkdir -p ../bench_out
          ./target/release/examples/broker_balance bench ${{ inputs.bench_runs || '64' }} ${{ inputs.sims || '100' }} | tee ../bench_out/bench_vanilla_vs_heavyramp.log

      - name: Run HeavyRamp ML Policy Optimization & Card Win-Rate Analysis
        working-directory: sts2-rs
        run: |
          ./target/release/examples/broker_balance ml ${{ inputs.ml_train || '256' }} ${{ inputs.ml_eval || '256' }} ${{ inputs.sims || '100' }} 0.20 skip_vanilla | tee ../bench_out/ml_heavyramp.log
          cp -r broker_balance_out ../bench_out/ 2>/dev/null || true

      - name: Upload Benchmark Artifacts
        uses: actions/upload-artifact@v4
        if: always()
        with:
          name: heavyramp-bench-results
          path: bench_out/
"""
wf_path.write_text(wf_content, encoding="utf-8")
print("Wrote .github/workflows/heavyramp-bench.yml")

# Cleanup temp inspector
tmp = REPO / "tmp_inspect.py"
if tmp.exists():
    tmp.unlink()
    print("Removed tmp_inspect.py")
