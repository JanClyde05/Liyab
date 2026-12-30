"""What people really type, a seventh time: whole questions and not names of things (Round 28).

The made-up sentences of a class reach each other well, and hardly any of 2,761 titles that real people wrote (study 41). So the
sentences to learn from and to be tested with have to come from people. Every beginning here is that of a question.

    python -B search_box_seven.py collect RAW.json
    python -B search_box_seven.py collect-more MORE.json     (for the bank only: the sealed lists come from the first)
    python -B search_box_seven.py collect-other OTHER.json   (the same)
    python -B search_box_seven.py collect-rest REST.json     (the same)
    python -B search_box_seven.py deal RAW.json FOLDER KNOWN.tsv
"""

import hashlib
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round27"))
import search_box_two as two

FRAMES = [
    "how do i connect {}", "how do i use {}", "how do i know if {}", "why is my {}", "why does my {}", "can i use {}", "can i connect {}",
    "do i need {}", "should i use {}", "is it safe to {}", "what happens if {}", "how many {}", "how long does {}", "which {}", "my {} is not",
    "what is the best {}", "how to fix {}", "how to test {}",
]
# And a third collection with other ways to begin, for the bank only.
OTHER_FRAMES = [
    "how to make {}", "how to program {}", "how to wire {}", "how to control {}", "how to power {}", "how to read {}", "how much {}", "what does {}",
    "what can i do with {}", "where to put {}", "when to use {}", "why use {}", "is {} safe", "can {} be", "does {} need", "{} not working after",
    "how to choose {}", "how to stop {}", "how to reset {}", "how to make {} without",
]
THINGS = {
    "board": ["esp32", "arduino", "raspberry pi pico", "stm32", "microcontroller"],
    "part": [
        "servo motor", "stepper motor", "dc motor", "relay", "led", "led strip", "ultrasonic sensor", "dht11", "oled display", "lcd display",
        "sd card module", "rfid", "keypad", "push button", "buzzer", "gps module", "soil moisture sensor", "water pump", "motor driver",
        "joystick", "potentiometer", "photoresistor", "pir sensor", "gas sensor", "load cell", "temperature sensor", "bluetooth module",
        "microphone module", "camera module", "solenoid",
    ],
    "electric": [
        "breadboard", "resistor", "capacitor", "transistor", "mosfet", "diode", "lithium battery", "9v battery", "power supply", "usb cable",
        "multimeter", "soldering iron", "voltage regulator", "jumper wires", "pull up resistor",
    ],
    "code": ["i2c", "pwm", "interrupt", "serial monitor", "arduino code", "rust", "rust compiler", "cargo", "embedded rust", "programming"],
}


MORE_THINGS = {
    "board": ["esp32 c3", "esp32 s3", "esp8266", "arduino nano", "arduino uno", "attiny85", "teensy", "micro bit", "raspberry pi 5", "raspberry pi zero"],
    "part": [
        "hc-05", "nrf24l01", "lora module", "neopixel", "ws2812b", "7 segment display", "e ink display", "tft display", "rotary encoder", "limit switch",
        "hall effect sensor", "reed switch", "flex sensor", "force sensor", "ph sensor", "water flow sensor", "rain sensor", "flame sensor", "sound sensor",
        "color sensor", "fingerprint sensor", "heart rate sensor", "mpu6050", "bme280", "ds18b20", "ina219", "hx711", "rtc module", "l298n", "a4988",
        "tp4056", "linear actuator", "peltier module", "cooling fan", "heating element", "electric door lock", "vibration motor", "speaker", "audio amplifier",
        "thermistor", "thermocouple", "touch sensor", "infrared sensor", "ir receiver", "antenna", "radar sensor", "lidar", "water level sensor", "light sensor",
    ],
    "electric": [
        "buck converter", "boost converter", "18650 battery", "lipo battery", "solar panel", "voltage divider", "optocoupler", "h bridge", "crystal oscillator",
        "fuse", "zener diode", "level shifter", "shift register", "multiplexer", "logic analyzer", "oscilloscope", "bench power supply", "solder", "perfboard",
        "pcb", "ground wire", "short circuit", "potentiometer wiring", "coin cell battery", "power bank",
    ],
    "code": [
        "eeprom", "watchdog timer", "bootloader", "firmware", "gpio pin", "analog pin", "usb to ttl", "wifi module", "mqtt", "web server", "websocket",
        "bluetooth low energy", "http request", "json", "freertos", "arduino library", "arduino ide", "platformio", "vs code", "pointer", "array", "struct",
        "for loop", "while loop", "if statement", "function", "variable", "string", "async", "thread", "mutex", "rust vector", "rust hashmap", "rust iterator",
        "rust closure", "rust trait", "rust lifetime", "rust enum", "rust match", "rust result", "rust option", "rust macro", "rust crate", "unit test",
    ],
}


def beginnings(things=THINGS, frames=FRAMES):
    for kind, names in things.items():
        for thing in names:
            for frame in frames:
                yield kind, thing, frame.format(thing)


def by_hash(question):
    return hashlib.sha256(("liyab round 28 pool seven " + question).encode()).hexdigest()


def deal(raw_file, folder, known_file):
    with open(raw_file, encoding="utf-8") as handle:
        found = json.load(handle)
    seen = set()
    with open(known_file, encoding="utf-8") as handle:
        for line in handle:
            fields = line.split("\t")
            if len(fields) > 1 and not line.startswith("#"):
                seen.update(two.bag(two.plain(form)) for form in fields[1].split("|"))
    questions = {}
    for one in found.values():
        for suggestion in one["suggested"]:
            question = two.plain(suggestion)
            if two.fits(question) and len(question.split()) >= 5:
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
    for number, name in enumerate(("eighteen", "nineteen")):
        with open(f"{folder}/search-box-{name}.txt", "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(distinct[number * 100 : number * 100 + 100]) + "\n")
    with open(f"{folder}/search-box-seven-rest.json", "w", encoding="utf-8", newline="\n") as handle:
        json.dump(distinct[200:], handle, ensure_ascii=False, indent=0)
    print(len(distinct), "new questions of", len(questions), "and", known, "were stored already;", max(0, len(distinct) - 200), "to learn from")


if __name__ == "__main__":
    if sys.argv[1] in ("collect", "collect-more", "collect-other", "collect-rest"):
        chosen = {
            "collect": lambda: beginnings(),
            "collect-more": lambda: beginnings(MORE_THINGS),
            "collect-other": lambda: beginnings(THINGS, OTHER_FRAMES),
            "collect-rest": lambda: beginnings(MORE_THINGS, OTHER_FRAMES),
        }
        two.beginnings = chosen[sys.argv[1]]
        two.collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3], sys.argv[4])
