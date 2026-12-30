"""Whole sentences (Round 28): the requests to the teacher word for word, and how the line was taught that says whether a sentence is
one of Lia's world (`crates/liyab-core/training/hers.json`).

    python -B sentences.py hers POSITIVE.npy NEGATIVE.npy OUT.json

POSITIVE and NEGATIVE are the numbers that the encoder gives to questions of students, makers and forums, and to questions of daily life,
a row each. The heart of a sentence is worked out by the program itself: `crates/liyab-core/src/tutor/heart.rs`.
"""

import json
from pathlib import Path
import sys

import numpy as np

# Three made-up students and the questions they type over some weeks. Each project was used once.
CLASS_REQUEST = """Do not search the web for this, it is a writing task. Three students of an electronics class build a project with a small board (an ESP32, a Raspberry Pi Pico or an STM32). They write Rust in a simple program called Liyab, which has easy libraries for parts, and they type their questions to its helper Lia while they work, from the first idea to the last mistake.
Student 1 builds: {one}. Student 2 builds: {two}. Student 3 builds: {three}.
Write for each student the 14 questions he or she really types over the weeks: some about parts and buying, some about wires and power, some about how to write a thing in Rust, some about an error or a part that does nothing, some about the program Liyab and the board, some about how something works. Each student writes in a way of his or her own: one in whole polite sentences, one short and hurried, one who is not at home in English. Nobody writes like a textbook, and nobody mentions that this is an exercise.
Reply with exactly 42 lines and nothing else, no introduction, no headings, no sources, no markdown: the number of the student, a bar, and the question.
"""

# Sentences of daily life, every second time with words that both worlds know.
FOREIGN_REQUEST = """Do not search the web for this, it is a writing task. Write 60 whole questions that people ask an assistant and that have nothing to do with electronics, microcontrollers or programming: cooking, travel, health, history, biology, sports, films, law, money, pets, love, housework, cars, clothes. {twist}
Each has 6 to 18 words, in the way people really write. Reply with exactly 60 lines and nothing else: one question a line, no numbers, no headings, no sources, no markdown."""

# Does the note that stands first answer the sentence? The teacher was too kind for this one: see study 41, section 8.
PAIR_REQUEST = """Do not search the web for this, it is a reading task. Students of a school lab typed a question into a small program that teaches microcontrollers and Embedded Rust (its easy libraries are called Liyab). The program shows one short note in reply. A strict teacher looks over the student's shoulder and decides one thing: does this note give what was asked?
Think first what exactly was wanted: how to do a thing, why it fails, whether it is possible, how much, which one, what a thing is, or something done for the student.
yes: the wanted thing is in the note, for the part, board or tool that is named. The student can go on.
no: the note is about the same part or subject and gives something else, it is so general that the student knows no more than before, it leaves out the point of the question, or it is about another part, tool or service.
Examples:
question "How do I connect an LED to my ESP32 without frying it?", note "An LED of your own on a pin. Wire the long leg to the pin through a resistor of 220 to 330 ohms, and its short leg to ground.": yes
question "What is the next step to start logging this data to Thingsboard?", note "Holding, clearing, saving the monitor. Four small buttons stand in the Serial tab.": no, the wanted service is not in it
question "Is it hard to implement FFT math in Rust for my project?", note "Numbers with a fraction. f32 is a number with a fraction, such as 21.5.": no, it says nothing of the FFT
question "What should I do if the relay clicks but the lock doesn't trigger?", note "A relay that does not click. Its coil has too little, give the module 5 volts.": no, this relay does click
question "Why does my ESP32 ADC give me such noisy readings for low current?", note "Readings that jump about. Take several readings and use their mean.": yes
question "Can you help me understand why this pin is stuck high?", note "Pull-up and pull-down. An input with nothing driving it reads at random. A pull-up holds it high.": yes
question "is there a library to read analog moisture sensors", note "Can I use an Arduino library? The library itself no.": no, no library for that sensor is named
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, and one word: yes or no.

"""


def fit_hers(positive, negative, pull=0.5):
    """A line that tells a question of hers from one of daily life, both sides counting alike. A logistic line, by Newton steps."""
    table = np.vstack([positive, negative]).astype(np.float64)
    table /= np.linalg.norm(table, axis=1, keepdims=True) + 1e-9
    target = np.concatenate([np.ones(len(positive)), np.zeros(len(negative))])
    share = np.concatenate([np.full(len(positive), 0.5 / len(positive)), np.full(len(negative), 0.5 / len(negative))]) * len(target)
    inside = np.hstack([table, np.ones((len(table), 1))])
    weights = np.zeros(inside.shape[1])
    ridge = np.full(inside.shape[1], pull)
    ridge[-1] = 1e-6
    for _ in range(30):
        chance = 1 / (1 + np.exp(-inside @ weights))
        slope = inside.T @ (share * (chance - target)) + ridge * weights
        curve = (inside * (share * chance * (1 - chance))[:, None]).T @ inside + np.diag(ridge)
        step = np.linalg.solve(curve, slope)
        weights -= step
        if np.abs(step).max() < 1e-6:
            break
    return weights[:-1], weights[-1]


if __name__ == "__main__":
    line, bias = fit_hers(np.load(sys.argv[2]), np.load(sys.argv[3]))
    out = {"about": "Whether a whole sentence is one of hers", "bar": -1.0, "strange": 0.5, "bias": round(float(bias), 5), "line": [round(float(value), 4) for value in line]}
    Path(sys.argv[4]).write_text(json.dumps(out, separators=(",", ":")) + "\n", encoding="utf-8", newline="\n")
