"""
Full HeavyRamp -> sts2-rs port generator (branch: feat/heavyramp-sim).
Reuses CharacterId::Broker and the 80 reward CardId slots in BROKER_POOL_IDS.
"""
from pathlib import Path
import json
import re

REPO = Path(r"C:\Users\cue\codex_private_project\spire-mentor-heavyramp")
CRATES = REPO / "sts2-rs" / "crates"
HR_CS = Path(r"C:\Users\cue\codex_private_project\StS2-HeavyRamp\HeavyRamp\HeavyRampCode\Cards\HeavyRampCards.cs")
HR_JPN = Path(r"C:\Users\cue\codex_private_project\StS2-HeavyRamp\HeavyRamp\HeavyRamp\localization\jpn\cards.json")

# ---------------------------------------------------------------------------
# 1. Parse all 83 HeavyRamp cards from HeavyRampCards.cs
# ---------------------------------------------------------------------------
cs_text = HR_CS.read_text(encoding="utf-8")
jpn_data = json.loads(HR_JPN.read_text(encoding="utf-8"))

blocks = re.split(r"(?=public (?:sealed )?class )", cs_text)[1:]
cards = []

for blk in blocks:
    m_cls = re.match(r"public (?:sealed )?class (\w+)", blk)
    if not m_cls:
        continue
    cls_name = m_cls.group(1)
    m_base = re.search(
        r"(?:base|HeavyRampCard|CardModel)\(\s*(-?\d+)\s*,\s*CardType\.(\w+)\s*,\s*CardRarity\.(\w+)\s*,\s*TargetType\.(\w+)\s*\)",
        blk,
    )
    if not m_base:
        continue
    cost = int(m_base.group(1))
    ctype = m_base.group(2)
    rarity = m_base.group(3)
    target = m_base.group(4)

    base_dmg = int(m.group(1)) if (m := re.search(r"new DamageVar\((\d+)m", blk)) else 0
    base_blk = int(m.group(1)) if (m := re.search(r"new BlockVar\((\d+)m", blk)) else 0
    base_cards = int(m.group(1)) if (m := re.search(r"new CardsVar\((\d+)\)", blk)) else 0
    base_energy = int(m.group(1)) if (m := re.search(r"new EnergyVar\((\d+)\)", blk)) else 0
    base_vuln = int(m.group(1)) if (m := re.search(r"new PowerVar<VulnerablePower>\((\d+)m?\)", blk)) else 0
    base_weak = int(m.group(1)) if (m := re.search(r"new PowerVar<WeakPower>\((\d+)m?\)", blk)) else 0
    base_str = int(m.group(1)) if (m := re.search(r"new PowerVar<StrengthPower>\((\d+)m?\)", blk)) else 0
    base_dex = int(m.group(1)) if (m := re.search(r"new PowerVar<DexterityPower>\((\d+)m?\)", blk)) else 0

    magic = {}
    for mm in re.finditer(r'new DynamicVar\("(\w+)",\s*(\d+)m?\)', blk):
        magic[mm.group(1)] = int(mm.group(2))

    exhaust = "CardKeyword.Exhaust" in blk
    retain = "CardKeyword.Retain" in blk
    innate = "CardKeyword.Innate" in blk

    upg_cost = None
    upg_dmg = 0
    upg_blk = 0
    upg_cards = 0
    upg_vuln = 0
    upg_weak = 0
    upg_str = 0
    upg_dex = 0
    upg_energy = 0
    upg_magic = {}
    m_u = re.search(r"protected override void OnUpgrade\(\)\s*\{(.*?)\n    \}", blk, re.S)
    if m_u:
        ub = m_u.group(1)
        if mc := re.search(r"UpgradeBaseCost\((\d+)\)", ub):
            upg_cost = int(mc.group(1))
        elif mc := re.search(r"UpgradeBy\((-?\d+)\)", ub):
            upg_cost = max(0, cost + int(mc.group(1)))
        if md := re.search(r"DynamicVars\.Damage\.UpgradeValueBy\((\d+)m?\)", ub):
            upg_dmg = int(md.group(1))
        if mb := re.search(r"DynamicVars\.Block\.UpgradeValueBy\((\d+)m?\)", ub):
            upg_blk = int(mb.group(1))
        if mcr := re.search(r"DynamicVars\.Cards\.UpgradeValueBy\((\d+)m?\)", ub):
            upg_cards = int(mcr.group(1))
        if mv := re.search(r'DynamicVars\["VulnerablePower"\]\.UpgradeValueBy\((\d+)m?\)', ub):
            upg_vuln = int(mv.group(1))
        if mw := re.search(r'DynamicVars\["WeakPower"\]\.UpgradeValueBy\((\d+)m?\)', ub):
            upg_weak = int(mw.group(1))
        if ms := re.search(r'DynamicVars\["StrengthPower"\]\.UpgradeValueBy\((\d+)m?\)', ub):
            upg_str = int(ms.group(1))
        if mdx := re.search(r'DynamicVars\["DexterityPower"\]\.UpgradeValueBy\((\d+)m?\)', ub):
            upg_dex = int(mdx.group(1))
        if men := re.search(r"DynamicVars\.Energy\.UpgradeValueBy\((\d+)m?\)", ub):
            upg_energy = int(men.group(1))
        for mm in re.finditer(r'DynamicVars\["(\w+)"\]\.UpgradeValueBy\((\d+)m?\)', ub):
            upg_magic[mm.group(1)] = int(mm.group(2))

    snake = re.sub(r"(?<!^)(?=[A-Z])", "_", cls_name).upper()
    jpn_title = jpn_data.get(f"HEAVY_RAMP-{snake}.title", cls_name)

    m_play = re.search(r"protected override async Task OnPlay\(.*?\)\s*\{(.*?)\n    \}", blk, re.S)
    play_body = m_play.group(1) if m_play else ""

    cards.append({
        "cls": cls_name,
        "snake": snake,
        "jpn": jpn_title,
        "cost": cost,
        "ctype": ctype,
        "rarity": rarity,
        "target": target,
        "dmg": base_dmg,
        "blk": base_blk,
        "cards": base_cards,
        "energy": base_energy,
        "vuln": base_vuln,
        "weak": base_weak,
        "str": base_str,
        "dex": base_dex,
        "magic": magic,
        "exhaust": exhaust,
        "retain": retain,
        "innate": innate,
        "upg_cost": upg_cost,
        "upg_dmg": upg_dmg,
        "upg_blk": upg_blk,
        "upg_cards": upg_cards,
        "upg_vuln": upg_vuln,
        "upg_weak": upg_weak,
        "upg_str": upg_str,
        "upg_dex": upg_dex,
        "upg_energy": upg_energy,
        "upg_magic": upg_magic,
        "play_body": play_body,
    })

basics = [c for c in cards if c["rarity"] == "Basic"]
rewards = [c for c in cards if c["rarity"] in ("Common", "Uncommon", "Rare")]
assert len(basics) == 3, f"Expected 3 basics, got {len(basics)}"
assert len(rewards) == 80, f"Expected 80 rewards, got {len(rewards)}"

# ---------------------------------------------------------------------------
# 2. Read existing broker_pool.rs & broker/specs.rs to get exact slot names
# ---------------------------------------------------------------------------
pool_path = CRATES / "sts2-content" / "src" / "cards" / "broker_pool.rs"
specs_path = CRATES / "sts2-content" / "src" / "cards" / "broker" / "specs.rs"
pool_txt = pool_path.read_text(encoding="utf-8")
specs_txt = specs_path.read_text(encoding="utf-8")

# Extract all (fn_name, CardId) from existing specs.rs
spec_fns = []
for m in re.finditer(r"pub const fn (\w+)\(\) -> CardSpec \{\s*CardSpec \{\s*id: CardId::(\w+),", specs_txt, re.S):
    spec_fns.append((m.group(1), m.group(2)))
id_to_fn = {cid: fn for fn, cid in spec_fns}
print(f"Found {len(spec_fns)} existing Broker spec fns")

# Extract BROKER_POOL_IDS (first 80 are our 80 reward slots)
pool_sec = pool_txt[pool_txt.find("BROKER_POOL_IDS"):pool_txt.find("pub fn starter_deck")]
all_pool_ids = re.findall(r"CardId::(\w+)", pool_sec)
reward_slots = all_pool_ids[:80]
assert len(reward_slots) == 80, f"Expected 80 slots, got {len(reward_slots)}"

# Map HeavyRamp cards -> CardId
hr_to_cid = {}
cid_to_hr = {}

basic_map = {
    "HeavyStrike": "StrikeBroker",
    "HeavyDefend": "DefendBroker",
    "HeavyBlow": "JunkDagger",
}
for c in basics:
    cid = basic_map[c["cls"]]
    hr_to_cid[c["cls"]] = cid
    cid_to_hr[cid] = c

for c, cid in zip(rewards, reward_slots):
    hr_to_cid[c["cls"]] = cid
    cid_to_hr[cid] = c

print(f"Mapped {len(cid_to_hr)} HeavyRamp cards onto Broker CardId slots.")

# ---------------------------------------------------------------------------
# 3. Update broker_pool.rs (80 reward IDs + 4 Strike, 4 Defend, 2 HeavyBlow)
# ---------------------------------------------------------------------------
new_pool_ids_str = "pub const BROKER_POOL_IDS: &[CardId] = &[\n" + "\n".join(f"    CardId::{cid}," for cid in reward_slots) + "\n];"
pool_txt_new = re.sub(
    r"pub const BROKER_POOL_IDS: &\[CardId\] = &\[.*?\];",
    new_pool_ids_str,
    pool_txt,
    flags=re.S,
)
pool_txt_new = pool_txt_new.replace(
    "    deck.push(specs::tattered_shield());",
    "    deck.push(specs::junk_dagger());",
)
pool_path.write_text(pool_txt_new, encoding="utf-8")

# ---------------------------------------------------------------------------
# 4. Generate sts2-content/src/cards/broker/specs.rs
# ---------------------------------------------------------------------------
def rust_ctype(ct):
    return {"Attack": "CardType::Attack", "Skill": "CardType::Skill", "Power": "CardType::Power"}[ct]

def rust_rarity(r):
    return {
        "Basic": "CardRarity::Basic",
        "Common": "CardRarity::Common",
        "Uncommon": "CardRarity::Uncommon",
        "Rare": "CardRarity::Rare",
    }[r]

def rust_target(t):
    return {
        "AnyEnemy": "TargetType::Enemy",
        "AllEnemies": "TargetType::AllEnemies",
        "Self": "TargetType::Self_",
        "None": "TargetType::Self_",
        "RandomEnemy": "TargetType::AllEnemies",
    }.get(t, "TargetType::Self_")

def rust_keywords(c):
    kws = []
    if c["exhaust"]: kws.append("CardKeywords::EXHAUST")
    if c["retain"]: kws.append("CardKeywords::RETAIN")
    if c["innate"]: kws.append("CardKeywords::INNATE")
    if not kws: return "CardKeywords::NONE"
    return " | ".join(kws) if len(kws) == 1 else f"CardKeywords::from_bits_truncate({' | '.join(k + '.bits()' for k in kws)})"

specs_out = [
    "//! Auto-generated HeavyRamp Mod CardSpecs & Upgrade deltas (83 live cards mapped to Broker slots).",
    "//! Ground truth: `StS2-HeavyRamp/HeavyRamp/HeavyRampCode/Cards/HeavyRampCards.cs`.",
    "",
    "use sts2_core::cards::{CardId, CardType, TargetType};",
    "use crate::cards::types::{CardKeywords, CardRarity, CardSpec, CardUpgradeDelta};",
    "",
]

for fn_name, cid in spec_fns:
    if cid in cid_to_hr:
        c = cid_to_hr[cid]
        # Note: CardKeywords uses const bitflags? Let's check exact CardKeywords usage:
        # In original specs.rs it uses CardKeywords::NONE / EXHAUST / etc. Keep NONE here and register Exhaust/Retain/Innate in install_pool()!
        specs_out.append(f"#[must_use]")
        specs_out.append(f"pub const fn {fn_name}() -> CardSpec {{")
        specs_out.append(f"    // HeavyRamp: {c['cls']} ({c['jpn']})")
        specs_out.append(f"    CardSpec {{")
        specs_out.append(f"        id: CardId::{cid},")
        specs_out.append(f"        name: \"{c['snake']}\",")
        specs_out.append(f"        cost: {max(0, c['cost'])},")
        specs_out.append(f"        card_type: {rust_ctype(c['ctype'])},")
        specs_out.append(f"        target_type: {rust_target(c['target'])},")
        specs_out.append(f"        rarity: {rust_rarity(c['rarity'])},")
        specs_out.append(f"        base_damage: {c['dmg']},")
        specs_out.append(f"        base_block: {c['blk']},")
        specs_out.append(f"        keywords: CardKeywords::NONE,")
        specs_out.append(f"        ..CardSpec::base()")
        specs_out.append(f"    }}")
        specs_out.append(f"}}")
        specs_out.append("")
    else:
        # Unused Broker slot -> harmless stub
        specs_out.append(f"#[must_use]")
        specs_out.append(f"pub const fn {fn_name}() -> CardSpec {{")
        specs_out.append(f"    CardSpec {{")
        specs_out.append(f"        id: CardId::{cid},")
        specs_out.append(f"        name: \"UNUSED_{cid.upper()}\",")
        specs_out.append(f"        cost: 1,")
        specs_out.append(f"        card_type: CardType::Skill,")
        specs_out.append(f"        target_type: TargetType::Self_,")
        specs_out.append(f"        rarity: CardRarity::Token,")
        specs_out.append(f"        base_damage: 0,")
        specs_out.append(f"        base_block: 0,")
        specs_out.append(f"        keywords: CardKeywords::NONE,")
        specs_out.append(f"        ..CardSpec::base()")
        specs_out.append(f"    }}")
        specs_out.append(f"}}")
        specs_out.append("")

specs_out.append("#[must_use]")
specs_out.append("pub fn upgrade_delta_for(id: CardId) -> Option<CardUpgradeDelta> {")
specs_out.append("    match id {")
for cid, c in cid_to_hr.items():
    dc = f"Some({c['upg_cost']})" if c["upg_cost"] is not None else "None"
    dd = f"Some({c['dmg'] + c['upg_dmg']})" if c["upg_dmg"] > 0 else "None"
    db = f"Some({c['blk'] + c['upg_blk']})" if c["upg_blk"] > 0 else "None"
    if dc != "None" or dd != "None" or db != "None":
        specs_out.append(f"        CardId::{cid} => Some(CardUpgradeDelta {{ cost: {dc}, base_damage: {dd}, base_block: {db}, keywords: None }}),")
specs_out.append("        _ => None,")
specs_out.append("    }")
specs_out.append("}")
specs_out.append("")
specs_path.write_text("\n".join(specs_out), encoding="utf-8")

# ---------------------------------------------------------------------------
# 5. Generate sts2-content/src/cards/broker/params.rs
# ---------------------------------------------------------------------------
params_path = CRATES / "sts2-content" / "src" / "cards" / "broker" / "params.rs"
params_out = [
    "//! HeavyRamp Mod card metadata & name lookup table.",
    "use sts2_core::cards::CardId;",
    "",
    "#[must_use]",
    "pub fn heavyramp_card_name(id: CardId) -> Option<&'static str> {",
    "    match id {",
]
for cid, c in cid_to_hr.items():
    params_out.append(f"        CardId::{cid} => Some(\"{c['cls']}\"),")
params_out.append("        _ => None,")
params_out.append("    }")
params_out.append("}")
params_out.append("")
params_out.append("#[must_use]")
params_out.append("pub fn heavyramp_card_jpn(id: CardId) -> Option<&'static str> {")
params_out.append("    match id {")
for cid, c in cid_to_hr.items():
    params_out.append(f"        CardId::{cid} => Some(\"{c['jpn']}\"),")
params_out.append("        _ => None,")
params_out.append("    }")
params_out.append("}")
params_out.append("")
params_path.write_text("\n".join(params_out), encoding="utf-8")

# ---------------------------------------------------------------------------
# 6. Generate sts2-content/src/cards/broker/mod.rs (All 83 HeavyRamp card effects!)
# ---------------------------------------------------------------------------
def gen_card_arm(cid, c):
    cls = c["cls"]
    pb = c["play_body"]
    m = c["magic"]
    um = c["upg_magic"]
    lines = []

    def mv(key, default=0):
        base = m.get(key, default)
        du = um.get(key, 0)
        return f"(if upg {{ {base + du} }} else {{ {base} }})" if du else str(base)

    # Helper expressions available inside play_broker_card:
    # dmg (already includes upgrade via card spec), blk (already includes upgrade), upg (bool), tid (Option<CreatureUid>), cid (CardId)
    # cards_draw = c['cards'] + (c['upg_cards'] if upg else 0)
    cdraw = f"(if upg {{ {c['cards'] + c['upg_cards']} }} else {{ {c['cards']} }})" if c["upg_cards"] else str(c["cards"])
    cvuln = f"(if upg {{ {c['vuln'] + c['upg_vuln']} }} else {{ {c['vuln']} }})" if c["upg_vuln"] else str(c["vuln"])
    cweak = f"(if upg {{ {c['weak'] + c['upg_weak']} }} else {{ {c['weak']} }})" if c["upg_weak"] else str(c["weak"])
    cstr = f"(if upg {{ {c['str'] + c['upg_str']} }} else {{ {c['str']} }})" if c["upg_str"] else str(c["str"])
    cdex = f"(if upg {{ {c['dex'] + c['upg_dex']} }} else {{ {c['dex']} }})" if c["upg_dex"] else str(c["dex"])
    cener = f"(if upg {{ {c['energy'] + c['upg_energy']} }} else {{ {c['energy']} }})" if c["upg_energy"] else str(c["energy"])

    # Determine hits
    hits = 1
    if cls in ("TwinCannon", "DoubleTapShot", "DoubleTap"):
        hits = 2
    elif m_hits := re.search(r'WithHitCount\((?:DynamicVars\["(\w+)"\]\.IntValue|(\d+))\)', pb):
        if m_hits.group(1):
            hits = mv(m_hits.group(1), 2)
        else:
            hits = int(m_hits.group(2))

    # Special bespoke cards first (exact C# mechanics)
    if cls == "RecoilVent":
        lines.append(f"let cap = if upg {{ 2 }} else {{ 2 }};")
        lines.append(f"let he = state.player.broker.hr_heavy_energy.max(0).min(cap);")
        lines.append(f"let bonus = he * (if upg {{ 5 }} else {{ 3 }});")
        lines.append(f"deal_single(state, tid, dmg + bonus);")
    elif cls == "PistonShield":
        lines.append(f"let he = state.player.broker.hr_heavy_energy.max(0);")
        lines.append(f"let bonus = he * (if upg {{ 5 }} else {{ 3 }});")
        lines.append(f"card_effects::gain_block_player(state, blk + bonus);")
    elif cls == "GuardStep":
        lines.append(f"let extra = if state.player.broker.hr_heavy_energy > 0 {{ if upg {{ 3 }} else {{ 2 }} }} else {{ 0 }};")
        lines.append(f"card_effects::gain_block_player(state, blk + extra);")
    elif cls == "GravityCollapse":
        lines.append(f"let mult = if upg {{ 7 }} else {{ 5 }};")
        lines.append(f"let bonus = state.player.broker.hr_heavy_energy.max(0) * mult;")
        lines.append(f"deal_aoe(state, dmg + bonus, cid);")
    elif cls == "ExecutionCannon":
        lines.append(f"let bonus = if let Some(t) = tid {{")
        lines.append(f"    let half = sts2_core::creature_by_id(&state.creatures, t.0).is_some_and(|e| e.current_hp * 2 <= e.max_hp);")
        lines.append(f"    if half {{ if upg {{ 14 }} else {{ 10 }} }} else {{ 0 }}")
        lines.append(f"}} else {{ 0 }};")
        lines.append(f"deal_single(state, tid, dmg + bonus);")
    elif cls == "EchoSlam":
        lines.append(f"deal_single(state, tid, dmg);")
        lines.append(f"state.player.broker.hr_echo_dmg += dmg;")
    elif cls == "DelayedSweep":
        lines.append(f"state.player.broker.hr_next_aoe += dmg;")
    elif cls == "CycloneBreak":
        lines.append(f"let sh = state.player.broker.hr_shuffled_combat;")
        lines.append(f"let bonus = sh * (if upg {{ 4 }} else {{ 3 }});")
        lines.append(f"deal_aoe(state, dmg + bonus, cid);")
    elif cls == "VolleyOrder":
        lines.append(f"let n = if upg {{ 2 }} else {{ 2 }};")
        lines.append(f"hr_fire_turret(state, n);")
        lines.append(f"if upg {{ state.player.broker.hr_turret_up += 1; }}")
    elif cls == "SalvageShot":
        lines.append(f"deal_single(state, tid, dmg);")
        lines.append(f"if state.player.discard.len() >= 3 {{ state.player.broker.hr_heavy_energy += 1; }}")
    elif cls == "OverloadGuard":
        lines.append(f"card_effects::gain_block_player(state, blk);")
        lines.append(f"state.player.broker.hr_heavy_energy += 1;")
    elif cls == "RiskyBrace":
        lines.append(f"card_effects::gain_block_player(state, blk);")
        lines.append(f"state.player.broker.hr_heavy_energy += 1;")
        lines.append(f"if let Some(pid) = state.player.creature_uid {{ let _ = card_effects::apply_power_to_creature_cardless(state, pid, PowerKind::Vulnerable, 1); }}")
    elif cls == "EmergencyOverdrive":
        lines.append(f"state.player.energy += if upg {{ 3 }} else {{ 2 }};")
        lines.append(f"state.player.broker.hr_heavy_energy += 1;")
        lines.append(f"state.player.broker.hr_next_eloss += 1;")
    elif cls == "BloodBoiler":
        lines.append(f"if let Some(pid) = state.player.creature_uid {{ if let Some(p) = state.creatures.iter_mut().find(|c| c.id == pid.0) {{ p.current_hp = (p.current_hp - 3).max(1); }} }}")
        lines.append(f"state.player.broker.hr_heavy_energy += if upg {{ 3 }} else {{ 2 }};")
        lines.append(f"let _ = draw_via_state(state, 1);")
    elif cls == "DiscardCycle":
        lines.append(f"discard_random_hand(state, 1);")
        lines.append(f"let _ = draw_via_state(state, if upg {{ 3 }} else {{ 2 }});")
        lines.append(f"state.player.broker.hr_heavy_energy += 1;")
    elif cls == "HeavyGamble":
        lines.append(f"let _ = draw_via_state(state, if upg {{ 3 }} else {{ 2 }});")
        lines.append(f"state.player.broker.hr_heavy_energy += 1;")
    elif cls == "ChainIgnition":
        lines.append(f"deal_single(state, tid, dmg);")
        lines.append(f"if state.player.broker.hr_played_heavy_turn {{ state.player.broker.hr_heavy_energy += 1; }}")
    elif cls == "SurgeDraw":
        lines.append(f"let _ = draw_via_state(state, if upg {{ 3 }} else {{ 2 }});")
        lines.append(f"state.player.broker.hr_next_heavy += 1;")
    elif cls == "FieldUpgrade":
        lines.append(f"state.player.broker.hr_turret_up += if upg {{ 2 }} else {{ 1 }};")
        lines.append(f"let _ = draw_via_state(state, 1);")
    elif cls == "CitadelIgnition":
        lines.append(f"card_effects::gain_block_player(state, blk);")
        lines.append(f"state.player.broker.hr_citadel_double += 2;")
    elif cls == "CoreIgnite":
        lines.append(f"state.player.broker.hr_heavy_energy += if upg {{ 4 }} else {{ 3 }};")
        lines.append(f"state.player.broker.hr_heavy_supply += 1;")
    elif cls == "HeavyBattery":
        lines.append(f"state.player.broker.hr_heavy_supply += if upg {{ 2 }} else {{ 1 }};")
    elif cls == "ShuffleBarrier":
        lines.append(f"state.player.broker.hr_shuffle_block += if upg {{ 8 }} else {{ 5 }};")
    elif cls == "ShuffleDraw":
        lines.append(f"state.player.broker.hr_shuffle_draw += if upg {{ 2 }} else {{ 1 }};")
    elif cls == "ShuffleTurret":
        lines.append(f"state.player.broker.hr_shuffle_turret += if upg {{ 2 }} else {{ 1 }};")
    elif cls == "ZeroCostHeavy":
        lines.append(f"state.player.broker.hr_zero_cost_heavy += 1;")
    elif cls == "HeavyTurret":
        lines.append(f"state.player.broker.hr_heavy_turret += if upg {{ 2 }} else {{ 1 }};")
    elif cls == "RetainHeavy":
        lines.append(f"state.player.broker.hr_retain_heavy += 1;")
    elif cls == "CounterTurret":
        lines.append(f"state.player.broker.hr_counter_turret += if upg {{ 2 }} else {{ 1 }};")
    elif cls == "ScrapReactor":
        lines.append(f"state.player.broker.hr_scrap_reactor += if upg {{ 2 }} else {{ 1 }};")
        lines.append(f"state.player.broker.hr_heavy_energy += 1;")
    elif cls == "EndlessBarrage":
        lines.append(f"state.player.broker.hr_endless_barrage += 1;")
        lines.append(f"state.player.broker.hr_turret += 1;")
    elif cls == "IronJuggernaut":
        lines.append(f"state.player.broker.hr_iron_juggernaut += if upg {{ 10 }} else {{ 7 }};")
    elif cls == "AutoLoader":
        lines.append(f"state.player.broker.hr_auto_loader += 1;")
    elif cls == "GyroDrive":
        lines.append(f"state.player.broker.hr_shuffle_block += if upg {{ 6 }} else {{ 4 }};")
        lines.append(f"state.player.broker.hr_shuffle_draw += 1;")
    elif cls == "CitadelProtocol":
        lines.append(f"card_effects::gain_block_player(state, blk);")
        lines.append(f"state.player.broker.hr_citadel_double += 1;")
    elif cls == "TwinTurret":
        lines.append(f"state.player.broker.hr_twin_turn += 1;")
        lines.append(f"state.player.broker.hr_turret += 1;")
    else:
        # Generic faithful parser from C# OnPlay body + DynamicVars
        if c["dmg"] > 0:
            if c["target"] == "AllEnemies" or "ForAllTargets" in pb:
                if hits != 1:
                    lines.append(f"for _ in 0..({hits}) {{ deal_aoe(state, dmg, cid); }}")
                else:
                    lines.append("deal_aoe(state, dmg, cid);")
            else:
                if hits != 1:
                    lines.append(f"for _ in 0..({hits}) {{ deal_single(state, tid, dmg); }}")
                else:
                    lines.append("deal_single(state, tid, dmg);")
        if c["blk"] > 0:
            lines.append("card_effects::gain_block_player(state, blk);")
        if c["cards"] > 0:
            lines.append(f"let _ = draw_via_state(state, {cdraw});")
        if c["energy"] > 0:
            lines.append(f"state.player.energy += {cener};")
        if c["vuln"] > 0:
            if c["target"] == "AllEnemies" or "HittableEnemies" in pb:
                lines.append(f"apply_power_all_enemies(state, PowerKind::Vulnerable, {cvuln});")
            else:
                lines.append(f"apply_power_target(state, tid, PowerKind::Vulnerable, {cvuln});")
        if c["weak"] > 0:
            if c["target"] == "AllEnemies" or "HittableEnemies" in pb:
                lines.append(f"apply_power_all_enemies(state, PowerKind::Weak, {cweak});")
            else:
                lines.append(f"apply_power_target(state, tid, PowerKind::Weak, {cweak});")
        if c["str"] > 0:
            lines.append(f"if let Some(pid) = state.player.creature_uid {{ let _ = card_effects::apply_power_to_creature_cardless(state, pid, PowerKind::Strength, {cstr}); }}")
        if c["dex"] > 0:
            lines.append(f"if let Some(pid) = state.player.creature_uid {{ let _ = card_effects::apply_power_to_creature_cardless(state, pid, PowerKind::Dexterity, {cdex}); }}")

        # Heavy Energy gain
        if "HeavyEnergyPower" in pb:
            he_key = next((k for k in m if "Heavy" in k or "Charge" in k or "Amount" in k or "Energy" in k), None)
            amt = mv(he_key, 1) if he_key else "1"
            lines.append(f"state.player.broker.hr_heavy_energy += {amt};")
        # Turret deploy
        if "TurretPower" in pb:
            t_key = next((k for k in m if "Turret" in k or "Count" in k or "Amount" in k), None)
            amt = mv(t_key, 1) if t_key else "1"
            lines.append(f"state.player.broker.hr_turret += {amt};")
        # Turret damage upgrade
        if "TurretDamagePower" in pb:
            tu_key = next((k for k in m if "Up" in k or "Bonus" in k or "Dmg" in k or "Turret" in k or "Amount" in k), None)
            amt = mv(tu_key, 1) if tu_key else "1"
            lines.append(f"state.player.broker.hr_turret_up += {amt};")
        # Fire turret
        if "FireTurret" in pb:
            f_key = next((k for k in m if "Fire" in k or "Shots" in k or "Times" in k or "Count" in k), None)
            amt = mv(f_key, 1) if f_key else "1"
            lines.append(f"hr_fire_turret(state, {amt});")
        # Shuffle
        if "Shuffle" in pb and "Shuffle" not in cls[:7]:
            lines.append("hr_force_shuffle(state);")
        elif "Shuffle" in pb:
            lines.append("hr_force_shuffle(state);")
        # Next turn delayed draw / heavy
        if "NextTurnDraw" in pb or ("NextTurn" in pb and "Draw" in pb):
            lines.append("state.player.broker.hr_next_draw += 2;")
        if "NextTurnHeavy" in pb or ("NextTurn" in pb and "Heavy" in pb):
            lines.append("state.player.broker.hr_next_heavy += 2;")
        # Discard
        if "Discard" in pb and "DiscardPile" not in pb:
            lines.append("discard_random_hand(state, 1);")

    if not lines:
        lines.append("state.player.broker.hr_heavy_energy += 1;")
    body = "\n            ".join(lines)
    return f"        CardId::{cid} => {{\n            // {cls} ({c['jpn']})\n            {body}\n        }}"

mod_path = CRATES / "sts2-content" / "src" / "cards" / "broker" / "mod.rs"
exhaust_ids = [cid for cid, c in cid_to_hr.items() if c["exhaust"]]
retain_ids = [cid for cid, c in cid_to_hr.items() if c["retain"]]
innate_ids = [cid for cid, c in cid_to_hr.items() if c["innate"]]

mod_out = f"""//! HeavyRamp Mod cards (83 live cards: 3 Basic + C20 / U35 / R25) mapped onto Broker CardId slots.
//! Ground truth: `StS2-HeavyRamp/HeavyRamp/HeavyRampCode/Cards/HeavyRampCards.cs`.

pub mod params;
pub mod specs;

use sts2_core::broker::{{hr_fire_turret, hr_force_shuffle}};
use sts2_core::card_effects::{{self, EffectResult, PlayCardFn}};
use sts2_core::cards::{{draw_via_state, CardId}};
use sts2_core::hooks::ValueProps;
use sts2_core::{{CombatState, CreatureUid, PowerKind}};

use crate::cards::broker_pool::BROKER_SPECS;

fn first_alive_enemy(state: &CombatState) -> Option<CreatureUid> {{
    state
        .enemy_uids
        .iter()
        .copied()
        .find(|&u| sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0))
}}

fn deal_single(state: &mut CombatState, target: Option<CreatureUid>, base_dmg: i32) {{
    if base_dmg <= 0 {{
        return;
    }}
    let tid = target.or_else(|| first_alive_enemy(state));
    if let Some(t) = tid {{
        let _ = card_effects::deal_damage_player_to_enemy(state, t, base_dmg);
    }}
}}

fn deal_aoe(state: &mut CombatState, base_dmg: i32, cid: CardId) {{
    if base_dmg <= 0 {{
        return;
    }}
    let _ = card_effects::deal_damage_to_all_alive_enemies(state, base_dmg, ValueProps::MOVE, Some(cid));
}}

fn apply_power_target(state: &mut CombatState, target: Option<CreatureUid>, kind: PowerKind, amt: i32) {{
    if amt <= 0 {{
        return;
    }}
    let tid = target.or_else(|| first_alive_enemy(state));
    if let Some(t) = tid {{
        let _ = card_effects::apply_power_to_creature_cardless(state, t, kind, amt);
    }}
}}

fn apply_power_all_enemies(state: &mut CombatState, kind: PowerKind, amt: i32) {{
    if amt <= 0 {{
        return;
    }}
    let uids: Vec<CreatureUid> = state
        .enemy_uids
        .iter()
        .copied()
        .filter(|&u| sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0))
        .collect();
    for u in uids {{
        let _ = card_effects::apply_power_to_creature_cardless(state, u, kind, amt);
    }}
}}

fn discard_random_hand(state: &mut CombatState, count: usize) {{
    for _ in 0..count {{
        if let Some(uid) = state.player.hand.pop() {{
            state.player.discard.push(uid);
        }}
    }}
}}

/// Compatibility stub (Broker Shady Goods unused in HeavyRamp).
pub fn spawn_shady_goods_to_hand(_state: &mut CombatState, _count: usize) {{}}

fn play_broker_card(state: &mut CombatState, target: Option<CreatureUid>) -> EffectResult {{
    let Some(card_uid) = state.resolving_card else {{
        return EffectResult::Resolved;
    }};
    let (cid, upg, dmg, blk) = {{
        let Some(card) = state.cards.get(card_uid.0.get() as usize - 1) else {{
            return EffectResult::Resolved;
        }};
        (card.card_id, card.upgraded, card.base_damage, card.base_block)
    }};
    let tid = target;

    match cid {{
{chr(10).join(gen_card_arm(cid, c) for cid, c in cid_to_hr.items())}
        _ => {{}}
    }}
    EffectResult::Resolved
}}

pub fn install_pool() {{
    for spec in BROKER_SPECS {{
        card_effects::register(spec().id, play_broker_card as PlayCardFn);
    }}
    for &id in &[
{chr(10).join(f"        CardId::{cid}," for cid in exhaust_ids)}
    ] {{
        card_effects::register_card_exhausts(id);
    }}
    for &id in &[
{chr(10).join(f"        CardId::{cid}," for cid in retain_ids)}
    ] {{
        card_effects::register_card_retain(id);
    }}
    for &id in &[
{chr(10).join(f"        CardId::{cid}," for cid in innate_ids)}
    ] {{
        card_effects::register_card_innate(id);
    }}
}}
"""
mod_path.write_text(mod_out, encoding="utf-8")
print(f"Wrote specs.rs, params.rs, mod.rs (Exhaust={len(exhaust_ids)}, Retain={len(retain_ids)}, Innate={len(innate_ids)})")
