#!/usr/bin/env python3
"""Generate Japanese-labeled Broker ML balance report with Wilson 95% CI, Act-adjusted lift,
counterfactual Pick-vs-Skip WR delta, exploration bias audit, and card synergy pairs.
"""

from __future__ import annotations

import argparse
import collections
import glob
import json
import math
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_SNAPSHOT = ROOT / "sts2-rs" / "data" / "broker_cs_spec_snapshot.json"
STARTERS = {"StrikeBroker", "DefendBroker", "BrokerCurse", "PawnTicket", "Appraisal"}


def wilson_ci(wins: int, n: int, z: float = 1.96) -> tuple[float, float]:
    if n <= 0:
        return (0.0, 0.0)
    p = wins / n
    denom = 1.0 + z * z / n
    center = (p + z * z / (2.0 * n)) / denom
    half = (z / denom) * math.sqrt((p * (1.0 - p) + z * z / (4.0 * n)) / n)
    return (max(0.0, center - half), min(1.0, center + half))


def two_prop_p(w1: int, n1: int, w2: int, n2: int) -> float:
    if n1 <= 0 or n2 <= 0:
        return 1.0
    p1, p2 = w1 / n1, w2 / n2
    p = (w1 + w2) / (n1 + n2)
    se = math.sqrt(max(1e-12, p * (1.0 - p) * (1.0 / n1 + 1.0 / n2)))
    z = abs(p1 - p2) / se
    return math.erfc(z / math.sqrt(2.0))


def load_jpn_map(snapshot_path: Path) -> dict[str, str]:
    if not snapshot_path.exists():
        return {}
    snap = json.loads(snapshot_path.read_text(encoding="utf-8"))
    return {k: v.get("jpn_title", "") for k, v in snap.get("cards", {}).items() if v.get("jpn_title")}


def fmt_name(cid: str, jpn: dict[str, str]) -> str:
    t = jpn.get(cid, "")
    return f"{t} (`{cid}`)" if t else f"`{cid}`"


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tel-glob", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--snapshot", default=str(DEFAULT_SNAPSHOT))
    ap.add_argument("--min-card-n", type=int, default=30)
    ap.add_argument("--min-pair-n", type=int, default=50)
    ap.add_argument("--synergy-tau", type=float, default=0.25)
    args = ap.parse_args()

    jpn = load_jpn_map(Path(args.snapshot))
    tel_files = sorted(glob.glob(args.tel_glob, recursive=True))
    if not tel_files:
        raise SystemExit(f"No telemetry files matched: {args.tel_glob}")

    runs = []
    for f in tel_files:
        with open(f, encoding="utf-8") as fh:
            for line in fh:
                p = line.rstrip("\n").split("\t")
                if len(p) < 6 or p[0] not in ("0", "1"):
                    continue
                won = int(p[0])
                act = int(p[1])
                floor = int(p[2])
                deck_len = int(p[3])
                ever: dict[str, tuple[bool, bool, int]] = {}
                for tok in p[4].split(","):
                    if not tok:
                        continue
                    q = tok.split(":")
                    if len(q) >= 4:
                        ever[q[0]] = (q[1] == "1", q[2] == "1", int(q[3]))
                offered = []
                for tok in p[5].split(","):
                    if not tok:
                        continue
                    q = tok.split(":")
                    if len(q) >= 2:
                        offered.append((q[0], q[1] == "1"))
                runs.append((won, act, floor, deck_len, ever, offered))

    n_runs = len(runs)
    total_wins = sum(r[0] for r in runs)
    base_wr = total_wins / max(1, n_runs)
    act_reach = {a: sum(1 for r in runs if r[1] >= a) for a in (1, 2, 3)}
    act_wr = {
        a: sum(r[0] for r in runs if r[1] >= a) / max(1, act_reach[a]) for a in (1, 2, 3)
    }

    card_own = collections.defaultdict(lambda: [0, 0, 0, 0, 0.0])
    card_off = collections.defaultdict(lambda: [0, 0])
    cf_pick = collections.defaultdict(lambda: [0, 0])
    cf_skip = collections.defaultdict(lambda: [0, 0])

    for won, act, floor, deck_len, ever, offered in runs:
        for cid, (hb, hu, fa) in ever.items():
            st = card_own[cid]
            st[0] += won
            st[1] += 1
            if hu:
                st[2] += won
                st[3] += 1
            act_1based = min(3, max(1, fa + 1))
            st[4] += act_wr[act_1based]
        seen_p, seen_s = set(), set()
        for cid, picked in offered:
            card_off[cid][1] += 1
            if picked:
                card_off[cid][0] += 1
                seen_p.add(cid)
            else:
                seen_s.add(cid)
        for cid in seen_p:
            cf_pick[cid][0] += won
            cf_pick[cid][1] += 1
        for cid in seen_s - seen_p:
            cf_skip[cid][0] += won
            cf_skip[cid][1] += 1

    off_thresh = max(50, int(n_runs * 0.15))
    reward_cards = sorted(
        [cid for cid, (_, off_n) in card_off.items() if off_n >= off_thresh],
        key=lambda c: (-card_own[c][0] / max(1, card_own[c][1]), -card_own[c][1]),
    )

    # Act3-conditioned 2x2 Log-Odds Interaction + Empirical Bayes Shrinkage + PMI (Broker reward cards only)
    reward_set = set(reward_cards)
    act3_runs = [(won, [c for c in ever if c in reward_set]) for won, act, _, _, ever, _ in runs if act >= 3]
    n3 = len(act3_runs)
    w3 = sum(won for won, _ in act3_runs)
    a3_own = collections.defaultdict(lambda: [0, 0])
    a3_pair = collections.defaultdict(lambda: [0, 0])
    for won, cids in act3_runs:
        cids_sorted = sorted(cids)
        for ci in cids_sorted:
            a3_own[ci][0] += won
            a3_own[ci][1] += 1
        for i in range(len(cids_sorted)):
            ci = cids_sorted[i]
            for j in range(i + 1, len(cids_sorted)):
                a3_pair[(ci, cids_sorted[j])][0] += won
                a3_pair[(ci, cids_sorted[j])][1] += 1

    eff_min_pair_n = max(args.min_pair_n, 100 if n_runs >= 20000 else 50)
    per_card_min_n = max(30, eff_min_pair_n // 2)
    tau2 = args.synergy_tau * args.synergy_tau

    def _lo_var(w: int, n: int) -> tuple[float, float]:
        a_c = w + 0.5
        b_c = (n - w) + 0.5
        return math.log(a_c / b_c), (1.0 / a_c + 1.0 / b_c)

    pairs = []
    card_partners: dict[str, list[tuple[float, float, float, float, int, float, str]]] = collections.defaultdict(list)
    for (a, b), (w11, n11) in a3_pair.items():
        if n11 < per_card_min_n:
            continue
        wa_tot, na_tot = a3_own[a]
        wb_tot, nb_tot = a3_own[b]
        w10, n10 = wa_tot - w11, na_tot - n11
        w01, n01 = wb_tot - w11, nb_tot - n11
        w00, n00 = w3 - w11 - w10 - w01, n3 - n11 - n10 - n01
        if min(n10, n01, n00) < 10:
            continue
        lo11, v11 = _lo_var(w11, n11)
        lo10, v10 = _lo_var(w10, n10)
        lo01, v01 = _lo_var(w01, n01)
        lo00, v00 = _lo_var(w00, n00)
        delta = lo11 - lo10 - lo01 + lo00
        var_d = v11 + v10 + v01 + v00
        se = math.sqrt(var_d)
        z_val = delta / max(1e-9, se)
        eb_delta = delta * (tau2 / (tau2 + var_d))
        exp_lo = lo10 + lo01 - lo00
        exp_wr = 1.0 / (1.0 + math.exp(-max(-20.0, min(20.0, exp_lo))))
        obs_wr = w11 / n11
        diff_pt = (obs_wr - exp_wr) * 100.0
        pmi = math.log2(max(1e-12, (n11 * n3) / max(1, na_tot * nb_tot)))
        card_partners[a].append((eb_delta, z_val, diff_pt, obs_wr, n11, pmi, b))
        card_partners[b].append((eb_delta, z_val, diff_pt, obs_wr, n11, pmi, a))
        if n11 >= eff_min_pair_n:
            pairs.append((eb_delta, z_val, diff_pt, pmi, n11, obs_wr, exp_wr, a, b))

    syn_top = sorted(pairs, key=lambda x: (-x[0], -x[1]))[:30]
    anti_top = sorted(pairs, key=lambda x: (x[0], x[1]))[:20]

    lines = [
        f"# Broker Mod ML 統計・バランス分析レポート（N = {n_runs:,} ラン）",
        "",
        "## 1. 全体成績と Act 基準勝率",
        f"- **全体勝率**: **{base_wr * 100:.2f}%**（{total_wins} / {n_runs:,}）",
        f"- **Act 到達率 / 到達時勝率**: "
        f"Act 1: 100.0% ({act_wr[1]*100:.1f}%) / "
        f"Act 2: {act_reach[2]/n_runs*100:.1f}% ({act_wr[2]*100:.1f}%) / "
        f"Act 3: {act_reach[3]/n_runs*100:.1f}% ({act_wr[3]*100:.1f}%)",
        f"- **最終Act内平均フロア**: {sum(r[2] for r in runs)/n_runs:.2f}"
        f"（推定累積フロア: {sum((max(1, r[1]) - 1) * 17 + r[2] for r in runs)/n_runs:.2f}）"
        f" / **平均最終デッキ枚数**: {sum(r[3] for r in runs)/n_runs:.2f}",
        "",
        "## 2. Broker 報酬カード統計（Act 補正リフト・反実仮想 Pick vs Skip・95% Wilson CI）",
        "| カード | 保有 n | 勝率 (95% CI) | Act補正リフト | Pick−Skip差 (p) | 強化勝率 (n) | ピック率 |",
        "|---|---:|---:|---:|---:|---:|---:|",
    ]

    low_pick = []
    high_pick = []
    for cid in reward_cards:
        w, n, uw, un, exp_sum = card_own[cid]
        wr = w / max(1, n)
        lo, hi = wilson_ci(w, n)
        act_lift = (wr - exp_sum / max(1, n)) * 100.0
        pw, pn = cf_pick[cid]
        sw, sn = cf_skip[cid]
        cf_delta = (pw / max(1, pn) - sw / max(1, sn)) * 100.0 if pn > 0 and sn > 0 else 0.0
        cf_p = two_prop_p(pw, pn, sw, sn) if pn > 0 and sn > 0 else 1.0
        pick_n, off_n = card_off[cid]
        pick_rate = pick_n / max(1, off_n) * 100.0
        if pick_rate < 3.0:
            low_pick.append((pick_rate, n, wr * 100.0, cid))
        elif pick_rate > 75.0:
            high_pick.append((pick_rate, n, wr * 100.0, cid))
        upg_s = f"{uw/un*100:.1f}% ({un})" if un > 0 else "-"
        lines.append(
            f"| {fmt_name(cid, jpn)} | {n} | {wr*100:.1f}% ({lo*100:.1f}–{hi*100:.1f}%) | "
            f"{act_lift:+.1f}pt | {cf_delta:+.1f}pt ({cf_p:.3f}) | {upg_s} | {pick_rate:.1f}% |"
        )

    lines += [
        "",
        "## 3. 探索バイアス監査（極端なピック率のカード）",
        f"- **極低ピック率（< 3.0%・{len(low_pick)} 枚）**: "
        + (", ".join(f"{fmt_name(c, jpn)} {pr:.1f}% (WR {wr:.1f}%, n={n})" for pr, n, wr, c in sorted(low_pick)) or "なし"),
        f"- **極高ピック率（> 75.0%・{len(high_pick)} 枚）**: "
        + (", ".join(f"{fmt_name(c, jpn)} {pr:.1f}% (WR {wr:.1f}%, n={n})" for pr, n, wr, c in sorted(high_pick, reverse=True)) or "なし"),
        "",
        f"## 4. 純シナジー上位 30 ペア（Broker報酬カード・Act3条件付き 2×2 Log-Odds EB, n >= {eff_min_pair_n}, tau={args.synergy_tau}）",
        "| ペア (A + B) | Act3 n | 実測WR | 期待WR | 交互作用差 | EB交互作用 | z値 | PMI |",
        "|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for eb_delta, z_val, diff_pt, pmi, n11, obs_wr, exp_wr, a, b in syn_top:
        lines.append(
            f"| {fmt_name(a, jpn)} ＋ {fmt_name(b, jpn)} | {n11} | {obs_wr*100:.1f}% | "
            f"{exp_wr*100:.1f}% | {diff_pt:+.1f}pt | {eb_delta:+.3f} | {z_val:+.2f} | {pmi:+.2f} |"
        )

    lines += [
        "",
        f"## 5. 純逆シナジー上位 20 ペア（Broker報酬カード・Act3条件付き 2×2 Log-Odds EB, n >= {eff_min_pair_n}）",
        "| ペア (A + B) | Act3 n | 実測WR | 期待WR | 交互作用差 | EB交互作用 | z値 | PMI |",
        "|---|---:|---:|---:|---:|---:|---:|---:|",
    ]
    for eb_delta, z_val, diff_pt, pmi, n11, obs_wr, exp_wr, a, b in anti_top:
        lines.append(
            f"| {fmt_name(a, jpn)} ＋ {fmt_name(b, jpn)} | {n11} | {obs_wr*100:.1f}% | "
            f"{exp_wr*100:.1f}% | {diff_pt:+.1f}pt | {eb_delta:+.3f} | {z_val:+.2f} | {pmi:+.2f} |"
        )

    lines += [
        "",
        f"## 6. 各カードの最強純シナジー相方（全体勝率の低い順・コンボ救済判定用, Act3 n >= {per_card_min_n}）",
        "| カード | 全体WR (n) | 最強相方 #1 (EB / Act3 WR / 差 / z / n) | 最強相方 #2 (EB / Act3 WR / 差 / z / n) |",
        "|---|---:|---|---|",
    ]
    for cid in sorted(reward_cards, key=lambda c: (card_own[c][0] / max(1, card_own[c][1]), -card_own[c][1])):
        ow, on = card_own[cid][0], card_own[cid][1]
        owr = ow / max(1, on) * 100.0
        top_p = sorted(card_partners.get(cid, []), key=lambda x: (-x[0], -x[1]))[:2]
        cols = []
        for idx in range(2):
            if idx < len(top_p):
                eb_d, zv, dpt, owr3, pn3, _pmi, partner = top_p[idx]
                cols.append(f"{fmt_name(partner, jpn)} ({eb_d:+.3f} / {owr3*100:.1f}% / {dpt:+.1f}pt / z={zv:+.2f} / n={pn3})")
            else:
                cols.append("—")
        lines.append(f"| {fmt_name(cid, jpn)} | {owr:.1f}% ({on}) | {cols[0]} | {cols[1]} |")

    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"Wrote Japanese analysis report ({len(reward_cards)} reward cards) -> {out_path}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
