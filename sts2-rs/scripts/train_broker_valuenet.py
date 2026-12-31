#!/usr/bin/env python3
"""Train BrokerValueNet (auto d_in -> 192 -> 96 -> 2 MLP) from shard trajectory CSVs and export VN1 weights."""
import argparse
import glob
import math
from pathlib import Path
import numpy as np
import torch
import torch.nn as nn
from torch.utils.data import TensorDataset, DataLoader


class BrokerValueNet(nn.Module):
    def __init__(self, d_in: int = 94, d_h1: int = 192, d_h2: int = 96):
        super().__init__()
        self.d_in, self.d_h1, self.d_h2 = d_in, d_h1, d_h2
        self.fc1 = nn.Linear(d_in, d_h1)
        self.fc2 = nn.Linear(d_h1, d_h2)
        self.fc3 = nn.Linear(d_h2, 2)
        self.drop = nn.Dropout(0.10)

    def forward(self, x):
        h1 = self.drop(torch.relu(self.fc1(x)))
        h2 = self.drop(torch.relu(self.fc2(h1)))
        return self.fc3(h2)


def export_vn1(model: BrokerValueNet, out_path: Path) -> None:
    model.eval()
    parts = [f"VN1 {model.d_in} {model.d_h1} {model.d_h2} 2"]
    for t in [
        model.fc1.weight.detach().cpu().numpy().ravel(),
        model.fc1.bias.detach().cpu().numpy().ravel(),
        model.fc2.weight.detach().cpu().numpy().ravel(),
        model.fc2.bias.detach().cpu().numpy().ravel(),
        model.fc3.weight.detach().cpu().numpy().ravel(),
        model.fc3.bias.detach().cpu().numpy().ravel(),
    ]:
        parts.append(" ".join(f"{float(v):.6f}" for v in t))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text("\n".join(parts) + "\n", encoding="utf-8")


def compute_calibration(probs: torch.Tensor, targets: torch.Tensor, n_bins: int = 10) -> tuple[float, float]:
    """Return (brier_score, ece_10bin) for binary win probability predictions."""
    p = probs.detach().cpu().numpy()
    y = targets.detach().cpu().numpy()
    brier = float(np.mean((p - y) ** 2)) if len(p) > 0 else 0.0
    ece = 0.0
    n = len(p)
    if n > 0:
        for b in range(n_bins):
            lo = b / n_bins
            hi = (b + 1) / n_bins
            mask = (p >= lo) & (p <= hi if b == n_bins - 1 else p < hi)
            cnt = int(np.sum(mask))
            if cnt > 0:
                ece += (cnt / n) * abs(float(np.mean(p[mask])) - float(np.mean(y[mask])))
    return brier, ece


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--traj-glob", required=True, help="Glob for trajectory CSV files")
    ap.add_argument("--out", required=True, help="Output VN1 weights file path")
    ap.add_argument("--epochs", type=int, default=30)
    ap.add_argument("--batch-size", type=int, default=1024)
    ap.add_argument("--lr", type=float, default=1.5e-3)
    ap.add_argument("--patience", type=int, default=12)
    ap.add_argument("--seed", type=int, default=42)
    args = ap.parse_args()

    torch.manual_seed(args.seed)
    np.random.seed(args.seed)

    files = sorted(glob.glob(args.traj_glob, recursive=True))
    if not files:
        raise SystemExit(f"No trajectory files matched: {args.traj_glob}")

    arrays = []
    n_cols = None
    for fp in files:
        p = Path(fp)
        if p.stat().st_size == 0:
            continue
        first_line = ""
        with p.open("r", encoding="utf-8") as fh:
            for ln in fh:
                if ln.strip():
                    first_line = ln.strip()
                    break
        if not first_line:
            continue
        file_cols = len(first_line.split(","))
        if file_cols < 12:
            continue
        if n_cols is None:
            n_cols = file_cols
        elif file_cols != n_cols:
            continue
        raw = p.read_text(encoding="utf-8").replace("\n", ",")
        flat = np.fromstring(raw, sep=",", dtype=np.float32)
        if flat.size >= n_cols and flat.size % n_cols == 0:
            arrays.append(flat.reshape(-1, n_cols))
        else:
            arr = np.loadtxt(fp, delimiter=",", dtype=np.float32)
            if arr.ndim == 1:
                arr = arr[None, :]
            if arr.shape[1] == n_cols:
                arrays.append(arr)
    if not arrays or n_cols is None:
        raise SystemExit("No valid trajectory rows loaded.")

    d_in = n_cols - 2
    rng = np.random.default_rng(args.seed)
    # Split validation by shard file (not row-level) to prevent same-run floor leakage
    # across train/val, which inflates val_acc and selects overfitted checkpoints.
    if len(arrays) >= 2:
        shard_order = rng.permutation(len(arrays))
        n_val_shards = max(1, int(round(0.10 * len(arrays))))
        val_data = np.concatenate([arrays[i] for i in shard_order[:n_val_shards]], axis=0)
        tr_data = np.concatenate([arrays[i] for i in shard_order[n_val_shards:]], axis=0)
        tr_data = tr_data[rng.permutation(len(tr_data))]
        X_tr, yw_tr, yp_tr = tr_data[:, :d_in], tr_data[:, d_in], tr_data[:, d_in + 1]
        X_va, yw_va, yp_va = val_data[:, :d_in], val_data[:, d_in], val_data[:, d_in + 1]
        data = np.concatenate([tr_data, val_data], axis=0)
        y_win = data[:, d_in]
        y_prog = data[:, d_in + 1]
    else:
        # Single-file fallback: contiguous tail block split to minimize cross-run leakage.
        data = arrays[0]
        n_val = max(1, int(0.10 * len(data)))
        tr_data = data[:-n_val]
        val_data = data[-n_val:]
        tr_data = tr_data[rng.permutation(len(tr_data))]
        X_tr, yw_tr, yp_tr = tr_data[:, :d_in], tr_data[:, d_in], tr_data[:, d_in + 1]
        X_va, yw_va, yp_va = val_data[:, :d_in], val_data[:, d_in], val_data[:, d_in + 1]
        y_win = data[:, d_in]
        y_prog = data[:, d_in + 1]

    print(
        f"Loaded {len(data)} samples from {len(files)} file(s) "
        f"(train={len(X_tr)}, val={len(X_va)}, win_rate={y_win.mean()*100:.2f}%, mean_prog={y_prog.mean()*100:.2f})"
    )

    X_tr_t = torch.from_numpy(X_tr)
    yw_tr_t = torch.from_numpy(yw_tr)
    yp_tr_t = torch.from_numpy(yp_tr)
    X_va_t = torch.from_numpy(X_va)
    yw_va_t = torch.from_numpy(yw_va)
    yp_va_t = torch.from_numpy(yp_va)

    model = BrokerValueNet(d_in=d_in)
    opt = torch.optim.AdamW(model.parameters(), lr=args.lr, weight_decay=1e-3)
    sched = torch.optim.lr_scheduler.CosineAnnealingLR(opt, T_max=args.epochs)
    bce = nn.BCEWithLogitsLoss()
    huber = nn.SmoothL1Loss()

    n_train = len(X_tr)
    bs = args.batch_size
    best_loss = math.inf
    best_brier = math.inf
    best_ece = math.inf
    best_state = None
    no_improve = 0
    for ep in range(1, args.epochs + 1):
        model.train()
        perm = torch.randperm(n_train)
        X_shuf = X_tr_t[perm]
        yw_shuf = yw_tr_t[perm]
        yp_shuf = yp_tr_t[perm]
        for start in range(0, n_train, bs):
            end = start + bs
            xb = X_shuf[start:end]
            ywb = yw_shuf[start:end]
            ypb = yp_shuf[start:end]
            opt.zero_grad(set_to_none=True)
            out = model(xb)
            loss = bce(out[:, 0], ywb) + 1.5 * huber(out[:, 1], ypb)
            loss.backward()
            opt.step()
        sched.step()

        model.eval()
        with torch.no_grad():
            vo = model(X_va_t)
            v_bce = bce(vo[:, 0], yw_va_t).item()
            v_hub = huber(vo[:, 1], yp_va_t).item()
            v_loss = v_bce + 1.5 * v_hub
            probs = torch.sigmoid(vo[:, 0])
            acc = ((probs >= 0.5).float() == yw_va_t).float().mean().item()
            v_brier, v_ece = compute_calibration(probs, yw_va_t)
        if v_loss < best_loss - 1e-5:
            best_loss = v_loss
            best_brier = v_brier
            best_ece = v_ece
            best_state = {k: v.clone() for k, v in model.state_dict().items()}
            no_improve = 0
        else:
            no_improve += 1
        if ep in (1, 5, 10, 15, 20, args.epochs) or no_improve == args.patience:
            print(
                f"Epoch {ep:2d}/{args.epochs} | val_loss={v_loss:.4f} "
                f"(bce={v_bce:.4f}, huber={v_hub:.4f}) | val_acc={acc*100:.2f}% | "
                f"brier={v_brier:.4f} ece={v_ece:.4f}"
            )
        if args.patience > 0 and no_improve >= args.patience:
            print(
                f"Early stopping at epoch {ep} (best val_loss={best_loss:.4f}, "
                f"brier={best_brier:.4f}, ece={best_ece:.4f})"
            )
            break

    if best_state is not None:
        model.load_state_dict(best_state)
    export_vn1(model, Path(args.out))
    print(
        f"Exported best BrokerValueNet (val_loss={best_loss:.4f}, "
        f"brier={best_brier:.4f}, ece={best_ece:.4f}) -> {args.out}"
    )


if __name__ == "__main__":
    main()
