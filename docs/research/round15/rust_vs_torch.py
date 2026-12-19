"""Round 15 check: does the note checker in Rust give the numbers that PyTorch gives?

The checker is trained in PyTorch (train_checker.py) and runs in Liyab in Rust (crates/liyab-core/src/sense.rs),
with its own tokenizer, its own arithmetic and weights kept as float16. For the development pairs (question,
note) this works out the PyTorch score from the weights named, makes a checker file from the same weights
(tools/make_sense.py --out), runs `liyab-check check-each --pieces` on the same pairs and compares, pair by pair:
  - the word pieces read (the tokenizer, the joining of the two texts and the cut at 128 pieces);
  - the score.
Writes rust-vs-torch-NAME.json and prints it.

    venv/Scripts/python.exe rust_vs_torch.py NAME WEIGHTS [--most N]

NAME labels the result; WEIGHTS is a safetensors file: base/model.safetensors, or checker/<name>.safetensors.
--most N takes N pairs spread over the lengths instead of all 2,206.
"""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time

import numpy as np
import torch
from safetensors.torch import load_file
from tokenizers import Tokenizer

import train_checker as tc

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CHECK = ROOT / 'scratch' / 'verification-target' / 'release' / 'liyab-check.exe'


def main() -> None:
    arguments = [word for word in sys.argv[1:] if not word.startswith('--') and not word.isdigit()]
    name, weights = arguments[0], (HERE / arguments[1]).resolve()
    most = int(sys.argv[sys.argv.index('--most') + 1]) if '--most' in sys.argv else None
    threads_file = HERE / 'threads.txt'
    torch.set_num_threads(int(threads_file.read_text(encoding='utf-8').split()[0]) if threads_file.exists() else 2)
    known = tc.notes()
    tokenizer = Tokenizer.from_file(str(tc.BASE / 'tokenizer.json'))
    tokenizer.enable_truncation(max_length=tc.MAX_LEN, strategy='longest_first')
    tokenizer.no_padding()
    rows = tc.field_pairs(known)
    encoded = tokenizer.encode_batch([(row['question'], tc.note_text(known[row['note']])) for row in rows])
    for row, one in zip(rows, encoded):
        row['ids'] = one.ids
    if most and most < len(rows):
        # Spread over the lengths, so that short pairs and pairs cut at 128 pieces are both there.
        order = sorted(range(len(rows)), key=lambda index: (len(rows[index]['ids']), rows[index]['question']))
        picked = sorted({order[round(step * (len(order) - 1) / (most - 1))] for step in range(most)})
        rows = [rows[index] for index in picked]

    model = tc.Checker()
    stored = load_file(str(weights))
    model.load_state_dict({key: stored[tc.hub_name(key)] for key in model.state_dict()})
    started = time.time()
    torch_scores = np.array(tc.score(model, tokenizer, rows, known))
    torch_seconds = time.time() - started

    checker_file = HERE / 'checker' / f'{name}-check.bin'
    checker_file.parent.mkdir(exist_ok=True)
    made = subprocess.run([sys.executable, str(ROOT / 'tools' / 'make_sense.py'), '--checker', str(weights),
                           '--base', str(tc.BASE), '--out', str(checker_file)], capture_output=True, text=True)
    if made.returncode:
        raise SystemExit(made.stderr)
    print(made.stdout.strip(), flush=True)

    pairs_file = HERE / 'checker' / f'{name}-pairs.jsonl'
    pairs_file.write_text(''.join(json.dumps(dict(question=row['question'], note=row['note']), ensure_ascii=False) + '\n'
                                  for row in rows), encoding='utf-8')
    environment = dict(os.environ, LIYAB_HOME=str(ROOT / 'scratch' / 'home'))
    started = time.time()
    done = subprocess.run([str(CHECK), 'check-each', str(pairs_file), '--checker', str(checker_file), '--pieces'],
                          capture_output=True, env=environment, cwd=ROOT)
    if done.returncode:
        raise SystemExit(done.stderr.decode('utf-8', 'replace'))
    rust_seconds = time.time() - started
    answers = [json.loads(line) for line in done.stdout.decode('utf-8').splitlines() if line.strip()]
    assert len(answers) == len(rows), (len(answers), len(rows))

    rust_scores = np.array([answer['score'] for answer in answers])
    difference = np.abs(torch_scores - rust_scores)
    pieces_differ = [dict(question=row['question'], note=row['note'], torch=len(row['ids']), rust=len(answer['ids']))
                     for row, answer in zip(rows, answers) if row['ids'] != answer['ids']]
    worst = int(difference.argmax())
    timings = np.array([answer['ms'] for answer in answers])
    lengths = np.array([len(row['ids']) for row in rows])
    summary = dict(
        name=name, weights=str(weights.relative_to(HERE)), weights_sha256=hashlib.sha256(weights.read_bytes()).hexdigest(),
        checker_file_sha256=hashlib.sha256(checker_file.read_bytes()).hexdigest(),
        pieces_read_at_most=tc.MAX_LEN, pairs=len(rows), cut_at_the_limit=int((lengths == tc.MAX_LEN).sum()),
        pairs_whose_pieces_differ=len(pieces_differ),
        score_difference=dict(largest=float(difference.max()), mean=float(difference.mean()),
                              share_under_0_01=float((difference < 0.01).mean()),
                              share_under_0_05=float((difference < 0.05).mean())),
        correlation=float(np.corrcoef(torch_scores, rust_scores)[0, 1]),
        same_side_of_zero=float(((torch_scores > 0) == (rust_scores > 0)).mean()),
        torch_score_range=[float(torch_scores.min()), float(torch_scores.max())],
        worst=dict(question=rows[worst]['question'], note=rows[worst]['note'], torch=float(torch_scores[worst]),
                   rust=float(rust_scores[worst]), pieces=int(lengths[worst])),
        rust_milliseconds_a_check=dict(mean=float(timings.mean()), median=float(np.median(timings)),
                                       slowest=float(timings.max()),
                                       at_the_limit=float(timings[lengths == tc.MAX_LEN].mean()) if (lengths == tc.MAX_LEN).any() else None,
                                       under_64_pieces=float(timings[lengths < 64].mean()) if (lengths < 64).any() else None),
        seconds=dict(torch=torch_seconds, rust=rust_seconds),
        examples_where_pieces_differ=pieces_differ[:10],
    )
    (HERE / f'rust-vs-torch-{name}.json').write_text(json.dumps(summary, indent=1, ensure_ascii=False), encoding='utf-8')
    print(json.dumps(summary, indent=1, ensure_ascii=False))


if __name__ == '__main__':
    main()
