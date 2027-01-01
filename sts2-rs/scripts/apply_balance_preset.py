import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SPECS = ROOT / "crates/sts2-content/src/cards/broker/specs.rs"
PARAMS = ROOT / "crates/sts2-content/src/cards/broker/params.rs"
MOD = ROOT / "crates/sts2-content/src/cards/broker/mod.rs"
BROKER_CORE = ROOT / "crates/sts2-core/src/broker.rs"


def replace_spec_field(text: str, card_id: str, field: str, new_val: str) -> str:
    pat = re.compile(
        rf"(id:\s*CardId::{re.escape(card_id)}\b[\s\S]*?{re.escape(field)}:\s*)([^,\n]+)"
    )
    new_text, count = pat.subn(rf"\g<1>{new_val}", text, count=1)
    if count != 1:
        raise RuntimeError(f"specs.rs: failed to replace {card_id}.{field} -> {new_val}")
    return new_text


def replace_upgrade_delta(text: str, card_id: str, line: str) -> str:
    pat = re.compile(rf"CardId::{re.escape(card_id)}\s*=>\s*Some\(CardUpgradeDelta\s*\{{[^}}]+\}}\),")
    if pat.search(text):
        new_text, count = pat.subn(line, text, count=1)
        if count != 1:
            raise RuntimeError(f"specs.rs: failed to replace upgrade_delta for {card_id}")
        return new_text
    anchor = "pub const fn upgrade_delta_for(id: CardId) -> Option<CardUpgradeDelta> {\n    match id {"
    if anchor not in text:
        raise RuntimeError(f"specs.rs: anchor not found for adding upgrade_delta {card_id}")
    return text.replace(anchor, anchor + "\n        " + line, 1)


def replace_param_field(text: str, card_id: str, field: str, new_val: str) -> str:
    pat = re.compile(
        rf"(CardId::{re.escape(card_id)}\s*=>\s*BrokerCardParams\s*\{{[^}}]*?\b{re.escape(field)}:\s*)([^,\s}}]+)"
    )
    new_text, count = pat.subn(rf"\g<1>{new_val}", text, count=1)
    if count != 1:
        raise RuntimeError(f"params.rs: failed to replace {card_id}.{field} -> {new_val}")
    return new_text


def cap_extravaganza(text: str, base_cap: int, upg_cap: int) -> str:
    old = "let slots = 10usize.saturating_sub(state.player.hand.len());"
    new = (
        f"let slots = 10usize.saturating_sub(state.player.hand.len())"
        f".min(if upgraded {{ {upg_cap} }} else {{ {base_cap} }});"
    )
    if old not in text:
        raise RuntimeError("mod.rs: Extravaganza slots line not found")
    return text.replace(old, new, 1)



def patch_extravaganza_no_discount(text: str) -> str:
    old = "spawn_shady_goods_to_hand(state, slots, upgraded, 0, true);"
    new = "spawn_shady_goods_to_hand(state, slots, false, 0, false);"
    if old not in text:
        raise RuntimeError("mod.rs: Extravaganza spawn line not found")
    return text.replace(old, new, 1)


def patch_master_repair_upg(text: str) -> str:
    old = "let rep = p.repair.max(2);"
    new = "let rep = p.repair.max(2) + i32::from(upgraded);"
    if old not in text:
        raise RuntimeError("mod.rs: MasterRepair rep line not found")
    return text.replace(old, new, 1)


def apply_preset(preset: str) -> None:
    if preset in ("baseline", "v2_baseline"):
        print("Preset 'baseline': no changes applied.")
        return

    specs = SPECS.read_text(encoding="utf-8")
    params = PARAMS.read_text(encoding="utf-8")
    mod = MOD.read_text(encoding="utf-8")

    if preset == "nerf_top":
        specs = replace_spec_field(specs, "Extravaganza", "cost", "2")
        specs = replace_spec_field(specs, "SpecialOrder", "cost", "2")
        specs = replace_upgrade_delta(
            specs, "SpecialOrder",
            "CardId::SpecialOrder => Some(CardUpgradeDelta { cost: Some(1), base_damage: None, base_block: None, keywords: None }),",
        )
        params = replace_param_field(params, "NightFlight", "extra", "4")
        params = replace_param_field(params, "Backyard", "effect", "1")
        params = replace_param_field(params, "FireSale", "effect", "6")
        params = replace_param_field(params, "FireSale", "upg_effect", "3")
        specs = replace_spec_field(specs, "PreOpen", "cost", "1")
        specs = replace_upgrade_delta(
            specs, "PreOpen",
            "CardId::PreOpen => Some(CardUpgradeDelta { cost: Some(0), base_damage: None, base_block: None, keywords: None }),",
        )

    elif preset in ("nerf_top_mild", "combined", "bulk_upg_fix"):
        mod = cap_extravaganza(mod, 3, 4)
        specs = replace_spec_field(specs, "SpecialOrder", "cost", "2")
        specs = replace_upgrade_delta(
            specs, "SpecialOrder",
            "CardId::SpecialOrder => Some(CardUpgradeDelta { cost: Some(1), base_damage: None, base_block: None, keywords: None }),",
        )
        specs = replace_spec_field(specs, "NightFlight", "cost", "1")
        specs = replace_upgrade_delta(
            specs, "NightFlight",
            "CardId::NightFlight => Some(CardUpgradeDelta { cost: Some(0), base_damage: None, base_block: None, keywords: None }),",
        )
        params = replace_param_field(params, "Backyard", "effect", "1")
        params = replace_param_field(params, "FireSale", "effect", "6")
        params = replace_param_field(params, "FireSale", "upg_effect", "4")


    elif preset in ("user_v1", "user_v2", "user_v3"):
        # 1. 大盤振る舞い: 1(0)コスト、手札いっぱいに訳アリ品を加えるのみ（0コスト化・UG品質化なし）
        specs = replace_upgrade_delta(
            specs, "Extravaganza",
            "CardId::Extravaganza => Some(CardUpgradeDelta { cost: Some(0), base_damage: None, base_block: None, keywords: None }),",
        )
        mod = patch_extravaganza_no_discount(mod)
        # 2. 特注便: 2(1)コスト
        specs = replace_spec_field(specs, "SpecialOrder", "cost", "2")
        specs = replace_upgrade_delta(
            specs, "SpecialOrder",
            "CardId::SpecialOrder => Some(CardUpgradeDelta { cost: Some(1), base_damage: None, base_block: None, keywords: None }),",
        )
        # 3. バックヤード: 1コスト、（天賦）1ブロック
        specs = replace_spec_field(specs, "Backyard", "cost", "1")
        params = replace_param_field(params, "Backyard", "effect", "1")
        # 4. つるはし: 効果は元のままダメージ-1 -> 5(7)ダメージ
        specs = replace_spec_field(specs, "BulkPurchase", "base_damage", "5")
        specs = replace_upgrade_delta(
            specs, "BulkPurchase",
            "CardId::BulkPurchase => Some(CardUpgradeDelta { cost: None, base_damage: Some(7), base_block: None, keywords: None }),",
        )
        if preset == "user_v1":
            # 5. 夜逃げ: 4(6)ダメージ、単体攻撃に変更
            specs = replace_spec_field(specs, "NightFlight", "target_type", "TargetType::Enemy")
            params = replace_param_field(params, "NightFlight", "is_aoe", "false")
            params = replace_param_field(params, "NightFlight", "extra", "4")
            params = replace_param_field(params, "NightFlight", "upg_extra", "2")
            # 6. レプリカ: 1(0)コスト、2枚コピー
            specs = replace_upgrade_delta(
                specs, "Replica",
                "CardId::Replica => Some(CardUpgradeDelta { cost: Some(0), base_damage: None, base_block: None, keywords: None }),",
            )
            params = replace_param_field(params, "Replica", "draw", "2")
            params = replace_param_field(params, "Replica", "upg_draw", "0")
        else:
            # 5. 夜逃げ (user_v2): 0コスト スキル、ダメージなし（負債全解除のみ）
            specs = replace_spec_field(specs, "NightFlight", "card_type", "CardType::Skill")
            specs = replace_spec_field(specs, "NightFlight", "target_type", "TargetType::Self_")
            params = replace_param_field(params, "NightFlight", "is_aoe", "false")
            params = replace_param_field(params, "NightFlight", "extra", "0")
            params = replace_param_field(params, "NightFlight", "upg_extra", "0")
            # 6. レプリカ (user_v2): 0コスト、2(3)枚コピー
            specs = replace_spec_field(specs, "Replica", "cost", "0")
            params = replace_param_field(params, "Replica", "draw", "2")
            params = replace_param_field(params, "Replica", "upg_draw", "1")
        # 7. デポジット: user_v1/v2=18(24)ブロック, user_v3=16(20)ブロック
        if preset == "user_v3":
            specs = replace_spec_field(specs, "Deposit", "base_block", "16")
            specs = replace_upgrade_delta(
                specs, "Deposit",
                "CardId::Deposit => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(20), keywords: None }),",
            )
        else:
            specs = replace_spec_field(specs, "Deposit", "base_block", "18")
            specs = replace_upgrade_delta(
                specs, "Deposit",
                "CardId::Deposit => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(24), keywords: None }),",
            )
        # 8. プレオープン: 1コストに
        specs = replace_spec_field(specs, "PreOpen", "cost", "1")
        # 9. オイル缶: 0コスト +2(3)
        specs = replace_spec_field(specs, "MasterRepair", "cost", "0")
        specs = replace_upgrade_delta(
            specs, "MasterRepair",
            "CardId::MasterRepair => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: None, keywords: None }),",
        )
        mod = patch_master_repair_upg(mod)
        # 10. リストック: 変更無し
        # 11. 名刀: 18(23)ダメージ
        specs = replace_spec_field(specs, "MasterBlade", "base_damage", "18")
        specs = replace_upgrade_delta(
            specs, "MasterBlade",
            "CardId::MasterBlade => Some(CardUpgradeDelta { cost: None, base_damage: Some(23), base_block: None, keywords: None }),",
        )

    if preset in ("buff_bottom", "combined", "bulk_upg_fix"):
        specs = replace_spec_field(specs, "Deposit", "base_block", "18")
        specs = replace_upgrade_delta(
            specs, "Deposit",
            "CardId::Deposit => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(24), keywords: None }),",
        )
        specs = replace_upgrade_delta(
            specs, "Replica",
            "CardId::Replica => Some(CardUpgradeDelta { cost: Some(0), base_damage: None, base_block: None, keywords: None }),",
        )
        params = replace_param_field(params, "MasterRepair", "repair", "3")
        specs = replace_spec_field(specs, "Restock", "base_block", "13")
        specs = replace_upgrade_delta(
            specs, "Restock",
            "CardId::Restock => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(17), keywords: None }),",
        )
        specs = replace_spec_field(specs, "MasterBlade", "base_damage", "18")
        specs = replace_upgrade_delta(
            specs, "MasterBlade",
            "CardId::MasterBlade => Some(CardUpgradeDelta { cost: None, base_damage: Some(24), base_block: None, keywords: None }),",
        )

    if preset == "bulk_upg_fix":
        params = replace_param_field(params, "BulkPurchase", "upg_draw", "0")
        specs = replace_upgrade_delta(
            specs, "BulkPurchase",
            "CardId::BulkPurchase => Some(CardUpgradeDelta { cost: None, base_damage: Some(9), base_block: None, keywords: None }),",
        )


    if preset in ("v2_mild", "v2_firm"):
        # Nerf 1: Extravaganza (大盤振る舞い) cost 1(0) -> 2(1)
        specs = replace_spec_field(specs, "Extravaganza", "cost", "2")
        specs = replace_upgrade_delta(
            specs, "Extravaganza",
            "CardId::Extravaganza => Some(CardUpgradeDelta { cost: Some(1), base_damage: None, base_block: None, keywords: None }),",
        )
        # Nerf 2: SpecialOrder (特注便) cost 2(2) -> 3(2)
        specs = replace_spec_field(specs, "SpecialOrder", "cost", "3")
        specs = replace_upgrade_delta(
            specs, "SpecialOrder",
            "CardId::SpecialOrder => Some(CardUpgradeDelta { cost: Some(2), base_damage: None, base_block: None, keywords: None }),",
        )
        # Nerf 3: JunkStorm (ガラクタ嵐) base_damage 11 -> 8
        specs = replace_spec_field(specs, "JunkStorm", "base_damage", "8")

    if preset == "v2_mild":
        # NightFlight (夜逃げ) cost 0 -> 1(0)
        specs = replace_spec_field(specs, "NightFlight", "cost", "1")
        specs = replace_upgrade_delta(
            specs, "NightFlight",
            "CardId::NightFlight => Some(CardUpgradeDelta { cost: Some(0), base_damage: None, base_block: None, keywords: None }),",
        )

    if preset == "v2_firm":
        # NightFlight (夜逃げ) add Exhaust (0 cost once per combat)
        specs = replace_spec_field(specs, "NightFlight", "keywords", "CardKeywords::EXHAUST")
        # JunkStorm (ガラクタ嵐) extra 4(6) -> 3(4)
        params = replace_param_field(params, "JunkStorm", "extra", "3")
        params = replace_param_field(params, "JunkStorm", "upg_extra", "1")
        # MassCollection (ツケのツケ) base_damage 10 -> 8
        specs = replace_spec_field(specs, "MassCollection", "base_damage", "8")

    if preset in ("v2_mild", "v2_firm", "v2_buff_only"):
        # Buff 1: DoubleDown (ダブルアップ) cost 1 -> 0 + Retain
        specs = replace_spec_field(specs, "DoubleDown", "cost", "0")
        specs = replace_spec_field(specs, "DoubleDown", "keywords", "CardKeywords::RETAIN")
        # Buff 2: ExtraTab (皮算用) draw 1(1) -> 2(3)
        params = replace_param_field(params, "ExtraTab", "draw", "2")
        params = replace_param_field(params, "ExtraTab", "upg_draw", "1")
        # Buff 3: Replica (レプリカ) add Retain
        specs = replace_spec_field(specs, "Replica", "keywords", "CardKeywords::RETAIN")
        # Buff 4: ScatterShot (ばら撒き) base_damage 4(6) -> 5(7)
        specs = replace_spec_field(specs, "ScatterShot", "base_damage", "5")
        specs = replace_upgrade_delta(
            specs, "ScatterShot",
            "CardId::ScatterShot => Some(CardUpgradeDelta { cost: None, base_damage: Some(7), base_block: None, keywords: None }),",
        )
        # Buff 5: KeepStrike (キープストライク) base_damage 9(12) -> 11(14)
        specs = replace_spec_field(specs, "KeepStrike", "base_damage", "11")
        specs = replace_upgrade_delta(
            specs, "KeepStrike",
            "CardId::KeepStrike => Some(CardUpgradeDelta { cost: None, base_damage: Some(14), base_block: None, keywords: None }),",
        )
        # Buff 6: Restock (リストック)
        if preset == "v2_firm":
            specs = replace_spec_field(specs, "Restock", "cost", "1")
            specs = replace_spec_field(specs, "Restock", "base_block", "8")
            specs = replace_upgrade_delta(
                specs, "Restock",
                "CardId::Restock => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(12), keywords: None }),",
            )
            # ExtraTab remove Exhaust in v2_firm
            specs = replace_spec_field(specs, "ExtraTab", "keywords", "CardKeywords::NONE")
        else:
            specs = replace_spec_field(specs, "Restock", "base_block", "14")
            specs = replace_upgrade_delta(
                specs, "Restock",
                "CardId::Restock => Some(CardUpgradeDelta { cost: None, base_damage: None, base_block: Some(18), keywords: None }),",
            )

    if preset == "bcc_cost":
        # Pattern A (Cost-only): Backyard 1->2 (UG Innate), CashAdvance 5->6 (+1/+2E), CompoundInterest 2(1)->3(2)
        specs = replace_spec_field(specs, "Backyard", "cost", "2")
        specs = replace_spec_field(specs, "CashAdvance", "cost", "6")
        specs = replace_spec_field(specs, "CompoundInterest", "cost", "3")
        specs = replace_upgrade_delta(
            specs, "CompoundInterest",
            "CardId::CompoundInterest => Some(CardUpgradeDelta { cost: Some(2), base_damage: None, base_block: None, keywords: None }),",
        )
    elif preset == "bcc_effect":
        # Pattern B (Effect/Trigger): Backyard 1E hand_cnt only, CashAdvance 4(3)E +1E fixed, CompoundInterest 2(1)E +1 Str per reduction event
        specs = replace_spec_field(specs, "CashAdvance", "cost", "4")
        specs = replace_upgrade_delta(
            specs, "CashAdvance",
            "CardId::CashAdvance => Some(CardUpgradeDelta { cost: Some(3), base_damage: None, base_block: None, keywords: None }),",
        )
        params = replace_param_field(params, "CashAdvance", "upg_energy", "0")
        broker_core = BROKER_CORE.read_text(encoding="utf-8")
        old_back = "let total_block = backyard.saturating_mul(3i32.saturating_add(hand_cnt));"
        if old_back not in broker_core:
            raise RuntimeError("broker.rs: Backyard block formula not found")
        broker_core = broker_core.replace(old_back, "let total_block = backyard.saturating_mul(hand_cnt);", 1)
        old_comp = "compound * total_decreased,"
        if old_comp not in broker_core:
            raise RuntimeError("broker.rs: CompoundInterest strength formula not found")
        broker_core = broker_core.replace(old_comp, "compound * reduction_events,", 1)
        BROKER_CORE.write_text(broker_core, encoding="utf-8")
    elif preset == "bcc_hybrid":
        # Pattern C (Hybrid): Backyard 1E (2 + hand_cnt), CashAdvance 5(4)E +1E fixed, CompoundInterest 2(1)E ceil(total_decreased/2) Str
        specs = replace_upgrade_delta(
            specs, "CashAdvance",
            "CardId::CashAdvance => Some(CardUpgradeDelta { cost: Some(4), base_damage: None, base_block: None, keywords: None }),",
        )
        params = replace_param_field(params, "CashAdvance", "upg_energy", "0")
        broker_core = BROKER_CORE.read_text(encoding="utf-8")
        old_back = "let total_block = backyard.saturating_mul(3i32.saturating_add(hand_cnt));"
        if old_back not in broker_core:
            raise RuntimeError("broker.rs: Backyard block formula not found")
        broker_core = broker_core.replace(old_back, "let total_block = backyard.saturating_mul(2i32.saturating_add(hand_cnt));", 1)
        old_comp = "compound * total_decreased,"
        if old_comp not in broker_core:
            raise RuntimeError("broker.rs: CompoundInterest strength formula not found")
        broker_core = broker_core.replace(old_comp, "compound * ((total_decreased + 1) / 2),", 1)
        BROKER_CORE.write_text(broker_core, encoding="utf-8")

    if preset not in ("baseline", "nerf_top", "nerf_top_mild", "buff_bottom", "combined", "bulk_upg_fix", "user_v1", "user_v2", "user_v3", "v2_baseline", "v2_mild", "v2_firm", "v2_buff_only", "bcc_cost", "bcc_effect", "bcc_hybrid"):
        raise ValueError(f"Unknown preset: {preset}")

    SPECS.write_text(specs, encoding="utf-8")
    PARAMS.write_text(params, encoding="utf-8")
    MOD.write_text(mod, encoding="utf-8")
    print(f"Preset '{preset}' applied successfully.")


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit("Usage: apply_balance_preset.py <preset>")
    apply_preset(sys.argv[1])
