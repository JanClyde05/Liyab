"""Round 20: a small turn of the question's numbers, learned for finding the step of a lesson.

The encoder was taught on questions and notes. Lesson steps are other texts: a piece of a demonstration. This learns
q + q A B (rank 32 or 64, beginning at nothing) from the questions the teacher wrote for the steps, against all other
steps, and says what it brings on lessons that were kept out. Nothing here is asked of the sealed set.
"""
import json
import sys
from pathlib import Path

import numpy as np
import torch

HERE = Path(__file__).resolve().parent.parent
torch.manual_seed(7)
torch.set_num_threads(3)

packed = np.load(HERE / "vectors" / "lesson-pairs.npz")
questions = torch.tensor(packed["questions"], dtype=torch.float32)
steps = torch.tensor(packed["steps"], dtype=torch.float32)
step_lesson = torch.tensor(packed["step_lesson"], dtype=torch.long)
own_step = torch.tensor(packed["own_step"], dtype=torch.long)
own_lesson = step_lesson[own_step]


def measure(vectors, wanted_steps, wanted_lessons):
    scores = vectors @ steps.T
    count = int(step_lesson.max()) + 1
    best = torch.full((len(vectors), count), -9.0)
    best.scatter_reduce_(1, step_lesson.expand(len(vectors), -1), scores, reduce="amax")
    order = best.argsort(dim=1, descending=True)
    first = (order[:, 0] == wanted_lessons).float().mean().item()
    three = (order[:, :3] == wanted_lessons[:, None]).any(dim=1).float().mean().item()
    return round(first, 4), round(three, 4)


def train(rank, rows, epochs, temperature, decay, rate):
    down = torch.nn.Parameter(torch.randn(384, rank) * 0.02)
    up = torch.nn.Parameter(torch.zeros(rank, 384))
    optimizer = torch.optim.AdamW([down, up], lr=rate, weight_decay=decay)
    for _ in range(epochs):
        for part in torch.randperm(len(rows)).split(256):
            mine = rows[part]
            turned = torch.nn.functional.normalize(questions[mine] + questions[mine] @ down @ up, dim=1)
            scores = turned @ steps.T / temperature
            # Another step of the same lesson is not wrong: it is left out of the sum.
            same = step_lesson[None, :] == own_lesson[mine][:, None]
            same[torch.arange(len(mine)), own_step[mine]] = False
            loss = torch.nn.functional.cross_entropy(scores.masked_fill(same, -1e9), own_step[mine])
            optimizer.zero_grad()
            loss.backward()
            optimizer.step()
    return down.detach(), up.detach()


lessons = torch.randperm(int(step_lesson.max()) + 1)
folds = lessons.chunk(4)
print("as it is", measure(questions, own_step, own_lesson))
for rank, epochs, temperature, decay, rate in (
    (32, 6, 0.05, 0.05, 1e-3),
    (32, 15, 0.05, 0.05, 1e-3),
    (64, 15, 0.05, 0.2, 1e-3),
    (64, 30, 0.07, 0.5, 1e-3),
):
    results = []
    for fold in folds:
        kept_out = torch.isin(own_lesson, fold)
        down, up = train(rank, torch.nonzero(~kept_out).flatten(), epochs, temperature, decay, rate)
        mine = questions[kept_out]
        turned = torch.nn.functional.normalize(mine + mine @ down @ up, dim=1)
        results.append((*measure(mine, own_step[kept_out], own_lesson[kept_out]), *measure(turned, own_step[kept_out], own_lesson[kept_out])))
    print(rank, epochs, temperature, decay, "before and after, kept-out lessons:", np.mean(results, axis=0).round(4).tolist(), flush=True)
rank, epochs, temperature, decay, rate = 64, 15, 0.05, 0.2, 1e-3
down, up = train(rank, torch.arange(len(questions)), epochs, temperature, decay, rate)
np.savez(HERE / "vectors" / "lesson-adapter.npz", down=down.numpy(), up=up.numpy())
