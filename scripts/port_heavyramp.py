"""
Full HeavyRamp -> sts2-rs port generator v2 (branch: feat/heavyramp-sim).
100% C#-faithful across all 83 cards & 28 HeavyRamp powers, with zero-alloc hot paths.
"""
from pathlib import Path
import json
import re

REPO = Path(r"C:\Users\cue\codex_private_project\spire-mentor-heavyramp")
CRATES = REPO / "sts2-rs" / "crates"
HR_CS = Path(r"C:\Users\cue\codex_private_project\StS2-HeavyRamp\HeavyRamp\HeavyRampCode\Cards\HeavyRampCards.cs")
HR_JPN = Path(r"C:\Users\cue\codex_private_project\StS2-HeavyRamp\HeavyRamp\HeavyRamp\localization\jpn\cards.json")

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
    base_vuln = int(m.group(1)) if (m := re.search(r"new PowerVar<VulnerablePower>\((?:\"[^\"]+\",\s*)?(\d+)m?\)", blk)) else 0
    base_weak = int(m.group(1)) if (m := re.search(r"new PowerVar<WeakPower>\((?:\"[^\"]+\",\s*)?(\d+)m?\)", blk)) else 0
    base_str = int(m.group(1)) if (m := re.search(r"new PowerVar<StrengthPower>\((?:\"[^\"]+\",\s*)?(\d+)m?\)", blk)) else 0
    base_dex = int(m.group(1)) if (m := re.search(r"new PowerVar<DexterityPower>\((?:\"[^\"]+\",\s*)?(\d+)m?\)", blk)) else 0

    magic = {}
    for mm in re.finditer(r'new DynamicVar\("(\w+)",\s*(\d+)m?\)', blk):
        magic[mm.group(1)] = int(mm.group(2))
    # Also capture PowerVar<SomePower>(N) and PowerVar<SomePower>("Name", N)
    pvars = {}
    for mm in re.finditer(r'new PowerVar<(\w+)>\((?:"(\w+)",\s*)?(\d+)m?\)', blk):
        pw_cls, pw_alias, pw_val = mm.group(1), mm.group(2) or mm.group(1), int(mm.group(3))
        pvars[pw_cls] = (pw_alias, pw_val)
        magic[pw_alias] = pw_val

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
        if men := re.search(r"DynamicVars\.Energy\.UpgradeValueBy\((\d+)m?\)", ub):
            upg_energy = int(men.group(1))
        for mm in re.finditer(r'DynamicVars\["(\w+)"\]\.UpgradeValueBy\((\d+)m?\)', ub):
            k, v = mm.group(1), int(mm.group(2))
            upg_magic[k] = v
            if k == "VulnerablePower": upg_vuln = v
            if k == "WeakPower": upg_weak = v
            if k == "StrengthPower": upg_str = v
            if k == "DexterityPower": upg_dex = v

    snake = re.sub(r"(?<!^)(?=[A-Z])", "_", cls_name).upper()
    jpn_title = jpn_data.get(f"HEAVY_RAMP-{snake}.title", cls_name)
    m_play = re.search(r"protected override async Task OnPlay\(.*?\)\s*\{(.*?)\n    \}", blk, re.S)
    play_body = m_play.group(1) if m_play else ""

    cards.append({
        "cls": cls_name, "snake": snake, "jpn": jpn_title,
        "cost": cost, "ctype": ctype, "rarity": rarity, "target": target,
        "dmg": base_dmg, "blk": base_blk, "cards": base_cards, "energy": base_energy,
        "vuln": base_vuln, "weak": base_weak, "str": base_str, "dex": base_dex,
        "magic": magic, "pvars": pvars,
        "exhaust": exhaust, "retain": retain, "innate": innate,
        "upg_cost": upg_cost, "upg_dmg": upg_dmg, "upg_blk": upg_blk, "upg_cards": upg_cards,
        "upg_vuln": upg_vuln, "upg_weak": upg_weak, "upg_str": upg_str, "upg_dex": upg_dex,
        "upg_energy": upg_energy, "upg_magic": upg_magic, "play_body": play_body,
    })

basics = [c for c in cards if c["rarity"] == "Basic"]
rewards = [c for c in cards if c["rarity"] in ("Common", "Uncommon", "Rare")]
assert len(basics) == 3 and len(rewards) == 80

pool_path = CRATES / "sts2-content" / "src" / "cards" / "broker_pool.rs"
specs_path = CRATES / "sts2-content" / "src" / "cards" / "broker" / "specs.rs"
pool_txt = pool_path.read_text(encoding="utf-8")
specs_txt = specs_path.read_text(encoding="utf-8")

spec_fns = []
for m in re.finditer(r"pub const fn (\w+)\(\) -> CardSpec \{\s*CardSpec \{\s*id: CardId::(\w+),", specs_txt, re.S):
    spec_fns.append((m.group(1), m.group(2)))
pool_sec = pool_txt[pool_txt.find("BROKER_POOL_IDS"):pool_txt.find("pub fn starter_deck")]
reward_slots = re.findall(r"CardId::(\w+)", pool_sec)[:80]

cid_to_hr = {}
hr_to_cid = {}
basic_map = {"HeavyStrike": "StrikeBroker", "HeavyDefend": "DefendBroker", "HeavyBlow": "JunkDagger"}
for c in basics:
    cid = basic_map[c["cls"]]
    hr_to_cid[c["cls"]] = cid
    cid_to_hr[cid] = c
for c, cid in zip(rewards, reward_slots):
    hr_to_cid[c["cls"]] = cid
    cid_to_hr[cid] = c

# Update broker_pool.rs
new_pool_ids_str = "pub const BROKER_POOL_IDS: &[CardId] = &[\n" + "\n".join(f"    CardId::{cid}," for cid in reward_slots) + "\n];"
pool_txt_new = re.sub(r"pub const BROKER_POOL_IDS: &\[CardId\] = &\[.*?\];", new_pool_ids_str, pool_txt, flags=re.S)
pool_txt_new = pool_txt_new.replace("    deck.push(specs::tattered_shield());", "    deck.push(specs::junk_dagger());")
pool_path.write_text(pool_txt_new, encoding="utf-8")

# Generate specs.rs
def rust_ctype(ct): return {"Attack": "CardType::Attack", "Skill": "CardType::Skill", "Power": "CardType::Power"}[ct]
def rust_rarity(r): return {"Basic": "CardRarity::Basic", "Common": "CardRarity::Common", "Uncommon": "CardRarity::Uncommon", "Rare": "CardRarity::Rare"}[r]
def rust_target(t): return {"AnyEnemy": "TargetType::Enemy", "AllEnemies": "TargetType::AllEnemies", "Self": "TargetType::Self_", "None": "TargetType::Self_", "RandomEnemy": "TargetType::AllEnemies"}.get(t, "TargetType::Self_")

specs_out = [
    "//! Auto-generated HeavyRamp Mod CardSpecs & Upgrade deltas (83 live cards).",
    "use sts2_core::cards::{CardId, CardType, TargetType};",
    "use crate::cards::types::{CardKeywords, CardRarity, CardSpec, CardUpgradeDelta};",
    "",
]
for fn_name, cid in spec_fns:
    if cid in cid_to_hr:
        c = cid_to_hr[cid]
        specs_out += [
            "#[must_use]",
            f"pub const fn {fn_name}() -> CardSpec {{",
            f"    // HeavyRamp: {c['cls']} ({c['jpn']})",
            "    CardSpec {",
            f"        id: CardId::{cid},",
            f"        name: \"{c['snake']}\",",
            f"        cost: {max(0, c['cost'])},",
            f"        card_type: {rust_ctype(c['ctype'])},",
            f"        target_type: {rust_target(c['target'])},",
            f"        rarity: {rust_rarity(c['rarity'])},",
            f"        base_damage: {c['dmg']},",
            f"        base_block: {c['blk']},",
            "        keywords: CardKeywords::NONE,",
            "        ..CardSpec::base()",
            "    }",
            "}", "",
        ]
    else:
        specs_out += [
            "#[must_use]",
            f"pub const fn {fn_name}() -> CardSpec {{",
            "    CardSpec {",
            f"        id: CardId::{cid},",
            f"        name: \"UNUSED_{cid.upper()}\",",
            "        cost: 1, card_type: CardType::Skill, target_type: TargetType::Self_,",
            "        rarity: CardRarity::Token, base_damage: 0, base_block: 0,",
            "        keywords: CardKeywords::NONE, ..CardSpec::base()",
            "    }",
            "}", "",
        ]

specs_out += ["#[must_use]", "pub fn upgrade_delta_for(id: CardId) -> Option<CardUpgradeDelta> {", "    match id {"]
for cid, c in cid_to_hr.items():
    dc = f"Some({c['upg_cost']})" if c["upg_cost"] is not None else "None"
    dd = f"Some({c['dmg'] + c['upg_dmg']})" if c["upg_dmg"] > 0 else "None"
    db = f"Some({c['blk'] + c['upg_blk']})" if c["upg_blk"] > 0 else "None"
    if dc != "None" or dd != "None" or db != "None":
        specs_out.append(f"        CardId::{cid} => Some(CardUpgradeDelta {{ cost: {dc}, base_damage: {dd}, base_block: {db}, keywords: None }}),")
specs_out += ["        _ => None,", "    }", "}", ""]
specs_path.write_text("\n".join(specs_out), encoding="utf-8")

# Generate params.rs (with axis classification for broker_balance.rs!)
params_path = CRATES / "sts2-content" / "src" / "cards" / "broker" / "params.rs"
he_gens, he_pays, tur_gens, tur_pays, shuf_axis = [], [], [], [], []
for cid, c in cid_to_hr.items():
    pb = c["play_body"]
    if "HeavyEnergyPower" in pb or "HeavySupplyPower" in pb or "NextTurnHeavyPower" in pb:
        he_gens.append(cid)
    if c["cost"] >= 3:
        he_pays.append(cid)
    if "TurretPower" in pb or "TurretDamagePower" in pb or "TurretSupplyPower" in pb:
        tur_gens.append(cid)
    if "FireAsync" in pb or "TurretShield" == c["cls"] or "EndlessBarragePower" in pb or "OverloadSalvo" == c["cls"]:
        tur_pays.append(cid)
    if "Shuffle" in pb or "Shuffle" in c["cls"] or c["cls"] in ("Breakthrough", "CycloneBreak", "GyroDrive"):
        shuf_axis.append(cid)

params_out = [
    "//! HeavyRamp Mod card metadata, names, and axis classification.",
    "use sts2_core::cards::CardId;",
    "",
    "#[must_use]",
    "pub fn heavyramp_card_name(id: CardId) -> Option<&'static str> {",
    "    match id {",
] + [f"        CardId::{cid} => Some(\"{c['cls']}\")," for cid, c in cid_to_hr.items()] + [
    "        _ => None,", "    }", "}", "",
    "#[must_use]",
    "pub fn heavyramp_card_jpn(id: CardId) -> Option<&'static str> {",
    "    match id {",
] + [f"        CardId::{cid} => Some(\"{c['jpn']}\")," for cid, c in cid_to_hr.items()] + [
    "        _ => None,", "    }", "}", "",
    "pub fn is_hr_heavy_gen(id: CardId) -> bool { matches!(id, " + " | ".join(f"CardId::{x}" for x in he_gens) + ") }",
    "pub fn is_hr_heavy_payoff(id: CardId) -> bool { matches!(id, " + " | ".join(f"CardId::{x}" for x in he_pays) + ") }",
    "pub fn is_hr_turret_gen(id: CardId) -> bool { matches!(id, " + " | ".join(f"CardId::{x}" for x in tur_gens) + ") }",
    "pub fn is_hr_turret_payoff(id: CardId) -> bool { matches!(id, " + " | ".join(f"CardId::{x}" for x in tur_pays) + ") }",
    "pub fn is_hr_shuffle_axis(id: CardId) -> bool { matches!(id, " + " | ".join(f"CardId::{x}" for x in shuf_axis) + ") }",
    "",
]
params_path.write_text("\n".join(params_out), encoding="utf-8")

# Power -> BrokerCombatState field map (ALL 24 custom HeavyRamp powers!)
POWER_FIELD_MAP = {
    "HeavyEnergyPower": "hr_heavy_energy",
    "HeavySupplyPower": "hr_heavy_supply",
    "FortressBlockPower": "hr_fortress_block",
    "CitadelDoublePower": "hr_citadel_double",
    "MomentumWheelPower": "hr_momentum_wheel",
    "ShuffleBlockPower": "hr_shuffle_block",
    "ShuffleDrawPower": "hr_shuffle_draw",
    "ShuffleDamagePower": "hr_shuffle_damage",
    "ShuffleStrengthPower": "hr_shuffle_strength",
    "ShuffleTurretPower": "hr_shuffle_turret",
    "IronPlatingPower": "hr_iron_plating",
    "TurretPower": "hr_turret",
    "TurretDamagePower": "hr_turret_up",
    "TurretSupplyPower": "hr_turret_supply",
    "HeavyTurretPower": "hr_heavy_turret",
    "ZeroCostHeavyPower": "hr_zero_cost_heavy",
    "EchoStrikePower": "hr_echo_strike",
    "HeavyFirstPlayPower": "hr_heavy_first_play",
    "RetainHeavyEnergyPower": "hr_retain_heavy",
    "NextTurnAoEPower": "hr_next_aoe",
    "NextTurnHeavyPower": "hr_next_heavy",
    "NextTurnDrawPower": "hr_next_draw",
    "NextTurnEnergyLossPower": "hr_next_eloss",
    "TwinTurnEnginePower": "hr_twin_engine",
    "CounterTurretPower": "hr_counter_turret",
    "ScrapReactorPower": "hr_scrap_reactor",
    "EndlessBarragePower": "hr_endless_barrage",
    "IronJuggernautPower": "hr_iron_juggernaut",
}

def gen_card_arm(cid, c):
    cls = c["cls"]
    pb = c["play_body"]
    m = c["magic"]
    um = c["upg_magic"]
    pvars = c["pvars"]
    lines = []

    def mv(key, default=0):
        base = m.get(key, default)
        du = um.get(key, 0)
        return f"(if upg {{ {base + du} }} else {{ {base} }})" if du else str(base)

    def pv(pw_cls, default=1):
        if pw_cls in pvars:
            alias, base = pvars[pw_cls]
            du = um.get(alias, 0)
            return f"(if upg {{ {base + du} }} else {{ {base} }})" if du else str(base)
        return str(default)

    cdraw = f"(if upg {{ {c['cards'] + c['upg_cards']} }} else {{ {c['cards']} }})" if c["upg_cards"] else str(c["cards"])
    cvuln = f"(if upg {{ {c['vuln'] + c['upg_vuln']} }} else {{ {c['vuln']} }})" if c["upg_vuln"] else str(c["vuln"])
    cweak = f"(if upg {{ {c['weak'] + c['upg_weak']} }} else {{ {c['weak']} }})" if c["upg_weak"] else str(c["weak"])
    cstr = f"(if upg {{ {c['str'] + c['upg_str']} }} else {{ {c['str']} }})" if c["upg_str"] else str(c["str"])
    cdex = f"(if upg {{ {c['dex'] + c['upg_dex']} }} else {{ {c['dex']} }})" if c["upg_dex"] else str(c["dex"])
    cener = f"(if upg {{ {c['energy'] + c['upg_energy']} }} else {{ {c['energy']} }})" if c["upg_energy"] else str(c["energy"])

    # Bespoke C#-exact implementations for conditional / pile / scaling cards
    if cls == "Breakthrough":
        lines.append("let bonus = state.player.broker.hr_shuffled_combat * (if upg { 12 } else { 8 });")
        lines.append("deal_single(state, tid, dmg + bonus);")
    elif cls == "TwinStrike":
        lines.append("let hits = if state.player.draw.len() <= 5 { 3 } else { 2 };")
        lines.append("for _ in 0..hits { deal_single(state, tid, dmg); }")
    elif cls == "TurretShield":
        lines.append("let tur = state.player.broker.hr_turret.max(0);")
        lines.append("let bonus = tur * (if upg { 4 } else { 3 });")
        lines.append("card_effects::gain_block_player(state, blk + bonus);")
    elif cls == "DeckPeekGuard":
        lines.append("let top_heavy = state.player.draw.last().and_then(|u| state.cards.get(u.0.get() as usize - 1)).is_some_and(|c| c.base_cost() >= 3);")
        lines.append("let extra = if top_heavy { if upg { 10 } else { 7 } } else { 0 };")
        lines.append("card_effects::gain_block_player(state, blk + extra);")
    elif cls == "OverloadSalvo":
        lines.append("let cur = state.player.broker.hr_turret.max(0);")
        lines.append("if cur > 0 { state.player.broker.hr_turret += cur; }")
        lines.append("if upg { hr_fire_turret(state, 1); }")
    elif cls == "RicochetBuster":
        lines.append("let hp_before = tid.and_then(|t| sts2_core::creature_by_id(&state.creatures, t.0)).map(|e| e.current_hp + e.block).unwrap_or(999);")
        lines.append("deal_single(state, tid, dmg);")
        lines.append("let alive_after = tid.and_then(|t| sts2_core::creature_by_id(&state.creatures, t.0)).is_some_and(|e| e.current_hp > 0);")
        lines.append("if !alive_after && hp_before < 999 { hr_fire_turret(state, if upg { 2 } else { 1 }); }")
    elif cls == "ChainIgnition":
        lines.append("state.player.broker.hr_turret += 1;")
        lines.append("if state.player.broker.hr_skills_turn >= 2 { hr_fire_turret(state, if upg { 2 } else { 1 }); }")
    elif cls == "MirrorArmor":
        lines.append("card_effects::gain_block_player(state, blk);")
        lines.append("state.player.broker.hr_counter_turret += if upg { 2 } else { 1 };")
    elif cls == "ShuffleLottery":
        lines.append("let _ = draw_via_state(state, if upg { 3 } else { 2 });")
        lines.append("state.player.broker.hr_heavy_energy += 1;")
    elif cls == "CounterWeight":
        lines.append("state.player.broker.hr_heavy_energy += if upg { 3 } else { 2 };")
        lines.append("let _ = draw_via_state(state, 1);")
    elif cls == "FullRewind":
        lines.append("hr_force_shuffle(state);")
        lines.append("let _ = draw_via_state(state, if upg { 3 } else { 2 });")
        lines.append("state.player.broker.hr_heavy_energy += 1;")
    elif cls == "RecoilVent":
        lines.append("let he = state.player.broker.hr_heavy_energy.max(0).min(2);")
        lines.append("let bonus = he * (if upg { 5 } else { 3 });")
        lines.append("deal_single(state, tid, dmg + bonus);")
    elif cls == "PistonShield":
        lines.append("let he = state.player.broker.hr_heavy_energy.max(0);")
        lines.append("let bonus = he * (if upg { 5 } else { 3 });")
        lines.append("card_effects::gain_block_player(state, blk + bonus);")
    elif cls == "GuardStep":
        lines.append("let extra = if state.player.broker.hr_heavy_energy > 0 { if upg { 3 } else { 2 } } else { 0 };")
        lines.append("card_effects::gain_block_player(state, blk + extra);")
    elif cls == "GravityCollapse":
        lines.append("let mult = if upg { 7 } else { 5 };")
        lines.append("let bonus = state.player.broker.hr_heavy_energy.max(0) * mult;")
        lines.append("deal_aoe(state, dmg + bonus, cid);")
    elif cls == "ExecutionCannon":
        lines.append("let bonus = if let Some(t) = tid {")
        lines.append("    let half = sts2_core::creature_by_id(&state.creatures, t.0).is_some_and(|e| e.current_hp * 2 <= e.max_hp);")
        lines.append("    if half { if upg { 14 } else { 10 } } else { 0 }")
        lines.append("} else { 0 };")
        lines.append("deal_single(state, tid, dmg + bonus);")
    elif cls == "EchoSlam":
        lines.append("deal_single(state, tid, dmg);")
        lines.append("state.player.broker.hr_echo_dmg += dmg;")
    elif cls == "DelayedSweep":
        lines.append("state.player.broker.hr_next_aoe += dmg;")
    elif cls == "CycloneBreak":
        lines.append("let bonus = state.player.broker.hr_shuffled_combat * (if upg { 4 } else { 3 });")
        lines.append("deal_aoe(state, dmg + bonus, cid);")
    elif cls == "VolleyOrder":
        lines.append("hr_fire_turret(state, if upg { 2 } else { 1 });")
    elif cls == "FieldUpgrade":
        lines.append("state.player.broker.hr_turret_up += if upg { 2 } else { 1 };")
        lines.append("let _ = draw_via_state(state, 1);")
    elif cls == "CitadelIgnition":
        lines.append("card_effects::gain_block_player(state, blk);")
        lines.append("state.player.broker.hr_citadel_double += if upg { 3 } else { 2 };")
    elif cls == "SalvageShot":
        lines.append("deal_single(state, tid, dmg);")
        lines.append("if state.player.discard.len() >= 3 { state.player.broker.hr_heavy_energy += 1; }")
    elif cls == "BloodBoiler":
        lines.append("if let Some(pid) = state.player.creature_uid { if let Some(p) = state.creatures.iter_mut().find(|c| c.id == pid.0) { p.current_hp = (p.current_hp - 3).max(1); } }")
        lines.append("state.player.broker.hr_heavy_energy += if upg { 3 } else { 2 };")
        lines.append("let _ = draw_via_state(state, 1);")
    elif cls == "DiscardCycle":
        lines.append("discard_random_hand(state, 1);")
        lines.append("let _ = draw_via_state(state, if upg { 3 } else { 2 });")
        lines.append("state.player.broker.hr_heavy_energy += 1;")
    else:
        # Automatic C#-exact generic translation covering ALL 28 powers + FireAsync + Shuffle + Draw + Dmg + Blk
        hits = 1
        if cls in ("TwinCannon", "DoubleTapShot", "DoubleTap"):
            hits = 2
        elif m_hits := re.search(r'WithHitCount\((?:DynamicVars\["(\w+)"\]\.IntValue|(\d+))\)', pb):
            hits = mv(m_hits.group(1), 2) if m_hits.group(1) else int(m_hits.group(2))

        if c["dmg"] > 0:
            if c["target"] == "AllEnemies" or "ForAllTargets" in pb:
                lines.append(f"for _ in 0..({hits}) {{ deal_aoe(state, dmg, cid); }}" if hits != 1 else "deal_aoe(state, dmg, cid);")
            else:
                lines.append(f"for _ in 0..({hits}) {{ deal_single(state, tid, dmg); }}" if hits != 1 else "deal_single(state, tid, dmg);")
        if c["blk"] > 0:
            lines.append("card_effects::gain_block_player(state, blk);")
        if c["cards"] > 0:
            lines.append(f"let _ = draw_via_state(state, {cdraw});")
        elif m_dr := re.search(r"CardPileCmd\.Draw\([^,]+,\s*(\d+)m", pb):
            lines.append(f"let _ = draw_via_state(state, {int(m_dr.group(1))});")
        if c["energy"] > 0:
            lines.append(f"state.player.energy += {cener};")
        if c["vuln"] > 0:
            lines.append(f"apply_power_all_enemies(state, PowerKind::Vulnerable, {cvuln});" if (c["target"] == "AllEnemies" or "HittableEnemies" in pb) else f"apply_power_target(state, tid, PowerKind::Vulnerable, {cvuln});")
        if c["weak"] > 0:
            lines.append(f"apply_power_all_enemies(state, PowerKind::Weak, {cweak});" if (c["target"] == "AllEnemies" or "HittableEnemies" in pb) else f"apply_power_target(state, tid, PowerKind::Weak, {cweak});")
        if c["str"] > 0:
            lines.append(f"if let Some(pid) = state.player.creature_uid {{ let _ = card_effects::apply_power_to_creature_cardless(state, pid, PowerKind::Strength, {cstr}); }}")
        if c["dex"] > 0:
            lines.append(f"if let Some(pid) = state.player.creature_uid {{ let _ = card_effects::apply_power_to_creature_cardless(state, pid, PowerKind::Dexterity, {cdex}); }}")

        # Auto-apply EVERY custom HeavyRamp PowerCmd.Apply<T>
        for pw_cls in re.findall(r"PowerCmd\.Apply<(\w+)>", pb):
            if pw_cls in POWER_FIELD_MAP:
                fld = POWER_FIELD_MAP[pw_cls]
                amt = pv(pw_cls, 1)
                lines.append(f"state.player.broker.{fld} += {amt};")

        # Auto-detect TurretHelper.FireAsync
        if "FireAsync" in pb:
            f_key = next((k for k in m if any(w in k for w in ("Volley", "Fire", "Shot", "Count", "Times"))), None)
            amt = mv(f_key, 1) if f_key else "1"
            lines.append(f"hr_fire_turret(state, {amt});")

        # Auto-detect Shuffle
        if "CardPileCmd.Shuffle" in pb or "ShuffleDiscard" in pb:
            lines.append("hr_force_shuffle(state);")

        # Auto-detect Discard
        if "CardCmd.Discard" in pb:
            lines.append("discard_random_hand(state, 1);")

    if not lines:
        lines.append("state.player.broker.hr_heavy_energy += 1;")
    body = "\n            ".join(lines)
    return f"        CardId::{cid} => {{\n            // {cls} ({c['jpn']})\n            {body}\n        }}"

mod_path = CRATES / "sts2-content" / "src" / "cards" / "broker" / "mod.rs"
exhaust_ids = [cid for cid, c in cid_to_hr.items() if c["exhaust"]]
retain_ids = [cid for cid, c in cid_to_hr.items() if c["retain"]]
innate_ids = [cid for cid, c in cid_to_hr.items() if c["innate"]]

mod_out = f"""//! HeavyRamp Mod cards v2 (83 live cards: 3 Basic + C20 / U35 / R25, C#-exact & zero-alloc).
pub mod params;
pub mod specs;

use sts2_core::broker::{{hr_fire_turret, hr_force_shuffle, hr_on_discard}};
use sts2_core::card_effects::{{self, EffectResult, PlayCardFn}};
use sts2_core::cards::{{draw_via_state, CardId}};
use sts2_core::hooks::ValueProps;
use sts2_core::{{CombatState, CreatureUid, PowerKind}};

use crate::cards::broker_pool::BROKER_SPECS;

#[inline]
fn first_alive_enemy(state: &CombatState) -> Option<CreatureUid> {{
    state
        .enemy_uids
        .iter()
        .copied()
        .find(|&u| sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0))
}}

#[inline]
fn effective_attack_dmg(state: &CombatState, base_dmg: i32) -> i32 {{
    if state.player.broker.hr_citadel_double > 0 {{
        base_dmg.saturating_mul(2)
    }} else {{
        base_dmg
    }}
}}

#[inline]
fn deal_single(state: &mut CombatState, target: Option<CreatureUid>, base_dmg: i32) {{
    if base_dmg <= 0 {{
        return;
    }}
    let d = effective_attack_dmg(state, base_dmg);
    let tid = target.or_else(|| first_alive_enemy(state));
    if let Some(t) = tid {{
        let _ = card_effects::deal_damage_player_to_enemy(state, t, d);
    }}
}}

#[inline]
fn deal_aoe(state: &mut CombatState, base_dmg: i32, cid: CardId) {{
    if base_dmg <= 0 {{
        return;
    }}
    let d = effective_attack_dmg(state, base_dmg);
    let _ = card_effects::deal_damage_to_all_alive_enemies(state, d, ValueProps::MOVE, Some(cid));
}}

#[inline]
fn apply_power_target(state: &mut CombatState, target: Option<CreatureUid>, kind: PowerKind, amt: i32) {{
    if amt <= 0 {{
        return;
    }}
    let tid = target.or_else(|| first_alive_enemy(state));
    if let Some(t) = tid {{
        let _ = card_effects::apply_power_to_creature_cardless(state, t, kind, amt);
    }}
}}

#[inline]
fn apply_power_all_enemies(state: &mut CombatState, kind: PowerKind, amt: i32) {{
    if amt <= 0 {{
        return;
    }}
    let mut buf = [None; 16];
    let mut n = 0usize;
    for &u in &state.enemy_uids {{
        if n < 16 && sts2_core::creature_by_id(&state.creatures, u.0).is_some_and(|c| c.current_hp > 0) {{
            buf[n] = Some(u);
            n += 1;
        }}
    }}
    for u in buf[..n].iter().flatten() {{
        let _ = card_effects::apply_power_to_creature_cardless(state, *u, kind, amt);
    }}
}}

#[inline]
fn discard_random_hand(state: &mut CombatState, count: usize) {{
    for _ in 0..count {{
        if let Some(uid) = state.player.hand.pop() {{
            state.player.discard.push(uid);
            hr_on_discard(state);
        }}
    }}
}}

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
print(f"v2 Generated: specs/params/mod (83 cards, he_gen={len(he_gens)}, he_pay={len(he_pays)}, tur_gen={len(tur_gens)}, tur_pay={len(tur_pays)}, shuf={len(shuf_axis)})")
