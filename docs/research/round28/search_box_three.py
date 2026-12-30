"""What people really type, a third time: other beginnings again, for Round 28.

The rule for what is no question for her, the dealing by a hash and the way of asking are those of the second study
(round27/search_box_two.py). The beginnings are new: other forms for all 109 parts of the first two studies, the words a
fault begins with, first lessons, and how a thing is written. Written before anything was fetched.

    python -B search_box_three.py collect RAW.json
    python -B search_box_three.py deal RAW.json FIRST.json SECOND.json FOLDER
"""

import hashlib
import json
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round27"))
import search_box_two as two

PARTS = two.FIRST_PARTS + two.OTHER_PARTS

FORMS = [
    "how to wire {} ",
    "{} pinout ",
    "why is my {} ",
    "can i use {} ",
    "{} example ",
    "how to program {} ",
    "{} with raspberry pi pico ",
    "how accurate is {} ",
    "how many {} ",
]

FAULTS = [
    "esp32 keeps ", "esp32 not ", "esp32 stuck ", "esp32 won't ", "esp32 error ", "esp32 failed ", "esp32 random ", "esp32 suddenly ",
    "arduino keeps ", "arduino not ", "arduino stuck ", "arduino won't ", "arduino error ", "arduino random ", "arduino wrong ",
    "raspberry pi pico not ", "raspberry pi pico won't ", "raspberry pi pico error ", "stm32 not ", "stm32 error ", "sensor not ",
    "sensor reading wrong ", "sensor always ", "display not ", "led not ", "led always ", "motor not ", "motor only ", "servo not ",
    "servo always ", "button always ", "relay always ", "serial monitor not ", "serial monitor shows ", "code not ", "upload failed ",
]

FIRST_LESSONS = [
    "how to blink an led ", "how to turn on an led ", "how to read a button ", "how to read a sensor ", "how to print to serial monitor ",
    "how to connect a sensor ", "how to power ", "how to use a breadboard ", "how to use a multimeter ", "how to choose a resistor ",
    "how to measure current ", "how to measure distance ", "how to measure temperature ", "how to measure water level ",
    "how to measure weight ", "how to detect motion ", "how to detect fire ", "how to detect sound ", "how to detect light ",
    "how to detect water ", "how to control a motor ", "how to control speed ", "how to control brightness ", "how to make a timer ",
    "how to make an alarm ", "how to make a robot ", "how to make a counter ", "how to make a thermometer ", "how to send data ",
    "how to save data ", "how to log data ", "how to display text ", "how to play a tone ", "how to use interrupts ",
    "how to use a timer ", "how to use a library ", "how to use functions ", "how to use an array ", "how to use a loop ",
    "how to stop a loop ", "how to delay ", "how to debounce ", "how to use wifi ", "how to use bluetooth ", "how to use mqtt ",
    "how to update firmware ", "how to reset ", "how to save power ", "how to use deep sleep ", "how to use two ",
]
WITH = ["arduino", "esp32"]

WRITTEN_IN_RUST = [
    "rust how to ", "rust embedded how to ", "rust error ", "rust cannot ", "rust expected ", "rust for loop ", "rust match ",
    "rust string ", "rust array ", "rust vector ", "rust struct ", "rust enum ", "rust option ", "rust result ", "rust closure ",
    "rust iterator ", "rust slice ", "rust u8 ", "rust f32 ", "rust i32 ", "rust usize ", "rust char ", "rust bool ", "rust static ",
    "rust const ", "rust mutex ", "rust refcell ", "rust lifetime ", "rust trait ", "rust generic ", "rust macro ", "rust module ",
    "rust while ", "rust loop ", "rust if let ", "rust let mut ", "rust print ", "rust format ", "rust parse ", "rust sort ",
    "rust no_std ", "rust embedded ", "rust microcontroller ", "rust esp32 ", "rust pico ", "rust stm32 ", "rust arduino ",
    "how to learn rust ", "how to install rust ", "how to run rust ", "how to compile rust ", "difference between rust ",
]

BEGINNERS = [
    "what is esp32 ", "what is arduino ", "what is a microcontroller ", "what is a sensor ", "what is gpio ", "what is pwm ",
    "what is i2c ", "what is spi ", "what is uart ", "what is adc ", "what is mqtt ", "what is iot ", "what is firmware ",
    "what is a bootloader ", "what is a pull up resistor ", "what is a baud rate ", "what is a library in arduino ",
    "esp32 or ", "arduino or ", "pico or ", "which board ", "which sensor ", "which motor ", "best board for ", "best sensor for ",
    "best language for ", "is it safe to ", "can i connect ", "can i power ", "do i need a resistor ", "why use ", "when should i use ",
    "esp32 pins ", "esp32 power ", "esp32 battery ", "esp32 wifi ", "esp32 bluetooth ", "esp32 web ", "esp32 timer ", "esp32 interrupt ",
    "esp32 memory ", "esp32 camera ", "esp32 display ", "esp32 motor ", "esp32 sensor ", "esp32 to esp32 ", "esp32 send ", "esp32 read ",
    "arduino pins ", "arduino power ", "arduino to arduino ", "arduino send ", "arduino read ", "arduino millis ", "arduino delay ",
    "arduino library ", "arduino variable ", "arduino button ", "arduino counter ", "pico pins ", "pico power ", "pico wifi ",
]


def beginnings():
    for part in PARTS:
        for form in FORMS:
            yield "part", part, form.format(part)
    for start in FAULTS:
        yield "fault", start.strip(), start
    for start in FIRST_LESSONS:
        for board in WITH:
            yield "first", start.strip(), f"{start}{board} "
    for start in WRITTEN_IN_RUST:
        yield "rust", start.strip(), start
    for start in BEGINNERS:
        yield "beginner", start.strip(), start


def by_hash(question):
    return hashlib.sha256(("liyab round 28 " + question).encode()).hexdigest()


def deal(raw_file, first_file, second_file, folder):
    with open(raw_file, encoding="utf-8") as handle:
        found = json.load(handle)
    seen = set()
    for earlier in (first_file, second_file):
        with open(earlier, encoding="utf-8") as handle:
            for one in json.load(handle).values():
                seen.update(two.bag(two.plain(suggestion)) for suggestion in one["suggested"])
    questions = {}
    for one in found.values():
        for suggestion in one["suggested"]:
            question = two.plain(suggestion)
            if two.fits(question):
                questions.setdefault(question, (one["kind"], one["thing"]))
    distinct = []
    known = 0
    for question in sorted(questions, key=by_hash):
        words = two.bag(question)
        if words in seen:
            known += 1
            continue
        seen.add(words)
        distinct.append(question)
    share = {"part": 45, "fault": 12, "first": 18, "rust": 15, "beginner": 10}
    left = list(distinct)
    for name in ("eight", "nine", "ten", "eleven"):
        taken = []
        of_kind = dict.fromkeys(share, 0)
        of_thing = {}
        for question in left:
            kind, thing = questions[question]
            if of_kind[kind] < share[kind] and of_thing.get(thing, 0) < 2:
                taken.append(question)
                of_kind[kind] += 1
                of_thing[thing] = of_thing.get(thing, 0) + 1
        gone = set(taken)
        left = [question for question in left if question not in gone]
        with open(f"{folder}/search-box-{name}.txt", "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(taken) + "\n")
        print(name, len(taken), of_kind)
    with open(f"{folder}/search-box-rest-three.txt", "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(left) + "\n")
    print("rest", len(left), "of", len(distinct), "new questions;", known, "of", len(questions), "were known or the same")


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        two.beginnings = beginnings
        two.collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5])
