"""Round 21: questions that have lost their way.

Nearly every question Lia was taught with is one she could be asked in earnest. On 25 December 2026 she was asked who
invented the resistor, and offered three notes on LEDs and resistors to choose from. The share of such questions in the
sealed sets is small, so no number of those sets shows it. These are asked on purpose: a word of the trade in another
sense, a price, a phone that is broken, a poem. The teacher grades them like all others, and nearly every grade is a 0.

Out-of-scope questions of this kind are a part of the test for assistants since CLINC150 (Larson et al. 2019,
arXiv 1909.02027). Two of the six calls of each kind are kept out of everything and measure.
"""
from __future__ import annotations

KINDS = [
    ("words of the trade in another sense",
     "rust on a car or a bike, a cargo ship, a crate of mangoes, borrowing money or books, sewing thread, guitar strings, a football "
     "match, a crab for dinner, the opening hours of a library, a bus timetable, a driving licence, a bank account, a board game, "
     "a pin for a jacket, a python that is a snake"),
    ("history and trivia about parts, chips and languages",
     "who invented it, when, in which country, why it has that name, who owns the company, how many were sold, what the logo means"),
    ("prices, shops and orders",
     "what a part costs in some country, which shop has it, delivery, a parcel that did not come, discounts, refunds, selling used parts"),
    ("odd things done with parts",
     "washing, gluing, painting, freezing, cooking, wearing, throwing away or posting a board, a wire, a battery or a sensor"),
    ("other devices at home and at work",
     "a phone, a television, a printer, a router, a car, a fridge, a game console, a laptop: broken, slow, locked, too loud"),
    ("other programs and languages",
     "Python on a laptop, Excel, Photoshop, a web page, a Java or SQL homework, Minecraft, Scratch, an app for a phone, a virus scanner"),
    ("school subjects that have nothing to do with it",
     "mathematics, an essay, history, biology, chemistry, geography, a translation, a book report, exam dates"),
    ("life",
     "health, money, family, love, a job interview, sleep, food, the weather, the news, sport, films, songs, holidays, pets"),
    ("things a helper in a program for sketches cannot do",
     "draw a picture, play a song, open a web page, send a mail, order something, ring somebody, remember a birthday, set the volume"),
    ("electricity and electronics that no sketch touches",
     "repairing an amplifier, winding a transformer, solar panels on a roof, the wiring of a house or a car, an antenna, a tube radio"),
    ("nonsense and jokes",
     "random letters, a riddle, a joke, a dare, half a sentence that is about nothing, song lines, a question about the helper's dreams"),
    ("a board or a part that is only named in passing",
     "a brother who took my esp32, a teacher who does not like Rust, whether a drone may fly near an airport, a robot contest's "
     "date, a gift for somebody who likes electronics, posting a sensor abroad, a logo for my robot team"),
]

PROMPT = """Do not search the web. Imagine the help box of an app in which students learn to program microcontrollers in Rust.
People also type things into it that the app cannot help with. Write thirty such questions of this kind: {kind}.
For example about: {examples}.
Every line is one question as somebody really types it: 2 to 18 words, plain, some in small letters, some with a slip of the
keys, some without a question mark. Every line is about something else than the lines before it, and none is a question about
programming a microcontroller or about its parts in a circuit. This is batch {number}: choose things that others would not
think of first. Only the thirty lines, no numbers, no headings, nothing before or after them."""

CALLS = 6
KEPT_OUT = (4, 5)


def jobs():
    return [(kind, call) for kind in range(len(KINDS)) for call in range(CALLS)]


def prompt(kind: int, call: int) -> str:
    name, examples = KINDS[kind]
    return PROMPT.format(kind=name, examples=examples, number=call + 1)
