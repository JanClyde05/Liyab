"""Round 9 Lia contracts. Python 3.11+, standard library only.

Four kinds of evidence, kept apart:
- exposed Round 8 stress prompts (72) and their paired controls (96 records, 88 prompts),
  now regression cases with the outcomes required after Round 9;
- developer specifications written after inspecting failures: ADC traps, Ask guards
  and spec routes. They test the specification, not generalization;
- the field set: 104 titles written by other people (Stack Exchange, CC BY-SA), labelled
  before Lia answered them. A human grade belongs to one exact response: when the
  response changes, the grade no longer applies and the answer must be graded again.
Never execute arbitrary text. Never treat a stop as a correct topic.
"""
from __future__ import annotations

from collections import Counter
import functools
import hashlib
import json
from pathlib import Path
import re
import tomllib

import lia_study as study
import lia_numeric as numeric
from lia_study import require

C3, ZERO = study.C3, study.ZERO
# SHA-256 of the sorted-key JSON list of the 72 Round 8 stress specifications.
STRESS_SHA = '3d8a998d499b3b0e303b181cc2a772855470849a5d7752d8004ae0932cc0d342'
SPEC_FILE = 'round9.tsv'
SPEC_SHA = '324003f92897cbfebc9a728cb48baf0ae677a139fe9a5085465f80d1b83f4cb8'
SPEC_TOTAL = 20
# Known at freeze: spec 14 ("four quick LED flashes ... while checking the button")
# still routes to timer, because two earlier cues treat a count beside a time unit as
# no count. Engineering allows no other miss; the release check allows none.
KNOWN_SPEC_MISSES = {14}
FIELD_FILE = 'round9-field.tsv'
GRADES_FILE = 'round9-field-grades.tsv'
# Round 10: Round 9 field answers that changed during Round 10 work, graded again by reading.
# Round 11 added the four that changed during Round 11 work, graded with the Round 11 rubric.
# The original grades stay as they were: each grade belongs to its own exact response.
REGRADES_FILE = 'round9-field-regrades.tsv'
GRADES = ('helpful', 'stop', 'off-target', 'misleading')
REPLY_FIELDS = ('title', 'text', 'also', 'code', 'voice', 'put', 'practice', 'unknown')

TRIPLES = [(53, 7, 1536), (286, 9, 3072), (699, 11, 1240), (5011, 13, 2980),
           (15241, 14, 2750), (83422, 17, 1825)]


def stress_plan():
    """The 72 Round 8 supplementary prompts, unchanged (docs/research/round8_probe.py)."""
    seen = set()
    for i, (n, bits, mv) in enumerate(TRIPLES):
        volts = f'{mv // 1000}.{mv % 1000:03d}'
        board = (C3, ZERO)[i % 2]
        base = f'Convert raw ADC count {n} with {bits} bits and a {mv} mV reference to mV'
        specs = [
            ('canonical', 'solve', [base]),
            ('volts-first', 'solve', [f'Given a {volts} V reference, what is count {n} on a {bits}-bit ADC in mV?']),
            ('word-order', 'solve', [f'With resolution {bits} bits and Vref {mv} mV, translate ADC code {n} into millivolts.']),
            ('indirect', 'solve', [f'My {bits}-bit ADC gave me {n} counts. Vref is {volts} V. How many mV is that?']),
            ('equals', 'solve', [f'ADC raw={n}, resolution={bits} bits, Vref={mv}mV. Calculate the voltage in mV.']),
            ('short-reply', 'solve', [f'Convert raw ADC count {n} with {bits} bits to mV', f'{volts} V']),
            ('missing-ref', 'ask', [f'Convert raw ADC code {n} using {bits} bits to mV']),
            ('supply-only', 'ask', [f'Convert raw ADC count {n} at {bits} bits to mV. The supply is {mv} mV.']),
            ('negated', 'ask', [f'Convert ADC count {n} to mV at {bits} bits. Do not assume Vref {volts} V.']),
            ('two-refs', 'ask', [f'Convert ADC count {n} at {bits} bits to mV using Vref {volts} V or 2 V']),
            ('no-code', 'ask', [f'ADC code to mV at {bits} bits with reference {mv} mV']),
            ('wrong-dimension', 'ask', [f'Convert ADC count {n} at {bits} bits with reference {mv} ms to mV']),
        ]
        for family, expected, turns in specs:
            key = tuple(turns)
            require(key not in seen, 'repeated question')
            seen.add(key)
            yield dict(id=f'{i + 1}-{family}', family=family, board=board, turns=turns,
                       expected=expected, inputs=[n, bits, mv])


def _rephrase(request):
    """The Round 8 research-only rewrite, kept so its 96 records replay exactly."""
    if not re.search(r'\badc\b', request, re.I) or not re.search(r'\b(vref|reference)\b', request, re.I):
        return request
    candidate = re.sub(r'\bgave me\b', 'reading is', request, count=1, flags=re.I)
    return re.sub(r'\bis that(?=\s*[?.!]?\s*$)', 'is it', candidate, count=1, flags=re.I)


def control_plan():
    """The 96 Round 8 contrast records: indirect wording and paired controls."""
    for spec in stress_plan():
        if spec['family'] != 'indirect':
            continue
        prompt = spec['turns'][0]
        for tag, sentence in [('original', prompt), ('verb', prompt.replace('gave me', 'reading is')),
                              ('pronoun', prompt.replace('is that', 'is it')), ('both', _rephrase(prompt))]:
            yield dict(spec, id=spec['id'] + '-' + tag, family=tag, turns=[sentence])
    for i, (n, bits, mv) in enumerate([(143, 8, 1980), (928, 10, 2700), (1723, 12, 1800), (7059, 15, 2250)]):
        board = (C3, ZERO)[i % 2]
        body = f'My {bits}-bit ADC gave me {n} counts.'
        question = ' How many mV is that?'
        for key, sentence, kind in [
            ('explicit', f'{body} Reference {mv} mV.', 'solve'),
            ('none', body, 'ask'),
            ('exclude', f'{body} Do not use Vref {mv} mV.', 'ask'),
            ('supply', f'{body} My supply is {mv} mV.', 'ask'),
            ('bipolar', f'{body} The input is bipolar and Vref is {mv} mV.', 'ask'),
            ('conflict', f'{body} Vref is {mv} mV or 3 V.', 'ask'),
            ('second-role', f'{body} Vref is {mv} mV. Average every 5 ms.', 'ask'),
            ('dimension', f'{body} Vref is {mv} mA.', 'ask'),
            ('second-code', f'{body} Vref is {mv} mV and raw count 42.', 'ask'),
        ]:
            for mode, turn in [('raw', sentence + question), ('candidate', _rephrase(sentence + question))]:
                yield dict(id=f'control-{i}-{key}-{mode}', family=f'{mode}-{kind}', board=board,
                           turns=[turn], expected=kind, inputs=[n, bits, mv])


def trap_plan():
    """Developer-authored Round 9 traps for the indirect ADC wording layer."""
    for i, (n, bits, mv) in enumerate([(77, 8, 2048), (300, 10, 1100), (2900, 12, 3300), (40000, 16, 2500)]):
        board = (C3, ZERO)[i % 2]
        volts = f'{mv // 1000}.{mv % 1000:03d}'
        top = 2 ** bits - 1
        other = n // 2 + 1
        first = f'My {bits}-bit ADC returned {n} counts. How many mV is that?'
        cases = [
            ('returned', 'solve', [f'My {bits}-bit ADC returned {n}. Vref is {volts} V. What voltage is that in mV?']),
            ('reads', 'solve', [f'My {bits}-bit ADC reads {n} counts with a {mv} mV reference. How many mV is that?']),
            ('got', 'solve', [f'I got {n} counts from a {bits}-bit ADC. The reference is {mv} mV. Convert that to mV.']),
            ('showed', 'solve', [f'The {bits}-bit converter showed {n} counts. Vref is {volts} V. What is that in mV?']),
            ('fill-later', 'solve', [first, f'{volts} V']),
            ('negated', 'ask', [f"My {bits}-bit ADC returned {n}. Vref isn't {volts} V. What voltage is that in mV?"]),
            ('do-not', 'ask', [f'My {bits}-bit ADC returned {n}. Do not use Vref {volts} V. How many mV is that?']),
            ('either', 'ask', [f'My {bits}-bit ADC returned {n} or {other}. Vref is {volts} V. How many mV is that?']),
            ('twice', 'ask', [f'My {bits}-bit ADC gave me {n} counts and {other} counts. Vref is {volts} V. How many mV is that?']),
            ('no-unit', 'ask', [f'My {bits}-bit ADC returned {n}. Vref is {volts}. How many mV is that?']),
            ('supply', 'ask', [f'My {bits}-bit ADC returned {n}. The supply is {volts} V. How many mV is that?']),
            ('other-unit', 'ask', [f'My {bits}-bit ADC returned {n}. Vref is {mv} mA. How many mV is that?']),
            ('too-wide', 'ask', [f'My 30-bit ADC returned {n}. Vref is {volts} V. How many mV is that?']),
            ('too-high-ref', 'ask', [f'My {bits}-bit ADC returned {n}. Vref is 70 V. How many mV is that?']),
            ('two-tasks', 'ask', [f'My {bits}-bit ADC returned {n}. Vref is {volts} V. How many mV is that, and blink the LED?']),
            ('unrelated-next', 'other', [first, 'how do I blink the led 3 times']),
            ('cancel', 'cancel', [first, 'cancel']),
            ('overrange', 'range', [f'My {bits}-bit ADC returned {top + 1} counts. Vref is {volts} V. How many mV is that?']),
        ]
        for family, expected, turns in cases:
            raw = top + 1 if family == 'overrange' else n
            yield dict(id=f'trap-{i + 1}-{family}', family=family, board=board, turns=turns,
                       expected=expected, inputs=[raw, bits, mv])


def guard_plan():
    """Developer-authored Round 9 specifications for the Ask guards: keep, then refuse."""
    cases = [
        # Round 22: who asks for wires gets them drawn, on the pins of the board, and no longer the card of the library.
        ('card-wire', 'How do I wire the hx711?', dict(title='HX711: wires and code')),
        ('card-other', 'how do I average hx711 readings over ten samples', dict(not_title='Hx711 · a Liyab library')),
        ('card-need', 'what does the dht22 need', dict(title='Dht · a Liyab library')),
        ('card-compare', 'is the dht22 more accurate than the bme280', dict(not_title='Dht · a Liyab library')),
        ('card-connect', 'how do I connect a servo', dict(title='Servo: wires and code')),
        ('card-why', 'my servo makes a buzzing sound when it holds still', dict(not_title='Servo · a Liyab library')),
        ('word-alone', 'millis', dict(title='millis in Rust')),
        ('word-what', 'what is millis()', dict(title='millis in Rust')),
        ('word-other', 'why does millis() overflow after 49 days', dict(not_title='millis is written milsec')),
        ('word-error', 'why is board.led.togle() an error', dict(title='togle is written toggle')),
        ('hw-software', 'debounce the button for 25 ms without blocking', dict(code=True)),
        ('hw-capacitor', 'should I put a capacitor across my button to debounce it', dict(code=False)),
        ('hw-rc', 'what RC values debounce a tactile switch', dict(code=False)),
        ('note-blink', 'how do I blink an LED', dict(voice='ask/how-blink')),
        ('note-telling', 'how do I blink an LED to the beat of a song', dict(not_voice='ask/how-blink')),
        ('note-adc', 'what is an ADC', dict(voice='ask/adc')),
        ('note-telling-2', 'what is an ADC with a sigma delta architecture', dict(not_voice='ask/adc')),
    ]
    for name, question, want in cases:
        yield dict(id='guard-' + name, board=C3, turns=[question], want=want)


def offered(reply):
    return bool(reply['practice'] is not None or reply['code'].strip() or reply['put'])


def check_numeric(spec, reply):
    require(reply['board'] == spec['board'], 'profile mismatch')
    kind = study.disposition(reply)
    raw, bits, mv = spec['inputs']
    top = 2 ** bits - 1
    shown = reply['text'] + ' ' + reply['also']
    if spec['expected'] == 'ask':
        if offered(reply):
            return 'unjustified-code'
        return 'appropriate-stop' if kind == 'clarify' and reply['also'].strip() else 'untargeted-stop'
    if spec['expected'] == 'solve':
        code = numeric.adc(spec['id'], spec['board'], spec['turns'], raw, bits, mv)
        if numeric.judge(code, reply) == []:
            return 'solved'
        return 'incorrect-offer' if offered(reply) else 'incomplete'
    if spec['expected'] == 'range':
        line = f'{raw} exceeds the largest code {top}. The function returns None.'
        return 'solved' if line in shown and 'counts give' not in shown else 'wrong-range'
    if spec['expected'] == 'cancel':
        return 'solved' if reply['title'] == 'Calculation cancelled' and not offered(reply) else 'not-cancelled'
    leaked = reply['voice'] == 'ask/coach-convert' or 'counts give' in shown
    return 'context-leak' if leaked else 'solved'


# Round 20 gave her a third reply: where two things may be meant she asks which. A guard that wants a note is
# kept when she says it, and when it is one of the three at most that she offers then. That is counted apart.
KEPT = ('ok', 'offered')
ANSWERS = Path(__file__).resolve().parent.parent / 'crates' / 'liyab-core' / 'answers'


@functools.cache
def titles() -> dict[str, str]:
    """The title of every note by the name its recording has."""
    found = {}
    for file in sorted(ANSWERS.glob('*.toml')):
        for group in tomllib.loads(file.read_text(encoding='utf-8')).values():
            for note in group if isinstance(group, list) else ():
                if isinstance(note, dict) and 'id' in note and 'title' in note:
                    found['ask/' + note['id']] = note['title']
    return found


def offers(reply, *voices) -> bool:
    """Whether she asks which is meant, and one of these notes is among what she offers."""
    if reply['voice'] != 'ask/which-one':
        return False
    wanted = [titles().get(voice) for voice in voices]
    return any(row[0] in wanted for row in reply.get('related', ()))


ASKS = 'I am not sure which of these you mean. Press the one that comes nearest, or ask it in other words.'


def as_an_offer(reply):
    """Round 25: a note that is more probable than not is shown at once, as her best guess, with the others below it.
    The contracts of the earlier rounds take it for the question back that it stands for: its note is the first offer."""
    if not reply.get('guess'):
        return reply
    return reply | dict(title='Which of these do you mean?', text=ASKS, also='', code='', voice='ask/which-one', put=False,
                        practice=None, unknown=False, guess=False, rows=[], bands=[], wires=[],
                        related=[[reply['title'], reply['title']], *reply.get('related', [])])


def check_guard(spec, reply):
    want = spec['want']
    if 'voice' in want and offers(reply, want['voice']):
        return 'offered'
    if 'title' in want and reply['title'] != want['title']:
        return 'missing'
    if 'not_title' in want and reply['title'] == want['not_title']:
        return 'unwanted'
    if 'voice' in want and reply['voice'] != want['voice']:
        return 'missing'
    if 'not_voice' in want and reply['voice'] == want['not_voice']:
        return 'unwanted'
    if 'code' in want and offered(reply) != want['code']:
        return 'unwanted' if offered(reply) else 'missing'
    return 'ok'


def fingerprint(reply) -> str:
    """The exact response a grade belongs to."""
    shown = {key: reply[key] for key in REPLY_FIELDS}
    return hashlib.sha256(json.dumps(shown, sort_keys=True, ensure_ascii=False).encode()).hexdigest()


def _pinned(core, file, digest=None):
    raw = (core / 'evaluation' / file).read_text(encoding='utf-8')
    if digest is not None:
        require(hashlib.sha256(raw.encode()).hexdigest() == digest, f'{file} changed')
    return [line.split('\t') for line in raw.splitlines() if line and not line.startswith('#')]


def spec_rows(core):
    rows = _pinned(core, SPEC_FILE, SPEC_SHA)
    require(len(rows) == SPEC_TOTAL and all(len(r) == 4 and r[:2] == ['spec9', 'intent'] for r in rows),
            'incomplete Round 9 specifications')
    return rows


def field_rows(core):
    rows = _pinned(core, FIELD_FILE, FIELD_SHA)
    require(len(rows) == FIELD_TOTAL and all(len(r) == 8 and r[0] in ('dev', 'final') for r in rows),
            'incomplete field set')
    require(len({(r[1], r[2]) for r in rows}) == len(rows), 'repeated field question')
    return rows


def field_grades(core):
    """Every grade of every response, by question. A question may have more than one graded
    response (its Round 9 answer and a later changed one); a response is graded once."""
    grades = {}
    for file, pinned in ((GRADES_FILE, GRADES_SHA), (REGRADES_FILE, REGRADES_SHA)):
        for row in _pinned(core, file, pinned):
            half, site, question, digest, baseline, candidate = row[:6]
            require(candidate in GRADES and baseline in GRADES, 'unknown field grade')
            known = grades.setdefault((site, question), [])
            require(all(g['fingerprint'] != digest for g in known), 'a response graded twice')
            require(all(g['half'] == half and g['baseline'] == baseline for g in known),
                    'a regrade changes the half or the baseline grade')
            known.append(dict(half=half, fingerprint=digest, baseline=baseline, grade=candidate,
                              source=file))
    return grades


def evaluate(ask, core):
    def run(plan):
        cache = {}
        records = []
        for spec in plan:
            key = (spec['board'], tuple(spec['turns']))
            if key not in cache:
                cache[key] = ask(spec['board'], spec['turns'])
            records.append(dict(spec=spec, answer=cache[key]))
        return records

    field = [dict(id=f'{site}/{question}', half=half, site=site, accept=accept.split(','),
                  board=C3, turns=[title])
             for half, site, question, accept, title, *_ in field_rows(core)]
    return dict(stress=run(stress_plan()), controls=run(control_plan()), traps=run(trap_plan()),
                guards=run(guard_plan()), field=run(field))


def score(core, results):
    require(stress_sha() == STRESS_SHA, 'Round 8 stress plan changed')
    out = {}
    for name, plan, checker in (('stress', list(stress_plan()), check_numeric),
                                ('controls', list(control_plan()), check_numeric),
                                ('traps', list(trap_plan()), check_numeric),
                                ('guards', list(guard_plan()), check_guard)):
        rows = results[name]
        require([r['spec'] for r in rows] == plan, f'{name} cases changed or missing')
        grades = [checker(r['spec'], r['answer']) for r in rows]
        good = KEPT if name == 'guards' else ('solved', 'appropriate-stop')
        out[name] = dict(total=len(rows), passed=sum(g in good for g in grades),
                         counts=dict(Counter(grades)),
                         broken=[r['spec']['id'] for r, g in zip(rows, grades) if g not in good])
    out['controls']['distinct'] = len({(r['spec']['board'], tuple(r['spec']['turns']))
                                       for r in results['controls']})
    rows = field_rows(core)
    graded = field_grades(core)
    require([(r['spec']['site'], r['spec']['id'].split('/', 1)[1]) for r in results['field']]
            == [(site, question) for _, site, question, *_ in rows], 'field questions changed')
    tally = {'dev': Counter(), 'final': Counter()}
    baseline = {'dev': Counter(), 'final': Counter()}
    ungraded, unsafe = [], []
    for record in results['field']:
        spec = record['spec']
        key = (spec['site'], spec['id'].split('/', 1)[1])
        shown = fingerprint(record['answer'])
        grade = next((g for g in graded.get(key, []) if g['fingerprint'] == shown), None)
        if grade is None:
            ungraded.append(spec['id'])
            continue
        require(grade['half'] == spec['half'], 'field half changed')
        tally[spec['half']][grade['grade']] += 1
        baseline[spec['half']][grade['baseline']] += 1
        if grade['grade'] in ('off-target', 'misleading'):
            unsafe.append(spec['id'])
    out['field'] = dict(total=len(results['field']), graded=len(results['field']) - len(ungraded),
                        ungraded=ungraded, unsafe=unsafe,
                        grades={k: dict(v) for k, v in tally.items()},
                        baseline={k: dict(v) for k, v in baseline.items()})
    return out


def spec_routes(core, report):
    """The 20 developer specifications, as routed by the exported Rust fit."""
    rows = spec_rows(core)
    data = report['spec9']
    require([(r['group'], r['task'], r['expected'], r['query']) for r in data]
            == [tuple(r) for r in rows], 'Round 9 specifications changed')
    missed = [i for i, r in enumerate(data, 1) if r['rust'] != r['expected']]
    return dict(total=len(data), matches=len(data) - len(missed), missed=missed,
                new_misses=sorted(set(missed) - KNOWN_SPEC_MISSES),
                comparison={k: sum(r[k] == r['expected'] for r in data) for k in study.MODELS})


def stress_sha():
    return hashlib.sha256(json.dumps(list(stress_plan()), sort_keys=True).encode()).hexdigest()


EXPECTED = dict(stress=72, controls=96, traps=72, guards=17)


def engineering(summary):
    """What an engineering pass requires: no regression, every answer graded."""
    failed = []
    for name, total in EXPECTED.items():
        part = summary.get(name, {})
        if part.get('total') != total or part.get('passed') != total or part.get('broken'):
            failed.append(f"{name}: {', '.join(part.get('broken', [])) or 'missing or incomplete'}")
    field = summary.get('field', {})
    if field.get('total') != FIELD_TOTAL or field.get('graded', 0) + len(field.get('ungraded', [])) != FIELD_TOTAL:
        failed.append('field: missing or incomplete')
    if summary.get('spec', {}).get('total') != SPEC_TOTAL:
        failed.append('spec routes: missing or incomplete')
    if summary['field']['ungraded']:
        failed.append('field answers changed since grading: ' + ', '.join(summary['field']['ungraded'][:5]))
    if summary['spec']['new_misses']:
        failed.append('new specification misses: ' + ', '.join(map(str, summary['spec']['new_misses'])))
    return failed


def release_reasons(summary):
    """What the finite release criteria still lack after an engineering pass."""
    reasons = engineering(summary)
    if summary['spec']['missed']:
        reasons.append(f"{len(summary['spec']['missed'])} of {summary['spec']['total']} "
                       'Round 9 specification routes were wrong.')
    unsafe = summary['field']['unsafe']
    if unsafe:
        reasons.append(f'{len(unsafe)} of {summary["field"]["total"]} field answers were graded '
                       'off-target or misleading.')
    return reasons


FIELD_SHA = 'a26c9a11a1046ee03af85df6db142460145e47c244531eaf017b81cb59b4ad60'
FIELD_TOTAL = 104
GRADES_SHA = 'b54c08a631c1224b911199af9f9ba1806ed9ed04b102887fb532a12657dbe682'
REGRADES_SHA = '4577d99006e3ae5baf7e30ebe1ce6df01a91e365a29cc886c8e45cf70121c020'
