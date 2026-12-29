"""What people really type: questions for Lia out of the suggestions of a search box.

The lists of a lab class were written by the assistant that develops Liyab, so they hold what that one thinks a class
would ask. A search box suggests what many people have typed before. This script asks for the suggestions to a fixed list of
beginnings, leaves out what is no question for a programming tool by a rule that is written here before anything is fetched,
and orders the rest by a hash. Nobody picks a question.

    python -B search_box.py collect RAW.json       asks the search box, about one question a second
    python -B search_box.py deal RAW.json FOLDER   orders the questions and deals them into the lists

The lists: `one` is read at once, `two` and `three` stay unread until a program is frozen, and the rest is for learning.
"""

import hashlib
import json
import re
import sys
import time
import urllib.parse
import urllib.request

PARTS = [
    "servo motor", "dc motor", "stepper motor", "l298n", "relay module", "ultrasonic sensor", "pir sensor", "ir sensor", "ldr",
    "dht11", "soil moisture sensor", "rain sensor", "mq2 gas sensor", "flame sensor", "water level sensor", "sound sensor",
    "touch sensor", "load cell", "rfid", "keypad", "lcd", "oled", "7 segment display", "buzzer", "push button", "potentiometer",
    "joystick", "ws2812 led strip", "rgb led", "hc-05", "gps module", "sim800l", "sd card module", "mpu6050", "ds18b20",
    "fingerprint sensor", "hall sensor", "acs712", "voltage sensor", "color sensor", "water pump", "solenoid lock",
    "solar panel", "battery", "rtc", "transistor", "breadboard", "led",
]

ABOUT_A_PART = [
    "how to connect {} to esp32",
    "how to use {} with",
    "esp32 {} ",
    "arduino {} code",
    "why is my {} ",
    "{} not ",
    "how does a {} ",
    "can {} ",
]

SUBJECTS = [
    "wifi", "web server", "deep sleep", "interrupt", "pwm", "adc", "i2c", "spi", "uart", "bluetooth", "ble", "mqtt", "firebase",
    "esp now", "websocket", "ota update", "watchdog", "timer", "freertos", "eeprom", "json", "http request", "ntp time",
    "serial monitor", "millis", "delay", "analog read", "digital pin", "pull up resistor", "voltage divider", "bootloader",
    "upload error", "com port", "access point", "captive portal", "google sheets", "telegram bot", "email", "low power",
    "pinout",
]

ABOUT_A_SUBJECT = [
    "esp32 {} ",
    "how to use {} on esp32",
    "what is {} in arduino",
    "why is my esp32 {} ",
    "raspberry pi pico {} ",
    "esp32 {} not ",
]

OF_RUST = [
    "embedded rust ", "embedded rust esp32 ", "embedded rust stm32 ", "embedded rust pico ", "rust esp32 ", "rust no_std ",
    "rust on microcontroller ", "rust borrow checker ", "rust ownership ", "rust cannot borrow ", "rust string ", "rust array ",
    "rust struct ", "rust enum ", "rust match ", "rust for loop ", "rust while loop ", "rust function ", "rust variable ",
    "rust mut ", "rust option ", "rust result ", "rust unwrap ", "rust closure ", "rust trait ", "rust generic ", "rust lifetime ",
    "rust vec ", "rust hashmap ", "rust u8 to ", "rust overflow ", "rust cast ", "rust const vs ", "rust static ", "rust panic ",
    "rust macro ", "rust module ", "rust crate ", "rust cargo ", "rust async ", "rust thread ", "rust error ", "rust mismatched types ",
    "rust print ", "rust loop ", "rust if ", "rust slice ", "rust reference ", "rust tuple ", "rust unsafe ",
]

# Left out before anything was fetched: shops and prices, files to download, drawings of other programs, other languages for
# the chip, and words that show that somebody wants a page and not an answer.
NOT_FOR_LIA = re.compile(
    r"\b(price|prices|buy|shop|shopee|lazada|amazon|philippines|near me|pdf|ppt|datasheet|download|free|fritzing|proteus|"
    r"tinkercad|wokwi|easyeda|kicad|altium|symbol|png|image|images|video|youtube|instructables|github|reddit|course|book|books|"
    r"tutorialspoint|geeksforgeeks|w3schools|micropython|python|circuitpython|esp idf|esp-idf|espidf|home assistant|esphome|tasmota|"
    r"scratch|matlab|simulink|labview|blynk|thingspeak|random nerd|randomnerdtutorials|last minute engineers|"
    r"game|skin|skins|server hosting|stack overflow|interview|mcq|quiz|viva|wikipedia)\b"
)


def suggestions(beginning):
    """What the box suggests to somebody in the Philippines who has typed this so far."""
    address = "https://suggestqueries.google.com/complete/search?" + urllib.parse.urlencode(
        {"client": "firefox", "hl": "en", "gl": "ph", "q": beginning}
    )
    request = urllib.request.Request(address, headers={"User-Agent": "Mozilla/5.0 (study of beginners' questions)"})
    with urllib.request.urlopen(request, timeout=20) as answer:
        charset = answer.headers.get_content_charset() or "utf-8"
        return json.loads(answer.read().decode(charset, "replace"))[1]


def beginnings():
    for part in PARTS:
        for form in ABOUT_A_PART:
            yield "part", part, form.format(part)
    for subject in SUBJECTS:
        for form in ABOUT_A_SUBJECT:
            yield "subject", subject, form.format(subject)
    for start in OF_RUST:
        yield "rust", start.strip(), start


def collect(raw_file):
    try:
        with open(raw_file, encoding="utf-8") as handle:
            found = json.load(handle)
    except FileNotFoundError:
        found = {}
    for kind, thing, beginning in beginnings():
        if beginning in found:
            continue
        try:
            found[beginning] = {"kind": kind, "thing": thing, "suggested": suggestions(beginning)}
        except OSError as problem:
            print("stopped at", repr(beginning), problem)
            break
        with open(raw_file, "w", encoding="utf-8") as handle:
            json.dump(found, handle, ensure_ascii=False, indent=1)
        time.sleep(1.0)
    print(len(found), "beginnings,", sum(len(one["suggested"]) for one in found.values()), "suggestions")


def plain(question):
    return " ".join(re.findall(r"[a-z0-9.+#_-]+", question.lower()))


def fits(question):
    words = question.split()
    return 3 <= len(words) <= 14 and question.isascii() and not NOT_FOR_LIA.search(question)


def by_hash(question):
    return hashlib.sha256(("liyab round 26 " + question).encode()).hexdigest()


def deal(raw_file, folder):
    with open(raw_file, encoding="utf-8") as handle:
        found = json.load(handle)
    questions = {}
    for one in found.values():
        for suggestion in one["suggested"]:
            question = plain(suggestion)
            if fits(question):
                questions.setdefault(question, (one["kind"], one["thing"]))
    ordered = sorted(questions, key=by_hash)
    # A word order that differs is the same question: "esp32 servo code" and "servo code esp32".
    seen = set()
    distinct = []
    for question in ordered:
        bag = frozenset(question.split()) - {"a", "an", "the", "with", "to", "using", "for", "in", "on", "and", "of"}
        if bag not in seen:
            seen.add(bag)
            distinct.append(question)
    # Three questions at most of one thing in a list, and every second one about a part, the others by turns of Rust and a subject.
    share = {"part": 50, "subject": 30, "rust": 20}
    left = list(distinct)
    for name in ("one", "two", "three"):
        taken = []
        of_kind = dict.fromkeys(share, 0)
        of_thing = {}
        for question in left:
            kind, thing = questions[question]
            if of_kind[kind] < share[kind] and of_thing.get(thing, 0) < 3:
                taken.append(question)
                of_kind[kind] += 1
                of_thing[thing] = of_thing.get(thing, 0) + 1
        left = [question for question in left if question not in set(taken)]
        with open(f"{folder}/search-box-{name}.txt", "w", encoding="utf-8", newline="\n") as handle:
            handle.write("\n".join(taken) + "\n")
        print(name, len(taken), of_kind)
    with open(f"{folder}/search-box-rest.txt", "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(left) + "\n")
    print("rest", len(left), "of", len(distinct), "different questions, from", len(questions))


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3])
