"""Round 20: what a student would type that a step of a lesson answers (doc2query, Nogueira and Lin 2019).

One call for each of the 405 lessons. The teacher sees the lesson word for word and writes, for every step that answers
something by itself, two to four questions; and four for the whole lesson, as step 0. A second pass (grade_steps in
round_tools_2.py) throws out what the step does not answer (Doc2Query--, Gospodinov, MacAvaney and Macdonald 2023).
"""
from __future__ import annotations

import re

PROMPT = """A desktop app teaches people to program microcontroller boards (ESP32, RP2040, STM32) with Rust. It has a box where a student types a question. One of its lessons is called "{title}". It is about this: {about}
The steps of the lesson, word for word:
{steps}

First: for every step whose words by themselves answer something a student would type into the box, write two to four such questions. Ask for exactly what those words give, nothing more. Vary them: one of two or three words, one whole sentence, and one in other words than the step uses. Leave a step out when its words only tell the student to do something, only speak of what is on the screen at that moment, or only ask something.
Then: write four things a student would type who needs this whole lesson, and give them the step number 0.
Reply with one line for each question and nothing else, in this form: step number | question
Do not search the web and do not explain anything."""


def prompt(lesson: dict) -> str:
    steps = "\n".join(f"{number} | {step['say']}" for number, step in enumerate(lesson["step"], 1))
    return PROMPT.format(title=lesson["title"], about=lesson["about"], steps=steps)


def read(body: str, count: int) -> list[tuple[int, str]]:
    """[(step from 1, or 0 for the lesson, question)]; a line that cannot be read is left out."""
    found = []
    for line in body.splitlines():
        match = re.match(r"^\W*(\d+)\s*\|\s*(.+?)\s*$", line)
        if not match:
            continue
        number = int(match.group(1))
        question = match.group(2).strip(" *`\"").strip()
        if number <= count and 3 <= len(question) <= 200:
            found.append((number, question))
    return found
