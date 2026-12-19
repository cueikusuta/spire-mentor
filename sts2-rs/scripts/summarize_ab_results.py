import csv
import re
import sys
from pathlib import Path

ORDER = ["baseline", "nerf_top", "nerf_top_mild", "buff_bottom", "combined", "bulk_upg_fix"]
JP_NAME = {
    "Extravaganza": "大盤振る舞い",
    "SpecialOrder": "特注便",
    "NightFlight": "夜逃げ",
    "Backyard": "バックヤード",
    "FireSale": "値上げ",
    "PreOpen": "プレオープン",
    "BulkPurchase": "つるはし",
    "Deposit": "デポジット",
    "Replica": "レプリカ",
    "MasterRepair": "オイル缶",
    "Restock": "リストック",
    "MasterBlade": "名刀",
}
FOCUS = list(JP_NAME.keys())


def parse_summary(log_path: Path):
    text = log_path.read_text(encoding="utf-8", errors="replace") if log_path.exists() else ""
    out = {}
    # Match baseline/eval summary line from broker_balance
    m = re.search(
        r"Act1[=:\s]+([\d.]+)%.*?Act2[=:\s]+([\d.]+)%.*?Win[=:\s]+([\d.]+)%.*?score[=:\s]+([\d.]+)",
        text, re.I,
    )
    if m:
        out["act1"] = float(m.group(1))
        out["act2"] = float(m.group(2))
        out["win"] = float(m.group(3))
        out["score"] = float(m.group(4))
    m_deck = re.search(r"deck[=:\s]+([\d.]+)", text, re.I)
    if m_deck:
        out["deck"] = float(m_deck.group(1))
    m_rel = re.search(r"relics?[=:\s]+([\d.]+)", text, re.I)
    if m_rel:
        out["relics"] = float(m_rel.group(1))
    return out


def parse_bench(log_path: Path):
    text = log_path.read_text(encoding="utf-8", errors="replace") if log_path.exists() else ""
    out = {}
    m = re.search(
        r"Act1[=:\s]+([\d.]+)%.*?Act2[=:\s]+([\d.]+)%.*?Win[=:\s]+([\d.]+)%.*?score[=:\s]+([\d.]+)",
        text, re.I,
    )
    if m:
        out["act1"] = float(m.group(1))
        out["act2"] = float(m.group(2))
        out["win"] = float(m.group(3))
        out["score"] = float(m.group(4))
    return out


def parse_cards(csv_path: Path):
    cards = {}
    if not csv_path.exists():
        return cards
    with csv_path.open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            cards[row["card_id"]] = row
    return cards


def main():
    in_dir = Path(sys.argv[1])
    out_dir = Path(sys.argv[2])
    out_dir.mkdir(parents=True, exist_ok=True)

    results = {}
    for p in ORDER:
        pdir = in_dir / f"broker-ab-{p}"
        if not pdir.exists():
            continue
        results[p] = {
            "eval": parse_summary(pdir / "eval.log"),
            "bench": parse_bench(pdir / "bench.log"),
            "cards": parse_cards(pdir / "card_balance.csv"),
        }

    base = results.get("baseline", {})
    lines = []
    lines.append("# Broker Mod バランス調整パターン A/B 比較結果")
    lines.append("")
    lines.append("## 1. 全体指標比較（ML探索評価 `eps=0.20, sims=30`）")
    lines.append("| プリセット | Act1% | Act2% | Win% | ΔWin | Score | ΔScore | Deck | Relics |")
    lines.append("| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |")
    bw = base.get("eval", {}).get("win")
    bs = base.get("eval", {}).get("score")
    for p in ORDER:
        if p not in results:
            continue
        ev = results[p]["eval"]
        w = ev.get("win")
        sc = ev.get("score")
        dw = f"{w - bw:+.2f}%" if (w is not None and bw is not None) else "-"
        ds = f"{sc - bs:+.2f}" if (sc is not None and bs is not None) else "-"
        lines.append(
            f"| {p} | {ev.get('act1', 0):.1f}% | {ev.get('act2', 0):.1f}% | "
            f"{ev.get('win', 0):.2f}% | {dw} | {ev.get('score', 0):.2f} | {ds} | "
            f"{ev.get('deck', 0):.1f} | {ev.get('relics', 0):.1f} |"
        )

    lines.append("")
    lines.append("## 2. 純AIベンチマーク比較（`eps=0.0, sims=100, n=64`）")
    lines.append("| プリセット | Act1% | Act2% | Win% | ΔWin | Score | ΔScore |")
    lines.append("| :--- | ---: | ---: | ---: | ---: | ---: | ---: |")
    bbw = base.get("bench", {}).get("win")
    bbs = base.get("bench", {}).get("score")
    for p in ORDER:
        if p not in results:
            continue
        bn = results[p]["bench"]
        if not bn:
            lines.append(f"| {p} | - | - | - | - | - | - |")
            continue
        w = bn.get("win")
        sc = bn.get("score")
        dw = f"{w - bbw:+.2f}%" if (w is not None and bbw is not None) else "-"
        ds = f"{sc - bbs:+.2f}" if (sc is not None and bbs is not None) else "-"
        lines.append(
            f"| {p} | {bn.get('act1', 0):.1f}% | {bn.get('act2', 0):.1f}% | "
            f"{bn.get('win', 0):.2f}% | {dw} | {bn.get('score', 0):.2f} | {ds} |"
        )

    lines.append("")
    lines.append("## 3. 対象カード `shrunk_lift` 変化（カッコ内: Win%）")
    header = "| カード名 (ID) | " + " | ".join(p for p in ORDER if p in results) + " |"
    sep = "| :--- | " + " | ".join("---:" for p in ORDER if p in results) + " |"
    lines.append(header)
    lines.append(sep)
    for cid in FOCUS:
        vals = []
        for p in ORDER:
            if p not in results:
                continue
            r = results[p]["cards"].get(cid)
            if r:
                vals.append(f"{float(r['shrunk_lift']):+.2f} ({float(r['win_pct']):.1f}%)")
            else:
                vals.append("-")
        lines.append(f"| {JP_NAME[cid]} ({cid}) | " + " | ".join(vals) + " |")

    report = "\n".join(lines) + "\n"
    (out_dir / "ab_summary.md").write_text(report, encoding="utf-8")
    print(report)


if __name__ == "__main__":
    main()
