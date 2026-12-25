import csv
import math
import re
import sys
from pathlib import Path

V2_ORDER = ["v2_baseline", "v2_mild", "v2_firm", "v2_buff_only"]
LEGACY_ORDER = ["baseline", "nerf_top", "nerf_top_mild", "buff_bottom", "combined", "bulk_upg_fix"]

ADJUSTED_CARDS = [
    ("Extravaganza", "大盤振る舞い", "Nerf"),
    ("SpecialOrder", "特注便", "Nerf"),
    ("NightFlight", "夜逃げ", "Nerf"),
    ("JunkStorm", "ガラクタ嵐", "Nerf"),
    ("MassCollection", "ツケのツケ", "Nerf(firm)"),
    ("DoubleDown", "ダブルアップ", "Buff"),
    ("ExtraTab", "皮算用", "Buff"),
    ("Replica", "レプリカ", "Buff"),
    ("ScatterShot", "ばら撒き", "Buff"),
    ("KeepStrike", "キープストライク", "Buff"),
    ("Restock", "リストック", "Buff"),
]

DEPTH_WATCH_CARDS = [
    ("WriteOff", "大鉈", "深さ依存"),
    ("StopLoss", "損切り", "深さ依存"),
    ("WardOff", "厄落とし", "深さ依存"),
    ("DoubleContract", "二重契約", "低ピック"),
    ("CashIn", "リサイクル", "低ピック"),
    ("HaggleDown", "へそくり", "低ピック"),
    ("GrandMerchant", "豪商化", "低ピック強"),
    ("VipTreatment", "VIP待遇", "低ピック強"),
]


def norm_cdf(z: float) -> float:
    return 0.5 * (1.0 + math.erf(z / math.sqrt(2.0)))


def two_sided_p_from_z(z: float) -> float:
    return max(0.0, min(1.0, 2.0 * (1.0 - norm_cdf(abs(z)))))


def fmt_p(p: float) -> str:
    if p < 0.001:
        return "<0.001 ***"
    if p < 0.01:
        return f"{p:.3f} **"
    if p < 0.05:
        return f"{p:.3f} *"
    return f"{p:.3f}"


def parse_per_run(csv_path: Path):
    rows = {}
    if not csv_path.exists():
        return rows
    with csv_path.open(encoding="utf-8") as f:
        for r in csv.DictReader(f):
            rows[int(r["seed"])] = {
                "ok": int(r["ok"]),
                "act1": int(r["act1"]),
                "act2": int(r["act2"]),
                "won": int(r["won"]),
                "score": float(r["score"]),
            }
    return rows


def parse_run_summary(csv_path: Path):
    if not csv_path.exists():
        return {}
    with csv_path.open(encoding="utf-8") as f:
        for r in csv.DictReader(f):
            n = max(1, int(r["n"]))
            return {
                "n": int(r["n"]),
                "ok": int(r["ok"]),
                "act1": 100.0 * int(r["act1"]) / n,
                "act2": 100.0 * int(r["act2"]) / n,
                "win": 100.0 * int(r["wins"]) / n,
                "score": float(r["score_sum"]) / n,
                "deck": int(r["deck_sum"]) / n,
                "relics": int(r["relic_sum"]) / n,
            }
    return {}


def parse_cards(csv_path: Path):
    cards = {}
    if not csv_path.exists():
        return cards
    with csv_path.open(encoding="utf-8") as f:
        for row in csv.DictReader(f):
            cards[row["card_id"]] = row
    return cards


def paired_score_test(base_runs, var_runs):
    seeds = sorted(set(base_runs.keys()) & set(var_runs.keys()))
    n = len(seeds)
    if n < 2:
        return 0, 0.0, 0.0, 1.0
    diffs = [var_runs[s]["score"] - base_runs[s]["score"] for s in seeds]
    mean = sum(diffs) / n
    var = sum((d - mean) ** 2 for d in diffs) / (n - 1)
    se = math.sqrt(var / n) if var > 0 else 0.0
    z = (mean / se) if se > 0 else 0.0
    return n, mean, se, two_sided_p_from_z(z)


def paired_mcnemar(base_runs, var_runs, key: str):
    seeds = sorted(set(base_runs.keys()) & set(var_runs.keys()))
    n = len(seeds)
    if n == 0:
        return 0, 0.0, 0, 0, 1.0
    gained = 0
    lost = 0
    for s in seeds:
        b = base_runs[s][key]
        v = var_runs[s][key]
        if v > b:
            gained += 1
        elif v < b:
            lost += 1
    delta_pct = 100.0 * (gained - lost) / n
    disc = gained + lost
    if disc == 0:
        return n, 0.0, 0, 0, 1.0
    z = (abs(gained - lost) - 1.0) / math.sqrt(disc) if abs(gained - lost) > 1 else 0.0
    return n, delta_pct, gained, lost, two_sided_p_from_z(z)


def two_prop_p(k1, n1, k2, n2):
    if n1 <= 0 or n2 <= 0:
        return 1.0
    p1 = k1 / n1
    p2 = k2 / n2
    p = (k1 + k2) / (n1 + n2)
    se = math.sqrt(max(1e-12, p * (1.0 - p) * (1.0 / n1 + 1.0 / n2)))
    return two_sided_p_from_z((p2 - p1) / se)


def card_metrics(row):
    if not row:
        return None
    n = int(row.get("n", 0))
    off = int(row.get("offered_n", 0))
    pick_n = int(row.get("picked_n", 0))
    a1_n = int(row.get("a1_n", 0))
    a1_w = int(row.get("a1_win", 0))
    win_n = int(row.get("wins", 0))
    score_sum = float(row.get("score_sum", 0.0))
    return {
        "n": n,
        "off": off,
        "pick_n": pick_n,
        "pick_pct": (100.0 * pick_n / off) if off > 0 else 0.0,
        "a1_n": a1_n,
        "a1_w": a1_w,
        "a1_win_pct": (100.0 * a1_w / a1_n) if a1_n > 0 else 0.0,
        "win_pct": (100.0 * win_n / n) if n > 0 else 0.0,
        "avg_score": (score_sum / n) if n > 0 else 0.0,
    }


def main():
    in_dir = Path(sys.argv[1])
    out_dir = Path(sys.argv[2])
    out_dir.mkdir(parents=True, exist_ok=True)

    order = V2_ORDER if (in_dir / "broker-ab-v2_baseline").exists() else LEGACY_ORDER
    base_name = order[0]

    results = {}
    for p in order:
        pdir = in_dir / f"broker-ab-{p}"
        if not pdir.exists():
            continue
        results[p] = {
            "summary": parse_run_summary(pdir / "run_summary.csv"),
            "per_run": parse_per_run(pdir / "per_run.csv"),
            "cards": parse_cards(pdir / "card_balance.csv"),
        }

    base = results.get(base_name, {})
    base_runs = base.get("per_run", {})
    base_cards = base.get("cards", {})

    lines = []
    lines.append("# Broker バランス調整パターン 対応ありA/B検証レポート")
    lines.append("")
    lines.append("## 1. 全体指標（同一シード対応あり検定 vs ベースライン）")
    lines.append("| プリセット | N | Act1% | Act2% | Win% | ΔWin (勝増/勝減, McNemar p) | Score | ΔScore ± 95%CI (対応ありt p) |")
    lines.append("| :--- | ---: | ---: | ---: | ---: | :--- | ---: | :--- |")

    for p in order:
        if p not in results:
            continue
        sm = results[p]["summary"]
        pr = results[p]["per_run"]
        if p == base_name:
            win_cell = "基準"
            sc_cell = "基準"
        else:
            _, dw, g, l, pw = paired_mcnemar(base_runs, pr, "won")
            _, ds, se, ps = paired_score_test(base_runs, pr)
            win_cell = f"{dw:+.2f}% (+{g}/-{l}, p={fmt_p(pw)})"
            sc_cell = f"{ds:+.2f} ± {1.96*se:.2f} (p={fmt_p(ps)})"
        lines.append(
            f"| {p} | {sm.get('n', 0):,} | {sm.get('act1', 0):.2f}% | {sm.get('act2', 0):.2f}% | "
            f"{sm.get('win', 0):.2f}% | {win_cell} | {sm.get('score', 0):.2f} | {sc_cell} |"
        )

    def render_card_section(title, card_list):
        lines.append("")
        lines.append(f"## {title}")
        hdr = "| カード | 区分 | " + " | ".join(f"{p} (pick / A1勝率 / avgSc)" for p in order if p in results) + " |"
        sep = "| :--- | :--- | " + " | ".join(":---" for p in order if p in results) + " |"
        lines.append(hdr)
        lines.append(sep)
        for cid, jp, tag in card_list:
            bm = card_metrics(base_cards.get(cid))
            cells = []
            for p in order:
                if p not in results:
                    continue
                cm = card_metrics(results[p]["cards"].get(cid))
                if not cm:
                    cells.append("-")
                    continue
                if p == base_name or not bm:
                    cells.append(f"{cm['pick_pct']:.1f}% / {cm['a1_win_pct']:.1f}% (n={cm['n']}) / {cm['avg_score']:.1f}")
                else:
                    dp = cm["pick_pct"] - bm["pick_pct"]
                    dw = cm["a1_win_pct"] - bm["a1_win_pct"]
                    pw = two_prop_p(bm["a1_w"], bm["a1_n"], cm["a1_w"], cm["a1_n"])
                    star = "*" if pw < 0.05 else ""
                    cells.append(f"{cm['pick_pct']:.1f}%({dp:+.1f}) / {cm['a1_win_pct']:.1f}%({dw:+.1f}{star}) / {cm['avg_score']:.1f}")
            lines.append(f"| {jp} | {tag} | " + " | ".join(cells) + " |")

    render_card_section("2. 調整対象カードの変化（11枚）", ADJUSTED_CARDS)
    render_card_section("3. 深さ依存・低ピック経過観察カード（8枚）", DEPTH_WATCH_CARDS)

    md = "\n".join(lines) + "\n"
    (out_dir / "ab_summary.md").write_text(md, encoding="utf-8")
    print(md)


if __name__ == "__main__":
    main()
