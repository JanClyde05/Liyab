"""Round 22, the fourth sealed set. Written on 26 December 2026, before the program it judges was frozen.

Twelve people and twelve situations that no earlier prompt used. The app and the prompt are those of the third set, word for
word, so that the two can be laid side by side. The questions are saved unread and asked once, of the frozen program. They
are a language model's idea of what people ask, and not what real students asked: every report says so.
"""
from __future__ import annotations

from sealed_22 import APP, PROMPT

PEOPLE = [
    "a mechanical engineering student who has to read a strain gauge for a laboratory report",
    "a librarian who helps a club of children with these boards and is one lesson ahead of them",
    "a musician who builds a pedal whose light follows the beat",
    "an electrician who knows wires and fuses well and calls every program a setting",
    "a game developer who knows C# and is impatient",
    "a grandmother who got the board from her grandson and writes whole, polite sentences",
    "a student of nursing who has to build a simple display of a heartbeat for a course",
    "a carpenter who wants the dust collector of his workshop to start by itself",
    "an exchange student from Japan whose English is careful and short",
    "a geology student who will leave a logger on a hillside through the rainy season",
    "a young programmer of Python who has just finished a first course and is proud of it",
    "the owner of a sari-sari store who wants a bell and a light when the door of the freezer stays open",
]
SITUATIONS = [
    "the day after the first success, wanting to change something small",
    "joining a second part, and the first one no longer works",
    "a red message after pressing Verify that they do not understand",
    "reading a value, and something has to happen when it is too high or too low",
    "the computer does not see the board, or sees it and cannot put the program on it",
    "making the thing run for days without the computer",
    "copying lines from somewhere on the internet into the sketch",
    "getting a value onto a phone or a web page",
    "explaining to somebody else what the project does and how it works",
    "wondering what a word, a sign or a button in the app means",
    "something moves, turns or makes a sound, and not the way it should",
    "late in the evening, tired, with a last question before bed",
]


def jobs() -> list[tuple[int, int]]:
    """Every person once in every situation."""
    return [(person, situation) for person in range(len(PEOPLE)) for situation in range(len(SITUATIONS))]


def prompt(person: int, situation: int) -> str:
    return PROMPT.format(app=APP, person=PEOPLE[person], situation=SITUATIONS[situation])
