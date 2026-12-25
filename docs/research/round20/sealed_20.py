"""Round 20: the sealed set. Written before the program was frozen, used after it.

Other people than in gather.py and gather_3.py, another prompt, other groups of lessons. The questions are saved
unread. They are a language model's idea of what people ask, and not what real students asked: every report says so.
"""
from __future__ import annotations

import gather

PEOPLE = [
    "a member of a school robotics club who is building a line follower and has little patience",
    "a nursing student who has to make a small health gadget for a course and finds electronics frightening",
    "an electronics technician with twenty years at the bench who has never written Rust",
    "a student in Quezon City who types in Taglish on the phone, late at night before the defense of a project",
    "a web developer who wants live numbers from a board on a page",
    "somebody who runs small things outdoors on batteries",
    "a curious twelve year old",
    "a teacher who prepares a lab sheet and asks precisely",
    "a student who has a message on the screen or something odd on the bench and asks about it",
    "somebody who comes back to a project after two months and has forgotten what things are called",
]
PROMPT = (
    "A desktop app teaches people to program microcontroller boards (ESP32, Raspberry Pi Pico, STM32) with Rust. It has a "
    "box where they type a question and get a short answer from its notes. Some of what the app teaches: {titles}.\n\n"
    "Picture {person}, one evening with this app. Write down the 20 things this person types into the box that evening, "
    "each standing for itself, on these subjects and on what comes up around them. Real people are uneven: some of the "
    "20 are two words, some a whole sentence, some have a slip in them, a few are a little beside the point. Do not "
    "number them, do not repeat the names above word for word, write no answers and do not search the web. One a line, "
    "nothing else."
)


def jobs(titles: list[str], size: int = 6) -> list[tuple[int, int, list[str]]]:
    """Every group of lessons once for two of the ten people."""
    groups = gather.groups(titles, size, seed=4)
    return [(number, person, names) for number, names in enumerate(groups) for person in ((number * 3) % 10, (number * 3 + 5) % 10)]
