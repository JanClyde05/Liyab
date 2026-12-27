"""Round 23: wishes. Not "how does a pull-up work" but "beep when the door opens": somebody says what the thing shall do.

Two lists of prompts for the writer (a language model behind the web search tool). `LEARN` goes over subjects, so that every
corner of the notes gets its wishes. `SEALED` goes over people and what they are about, and leaves the subject to them: it is
closed until the program is frozen, and nobody reads it before. The people of the two lists are not the same.
"""

import numpy as np

APP = (
    "There is a desktop app in which students program small microcontroller boards (an ESP32, a Raspberry Pi Pico, an STM32) in "
    "Rust, much as with the Arduino IDE. It has libraries that give common parts simple words, and a box where one can type to a "
    "small helper, which answers with a short program and the wires."
)

RULES = (
    "Each line says what the program shall do, or what the person wants to get done: a wish or an order, such as somebody types to "
    "a helper that writes code. No line asks for an explanation, and none tells of a fault. Write as this person would really "
    "type: many of three to seven words, some longer, without capital letters or full stops where one would leave them out, with a "
    "slip here and there. No two about the same thing. Each one has to make sense without the others. Do not search the web. One "
    "a line, no numbers before them, no marks around them, and nothing else."
)

LEARNERS = [
    "a first-year student of electronics in the Philippines who has never programmed",
    "a second-year student who knows a little Arduino and wants the same here",
    "a high school pupil in a robotics club",
    "a hobbyist of fifty who builds things for the garden and the house",
    "a student who mixes English and Tagalog in every second line",
    "a maker in a hurry, who types as few words as possible",
    "a teacher who prepares ten small exercises for a class",
    "a student of mechanical engineering who only wants the machine to move",
    "a twelve-year-old with a starter kit",
    "a careful student who writes whole, polite sentences with numbers and units in them",
]

SUBJECTS = [
    "lights: one LED, several LEDs, colors, brightness, patterns, how fast and how often",
    "buttons: one press, two presses, holding, counting presses, several buttons, a switch, a menu",
    "sound: a buzzer, a beep, an alarm, a tune, a sound that is heard by a microphone",
    "time: waiting, every so often, for so long, countdown, stopwatch, clock, a time of day, doing two things at once",
    "temperature, humidity, air pressure and gas: measuring, showing, warning, switching something",
    "light, dark, rain, soil and water level: measuring, showing, warning, switching something",
    "distance, movement, touch, doors and magnets: seeing it, counting it, doing something then",
    "motors, fans, pumps, servos, steppers and relays: moving, stopping, speed, direction, for so long",
    "displays: text, numbers, large letters, bars, pictures, lines, a clock, scrolling, on an OLED, an LCD or a TM1637",
    "the serial monitor: printing, plotting, reading what is typed, commands from the computer, tables",
    "a knob or a joystick: reading it, setting something with it, showing it",
    "Wi-Fi, a web page of the board, a phone, messages, MQTT, the weather, the time from the internet",
    "keeping things: a number over a restart, a memory card, a log file, the last ten readings",
    "numbers: sums, averages, highest and lowest, percent, rounding, random numbers, converting units, ranges",
    "Rust itself: a loop, a function, a list, an if with two conditions, a text, comparing, sorting, counting",
    "whole projects for school: a robot, a lock with a code or a card, a watering system, a weather station, a parking sensor, a game",
    "saving power, sleeping, waking up, a battery, starting by itself, restarting",
    "bus parts: a clock module, a port expander, a gyroscope, a card reader, two sensors on one bus, two boards that talk",
]

MAKERS = [
    "a student of computer engineering in Manila who built one thing with a friend's help",
    "a shop owner who wants a small gadget for the shop",
    "a girl of fifteen who learned to blink a light yesterday",
    "a retired electrician who knows wires and no code",
    "a student in the third year with a design project due in a month",
    "a father who helps his son with a school project",
    "a lab technician who measures things all day",
    "an art student who makes an installation with lights and movement",
    "a farmer's son who wants to automate something small",
    "a programmer of web pages who holds a board for the first time",
    "a student who writes the way one writes to a friend, half in Tagalog",
    "a member of a university robotics team",
]

ABOUT = [
    "has a starter kit on the table and goes through what is in it",
    "works through an exercise sheet that asks for one small program after the other",
    "wants to build something useful for the room or the house",
    "has an Arduino sketch in mind and wants the same thing here",
]

PROMPT_LEARN = "{app}\n\nWho: {person}.\nWhat it is about: {subject}.\n\nWrite 14 lines this person types into the box. " + RULES
PROMPT_SEALED = "{app}\n\nWho: {person}.\nWhat is going on: the person {about}.\n\nWrite 9 lines this person types into the box in that time. " + RULES


def learn_jobs(seed: int = 2300) -> list[tuple[int, int]]:
    pairs = [(person, subject) for person in range(len(LEARNERS)) for subject in range(len(SUBJECTS))]
    np.random.default_rng(seed).shuffle(pairs)
    return [tuple(int(part) for part in pair) for pair in pairs]


def sealed_jobs() -> list[tuple[int, int]]:
    return [(person, about) for person in range(len(MAKERS)) for about in range(len(ABOUT))]


def learn_prompt(person: int, subject: int) -> str:
    return PROMPT_LEARN.format(app=APP, person=LEARNERS[person], subject=SUBJECTS[subject])


def sealed_prompt(person: int, about: int) -> str:
    return PROMPT_SEALED.format(app=APP, person=MAKERS[person], about=ABOUT[about])
