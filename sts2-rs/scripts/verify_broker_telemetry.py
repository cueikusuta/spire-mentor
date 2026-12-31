#!/usr/bin/env python3
"""Pre-training sanity gate for Broker self-play telemetry (tel_*.tsv) and ValueNet trajectories (traj_*.csv).

Fails with non-zero exit code if:
  - Any Act bucket (0, 1, 2) is missing from `first_act` in tel_*.tsv (catches 0/1-based act_index bugs)
  - Any row in traj_*.csv contains NaN/Inf, wrong feature dimension, or Act one-hot sum != 1.0
  - Any Act one-hot bucket f[3..5] has 0 samples in traj_*.csv
"""

from __future__ import annotations

import argparse
import collections
import glob
import math
import sys


def check_telemetry(tel_files: list[str], min_runs: int) -> list[str]:
    errors: list[str] = []
    if not tel_files:
        return ["No tel_*.tsv files found"]

    total_runs = 0
    act_counts = collections.Counter()
    first_act_counts = collections.Counter()
    wins = 0
    for f in tel_files:
        with open(f, encoding="utf-8") as fh:
            for line in fh:
                parts = line.rstrip("\n").split("\t")
                if len(parts) < 6 or parts[0] not in ("0", "1"):
                    continue
                total_runs += 1
                w = int(parts[0])
                a = int(parts[1])
                wins += w
                act_counts[a] += 1
                if a not in (1, 2, 3):
                    errors.append(f"Invalid act_index={a} in {f}")
                for tok in parts[4].split(","):
                    if not tok:
                        continue
                    q = tok.split(":")
                    if len(q) >= 4:
                        first_act_counts[q[3]] += 1

    print(
        f"[telemetry] files={len(tel_files)} runs={total_runs} wins={wins} "
        f"({100.0 * wins / max(1, total_runs):.2f}%) "
        f"acts={dict(sorted(act_counts.items()))} "
        f"first_act={dict(sorted(first_act_counts.items()))}"
    )

    if total_runs < min_runs:
        errors.append(f"Too few runs: {total_runs} < {min_runs}")

    if first_act_counts["0"] < total_runs:
        errors.append(
            f"first_act='0' (Act 1) severely under-populated ({first_act_counts['0']} < {total_runs}); "
            "suspected 0-based/1-based act_index mismatch!"
        )
    if act_counts[2] > 0 and first_act_counts["1"] == 0:
        errors.append("first_act='1' (Act 2) has 0 entries despite Act 2 runs existing")
    if act_counts[3] > 0 and first_act_counts["2"] == 0:
        errors.append("first_act='2' (Act 3) has 0 entries despite Act 3 runs existing")
    unexpected_fa = [k for k in first_act_counts if k not in ("0", "1", "2")]
    if unexpected_fa:
        errors.append(f"Unexpected first_act values: {unexpected_fa}")

    return errors


def check_trajectories(traj_files: list[str], expected_dim: int) -> list[str]:
    errors: list[str] = []
    if not traj_files:
        return ["No traj_*.csv files found"]

    rows = 0
    bad_dim = 0
    bad_nan = 0
    bad_onehot = 0
    act_oh = [0, 0, 0]

    for f in traj_files:
        with open(f, encoding="utf-8") as fh:
            for line in fh:
                s = line.strip()
                if not s or s.startswith("f0") or s.startswith("#"):
                    continue
                parts = s.split(",")
                if len(parts) < expected_dim + 2:
                    bad_dim += 1
                    continue
                try:
                    vals = [float(x) for x in parts[: expected_dim + 2]]
                except ValueError:
                    bad_nan += 1
                    continue
                if any(math.isnan(v) or math.isinf(v) for v in vals):
                    bad_nan += 1
                    continue
                rows += 1
                s_oh = vals[3] + vals[4] + vals[5]
                if abs(s_oh - 1.0) > 1e-3:
                    bad_onehot += 1
                if vals[3] > 0.5:
                    act_oh[0] += 1
                if vals[4] > 0.5:
                    act_oh[1] += 1
                if vals[5] > 0.5:
                    act_oh[2] += 1

    print(
        f"[trajectories] files={len(traj_files)} rows={rows} "
        f"act_onehot(f3,f4,f5)={act_oh} bad_dim={bad_dim} bad_nan={bad_nan} bad_onehot={bad_onehot}"
    )

    if rows == 0:
        errors.append("No valid rows found in traj_*.csv")
    if bad_dim > 0:
        errors.append(f"Found {bad_dim} trajectory rows with wrong feature dimension (expected >= {expected_dim + 2})")
    if bad_nan > 0:
        errors.append(f"Found {bad_nan} trajectory rows with NaN/Inf/unparseable values")
    if bad_onehot > 0:
        errors.append(f"Found {bad_onehot} trajectory rows where f[3]+f[4]+f[5] != 1.0")
    if rows >= 100 and any(c == 0 for c in act_oh):
        errors.append(f"One or more Act one-hot buckets empty in traj_*.csv: {act_oh}")

    return errors


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--tel-glob", required=True, help="Glob for tel_*.tsv files")
    ap.add_argument("--traj-glob", default="", help="Optional glob for traj_*.csv files")
    ap.add_argument("--min-runs", type=int, default=10)
    ap.add_argument("--feat-dim", type=int, default=94)
    args = ap.parse_args()

    tel_files = sorted(glob.glob(args.tel_glob, recursive=True))
    errors = check_telemetry(tel_files, args.min_runs)
    if args.traj_glob:
        traj_files = sorted(glob.glob(args.traj_glob, recursive=True))
        errors.extend(check_trajectories(traj_files, args.feat_dim))

    if errors:
        print("SANITY GATE FAILED:", file=sys.stderr)
        for e in errors:
            print(f"  - {e}", file=sys.stderr)
        return 1

    print("SANITY GATE PASSED.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
