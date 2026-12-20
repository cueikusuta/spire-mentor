#!/usr/bin/env python3
"""
1-Click Google Colab / GPU Launcher for Broker End-to-End Neural PPO (Phase 3).
Run in a Colab GPU (T4 / L4 / A100) cell:
    !git clone -b feat/broker-mod https://github.com/cueikusuta/spire-mentor.git
    !python3 spire-mentor/sts2-rs/scripts/colab_broker_ppo.py --ascension 0 --max-iters 200
"""
import argparse
import os
import subprocess
from pathlib import Path


def run(cmd, cwd=None, env=None):
    print("+", " ".join(cmd), flush=True)
    subprocess.run(cmd, cwd=cwd, env=env, check=True)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", default=str(Path(__file__).resolve().parents[2]))
    ap.add_argument("--save-dir", default="/content/drive/MyDrive/BrokerPPO")
    ap.add_argument("--ascension", type=int, default=0)
    ap.add_argument("--max-iters", type=int, default=200)
    args = ap.parse_args()

    repo = Path(args.repo)
    save_dir = Path(args.save_dir)
    save_dir.mkdir(parents=True, exist_ok=True)

    run(["pip", "install", "-q", "maturin", "numpy", "onnx"])
    run(["maturin", "build", "--release", "-m", str(repo / "sts2-rs/crates/sts2-py/Cargo.toml")], cwd=str(repo / "sts2-rs"))
    wheels = sorted((repo / "sts2-rs/target/wheels").glob("*.whl"), key=lambda p: p.stat().st_mtime, reverse=True)
    run(["pip", "install", "--force-reinstall", str(wheels[0])])

    env = os.environ.copy()
    env["PYTHONPATH"] = str(repo / "sts2-pycli/python")
    env["STS2_GAME_VERSION"] = "v0.115.0"
    env["STS2_E2E_GAME_VERSION"] = "v0.115.0"
    env["STS2_E2E_CHARACTER"] = "Broker"

    cmd = [
        "python3", "-u", "-m", "ppo.e2e.learner", "train",
        "--save-dir", str(save_dir),
        "--character", "Broker",
        "--filled", '["chars"]',
        "--rust-env", "true",
        "--workers", "8",
        "--n-envs", "16",
        "--infer-device", "cuda:0",
        "--update-devices", "cuda:0",
        "--updater", "local",
        "--fill-check", "false",
        "--max-iters", str(args.max_iters),
    ]
    ckpts = sorted(list(save_dir.glob("state_*.pt")) + list(save_dir.glob("ckpt_*.pt")), key=lambda p: p.stat().st_mtime, reverse=True)
    if ckpts:
        cmd.extend(["--resume", str(ckpts[0])])
    run(cmd, cwd=str(repo / "sts2-pycli"), env=env)


if __name__ == "__main__":
    main()
