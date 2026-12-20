"""Round 16, development only: what the candidate of round16-guide.md (section 2) would answer to the development
questions that are sampled as the sealed ones are, worked out from Round 13's replies, the encoder's nearness and
the checker's number. Python 3.11+, standard library only.

    python -B candidate.py pairs      writes runs/dev-pairs.jsonl: the router's notes that nearness does not settle
        liyab-check check-each runs/dev-pairs.jsonl --checker CHECKER > runs/dev-checks.jsonl
    python -B candidate.py decide     the candidate's reply to each question: runs/dev-candidate.json, and counts
    python -B candidate.py sheet      grading/dev-sheet.tsv: her answers and as many of Round 13's that the
                                      candidate does not give, in a seeded order, without scores
    python -B candidate.py result     reads the grades of grading/dev-sheet.tsv back and prints the share

The rule, from the guide:
  - a note stands when the question comes within NEAR of a question the note declares, or the checker gives
    CHECK or more;
  - a step of a lesson and the card of a crate are offered, not given;
  - a reply of the coach stands when the question comes within REQUESTS of a request the coach declares;
  - what an error code means stands when the question is the code with small words, or the compiler's line;
  - what is said of the open board and sketch stands within OPEN of the ways of asking it declares;
  - a part or a word of the Liyab libraries, and a line of the sketch, stand as now (ledger, 13:00).
"""
from __future__ import annotations

import json
from math import comb
from pathlib import Path
import random
import re
import sys

HERE = Path(__file__).resolve().parent
RUNS = HERE / 'runs'
GRADING = HERE / 'grading'
NEAR = 0.82
CHECK = 3.0
REQUESTS = 0.45
OPEN = 0.60
SEED = 1620
STOP_TITLES = frozenset({'I have no note on that yet', 'One detail first', 'ADC conversion', 'Check the board'})
OPEN_OWNERS = (('ask/led-', 'open/led'), ('ask/no-led', 'open/led'), ('ask/board-', 'open/board'),
               ('ask/the-timing', 'open/speed'), ('ask/no-timing', 'open/speed'), ('ask/the-sketch', 'open/trace'),
               ('ask/not-reached', 'open/trace'), ('ask/verify-first', 'open/error'))
# What a question about a word is made of (ABOUT_A_WORD in tutor.rs), and a few words for a code.
SMALL = frozenset(('what whats is are was does do did mean means meaning how to use using used the a an my i why '
                   'error errors wrong work works working not dont doesnt isnt t it this that in code sketch call '
                   'called calling return returns returned of for with and help explain me please word words '
                   'function method can could should spell spelled spelling written write instead same thing don '
                   'doesn isn didn rust rustc compiler number fix').split())
CODE = re.compile(r'\be\d{4}\b', re.IGNORECASE)


def clopper_pearson(right: int, total: int, level: float = 0.95) -> tuple[float, float]:
    """The exact interval for a share, by bisection on the binomial sums."""
    def below(p: float, most: int) -> float:
        return sum(comb(total, k) * p ** k * (1 - p) ** (total - k) for k in range(0, most + 1))

    alpha = (1 - level) / 2
    lower, upper = 0.0, 1.0
    if right > 0:
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            a, b = (m, b) if 1 - below(m, right - 1) < alpha else (a, m)
        lower = (a + b) / 2
    if right < total:
        a, b = 0.0, 1.0
        for _ in range(60):
            m = (a + b) / 2
            a, b = (a, m) if below(m, right) < alpha else (m, b)
        upper = (a + b) / 2
    return lower, upper


def kind_of(reply: dict, notes: set) -> str:
    """What a reply is: a stop, a note, or one of the things that are not notes."""
    voice = reply['voice'] or ''
    if reply['unknown'] or reply['title'] in STOP_TITLES:
        return 'stop'
    if voice.startswith('ask/') and voice[4:] in notes:
        return 'note'
    if voice.startswith('ask/crate-'):
        return 'crate'
    if voice.startswith('ask/kit-') or voice.startswith('ask/word-'):
        return 'kit'
    if voice.startswith('ask/coach-') or not voice:
        return 'coach'
    if voice.startswith('ask/code-'):
        return 'code'
    if voice == 'ask/a-line':
        return 'line'
    if voice.startswith('ask/'):
        return 'open'  # about the board and the sketch that are open
    return 'step'  # LESSON/NUMBER


def code_alone(question: str) -> bool:
    """The question is an error code with small words around it, or the compiler's own line."""
    if re.search(r'error\[E\d{4}\]', question):
        return True
    words = re.findall(r"[a-z0-9']+", question.lower())
    return all(CODE.fullmatch(word) or word in SMALL for word in words)


def load() -> list[dict]:
    specs = json.loads((HERE / 'dev-questions.json').read_text(encoding='utf-8'))
    lines = (RUNS / 'dev-r13.jsonl').read_text(encoding='utf-8').splitlines()
    replies = [json.loads(line) for line in lines if line.strip()]
    assert len(specs) == len(replies), (len(specs), len(replies))
    notes = {owner for owner, _ in replies[0]['sense'] if '/' not in owner}
    rows = []
    for number, (spec, reply) in enumerate(zip(specs, replies)):
        assert spec['question'] == reply['question'], number
        near = dict(reply['sense'])
        kind = kind_of(reply, notes)
        voice = reply['voice'] or ''
        rows.append(dict(number=number, question=spec['question'], source=spec['source'], site=spec.get('site'),
                         id=spec.get('id'), keys=spec.get('keys'), kind=kind, voice=voice, title=reply['title'],
                         text=reply['text'], also=reply['also'], code=reply['code'], near=near,
                         note=voice[4:] if kind == 'note' else None))
    return rows


def decide(rows: list[dict]) -> None:
    checks = {}
    path = RUNS / 'dev-checks.jsonl'
    if path.exists():
        for line in path.read_text(encoding='utf-8').splitlines():
            if line.strip():
                row = json.loads(line)
                checks[(row['question'], row['note'])] = row['score']
    for row in rows:
        kind, near = row['kind'], row['near']
        row['nearness'] = row['check'] = None
        if kind == 'stop':
            row['kept'], row['why'] = False, 'a stop already'
        elif kind == 'note':
            row['nearness'] = near.get(row['note'], float('-inf'))
            if row['nearness'] >= NEAR:
                row['kept'], row['why'] = True, 'near'
            else:
                row['check'] = checks.get((row['question'], row['note']))
                if row['check'] is None:
                    raise SystemExit(f"no check for {row['question']!r} and {row['note']}: run check-each first")
                row['kept'] = row['check'] >= CHECK
                row['why'] = 'checker' if row['kept'] else 'neither'
        elif kind in ('step', 'crate'):
            row['kept'], row['why'] = False, 'offered, not given'
        elif kind == 'coach':
            row['nearness'] = near.get('coach/request', float('-inf'))
            row['kept'] = row['nearness'] >= REQUESTS
            row['why'] = 'a request of the coach' if row['kept'] else 'not a request of the coach'
        elif kind == 'code':
            row['kept'] = code_alone(row['question'])
            row['why'] = 'the code alone' if row['kept'] else 'asks more than the code'
        elif kind == 'open':
            owner = next((owner for prefix, owner in OPEN_OWNERS if row['voice'].startswith(prefix)), None)
            if owner is None:
                raise SystemExit(f"whose is {row['voice']}? ({row['question']!r})")
            row['nearness'] = near.get(owner, float('-inf'))
            row['kept'] = row['nearness'] >= OPEN
            row['why'] = owner
        else:  # kit, line
            row['kept'], row['why'] = True, 'as now'


def counts(rows: list[dict]) -> dict:
    table = {}
    for row in rows:
        stratum = table.setdefault(row['source'], dict(questions=0, round13_answers=0, kept=0, by_kind={}))
        stratum['questions'] += 1
        if row['kind'] != 'stop':
            stratum['round13_answers'] += 1
            cell = stratum['by_kind'].setdefault(row['kind'], [0, 0])
            cell[0] += 1
            cell[1] += row['kept']
        stratum['kept'] += row['kept']
    return table


def sheet_rows(rows: list[dict]) -> list[dict]:
    kept = [row for row in rows if row['kept']]
    others = [row for row in rows if row['kind'] != 'stop' and not row['kept']]
    rng = random.Random(SEED)
    rng.shuffle(others)
    chosen = kept + others[:len(kept)]
    rng.shuffle(chosen)
    return chosen


def main() -> None:
    step = sys.argv[1]
    rows = load()
    if step == 'pairs':
        wanted = [row for row in rows if row['kind'] == 'note' and row['near'].get(row['note'], -1) < NEAR]
        lines = [json.dumps(dict(question=row['question'], note=row['note']), ensure_ascii=False) for row in wanted]
        (RUNS / 'dev-pairs.jsonl').write_text('\n'.join(lines) + '\n', encoding='utf-8', newline='\n')
        tally = {}
        for row in rows:
            tally[row['kind']] = tally.get(row['kind'], 0) + 1
        print(len(rows), 'questions;', dict(sorted(tally.items())), ';', len(wanted), 'pairs for the checker')
        return
    decide(rows)
    if step == 'decide':
        kept = [row for row in rows if row['kept']]
        out = [dict((key, row[key]) for key in ('number', 'question', 'source', 'site', 'id', 'kind', 'voice',
                                                 'title', 'nearness', 'check', 'kept', 'why')) for row in rows]
        (RUNS / 'dev-candidate.json').write_text(json.dumps(out, indent=0, ensure_ascii=False) + '\n',
                                                 encoding='utf-8', newline='\n')
        print(json.dumps(counts(rows), indent=1))
        answers = sum(row['kind'] != 'stop' for row in rows)
        print(f'{len(rows)} questions; Round 13 answers {answers}; the candidate answers {len(kept)}')
        why = {}
        for row in kept:
            why[row['why']] = why.get(row['why'], 0) + 1
        print('kept by:', dict(sorted(why.items())))
    elif step == 'sheet':
        GRADING.mkdir(exist_ok=True)
        out = GRADING / 'dev-sheet.tsv'
        if out.exists():
            raise SystemExit('refusing to overwrite a sheet that may hold grades')
        chosen = sheet_rows(rows)
        lines = ['# Round 16 development answers, in a seeded order. Grade in the first column by the Round 11 rubric:',
                 '# helpful, off (off the point) or mis (misleading). No scores here, and no word of who gives it.']
        for order, row in enumerate(chosen, 1):
            lines.append(f"?\t{order}\t{row['number']}\t{row['voice']}\t{row['question']}")
            body = ' '.join(row['text'].split())
            more = ' '.join((row['also'] or '').split())
            shown = ' / '.join(line.strip() for line in (row['code'] or '').splitlines() if line.strip())
            lines.append(f"#\t{row['title']}: {body}" + (f' || also: {more}' if more else '')
                         + (f' || shown: {shown[:500]}' if shown else ''))
        out.write_text('\n'.join(lines) + '\n', encoding='utf-8', newline='\n')
        print(len(chosen), 'answers to grade in', out)
    elif step == 'result':
        grades = {}
        for line in (GRADING / 'dev-sheet.tsv').read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                grade, _, number, voice, _ = line.split('\t', 4)
                grades[int(number)] = grade.strip()
        for name, group in (('the candidate', [row for row in rows if row['kept']]),
                            ('Round 13 only, the sample', [row for row in rows
                                                           if not row['kept'] and row['number'] in grades])):
            total = len(group)
            helpful = sum(grades.get(row['number']) == 'helpful' for row in group)
            ungraded = sum(row['number'] not in grades or grades[row['number']] == '?' for row in group)
            low, high = clopper_pearson(helpful, total) if total else (0.0, 1.0)
            print(f'{name}: {helpful} helpful of {total} ({100 * helpful / max(1, total):.1f}%, 95% interval '
                  f'{100 * low:.0f} to {100 * high:.0f}%), {ungraded} not graded')
            by = {}
            for row in group:
                cell = by.setdefault(f"{row['source']} {row['kind']}", [0, 0])
                cell[0] += 1
                cell[1] += grades.get(row['number']) == 'helpful'
            for key, (total_in, helpful_in) in sorted(by.items()):
                print(f'    {key:32s} {helpful_in:3d} of {total_in:3d}')
    else:
        raise SystemExit(__doc__)


if __name__ == '__main__':
    main()
