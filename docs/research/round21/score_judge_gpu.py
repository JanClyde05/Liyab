"""Round 21: what a trained judge makes of pairs, on the graphics card.

    score_judge_gpu.py WEIGHTS.safetensors PAIRS.json OUT.npy

PAIRS: {"questions": [...], "passages": [...], "pairs": [[question, passage, ...], ...]}, as `pairs_file_from_keys` writes them.
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

import numpy as np
import torch
from tokenizers import BertWordPieceTokenizer

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from train_judge import Judge, join  # noqa: E402

weights, pairs_path, out_path = (Path(argument) for argument in sys.argv[1:4])
device = torch.device('cuda' if torch.cuda.is_available() else 'cpu')
tokenizer = BertWordPieceTokenizer(str(HERE.parents[1] / 'round15' / 'base' / 'vocab.txt'), lowercase=True)
data = json.loads(pairs_path.read_text(encoding='utf-8'))


def cut(texts):
    return [entry.ids for entry in tokenizer.encode_batch(texts, add_special_tokens=False)]


questions, passages = cut(data['questions']), cut(data['passages'])
joined = [join(questions[pair[0]], passages[pair[1]], 160) for pair in data['pairs']]
judge = Judge(dropout=0.0)
judge.load(weights)
judge.to(device).eval()
out = np.zeros(len(joined), dtype=np.float32)
order = sorted(range(len(joined)), key=lambda row: len(joined[row][0]))
with torch.no_grad():
    for start in range(0, len(order), 24):
        rows = order[start:start + 24]
        longest = max(len(joined[row][0]) for row in rows)
        ids = torch.zeros((len(rows), longest), dtype=torch.long)
        kinds, mask = torch.zeros_like(ids), torch.zeros_like(ids)
        for at, row in enumerate(rows):
            pieces, sides = joined[row]
            ids[at, :len(pieces)] = torch.tensor(pieces)
            kinds[at, :len(sides)] = torch.tensor(sides)
            mask[at, :len(pieces)] = 1
        out[rows] = judge(ids.to(device), kinds.to(device), mask.to(device)).float().cpu().numpy()
np.save(out_path, out)
print(len(out), device)
