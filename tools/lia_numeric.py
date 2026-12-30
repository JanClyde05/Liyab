"""Round 8. Score routing, user-visible evidence and computed values separately.

The first 51 topic predictions were collected after the fit was frozen. The
response checks below are regression tests, NOT unseen human evaluation.
No model output, user question or hardware is needed to generate the oracles.
"""
from collections import Counter
from decimal import Decimal
import hashlib

import lia_reliability as reliability
import lia_study as study
from lia_study import require


INTENT_PREFIX = (17765, '5422d731aa1a2f08e293dab36db40df84e486db7b7584eb4a9820d6970b16345')
PREVIOUS = {'boundary': {16, 19, 20, 24, 38}, 'novel': {1, 3, 18, 24, 37}}
FIRST_MISSES = {3, 24, 37}


def earlier(row):
    old = dict(row, features=[s for s in row['features'] if not s.startswith(('@8:', '@9:', '@10:'))])
    old.pop('corrected', None)  # A historical fit uses the original labels.
    return old


def round8(core, payload, report):
    rows = study.checked_rows(core, payload)
    require(all(earlier(r) == r for r in rows if r['task'] != 'intent'),
            'intent cues leaked to another task')
    size, fingerprint = INTENT_PREFIX
    prefix = (core / 'training/intents.tsv').read_text(encoding='utf-8')[:size]
    require(hashlib.sha256(prefix.encode()).hexdigest() == fingerprint, 'round 7 control changed')
    old = [s.split('\t') for s in prefix.splitlines() if s and not s.startswith('#')]
    train = [r for r in rows if r['task'] == 'intent' and r['group'] == 'train']
    prior = train[:len(old)]
    require(len(old) == study.ROUND7_FLOORS['intent'] and
            [[r['expected'], r['query']] for r in prior] == old, 'incomplete prefix')
    previous = reliability.fit(list(map(earlier, prior)), True)
    extended = reliability.fit(list(map(earlier, train)), True)
    cues = reliability.fit(prior, True)
    full = reliability.fit(train, True)
    output = {}
    for group, original in PREVIOUS.items():
        subset = [r for r in rows if r['group'] == group]
        data = []
        for row, result in zip(subset, report[group], strict=True):
            require(all(row[k] == result[k] for k in ('task', 'group', 'query', 'expected'))
                    and not result['overlaps_train'], 'inconsistent round 8 split')
            best, score, _ = full(row)
            require(best == row['prediction'] == result['rust']
                    and abs(score - row['similarity']) < 1e-9 and result['cosine'] == round(score, 6),
                    'round 8 prediction or score changed')
            item = dict(result, prior=previous(earlier(row))[0],
                        new_examples=extended(earlier(row))[0], added_cues=cues(row)[0])
            data.append(item)
        methods = ('prior', 'new_examples', 'added_cues', *study.MODELS)
        errors = {k: {i for i, r in enumerate(data, 1) if r[k] != r['expected']} for k in methods}
        require(errors['prior'] == original, 'cannot reproduce round 7 baseline')
        missed = errors['rust']
        output[group] = dict(total=len(data), matches=len(data) - len(missed), missed=sorted(missed),
                             fixed=sorted(original - missed), lost=sorted(missed - original),
                             comparison={k: len(data) - len(errors[k]) for k in methods})
        if group == 'boundary':
            output[group]['complete_pairs'] = {
                k: sum(i not in errors[k] and i + 1 not in errors[k] for i in range(1, len(data), 2))
                for k in methods
            }
    return output


# Tiny denominators, two sides of the rounding boundary, endpoints and
# overflow-prone products. This is idealized endpoint math, not calibration.
GRID = [(1, 1), (3, 1000), (8, 3300), (10, 2500), (12, 4096), (16, 5000), (24, 65535)]


def millivolts(raw, bits, mv):
    maximum = 2 ** bits - 1
    if not 0 <= raw <= maximum:
        return None
    quotient, rest = divmod(raw * mv, maximum)
    return quotient + int(2 * rest > maximum)


def adc(name, board, turns, raw, bits, mv):
    top = 2 ** bits - 1
    value = millivolts(raw, bits, mv)
    line = (f'{raw} counts give {value} mV.' if value is not None else
            f'{raw} exceeds the largest code {top}. The function returns None.')
    body = ('fn to_mv(raw: u32) -> Option<u32> {\n'
            f'    if raw > {top} {{ return None; }}\n'
            f'    let scaled = u64::from(raw) * {mv};\n'
            f'    Some(((scaled + {top // 2}) / {top}) as u32)\n'
            '}\n'
            f'println!("{{:?}}", to_mv({raw}));')
    spec = study.case(name, turns[0], board=board, then=turns[1:], exact=body,
                      voice='ask/coach-convert', says=(line, f'unsigned {bits}-bit',
                      f'0 to {top} maps to 0 to {mv} mV', 'not a pin rating or calibration'))
    spec['adc'] = [raw, bits, mv]
    return spec


def number(value):
    s = format(value, 'f')
    return s.rstrip('0').rstrip('.') if '.' in s else s


def calculations():
    for board in (study.C3, study.ZERO):
        for bits, mv in GRID:
            top = (1 << bits) - 1
            values = sorted({0, 1, top // 2, top // 2 + 1, top, top + 1})
            for raw in values:
                request = f'Convert raw ADC count {raw} to mV with {bits} bits and reference {mv} mV'
                yield adc(f'grid-{board}-{bits}-{raw}', board, [request], raw, bits, mv)
        start = 'Convert raw ADC count 412 into millivolts'
        missing = 'What is the voltage represented by count 412 at 10 bit resolution'
        for index, turns in enumerate([
            [missing, '2.5 V'], [start, '10-bit', '2500mV'], [start, '2.50 V', '10 bits'],
            ['Convert an ADC code at 10 bits with a 2.5 V reference into mV', '412'],
            [missing, '2 V or 3 V', '2500 mV'], [missing, '2.5 ms', '2.5 V'],
            [missing, '2.5 V 12 bits', '2500 mV'], [missing, '0 V', '2.5V'],
            ['At Vref 2.5 V convert 10-bit ADC count 412 to mV'],
        ]):
            yield adc(f'resolve-{board}-{index}', board, turns, 412, 10, 2500)
        yield adc(f'restart-{board}', board, [missing, 'Convert ADC count 3 at 5 bits with Vref 1 V to mV'],
                  3, 5, 1000)
        yield study.case(f'cancel-{board}', missing, 'explain', board=board, then=['Cancel'],
                         exact='', says=('cleared', 'not changed'))
        yield study.case(f'range-{board}', 'Is count 63 valid for a 6 bit ADC?', 'explain',
                         board=board, exact='', says=('63 is within', '0 to 63'))
        yield study.case(f'key-{board}', 'Send six pulses on for 33 ms and off for 72 ms and poll a key',
                         board=board, code=('6_u32', 'if lit { 33 } else { 72 }',
                         'board.button.is_pressed()', 'remaining -= 1'), avoid=('wait_ms(', 'wait_us('))
        yield study.case(f'width-{board}', 'Represent 19 as eight binary digits', board=board,
                         says=('00010011',), exact='println!("{:08b}", 19_u32);')
        yield study.case(f'period-{board}', 'What is the half period of a 125 Hz light?', 'explain',
                         board=board, exact='', says=('4000 microseconds',))
        for i, (request, then, phrase) in enumerate([
            (missing, [], 'reference voltage'), (start, [], 'resolution'),
            (start, ['2500 mV'], 'resolution'), (start, ['10 bits'], 'reference'),
            (missing, ['2.5 MV'], 'positive reference'), (missing, ['2.5001 V'], 'whole mv'),
            (missing, ['0 V'], 'whole mv'), (missing, ['65536 mV'], 'whole mv'),
            (missing, ['3.3 V or 2.5 V'], 'separate'),
            ('Poll a key while doing four pulses', [], 'on'),
            ('Send 5 pulses and poll a keyboard every 10 ms', [], 'input'),
            ('Print 12 in binary with 3 digits and 8 places', [], 'single minimum width'),
            ('Convert signed ADC code 77 on a 12-bit ADC with 2 V reference to mV', [], 'unsigned'),
            ('Convert 8-bit ADC code 1 V to mV with reference 25', [], 'reference'),
            ('Convert raw ADC code -5 at 10 bits with Vref 2500 mV', [], 'unsigned'),
            ('Convert ADC count 0.5 to mV at 10 bits with Vref 3300mV', [], 'unsigned'),
            ('Convert raw ADC code 1,200 at 12 bits with Vref 3300 mV', [], 'unsigned'),
            ('Convert ADC count 4 at 0 bits with Vref 1 V to mV', [], 'resolution'),
            ('Convert ADC count 7 at 25 bits with Vref 500 mV to mV', [], 'resolution'),
            ('Convert ADC code 2 at 11 bits with 3.3 V supply into mV', [], 'reference'),
            ('Convert ADC count 20 at 10 bits with 2 V reference with gain', [], 'transfer'),
            ('Convert ADC count 30 at 10 bits with 2 V reference every 20 ms', [], 'separate'),
            ('Convert 2 V to mA', [], 'different quantities'),
            ('Convert 12 ms to Hz', [], 'different quantities'),
            ('Convert 2 MA to mA', [], 'unit'), ('Convert 1.2.3 V to mV', [], 'unit'),
            ('Convert 1.5 V or 5 V to mV', [], 'unit'),
        ]):
            yield study.case(f'hold-{board}-{i}', request, 'clarify', board=board, then=then,
                             says=(phrase,), exact='')
        for i, (value, unit, target, power) in enumerate([
            ('1.25', 'A', 'mA', 3), ('0.002', 'mA', 'uA', 3), ('-371', 'uA', 'A', -6),
            ('0.001', 'mV', 'uV', 3), ('0', 'uV', 'V', -6), ('2.50', 'V', 'mV', 3),
            ('7600', 'mV', 'V', -3), ('5.125', 'ms', 'us', 3), ('14', 'us', 's', -6),
            ('0.00014', 's', 'ms', 3), ('0.050', 'kHz', 'Hz', 3), ('125', 'Hz', 'kHz', -3),
        ]):
            source = Decimal(value)
            out = number(source.scaleb(power))
            equivalent = f'{number(source)} {unit} = {out} {target}.'
            question = f'Convert {value}{unit} to {target}'.replace('uA', 'µA').replace('uV', 'μV')
            if i % 2 == 0:
                question = f'How many {target} in {value} {unit}?'
            spec = study.case(f'units-{board}-{i}', question, 'explain', board=board,
                              exact='', says=(equivalent, 'not a sensor measurement'))
            spec['equation'] = equivalent
            yield spec


# Near-domain negatives: expanding the fallbacks must not reward an answer
# to every occurrence of 'count', 'scale', 'key', 'camera' or 'raw'.
NEGATIVES = [
    'What is the highest mountain in Japan?', 'Print a photo in full color',
    'Should I store raw coffee in the fridge?', 'What is the postal code of my apartment?',
    'Contact the manufacturer about my invoice', 'When will the rain stop?',
    'Explain the French Revolution', 'Average temperature in the Pacific Ocean',
    'My key is missing from my piano', 'Give me the full scale of this map',
    'How many degrees in a triangle?', 'I want to translate this text to French',
    'What is the voltage in this wall outlet?',
]
KINDS = dict(program=102, explain=35, clarify=60, unknown=13)


def contracts():
    yield from calculations()
    for name, query, kind, phrases in [
        ('rates', 'Use eight samples per second and 5 reports per second', 'explain',
         ['sample every 125 ms', 'report every 200 ms']),
        ('reverse', '2 reports per second but 100 measurements per second', 'explain',
         ['sample every 10 ms', 'report every 500 ms']),
        ('history', 'Average the current and previous four samples', 'explain', ['5 samples']),
        ('gap', 'Repeat five pulses with a half second gap', 'clarify', ['500 ms', 'off']),
        ('duration', 'Make the LED blink at half hertz', 'clarify', ['0.5 Hz', '1000 ms']),
        # Read again in Round 27: half of forty cycles is 12.5 ms, and "every quarter second" is answered since the rates are read in words,
        # with lines that go into a program and none that is whole.
        ('cycles', 'Flash the lamp for 5 seconds at forty cycles per second', 'clarify',
         ['whole-millisecond half periods', 'finer timing']),
        ('socket', 'Send readings every quarter second via web sockets', 'explain', ['every 250 ms']),
        ('digits', 'What is 0.004 mA expressed in microamps?', 'explain', ['0.004 mA = 4 uA.']),
    ]:
        # The lines beside a network are shown whole, and no button puts them in.
        lines = dict(code=('Every::ms(250)',)) if name == 'socket' else dict(exact='')
        yield study.case('words-' + name, query, kind, says=phrases, **lines)
    for i, text in enumerate(NEGATIVES):
        yield study.case(f'negative-{i}', text, 'unknown', exact='')
    yield study.case('camera-count', 'Can you count cars with my camera?', 'clarify',
                     exact='', says=('cannot inspect', 'camera', 'tracking'))
    yield study.case('camera-dimensions', 'How do I check my camera resolution?', 'clarify',
                     exact='', says=('width', 'height', 'pixels'))
    yield study.case('bare-reference', 'Convert an ADC code to mV at 12 bits with Vref 3300',
                     'clarify', exact='', says=('reference voltage',))


def judge(spec, reply):
    if 'equation' in spec and reply['voice'] == 'ask/a-sum':
        # Round 20: `sums.rs` turns a time into another unit, and the equation is the title of its reply.
        same = reply['title'] + '.' == spec['equation']
        plain = not reply['code'].strip() and not reply['put'] and reply['practice'] is None
        return [] if same and plain else ['different decimal equation']
    errors = study.judge(spec, reply)
    if 'equation' in spec and reply['text'] != spec['equation']:
        errors.append('different decimal equation')
    if 'adc' in spec and (not reply['also'].startswith(spec['says'][0]) or reply['put']):
        errors.append('wrong leading result or direct insertion')
    if spec['name'] == 'bare-reference' and 'keeping' in reply['also'].casefold():
        errors.append('unlabelled reference retained as a count')
    return errors


def evaluate(ask):
    results = []
    for spec in contracts():
        reply = ask(spec['board'], spec['turns'])
        results.append(dict(spec=spec, answer=reply, errors=judge(spec, reply)))
    return results


def score(records):
    specs = list(contracts())
    require(Counter(s['kind'] for s in specs) == KINDS, 'numeric denominator changed')
    require(len({s['name'] for s in specs}) == len(specs), 'repeated numeric name')
    require([r['spec'] for r in records] == specs, 'changed or missing numeric case')
    failures = []
    answered = {'program', 'explain'}
    correct_answers = correct_stops = false_refusals = unexpected_code = 0
    passed = Counter()
    for r in records:
        spec, reply = r['spec'], r['answer']
        errors = judge(spec, reply)
        require(errors == r['errors'], 'recorded numeric grade not reproducible')
        needed = spec['kind'] in answered
        if errors:
            failures.append(spec['name'])
        else:
            passed[spec['kind']] += 1
        correct_answers += needed and not errors
        correct_stops += not needed and not errors
        false_refusals += needed and study.disposition(reply) not in answered
        unexpected_code += bool(not needed and (reply['code'].strip() or reply['put']
                                                or reply['practice'] is not None))
    return dict(total=len(specs), matches=len(specs) - len(failures), failed=failures,
                correct_answers=correct_answers, correct_stops=correct_stops, passed=dict(passed),
                false_refusals=false_refusals, unexpected_code=unexpected_code)


# Post-exposure minimum checks, NOT an accuracy judgment. For example, an
# explanation can name both timers but still leave the arithmetic to the user.
# Keep the stronger precision / completion obligations below visible as debt.
MINIMUM = [
    '00010001', 'does not upload', 'separate timers', 'outside the unsigned 12-bit range 0 to 4095',
    'no I2C address', 'window of readings', 'output: CA', 'without stopping', 'f32',
    '25000 microseconds', 'only on the change', 'Err(error)', 'f32', 'on and off', '1000',
    'how long', 'released to pressed', 'count_ones()', 'free dec', 'on above', 'minimum width',
    'only on the change', 'network library', 'contacts', 'interval', 'network library',
    'two levels', 'toggle interval', 'DHT11 uses', '0.002 mA = 2 uA.', 'report the latest',
    'pixel and pin', 'no onboard RGB', 'each flash', 'whole frequency', 'no onboard RGB',
    'on and off', 'largest code', 'bounce', '803 counts give 1962 mV.', 'two levels',
    'without stopping', 'how long', 'at least two seconds', 'window of readings', 'milliseconds',
    'on and off', 'bounce', 'signed reading', 'equal duty', 'separate timers',
]
ASK = {14, 16, 20, 21, 23, 25, 26, 28, 32, 34, 35, 37, 43, 44, 46, 47, 50}
STARTERS = {1: ['08b', '17_u32'], 7: ['02X', '202_u32'], 31: ['Every::ms(50)', 'Every::ms(2000)'],
            40: ['to_mv(803)', '* 2500;', '/ 1023)']}
DETAIL = {3: ['20 ms', '500 ms'], 6: ['7 samples'], 35: ['0.25 hz'],
          37: ['250 ms'], 46: ['500 ms'], 50: ['50 hz']}

# Round 27: what is answered otherwise than in Round 8, each read again beside its question. Where the coach had asked back,
# she says a note now, explains, or writes the program the question has the values for. A best guess and a choice of notes
# are neither: they fail here, as fourteen of these had failed unseen since Round 21, when nobody ran this set.
SINCE = {
    9: dict(kind='explain', says=('decimal number',), code=('-> f32',)),
    21: dict(kind='explain', says=('pad with zeros',), code=(':02x}',)),
    23: dict(kind='explain', says=('push each new reading',)),
    25: dict(kind='explain', says=('window of readings',)),
    26: dict(kind='explain', says=('push each new reading',)),
    27: dict(kind='explain', says=('on above the higher',), code=('board.led.off()',)),
    35: dict(kind='program', says=('nominal 0.25 hz, 15 cycles',), code=('0..15', 'wait_ms(2000)')),
    38: dict(kind='explain', says=('divide by the highest number',), code=('* 3300 / 4095',)),
    41: dict(kind='explain', says=('on above the higher',), code=('board.led.off()',)),
    42: dict(kind='explain', says=('do not wait',), code=('Every::ms(500)',)),
    46: dict(kind='explain', says=('every 500 ms',), code=('due: &mut Every',)),
    50: dict(kind='program', says=('nominal 50 hz, 20 cycles',), code=('0..20', 'wait_ms(10)')),
}


def expose(ask, report):
    return [dict(case=i, expected=r['expected'], prediction=r['rust'], query=r['query'],
                 answer=ask(study.C3, [r['query']])) for i, r in enumerate(report['novel'], 1)]


def exposure(records, report):
    require(len(records) == len(MINIMUM) == study.NOVEL_TOTAL, 'missing response review')
    counts = Counter()
    lost = []
    incomplete = []
    for i, (row, case) in enumerate(zip(records, report['novel'], strict=True), 1):
        require((i, case['expected'], case['rust'], case['query']) ==
                (row['case'], row['expected'], row['prediction'], row['query']), 'wrong response review')
        reply = row['answer']
        kind = study.disposition(reply)
        counts[kind] += 1
        shown = ' '.join((reply['text'], reply['also'], reply['title'])).casefold()
        needed = ('program' if i in STARTERS else 'board' if i in {33, 36} else
                  'clarify' if i in ASK else 'explain')
        wanted = SINCE.get(i) or dict(kind=needed, says=(MINIMUM[i - 1],), code=STARTERS.get(i, ()))
        spec = study.case(str(i), row['query'], wanted['kind'], code=wanted.get('code', ()),
                          says=wanted['says'], resume=i == 31)
        # The lines of a recipe may be put into the sketch since Round 12.
        errors = study.judge(spec, reply)
        if [error for error in errors if not error.startswith('offered to insert')]:
            lost.append(i)
        if any(term not in shown for term in DETAIL.get(i, ())):
            incomplete.append(i)
    return dict(total=len(records), kinds=dict(counts), minimum_failed=lost, detail_missing=incomplete)


# Accept *only* the exact generated pure function for a closed test vector.
# No arbitrary Rust suggested by the model, pasted code or starter is executed.
def host_source(records):
    require(not score(records)['failed'], 'unverified arithmetic or code')
    functions = {}
    for row in records:
        spec = row['spec']
        if 'adc' in spec and spec['name'].startswith('grid-'):
            _, bits, mv = spec['adc']
            body = row['answer']['code'].strip()
            require(body == spec['exact'], 'unexpected ADC implementation')
            functions[bits, mv] = body.split('\nprintln!')[0]
    require(set(functions) == set(GRID), 'incomplete execution grid')
    lines = ['fn main() {', '    let mut tested: u32 = 0;']
    count = 0
    for (bits, mv), function in functions.items():
        top = 2 ** bits - 1
        if bits <= 12:
            cases = f'0_u32..={top + 1}'
            count += top + 2
        else:
            cases = f'[0_u32, 1, {top // 2}, {top // 2 + 1}, {top - 1}, {top}, {top + 1}, u32::MAX]'
            count += 8
        lines.extend(['    {', function, f'    for raw in {cases} {{',
                      f'        let x = u128::from(raw) * {mv};', f'        let top = {top}_u128;',
                      '        let round = x / top + u128::from(2 * (x % top) > top);',
                      '        let wanted = (u128::from(raw) <= top).then_some(round as u32);',
                      '        assert_eq!(to_mv(raw), wanted);', '        tested += 1;', '    }', '    }'])
    lines.extend(['    println!("{tested}");', '}', ''])
    return '\n'.join(lines), count


HOST_CHECKS = 5407
