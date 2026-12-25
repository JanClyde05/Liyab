"""Round 21: sixty thousand questions more, of two hundred people in a hundred and eighty situations.

With the questions of forty-two people in the bank, six others are answered at once in 39 of 100 cases with nine in ten
helping, 27 without them; and in 32 when they also ask in situations that are not in the bank. So what a new question lies
beside is worth more than any training, and there is no end of it in sight yet. The people and the situations are a
language model's own (data/people-24.json), written without a word of what was sealed.
"""
from __future__ import annotations

import json
from pathlib import Path

import people_22

HERE = Path(__file__).resolve().parent.parent
LISTS = json.loads((HERE / "data" / "people-24.json").read_text(encoding="utf-8"))
PEOPLE, SITUATIONS = LISTS["people"], LISTS["situations"]


def jobs(how_many: int, seed: int = 2400) -> list[tuple[int, int]]:
    order = people_22.np.random.default_rng(seed)
    pairs = [(person, situation) for person in range(len(PEOPLE)) for situation in range(len(SITUATIONS))]
    order.shuffle(pairs)
    return [tuple(int(part) for part in pair) for pair in pairs[:how_many]]


def prompt(person: int, situation: int) -> str:
    return people_22.PROMPT.format(app=people_22.APP, person=PEOPLE[person], situation=SITUATIONS[situation])
