"""Whole sentences: how the step of `tutor/known/sentences.rs` was made, and the signs that `choose.py` counts (Round 29).

    python -B sentences.py wrap QUESTIONS.json WRAPPED.json       (needs a teacher: see `ask_the_teacher`)
    python -B sentences.py step CORE FOLDER                       writes answers/sentence-step.bin

A judge of its own for sentences, taught on wrapped ones alone, stood here in the first half of the round. `choose.py` has taken its place.

FOLDER holds what the encoder of the program made of the texts, rows of length one (`assets/lia-sense.bin` has its weights):

    wrapped.json, wrapped-sentences.npy   [[question, sentence, manner], ...] and the numbers of the sentences

A sentence is written round a stored question, so which one it asks for is known.
"""

import json
import math
from pathlib import Path
import random
import subprocess
import sys

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round28"))
import known_bank

WIDTH = 384
LOOKED_AT, WEIGHED = 60, 5


def unit(rows):
    return rows / np.maximum(np.linalg.norm(rows, axis=1, keepdims=True), 1e-9)


def numbers_of(path, magic):
    """The header of a file of numbers, and the bytes behind it."""
    raw = Path(path).read_bytes()
    assert raw[:8] == magic, path
    length = int.from_bytes(raw[8:12], "little")
    return json.loads(raw[12 : 12 + length]), raw[12 + length :]


class Stored:
    """All that is stored: the forms of the bank and the ways the notes are asked for, with their numbers as the program multiplies them."""

    def __init__(self, core):
        core = Path(core)
        entries = known_bank.read_entries(core / "answers" / "known.tsv")
        self.texts, self.owners = [], []
        for at, entry in enumerate(entries):
            for form in entry[1].split("|"):
                self.texts.append(form)
                self.owners.append(("entry", at))
        self.first_note = len(self.texts)
        _, body = numbers_of(core / "answers" / "known.bin", b"LROW0001")
        rows = np.frombuffer(body, dtype=np.uint8).reshape(-1, 4 + WIDTH // 2)
        steps = rows[:, :4].copy().view(np.float32)
        halves = np.concatenate([rows[:, 4:] & 15, rows[:, 4:] >> 4], axis=1).astype(np.float32) - 7.0
        header, body = numbers_of(core / "answers" / "declared.bin", b"LDEC0001")
        ways = np.frombuffer(body, dtype=np.float16).reshape(-1, WIDTH).astype(np.float32)
        # The ways themselves are told by the program: `liyab-check declared --texts` with the notes as they are.
        checker = next((core.parents[1] / "target" / "release").glob("liyab-check*.exe"), None) or core.parents[1] / "liyab-check.exe"
        told = json.loads(subprocess.run([str(CHECKER or checker), "declared", "--texts"], capture_output=True, text=True, encoding="utf-8", check=True).stdout)
        assert len(told) == len(ways) == len(header["of"]), "answers/declared.bin is of other notes"
        self.texts += [way for _, way in told]
        self.owners += [("note", owner) for owner, _ in told]
        self.vectors = np.concatenate([halves * steps, ways])
        self.model = header["model"]
        self.places = {}
        for at, text in enumerate(self.texts):
            self.places.setdefault(text, at)


CHECKER = None


def step_of(core):
    """The step as the program reads it, the numbers themselves included."""
    _, body = numbers_of(Path(core) / "answers" / "sentence-step.bin", b"LSTEP001")
    rows = np.frombuffer(body, dtype=np.uint8).reshape(WIDTH, 4 + WIDTH)
    scale = rows[:, :4].copy().view(np.float32)
    return np.eye(WIDTH, dtype=np.float32) + rows[:, 4:].copy().view(np.int8).astype(np.float32) * scale


def candidates(stored, vector, raw, count=WEIGHED):
    """The entries and notes whose questions lie nearest: owner to [place of the form, second nearness, nearness, nearness before the step]."""
    near = stored.vectors @ vector
    top = np.argpartition(-near, LOOKED_AT)[:LOOKED_AT]
    found = {}
    for place in top[np.argsort(-near[top])]:
        owner = stored.owners[place]
        if owner in found:
            if found[owner][1] is None:
                found[owner][1] = float(near[place])
        else:
            found[owner] = [int(place), None, float(near[place]), float(raw @ stored.vectors[place])]
    return dict(list(found.items())[:count])


def hers_of(picker, raw):
    return float(np.clip(np.array(picker.file["hers"]) @ raw + picker.file["hers_bias"], -8.0, 8.0))


def signs_of(picker, stored, sentence, raw, found):
    """The 35 signs of the judge for short questions, and three more, for each candidate."""
    hers = hers_of(picker, raw)
    rows = []
    for owner, (place, second, near, raw_near) in found.items():
        others = sorted((one[2] for other, one in found.items() if other != owner), reverse=True)
        others = [others[0] if others else 0.5, others[1] if len(others) > 1 else 0.5]
        text = stored.texts[place]
        signs = picker.signs(sentence, text, near, others, second if second is not None else near - 0.1, hers)
        rows.append(list(signs) + [raw_near, float(place >= stored.first_note), math.log1p(len(text.split()))])
    return rows


def halves_of(count):
    """Which examples are to learn from and which are held out: always the same ones."""
    order = np.random.default_rng(29).permutation(count)
    cut = int(0.8 * count)
    return order[:cut], order[cut:]


def step(core, folder):
    """Teaches the step with `train_step.py`, brings it to whole numbers, and writes answers/sentence-step.bin."""
    core, folder, stored = Path(core), Path(folder), Stored(core)
    wrapped = json.loads((folder / "wrapped.json").read_text(encoding="utf-8"))
    sentences = unit(np.load(folder / "wrapped-sentences.npy").astype(np.float32))
    places = [stored.places[question] for question, _, _ in wrapped]
    names = {owner: at for at, owner in enumerate(dict.fromkeys(stored.owners))}
    owners = np.array([names[owner] for owner in stored.owners])
    train, test = halves_of(len(wrapped))
    vectors = unit(stored.vectors)
    np.savez(folder / "step-data.npz", x=sentences, y=vectors[places], owner=owners[places], train=train, test=test)
    np.save(folder / "stored-vectors.npy", vectors)
    np.save(folder / "stored-owners.npy", owners)
    script = Path(__file__).resolve().parent / "train_step.py"
    subprocess.run([sys.executable, "-B", str(script), *(str(folder / name) for name in ("step-data.npz", "stored-vectors.npy", "stored-owners.npy", "step.npz"))], check=True)
    line = np.load(folder / "step.npz")["line.weight"].astype(np.float32)
    scale = np.maximum(np.abs(line).max(axis=1), 1e-9) / 127.0
    whole = np.clip(np.round(line / scale[:, None]), -127, 127).astype(np.int8)
    header = json.dumps({"model": stored.model}, separators=(",", ":")).encode()
    body = b"".join(np.float32(scale[row]).tobytes() + whole[row].tobytes() for row in range(WIDTH))
    (core / "answers" / "sentence-step.bin").write_bytes(b"LSTEP001" + len(header).to_bytes(4, "little") + header + body)


def ask_the_teacher(request):
    raise SystemExit("put the call to your teacher here; the requests of Round 29 are WRAPPED and MANNERS in teacher_requests.py")


if __name__ == "__main__":
    task, *words = sys.argv[1:]
    if words and words[-1].startswith("--checker="):
        CHECKER = words.pop().split("=", 1)[1]
    {"step": step}.get(task, lambda *_: ask_the_teacher(""))(*words)
