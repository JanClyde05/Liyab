"""Round 20, second sealed set. Written on 24 December 2026, 23:20, before the program it judges was frozen.

Ten people and fourteen situations that no earlier prompt used, and no names of lessons in the prompt: the questions of the
first sealed set were asked round the titles of lessons, and so were those Lia was taught with. The questions are saved
unread, and asked once, of the frozen program. They are a language model's idea of what people ask, and not what real
students asked: every report says so.
"""
from __future__ import annotations

PEOPLE = [
    "a first-year electronics student in Davao who has used an Arduino once and writes short, plain English",
    "a hobbyist who builds a weather station for the balcony at weekends",
    "a graduate student in biology who needs a data logger for an experiment and has no time",
    "a mechanical engineering student who builds a small robot arm",
    "a firmware engineer who has written C for ten years and has to move a small project to Rust",
    "a farmer's son who wants to water plants by soil moisture and look at it on the phone",
    "a parent who helps a ten year old with a science fair",
    "a student who mixes Tagalog and English and types fast on a phone, with many short forms",
    "a repair technician who wants to read what a sensor bus says and print it",
    "a senior student who studies for an oral exam on embedded systems",
]
SITUATIONS = [
    "the first hour with the app and a new ESP32-C3 board, from opening the box to the first blinking light",
    "wiring a sensor and reading it for the first time",
    "a program that does not compile, and the messages on the screen",
    "a program that compiles and uploads, and then does the wrong thing",
    "getting the board onto the home network and showing something on a phone",
    "making two or three things happen at the same time",
    "running on a battery for weeks and keeping the measurements",
    "driving motors, servos, relays and strips of light",
    "trying to understand what Rust wants: owners, types, results, loops",
    "making a small gadget with a display, buttons and a knob",
    "looking under the hood: registers, interrupts, timers, memory",
    "getting a finished project ready to show, and writing about it",
    "bringing an Arduino sketch over to Rust, line by line",
    "choosing a board and parts, and reading datasheets",
]
PROMPT = (
    "People program microcontroller boards (ESP32, Raspberry Pi Pico, STM32) with Rust in a desktop app. It has an editor "
    "with a Verify and an Upload button, a serial monitor, a way to step through a program, lessons, libraries with simple "
    "words for common parts, and a box where a question can be typed.\n\n"
    "Who: {person}.\nWhat is going on: {situation}.\n\n"
    "Write the 16 questions this person types into the box in that time, in the order they come up. Write as this person "
    "would: some very short, some long, with the slips, the missing words and the mixed language of real typing. Each one "
    "has to make sense without the others. Do not search the web. One question a line, no numbers before them, no marks "
    "around them, and nothing else."
)


def jobs() -> list[tuple[int, int]]:
    """Every person once in every situation."""
    return [(person, situation) for person in range(len(PEOPLE)) for situation in range(len(SITUATIONS))]


def prompt(person: int, situation: int) -> str:
    return PROMPT.format(person=PEOPLE[person], situation=SITUATIONS[situation])
