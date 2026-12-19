"""Round 15: train the note checker, a cross-encoder that answers "does this note answer this question?".

Starts from cross-encoder/ms-marco-MiniLM-L6-v2 (base/, Apache-2.0) and is fine-tuned on:
  - the teacher's pairs (teacher/*.json): questions each note answers ("yes"), questions on its subject that it
    does not answer ("no"), the notes' points and the questions in students' own words; and, for every "yes"
    question, one other note drawn at random, which does not answer it;
  - the graded development questions (Round 14's dev-questions.json: Rounds 10 to 14, with keys), in five folds
    split by question: fold k is scored by a checker trained without it.
The network is written here layer by layer, as crates/liyab-core/src/sense.rs runs it, so its weights go to Rust
as they are.

    venv/Scripts/python.exe train_checker.py zero            score every fold with the base model, untrained
    venv/Scripts/python.exe train_checker.py fold K          train without fold K (0 to 4), score fold K,
                                                             save checker/foldK.safetensors; K may name
                                                             several folds held out together: fold 12
    venv/Scripts/python.exe train_checker.py final           train on everything, save checker/final.safetensors (v2-final with v2)
    venv/Scripts/python.exe train_checker.py v2 fold K       the same with the second teacher set as well
    venv/Scripts/python.exe train_checker.py v2 final        (teacher2/*.json: questions as people post them)
Writes scores/<name>.json and logs/<name>.log; with v2 the names begin with v2-. A file threads.txt beside this
script, holding a number, sets how many threads a step uses (four without it): bench_threads.py measures which
is fastest while other programs use the processor. A file priority.txt holding the word above makes the
training run at above-normal priority, as the owner's other long jobs on this computer do.
"""
from __future__ import annotations

import hashlib
import json
import math
from pathlib import Path
import random
import re
import sys
import time
import tomllib

import numpy as np
import torch
from torch import nn
from safetensors.torch import load_file, save_file
from tokenizers import Tokenizer

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ROUND14 = HERE.parent / 'round14'
ANSWERS = ROOT / 'crates' / 'liyab-core' / 'answers'
BASE = HERE / 'base'
FOLDS = 5
MAX_LEN = 128
SEED = 1515
EPOCHS = 2
BATCH = 16
RATE = 3e-5
CANDIDATES = 3  # nearest notes by the Round 14 encoder, besides the router's note and the keys
OTHERS = 900  # "other note" negatives kept, drawn at random, to keep a training run near half an hour
THREADS = 4  # unless threads.txt says otherwise


def log(name: str, *parts) -> None:
    line = ' '.join(str(p) for p in parts)
    print(line, flush=True)
    (HERE / 'logs').mkdir(exist_ok=True)
    with open(HERE / 'logs' / f'{name}.log', 'a', encoding='utf-8') as handle:
        handle.write(line + '\n')


def notes() -> dict[str, str]:
    found = {}
    for path in sorted(ANSWERS.glob('*.toml')):
        for note in tomllib.loads(path.read_text(encoding='utf-8'))['note']:
            found[note['id']] = note
    return found


def note_text(note: dict) -> str:
    return f"{note['title']}. {note['say']}"


def fold_of(question: str) -> int:
    return int(hashlib.sha256(('liyab-round15-fold:' + question).encode('utf-8')).hexdigest()[:8], 16) % FOLDS


def field_pairs(known: dict) -> list[dict]:
    """(question, note, label, fold) for the development questions: the router's note of Round 13, the nearest
    notes of the encoder, and the keys. Helpful when the note is a key or was graded helpful before."""
    specs = json.loads((ROUND14 / 'dev-questions.json').read_text(encoding='utf-8'))
    runs = [json.loads(line) for line in (ROUND14 / 'dev-run-r13sense.jsonl').read_text(encoding='utf-8').splitlines()
            if line.strip()]
    judged = {}
    for row in json.loads((ROUND14 / 'judge-data.json').read_text(encoding='utf-8'))['rows']:
        judged.setdefault(row['question'].strip(), {})[row.get('voice') or ''] = bool(row['helpful'])
    pairs = []
    for spec, run in zip(specs, runs):
        question = spec['question'].replace('\n', ' ').strip()
        assert question == run['question']
        voice = run['voice'] or ''
        router = voice[4:] if voice.startswith('ask/') and voice[4:] in known and not run['unknown'] else None
        candidates = [owner for owner, _ in run.get('sense', []) if owner in known][:CANDIDATES]
        keys = [key for key in spec['keys'] if key in known]
        chosen = list(dict.fromkeys(([router] if router else []) + candidates + keys))
        for note in chosen:
            label = note in keys
            graded = judged.get(spec['question'].strip(), {}).get(f'ask/{note}')
            if not label and graded:
                label = True
            pairs.append(dict(question=question, note=note, label=float(label), fold=fold_of(question),
                              source=spec['source'], router=note == router, key=note in keys))
    return pairs


def teacher_pairs(known: dict, rng: random.Random, second: bool = False) -> list[dict]:
    teacher = {}
    for path in sorted((HERE / 'teacher').glob('*.json')):
        teacher.update(json.loads(path.read_text(encoding='utf-8')))
    if second:
        for path in sorted((HERE / 'teacher2').glob('*.json')):
            for note_id, sides in json.loads(path.read_text(encoding='utf-8')).items():
                for side in ('yes', 'no'):
                    teacher[note_id][side] = teacher[note_id][side] + sides[side]
    points = {note_id: note.get('points', []) for note_id, note in known.items()}
    students = {}
    for pair in json.loads((ROUND14 / 'probe-pairs.json').read_text(encoding='utf-8'))['pairs']:
        if pair['kind'] == 'students-words':
            students.setdefault(pair['note'], []).append(pair['question'])
    ids = sorted(known)
    pairs = []
    others = []
    for note_id in ids:
        sides = teacher.get(note_id, {'yes': [], 'no': []})
        positives = list(dict.fromkeys(sides['yes'] + points[note_id] + students.get(note_id, [])))
        beside = set(known[note_id].get('see', [])) | {note_id}
        for question in positives:
            pairs.append(dict(question=question, note=note_id, label=1.0, kind='yes'))
            other = rng.choice([m for m in ids if m not in beside])
            others.append(dict(question=question, note=other, label=0.0, kind='other'))
        for question in sides['no']:
            pairs.append(dict(question=question, note=note_id, label=0.0, kind='no'))
    rng.shuffle(others)
    return pairs + others[:OTHERS]


class Layer(nn.Module):
    def __init__(self, width: int, heads: int, wide: int):
        super().__init__()
        self.heads = heads
        self.query = nn.Linear(width, width)
        self.key = nn.Linear(width, width)
        self.value = nn.Linear(width, width)
        self.out = nn.Linear(width, width)
        self.norm1 = nn.LayerNorm(width, eps=1e-12)
        self.widen = nn.Linear(width, wide)
        self.narrow = nn.Linear(wide, width)
        self.norm2 = nn.LayerNorm(width, eps=1e-12)
        self.drop = nn.Dropout(0.1)

    def forward(self, x, bias):
        batch, length, width = x.shape
        size = width // self.heads

        def split(t):
            return t.view(batch, length, self.heads, size).transpose(1, 2)
        scores = split(self.query(x)) @ split(self.key(x)).transpose(-1, -2) / math.sqrt(size) + bias
        weights = self.drop(torch.softmax(scores, dim=-1))
        context = (weights @ split(self.value(x))).transpose(1, 2).reshape(batch, length, width)
        x = self.norm1(x + self.drop(self.out(context)))
        hidden = nn.functional.gelu(self.widen(x))
        return self.norm2(x + self.drop(self.narrow(hidden)))


class Checker(nn.Module):
    def __init__(self, vocab=30522, width=384, layers=6, heads=12, wide=1536, positions=512):
        super().__init__()
        self.word = nn.Embedding(vocab, width)
        self.position = nn.Embedding(positions, width)
        self.kind = nn.Embedding(2, width)
        self.norm = nn.LayerNorm(width, eps=1e-12)
        self.drop = nn.Dropout(0.1)
        self.layers = nn.ModuleList(Layer(width, heads, wide) for _ in range(layers))
        self.pool = nn.Linear(width, width)
        self.head = nn.Linear(width, 1)

    def forward(self, ids, kinds, mask):
        length = ids.shape[1]
        x = self.word(ids) + self.position(torch.arange(length, device=ids.device))[None] + self.kind(kinds)
        x = self.drop(self.norm(x))
        bias = (1.0 - mask[:, None, None, :].float()) * -1e4
        for layer in self.layers:
            x = layer(x, bias)
        return self.head(torch.tanh(self.pool(x[:, 0]))).squeeze(-1)


NAMES = {
    'word.weight': 'bert.embeddings.word_embeddings.weight',
    'position.weight': 'bert.embeddings.position_embeddings.weight',
    'kind.weight': 'bert.embeddings.token_type_embeddings.weight',
    'norm.weight': 'bert.embeddings.LayerNorm.weight', 'norm.bias': 'bert.embeddings.LayerNorm.bias',
    'pool.weight': 'bert.pooler.dense.weight', 'pool.bias': 'bert.pooler.dense.bias',
    'head.weight': 'classifier.weight', 'head.bias': 'classifier.bias',
}
LAYER_NAMES = {
    'query': 'attention.self.query', 'key': 'attention.self.key', 'value': 'attention.self.value',
    'out': 'attention.output.dense', 'norm1': 'attention.output.LayerNorm', 'widen': 'intermediate.dense',
    'narrow': 'output.dense', 'norm2': 'output.LayerNorm',
}


def hub_name(name: str) -> str:
    if name in NAMES:
        return NAMES[name]
    match = re.fullmatch(r'layers\.(\d+)\.(\w+)\.(weight|bias)', name)
    return f'bert.encoder.layer.{match.group(1)}.{LAYER_NAMES[match.group(2)]}.{match.group(3)}'


def load_base(model: Checker) -> None:
    weights = load_file(str(BASE / 'model.safetensors'))
    state = {name: weights[hub_name(name)] for name in model.state_dict()}
    model.load_state_dict(state)


def save(model: Checker, path: Path) -> None:
    save_file({hub_name(name): tensor.detach().contiguous() for name, tensor in model.state_dict().items()}, str(path))


def encode(tokenizer, pairs, known):
    encoded = tokenizer.encode_batch([(p['question'], note_text(known[p['note']])) for p in pairs])
    return [(e.ids, e.type_ids) for e in encoded]


def batches(items, size, shuffle, rng):
    order = list(range(len(items)))
    if shuffle:
        rng.shuffle(order)
        # Similar lengths together, so that little padding is computed.
        chunks = [order[i:i + size * 20] for i in range(0, len(order), size * 20)]
        order = [i for chunk in chunks for i in sorted(chunk, key=lambda j: len(items[j][0]))]
        groups = [order[i:i + size] for i in range(0, len(order), size)]
        rng.shuffle(groups)
    else:
        groups = [order[i:i + size] for i in range(0, len(order), size)]
    for group in groups:
        length = max(len(items[i][0]) for i in group)
        ids = torch.zeros((len(group), length), dtype=torch.long)
        kinds = torch.zeros((len(group), length), dtype=torch.long)
        mask = torch.zeros((len(group), length), dtype=torch.long)
        for row, i in enumerate(group):
            token_ids, type_ids = items[i]
            ids[row, :len(token_ids)] = torch.tensor(token_ids)
            kinds[row, :len(type_ids)] = torch.tensor(type_ids)
            mask[row, :len(token_ids)] = 1
        yield group, ids, kinds, mask


def score(model, tokenizer, pairs, known) -> list[float]:
    model.eval()
    items = encode(tokenizer, pairs, known)
    scores = [0.0] * len(items)
    with torch.no_grad():
        for group, ids, kinds, mask in batches(items, 64, False, None):
            for i, value in zip(group, model(ids, kinds, mask).tolist()):
                scores[i] = value
    return scores


def train(model, tokenizer, pairs, known, name: str) -> None:
    rng = random.Random(SEED)
    items = encode(tokenizer, pairs, known)
    labels = torch.tensor([p['label'] for p in pairs])
    positives = float(labels.sum())
    weight = torch.tensor((len(pairs) - positives) / max(positives, 1.0))
    optimizer = torch.optim.AdamW(model.parameters(), lr=RATE, weight_decay=0.01)
    steps = EPOCHS * math.ceil(len(items) / BATCH)
    warm = max(1, steps // 10)
    schedule = torch.optim.lr_scheduler.LambdaLR(
        optimizer, lambda step: min((step + 1) / warm, max(0.0, (steps - step) / max(1, steps - warm))))
    loss_fn = nn.BCEWithLogitsLoss(pos_weight=weight)
    step = 0
    started = time.time()
    for epoch in range(EPOCHS):
        model.train()
        total = 0.0
        for group, ids, kinds, mask in batches(items, BATCH, True, rng):
            logits = model(ids, kinds, mask)
            loss = loss_fn(logits, labels[group])
            optimizer.zero_grad()
            loss.backward()
            torch.nn.utils.clip_grad_norm_(model.parameters(), 1.0)
            optimizer.step()
            schedule.step()
            total += float(loss) * len(group)
            step += 1
            if step % 50 == 0:
                log(name, f'epoch {epoch + 1} step {step}/{steps} loss {total / ((step - epoch * math.ceil(len(items) / BATCH)) * BATCH):.4f} '
                          f'{time.time() - started:.0f} s')
        log(name, f'epoch {epoch + 1} done, mean loss {total / len(items):.4f}, {time.time() - started:.0f} s')


def main() -> None:
    second = sys.argv[1] == 'v2'
    if second:
        del sys.argv[1]
    mode = sys.argv[1]
    torch.manual_seed(SEED)
    threads_file = HERE / 'threads.txt'
    threads = int(threads_file.read_text(encoding='utf-8').split()[0]) if threads_file.exists() else THREADS
    torch.set_num_threads(threads)
    priority_file = HERE / 'priority.txt'
    raised = priority_file.exists() and priority_file.read_text(encoding='utf-8').split()[:1] == ['above']
    if raised and sys.platform == 'win32':
        import ctypes
        kernel = ctypes.windll.kernel32
        kernel.GetCurrentProcess.restype = ctypes.c_void_p
        kernel.SetPriorityClass.argtypes = [ctypes.c_void_p, ctypes.c_uint32]
        above_normal = 0x00008000
        raised = bool(kernel.SetPriorityClass(kernel.GetCurrentProcess(), above_normal))
    known = notes()
    tokenizer = Tokenizer.from_file(str(BASE / 'tokenizer.json'))
    tokenizer.enable_truncation(max_length=MAX_LEN, strategy='longest_first')
    tokenizer.no_padding()
    field = field_pairs(known)
    teach = teacher_pairs(known, random.Random(SEED), second)
    name = ('v2-' if second else '') + (mode if mode != 'fold' else f'fold{sys.argv[2]}')
    log(name, f'start {time.strftime("%Y-%m-%d %H:%M:%S")}: teacher pairs {len(teach)} '
              f'(yes {sum(p["label"] == 1 for p in teach)}), field pairs {len(field)} (helpful {sum(p["label"] == 1 for p in field)}), '
              f'{threads} threads' + (', above-normal priority' if raised else ''))
    model = Checker()
    load_base(model)
    (HERE / 'scores').mkdir(exist_ok=True)
    if mode == 'zero':
        scores = score(model, tokenizer, field, known)
        out = [dict(p, score=s) for p, s in zip(field, scores)]
    elif mode == 'fold':
        # One fold, or several held out together: "12" is folds 1 and 2.
        out_folds = {int(digit) for digit in sys.argv[2]}
        assert out_folds and out_folds <= set(range(FOLDS)), sys.argv[2]
        train(model, tokenizer, teach + [p for p in field if p['fold'] not in out_folds], known, name)
        held = [p for p in field if p['fold'] in out_folds]
        out = [dict(p, score=s) for p, s in zip(held, score(model, tokenizer, held, known))]
        # The fold's checker is kept, so that other pairs of its held-out questions can be scored later
        # by a checker that never saw them.
        (HERE / 'checker').mkdir(exist_ok=True)
        save(model, HERE / 'checker' / f'{name}.safetensors')
    elif mode == 'final':
        train(model, tokenizer, teach + field, known, name)
        (HERE / 'checker').mkdir(exist_ok=True)
        save(model, HERE / 'checker' / f'{name}.safetensors')
        out = []
    else:
        raise SystemExit(__doc__)
    (HERE / 'scores' / f'{name}.json').write_text(json.dumps(out, indent=0), encoding='utf-8')
    log(name, f'end {time.strftime("%Y-%m-%d %H:%M:%S")}')


if __name__ == '__main__':
    main()
