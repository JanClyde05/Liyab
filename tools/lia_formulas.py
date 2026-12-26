"""Her calculator against a model of its own (Round 22). Python 3.11+, standard library only.

Lia works out what stands on paper beside a breadboard: the resistor of an LED, a divider, how long a battery lasts, the
bands of a resistor. Her tests hold seventy questions somebody thought of. Here the questions are drawn: the values, the
units and the way they are said, and what comes out is worked out again here, from the formula and not from her code.

The contracts of Round 8 had found that a minus sign was dropped ("-371 uA" came to 371, and "-40 c in f" to 104). This
was written then, and its first run found no wrong number and two gaps: "220 and 4.7k" was not taken as ohms, and "1000
f64" was read as a thousand degrees Fahrenheit.

    python tools/lia_formulas.py --checker PATH [--each 50] [--seed 7]        asks, and prints what differs

Every question here has all its numbers. That a question without them is left alone is a test of her own (`formulas.rs`).
"""
from __future__ import annotations

import argparse
import json
import math
from pathlib import Path
import random
import re
import subprocess
import sys
import tempfile

import lia_study as study
from lia_study import require

C3 = study.C3
SEED = 2612
EACH = 10
VALUES = [1.0, 1.2, 1.5, 1.8, 2.2, 2.7, 3.3, 3.9, 4.7, 5.6, 6.8, 8.2]
COLORS = ['black', 'brown', 'red', 'orange', 'yellow', 'green', 'blue', 'violet', 'grey', 'white']
DROPS = {'red': 2.0, 'yellow': 2.1, 'green': 2.2, 'blue': 3.0, 'white': 3.0}
UNITS = {'v': 1.0, 'mv': 1e-3, 'a': 1.0, 'ma': 1e-3, 'ua': 1e-6, 'ohms': 1.0, 'ohm': 1.0, 'k': 1e3, 'm': 1.0, 'cm': 1e-2, 'mm': 1e-3,
         'w': 1.0, 'mw': 1e-3, 'uw': 1e-6, 'f': 1.0, 'uf': 1e-6, 'nf': 1e-9, 'pf': 1e-12, 's': 1.0, 'ms': 1e-3, 'us': 1e-6, 'ns': 1e-9,
         'hz': 1.0, 'khz': 1e3, 'mhz': 1e6, 'ghz': 1e9, 'minutes': 60.0, 'hours': 3600.0, 'days': 86400.0, 'months': 86400.0 * 30.4}


def ohms(value, draw=None):
    """A resistor as it is typed: 4.7k, 4k7, 330, 1M."""
    for size, letter in ((1e6, 'M'), (1e3, 'k')):
        if value >= size:
            typed = f'{value / size:g}'
            if letter == 'k' and '.' in typed and draw is not None and draw.random() < 0.3:
                return typed.replace('.', 'k')
            return typed + letter
    return f'{value:g}'


def e12(draw, low=1, high=5):
    return round(draw.choice(VALUES) * 10 ** draw.randint(low, high), 6)


def next_e12(value):
    made = sorted(round(v * 10 ** power, 9) for v in VALUES for power in range(0, 8))
    return next(v for v in made if v >= value * 0.999)


def cases(each=EACH, seed=SEED):
    """(kind, question, what it comes to in plain units). Nothing here is taken from the program."""
    draw = random.Random(seed)
    for _ in range(each):
        color = draw.choice(list(DROPS))
        volts, amps = draw.choice([3.3, 5, 9, 12, 24]), draw.choice([5, 8, 10, 15, 20])
        said = draw.choice(['what resistor for a {c} led at {v}v and {i}ma', 'led resistor {v}v {c} {i} ma', '{c} led on {v} volts with {i} milliamps what resistor'])
        if volts > DROPS[color]:
            yield 'led', said.format(c=color, v=f'{volts:g}', i=amps), next_e12((volts - DROPS[color]) / (amps / 1000))
    for _ in range(each):
        volts, resistor = draw.choice([1.5, 3.3, 5, 9, 12, 24]), e12(draw, 1, 4)
        said = draw.choice(['current through {r} ohm at {v}v', 'how many amps through a {r} ohm resistor at {v} volts', '{v}v {r} ohm current'])
        yield 'current', said.format(r=ohms(resistor, draw), v=f'{volts:g}'), volts / resistor
    for _ in range(each):
        volts, amps = draw.choice([3.3, 5, 9, 12, 24]), draw.choice([0.02, 0.1, 0.25, 0.5, 1, 2, 3])
        yield 'power', draw.choice(['how many watts is {v}v {a}a', 'power at {v} volts and {a} amps']).format(v=f'{volts:g}', a=f'{amps:g}'), volts * amps
    for _ in range(each):
        first, second, volts = e12(draw, 2, 4), e12(draw, 2, 4), draw.choice([3.3, 5, 9, 12])
        said = draw.choice(['output of a voltage divider with {a} and {b} at {v}v', 'voltage divider {a} {b} {v}v output'])
        yield 'divider', said.format(a=ohms(first, draw), b=ohms(second, draw), v=f'{volts:g}'), volts * second / (first + second)
    for _ in range(each):
        many = draw.choice([2, 2, 3])
        parts = [e12(draw, 1, 5) for _ in range(many)]
        if many == 3 and parts[0] <= 20:
            # "12, 10k and 22k" could be twelve of them: she does not say, and that is right.
            parts[0] *= 100
        together = draw.choice(['parallel', 'series'])
        total = sum(parts) if together == 'series' else 1 / sum(1 / part for part in parts)
        listed = ' and '.join(ohms(part, draw) for part in parts) if many == 2 else ', '.join(ohms(part, draw) for part in parts)
        yield 'joined', draw.choice(['{l} ohm resistors in {t}', 'resistors {l} in {t}']).format(l=listed, t=together), total
    for _ in range(each):
        holds, draws = draw.choice([500, 1000, 1200, 2000, 2500, 3000, 10000]), draw.choice([5, 20, 45, 80, 120, 250, 500])
        said = draw.choice(['how long does a {h}mah battery last at {d}ma', 'battery life {h} mah {d} ma', '{h} mah battery {d} ma how many hours'])
        yield 'battery', said.format(h=holds, d=draws), holds / draws * 0.8 * 3600
    for _ in range(each):
        resistor, farads = e12(draw, 2, 4), draw.choice([1e-9, 10e-9, 47e-9, 100e-9, 1e-6, 10e-6, 100e-6])
        name = f'{farads * 1e6:g}uf' if farads >= 1e-6 else f'{farads * 1e9:g}nf'
        if draw.random() < 0.5:
            yield 'time constant', f'rc time constant {ohms(resistor, draw)} {name}', resistor * farads
        else:
            yield 'cutoff', f'cutoff frequency of {ohms(resistor, draw)} and {name}', 1 / (2 * math.pi * resistor * farads)
    for _ in range(each):
        baud, many = draw.choice([9600, 19200, 38400, 57600, 115200]), draw.choice([1, 20, 100, 256, 1000])
        yield 'serial', f'how long to send {many} bytes at {baud} baud', many * 10 / baud
    for _ in range(each):
        percent, bits = draw.choice([5, 10, 25, 33, 50, 60, 75, 90]), draw.choice([8, 10, 12, 14, 16])
        yield 'duty', f'{percent} percent duty at {bits} bit', math.floor((2 ** bits - 1) * percent / 100 + 0.5)
    for _ in range(each):
        degrees = draw.randrange(0, 181, 5)
        yield 'servo', f'servo pulse for {degrees} degrees', 500 + 1900 * degrees / 180
    for _ in range(each):
        if draw.random() < 0.5:
            hertz = draw.choice([1, 2, 38, 50, 60, 440, 1000, 20000, 1000000])
            yield 'period', f'period of {hertz} hz', 1 / hertz
        else:
            millis = draw.choice([1, 2, 4, 10, 20, 40, 100, 250])
            yield 'frequency', f'frequency of a {millis} ms period', 1000 / millis
    for _ in range(each):
        warm = draw.randint(-40, 120)
        if draw.random() < 0.5:
            yield 'to fahrenheit', draw.choice(['{t} c in f', 'convert {t} celsius to fahrenheit', '{t} degrees celsius in fahrenheit']).format(t=warm), warm * 9 / 5 + 32
        else:
            yield 'to celsius', draw.choice(['{t} f in c', 'convert {t} fahrenheit to celsius']).format(t=warm), (warm - 32) * 5 / 9
    for _ in range(each):
        us = draw.choice([100, 290, 580, 1160, 2900, 5800, 11600])
        yield 'echo', f'echo of {us} us how far', us * 0.0343 / 2 / 100
    for _ in range(each):
        many, (kind, size) = draw.choice([10, 64, 100, 256, 1000, 4096]), draw.choice([('u8', 1), ('i16', 2), ('u16', 2), ('f32', 4), ('u32', 4), ('f64', 8)])
        yield 'memory', f'how much memory does an array of {many} {kind} take', many * size
    for _ in range(each):
        mega = draw.choice([315, 433, 868, 915, 2400])
        yield 'antenna', f'antenna length for {mega} mhz', 299.792458 / mega / 4
    for _ in range(each):
        value = e12(draw, 1, 5)
        power = math.floor(math.log10(value)) - 1
        figures = round(value / 10 ** power)
        bands = [COLORS[figures // 10], COLORS[figures % 10], COLORS[power], 'gold']
        yield 'bands', ' '.join(bands) + ' resistor', value
    for _ in range(each):
        number = draw.choice([5, 13, 42, 100, 170, 255, 1000, 4095])
        base, name = draw.choice([(2, 'binary'), (16, 'hex')])
        yield 'base', f'{number} in {name}', (base, number)
    for _ in range(each):
        count, volts = draw.choice([0, 100, 512, 1000, 2048, 3000, 4095]), draw.choice([3.3, 5, 2.5])
        yield 'converter', f'what voltage is adc value {count} at {volts:g}v 12 bit', count / 4095 * volts


def number_of(shown, kind):
    """What a row says, in plain units: "3 V / 220 ohms = 13.6 mA" is 0.0136."""
    shown = shown.split(' = ')[-1].replace(',', ' ').strip()
    if kind == 'base':
        return None
    found = re.match(r'(-?[0-9.]+)\s*([A-Za-z%]*)', shown)
    if not found:
        return None
    value, unit = float(found.group(1)), found.group(2)
    if unit == 'M':
        return value * 1e6
    if kind in ('to fahrenheit', 'to celsius', 'duty', 'servo', 'memory'):
        return value
    return value * UNITS.get(unit.lower(), 1.0)


def right(kind, wanted, reply):
    """Whether the first row, or the title where there is none, says what was worked out here."""
    rows = reply['rows']
    first = rows[0][1] if rows else reply['title']
    if kind == 'base':
        base, number = wanted
        shown = {2: bin(number), 16: '0x' + format(number, 'X')}[base]
        return any(shown.lower() in value.lower() for _, value in rows) or shown.lower() in reply['title'].lower()
    if kind == 'converter' and not rows:
        first = reply['text']
    got = number_of(first, kind)
    if got is None:
        return False
    if wanted == 0:
        return abs(got) < 1e-9
    # Three figures are shown. A battery is said in whole hours, and a temperature to a tenth.
    near = {'battery': 0.06, 'echo': 0.02}.get(kind, 0.006)
    return abs(got - wanted) <= max(abs(wanted) * near, 0.051 if kind in ('to fahrenheit', 'to celsius') else 0.51 if kind in ('duty', 'servo') else 0.0)


def evaluate(ask):
    return [dict(question=question, answer=ask(C3, [question])) for _, question, _ in cases()]


def score(records, asked=None):
    asked = list(cases()) if asked is None else asked
    require([record['question'] for record in records] == [question for _, question, _ in asked], 'the drawn sums changed')
    kinds, wrong, left = {}, [], []
    for (kind, question, wanted), record in zip(asked, records):
        answer = record['answer']
        whole = kinds.setdefault(kind, [0, 0])
        whole[0] += 1
        if right(kind, wanted, answer):
            whole[1] += 1
        elif answer['voice'] in ('ask/a-formula', 'ask/a-sum') or answer['voice'] is None:
            first = answer['rows'][0][1] if answer['rows'] else answer['title']
            wrong.append(f'{question}: {first}, and it is {wanted}')
        else:
            left.append(question)
    return dict(total=len(asked), right=sum(done for _, done in kinds.values()), kinds=kinds, wrong=wrong, left=left)


def engineering(summary):
    failed = []
    if summary.get('total') != len(list(cases())):
        failed.append('drawn sums missing')
    if summary.get('wrong') != []:
        failed.append('wrong: ' + ', '.join(summary.get('wrong', ['?'])[:5]))
    if summary.get('left') != []:
        failed.append('not worked out: ' + ', '.join(summary.get('left', ['?'])[:5]))
    return failed


def release_reasons(summary):
    return ['A drawn sum is not right: ' + reason for reason in engineering(summary)]


def line(summary):
    return f"Drawn sums: {summary['right']} of {summary['total']} right. " if summary else ''


def ask_all(checker, questions):
    with tempfile.TemporaryDirectory() as folder:
        path = Path(folder) / 'questions.txt'
        path.write_text('\n'.join(questions) + '\n', encoding='utf-8')
        run = subprocess.run([str(checker), 'ask-each', str(path)], capture_output=True, text=True, encoding='utf-8', timeout=3600)
    if run.returncode:
        sys.exit(run.stderr)
    return [json.loads(row) for row in run.stdout.splitlines() if row.startswith('{')]


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument('--checker', required=True)
    parser.add_argument('--each', type=int, default=EACH)
    parser.add_argument('--seed', type=int, default=SEED)
    given = parser.parse_args()
    drawn = list(cases(given.each, given.seed))
    replies = ask_all(given.checker, [question for _, question, _ in drawn])
    result = score([dict(question=question, answer=reply) for (_, question, _), reply in zip(drawn, replies)], drawn)
    for row in result['wrong']:
        print('WRONG', row)
    for row in result['left']:
        print('NOT WORKED OUT', row)
    print(json.dumps({key: result[key] for key in ('total', 'right', 'kinds')}))
    sys.exit(bool(result['wrong'] or result['left']))
