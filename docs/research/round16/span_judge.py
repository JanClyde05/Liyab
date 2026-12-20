"""Round 16, development: a judge that looks for the answer inside the note.

deepset/minilm-uncased-squad2 (CC BY 4.0; MiniLM, 12 layers of 384, trained on SQuAD 2.0) reads a question and a
passage and marks where the answer starts and ends, or says that the passage holds none: SQuAD 2.0 has 50,000
questions written to look answerable from a passage that does not answer them. The number kept for a pair is the
margin: the best span's score minus the score of "no answer". The network is written layer by layer, as in
round15/train_checker.py, so that it can go to Rust as it is.

    ../round15/venv/Scripts/python.exe span_judge.py PAIRS.jsonl OUT.jsonl
PAIRS: a line of JSON each, with a question and a note (its id) or a passage. OUT: the same with margin, null,
best, and the span that was marked.
"""
from __future__ import annotations

import json
from pathlib import Path
import sys
import time

import torch
from torch import nn
from safetensors.torch import load_file
from tokenizers import BertWordPieceTokenizer

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / 'round15'))
import train_checker as tc  # noqa: E402

BASE = HERE / 'qa-base'
MAX_LEN = 160
LONGEST_SPAN = 40


class Reader(nn.Module):
    """BERT as train_checker.Checker builds it, with twelve layers and a head that marks a span."""

    def __init__(self, vocab=30522, width=384, layers=12, heads=12, wide=1536, positions=512):
        super().__init__()
        self.word = nn.Embedding(vocab, width)
        self.position = nn.Embedding(positions, width)
        self.kind = nn.Embedding(2, width)
        self.norm = nn.LayerNorm(width, eps=1e-12)
        self.layers = nn.ModuleList(tc.Layer(width, heads, wide) for _ in range(layers))
        self.span = nn.Linear(width, 2)

    def forward(self, ids, kinds):
        length = ids.shape[1]
        x = self.word(ids) + self.position(torch.arange(length))[None] + self.kind(kinds)
        x = self.norm(x)
        bias = torch.zeros((1, 1, 1, length))
        for layer in self.layers:
            x = layer(x, bias)
        marks = self.span(x)
        return marks[0, :, 0], marks[0, :, 1]


def hub_name(name: str) -> str:
    if name.startswith('span.'):
        return 'qa_outputs.' + name.split('.', 1)[1]
    return tc.hub_name(name)


def load() -> tuple[Reader, BertWordPieceTokenizer]:
    model = Reader()
    stored = load_file(str(BASE / 'model.safetensors'))
    model.load_state_dict({key: stored[hub_name(key)] for key in model.state_dict()})
    model.eval()
    tokenizer = BertWordPieceTokenizer(str(BASE / 'vocab.txt'), lowercase=True)
    tokenizer.enable_truncation(max_length=MAX_LEN, strategy='only_second')
    return model, tokenizer


def judge(model: Reader, tokenizer, question: str, passage: str) -> dict:
    one = tokenizer.encode(question, passage)
    ids = torch.tensor([one.ids])
    kinds = torch.tensor([one.type_ids])
    with torch.no_grad():
        starts, ends = model(ids, kinds)
    null = float(starts[0] + ends[0])
    inside = [index for index, kind in enumerate(one.type_ids) if kind == 1][:-1]  # without the last mark
    best, where = float('-inf'), (0, 0)
    for first in inside:
        for last in inside:
            if first <= last < first + LONGEST_SPAN:
                score = float(starts[first] + ends[last])
                if score > best:
                    best, where = score, (first, last)
    begin, end = one.offsets[where[0]][0], one.offsets[where[1]][1]
    return dict(margin=best - null, null=null, best=best, span=passage[begin:end], pieces=len(one.ids))


def main() -> None:
    pairs_file, out_file = Path(sys.argv[1]), Path(sys.argv[2])
    torch.set_num_threads(2)
    known = tc.notes()
    model, tokenizer = load()
    started = time.time()
    lines = []
    for line in pairs_file.read_text(encoding='utf-8').splitlines():
        if not line.strip():
            continue
        pair = json.loads(line)
        passage = pair.get('passage') or tc.note_text(known[pair['note']])
        lines.append(json.dumps(dict(pair, **judge(model, tokenizer, pair['question'], passage)), ensure_ascii=False))
        if len(lines) % 100 == 0:
            print(len(lines), f'{time.time() - started:.0f} s', flush=True)
    out_file.write_text('\n'.join(lines) + '\n', encoding='utf-8', newline='\n')
    print(len(lines), 'pairs in', f'{time.time() - started:.0f} s')


if __name__ == '__main__':
    main()
