#!/usr/bin/env python3
"""Merge shard CSVs produced by .github/workflows/broker-balance-matrix.yml.

Supports exact additive merging of per-card stats and all-pair Act1-filtered
synergy stats (95% LCB/UCB, best partners, synergy breadth, anti-synergies,
pick rate, multi-copy delta, and Japanese report generation).
"""
import csv
import glob
import math
import os
import sys
from collections import defaultdict

# Latest v1.5.2 Japanese card metadata: card_id -> (jp_name, rarity, axis)
CARD_META = {
    "Extravaganza": ("大盤振る舞い", "R", "訳アリ品"),
    "SpecialOrder": ("特注便", "R", "訳アリ品・保留"),
    "NightFlight": ("夜逃げ", "R", "ツケ"),
    "FireSale": ("値上げ", "R", "汎用"),
    "JunkStorm": ("ガラクタ嵐", "R", "訳アリ品"),
    "GrandMerchant": ("豪商化", "R", "汎用"),
    "CompoundInterest": ("複利", "U", "ツケ"),
    "PreOpen": ("プレオープン", "R", "汎用"),
    "MoneyLaundering": ("資金洗浄", "R", "訳アリ品"),
    "HiddenLedger": ("裏帳簿", "U", "ツケ"),
    "MassCollection": ("ツケのツケ", "U", "ツケ"),
    "FlipOver": ("裏返し", "R", "廃棄"),
    "Tsukumogami": ("付喪神", "R", "訳アリ品"),
    "Backyard": ("バックヤード", "R", "在庫過多"),
    "BargainBlitz": ("大安売り", "U", "訳アリ品"),
    "Imitation": ("イミテーション", "R", "汎用"),
    "ClosedToday": ("クリスタルシールド", "R", "耐久"),
    "MarginTrading": ("鉄の金庫", "U", "汎用"),
    "CurseBurst": ("カースバースト", "R", "廃棄"),
    "AllIn": ("オールイン", "R", "ツケ"),
    "RustyFlurry": ("フレイル", "U", "耐久"),
    "LastShot": ("ラストショット", "R", "耐久"),
    "Stocktaking": ("棚卸し", "U", "廃棄"),
    "NightParade": ("百鬼夜行", "R", "耐久"),
    "OnARoll": ("絶好調", "R", "汎用"),
    "VipTreatment": ("VIP待遇", "R", "汎用"),
    "JointLiability": ("連帯責任", "U", "ツケ"),
    "PawnRedemption": ("磁石", "U", "廃棄"),
    "ClearanceSale": ("大掃除", "U", "廃棄"),
    "Deposit": ("デポジット", "U", "ツケ"),
    "TrickBox": ("からくり箱", "U", "訳アリ品・耐久"),
    "UnlimitedTab": ("ツケ放題", "R", "ツケ"),
    "HushMoney": ("口止め料", "U", "ツケ"),
    "ReturnToSender": ("一括回収", "R", "廃棄"),
    "RipOff": ("ラッパ銃", "U", "廃棄"),
    "CashAdvance": ("設備投資", "R", "ツケ"),
    "ReturnStock": ("出戻り", "U", "廃棄"),
    "BlackDeal": ("闇取引", "C", "訳アリ品"),
    "StockSort": ("断捨離", "C", "廃棄"),
    "StopLoss": ("損切り", "C", "廃棄"),
    "EarlyRepayment": ("繰上返済", "C", "ツケ"),
    "WriteOff": ("大鉈", "U", "ツケ"),
    "Sorting": ("仕分け", "U", "廃棄"),
    "Patchwork": ("呪いの斧", "U", "廃棄"),
    "CurseReturn": ("しっぺ返し", "U", "廃棄"),
    "TripleLoan": ("三叉槍", "U", "ツケ"),
    "Layaway": ("取り置き", "C", "耐久"),
    "BulkPurchase": ("つるはし", "U", "汎用"),
    "GuardSlash": ("ガードスラッシュ", "C", "汎用"),
    "LoanStrike": ("ローンストライク", "C", "ツケ"),
    "WardOff": ("厄落とし", "C", "廃棄"),
    "MasterRepair": ("オイル缶", "U", "耐久"),
    "Shakedown": ("バール", "C", "訳アリ品"),
    "BreakageInsurance": ("プレミア", "U", "汎用"),
    "SupplyRoute": ("裏ルート", "U", "訳アリ品"),
    "Safety": ("盾代わり", "C", "訳アリ品"),
    "HaggleDown": ("へそくり", "U", "汎用"),
    "SawBlade": ("ソーブレード", "C", "耐久"),
    "Restock": ("リストック", "C", "汎用"),
    "CashOut": ("キャッシュアウト", "C", "耐久"),
    "DoubleContract": ("二重契約", "R", "ツケ"),
    "GlassKnife": ("グラスナイフ", "C", "耐久"),
    "ScatterShot": ("ばら撒き", "R", "ツケ"),
    "QuickRush": ("クイックラッシュ", "C", "汎用"),
    "Installment": ("分割払い", "C", "ツケ"),
    "MassSeizure": ("差し押さえ", "C", "ツケ"),
    "Connoisseur": ("目利き", "U", "訳アリ品"),
    "PolishUp": ("研ぎ直し", "C", "美品"),
    "CashIn": ("リサイクル", "U", "廃棄"),
    "Futures": ("先物買い", "U", "保留"),
    "SwingBell": ("スイングベル", "C", "耐久"),
    "Overflow": ("オーバーフロー", "U", "在庫過多"),
    "KeepStrike": ("キープストライク", "C", "保留"),
    "MasterBlade": ("名刀", "U", "耐久・美品"),
    "ChainOfCurses": ("数珠つなぎ", "U", "廃棄"),
    "SilkVeil": ("シルクベール", "U", "耐久"),
    "Replica": ("レプリカ", "U", "訳アリ品"),
    "RoughHandling": ("オーバードライブ", "U", "耐久"),
    "DoubleDown": ("ダブルアップ", "R", "耐久"),
    "ExtraTab": ("皮算用", "U", "ツケ"),
}


def axis_tokens(axis: str) -> set:
    return {tok.strip() for tok in axis.split("・") if tok.strip() and tok.strip() != "汎用"}


def shares_axis(cid_a: str, cid_b: str) -> bool:
    ax_a = axis_tokens(CARD_META.get(cid_a, (cid_a, "?", "汎用"))[2])
    ax_b = axis_tokens(CARD_META.get(cid_b, (cid_b, "?", "汎用"))[2])
    return bool(ax_a and ax_b and (ax_a & ax_b))


def jp_name(cid: str) -> str:
    return CARD_META.get(cid, (cid, "?", "汎用"))[0]


def classify_role(shrunk_lift: float, a1_win: float, base_a1_win: float, syn_cnt: int, top3_lcb: float, act1_pct: float, base_act1: float) -> str:
    if shrunk_lift >= 12.0 or a1_win >= base_a1_win + 6.0:
        return "万能主力"
    if syn_cnt >= 4 and top3_lcb >= 0.15:
        return "コンボ核"
    if syn_cnt >= 1 and top3_lcb >= 0.05 and shrunk_lift < 8.5:
        return "軸専用パーツ"
    if shrunk_lift < 5.0 and a1_win < base_a1_win and syn_cnt <= 1:
        return "要見直し"
    if act1_pct >= base_act1 + 8.0 and a1_win < base_a1_win:
        return "序盤つなぎ"
    return "標準"


def double_center_pairs(raw_pairs: list, iters: int = 15) -> dict:
    """Weighted iterative row/col centering to remove per-card survival bias."""
    if not raw_pairs:
        return {}
    alpha = defaultdict(float)
    adj = defaultdict(list)
    for rec in raw_pairs:
        a, b, val, w = rec["card_a"], rec["card_b"], rec["excess_score"], rec["a1_co_n"]
        adj[a].append((b, val, w))
        adj[b].append((a, val, w))
    for _ in range(iters):
        new_a = {}
        for c, lst in adj.items():
            wsum = sum(w for _, _, w in lst)
            if wsum <= 0:
                new_a[c] = 0.0
                continue
            rsum = sum((v - alpha[o]) * w for o, v, w in lst)
            new_a[c] = rsum / wsum
        mean_a = sum(new_a.values()) / max(1, len(new_a))
        for c in new_a:
            alpha[c] = new_a[c] - mean_a
    res = {}
    vals = [r["excess_score"] - alpha[r["card_a"]] - alpha[r["card_b"]] for r in raw_pairs]
    gmean = sum(vals) / max(1, len(vals))
    for r, v in zip(raw_pairs, vals):
        res[(r["card_a"], r["card_b"])] = v - gmean
    return res


def main() -> None:
    if len(sys.argv) < 3:
        print("usage: merge_broker_balance.py <shards_dir> <out_dir>", file=sys.stderr)
        sys.exit(2)
    shards_dir, out_dir = sys.argv[1], sys.argv[2]
    os.makedirs(out_dir, exist_ok=True)

    card_files = sorted(glob.glob(os.path.join(shards_dir, "**", "card_balance.csv"), recursive=True))
    syn_files = sorted(glob.glob(os.path.join(shards_dir, "**", "synergy_pairs.csv"), recursive=True))
    sum_files = sorted(glob.glob(os.path.join(shards_dir, "**", "run_summary.csv"), recursive=True))
    arch_files = sorted(glob.glob(os.path.join(shards_dir, "**", "archetype_summary.csv"), recursive=True))

    if not card_files:
        print(f"ERROR: no card_balance.csv found under {shards_dir}", file=sys.stderr)
        sys.exit(1)

    # 1. Merge run_summary.csv
    tot_n = tot_ok = tot_act1 = tot_act2 = tot_wins = tot_deck = tot_relics = 0
    tot_score_sum = 0.0
    for sf in sum_files:
        with open(sf, newline="", encoding="utf-8") as f:
            for row in csv.DictReader(f):
                tot_n += int(row["n"])
                tot_ok += int(row["ok"])
                tot_act1 += int(row["act1"])
                tot_act2 += int(row["act2"])
                tot_wins += int(row["wins"])
                tot_score_sum += float(row["score_sum"])
                tot_deck += int(row["deck_sum"])
                tot_relics += int(row["relic_sum"])

    base_score = tot_score_sum / max(tot_n, 1)
    base_act1 = 100.0 * tot_act1 / max(tot_n, 1)
    base_act2 = 100.0 * tot_act2 / max(tot_n, 1)
    base_win = 100.0 * tot_wins / max(tot_n, 1)
    base_a1_win = 100.0 * tot_wins / max(tot_act1, 1)

    with open(os.path.join(out_dir, "run_summary_merged.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["shards", "n", "ok", "act1_pct", "act2_pct", "win_pct", "a1_win_pct", "avg_score", "avg_deck", "avg_relics"])
        w.writerow([
            len(card_files), tot_n, tot_ok,
            f"{base_act1:.2f}", f"{base_act2:.2f}", f"{base_win:.2f}", f"{base_a1_win:.2f}",
            f"{base_score:.3f}", f"{tot_deck / max(tot_n, 1):.2f}", f"{tot_relics / max(tot_n, 1):.2f}",
        ])

    # 2. Merge archetype_summary.csv
    arch_agg = defaultdict(lambda: {"n": 0, "act1": 0, "act2": 0, "wins": 0, "score_sum": 0.0})
    for af in arch_files:
        with open(af, newline="", encoding="utf-8") as f:
            for row in csv.DictReader(f):
                a = arch_agg[row["archetype"]]
                n = int(row["n"])
                a["n"] += n
                if "act1" in row and row["act1"] != "":
                    a["act1"] += int(row["act1"])
                    a["act2"] += int(row["act2"])
                    a["wins"] += int(row["wins"])
                    a["score_sum"] += float(row["score_sum"])
                else:
                    a["act1"] += round(float(row.get("act1_pct", 0.0)) * n / 100.0)
                    a["act2"] += round(float(row.get("act2_pct", 0.0)) * n / 100.0)
                    a["wins"] += round(float(row.get("win_pct", 0.0)) * n / 100.0)
                    a["score_sum"] += float(row.get("avg_score", base_score)) * n

    if arch_agg:
        with open(os.path.join(out_dir, "archetype_summary_merged.csv"), "w", newline="", encoding="utf-8") as f:
            w = csv.writer(f)
            w.writerow(["archetype", "n", "share_pct", "act1_pct", "act2_pct", "win_pct", "avg_score"])
            for k, v in sorted(arch_agg.items(), key=lambda kv: -kv[1]["n"]):
                n = max(v["n"], 1)
                w.writerow([
                    k, v["n"], f"{100.0 * v['n'] / max(tot_n, 1):.2f}",
                    f"{100.0 * v['act1'] / n:.2f}", f"{100.0 * v['act2'] / n:.2f}",
                    f"{100.0 * v['wins'] / n:.2f}", f"{v['score_sum'] / n:.3f}",
                ])

    # 3. Merge card_balance.csv
    cards = defaultdict(lambda: {
        "n": 0, "act1": 0, "act2": 0, "wins": 0, "score_sum": 0.0, "score_sq_sum": 0.0,
        "a1_wins": 0, "a1_score_sum": 0.0, "a1_score_sq_sum": 0.0,
        "base_n": 0, "base_score_sum": 0.0, "upg_n": 0, "upg_score_sum": 0.0,
        "single_n": 0, "single_wins": 0, "single_score_sum": 0.0,
        "multi_n": 0, "multi_wins": 0, "multi_score_sum": 0.0,
        "offered_n": 0, "picked_n": 0,
        "legacy_raw_w": 0.0, "legacy_act1_w": 0.0, "legacy_act2_w": 0.0, "legacy_win_w": 0.0, "legacy_ug_w": 0.0, "legacy_ug_n": 0,
    })
    has_rich_card_stats = False
    for cf in card_files:
        with open(cf, newline="", encoding="utf-8") as f:
            reader = csv.DictReader(f)
            fnames = set(reader.fieldnames or [])
            rich = "score_sum" in fnames and "a1_score_sum" in fnames
            if rich:
                has_rich_card_stats = True
            for row in reader:
                cid = row["card_id"]
                c = cards[cid]
                n = int(row["n"])
                c["n"] += n
                c["base_n"] += int(row["base_n"])
                c["upg_n"] += int(row["upg_n"])
                if rich:
                    c["act1"] += int(row["act1"])
                    c["act2"] += int(row["act2"])
                    c["wins"] += int(row["wins"])
                    c["score_sum"] += float(row["score_sum"])
                    c["score_sq_sum"] += float(row["score_sq_sum"])
                    c["a1_wins"] += int(row["a1_wins"])
                    c["a1_score_sum"] += float(row["a1_score_sum"])
                    c["a1_score_sq_sum"] += float(row["a1_score_sq_sum"])
                    c["base_score_sum"] += float(row["base_score_sum"])
                    c["upg_score_sum"] += float(row["upg_score_sum"])
                    c["single_n"] += int(row["single_n"])
                    c["single_wins"] += int(row["single_wins"])
                    c["single_score_sum"] += float(row["single_score_sum"])
                    c["multi_n"] += int(row["multi_n"])
                    c["multi_wins"] += int(row["multi_wins"])
                    c["multi_score_sum"] += float(row["multi_score_sum"])
                    c["offered_n"] += int(row["offered_n"])
                    c["picked_n"] += int(row["picked_n"])
                else:
                    c["legacy_raw_w"] += float(row["raw_lift"]) * n
                    c["legacy_act1_w"] += float(row["act1_pct"]) * n
                    c["legacy_act2_w"] += float(row["act2_pct"]) * n
                    c["legacy_win_w"] += float(row["win_pct"]) * n
                    un = int(row["upg_n"])
                    if un > 0:
                        c["legacy_ug_w"] += float(row["upg_delta"]) * un
                        c["legacy_ug_n"] += un

    if has_rich_card_stats:
        a1_sc_vals = [c["a1_score_sum"] / c["act1"] for c in cards.values() if c["act1"] > 0]
        base_a1_score = sum(a1_sc_vals) / max(len(a1_sc_vals), 1)
    else:
        base_a1_score = base_score

    card_a1_mean = {}
    card_a1_win_rate = {}
    for cid, c in cards.items():
        if has_rich_card_stats and c["act1"] > 0:
            card_a1_mean[cid] = c["a1_score_sum"] / c["act1"]
            card_a1_win_rate[cid] = c["a1_wins"] / c["act1"]
        else:
            card_a1_mean[cid] = base_a1_score
            card_a1_win_rate[cid] = base_a1_win / 100.0

    # 4. Merge synergy_pairs.csv (exact additive across shards)
    pairs = defaultdict(lambda: {
        "co_n": 0, "co_wins": 0, "co_score_sum": 0.0, "co_score_sq_sum": 0.0,
        "a1_co_n": 0, "a1_co_wins": 0, "a1_co_score_sum": 0.0, "a1_co_score_sq_sum": 0.0,
        "legacy_ex_w": 0.0,
    })
    has_rich_pairs = False
    for pf in syn_files:
        with open(pf, newline="", encoding="utf-8") as f:
            reader = csv.DictReader(f)
            fnames = set(reader.fieldnames or [])
            rich = "a1_co_n" in fnames and "a1_co_score_sum" in fnames
            if rich:
                has_rich_pairs = True
            for row in reader:
                a, b = sorted((row["card_a"], row["card_b"]))
                p = pairs[(a, b)]
                cnt = int(row["co_count"])
                p["co_n"] += cnt
                if rich:
                    p["co_wins"] += int(row["co_wins"])
                    p["co_score_sum"] += float(row["co_score_sum"])
                    p["co_score_sq_sum"] += float(row["co_score_sq_sum"])
                    p["a1_co_n"] += int(row["a1_co_n"])
                    p["a1_co_wins"] += int(row["a1_co_wins"])
                    p["a1_co_score_sum"] += float(row["a1_co_score_sum"])
                    p["a1_co_score_sq_sum"] += float(row["a1_co_score_sq_sum"])
                else:
                    p["legacy_ex_w"] += float(row["excess_lift"]) * cnt

    min_co_partner = max(30, min(200, int(tot_act1 * 0.005)))
    pair_metrics = []
    per_card_partners = defaultdict(list)

    for (a, b), p in pairs.items():
        if has_rich_pairs:
            n1 = p["a1_co_n"]
            if n1 < 10:
                continue
            mean_ab = p["a1_co_score_sum"] / n1
            var_ab = max(0.0, (p["a1_co_score_sq_sum"] / n1) - mean_ab * mean_ab)
            se_ab = math.sqrt(var_ab / n1)
            exp_ab = base_a1_score + (card_a1_mean[a] - base_a1_score) + (card_a1_mean[b] - base_a1_score)
            excess = mean_ab - exp_ab
            lcb = excess - 1.96 * se_ab
            ucb = excess + 1.96 * se_ab
            a1_win_pct = 100.0 * p["a1_co_wins"] / n1
            exp_win = (base_a1_win / 100.0) + (card_a1_win_rate[a] - base_a1_win / 100.0) + (card_a1_win_rate[b] - base_a1_win / 100.0)
            win_excess_pp = 100.0 * ((p["a1_co_wins"] / n1) - exp_win)
            na = max(1, cards[a]["n"])
            nb = max(1, cards[b]["n"])
            pmi = math.log(((p["co_n"] / max(1, tot_n)) / ((na / max(1, tot_n)) * (nb / max(1, tot_n)))) + 1e-12)
            rec = {
                "card_a": a, "card_b": b,
                "jp_a": jp_name(a), "jp_b": jp_name(b),
                "co_n": p["co_n"], "a1_co_n": n1,
                "excess_score": excess, "se_ab": se_ab,
                "synergy_lcb": lcb, "synergy_ucb": ucb,
                "a1_win_pct": a1_win_pct, "win_excess_pp": win_excess_pp,
                "pmi": pmi,
            }
            if n1 >= 20:
                pair_metrics.append(rec)
        else:
            cnt = p["co_n"]
            if cnt < 10:
                continue
            ex = p["legacy_ex_w"] / cnt
            pair_metrics.append({
                "card_a": a, "card_b": b,
                "jp_a": jp_name(a), "jp_b": jp_name(b),
                "co_n": cnt, "a1_co_n": 0,
                "excess_score": ex, "se_ab": 0.0,
                "synergy_lcb": ex, "synergy_ucb": ex,
                "a1_win_pct": 0.0, "win_excess_pp": 0.0,
                "pmi": 0.0,
            })

    if has_rich_pairs:
        dc_map = double_center_pairs([r for r in pair_metrics if r["a1_co_n"] >= min_co_partner])
        for r in pair_metrics:
            k = (r["card_a"], r["card_b"])
            if k in dc_map:
                dc_ex = dc_map[k]
                r["dc_excess"] = dc_ex
                r["synergy_lcb"] = dc_ex - 1.96 * r["se_ab"]
                r["synergy_ucb"] = dc_ex + 1.96 * r["se_ab"]
            else:
                r["dc_excess"] = r["excess_score"]
            if r["a1_co_n"] >= min_co_partner:
                a, b = r["card_a"], r["card_b"]
                per_card_partners[a].append((b, r["synergy_lcb"], r["synergy_ucb"], r["dc_excess"], r["a1_co_n"], r["a1_win_pct"], r["pmi"]))
                per_card_partners[b].append((a, r["synergy_lcb"], r["synergy_ucb"], r["dc_excess"], r["a1_co_n"], r["a1_win_pct"], r["pmi"]))

    pair_metrics.sort(key=lambda r: -r["synergy_lcb"])
    with open(os.path.join(out_dir, "synergy_pairs_merged.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["card_a", "jp_a", "card_b", "jp_b", "co_count", "a1_co_n", "excess_score", "synergy_lcb", "synergy_ucb", "a1_win_pct", "win_excess_pp"])
        for r in pair_metrics:
            w.writerow([
                r["card_a"], r["jp_a"], r["card_b"], r["jp_b"],
                r["co_n"], r["a1_co_n"],
                f"{r['excess_score']:.3f}", f"{r['synergy_lcb']:.3f}", f"{r['synergy_ucb']:.3f}",
                f"{r['a1_win_pct']:.2f}", f"{r['win_excess_pp']:.2f}",
            ])

    # 5. Build merged 80-card table
    card_out = []
    for cid, c in cards.items():
        n = c["n"]
        meta_jp, meta_rar, meta_ax = CARD_META.get(cid, (cid, "?", "汎用"))
        if has_rich_card_stats:
            mean_sc = c["score_sum"] / n if n > 0 else base_score
            raw_lift = mean_sc - base_score
            shrunk_lift = raw_lift * (n / (n + 8.0))
            act1_pct = 100.0 * c["act1"] / n if n > 0 else 0.0
            act2_pct = 100.0 * c["act2"] / n if n > 0 else 0.0
            win_pct = 100.0 * c["wins"] / n if n > 0 else 0.0
            a1_win_pct = 100.0 * c["a1_wins"] / c["act1"] if c["act1"] > 0 else 0.0
            ug_delta = (c["upg_score_sum"] / c["upg_n"]) - (c["base_score_sum"] / c["base_n"]) if c["upg_n"] > 0 and c["base_n"] > 0 else 0.0
            pick_rate = 100.0 * c["picked_n"] / c["offered_n"] if c["offered_n"] > 0 else 0.0
            multi_delta = (
                (c["multi_score_sum"] / c["multi_n"]) - (c["single_score_sum"] / c["single_n"])
                if c["multi_n"] >= 10 and c["single_n"] >= 10 else 0.0
            )
        else:
            raw_lift = c["legacy_raw_w"] / n if n > 0 else 0.0
            shrunk_lift = raw_lift * (n / (n + 8.0))
            act1_pct = c["legacy_act1_w"] / n if n > 0 else 0.0
            act2_pct = c["legacy_act2_w"] / n if n > 0 else 0.0
            win_pct = c["legacy_win_w"] / n if n > 0 else 0.0
            a1_win_pct = 100.0 * win_pct / act1_pct if act1_pct > 0 else 0.0
            ug_delta = c["legacy_ug_w"] / c["legacy_ug_n"] if c["legacy_ug_n"] > 0 else 0.0
            pick_rate = 0.0
            multi_delta = 0.0

        raw_plist = per_card_partners.get(cid, [])
        # Royal partner (PMI with win-rate filter >= card's own Act1-cleared win rate)
        pmi_good = [x for x in raw_plist if x[5] >= a1_win_pct]
        pmi_src = pmi_good if pmi_good else raw_plist
        pmi_sorted = sorted(pmi_src, key=lambda x: -x[6])
        royal_name = jp_name(pmi_sorted[0][0]) if pmi_sorted else "-"
        royal_win = pmi_sorted[0][5] if pmi_sorted else 0.0

        plist = sorted(raw_plist, key=lambda x: -x[1])
        bp1_name = jp_name(plist[0][0]) if len(plist) >= 1 else "-"
        bp1_lcb = plist[0][1] if len(plist) >= 1 else 0.0
        bp1_n = plist[0][4] if len(plist) >= 1 else 0
        bp2_name = jp_name(plist[1][0]) if len(plist) >= 2 else "-"
        bp2_lcb = plist[1][1] if len(plist) >= 2 else 0.0
        syn_pos = [x for x in plist if x[1] > 0.0]
        syn_cnt = len(syn_pos)
        top3 = plist[:3]
        top3_avg_lcb = sum(x[1] for x in top3) / len(top3) if top3 else 0.0
        anti = sorted([x for x in plist if x[2] < 0.0], key=lambda x: x[2])
        anti_cnt = len(anti)
        worst_name = jp_name(anti[0][0]) if anti else "-"
        worst_ucb = anti[0][2] if anti else 0.0
        in_ax = sum(1 for x in syn_pos if shares_axis(cid, x[0]))
        out_ax = syn_cnt - in_ax
        role = classify_role(shrunk_lift, a1_win_pct, base_a1_win, syn_cnt, top3_avg_lcb, act1_pct, base_act1)

        card_out.append({
            "card_id": cid, "jp_name": meta_jp, "rarity": meta_rar, "axis": meta_ax,
            "n": n, "shrunk_lift": shrunk_lift, "raw_lift": raw_lift,
            "act1_pct": act1_pct, "act2_pct": act2_pct, "win_pct": win_pct, "a1_win_pct": a1_win_pct,
            "pick_rate_pct": pick_rate, "offered_n": c["offered_n"],
            "base_n": c["base_n"], "upg_n": c["upg_n"], "upg_delta": ug_delta,
            "multi_n": c["multi_n"], "multi_copy_delta": multi_delta,
            "royal_partner": royal_name, "royal_partner_win": royal_win,
            "best_partner_1": bp1_name, "best_partner_1_lcb": bp1_lcb, "best_partner_1_n": bp1_n,
            "best_partner_2": bp2_name, "best_partner_2_lcb": bp2_lcb,
            "synergy_count": syn_cnt, "top3_avg_lcb": top3_avg_lcb,
            "anti_synergy_count": anti_cnt, "worst_partner": worst_name, "worst_partner_ucb": worst_ucb,
            "in_axis_syn": in_ax, "out_axis_syn": out_ax, "role_label": role,
        })

    card_out.sort(key=lambda r: -r["shrunk_lift"])

    csv_cols = [
        "rank", "card_id", "jp_name", "rarity", "axis", "n", "shrunk_lift", "raw_lift",
        "act1_pct", "act2_pct", "win_pct", "a1_win_pct", "pick_rate_pct", "offered_n",
        "base_n", "upg_n", "upg_delta", "multi_n", "multi_copy_delta",
        "best_partner_1", "best_partner_1_lcb", "best_partner_1_n",
        "best_partner_2", "best_partner_2_lcb",
        "synergy_count", "top3_avg_lcb", "anti_synergy_count", "worst_partner", "worst_partner_ucb",
        "in_axis_syn", "out_axis_syn", "role_label",
    ]
    with open(os.path.join(out_dir, "card_balance_merged.csv"), "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(csv_cols)
        for idx, r in enumerate(card_out, 1):
            w.writerow([
                idx, r["card_id"], r["jp_name"], r["rarity"], r["axis"],
                r["n"], f"{r['shrunk_lift']:.3f}", f"{r['raw_lift']:.3f}",
                f"{r['act1_pct']:.2f}", f"{r['act2_pct']:.2f}", f"{r['win_pct']:.2f}", f"{r['a1_win_pct']:.2f}",
                f"{r['pick_rate_pct']:.2f}", r["offered_n"],
                r["base_n"], r["upg_n"], f"{r['upg_delta']:.3f}", r["multi_n"], f"{r['multi_copy_delta']:.3f}",
                r["best_partner_1"], f"{r['best_partner_1_lcb']:.3f}", r["best_partner_1_n"],
                r["best_partner_2"], f"{r['best_partner_2_lcb']:.3f}",
                r["synergy_count"], f"{r['top3_avg_lcb']:.3f}", r["anti_synergy_count"],
                r["worst_partner"], f"{r['worst_partner_ucb']:.3f}",
                r["in_axis_syn"], r["out_axis_syn"], r["role_label"],
            ])

    # 6. Write Japanese Markdown report
    md_lines = [
        f"## Broker 全80枚カード統計レポート（{len(card_files)}シャード・計{tot_n:,}ラン）",
        f"- **全体平均**: Act1 `{base_act1:.2f}%` | Act2 `{base_act2:.2f}%` | Win `{base_win:.2f}%` | Act1突破後勝率 `{base_a1_win:.2f}%` | 平均スコア `{base_score:.2f}`",
        f"- **相棒・シナジー集計条件**: Act1突破ラン限定・共起数 `>= {min_co_partner}`・王道相棒=共起PMI(勝率フィルタ付)・超過相棒/シナジー数/反シナジー=二重中心スコア95%LCB/UCB基準",
        "",
        "| 順位 | カード名 | レア | 軸 | 採用数 | ピック率 | リフト | 勝率 | Act1後勝率 | UG価値 | 複数枚差 | 王道相棒 (勝率) | 超過相棒 (補正LCB) | シナジー数(内/外) | 反シナジー | 役割 |",
        "|---:|---|---|---|---:|---:|---:|---:|---:|---:|---:|---|---|---:|---:|---|",
    ]
    for idx, r in enumerate(card_out, 1):
        rp = f"{r['royal_partner']} ({r['royal_partner_win']:.1f}%)" if r["royal_partner"] != "-" else "-"
        p1 = f"{r['best_partner_1']} ({r['best_partner_1_lcb']:+.2f})" if r["best_partner_1"] != "-" else "-"
        syn_str = f"{r['synergy_count']} ({r['in_axis_syn']}/{r['out_axis_syn']})"
        md_lines.append(
            f"| {idx} | {r['jp_name']} | {r['rarity']} | {r['axis']} | {r['n']:,} | {r['pick_rate_pct']:.1f}% "
            f"| {r['shrunk_lift']:+.2f} | {r['win_pct']:.2f}% | {r['a1_win_pct']:.2f}% "
            f"| {r['upg_delta']:+.2f} | {r['multi_copy_delta']:+.2f} | {rp} | {p1} | {syn_str} | {r['anti_synergy_count']} | {r['role_label']} |"
        )
    md_text = "\n".join(md_lines) + "\n"
    with open(os.path.join(out_dir, "card_balance_jp.md"), "w", encoding="utf-8") as f:
        f.write(md_text)

    print(f"### Merged Broker Balance ({len(card_files)} shards, {tot_n:,} runs)")
    print(f"- **Act1**: {base_act1:.2f}% | **Act2**: {base_act2:.2f}% | **Win**: {base_win:.2f}% | **Win|Act1**: {base_a1_win:.2f}% | **Avg Score**: {base_score:.2f}")
    print(f"- **Partner min_co**: {min_co_partner} | **Merged synergy pairs**: {len(pair_metrics)}")


if __name__ == "__main__":
    main()
