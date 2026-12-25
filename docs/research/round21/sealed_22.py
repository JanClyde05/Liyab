"""Round 21, sealed set 22. Written on 25 December 2026, before anything it judges was built.

Twelve people and twelve situations that no earlier prompt used. The app is described as it is, because the people of the
second set asked for things it does not have. The questions are saved unread and asked once, of the frozen program. They
are a language model's idea of what people ask, and not what real students asked: every report says so.
"""
from __future__ import annotations

PEOPLE = [
    "a civil engineering student in Butuan who has to measure how a small bridge shakes and has never programmed a chip",
    "a retired radio operator who solders well, knows electricity, and has hardly programmed",
    "a girl of thirteen who wants lights on her costume for a school play",
    "a web developer who knows JavaScript well and has never touched hardware",
    "a teacher of a senior high school who prepares a class of thirty with these boards",
    "a nurse on night shifts who tinkers on free days, is tired, and types in half sentences",
    "a second-year computer engineering student who mixes Bisaya, Tagalog and English and is always near a deadline",
    "a maker who sells small batches of sensors and needs them to run for years",
    "a physics student who has to show a measuring circuit to a professor",
    "a C++ programmer who distrusts Rust and asks pointed questions",
    "a father who builds a night light and an alarm for the room of his baby",
    "a builder of model boats who wants to know on land what the boat does",
]
SITUATIONS = [
    "opening the app for the first time and looking round",
    "putting the first part on the breadboard, beside the light of the board",
    "something that worked yesterday and does not work today",
    "making a reading come out right: units, noise, averages, limits",
    "showing values on a small screen or in the serial monitor",
    "reading a line of code in an example and not understanding it",
    "an error that comes back after every change",
    "sending values through the air, by Wi-Fi, Bluetooth or radio",
    "one thing that has to react at once, and another that takes its time",
    "choosing what to buy, and what may be joined to what",
    "making it last: power, a box round it, restarts, updates",
    "asking the helper what she can and cannot do, and for a little company",
]
APP = """People program small boards (ESP32, Raspberry Pi Pico, STM32) with Rust in a desktop app for learners. At its top are the board, the port and the buttons Verify, Upload and Debug; Debug steps through the sketch on a drawn board. Beside the editor are lessons with a voice, examples, libraries that give common parts simple words, a pin map of the board, and a box where a question can be typed to a small helper. Under the editor are the problems, a serial monitor and a plotter."""
PROMPT = (
    "{app}\n\nWho: {person}.\nWhat is going on: {situation}.\n\n"
    "Write the 16 questions this person types into the box in that time, in the order they come up. Write as this person "
    "would: some very short, some long, with the slips, the missing words and the mixed language of real typing. Each one "
    "has to make sense without the others. Do not search the web. One question a line, no numbers before them, no marks "
    "around them, and nothing else."
)


def jobs() -> list[tuple[int, int]]:
    """Every person once in every situation."""
    return [(person, situation) for person in range(len(PEOPLE)) for situation in range(len(SITUATIONS))]


def prompt(person: int, situation: int) -> str:
    return PROMPT.format(app=APP, person=PEOPLE[person], situation=SITUATIONS[situation])
