"""Round 20: the teacher that grades (question, note) pairs.

The teacher is the web-search assistant, told not to search: one note a call, at most twelve questions. The wording
was settled on 166 hard pairs of Rounds 17 to 19 (82.5 % agreement with the hand grades, kappa 0.65, no grade missing;
with 39 questions a call it was 78 % and 0.56, and 25 grades were missing). Do not change a word of RULES without a new trial.
The calls themselves are made from the study session; this file holds the wording, what a note looks like, and how a
reply is read.
"""
from __future__ import annotations

import re

RULES = """You are grading an offline help assistant inside a school app where students program microcontrollers (ESP32, RP2040, STM32) in Rust. Do not search the web and do not cite anything: judge only from the text below.
You get one help note, word for word as a student sees it, and numbered questions that students typed. For every question decide what happens if this note is the only reply the student gets.
Grade 2: the note gives the thing that was asked, or its main part, correctly.
Grade 1: the note is about the same subject, but the thing asked is not in it.
Grade 0: the note is about something else, or it would mislead.
Be strict about the thing asked: a question that asks why, how to, which one, how many, how to fix, or for a difference needs exactly that. A note may answer in other words than the question uses, and it need not say more than the main part.
Reply with one line for each question, in the same order, and nothing else, in this form:
number | first three words of the question | grade | at most eight words on what the note gives or lacks
"""

CODE_LIMIT = 700
AT_MOST = 12


def note_as_seen(note: dict, code_limit: int = CODE_LIMIT) -> str:
    """The note as a student sees it: title, text, and the lines or the program under it."""
    parts = [f"TITLE: {note['title']}", f"TEXT: {note['say']}"]
    if note.get('more'):
        label = 'PROGRAM SHOWN WITH IT' if note.get('put') else 'LINES SHOWN UNDER IT'
        parts.append(label + ':\n' + note['more'].strip()[:code_limit])
    return '\n'.join(parts)


def prompt(note: dict, items: list[tuple[int, str]]) -> str:
    """One call: the rules, one note, and up to AT_MOST numbered questions."""
    parts = [RULES, '=== NOTE ===', note_as_seen(note), '=== QUESTIONS ===']
    parts.extend(f'{number} | {question}' for number, question in items)
    parts.append('=== NOW THE LINES, ONE FOR EACH NUMBER ===')
    return '\n'.join(parts)


def read(body: str) -> dict[int, tuple[int, str]]:
    """{number: (grade, reason)} from a reply; a line that cannot be read is left out, never guessed."""
    found = {}
    for line in body.splitlines():
        cells = [cell.strip(' *`') for cell in line.strip().strip('|').split('|')]
        if len(cells) >= 3 and re.fullmatch(r'\d+', cells[0]):
            grade = next((cell for cell in cells[1:] if re.fullmatch(r'(?:grade\s*)?[012]', cell.lower())), None)
            if grade:
                found[int(cells[0])] = (int(grade[-1]), cells[-1])
    return found
