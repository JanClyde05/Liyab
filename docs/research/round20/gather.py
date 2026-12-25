"""Round 20: more questions to learn from, and the prompts that ask a language model for them.

Not a test set. What is asked here is graded by the teacher (teacher.py) and learned from. The sealed set of the
round has another list of students, other groups of lessons and a prompt of its own.
"""
from __future__ import annotations

import re

STUDENTS = [
    "a first-year electronics student in the Philippines who types in a mix of Tagalog and English, as Filipino students text (Taglish)",
    "a student who types only two to five words, like into a search box",
    "a student whose program does not do what it should and who describes what is seen on the board",
    "a student who has just met an error of the compiler or of the upload and repeats a part of it",
    "a third-year student building a thesis with sensors, a display and Wi-Fi, short of time",
    "a first-year student who has never programmed and does not know the names of things",
    "an Arduino user who looks for the Rust way of something known from Arduino",
    "a student preparing for an exam who asks what the difference between two things is, and why",
]
PROMPT = (
    "You are writing training data for a teaching assistant inside a beginner IDE for programming microcontrollers "
    "(ESP32, Raspberry Pi RP2040, STM32) in Rust. The IDE has its own simple library in the style of Arduino. These "
    "are some of its lessons: {titles}. Imagine {student}. Write 25 questions this person would type to the assistant "
    "about these lessons and what comes up around them: what a thing is, how to do something, why something happens or "
    "fails, which part or way to choose, how much or how many. Use this person's own words, as people type, with a few "
    "typos and no politeness. Do not name the lessons. Do not write answers. Do not search the web. Output one question "
    "per line and nothing else."
)
OF_NOTES = (
    "Subjects that a teaching assistant for programming microcontrollers (ESP32, Raspberry Pi RP2040, STM32) in Rust "
    "can explain:\n\n{subjects}\n\n"
    "Write training questions for it. For EACH of the {count} subjects write FOUR new questions, as a student would type "
    "them who needs exactly that and does not know what it is called:\n"
    "a) one of two to five words;\n"
    "b) one whole sentence in everyday language;\n"
    "c) one that tells what goes wrong, or what the student wants to build;\n"
    "d) one the way a Filipino student texts, mixing Tagalog and English.\n"
    "Do not copy the subject's own words or the questions above. No answers. Do not search the web.\n"
    "Output {lines} lines and nothing else, each in the form: number of the subject | question"
)
QUOTES = '"\'\u201c\u201d\u2018\u2019'
START = re.compile(r'^\s*(?:[-*\u2022]+\s+|\d+[.)]\s+)?[' + re.escape(QUOTES) + r']*\s*')
END = re.compile(r'\s*[' + re.escape(QUOTES) + r']*\s*$')
LINKS = ("http://", "https://", "www.")


def key_of(question: str) -> str:
    return re.sub(r"[^a-z0-9]", "", question.lower())


def clean(line: str) -> str | None:
    line = " ".join(END.sub("", START.sub("", line)).split())
    if not 4 <= len(line) <= 200 or any(mark in line.lower() for mark in LINKS):
        return None
    return line


def questions_of(answer: str) -> list[str]:
    return [line for line in map(clean, answer.split("\n")) if line]


def of_notes(answer: str, count: int) -> list[tuple[int, str]]:
    found = []
    for line in answer.split("\n"):
        number, bar, question = line.strip().strip("|").partition("|")
        number = number.strip(" *`.")
        question = clean(question.split("|")[-1]) if bar else None
        if question and number.isdigit() and 1 <= int(number) <= count:
            found.append((int(number) - 1, question))
    return found


def groups(titles: list[str], size: int, seed: int) -> list[list[str]]:
    """The lessons in groups that lie side by side in the course, beginning at another place for each seed."""
    shift = seed % size
    head = [titles[:shift]] if shift else []
    return head + [titles[at:at + size] for at in range(shift, len(titles), size)]
