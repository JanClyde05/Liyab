"""A small net over the measurements of a question and a note (Round 20): when does the note help?

A straight line gives every measurement one worth, whatever the others say. A net of one hidden layer can say that a
near declared question counts for less when a graded question beside it was not helped. It learns from the teacher's
grades with soft targets (Hinton et al. 2015), several times from another beginning, and the answers are averaged.

    train_table_net.py OUT_NAME [--columns 24|35] [--width 32] [--layers 1] [--seeds 5] [--epochs 30] [--drop 0.1] [--relu]
"""
from __future__ import annotations

import json
from pathlib import Path
import sys
import time

import numpy as np
import torch
from torch import nn
from torch.nn import functional as F

HERE = Path(__file__).resolve().parent.parent


def option(name, default):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def main():
    name = sys.argv[1]
    torch.set_num_threads(int(option("--threads", "4")))
    data = np.load(HERE / "data" / option("--data", "table-net-data.npz"))
    columns = int(option("--columns", "35"))
    width, layers = int(option("--width", "32")), int(option("--layers", "1"))
    epochs, drop, rate = int(option("--epochs", "30")), float(option("--drop", "0.1")), float(option("--rate", "3e-3"))
    decay = float(option("--decay", "0.01"))
    x_train = data["train_table"][:, :columns].astype(np.float32)
    x_held = data["held_table"][:, :columns].astype(np.float32)
    y_train = data["train_labels"].astype(np.float32)
    rows = data["train_rows"]
    middle, spread = x_train.mean(0), x_train.std(0) + 1e-6
    x = torch.from_numpy(np.clip((x_train - middle) / spread, -6, 6))
    x_h = torch.from_numpy(np.clip((x_held - middle) / spread, -6, 6))
    y = torch.from_numpy(y_train)
    questions = np.unique(rows)
    held_out = []
    nets = []
    watched_all = []
    started = time.time()
    for seed in range(int(option("--seeds", "5"))):
        torch.manual_seed(seed)
        rng = np.random.default_rng(seed)
        order = rng.permutation(len(questions))
        dev = np.isin(rows, questions[order[: len(questions) // 10]])
        train_at, dev_at = np.flatnonzero(~dev), np.flatnonzero(dev)
        parts, inside = [], columns
        for _ in range(layers):
            parts += [nn.Linear(inside, width), nn.ReLU() if "--relu" in sys.argv else nn.GELU(), nn.Dropout(drop)]
            inside = width
        parts.append(nn.Linear(inside, 1))
        net = nn.Sequential(*parts)
        optimizer = torch.optim.AdamW(net.parameters(), lr=rate, weight_decay=decay)
        batch = 512
        steps = epochs * (len(train_at) // batch)
        schedule = torch.optim.lr_scheduler.CosineAnnealingLR(optimizer, steps)
        best = (9.0, None)
        for epoch in range(epochs):
            net.train()
            shuffled = rng.permutation(train_at)
            for start in range(0, len(shuffled) - batch + 1, batch):
                at = torch.from_numpy(shuffled[start:start + batch])
                loss = F.binary_cross_entropy_with_logits(net(x[at]).squeeze(-1), y[at])
                optimizer.zero_grad()
                loss.backward()
                optimizer.step()
                schedule.step()
            net.eval()
            with torch.no_grad():
                watched = float(F.binary_cross_entropy_with_logits(net(x[dev_at]).squeeze(-1), y[dev_at]))
            if watched < best[0]:
                best = (watched, {key: value.clone() for key, value in net.state_dict().items()}, epoch + 1)
        net.load_state_dict(best[1])
        net.eval()
        with torch.no_grad():
            held_out.append(net(x_h).squeeze(-1).numpy())
        nets.append({key: value.numpy().tolist() for key, value in best[1].items()})
        watched_all.append(best[0])
        print(f"seed {seed}: watched {best[0]:.4f} in epoch {best[2]}, {time.time() - started:.0f} s", flush=True)
    np.save(HERE / "runs" / f"{name}.npy", np.stack(held_out))
    (HERE / "models" / f"{name}.json").write_text(json.dumps({
        "columns": columns, "width": width, "layers": layers, "middle": middle.tolist(), "spread": spread.tolist(), "nets": nets,
    }), encoding="utf-8")
    print(f"{name}: middle watched {np.mean(watched_all):.4f}", flush=True)


if __name__ == "__main__":
    main()
