"""What people really type, a ninth time: the ground under a first project (Round 29).

Lists twenty and twenty-one showed a hole. People ask what kind of current a battery gives, what a program in C means and whether
Rust is open source, and nothing in Lia's notes or in her bank says it. So these beginnings are about electricity as a school
teaches it, about computers, C and Rust in general, and about whole projects.

    python -B search_box_nine.py collect RAW-0.json 0 4       (the first of four parts, each in a process of its own)
    python -B search_box_nine.py deal FOLDER KNOWN.tsv RAW-0.json RAW-1.json ...
    python -B search_box_nine.py collect-ten TEN.json 0 1     (other beginnings and other things, for two more sealed lists)
    python -B search_box_nine.py deal-ten FOLDER KNOWN.tsv TEN.json FOLDER/search-box-nine-rest.json
"""

import hashlib
import json
from pathlib import Path
import sys
import time

for folder in (Path(__file__).resolve().parents[1] / "round27", Path(__file__).resolve().parent):
    sys.path.insert(0, str(folder))
import search_box_two as two

OF_A_THING = [
    "what is {}", "what is the {}", "what does {}", "what are {}", "what kind of {}", "what happens when {}", "what causes {}",
    "how does {}", "how do {}", "how to calculate {}", "how to measure {}", "how to find {}", "how to use {}", "how much {}", "how many {}",
    "why is {}", "why do {}", "why does {}", "when to use {}", "where is {}", "which {}", "is {}", "can {}", "does {}",
    "difference between {}", "{} vs", "{} example", "{} meaning", "{} formula", "{} explained",
]
OF_CODE = [
    "what is {}", "what does {}", "what are {}", "how does {}", "how to {}", "how to use {}", "how to create {}", "how to fix {}", "how to print {}",
    "how to convert {}", "how to check {}", "how to stop {}", "why use {}", "why is {}", "when to use {}", "where is {}", "is {}", "can {}", "does {}",
    "difference between {}", "{} vs", "{} example", "{} meaning", "{} explained", "{} error", "{} not working", "{} without",
]
OF_A_PROJECT = [
    "how to make {}", "how to build {}", "how to program {}", "how does {}", "what is {}", "what do i need for {}", "what sensor for {}", "what is the best {}",
    "how much does {}", "how to improve {}", "{} using", "{} components", "{} circuit", "{} code", "{} how it works", "{} for beginners", "{} problems",
    "{} ideas", "why is my {}", "can {}", "is {}",
]
ELECTRICITY = """electricity|electric current|electric charge|electric field|voltage|high voltage|low voltage|current|resistance|ohm's law|kirchhoff's law
electric power|watts|amps|volts|ohms|kilowatt hour|milliamps|series circuit|parallel circuit|open circuit|closed circuit|short circuit|ac current|dc current
alternating current|direct current|frequency|hertz|duty cycle|impedance|reactance|capacitance|inductance|inductor|transformer|magnetic field|electromagnet
electromagnetic induction|static electricity|conductor|insulator|semiconductor|pn junction|npn transistor|pnp transistor|op amp|comparator|555 timer|logic gate
and gate|xor gate|nand gate|flip flop|binary counter|decoder|analog signal|digital signal|square wave|sine wave|rms voltage|peak voltage|electrical noise
low pass filter|high pass filter|oscillator|resonance|decibel|battery capacity|mah|battery charger|battery voltage|aa battery|alkaline battery
electrical ground|neutral wire|live wire|circuit breaker|wire gauge|electrical wire|heat sink|rectifier|bridge rectifier|generator|alternator|dynamo
solar cell|ammeter|voltmeter|ohmmeter|electric shock|voltage drop|voltage spike|power factor|phantom power|led resistor|current limiting resistor
resistor color code|capacitor polarity|flyback diode|schottky diode|triac|thyristor|igbt|relay coil|contactor|toggle switch|spdt switch|circuit board
motherboard|integrated circuit|microchip|soldering|solder flux|desoldering|heat shrink tubing|electrical tape|crimp connector|dupont wires|jst connector
terminal block|header pins|electric circuit|circuit diagram|electronic components|electronics engineer|electric motor|brushless motor|loudspeaker|microphone"""
COMPUTERS = """binary number|hexadecimal|two's complement|bit|byte|kilobyte|ascii|unicode|cpu|ram|rom|flash memory|cache memory|register|clock speed
assembly language|machine code|compiler|interpreter|linker|debugger|breakpoint|operating system|rtos|kernel|device driver|firmware update|embedded system
embedded systems engineer|embedded software|iot|iot device|edge computing|machine learning|tinyml|neural network|computer vision|algorithm|flowchart
pseudocode|data structure|open source|software engineer|computer program|source code|text editor|terminal|command line|git|github|git commit|git branch
linux|ssh|docker|api|rest api|json file|csv file|xml|database|sql|sqlite|ip address|mac address|dns|dhcp|router|wifi password|wifi signal|wifi channel
2.4 ghz|port forwarding|firewall|https|ssl certificate|tcp|udp|ping|latency|bandwidth|cloud server|localhost|html|css|javascript|web page|encryption|aes
hash function|checksum|crc|parity bit|baud rate|usb|usb c|usb hub|com port|serial port|rs232|rs485|can bus|modbus|spi|uart|ethernet cable|bluetooth|zigbee
lorawan|nfc|gps|gsm module|sim card|esp now"""
C_CODE = """c programming|c language|c code|c++|c++ code|c++ class|c++ vector|c++ string|c++ pointer|c pointer|c array|c string|c struct|printf|scanf
header file|#include|#define|main function|return 0|int|float|double|char|boolean|unsigned int|long int|data type|global variable|local variable
static variable|constant|volatile|malloc|memory leak|heap memory|stack memory|stack overflow|segmentation fault|undefined reference|syntax error
runtime error|logic error|semicolon|curly braces|switch case|do while loop|nested loop|infinite loop|break statement|continue statement|recursion
linked list|queue|binary search|bubble sort|sorting algorithm|big o notation|hash table|object oriented programming|class and object|inheritance|polymorphism
constructor|namespace|bitwise operator|modulo operator|type casting|random number|delay|millis|map function|digitalwrite|analogread|analogwrite|pinmode
serial print|serial begin|void setup|void loop|state machine|callback function|code comments|variable name|code indentation"""
RUST = """rust programming language|rust language|rust code|rust program|rust string|rust str|rust slice|rust array|rust tuple|rust ownership
rust borrow checker|rust reference|rust mutable variable|rust loop|rust for loop|rust while loop|rust if let|rust struct|rust impl|rust generics|rust box
rust rc|rust arc|rust refcell|rust async|rust tokio|rust thread|rust channel|rust mutex|rust error handling|rust unwrap|rust panic|rust println|rust format
rust integer|rust overflow|rust const|rust static|rust module|rust test|rust documentation|clippy|rustfmt|rust analyzer|cargo build|cargo run|cargo add
cargo toml|rustup|rust nightly|no_std|rust unsafe|rust ffi|serde|rust json|rust file|rust input|rust random number|rust sleep|rust time|rust regex|rust sort
rust hashset|rust u8|rust char|rust dyn|rust derive|rust copy trait|rust clone|rust default|rust into|rust map|rust filter|rust collect|rust function
rust return|rust memory safety|rust garbage collector|rust compile time|rust binary size|rust shadowing|rust turbofish|rust question mark"""
PROJECTS = """arduino project|esp32 project|iot project|robot|robot car|line follower robot|obstacle avoiding robot|robot arm|drone|pid controller
smart home|home automation|smart irrigation system|weather station|fire alarm system|security alarm|door lock system|attendance system|traffic light
smart parking system|water level indicator|automatic plant watering|health monitoring system|smart dustbin|digital clock|thermostat|digital thermometer
weighing scale|music player|led matrix|led cube|macro keyboard|electronic voting machine|solar tracker|gps tracker|rc car|3d printer|capstone project
science fair project|electronics project|remote control|electronic dice|metal detector|gas leak detector|night light|smart mirror|data logger"""
GROUPS = [
    ("electric", ELECTRICITY, OF_A_THING),
    ("computer", COMPUTERS, OF_A_THING),
    ("code", C_CODE, OF_CODE),
    ("rust", RUST, OF_CODE),
    ("project", PROJECTS, OF_A_PROJECT),
]

# For the first contact: beginnings and things that no pool had before.
FRESH_FRAMES = [
    "explain {}", "is there a {}", "are {}", "will {}", "could {}", "how come {}", "what if {}", "why can't {}", "who {}", "how often {}", "how big {}",
    "how small {}", "how hot {}", "how accurate {}", "what do i need to {}", "is it possible to {}", "at what {}", "do {}",
]
FRESH_THINGS = """proximity sensor|barometer|accelerometer|gyroscope|compass module|relay board|esp32 board|breadboard circuit|smd resistor|lcd screen
touch screen|wire stripper|3d printed case|power switch|dip switch|knob|siren|piezo|stepper driver|gear motor|servo arm|robot wheel|voltage sensor
current sensor|sound module|voice recognition module|sd card|usb port|charging module|signal generator|logic level|interrupt pin|timer interrupt
loop function|library manager|compile error|upload error|code editor|rust book|rust project|rust tutorial|cargo project|git repository
electronics lab|electronics kit|battery holder|motor speed|sensor data|sensor reading|circuit simulation"""


def fresh_beginnings():
    for thing in FRESH_THINGS.replace("\n", "|").split("|"):
        for frame in FRESH_FRAMES:
            yield "fresh", thing.strip(), frame.format(thing.strip())


def beginnings():
    for kind, names, frames in GROUPS:
        for thing in names.replace("\n", "|").split("|"):
            for frame in frames:
                yield kind, thing.strip(), frame.format(thing.strip())


def by_hash(question):
    return hashlib.sha256(("liyab round 29 pool nine " + question).encode()).hexdigest()


def collect(raw_file, part, parts, source=beginnings):
    """Every `parts`th beginning. What is there already is not asked again."""
    path = Path(raw_file)
    found = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    mine = [one for number, one in enumerate(sorted(set(source()), key=lambda one: by_hash(one[2]))) if number % parts == part]
    failed = 0
    for number, (kind, thing, beginning) in enumerate(mine):
        if beginning in found:
            continue
        try:
            found[beginning] = {"kind": kind, "thing": thing, "suggested": two.suggestions(beginning)}
            failed = 0
        except (OSError, ValueError, IndexError) as problem:
            failed += 1
            print("no answer at", repr(beginning), str(problem)[:80], flush=True)
            if failed >= 5:
                break
            time.sleep(20.0)
        if number % 25 == 0:
            path.write_text(json.dumps(found, ensure_ascii=False), encoding="utf-8")
        time.sleep(1.0)
    path.write_text(json.dumps(found, ensure_ascii=False), encoding="utf-8")
    print(len(found), "of", len(mine), "beginnings,", sum(len(one["suggested"]) for one in found.values()), "suggestions", flush=True)


def deal(folder, known_file, raw_files, names, taken_files=()):
    """Two sealed lists of whole questions, by a hash, before anything is read. The rest is to learn from. What is stored in the bank
    already, or stands in one of `taken_files`, is left out."""
    seen = set()
    for line in Path(known_file).read_text(encoding="utf-8").split("\n"):
        cells = line.split("\t")
        if len(cells) > 2 and not line.startswith("#"):
            seen.update(two.bag(two.plain(form)) for form in cells[1].split("|"))
    stored = len(seen)
    for file in taken_files:
        path = Path(file)
        taken = json.loads(path.read_text(encoding="utf-8")) if path.suffix == ".json" else path.read_text(encoding="utf-8").splitlines()
        seen.update(two.bag(two.plain(question)) for question in taken)
    questions = {}
    for raw_file in raw_files:
        for one in json.loads(Path(raw_file).read_text(encoding="utf-8")).values():
            for suggestion in one["suggested"]:
                question = two.plain(suggestion)
                if two.fits(question):
                    questions.setdefault(question, one["kind"])
    distinct = []
    known = 0
    for question in sorted(questions, key=by_hash):
        words = two.bag(question)
        if words in seen:
            known += 1
            continue
        seen.add(words)
        distinct.append(question)
    whole = [question for question in distinct if len(question.split()) >= 5]
    for number, name in enumerate(names):
        sealed = whole[number * 100 : number * 100 + 100]
        Path(folder, f"search-box-{name}.txt").write_text("\n".join(sealed) + "\n", encoding="utf-8", newline="\n")
        print(name, len(sealed), hashlib.sha256(("\n".join(sealed) + "\n").encode()).hexdigest()[:16])
    dealt = set(whole[: 100 * len(names)])
    rest = [question for question in distinct if question not in dealt]
    print(len(questions), "questions that fit,", known, "stored already or twice,", stored, "in the bank;", len(rest), "to learn from")
    return rest


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        collect(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]))
    elif sys.argv[1] == "collect-ten":
        collect(sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), fresh_beginnings)
    elif sys.argv[1] == "deal":
        rest = deal(sys.argv[2], sys.argv[3], sys.argv[4:], ("twenty-two", "twenty-three"))
        Path(sys.argv[2], "search-box-nine-rest.json").write_text(json.dumps(rest, ensure_ascii=False, indent=0), encoding="utf-8")
    elif sys.argv[1] == "deal-ten":
        rest = deal(sys.argv[2], sys.argv[3], [sys.argv[4]], ("twenty-four", "twenty-five"), sys.argv[5:])
        Path(sys.argv[2], "search-box-ten-rest.json").write_text(json.dumps(rest, ensure_ascii=False, indent=0), encoding="utf-8")
    elif sys.argv[1] == "count":
        everything = sorted(set(beginnings()))
        print(len(everything), "beginnings")
