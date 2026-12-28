"""
Which questions are about Liyab itself, and which note answers them.

Nobody outside asks about Liyab, so no collection of questions holds such ones, and the language model that wrote the
questions of her memory had a person with a board on the table in mind. Of 86,000 questions about 5,000 are about the
window, nearly all of them about ports and the serial monitor, and 14 ask who Lia is. So the net and the judge, which
learned from those, were sure in one of five such questions, and of 40 new ones she answered 12 to 17 at once.

What is trained here is one line for each note of the window (answers/window.toml) through the 384 numbers that the encoder
gives for a question, one more line for "none of these", and a softmax over them. That is 40 KB, and it takes less than a
thousandth of a second. The questions are those of training/taught.tsv, whose numbers stand in answers/taught.bin, and the
declared questions in answers/declared.bin. "None" learns from 16,000 questions about other things, and from all that the
first line took for its own by mistake.

    python docs/research/round24/in_window.py CHECKER [--write]

CHECKER is a liyab-check that was built with the notes as they are: it lists the declared questions. Without --write
nothing is changed. It needs numpy and scipy and takes about three minutes.
"""

import json
import re
import subprocess
import sys
import tomllib
from collections import Counter
from pathlib import Path

import numpy as np
from scipy.optimize import minimize

HERE = Path(__file__).resolve().parent
CORE = HERE.parents[2] / "crates" / "liyab-core"
ANSWERS = CORE / "answers"
WIDTH = 384

# The numbers of the encoder are small: they are taken this many times, so that the pull towards nought is the same for all.
SCALE = 6.0
STRENGTH = 3e-4
ROUNDS = 80
# What a question counts for: one of window-questions.tsv, one that a note declares, an older one of the memory, and one
# about something else, picked by chance or because it was taken for one about the window.
MINE, DECLARED, OLDER, OTHER, MISTAKEN = 2.0, 1.0, 0.6, 0.5, 1.0
MOST_OF_ONE_NOTE = 120
OTHERS = 16000
HELD_BACK = 15000

# Notes about Liyab to which nothing in the window leads.
BESIDE_THE_WINDOW = ["begin-rust", "how-from-arduino", "homework", "raspberry-computer", "why-rust"]


def with_head(path):
    """A file of numbers apart: its head and the bytes behind it."""
    raw = path.read_bytes()
    length = int.from_bytes(raw[8:12], "little")
    return json.loads(raw[12 : 12 + length]), raw[12 + length :]


def long_as_one(rows):
    return rows / np.linalg.norm(rows, axis=1, keepdims=True)


def questions_of_the_memory():
    """The graded questions, their grades, and their numbers: two in a byte, as `Coarse` of liyab-sense keeps them."""
    questions, grades = [], []
    for line in (CORE / "training" / "taught.tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            question, said = line.split("\t", 1)
            questions.append(question)
            grades.append({part.rsplit("=", 1)[0]: float(part.rsplit("=", 1)[1]) for part in said.split(",")})
    head, rest = with_head(ANSWERS / "taught.bin")
    assert head["asked"] == len(questions), "run liyab-check taught first"
    begin = 388 * len(head["notes"])
    table = np.frombuffer(rest[begin : begin + 196 * head["asked"]], dtype=np.uint8).reshape(-1, 196)
    step = np.frombuffer(table[:, :4].tobytes(), dtype=np.float32)
    pairs = table[:, 4:]
    numbers = np.concatenate([(pairs & 15).astype(np.int8) - 7, (pairs >> 4).astype(np.int8) - 7], axis=1)
    return questions, grades, long_as_one(numbers.astype(np.float32) * step[:, None]), head["model"]


def declared_questions(checker):
    listed = subprocess.run([checker, "declared", "--texts"], capture_output=True, text=True, encoding="utf-8", check=True)
    texts = json.loads(listed.stdout)
    head, rest = with_head(ANSWERS / "declared.bin")
    numbers = np.frombuffer(rest, dtype=np.float16).reshape(-1, WIDTH).astype(np.float32)
    assert len(numbers) == len(texts), "run liyab-check declared first"
    return texts, long_as_one(numbers), head["model"]


def fitted(features, labels, weights, classes):
    """The lines, a row for each class with what it adds by itself at the end."""
    count = len(features)
    features = features * SCALE
    wanted = np.zeros((count, classes), dtype=np.float32)
    wanted[np.arange(count), labels] = 1.0
    total = weights.sum()

    def loss_and_slope(flat):
        lines = flat.reshape(classes, WIDTH + 1).astype(np.float32)
        scores = features @ lines[:, :WIDTH].T + lines[:, WIDTH]
        scores -= scores.max(axis=1, keepdims=True)
        chances = np.exp(scores)
        chances /= chances.sum(axis=1, keepdims=True)
        loss = -(weights * np.log(chances[np.arange(count), labels] + 1e-12)).sum() / total
        difference = (chances - wanted) * weights[:, None] / total
        slope = np.empty_like(lines)
        slope[:, :WIDTH] = difference.T @ features + STRENGTH * lines[:, :WIDTH]
        slope[:, WIDTH] = difference.sum(axis=0)
        return float(loss + 0.5 * STRENGTH * float((lines[:, :WIDTH] ** 2).sum())), slope.reshape(-1).astype(np.float64)

    found = minimize(loss_and_slope, np.zeros(classes * (WIDTH + 1)), jac=True, method="L-BFGS-B", options={"maxiter": ROUNDS})
    lines = found.x.reshape(classes, WIDTH + 1).astype(np.float32)
    lines[:, :WIDTH] *= SCALE
    return lines


def chances_of(lines, features):
    scores = features @ lines[:, :WIDTH].T + lines[:, WIDTH]
    scores -= scores.max(axis=1, keepdims=True)
    chances = np.exp(scores)
    return chances / chances.sum(axis=1, keepdims=True)


def rounded(row):
    """A row as `Rounded` of liyab-sense keeps it: the size of a step, and 384 numbers in steps."""
    most = float(np.abs(row).max())
    step = np.float32(most / 127.0) if most > 0 else np.float32(1.0)
    scaled = row.astype(np.float32) / step
    steps = np.sign(scaled) * np.floor(np.abs(scaled) + 0.5)
    return step.tobytes() + np.clip(steps, -128, 127).astype(np.int8).tobytes()


def main():
    checker = sys.argv[1]
    chance = np.random.default_rng(28)
    questions, grades, numbers, model = questions_of_the_memory()
    texts, declared_numbers, declared_model = declared_questions(checker)
    assert model == declared_model, "two encoders"

    things = tomllib.loads((ANSWERS / "window.toml").read_text(encoding="utf-8"))["thing"]
    names = sorted({thing["note"] for thing in things} | set(BESIDE_THE_WINDOW))
    place_of = {name: place for place, name in enumerate(names)}
    none = len(names)

    mine = {}
    for line in (HERE / "window-questions.tsv").read_text(encoding="utf-8").splitlines():
        if line and not line.startswith("#"):
            note, question = line.split("\t", 1)
            mine[question.lower()] = note
    is_mine = np.array([question.lower() in mine for question in questions])
    best = [max(grade, key=grade.get) for grade in grades]
    of_the_window = np.array([note in place_of for note in best])
    surely = np.array([grade[note] >= 0.8 for grade, note in zip(grades, best)])
    # What a note of the window half answers is neither a yes nor a clean no.
    half = np.array([any(value >= 0.35 and note in place_of for note, value in grade.items()) for grade in grades])

    of_mine = np.where(is_mine)[0]
    older, taken = [], Counter()
    for place in chance.permutation(np.where(~is_mine & of_the_window & surely)[0]):
        if taken[best[place]] < MOST_OF_ONE_NOTE:
            taken[best[place]] += 1
            older.append(place)
    others = chance.permutation(np.where(~is_mine & ~of_the_window & ~half)[0])
    picked, held_back, searched = others[:OTHERS], others[OTHERS : OTHERS + HELD_BACK], others[OTHERS + HELD_BACK :]
    declared = [place for place, (owner, _) in enumerate(texts) if owner in place_of]
    print(f"{none} notes, {len(of_mine)} questions of window-questions.tsv, {len(older)} older ones, {len(declared)} declared, {len(picked)} about other things")

    features = np.concatenate([numbers[older], numbers[picked], declared_numbers[declared]])
    labels = np.concatenate([
        [place_of[best[place]] for place in older],
        np.full(len(picked), none),
        [place_of[texts[place][0]] for place in declared],
    ]).astype(int)
    weights = np.concatenate([np.full(len(older), OLDER), np.full(len(picked), OTHER), np.full(len(declared), DECLARED)])
    my_labels = np.array([place_of[mine[questions[place].lower()]] for place in of_mine])

    def trained(mistaken, places):
        return fitted(
            np.concatenate([features, numbers[mistaken], numbers[of_mine[places]]]),
            np.concatenate([labels, np.full(len(mistaken), none), my_labels[places]]),
            np.concatenate([weights, np.full(len(mistaken), MISTAKEN), np.full(len(places), MINE)]).astype(np.float32),
            none + 1,
        )

    every = np.arange(len(of_mine))
    mistaken = np.array([], dtype=int)
    for _ in range(2):
        lines = trained(mistaken, every)
        taken_wrongly = searched[chances_of(lines, numbers[searched])[:, :none].max(axis=1) >= 0.25]
        mistaken = np.union1d(mistaken, taken_wrongly).astype(int)
    lines = trained(mistaken, every)
    print(f"{len(mistaken)} of {len(searched)} about other things were taken for the window, and are taught as none")

    fold = chance.integers(0, 5, len(of_mine))
    seen = np.zeros((len(of_mine), none + 1), dtype=np.float32)
    for one in range(5):
        seen[fold == one] = chances_of(trained(mistaken, every[fold != one]), numbers[of_mine[fold == one]])
    away = chances_of(lines, numbers[held_back])
    for bar in (0.3, 0.4, 0.45, 0.5, 0.6, 0.7):
        first = seen[:, :none].argmax(axis=1)
        said = (seen[:, :none].max(axis=1) >= bar) & (seen.argmax(axis=1) != none)
        right = sum(grades[of_mine[place]].get(names[first[place]], 0.0) >= 0.5 for place in np.where(said)[0])
        wrong = int(((away[:, :none].max(axis=1) >= bar) & (away.argmax(axis=1) != none)).sum())
        print(f"from {bar:.2f}: {said.sum()} of {len(of_mine)} said, {right / max(said.sum(), 1):.1%} of them right; {wrong} of {len(held_back)} about other things")

    if "--write" in sys.argv:
        head = json.dumps({"model": model, "names": names, "adds": [float(value) for value in lines[:, WIDTH]]}).encode()
        body = b"".join(rounded(row[:WIDTH]) for row in lines)
        path = ANSWERS / "in-window.bin"
        path.write_bytes(b"LSUB0001" + len(head).to_bytes(4, "little") + head + body)
        print(f"{path.name}: {path.stat().st_size} bytes")


if __name__ == "__main__":
    main()
