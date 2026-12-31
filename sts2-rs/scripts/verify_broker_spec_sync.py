#!/usr/bin/env python3
"""Verify C# Broker Mod card specs & Japanese localization against Rust specs.rs / broker_pool.rs.

Usage:
  # Refresh snapshot from local C# mod repo:
  python sts2-rs/scripts/verify_broker_spec_sync.py --refresh-snapshot --cs-root C:/Users/cue/codex_private_project/StS2-miko-mod/Broker

  # CI verification (uses committed snapshot JSON):
  python sts2-rs/scripts/verify_broker_spec_sync.py
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SNAPSHOT_PATH = ROOT / "sts2-rs" / "data" / "broker_cs_spec_snapshot.json"
SPECS_RS = ROOT / "sts2-rs" / "crates" / "sts2-content" / "src" / "cards" / "broker" / "specs.rs"
POOL_RS = ROOT / "sts2-rs" / "crates" / "sts2-content" / "src" / "cards" / "broker_pool.rs"

EXCLUDED_CS_FILES = {"BrokerCard.cs", "MultiplayerCards.cs"}

BASE_CLASS_TO_TYPE = {
    "BrokerAttack": "Attack",
    "BrokerSkill": "Skill",
    "BrokerPower": "Power",
    "BrokerCurse": "Curse",
}


def camel_to_scream(name: str) -> str:
    return re.sub(r"(?<!^)(?=[A-Z])", "_", name).upper()


def infer_type_from_base(base_cls: str) -> str | None:
    if "Attack" in base_cls:
        return "Attack"
    if "Skill" in base_cls:
        return "Skill"
    if "Power" in base_cls:
        return "Power"
    if "Curse" in base_cls:
        return "Curse"
    return None


def parse_cs_repo(cs_root: Path) -> dict:
    cards_dir = cs_root / "BrokerCode" / "Cards"
    jpn_path = cs_root / "Broker" / "localization" / "jpn" / "cards.json"
    eng_path = cs_root / "Broker" / "localization" / "eng" / "cards.json"

    jpn_raw = json.loads(jpn_path.read_text(encoding="utf-8"))
    eng_raw = json.loads(eng_path.read_text(encoding="utf-8")) if eng_path.exists() else {}
    jpn_titles = {k[:-6]: v for k, v in jpn_raw.items() if k.endswith(".title")}
    eng_titles = {k[:-6]: v for k, v in eng_raw.items() if k.endswith(".title")}

    cards: dict[str, dict] = {}
    class_re = re.compile(
        r"public\s+(?:sealed\s+)?class\s+(\w+)\s*(?:\(\))?\s*:\s*(\w+)(?:<[^>]+>)?\s*\(([^)]*)\)"
    )
    for cs_file in sorted(cards_dir.glob("*.cs")):
        if cs_file.name in EXCLUDED_CS_FILES:
            continue
        text = cs_file.read_text(encoding="utf-8", errors="ignore")
        matches = list(class_re.finditer(text))
        for idx, m in enumerate(matches):
            cls_name, base_cls, args_str = m.group(1), m.group(2), m.group(3)
            if not base_cls.startswith("Broker"):
                continue
            body_end = matches[idx + 1].start() if idx + 1 < len(matches) else len(text)
            body = text[m.end():body_end]
            args = [a.strip() for a in args_str.split(",") if a.strip()]
            cost = None
            rarity = None
            ctype = infer_type_from_base(base_cls)
            if base_cls == "BrokerCard":
                if len(args) >= 3:
                    cost = int(args[0]) if re.fullmatch(r"-?\d+", args[0]) else None
                    tm = re.search(r"CardType\.(\w+)", args[1])
                    if tm:
                        ctype = tm.group(1)
                    rm = re.search(r"CardRarity\.(\w+)", args[2])
                    if rm:
                        rarity = rm.group(1)
            else:
                if len(args) >= 1 and re.fullmatch(r"-?\d+", args[0]):
                    cost = int(args[0])
                for a in args:
                    rm = re.search(r"CardRarity\.(\w+)", a)
                    if rm:
                        rarity = rm.group(1)
                    tm = re.search(r"CardType\.(\w+)", a)
                    if tm:
                        ctype = tm.group(1)
            if re.search(r"HasEnergyCostX\s*=>\s*true", body):
                cost = -1
            if ctype == "Curse" and cost is None:
                cost = -1

            key = f"BROKER-{camel_to_scream(cls_name)}"
            jpn = jpn_titles.get(key) or jpn_titles.get(camel_to_scream(cls_name)) or ""
            eng = eng_titles.get(key) or eng_titles.get(camel_to_scream(cls_name)) or ""
            cards[cls_name] = {
                "cs_file": cs_file.name,
                "base_class": base_cls,
                "cost": cost,
                "rarity": rarity,
                "card_type": ctype,
                "jpn_title": jpn,
                "eng_title": eng,
            }
        if cs_file.name == "BrokerCurse.cs" and "BrokerCurse" not in cards:
            key = "BROKER-BROKER_CURSE"
            cards["BrokerCurse"] = {
                "cs_file": cs_file.name,
                "base_class": "BrokerCard",
                "cost": -1,
                "rarity": "Curse",
                "card_type": "Curse",
                "jpn_title": jpn_titles.get(key, ""),
                "eng_title": eng_titles.get(key, ""),
            }

    return {
        "schema_version": 1,
        "source": "StS2-miko-mod/Broker",
        "card_count": len(cards),
        "cards": dict(sorted(cards.items())),
    }


def parse_rust_specs(specs_path: Path) -> dict[str, dict]:
    text = specs_path.read_text(encoding="utf-8")
    specs: dict[str, dict] = {}
    for block in text.split("CardSpec {")[1:]:
        id_m = re.search(r"id:\s*CardId::(\w+)", block)
        if not id_m:
            continue
        cid = id_m.group(1)
        cost_m = re.search(r"cost:\s*(-?\d+)", block)
        type_m = re.search(r"card_type:\s*CardType::(\w+)", block)
        rar_m = re.search(r"rarity:\s*CardRarity::(\w+)", block)
        specs[cid] = {
            "cost": int(cost_m.group(1)) if cost_m else None,
            "card_type": type_m.group(1) if type_m else None,
            "rarity": rar_m.group(1) if rar_m else None,
        }
    return specs


def parse_rust_pool(pool_path: Path) -> list[str]:
    text = pool_path.read_text(encoding="utf-8")
    return list(dict.fromkeys(re.findall(r"CardId::(\w+)", text)))


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--refresh-snapshot", action="store_true")
    ap.add_argument("--cs-root", type=str, default=os.environ.get("BROKER_CS_ROOT", ""))
    args = ap.parse_args()

    if args.refresh_snapshot:
        if not args.cs_root:
            print("ERROR: --cs-root is required with --refresh-snapshot", file=sys.stderr)
            return 2
        snap = parse_cs_repo(Path(args.cs_root))
        SNAPSHOT_PATH.parent.mkdir(parents=True, exist_ok=True)
        SNAPSHOT_PATH.write_text(json.dumps(snap, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(f"Refreshed snapshot: {SNAPSHOT_PATH} ({snap['card_count']} cards)")

    if not SNAPSHOT_PATH.exists():
        print(f"ERROR: Snapshot missing: {SNAPSHOT_PATH}", file=sys.stderr)
        return 1

    snap = json.loads(SNAPSHOT_PATH.read_text(encoding="utf-8"))
    cs_cards: dict[str, dict] = snap["cards"]
    rust_specs = parse_rust_specs(SPECS_RS)
    pool_ids = parse_rust_pool(POOL_RS)

    errors: list[str] = []
    warnings: list[str] = []

    for cid in pool_ids:
        if cid not in rust_specs:
            errors.append(f"Pool card missing in specs.rs: {cid}")
        if cid not in cs_cards:
            warnings.append(f"Pool card missing in C# snapshot (check rename/alias): {cid}")
            continue
        cs = cs_cards[cid]
        rs = rust_specs.get(cid, {})
        if cs["cost"] is not None and rs.get("cost") is not None and cs["cost"] != rs["cost"]:
            errors.append(f"Cost mismatch for {cid}: C#={cs['cost']} vs Rust={rs['cost']}")
        if cs["card_type"] and rs.get("card_type") and cs["card_type"] != rs["card_type"]:
            errors.append(f"Type mismatch for {cid}: C#={cs['card_type']} vs Rust={rs['card_type']}")
        if cs["rarity"] and rs.get("rarity") and cs["rarity"] != rs["rarity"]:
            errors.append(f"Rarity mismatch for {cid}: C#={cs['rarity']} vs Rust={rs['rarity']}")
        if not cs.get("jpn_title"):
            warnings.append(f"Missing Japanese title in jpn/cards.json for {cid}")

    checked_specs = 0
    for cid, cs in cs_cards.items():
        if cid not in rust_specs:
            continue
        checked_specs += 1
        rs = rust_specs[cid]
        if cs["cost"] is not None and rs.get("cost") is not None and cs["cost"] != rs["cost"]:
            errors.append(f"Cost mismatch (non-pool) {cid}: C#={cs['cost']} vs Rust={rs['cost']}")
        if cs["card_type"] and rs.get("card_type") and cs["card_type"] != rs["card_type"]:
            errors.append(f"Type mismatch (non-pool) {cid}: C#={cs['card_type']} vs Rust={rs['card_type']}")
        if cs["rarity"] and rs.get("rarity") and cs["rarity"] != rs["rarity"]:
            errors.append(f"Rarity mismatch (non-pool) {cid}: C#={cs['rarity']} vs Rust={rs['rarity']}")

    print(
        f"Spec sync summary: snapshot={len(cs_cards)} cards, rust_specs={len(rust_specs)}, "
        f"pool={len(pool_ids)}, matched_specs={checked_specs}, "
        f"errors={len(errors)}, warnings={len(warnings)}"
    )
    for w in warnings:
        print(f"  WARN: {w}")
    for e in errors:
        print(f"  ERROR: {e}", file=sys.stderr)

    return 1 if errors else 0


if __name__ == "__main__":
    raise SystemExit(main())
