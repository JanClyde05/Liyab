"""Round 20: teaches the small sentence encoder which note helps with which question.

The teacher's grades (0, 1, 2, two passes, calibrated on hand grades) are the soft targets. For every
question of a batch the student spreads its attention over the notes of the batch, and is asked to
spread it as the teacher does (a listwise softmax, Hinton et al. 2015; Lin et al. 2021). Questions that
the same note helps with are pulled together, because the app compares questions with questions too.

    python train_encoder.py FOLDER_OF_THE_MODEL OUT_FOLDER [--steps N] [--without-pieces a,b,c] [--seed S]

Reads data/encoder-train.json (written by the study session): questions of the pool only.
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

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from bert import Encoder  # noqa: E402

DATA = HERE.parent / "data"


def option(name: str, default: str) -> str:
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def main() -> None:
    folder, out = Path(sys.argv[1]), Path(sys.argv[2])
    steps = int(option("--steps", "1200"))
    seed = int(option("--seed", "20"))
    left_out = {int(piece) for piece in option("--without-pieces", "").split(",") if piece}
    questions_in_a_batch = 24
    temperature = 0.05
    random.seed(seed)
    torch.manual_seed(seed)
    torch.set_num_threads(int(option("--threads", "3")))

    data = json.loads((DATA / option("--data", "encoder-train.json")).read_text(encoding="utf-8"))
    notes: list[str] = data["notes"]
    declared: list[list[str]] = data["declared"]
    rows = [row for row in data["rows"] if row["piece"] not in left_out]
    helped = [row for row in rows if any(value >= 0.8 for _, value in row["labels"])]
    print(f"{len(rows)} questions, {len(helped)} with a note that helps, {len(notes)} notes", flush=True)
    by_note: dict[int, list[int]] = {}
    for at, row in enumerate(helped):
        for note, value in row["labels"]:
            if value >= 0.8:
                by_note.setdefault(note, []).append(at)

    encoder = Encoder(folder, project=False, length=int(option("--length", "96")))
    encoder.train()
    decay, plain = [], []
    for name, weight in encoder.named_parameters():
        (plain if weight.ndim == 1 or "norm" in name else decay).append(weight)
    optimizer = torch.optim.AdamW([{"params": decay, "weight_decay": 0.01}, {"params": plain, "weight_decay": 0.0}], lr=1.0)
    rate = float(option("--rate", "3e-5"))
    warm = max(20, steps // 12)

    def rate_at(step: int) -> float:
        if step < warm:
            return rate * (step + 1) / warm
        return rate * 0.5 * (1 + math.cos(math.pi * (step - warm) / max(1, steps - warm)))

    started = time.time()
    running: list[float] = []
    order: list[int] = []
    for step in range(steps):
        for group in optimizer.param_groups:
            group["lr"] = rate_at(step)
        while len(order) < questions_in_a_batch:
            fresh = list(range(len(helped)))
            random.shuffle(fresh)
            order.extend(fresh)
        chosen, order = order[:questions_in_a_batch], order[questions_in_a_batch:]
        batch_rows = [helped[at] for at in chosen]
        wanted_notes: list[int] = []
        partners: list[str] = []
        partner_notes: list[int] = []
        for at, row in zip(chosen, batch_rows):
            good = [note for note, value in row["labels"] if value >= 0.8]
            bad = [note for note, value in row["labels"] if value <= 0.2]
            best = random.choice(good)
            wanted_notes.append(best)
            wanted_notes.extend(random.sample(bad, min(1, len(bad))))
            others = [other for other in by_note[best] if other != at]
            if others and random.random() < 0.5:
                partners.append(helped[random.choice(others)]["question"])
            else:
                partners.append(random.choice(declared[best]))
            partner_notes.append(best)
        note_list = sorted(set(wanted_notes))
        place = {note: at for at, note in enumerate(note_list)}
        target = torch.zeros((len(batch_rows), len(note_list)))
        for r, row in enumerate(batch_rows):
            for note, value in row["labels"]:
                if note in place and value > 0.3:
                    target[r, place[note]] = value
        target = target / target.sum(1, keepdim=True).clamp(min=1e-6)
        asked = encoder(*encoder.batch([row["question"] for row in batch_rows]))
        answers = encoder(*encoder.batch([notes[note] for note in note_list]))
        beside = encoder(*encoder.batch(partners))
        to_notes = asked @ answers.T / temperature
        loss_notes = -(target * F.log_softmax(to_notes, dim=1)).sum(1).mean()
        # A partner that belongs to a note which helps this question too is no wrong one.
        same = torch.zeros((len(batch_rows), len(partners)))
        for r, row in enumerate(batch_rows):
            good = {note for note, value in row["labels"] if value >= 0.8}
            for c, note in enumerate(partner_notes):
                same[r, c] = float(note in good)
        same = same / same.sum(1, keepdim=True).clamp(min=1e-6)
        to_partners = asked @ beside.T / temperature
        loss_partners = -(same * F.log_softmax(to_partners, dim=1)).sum(1).mean()
        # The other way round: a declared question finds its note.
        partner_target = torch.tensor([place[note] for note in partner_notes])
        loss_declared = F.cross_entropy(beside @ answers.T / temperature, partner_target)
        loss = loss_notes + 0.5 * loss_partners + 0.5 * loss_declared
        optimizer.zero_grad()
        loss.backward()
        torch.nn.utils.clip_grad_norm_(encoder.parameters(), 1.0)
        optimizer.step()
        running.append(float(loss.detach()))
        if (step + 1) % 25 == 0:
            print(f"step {step + 1}/{steps} loss {np.mean(running[-25:]):.4f} {time.time() - started:.0f} s", flush=True)
        if (step + 1) % 300 == 0 and step + 1 < steps:
            encoder.save(out / f"step-{step + 1}")
    encoder.save(out)
    print(f"done in {time.time() - started:.0f} s", flush=True)


if __name__ == "__main__":
    main()
