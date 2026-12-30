"""Round 28: a small net that says whether a stored question asks for the same as a typed one.

    train_picker.py TABLE.npz OUT.json [--width 24] [--epochs 60] [--seeds 5]

TABLE: x (pairs by signs), y (0, a half or 1: two readings of the teacher), group (the question of each pair), test (whether the pair
is kept out). Several nets with one layer, each stopped where a tenth of the questions, kept out of it, goes best.
"""
from __future__ import annotations

import json
from pathlib import Path
import sys
import time

import numpy as np
import torch
from torch import nn


def option(name, default):
    return type(default)(sys.argv[sys.argv.index(name) + 1]) if name in sys.argv else default


table_path, out_path = Path(sys.argv[1]), Path(sys.argv[2])
width, epochs, seeds = option('--width', 24), option('--epochs', 60), option('--seeds', 5)
torch.set_num_threads(2)
data = np.load(table_path)
x, y, group, test = data['x'].astype(np.float32), data['y'].astype(np.float32), data['group'], data['test'].astype(bool)
middle = x[~test].mean(0)
spread = x[~test].std(0) + 1e-6
scaled = np.clip((x - middle) / spread, -6, 6)
everything = torch.tensor(scaled)
wanted = torch.tensor(y)
nets = []
said = np.zeros(len(x))
for seed in range(seeds):
    torch.manual_seed(seed)
    dice = np.random.default_rng(seed)
    questions = np.unique(group[~test])
    watched_questions = set(dice.choice(questions, len(questions) // 10, replace=False).tolist())
    watched = np.array([not out and one in watched_questions for one, out in zip(group, test)])
    learned = np.flatnonzero(~test & ~watched)
    watched_rows = torch.tensor(np.flatnonzero(watched))
    net = nn.Sequential(nn.Linear(x.shape[1], width), nn.ReLU(), nn.Dropout(0.15), nn.Linear(width, 1))
    walker = torch.optim.AdamW(net.parameters(), lr=3e-3, weight_decay=2e-2)
    loss_of = nn.BCEWithLogitsLoss()
    best, kept, best_epoch = 9.0, None, 0
    for epoch in range(epochs):
        net.train()
        order = torch.tensor(dice.permutation(learned))
        for start in range(0, len(order), 256):
            rows = order[start:start + 256]
            loss = loss_of(net(everything[rows]).squeeze(1), wanted[rows])
            walker.zero_grad()
            loss.backward()
            walker.step()
        net.eval()
        with torch.no_grad():
            here = float(loss_of(net(everything[watched_rows]).squeeze(1), wanted[watched_rows]))
        if here < best:
            best, best_epoch = here, epoch
            kept = {key: value.clone() for key, value in net.state_dict().items()}
    net.load_state_dict(kept)
    net.eval()
    with torch.no_grad():
        said += net(everything).squeeze(1).numpy() / seeds
    nets.append({key: value.numpy().tolist() for key, value in kept.items()})
    print(f'seed {seed}: watched {best:.4f} in epoch {best_epoch}', flush=True)
out_path.write_text(json.dumps({'middle': middle.tolist(), 'spread': spread.tolist(), 'nets': nets, 'width': width}), encoding='utf-8')
np.save(out_path.with_suffix('.npy'), said)
