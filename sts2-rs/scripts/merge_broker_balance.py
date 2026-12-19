#!/usr/bin/env python3
"""Merge shard CSVs produced by .github/workflows/broker-balance-matrix.yml."""
import csv
import glob
import os
import sys
from collections import defaultdict


def main() -> None:
    if len(sys.argv) < 3:
        print("usage: merge_broker_balance.py <shards_dir> <out_dir>", file=sys.stderr)
        sys.exit(1)

    shards_dir, out_dir = sys.argv[1], sys.argv[2]
    os.makedirs(out_dir, exist_ok=True)

    card_files = sorted(glob.glob(os.path.join(shards_dir, "**", "card_balance.csv"), recursive=True))
    syn_files = sorted(glob.glob(os.path.join(shards_dir, "**", "synergy_pairs.csv"), recursive=True))
    sum_files = sorted(glob.glob(os.path.join(shards_dir, "**", "run_summary.csv"), recursive=True))
    arch_files = sorted(glob.glob(os.path.join(shards_dir, "**", "archetype_summary.csv"), recursive=True))
    if not card_files:
        print(f"No card_balance.csv found under {shards_dir}", file=sys.stderr)
        sys.exit(1)

    tot_n = tot_ok = tot_a1 = tot_a2 = tot_w = tot_deck = tot_rel = 0
    tot_sc = 0.0
    for path in sum_files:
        with open(path, encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                tot_n += int(row["n"])
                tot_ok += int(row["ok"])
                tot_a1 += int(row["act1"])
                tot_a2 += int(row["act2"])
                tot_w += int(row["wins"])
                tot_sc += float(row["score_sum"])
                tot_deck += int(row["deck_sum"])
                tot_rel += int(row["relic_sum"])
    if tot_n > 0:
        with open(os.path.join(out_dir, "run_summary_merged.csv"), "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f)
            w.writerow(["n", "ok", "act1_pct", "act2_pct", "win_pct", "avg_score", "avg_deck", "avg_relics"])
            w.writerow([tot_n, tot_ok, f"{100*tot_a1/tot_n:.3f}", f"{100*tot_a2/tot_n:.3f}", f"{100*tot_w/tot_n:.3f}", f"{tot_sc/tot_n:.4f}", f"{tot_deck/tot_n:.2f}", f"{tot_rel/tot_n:.2f}"])
        print(f"=== OVERALL ({tot_n:,} runs, ok={tot_ok:,}) ===")
        print(f"Act1={100*tot_a1/tot_n:.2f}% | Act2={100*tot_a2/tot_n:.2f}% | Win={100*tot_w/tot_n:.2f}% | Score={tot_sc/tot_n:.2f} | Deck={tot_deck/tot_n:.1f} | Relics={tot_rel/tot_n:.1f}")

    arch = defaultdict(lambda: [0, 0, 0, 0, 0.0])
    for path in arch_files:
        with open(path, encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                a = arch[row["archetype"]]
                a[0] += int(row["n"])
                a[1] += int(row["act1"])
                a[2] += int(row["act2"])
                a[3] += int(row["wins"])
                a[4] += float(row["score_sum"])
    if arch and tot_n > 0:
        with open(os.path.join(out_dir, "archetype_summary_merged.csv"), "w", encoding="utf-8", newline="") as f:
            w = csv.writer(f)
            w.writerow(["archetype", "n", "adoption_pct", "act1_pct", "act2_pct", "win_pct", "avg_score"])
            for k in sorted(arch.keys()):
                n, a1, a2, wn, sc = arch[k]
                if n > 0:
                    w.writerow([k, n, f"{100*n/tot_n:.2f}", f"{100*a1/n:.2f}", f"{100*a2/n:.2f}", f"{100*wn/n:.2f}", f"{sc/n:.2f}"])
                    print(f"  {k:<22} n={n:7,} ({100*n/tot_n:5.1f}%) | Act1={100*a1/n:5.1f}% Act2={100*a2/n:5.1f}% Win={100*wn/n:5.2f}% score={sc/n:5.2f}")

    cards = defaultdict(
        lambda: {
            "n": 0,
            "raw_w": 0.0,
            "shrunk_w": 0.0,
            "act1_w": 0.0,
            "act2_w": 0.0,
            "win_w": 0.0,
            "base_n": 0,
            "upg_n": 0,
            "upg_delta_w": 0.0,
        }
    )
    for path in card_files:
        with open(path, encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                cid = row["card_id"]
                n = int(row["n"])
                if n <= 0:
                    continue
                c = cards[cid]
                c["n"] += n
                c["raw_w"] += float(row["raw_lift"]) * n
                c["shrunk_w"] += float(row["shrunk_lift"]) * n
                c["act1_w"] += float(row["act1_pct"]) * n
                c["act2_w"] += float(row["act2_pct"]) * n
                c["win_w"] += float(row["win_pct"]) * n
                bn = int(row["base_n"])
                un = int(row["upg_n"])
                c["base_n"] += bn
                c["upg_n"] += un
                c["upg_delta_w"] += float(row["upg_delta"]) * min(bn, un)

    merged_cards_path = os.path.join(out_dir, "card_balance_merged.csv")
    rows = []
    for cid, c in cards.items():
        n = c["n"]
        min_bu = min(c["base_n"], c["upg_n"])
        rows.append(
            {
                "card_id": cid,
                "n": n,
                "shrunk_lift": c["shrunk_w"] / n,
                "raw_lift": c["raw_w"] / n,
                "act1_pct": c["act1_w"] / n,
                "act2_pct": c["act2_w"] / n,
                "win_pct": c["win_w"] / n,
                "base_n": c["base_n"],
                "upg_n": c["upg_n"],
                "upg_delta": (c["upg_delta_w"] / min_bu) if min_bu > 0 else 0.0,
            }
        )
    rows.sort(key=lambda r: r["shrunk_lift"], reverse=True)

    with open(merged_cards_path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["card_id", "n", "shrunk_lift", "raw_lift", "act1_pct", "act2_pct", "win_pct", "base_n", "upg_n", "upg_delta"])
        for r in rows:
            w.writerow(
                [
                    r["card_id"],
                    r["n"],
                    f"{r['shrunk_lift']:.4f}",
                    f"{r['raw_lift']:.4f}",
                    f"{r['act1_pct']:.2f}",
                    f"{r['act2_pct']:.2f}",
                    f"{r['win_pct']:.2f}",
                    r["base_n"],
                    r["upg_n"],
                    f"{r['upg_delta']:.4f}",
                ]
            )

    syns = defaultdict(lambda: {"co_count": 0, "excess_w": 0.0})
    for path in syn_files:
        with open(path, encoding="utf-8", newline="") as f:
            for row in csv.DictReader(f):
                key = (row["card_a"], row["card_b"])
                cnt = int(row["co_count"])
                if cnt <= 0:
                    continue
                s = syns[key]
                s["co_count"] += cnt
                s["excess_w"] += float(row["excess_lift"]) * cnt

    merged_syn_path = os.path.join(out_dir, "synergy_pairs_merged.csv")
    syn_rows = sorted(
        [(a, b, s["co_count"], s["excess_w"] / s["co_count"]) for (a, b), s in syns.items()],
        key=lambda x: x[3],
        reverse=True,
    )
    with open(merged_syn_path, "w", encoding="utf-8", newline="") as f:
        w = csv.writer(f)
        w.writerow(["card_a", "card_b", "co_count", "excess_lift"])
        for a, b, cnt, ex in syn_rows:
            w.writerow([a, b, cnt, f"{ex:.4f}"])

    min_row = min(rows, key=lambda r: r["n"])
    max_row = max(rows, key=lambda r: r["n"])
    print(f"Merged {len(card_files)} shards -> {len(rows)} cards")
    print(f"Coverage: min_n={min_row['n']} ({min_row['card_id']}), max_n={max_row['n']} ({max_row['card_id']})")
    print("Top 5:", ", ".join(f"{r['card_id']}({r['shrunk_lift']:+.2f})" for r in rows[:5]))
    print("Bottom 5:", ", ".join(f"{r['card_id']}({r['shrunk_lift']:+.2f})" for r in rows[-5:]))


if __name__ == "__main__":
    main()