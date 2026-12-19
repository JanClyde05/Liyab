"""Round 15, development only: do the checker's score and the encoder's nearness say more together than apart?

For every development question whose fold is scored, the router's note of Round 13 has: the checker's
out-of-fold score, the encoder's nearness to that note's declared questions (0 when the note is not among the 12
nearest), and whether it is the nearest note of all. A logistic combination of them is fitted and judged by
leave-one-question-out, so no question is scored by weights that saw it.

    venv/Scripts/python.exe combine.py fold0+fold1
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

import numpy as np

from evaluate import auc, load

HERE = Path(__file__).resolve().parent
ROUND14 = HERE.parent / 'round14'


def fit(x: np.ndarray, y: np.ndarray, steps: int = 400, rate: float = 0.3, decay: float = 0.01) -> np.ndarray:
    w = np.zeros(x.shape[1])
    for _ in range(steps):
        p = 1.0 / (1.0 + np.exp(-(x @ w)))
        w -= rate * (x.T @ (p - y) / len(y) + decay * w)
    return w


def main() -> None:
    rows = [r for r in load(sys.argv[1]) if r['router']]
    runs = {}
    for line in (ROUND14 / 'dev-run-r13sense.jsonl').read_text(encoding='utf-8').splitlines():
        if line.strip():
            run = json.loads(line)
            runs[run['question']] = run
    features, labels, sources = [], [], []
    for row in rows:
        sense = [(owner, score) for owner, score in runs[row['question']].get('sense', []) if '/' not in owner]
        near = dict(sense).get(row['note'], 0.0)
        top = bool(sense) and sense[0][0] == row['note']
        features.append([row['score'], near, float(top), 1.0])
        labels.append(row['label'])
        sources.append(row['source'])
    x = np.array(features)
    y = np.array(labels)
    mean, std = x[:, :2].mean(0), x[:, :2].std(0)
    x[:, :2] = (x[:, :2] - mean) / std
    print(f'{len(y)} router answers, {int(y.sum())} helpful')
    print(f'AUC checker alone {auc(x[:, 0], y):.3f}, nearness alone {auc(x[:, 1], y):.3f}')
    held = np.zeros(len(y))
    for i in range(len(y)):
        keep = np.arange(len(y)) != i
        held[i] = x[i] @ fit(x[keep], y[keep])
    print(f'AUC together (each question held out) {auc(held, y):.3f}')
    order = np.argsort(-held)
    print('top kept: helpful of kept, by the combined score')
    for kept in (5, 10, 15, 20, 25, 30, 40):
        if kept <= len(y):
            chosen = order[:kept]
            print(f'  {kept:3d}: {int(y[chosen].sum()):3d} helpful ({100 * y[chosen].mean():.0f}%)')
    order_checker = np.argsort(-x[:, 0])
    print('top kept by the checker alone')
    for kept in (5, 10, 15, 20, 25, 30, 40):
        if kept <= len(y):
            chosen = order_checker[:kept]
            print(f'  {kept:3d}: {int(y[chosen].sum()):3d} helpful ({100 * y[chosen].mean():.0f}%)')
    print('weights (checker, nearness, nearest, constant):', np.round(fit(x, y), 3))


if __name__ == '__main__':
    main()
