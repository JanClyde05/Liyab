"""What a request is made of, and every combination of it: the five tables of Round 30. Python 3.11+, standard library only.

A list of requests shows the gaps that somebody fell into. A table shows the others: 14 things that do something by 27 that set them off by ten
ways to say it, 15 deeds by 20 causes, two things for the same time, a cause that has to last, a thing with a number. The rules that put
programs together are asked alone, without the network (`liyab-check ask-each FILE --by-request`), so all 5,403 take a minute.

A program counts when it has the lines of every half of its request, and where the order matters in that order. It was the order that had been
forgotten first: "open a servo and close it after 3 seconds" stood at 60 of 60, and every one of the 60 waited and opened then
(docs/research/44-what-was-asked-for-and-what-she-gave.md). The counts are floors: a change that loses a program fails the verification.
And every different program is built for a board by tools/verify.py: eight of the lasting causes had all their marks, and used a name that no
line had made.

To see what is missing: python tools/lia_tables.py CHECKER
"""
from __future__ import annotations

from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

# What is switched, turned or shown, and the line that shows it is in the program.
THINGS = {
    'LED': r'board\.led|Light::at|lamp|\.pwm\(',
    'relay': r'relay',
    'servo': r'Servo::new',
    'DC motor': r'Motor::new|motor',
    'stepper motor': r'Stepper::new|steps\(',
    'fan': r'fan|Motor::new',
    'water pump': r'pump|Motor::new',
    'buzzer': r'Buzzer::new|buzzer',
    'LED strip': r'Strip::new',
    'RGB LED': r'color\(|Strip::new',
    'solenoid': r'valve|solenoid|lock',
    'LCD': r'Lcd::new',
    'OLED': r'Oled::new',
    '7 segment display': r'Tm1637::new',
}
INPUTS = {
    'a button': r'button|Button::at',
    'a switch': r'input_pullup|button|Button::at',
    'a potentiometer': r'analog\(',
    'a joystick': r'analog\(',
    'an ultrasonic sensor': r'Ultrasonic::new',
    'a PIR sensor': r'motion|input\(',
    'an LDR': r'analog\(|input',
    'a temperature sensor': r'Dht|Ds18b20|temperature',
    'a sound sensor': r'analog\(|input\(',
    'a touch sensor': r'input\(',
    'an IR remote': r'IrRemote::new',
    'a keypad': r'Keypad::new',
    'the serial monitor': r'heard\(',
    'a soil moisture sensor': r'analog\(',
    'a rotary encoder': r'RotaryEncoder::new',
    'a tilt sensor': r'input|Mpu6050',
    'a reed switch': r'input',
    'a hall effect sensor': r'input',
    'a flame sensor': r'input|analog',
    'a gas sensor': r'analog\(|input',
    'a rain sensor': r'analog\(|input',
    'a water level sensor': r'analog\(|input',
    'an MPU6050': r'Mpu6050::new',
    'a DHT11': r'Dht',
    'an IR sensor': r'input\(|IrRemote',
    'a timer': r'wait_ms|Every|milsec',
    'an RTC': r'Ds3231::new',
}


def bare(name):
    return re.sub(r'^(a|an|the) ', '', name)


def capital(words):
    return words[:1].upper() + words[1:]


CONTROLS = [
    lambda x, y: f'Controlling {x} using {y}',
    lambda x, y: f'{x} control with {bare(y)}',
    lambda x, y: f'Using {y} to control {x}',
    lambda x, y: f'How to control a {x} with {y}?',
    lambda x, y: f'{bare(y)} controlled {x}',
    lambda x, y: f'{x} with {bare(y)}',
    lambda x, y: f'Turn on a {x} using {y}',
    lambda x, y: f'{bare(y)} and {x}',
    lambda x, y: f'{bare(y)} activated {x}',
    lambda x, y: f'{x} based on {bare(y)}',
]

# A deed, and the lines it has to have.
DEEDS = {
    'blink an LED': (r'toggle\(\)|led\.on|lamp', r'wait_ms|Every|milsec'),
    'fade an LED': (r'brightness\(|percent\(',),
    'turn an LED red': (r'color\(',),
    'sweep a servo': (r'Servo::new', r'for angle|angle \+='),
    # Open first, and wait behind it.
    'open a servo and close it after 3 seconds': (r'Servo::new', r'turn_to\(90, 500\);\s*wait_ms\(3_?000\)'),
    'reverse a DC motor': (r'Motor::new|motor',),
    'stop a DC motor': (r'motor',),
    'turn a stepper motor one revolution': (r'Stepper::new', r'turn\(360\)'),
    'beep a buzzer 3 times': (r'Buzzer::new', r'0\.\.3'),
    'toggle a relay': (r'relay', r'toggle|is_on'),
    'turn on a relay for 5 seconds': (r'relay', r'5000'),
    'turn on a fan and an LED': (r'fan', r'led|lamp'),
    'show a message on the LCD': (r'Lcd::new',),
    'count it on the OLED': (r'Oled::new', r'\+= 1'),
    'print a message to the serial monitor': (r'println!',),
}
CAUSES = {
    'a button is pressed': r'button|Button',
    'motion is detected': r'input\(',
    'the temperature is above 30 degrees': r'Dht|Ds18b20',
    'it gets dark': r'analog\(|input',
    'the distance is less than 10 cm': r'Ultrasonic::new',
    'a sound is detected': r'input|analog',
    'the soil is dry': r'analog\(',
    'a touch sensor is touched': r'input\(',
    'a button on the remote is pressed': r'IrRemote::new',
    'a key on the keypad is pressed': r'Keypad::new',
    'the water level is low': r'analog|input',
    'gas is detected': r'analog|input',
    'a flame is detected': r'analog|input',
    'rain is detected': r'analog|input',
    'vibration is detected': r'input',
    'the door opens': r'input',
    'the potentiometer is above half': r'analog\(',
    'the joystick is pushed up': r'analog\(',
    'the humidity is above 80 percent': r'Dht',
    'a magnet is near': r'input',
}
DONE = [
    lambda deed, cause: f'{capital(deed)} when {cause}',
    lambda deed, cause: f'When {cause}, {deed}',
    lambda deed, cause: f'How to {deed} if {cause}?',
]

# Two things for the same time: each goes on, and each goes off again.
SWITCHED = {
    'the LED': (r'board\.led\.on\(\)', r'board\.led\.off\(\)'),
    'the relay': (r'relay\.high\(\)', r'relay\.low\(\)'),
    'the pump': (r'pump\.high\(\)', r'pump\.low\(\)'),
    'the fan': (r'fan\.high\(\)', r'fan\.low\(\)'),
    'the buzzer': (r'buzzer\.(tone|beep)\(', r'buzzer\.(tone|beep)\('),
    'the motor': (r'motor\.(high|speed)\(', r'motor\.(low|stop)\('),
    'the valve': (r'valve\.high\(\)', r'valve\.low\(\)'),
    'the heater': (r'heater\.high\(\)', r'heater\.low\(\)'),
}
TOGETHER = [
    lambda one, other: f'turn on {one} and {other} for 5 seconds',
    lambda one, other: f'Turn {one} and {other} on for 5 seconds when the button is pressed',
    lambda one, other: f'When motion is detected, turn on {one} and {other} for 5 seconds',
    lambda one, other: f'turn on {one} and {other} when I press the button, then turn both off after 5 seconds',
]

# A cause that has to last before anything is done. What is over at once cannot last.
LASTING = {
    'turn on the LED': r'board\.led\.on\(\)',
    'sound the buzzer': r'buzzer\.(tone|beep)\(',
    'turn on the relay': r'relay\.high\(\)',
    'turn off the fan': r'fan\.low\(\)',
    'print a message': r'println!',
    'turn on the pump': r'pump\.high\(\)',
    'show a message on the LCD': r'Lcd::new',
    'open the servo': r'Servo::new',
}
AT_ONCE = ('a key on the keypad is pressed', 'a button on the remote is pressed', 'vibration is detected', 'a sound is detected',
           'the joystick is pushed up')
AS_LONG = [
    lambda deed, cause: f'{capital(deed)} if {cause} for more than 20 seconds',
    lambda deed, cause: f'When {cause} for 20 seconds, {deed}',
    lambda deed, cause: f'If {cause} for longer than 20 seconds then {deed}',
]

# A thing and a number: for how long, how often, how far, and where the number has to stand. "Print hello 5 times" had printed it once, and its
# title said five. {x} is a thing of SWITCHED with what switches it {on} and {off}, {a} an angle, {n} a count, {p} a share of the whole.
PLAIN = {
    'turn on {x} for 7 seconds': (r'{on}', r'{off}', r'7000'),
    'turn on {x} 4 times': (r'{on}', r'0\.\.4\b'),
    'turn {x} on and off 6 times': (r'{on}', r'0\.\.6\b'),
    'turn on {x} every 15 seconds for 3 seconds': (r'{on}', r'{off}', r'3000', r'12_000'),
    'turn on {x} after 8 seconds': (r'wait_ms\(8000\);\s*{on}',),
    'turn on {x} for 20 minutes every 4 hours': (r'{on}', r'{off}', r'20 \* 60_000', r'220 \* 60_000'),
    'turn the servo to {a} degrees': (r'turn_to\({a}, 500\)',),
    'turn the servo to {a} degrees 3 times': (r'turn_to\({a}, 500\)', r'0\.\.3\b'),
    'turn the servo to {a} degrees for 4 seconds': (r'turn_to\({a}, 500\);\s*wait_ms\(4000\)',),
    'turn the servo to {a} degrees after 6 seconds': (r'wait_ms\(6000\);\s*servo\.turn_to\({a}, 500\)',),
    'turn the servo to {a} degrees then wait 4 seconds and go back to 10 degrees': (r'turn_to\({a}, 500\);\s*wait_ms\(4000\);\s*servo\.turn_to\(10, 500\)',),
    'move the servo between 10 and {a} degrees 5 times': (r'10\.\.={a}\b', r'0\.\.5\b'),
    'move the servo between 10 and {a} degrees every 3 seconds': (r'turn_to\(10, 500\);\s*wait_ms\(3000\);\s*servo\.turn_to\({a}, 500\);\s*wait_ms\(3000\)',),
    'turn the stepper {a} degrees': (r'stepper\.turn\({a}\)',),
    'turn the stepper {a} degrees 5 times': (r'stepper\.turn\({a}\)', r'0\.\.5\b'),
    'turn the stepper {a} degrees every 12 seconds': (r'stepper\.turn\({a}\)', r'12_000'),
    'print hello {n} times': (r'0\.\.{n}\b', r'println!\("hello"\)'),
    'print hello every 4 seconds {n} times': (r'0\.\.{n}\b', r'println!\("hello"\);\s*wait_ms\(4000\)'),
    'print hello {n} times when the button is pressed': (r'was_pressed', r'0\.\.{n}\b', r'println!\("hello"\)'),
    'blink the led {n} times': (r'0\.\.{n}\b', r'led\.on|lamp\.on'),
    'blink the led {n} times when it gets dark': (r'0\.\.{n}\b', r'led\.on|lamp\.on', r'analog\('),
    'beep {n} times when motion is detected': (r'0\.\.{n}\b', r'buzzer\.beep', r'input\('),
    'play a tune {n} times': (r'0\.\.{n}\b', r'buzzer\.tone'),
    'turn the stepper one turn {n} times': (r'stepper\.turn\(360\)', r'0\.\.{n}\b'),
    'turn the stepper one turn {n} times when motion is detected': (r'stepper\.turn\(360\)', r'0\.\.{n}\b', r'input\('),
    'show hello on the lcd for {n} seconds': (r'Lcd::new', r'wait_ms\({n}_?000\)'),
    'toggle the relay every {n} minutes': (r'relay', r'{n} \* 60_000'),
    'when the button is pressed, wait {n} seconds and then toggle the relay': (r'wait_ms\({n}_?000\);\s*relay\.toggle',),
    'toggle the relay for {n} seconds when motion is detected': (r'relay\.high\(\);\s*wait_ms\({n}_?000\)',),
    'when the button is pressed, beep 3 times and wait {n} seconds': (r'0\.\.3\b', r'\}\s*wait_ms\({n}_?000\)'),
    'run the motor at {p} percent for 9 seconds': (r'speed\({p}\)', r'9000', r'stop\(\)'),
    'set the led brightness to {p}% for 9 seconds': (r'brightness\({p}\)', r'9000'),
    'turn on the relay when the humidity is above {p} percent': (r'Dht', r'> {p}\b', r'relay\.high'),
}
ANGLES, COUNTS, SHARES = (30, 45, 120, 180), (2, 5, 10), (25, 60, 75)


def plain_ones():
    """Every line of PLAIN with each thing, angle, count or share that fits into it."""
    def filled(text, given):
        for name, value in given.items():
            text = text.replace('{' + name + '}', str(value))
        return text
    things = [dict(x=x, on=on, off=off) for x, (on, off) in SWITCHED.items()]
    for request, lines in PLAIN.items():
        given = (things if '{x}' in request else [dict(a=a) for a in ANGLES] if '{a}' in request
                 else [dict(n=n) for n in COUNTS] if '{n}' in request else [dict(p=p) for p in SHARES])
        for one in given:
            yield 'plain', filled(request, one), tuple(filled(line, one) for line in lines)


# How many of each table had their program when the table was last read.
FLOORS = dict(controls=3648, deeds=852, together=224, lasting=360, plain=139)
TOTALS = dict(controls=3780, deeds=900, together=224, lasting=360, plain=139)
SHA = '86300cc03f7890ea0f3af01a8d7668abe9094e263ca15d83e887369c0f1d32ad'
# So many different programs the tables give at least.
DIFFERENT = 1000


def questions():
    """The table, the question, and the patterns that its program has to have, for all five."""
    rows = [('controls', say(x, y), (is_there, is_read))
            for x, is_there in THINGS.items() for y, is_read in INPUTS.items() for say in CONTROLS]
    rows += [('deeds', say(deed, cause), (*lines, is_read))
             for deed, lines in DEEDS.items() for cause, is_read in CAUSES.items() for say in DONE]
    rows += [('together', say(one, other), (*goes_on, *goes_off, r'5000'))
             for one, goes_on in SWITCHED.items() for other, goes_off in SWITCHED.items() if one != other for say in TOGETHER]
    rows += [('lasting', say(deed, cause), (line, is_read, r'since', r'20_000'))
             for deed, line in LASTING.items() for cause, is_read in CAUSES.items() if cause not in AT_ONCE for say in AS_LONG]
    return rows + list(plain_ones())


def fingerprint():
    return hashlib.sha256('\n'.join(question for _, question, _ in questions()).encode('utf-8')).hexdigest()


def fits(patterns, lines):
    return bool(lines) and all(re.search(pattern, lines) for pattern in patterns)


def evaluate(ask_each, folder):
    """`ask_each` runs the checker on a file of questions, and gives what it prints."""
    source = Path(folder) / 'tables.txt'
    source.write_text('\n'.join(question for _, question, _ in questions()) + '\n', encoding='utf-8', newline='\n')
    given = {}
    for line in ask_each(source).splitlines():
        if line.startswith('{'):
            reply = json.loads(line)
            given[reply['question']] = reply.get('code') or ''
    return given


def score(given):
    had = Counter(table for table, question, patterns in questions() if fits(patterns, given.get(question, '')))
    return {table: had[table] for table in TOTALS}


def programs(given):
    """The different programs among the replies, each with the first question that got it: what has to build for a board."""
    found = {}
    for question, lines in given.items():
        if lines:
            found.setdefault(lines, question)
    return found


def engineering(summary):
    if fingerprint() != SHA:
        return ['the questions of the tables changed']
    return [f'{table}: {summary.get(table)} of {TOTALS[table]} where {floor} had a program'
            for table, floor in FLOORS.items() if (summary.get(table) or 0) < floor]


def release_reasons(summary):
    return ['A request of a table is lost: ' + reason for reason in engineering(summary)]


def line(summary):
    if not summary:
        return ''
    return f"Tables of requests: {sum(summary.values()):,} of {sum(TOTALS.values()):,} have their program. "


def main():
    checker = Path(sys.argv[1]).resolve()
    with tempfile.TemporaryDirectory() as folder:
        def ask_each(source):
            done = subprocess.run([checker, 'ask-each', source, '--by-request'], capture_output=True, timeout=600)
            return done.stdout.decode('utf-8', 'replace')
        given = evaluate(ask_each, folder)
    for table, had in score(given).items():
        print(f'{table}: {had} of {TOTALS[table]}')
    for table, question, patterns in questions():
        if not fits(patterns, given.get(question, '')):
            print(f'  {table}: {question}')


if __name__ == '__main__':
    main()
