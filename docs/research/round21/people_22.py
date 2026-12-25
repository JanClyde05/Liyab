"""Round 21: questions to learn from, from forty people in twenty-eight situations.

The second sealed set showed that questions that start from people are harder for Lia than questions that start from the
titles of lessons, and 24,000 of the 26,000 she was taught with start from titles. These start from people. None of the
people or situations of a sealed set is among them.
"""
from __future__ import annotations

import numpy as np

PEOPLE = [
    "a boy of eleven who got a board for his birthday",
    "a high school student who joins a robotics contest next month",
    "a first-year student of electronics who fears the compiler",
    "a third-year student with a thesis about air quality",
    "a student who failed the last practical exam and starts again from zero",
    "a student who copies everything from videos and is surprised when it differs",
    "a student in a province with slow internet and an old laptop",
    "a student who mixes Tagalog and English, all small letters, no marks",
    "a student from Brazil who writes English word by word from Portuguese",
    "a student from India who writes long and polite questions",
    "a student from Germany who asks precisely and wants the reason",
    "a beginner of sixty years who writes whole sentences and is afraid of breaking something",
    "an electrician who knows mains wiring and no microcontrollers",
    "a mechanic who wants to read the sensors of a motorbike",
    "a carpenter who puts lights under shelves",
    "a farmer who watches a fish pond and a chicken house",
    "a gardener with a greenhouse, vents and a fan",
    "a beekeeper who weighs hives",
    "a cook who controls the temperature of a smoker and a fridge",
    "a musician who builds a small instrument with knobs and pads",
    "an artist who makes a moving sculpture with light",
    "a photographer who wants a timer and a trigger for a camera",
    "a cyclist who wants speed, distance and a brake light",
    "a runner of a sari-sari store who wants a door bell, an alarm and a counter",
    "a teacher of a primary school who shows a robot to small children",
    "a lab assistant who automates a pump and a balance",
    "a hobbyist with ten years of Arduino who wants to know what is different",
    "a Python programmer who measures things on a Raspberry Pi and wants something smaller",
    "a Java programmer who misses classes, exceptions and garbage collection",
    "a game developer who knows Rust on the PC and nothing of hardware",
    "an embedded engineer who knows C, STM32 and FreeRTOS",
    "an engineer who reviews safety and asks what happens when things fail",
    "an engineer of a small company who chooses between chips for a product",
    "a test engineer who wants everything repeatable and logged",
    "an FPGA designer who thinks in clocks and registers",
    "a radio amateur who wants long range and low power",
    "a security student who wants to know what can be read out of a chip",
    "a person who can use only one hand and wants few steps",
    "somebody in a hurry who writes three words at a time",
    "somebody who is annoyed because nothing works today",
]
SITUATIONS = [
    "unpacking the board, joining it to the computer, choosing it in the app, and the first light",
    "the buttons, tabs, menus and settings of the app: where a thing is, why a button is grey or red, what an icon means",
    "saving, finding, opening and sharing sketches, and starting over",
    "an upload that fails or seems to do nothing",
    "the port, the cable, the drivers, and a computer that does not see the board",
    "the serial monitor and the plotter: nothing there, strange signs, too fast, a graph of a value",
    "stepping through a sketch, stopping at a line, looking into a word, finding a mistake",
    "which library, where it is, how it is added, and what its words do",
    "telling the program which pin a part is on, and which pins may be used",
    "wiring one part: which wire goes where, resistors, ground, 3.3 or 5 volts",
    "motors, pumps, fans, servos and relays that need more than a pin gives",
    "strips of light, buzzers, displays and buttons",
    "a sensor of temperature, moisture, distance, light, weight or motion, and what its numbers mean",
    "doing something every so often, at a time of day, or only once",
    "doing two things at once without one stopping the other",
    "counting, averaging, scaling and comparing values, and numbers that come out wrong",
    "a message of the compiler, copied or told in own words",
    "asking for the lines that do a certain thing, or asking her to write or mend it",
    "what a sign, a word or a line of Rust means",
    "owners, borrowing, types, results and other ideas of Rust, met in a sketch",
    "turning a sketch of Arduino, Python or C into Rust",
    "Wi-Fi, a page in the browser, a phone, messages between boards",
    "keeping values, files, settings, and power cuts",
    "batteries, solar panels, sleeping, heat, and a thing that must run for months",
    "interrupts, timers, registers, memory and the chip below",
    "async, tasks, channels and Embassy",
    "planning a project from an idea: parts, steps, cost, time, what to begin with",
    "whether it is right, whether it is safe, whether it is good enough to show, and how to write about it",
]
APP = """People program small boards (ESP32, Raspberry Pi Pico, STM32) with Rust in a desktop app for learners. At its top are the board, the port and the buttons Verify, Upload and Debug; Debug steps through the sketch on a drawn board. Beside the editor are lessons with a voice, examples, libraries that give common parts simple words, a pin map of the board, and a box where a question can be typed to a small helper. Under the editor are the problems, a serial monitor and a plotter."""
PROMPT = (
    "{app}\n\nWho: {person}.\nWhat is going on: {situation}.\n\n"
    "Write 18 questions this person types into the box in that time. Write as this person would: some of two or three "
    "words, some long, with the slips, the missing words and the mixed language of real typing, and no two about the same "
    "thing. Each one has to make sense without the others. Do not search the web. One question a line, no numbers before "
    "them, no marks around them, and nothing else."
)


def jobs(how_many: int, seed: int = 2100) -> list[tuple[int, int]]:
    """As many pairs of a person and a situation as wanted, every person and every situation equally often."""
    order = np.random.default_rng(seed)
    pairs = [(person, situation) for person in range(len(PEOPLE)) for situation in range(len(SITUATIONS))]
    order.shuffle(pairs)
    return [tuple(int(part) for part in pair) for pair in pairs[:how_many]]


def prompt(person: int, situation: int) -> str:
    return PROMPT.format(app=APP, person=PEOPLE[person], situation=SITUATIONS[situation])
