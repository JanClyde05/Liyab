"""Round 21: train the judge on a graphics card, with a copy of the weights kept every so many steps.

    train_judge_gpu.py CONFIG.json

The CONFIG of train_judge.py, and besides: "keep_every" (steps between two copies, models/NAME/kept.pt), "resume"
(true: go on from that copy), "score_every_epoch". Everything else is as there: soft targets, cross-entropy, the learning
rate up over a tenth of the steps and down to nothing after it, the scores of the "score" parts after every epoch.
"rank_weight" adds, for the pairs of one question that stand in a batch together, how well they are in order (RankNet,
Burges et al. 2005, with the difference of the teacher's grades as the target).
"""
from __future__ import annotations

import json
import math
from pathlib import Path
import random
import sys
import time

import numpy as np
import torch
from torch.nn import functional as F
from tokenizers import BertWordPieceTokenizer

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from train_judge import Judge, join  # noqa: E402

ROUND = HERE.parent


def area(values: np.ndarray, truth: np.ndarray) -> float:
    order = values.argsort()
    ranks = np.empty(len(values))
    ranks[order] = np.arange(1, len(values) + 1)
    yes = truth.sum()
    return (ranks[truth].sum() - yes * (yes + 1) / 2) / (yes * (len(values) - yes))


def main() -> None:
    config = json.loads(Path(sys.argv[1]).read_text(encoding='utf-8'))
    name = config['name']
    device = torch.device(config.get('device', 'cuda' if torch.cuda.is_available() else 'cpu'))
    seed = config.get('seed', 21)
    random.seed(seed)
    torch.manual_seed(seed)
    log_file = ROUND / 'logs' / f'{name}.log'

    def log(*parts) -> None:
        with open(log_file, 'a', encoding='utf-8') as out:
            out.write(time.strftime('%H:%M:%S ') + ' '.join(str(part) for part in parts) + '\n')

    pairs = json.loads(Path(config['pairs']).read_text(encoding='utf-8'))
    if isinstance(pairs, dict):
        # Every question and every note once, and the pairs as [question, note, target, part].
        said, shown = pairs['questions'], pairs['passages']
        pairs = [dict(question=said[q], passage=shown[n], target=t, part=p) for q, n, t, p in pairs['pairs']]
    base = Path(config['base'])
    tokenizer = BertWordPieceTokenizer(config.get('vocab') or str(base / 'vocab.txt'), lowercase=True)

    def cut(texts: list[str]) -> list[list[int]]:
        return [entry.ids for entry in tokenizer.encode_batch(texts, add_special_tokens=False)]

    passages_of = sorted({pair['passage'] for pair in pairs})
    pieces_of = dict(zip(passages_of, cut(passages_of)))
    questions = cut([pair['question'] for pair in pairs])
    joined = [join(q, pieces_of[pair['passage']], config.get('length', 160)) for q, pair in zip(questions, pairs)]
    targets = torch.tensor([pair['target'] for pair in pairs], dtype=torch.float32, device=device)
    train_rows = [row for row, pair in enumerate(pairs) if pair['part'] in config['train']]
    score_rows = [row for row, pair in enumerate(pairs) if pair['part'] in config['score']]
    groups: dict[str, list[int]] = {}
    for row in train_rows:
        groups.setdefault(pairs[row]['question'], []).append(row)
    group_rows = list(groups.values())
    number_of = {}
    for number, rows in enumerate(group_rows):
        for row in rows:
            number_of[row] = number

    judge = Judge(dropout=config.get('dropout', 0.1))
    judge.load(base / 'model.safetensors' if base.is_dir() else base)
    judge.to(device)
    log(f'{device}: {len(train_rows)} pairs of {len(group_rows)} questions to learn from, {len(score_rows)} to score, '
        f'mean pieces {np.mean([len(i) for i, _ in joined]):.0f}')

    def batch_of(rows: list[int]):
        longest = max(len(joined[row][0]) for row in rows)
        ids = torch.zeros((len(rows), longest), dtype=torch.long)
        kinds = torch.zeros_like(ids)
        mask = torch.zeros_like(ids)
        for at, row in enumerate(rows):
            pieces, sides = joined[row]
            ids[at, :len(pieces)] = torch.tensor(pieces)
            kinds[at, :len(sides)] = torch.tensor(sides)
            mask[at, :len(pieces)] = 1
        return ids.to(device), kinds.to(device), mask.to(device)

    @torch.no_grad()
    def score() -> np.ndarray:
        judge.eval()
        out = np.full(len(pairs), np.nan, dtype=np.float32)
        order = sorted(score_rows, key=lambda row: len(joined[row][0]))
        for start in range(0, len(order), 24):
            rows = order[start:start + 24]
            out[rows] = judge(*batch_of(rows)).float().cpu().numpy()
        return out

    truth = np.array([pairs[row]['target'] for row in score_rows]) >= 0.5

    batch = config.get('batch', 16)
    epochs = config.get('epochs', 1)
    rate = config.get('rate', 3e-5)
    rank_weight = config.get('rank_weight', 0.0)
    decay = [p for n, p in judge.named_parameters() if p.ndim > 1 and 'norm' not in n]
    plain = [p for n, p in judge.named_parameters() if not (p.ndim > 1 and 'norm' not in n)]
    optimizer = torch.optim.AdamW([{'params': decay, 'weight_decay': 0.01}, {'params': plain, 'weight_decay': 0.0}], lr=rate)

    def batches_of(epoch: int) -> list[list[int]]:
        """The pairs of a question stay together, so that their order can be learned; whole questions are shuffled."""
        shuffled = list(range(len(group_rows)))
        random.Random(seed * 1000 + epoch).shuffle(shuffled)
        found, now = [], []
        for number in shuffled:
            rows = group_rows[number]
            if now and len(now) + len(rows) > batch:
                found.append(now)
                now = []
            now = now + rows
            while len(now) > batch:
                found.append(now[:batch])
                now = now[batch:]
        if now:
            found.append(now)
        return found

    # The card holds sixteen pairs at a time: the gradients of a few such batches are added up for one step.
    together = config.get('accumulate', 1)
    plan = []
    for epoch in range(epochs):
        small = batches_of(epoch)
        plan.append([small[at:at + together] for at in range(0, len(small), together)])
    steps = sum(len(epoch_batches) for epoch_batches in plan)
    if config.get('most_steps'):
        steps = min(steps, config['most_steps'])
    warm = max(1, steps // 10)
    schedule = torch.optim.lr_scheduler.LambdaLR(
        optimizer, lambda step: (step + 1) / warm if step < warm else max(0.0, (steps - step) / max(1, steps - warm)))
    kept = ROUND / 'models' / name / 'kept.pt'
    kept.parent.mkdir(parents=True, exist_ok=True)
    done = 0
    if config.get('resume') and kept.exists():
        held = torch.load(kept, map_location=device, weights_only=True)
        judge.load_state_dict(held['judge'])
        optimizer.load_state_dict(held['optimizer'])
        schedule.load_state_dict(held['schedule'])
        done = held['done']
        log(f'goes on from step {done}')
    elif config.get('score_before', True):
        before = score()
        np.save(ROUND / 'runs' / f'{name}-epoch0.npy', before)
        log(f'before training: area {area(before[score_rows], truth):.4f}')

    started, step, running = time.time(), 0, []
    for epoch, epoch_batches in enumerate(plan):
        for small_batches in epoch_batches:
            if step >= steps:
                break
            step += 1
            if step <= done:
                continue
            judge.train()
            optimizer.zero_grad()
            many = sum(len(rows) for rows in small_batches)
            for rows in small_batches:
                says = judge(*batch_of(rows))
                wanted = targets[rows]
                loss = F.binary_cross_entropy_with_logits(says, wanted)
                running.append(float(loss))
                if rank_weight:
                    numbers = torch.tensor([number_of[row] for row in rows], device=device)
                    same = numbers[:, None] == numbers[None, :]
                    better = (wanted[:, None] - wanted[None, :]) > 0.1
                    chosen = same & better
                    if chosen.any():
                        apart = says[:, None] - says[None, :]
                        by = (wanted[:, None] - wanted[None, :])[chosen]
                        loss = loss + rank_weight * (F.softplus(-apart[chosen]) * by).sum() / by.sum()
                (loss * (len(rows) / many)).backward()
            torch.nn.utils.clip_grad_norm_(judge.parameters(), 1.0)
            optimizer.step()
            schedule.step()
            if step % config.get('log_every', 100) == 0:
                log(f'step {step} of {steps}, loss {np.mean(running):.4f}, {time.time() - started:.0f} s')
                running = []
            if step % config.get('keep_every', 500) == 0:
                torch.save(dict(judge=judge.state_dict(), optimizer=optimizer.state_dict(),
                                schedule=schedule.state_dict(), done=step), kept.with_suffix('.new'))
                kept.with_suffix('.new').replace(kept)
        if step > done:
            # The weights first: a card that also draws the screen can be taken away in the middle of the scoring.
            judge.to('cpu')
            judge.save(ROUND / 'models' / name)
            judge.to(device)
            log(f'epoch {epoch + 1}: the weights are kept')
            scores = score()
            np.save(ROUND / 'runs' / f'{name}-epoch{epoch + 1}.npy', scores)
            if len(score_rows):
                log(f'epoch {epoch + 1}: area {area(scores[score_rows], truth):.4f}')
    log('done')


if __name__ == '__main__':
    main()
