"""How the bank of answers was made (Round 28 of Liyab, 30 December 2026). The whole recipe, for whoever wants one for another subject.

A small program that has to answer without a network cannot hold a large language model, and it can hold what one knows. The large
model (the teacher) writes short answers beforehand, reads them again with a strict eye, and what passes is stored. When somebody
asks, the stored question that asks for the same is looked up. That is all the program does, in 15 milliseconds.

The steps, each with its request below:

1.  Questions. Real ones are worth five times as many as those the teacher makes up: collect what people type
    (search_box_five.py), and let the teacher add questions to a list of subjects (REQUEST_BY_SUBJECT).
2.  SORT       whether each is a subject of the program at all.
3.  WRITE      twelve questions a request, one line for each answer.
4.  READ_ONE, READ_TWO   two strict readings in different words, each in an order of its own. "ok" twice, or the corrected answer is read
    twice again. The share that passes at once was 72 to 78 of 100.
5.  FOCUS      does the answer give what was typed for? Yes or no with examples. (A grade from one to five told nothing: nearly
    everything got a five.) What fails is written again with BETTER.
6.  Filters by rule: other tongues, shops, places, prices in other money, words of another programming language.
7.  Programs: compile and run each one, and keep it only when it prints what the teacher said it would. Square brackets travel as words.
8.  Read a sample yourself, two hundred at the least, and write down how many are wrong.
9.  The picker. For some thousand questions take the three nearest stored ones, and let the teacher say twice whether both ask for the
    same (SAME). Teach a small net on signs that are cheap to count (train_picker.py). Keep questions out of it to measure with.
10. Test with questions nobody has read, out of a source that was fetched after the bank was finished.

`ask` is whatever reaches the teacher: a function from a request to its reply. Nothing here needs a certain model.
"""

from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import random
import re

# 1. Questions by subject. The focus says which side of it: facts, use, faults, power.
REQUEST_BY_SUBJECT = 'You write for a small offline assistant that helps beginners and students of electronics engineering with electronics, microcontrollers (ESP32, Raspberry Pi Pico, STM32, Arduino) and programming. Topic: {topic}. Give 12 different questions that people really type into a search engine about it and that have one short factual answer. {focus} For each question give three ways to type it, short, in lowercase, as people type, and each of them names the thing itself (never only it or this). The answer: one to three short plain sentences, 60 to 280 characters in all, as to a beginner, with the usual numbers and units, correct and definite, in your own words. Mention a danger only where there is a real one, and then say what would happen. No code, no function names of Arduino unless the topic is about Arduino programming, no advice to look elsewhere, no praise of a maker, no markup, no citation marks, no semicolons, American spelling, no dashes between clauses. Return only a JSON array of objects with the keys "q" (array of three strings) and "a" (string).'

# 2. Is it a subject of hers?
SORT = """Sort questions that people typed into a search box. The program they are for helps people who learn electronics, microcontrollers (Arduino, ESP32, Pico, STM32), sensors, motors, batteries, circuits, soldering, tools, radio, computers for makers, and programming.
ours: somebody who builds or programs such things could ask it, or it is about how such a part or idea works.
other: phones and laptops as products, consumer watches and headphones, cars and motorcycles, household appliances, plumbing, games, medicine and hormones, hair, sewing machines, shopping, schools, companies, apps, sports, animals, or a word that only looks like a part.
Examples: "power button not working iphone": other. "how does dht affect hair": other. "dht11 not working": ours. "how to wire water pump switch": ours. "bmw rain sensor not working": other. "how does a rain sensor work": ours. "can i use a water pump for diesel": other. "motor only runs with choke on": other. "how does a lidar work": ours.
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, and one word: ours or other.

"""

# 3. Answers to questions as people typed them.
WRITE = """You write the answers of an offline assistant inside a program in which beginners learn electronics and embedded programming (boards such as ESP32, Arduino, Raspberry Pi Pico, STM32, sensors, motors, displays, batteries, radio, Wi-Fi, tools, C++, Rust).
Below are questions that people typed into a search box. For each one write exactly one line and nothing else (no introduction, no sources, no markdown):
number|another short way to type the same question|the answer
Give exactly what was typed for: a price if a price is wanted, a cause if a cause, the steps of the program if code or a tutorial, each pin if a wiring or pinout, yes or no first if something is possible.
The answer: at most 240 characters, one to three short plain sentences, the fact first, with the numbers and units that matter. Say that it differs by model where it does. No links, no advertising, no semicolons, no code. Where somebody asks for code, a circuit or a diagram, say in words which pin goes where or which steps the program takes. Warn only of a real danger, and say what would happen.
If a question has nothing to do with electronics, microcontrollers, computers or programming, write: number|-|-
Most of these have a general answer that is known: how the thing works, what is usual, what to check first. Give that. Only if no true sentence helps the person, write: number|?|?

"""

# 4. The two strict readings.
READ_ONE = """You are a strict reviewer of an answer sheet for electronics and programming beginners (Arduino, ESP32, Raspberry Pi Pico, STM32, sensors, C++, Embedded Rust).
Check each numbered item below: is every fact, number, unit, pin, polarity and voltage right, does the answer really answer the question, and is the advice safe?
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown:
number|ok
number|fix|the whole corrected answer in plain words, at most 240 characters
number|drop|the reason in at most 12 words
Use ok only when nothing in it is wrong or misleading. Use fix when a fact is wrong and you know the right one for certain. Use drop when it cannot be judged, depends on something not said, or is unsafe.

"""

READ_TWO = """You check a list of short answers for people who learn electronics and programming (Arduino, ESP32, Pico, STM32, sensors, tools, C++, Embedded Rust). Be suspicious: look at every number, unit, voltage, pin, name, yes or no, and at odd sentences.
Each item has the question in up to three typed forms (a, b, c) and one answer. First answer the question yourself, then compare.
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown:
number|ok|the letters of the forms this answer really answers, for example abc
number|fix|the whole corrected answer in plain words, at most 240 characters
number|drop|the reason in at most 12 words
Use fix when something is wrong, misleading or odd and you know the right words for certain. Use drop when it cannot be judged or is unsafe.

"""

# 5. Does it give what was typed for, and if not, a better one.
FOCUS = """Somebody typed a question into the search box of a program for learning electronics and programming, and got the answer below. Judge only one thing: does the answer give what was typed for?
Think first what exactly was wanted: a price, a cause, a wiring, steps for a program, a meaning, a comparison, a number, whether something is possible.
yes: the wanted thing is in the answer.
no: the answer is about the same part but gives something else, or it is so general that the person knows no more than before.
Examples:
typed "pico power bank", answer "Do not power large servos directly from the Pico. Use an external supply.": no, wanted was whether and how a power bank runs a Pico.
typed "how much servo motor", answer "Most hobby servos operate on 4.8 to 6 volts.": no, a price was wanted.
typed "step motor control arduino", answer "Stepper motors move in fixed increments and track position without sensors.": no, wanted was how to control one.
typed "dht11 not working", answer "Check the pull-up resistor and wait 2 seconds between readings.": yes.
typed "why is my mp3", answer "Check the cable and the battery.": no, nobody can know what was wanted.
typed "buck converter pinout", answer "IN+, IN-, OUT+ and OUT-. The layout differs by model.": yes.
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, and one word: yes or no.

"""

BETTER = """Somebody typed each question into the search box of a program for learning electronics, microcontrollers and programming. The answer it had missed the point. Write a better one that gives exactly what was typed for: a price if a price was wanted, a cause if a cause, the steps of the program if code or a tutorial, each pin if a wiring or pinout, yes or no first if something is possible.
At most 240 characters, one to three short plain sentences, the wanted fact first, with numbers and units. No links, no semicolons, no code. Name no Arduino functions unless Arduino was typed.
If nobody can know what was wanted, write: number|-
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown:
number|the better answer

"""

# 7. The strict reading of small programs with the sentences beside them.
READ_PROGRAM = """You are a strict Rust reviewer. Each numbered item below has a question typed into a search box (up to three forms), a short answer and a small program that was compiled and run, with its real output.
Check: is every statement of the answer true for current stable Rust, does the answer with its program really answer the question in every form, and is the program a good way to show it?
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown:
number|ok|the letters of the forms it answers, for example abc
number|fix|the corrected answer sentence(s) for the same program, at most 220 characters
number|drop|the reason in at most 12 words

"""

# 9. Do two questions ask for the same?
SAME = """Two questions, T and S, were typed into a search box by learners of electronics and embedded programming. Decide whether they ask for the same thing, so that one good answer to S fully serves whoever typed T.
yes: the same thing is wanted of the same part or board, only in other words, or S covers T completely.
no: another part, board, language or tool, or another property, or T wants something more special or something else (a simulator, a comparison, a price, code for two parts, a cause) than S.
Examples: T "esp32 clock speed", S "esp32 mhz": yes. T "esp32 breadboard simulator", S "esp32 breadboard": no. T "rust const generics", S "rust generic function": no. T "why is my servo jittering", S "servo motor shaking": yes. T "dht11 accuracy", S "dht11 range": no. T "how to wire a relay to arduino", S "relay with esp32 wiring": yes, the wiring is the same. T "how much current does an led draw", S "led voltage": no.
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, and one word: yes or no.

"""

# And what stands over a card.
TITLE = """Write a short title for each stored question and answer of a help program about electronics and programming. The title stands over the answer, like the heading of a card.
Rules: 2 to 7 words, at most 42 letters, sentence case, no question mark, no full stop, no quotes, no colon at the end. Names spelled right (ESP32, Arduino Uno, DHT22, HC-SR04, LED, I2C, Wi-Fi, PlatformIO, NeoPixel). Say what is asked and of what: "Clock speed of the ESP32", "Why a DHT11 does not answer", "Relay or MOSFET", "Wiring a flex sensor", "Sort a Vec by a key".
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, the title.

"""



def lines_of(reply, pattern, count):
    """The lines of a reply that begin with a number and fit the pattern: number to what was found. The first one counts."""
    found = {}
    for line in reply.splitlines():
        match = re.match(r"^\W*(\d+)[\s|.:)/\\-]+" + pattern, line.strip(), re.IGNORECASE)
        if match and 1 <= int(match.group(1)) <= count:
            found.setdefault(int(match.group(1)), match.groups()[1:])
    return found


def read_by(ask, request, rows, show, pattern, folder, seed, size=10, workers=10):
    """Has the teacher judge many rows, a handful at a time in an order of its own. Every reply goes into a file at once, so a run that was
    stopped goes on where it was, and nothing is asked twice.

    What was said is kept beside the words of the row, and never beside its place in the list. It was kept by the place at first. One late reply
    put five rows more into a list, and 1,374 answers behind them got the verdict of a neighbor. What gave it away was that 86 of 100 passed the
    next step, where 97 had passed in every other batch."""
    folder = Path(folder)
    folder.mkdir(parents=True, exist_ok=True)

    def all_said():
        said = {}
        for path in sorted(folder.glob(f"{seed}-*.json")):
            said.update(json.loads(path.read_text(encoding="utf-8")))
        return said

    said = all_said()
    waiting = [row for row in {show(row): row for row in rows if show(row) not in said}.values()]
    random.Random(seed).shuffle(waiting)
    deals = [waiting[start:start + size] for start in range(0, len(waiting), size)]

    def work(here):
        shown = [show(row) for row in here]
        reply = ask(request + "\n".join(f"{number}. {words}" for number, words in enumerate(shown, 1)))
        found = lines_of(reply, pattern, len(here))
        # A reply that leaves out more than a fifth is asked again by the next run.
        if len(found) >= 0.8 * len(here):
            name = hashlib.sha256("\n".join(shown).encode("utf-8")).hexdigest()[:16]
            target = folder / f"{seed}-{name}.json"
            target.write_text(json.dumps({shown[number - 1]: words for number, words in found.items()}, ensure_ascii=False), encoding="utf-8")

    with ThreadPoolExecutor(workers) as pool:
        list(pool.map(work, deals))
    said = all_said()
    return {place: said[show(row)] for place, row in enumerate(rows) if show(row) in said}


def two_readings(ask, rows, folder):
    """The rows that both strict readings call right, and those with a corrected answer that has to be read again."""
    one = read_by(ask, READ_ONE, rows, lambda row: f"Q: {row['q'][0]}\n   A: {row['a']}", r"(ok|fix|drop)\s*\|?\s*(.*)$", folder, 1)
    two = read_by(ask, READ_TWO, rows, lambda row: "  ".join(f"({letter}) {form}" for letter, form in zip("abc", row["q"])) + f"\n   A: {row['a']}", r"(ok|fix|drop)\s*\|?\s*(.*)$", folder, 2)
    passed, to_mend = [], []
    for place, row in enumerate(rows):
        first, second = one.get(place), two.get(place)
        if not first or not second or "drop" in (first[0], second[0]):
            continue
        if first[0] == second[0] == "ok":
            passed.append(row)
        else:
            to_mend.append(dict(row, a=second[1] if second[0] == "fix" else first[1]))
    return passed, to_mend
