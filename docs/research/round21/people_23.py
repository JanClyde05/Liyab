"""Round 21: more questions to learn from, of forty-eight other people in thirty other situations.

The first forty (people_22.py) brought more than any training: with their questions as neighbors, and the notes that were
written for them, a third of the strangers of the second sealed set can be answered at once with nine in ten helping, and
a quarter before. So there are more of them, and none is among those of people_22.py. Neither this list nor that one was
written with the people of a sealed set at hand.
"""
from __future__ import annotations

import people_22

PEOPLE = [
    "a girl of fourteen who makes costumes with lights in them",
    "a student of mechanical engineering who builds a robot that balances",
    "a senior high school student in the Philippines who makes a flood alarm for the barangay",
    "a tricycle driver who wants a meter and an indicator",
    "a nurse who wants a reminder for her mother's pills",
    "a fisherman who wants lights and an alarm on his boat",
    "a baker who watches how dough rises",
    "a librarian who counts visitors",
    "a barista who measures the temperature of milk",
    "a builder of model railways",
    "a drone pilot who wants to know how the inside works",
    "somebody who watches the stars and turns a telescope slowly",
    "a physics teacher who measures falling balls and pendulums",
    "a student of chemistry who logs pH and temperature",
    "a student of biology who watches seedlings grow",
    "a web developer who knows JavaScript and has never met types",
    "a C# programmer who misses Visual Studio",
    "a Go programmer who looks for goroutines",
    "a data analyst who wants the readings in a spreadsheet",
    "the person who must make it run on twenty school computers",
    "a parent who helps a child with a kit",
    "a deaf student who reads everything and hears nothing",
    "a student with dyslexia who mixes up letters",
    "a student from Indonesia who mixes in words of her language",
    "a student from Mexico who writes English with Spanish words in it",
    "a student from Japan who writes short and careful sentences",
    "a student from Nigeria who comes straight to the point",
    "a student who talks to the helper as to a friend and curses a little",
    "a student who pastes half of an error and one word",
    "a student whose program half works and who wants the next step",
    "one of three students who share a board and quarrel over the wiring",
    "an intern who must show something on Friday",
    "a freelancer who repairs an old device of a client",
    "a night guard who wants a light that sees movement and a log of the night",
    "the owner of a pool who watches the water and the pump",
    "a home brewer who holds a temperature for two weeks",
    "the owner of a few solar panels who measures current and voltage",
    "a skater who wants lights that follow the speed",
    "a DJ who wants a box with knobs for the computer",
    "somebody who builds a keyboard or a game pad",
    "somebody who wants a clock for the wall with big digits",
    "an old repairer of radios who knows circuits and no code",
    "a programmer of machines in a factory who thinks in ladder diagrams",
    "a student of computer science who finds hardware frightening",
    "a collector with a drawer full of modules without names",
    "a careful reader who has finished ten lessons and wants to be sure of them",
    "somebody who opened the app for the first time a minute ago and has no board",
    "somebody who comes back after three months and has forgotten everything",
]
SITUATIONS = [
    "choosing and buying: which board, which parts, what a kit must hold, what it costs",
    "trying it without any board: what can be run and learned without hardware",
    "the first ten minutes: what to press first, what the parts of the window are for",
    "reading an example line by line and asking what single lines, signs and names do",
    "changing an example a little: another pin, another time, another color, one more part",
    "putting two examples together into one sketch",
    "it builds and uploads, and the part does not do what it should",
    "a value that jumps, sticks, is zero or is far too large",
    "a red line in the list of problems, told in own words",
    "several parts on the same bus or the same supply",
    "soldering, breadboards, loose wires, burnt parts, smoke and smells",
    "measuring current, voltage and resistance, and working out a resistor or a battery",
    "text: joining it, turning numbers into it, showing it",
    "lists, arrays and buffers, and going over the end of them",
    "functions, structs, enums and modules: putting order into a long sketch",
    "what happens when something fails: results, unwrap, panic, starting again by itself",
    "waiting, pausing, timing, and things that take too long",
    "remote control: infrared, Bluetooth, a phone, a page",
    "getting readings to the computer: a file, a table, a graph, another program",
    "knowing the time: a clock chip, the internet, time zones, alarms",
    "sound: tones, melodies, volume, a microphone",
    "displays: which one, how it is wired, letters, pictures, flicker",
    "driving, steering, balancing, following a line, not hitting the wall",
    "opening doors: keypads, cards, fingerprints, locks",
    "lamps: dimming, colors, patterns, many of them, lamps of the house",
    "making it small, fast or economical: flash, RAM, speed, power",
    "making it last: a case, water, heat, dust, power cuts, updates from far away",
    "homework: explain, compare, list, define, name three, what is the difference",
    "talking to the helper herself: what she can do, whether she is sure, that she is wrong",
    "leaving Arduino or MicroPython behind: where the known words and functions are now",
]


def jobs(how_many: int, seed: int = 2300) -> list[tuple[int, int]]:
    order = people_22.np.random.default_rng(seed)
    pairs = [(person, situation) for person in range(len(PEOPLE)) for situation in range(len(SITUATIONS))]
    order.shuffle(pairs)
    return [tuple(int(part) for part in pair) for pair in pairs[:how_many]]


def prompt(person: int, situation: int) -> str:
    return people_22.PROMPT.format(app=people_22.APP, person=PEOPLE[person], situation=SITUATIONS[situation])
