"""What people really type, a second time: 1,166 other beginnings for the search box.

The first study (round26/search_box.py) asked for the suggestions to 674 beginnings and used its three sealed lists up. This
one asks for the suggestions to beginnings that were not among them: 62 other parts, other forms for the parts of the first
study, other subjects, how a thing is done in Rust, and the words a question begins with. The rule for what is no question
for a programming tool was written before anything was fetched. It has more words than the first one, because the first pool
showed what else goes by the same names: telephones, cars, lavatories, games, films and medicine.

    python -B search_box_two.py collect RAW.json              asks the search box, about one question a second
    python -B search_box_two.py deal RAW.json FIRST.json FOLDER

`deal` leaves out every question that the first study had, orders the rest by a hash and deals it into four lists of 100
(`four` to `seven`) and a rest for learning. Nobody picks a question.
"""

import hashlib
import json
import re
import sys
import time
import urllib.parse
import urllib.request

FIRST_PARTS = [
    "servo motor", "dc motor", "stepper motor", "l298n", "relay module", "ultrasonic sensor", "pir sensor", "ir sensor", "ldr",
    "dht11", "soil moisture sensor", "rain sensor", "mq2 gas sensor", "flame sensor", "water level sensor", "sound sensor",
    "touch sensor", "load cell", "rfid", "keypad", "lcd", "oled", "7 segment display", "buzzer", "push button", "potentiometer",
    "joystick", "ws2812 led strip", "rgb led", "hc-05", "gps module", "sim800l", "sd card module", "mpu6050", "ds18b20",
    "fingerprint sensor", "hall sensor", "acs712", "voltage sensor", "color sensor", "water pump", "solenoid lock",
    "solar panel", "rtc", "transistor", "breadboard", "led",
]

OTHER_FORMS = [
    "{} esp32 code",
    "{} arduino wiring",
    "how to test {} with",
    "what is {} used for in",
    "how to control {} with arduino",
]

OTHER_PARTS = [
    "bme280", "bmp280", "max30102", "hx711", "tcs3200", "vl53l0x", "ir receiver", "tm1637", "max7219", "74hc595", "pca9685",
    "a4988", "28byj-48", "nrf24l01", "lora module", "esp32 cam", "i2s microphone", "dfplayer mini", "mcp2515", "reed switch",
    "tilt sensor", "limit switch", "thermistor", "lm35", "ds3231", "pzem-004t", "turbidity sensor", "ph sensor", "tds sensor",
    "heart rate sensor", "emg sensor", "flex sensor", "force sensor", "vibration motor", "vibration sensor", "mq135", "mq3",
    "co2 sensor", "dust sensor", "anemometer", "rotary encoder", "e-paper display", "tft display", "optocoupler", "mosfet",
    "diode", "capacitor", "resistor", "voltage regulator", "buck converter", "lipo battery", "18650 battery", "level shifter",
    "esp32 speaker", "peltier", "solid state relay", "linear actuator", "brushless motor", "laser sensor", "ina219",
    "ads1115", "photoresistor",
]

ABOUT_ANOTHER_PART = [
    "how to connect {} to esp32",
    "how to use {} with arduino",
    "esp32 {} ",
    "arduino {} code",
    "{} not working",
    "how does {} work",
    "{} vs ",
]

OTHER_SUBJECTS = [
    "i2s", "can bus", "modbus", "rs485", "dma", "pid", "debounce", "state machine", "string", "array", "struct", "function",
    "loop", "serial print", "random number", "map function", "if else", "switch case", "for loop", "while loop", "boolean",
    "float", "global variable", "bitwise", "external interrupt", "sleep mode", "brownout", "reset button", "boot button",
    "static ip", "tcp server", "udp", "bluetooth serial", "partition", "flash memory", "psram", "dual core", "clock speed",
    "5v pin", "3.3v pin", "gnd", "analog output", "touch pin", "strapping pins", "usb serial driver", "soldering",
]

ABOUT_ANOTHER_SUBJECT = [
    "esp32 {} ",
    "arduino {} ",
    "how to use {} in arduino",
    "what is {} in microcontroller",
]

IN_RUST = [
    "print", "read input", "convert string to int", "convert int to string", "convert u8 to char", "convert float to int",
    "sort a vector", "split a string", "compare strings", "concatenate strings", "round a float", "sleep",
    "generate a random number", "create a struct", "return multiple values", "break out of a loop", "iterate over an array",
    "clone", "borrow", "pass by reference", "use a module", "import", "comment", "write a test", "debug", "handle errors",
    "use match", "use option", "declare a constant", "use a global variable", "format a string", "print hex", "shift bits",
    "define a function", "loop with index", "initialize an array", "add to a vector", "check type", "implement a trait",
    "write a macro", "share data between threads", "use a closure",
]

OF_RUST_ITSELF = [
    "what does & mean in rust", "what does mut mean in rust", "what does ? mean in rust", "what does unwrap do in rust",
    "what is a crate in rust", "what is ownership in rust", "what is a trait in rust", "what is a lifetime in rust",
    "what is a slice in rust", "what is a macro in rust", "why is rust ", "why does rust ", "is rust ", "can rust ",
    "rust vs c ", "rust vs c++ embedded", "rust vs arduino", "learn embedded rust", "rust embedded hal", "rust esp-hal ",
    "rust embassy ", "rust rtic ", "rust defmt ", "rust probe-rs ", "rust heapless ", "rust cortex-m ", "rust volatile ",
    "rust interrupt ", "rust gpio ", "rust i2c ", "rust spi ", "rust uart ", "rust pwm ", "rust adc ", "rust wifi esp32",
    "rust mqtt esp32", "rust web server esp32", "rust blink led", "rust stm32 blue pill", "rust raspberry pi pico w",
    "error e0382", "error e0499", "error e0502", "error e0308", "error e0277", "rust borrowed value does not live long enough",
    "rust use of moved value", "rust cannot move out of", "rust expected struct", "rust linker error", "rust analyzer not",
]

QUESTION_WORDS = [
    "how to", "how do i", "how does", "why is my", "why does my", "what is", "can", "does", "is", "which", "how many",
    "how much", "how long", "how far", "do i need", "should i use", "where is", "when to use",
]

BOARDS = [
    "esp32", "arduino", "arduino uno", "raspberry pi pico", "stm32", "esp32 c3", "microcontroller", "sensor",
]

PROJECTS = [
    "esp32 projects ", "esp32 project with ", "arduino project with ", "iot project using esp32 ", "smart home using esp32 ",
    "automatic arduino ", "arduino alarm ", "esp32 alarm ", "esp32 clock ", "esp32 weather ", "esp32 robot ", "esp32 car ",
    "esp32 irrigation ", "esp32 attendance ", "esp32 door lock ", "esp32 temperature ", "esp32 monitoring ", "esp32 remote ",
    "arduino robot ", "arduino traffic light ", "arduino calculator ", "arduino counter ", "arduino timer ", "arduino thermometer ",
    "line follower arduino ", "obstacle avoiding robot ", "digital clock arduino ", "smart dustbin ", "fire alarm arduino ",
    "home automation esp32 ", "water level esp32 ", "fan speed arduino ", "distance meter arduino ", "password door lock ",
]

NOT_FOR_LIA = re.compile(
    r"\b(price|prices|buy|shop|shopee|lazada|amazon|philippines|near me|pdf|ppt|datasheet|download|free|fritzing|proteus|"
    r"tinkercad|wokwi|easyeda|kicad|altium|symbol|png|image|images|video|youtube|instructables|github|reddit|course|book|books|"
    r"tutorialspoint|geeksforgeeks|w3schools|micropython|python|circuitpython|esp idf|esp-idf|espidf|home assistant|esphome|tasmota|"
    r"scratch|matlab|simulink|labview|blynk|thingspeak|random nerd|randomnerdtutorials|last minute engineers|"
    r"game|skin|skins|server hosting|stack overflow|interview|mcq|quiz|viva|wikipedia|"
    r"iphone|ipad|android|samsung|airpods|macbook|laptop|phone|phones|tablet|windows 10|windows 11|ps4|ps5|xbox|steam|switch 2|"
    r"nintendo|roblox|minecraft|dayz|phasmophobia|discord|netflix|movie|film|"
    r"car battery|truck|motorcycle|toyota|honda|tesla|bmw|ford|o2|toilet|furnace|washing machine|refrigerator|aircon|"
    r"hair|skin care|blood|pregnancy|prostate|sperm|acne|hormone|aquarium fish|"
    r"tv|headphones|outlet cover|ring camera|doorbell camera|jackery|bluetti|"
    r"hindi|tamil|telugu|urdu|espanol|deutsch|bangla|malayalam|kaise|"
    r"harry potter|cosmetic|makeup|stock|share price|salary|jobs)\b"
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
    for part in FIRST_PARTS:
        for form in OTHER_FORMS:
            yield "part", part, form.format(part)
    for part in OTHER_PARTS:
        for form in ABOUT_ANOTHER_PART:
            yield "part", part, form.format(part)
    for subject in OTHER_SUBJECTS:
        for form in ABOUT_ANOTHER_SUBJECT:
            yield "subject", subject, form.format(subject)
    for deed in IN_RUST:
        yield "rust", deed, f"how to {deed} in rust"
        yield "rust", deed, f"rust {deed} "
    for start in OF_RUST_ITSELF:
        yield "rust", start.strip(), start
    for board in BOARDS:
        for word in QUESTION_WORDS:
            yield "question", f"{word} {board}", f"{word} {board} "
    for project in PROJECTS:
        yield "project", project.strip(), project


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
    return " ".join(re.findall(r"[a-z0-9.+#_&?-]+", question.lower())).strip("?. ")


def fits(question):
    words = question.split()
    return 3 <= len(words) <= 14 and question.isascii() and not NOT_FOR_LIA.search(question)


SMALL_WORDS = {"a", "an", "the", "with", "to", "using", "for", "in", "on", "and", "of"}


def bag(question):
    """A word order that differs is the same question: "esp32 servo code" and "servo code esp32"."""
    return frozenset(question.split()) - SMALL_WORDS


def by_hash(question):
    return hashlib.sha256(("liyab round 27 " + question).encode()).hexdigest()


def deal(raw_file, first_file, folder):
    with open(raw_file, encoding="utf-8") as handle:
        found = json.load(handle)
    with open(first_file, encoding="utf-8") as handle:
        first = json.load(handle)
    seen = {bag(plain(suggestion)) for one in first.values() for suggestion in one["suggested"]}
    questions = {}
    for one in found.values():
        for suggestion in one["suggested"]:
            question = plain(suggestion)
            if fits(question):
                questions.setdefault(question, (one["kind"], one["thing"]))
    distinct = []
    known = 0
    for question in sorted(questions, key=by_hash):
        words = bag(question)
        if words in seen:
            known += 1
            continue
        seen.add(words)
        distinct.append(question)
    # Two questions at most of one thing in a list.
    share = {"part": 45, "subject": 15, "rust": 20, "question": 12, "project": 8}
    left = list(distinct)
    for name in ("four", "five", "six", "seven"):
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
    with open(f"{folder}/search-box-rest-two.txt", "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(left) + "\n")
    print("rest", len(left), "of", len(distinct), "new questions;", known, "of", len(questions), "were known or the same")


if __name__ == "__main__":
    if sys.argv[1] == "collect":
        collect(sys.argv[2])
    else:
        deal(sys.argv[2], sys.argv[3], sys.argv[4])
