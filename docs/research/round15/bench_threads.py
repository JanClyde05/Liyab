"""Round 15: how many threads should a training step use on this computer, as it is loaded now?

The laptop has four cores, and other programs of the owner's use most of them. With more threads than free
cores a step waits for threads that are not running. This times the same training steps with 1, 2, 3 and 4
threads and prints seconds a step for each. Nothing is saved; the model it changes is thrown away.

    venv/Scripts/python.exe bench_threads.py [STEPS]
"""
from __future__ import annotations

import random
import sys
import time

import torch
from torch import nn
from tokenizers import Tokenizer

import train_checker as tc


def main() -> None:
    steps = int(sys.argv[1]) if len(sys.argv) > 1 else 6
    torch.manual_seed(tc.SEED)
    known = tc.notes()
    tokenizer = Tokenizer.from_file(str(tc.BASE / 'tokenizer.json'))
    tokenizer.enable_truncation(max_length=tc.MAX_LEN, strategy='longest_first')
    tokenizer.no_padding()
    pairs = tc.teacher_pairs(known, random.Random(tc.SEED), True) + tc.field_pairs(known)
    items = tc.encode(tokenizer, pairs, known)
    labels = torch.tensor([p['label'] for p in pairs])
    chosen = []
    for group, ids, kinds, mask in tc.batches(items, tc.BATCH, True, random.Random(tc.SEED)):
        chosen.append((group, ids, kinds, mask))
        if len(chosen) == steps + 1:
            break
    lengths = [ids.shape[1] for _, ids, _, _ in chosen]
    print(f'{len(pairs)} pairs; the {len(chosen)} batches timed are {lengths} pieces long', flush=True)
    loss_fn = nn.BCEWithLogitsLoss()
    for threads in (4, 2, 3, 1, 4, 2):
        torch.set_num_threads(threads)
        model = tc.Checker()
        tc.load_base(model)
        model.train()
        optimizer = torch.optim.AdamW(model.parameters(), lr=tc.RATE, weight_decay=0.01)
        times = []
        for index, (group, ids, kinds, mask) in enumerate(chosen):
            started = time.perf_counter()
            loss = loss_fn(model(ids, kinds, mask), labels[group])
            optimizer.zero_grad()
            loss.backward()
            optimizer.step()
            if index:  # the first step of each setting warms up and is not counted
                times.append(time.perf_counter() - started)
        print(f'threads {threads}: {sum(times) / len(times):.2f} s a step '
              f'(fastest {min(times):.2f}, slowest {max(times):.2f})', flush=True)


if __name__ == '__main__':
    main()
