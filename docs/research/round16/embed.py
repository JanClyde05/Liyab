"""Round 16, development: the encoder of Round 14 (all-MiniLM-L6-v2) in PyTorch, layer by layer as sense.rs runs
it, to work out the numbers of many questions at once. Mean of the word pieces, then unit length.

    ../round15/venv/Scripts/python.exe embed.py QUESTIONS.txt OUT.npy
"""
from __future__ import annotations

from pathlib import Path
import sys

import numpy as np
import torch
from torch import nn
from safetensors.torch import load_file
from tokenizers import BertWordPieceTokenizer

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'round15'))
import train_checker as tc  # noqa: E402

SOURCE = HERE.parent / 'round14' / 'models' / 'minilm-sentence-transformers'
MOST_PIECES = 256


class Encoder(nn.Module):
    def __init__(self, vocab=30522, width=384, layers=6, heads=12, wide=1536, positions=512):
        super().__init__()
        self.word = nn.Embedding(vocab, width)
        self.position = nn.Embedding(positions, width)
        self.kind = nn.Embedding(2, width)
        self.norm = nn.LayerNorm(width, eps=1e-12)
        self.layers = nn.ModuleList(tc.Layer(width, heads, wide) for _ in range(layers))

    def forward(self, ids, mask):
        length = ids.shape[1]
        x = self.word(ids) + self.position(torch.arange(length))[None] + self.kind(torch.zeros_like(ids))
        x = self.norm(x)
        bias = (1.0 - mask[:, None, None, :].float()) * -1e4
        for layer in self.layers:
            x = layer(x, bias)
        weights = mask[:, :, None].float()
        pooled = (x * weights).sum(dim=1) / weights.sum(dim=1)
        return nn.functional.normalize(pooled, dim=1)


def hub_name(name: str) -> str:
    return tc.hub_name(name).removeprefix('bert.')


def load():
    model = Encoder()
    stored = load_file(str(SOURCE / 'model.safetensors'))
    model.load_state_dict({key: stored[hub_name(key)] for key in model.state_dict()})
    model.eval()
    tokenizer = BertWordPieceTokenizer(str(SOURCE / 'vocab.txt'), lowercase=True)
    tokenizer.enable_truncation(max_length=MOST_PIECES)
    return model, tokenizer


def embed(model, tokenizer, texts: list[str], batch: int = 32) -> np.ndarray:
    out = np.zeros((len(texts), 384), dtype=np.float32)
    order = sorted(range(len(texts)), key=lambda index: len(texts[index]))
    for start in range(0, len(order), batch):
        group = order[start:start + batch]
        encoded = tokenizer.encode_batch([texts[index] for index in group])
        length = max(len(one.ids) for one in encoded)
        ids = torch.zeros((len(group), length), dtype=torch.long)
        mask = torch.zeros((len(group), length), dtype=torch.long)
        for row, one in enumerate(encoded):
            ids[row, :len(one.ids)] = torch.tensor(one.ids)
            mask[row, :len(one.ids)] = 1
        with torch.no_grad():
            out[group] = model(ids, mask).numpy()
    return out


def main() -> None:
    torch.set_num_threads(2)
    texts = [line.strip() for line in Path(sys.argv[1]).read_text(encoding='utf-8').splitlines() if line.strip()]
    model, tokenizer = load()
    np.save(sys.argv[2], embed(model, tokenizer, texts))
    print(len(texts), 'texts ->', sys.argv[2])


if __name__ == '__main__':
    main()
