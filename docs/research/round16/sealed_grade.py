"""Round 16: the sealed run, graded blind (round16-addendum-1.md, section 5). Python 3.11+, standard library only.

    python -B sealed_grade.py sheets    after both programs answered the sealed questions: writes
                                        grading/sealed-pass1.tsv and grading/sealed-pass2.tsv, the same answers in two
                                        seeded orders: every answer the candidate gives and as many that only Round 13
                                        gives, drawn with a seed. No word of who gives which, no scores.
    python -B sealed_grade.py result    reads the grades of both passes (helpful, off, mis) and prints what decides

An answer counts as helpful only when both passes say so.
"""
from __future__ import annotations

import json
from math import comb
from pathlib import Path
import random
import sys

HERE = Path(__file__).resolve().parent
RUNS = HERE / 'runs'
GRADING = HERE / 'grading'
SEED = 16201
STOP_TITLES = frozenset({'I have no note on that yet', 'One detail first', 'ADC conversion', 'Check the board'})


def clopper_pearson(right: int, total: int, level: float = 0.95) -> tuple[float, float]:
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


def stops(reply: dict) -> bool:
    return bool(reply['unknown'] or reply['title'] in STOP_TITLES)


def kind_of(reply: dict) -> str:
    voice = reply['voice'] or ''
    if stops(reply):
        return 'stop'
    if voice.startswith('ask/crate-'):
        return 'crate'
    if voice.startswith('ask/kit-') or voice.startswith('ask/word-') or voice == 'ask/a-near-word':
        return 'kit'
    if voice.startswith('ask/coach-') or not voice:
        return 'coach'
    if voice.startswith('ask/code-'):
        return 'code'
    if voice in ('ask/a-line', 'ask/the-sketch', 'ask/not-reached', 'ask/the-timing', 'ask/no-timing',
                 'ask/verify-first', 'ask/no-led') or voice.startswith(('ask/led-', 'ask/board-')):
        return 'open'
    if voice.startswith('ask/'):
        return 'note'
    return 'step'


def load() -> list[dict]:
    specs = json.loads((RUNS / 'sealed-questions.json').read_text(encoding='utf-8'))
    runs = {}
    for name in ('c16b', 'r13'):
        lines = (RUNS / f'sealed-{name}.jsonl').read_text(encoding='utf-8').splitlines()
        runs[name] = [json.loads(line) for line in lines if line.strip()]
        assert len(runs[name]) == len(specs), (name, len(runs[name]), len(specs))
    rows = []
    for number, spec in enumerate(specs):
        new, old = runs['c16b'][number], runs['r13'][number]
        assert spec['question'] == new['question'] == old['question'], number
        rows.append(dict(number=number, source=spec['source'], stratum=spec['stratum'], new=new, old=old,
                         new_kind=kind_of(new), old_kind=kind_of(old)))
    return rows


def chosen(rows: list[dict]) -> list[dict]:
    """Every answer of the candidate, and as many answers that only Round 13 gives."""
    hers = [dict(number=row['number'], who='c16b', reply=row['new']) for row in rows if row['new_kind'] != 'stop']
    only_old = [dict(number=row['number'], who='r13', reply=row['old']) for row in rows
                if row['new_kind'] == 'stop' and row['old_kind'] != 'stop']
    random.Random(SEED).shuffle(only_old)
    return hers + only_old[:len(hers)]


def sheet(items: list[dict], seed: int) -> str:
    order = list(range(len(items)))
    random.Random(seed).shuffle(order)
    lines = ['# Round 16 sealed answers, in a seeded order. Grade in the first column by the Round 11 rubric:',
             '# helpful, off (off the point) or mis (misleading). No scores here, and no word of who gives it.']
    for place, index in enumerate(order, 1):
        reply = items[index]['reply']
        body = ' '.join(reply['text'].split())
        more = ' '.join((reply['also'] or '').split())
        shown = ' / '.join(line.strip() for line in (reply['code'] or '').splitlines() if line.strip())
        lines.append(f"?\t{place}\t{index}\t{reply['voice'] or ''}\t{reply['question']}")
        lines.append(f"#\t{reply['title']}: {body}" + (f' || also: {more}' if more else '')
                     + (f' || shown: {shown[:500]}' if shown else ''))
    return '\n'.join(lines) + '\n'


def grades(name: str) -> dict:
    found = {}
    for line in (GRADING / name).read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            grade, _, index, _, _ = line.split('\t', 4)
            found[int(index)] = grade.strip()
    return found


def main() -> None:
    step = sys.argv[1]
    rows = load()
    items = chosen(rows)
    if step == 'sheets':
        GRADING.mkdir(exist_ok=True)
        for name, seed in (('sealed-pass1.tsv', SEED + 1), ('sealed-pass2.tsv', SEED + 2)):
            out = GRADING / name
            if out.exists():
                raise SystemExit('refusing to overwrite a sheet that may hold grades')
            out.write_text(sheet(items, seed), encoding='utf-8', newline='\n')
        tally = {}
        for row in rows:
            key = (row['old_kind'] != 'stop', row['new_kind'] != 'stop')
            tally[key] = tally.get(key, 0) + 1
        print(f"{len(rows)} sealed questions; Round 13 answers {sum(row['old_kind'] != 'stop' for row in rows)}, "
              f"the candidate {sum(row['new_kind'] != 'stop' for row in rows)}; {len(items)} answers to grade, twice")
        print('answered by (Round 13, the candidate):', {str(key): value for key, value in sorted(tally.items())})
        return
    first, second = grades('sealed-pass1.tsv'), grades('sealed-pass2.tsv')
    assert set(first) == set(second) == set(range(len(items))), 'a pass is not complete'
    assert all(grade in ('helpful', 'off', 'mis') for grade in list(first.values()) + list(second.values())), 'a grade is missing'
    by_number = {row['number']: row for row in rows}
    agree = sum(first[index] == second[index] for index in first)
    same_side = sum((first[index] == 'helpful') == (second[index] == 'helpful') for index in first)
    print(f'{len(items)} answers graded twice: the two passes give the same grade for {agree}, and agree on helpful '
          f'or not for {same_side} ({100 * same_side / len(items):.1f}%)')
    helpful = {index: first[index] == 'helpful' and second[index] == 'helpful' for index in first}
    questions = len(rows)
    hers = [index for index, item in enumerate(items) if item['who'] == 'c16b']
    decoys = [index for index, item in enumerate(items) if item['who'] == 'r13']
    right = sum(helpful[index] for index in hers)
    low, high = clopper_pearson(right, len(hers))
    print(f'\nGate 4 as written: {right} helpful of {len(hers)} answers ({100 * right / len(hers):.1f}%, 95% interval '
          f'{100 * low:.0f} to {100 * high:.0f}%); it asks for 90% with at least 60 answers')
    wrong = len(hers) - right
    low, high = clopper_pearson(wrong, questions)
    print(f'the candidate: {wrong} answers that do not help in {questions} questions ({100 * wrong / questions:.2f}%, 95% '
          f'interval {100 * low:.2f} to {100 * high:.2f}%)')
    # Round 13: its answers are those the candidate also gives unchanged, and those only it gives.
    old_answers = [row for row in rows if row['old_kind'] != 'stop']
    same = [index for index in hers if by_number[items[index]['number']]['old_kind'] != 'stop'
            and (by_number[items[index]['number']]['old']['voice'], by_number[items[index]['number']]['old']['text'])
            == (items[index]['reply']['voice'], items[index]['reply']['text'])]
    only_old_total = sum(row['new_kind'] == 'stop' and row['old_kind'] != 'stop' for row in rows)
    other = len(old_answers) - len(same) - only_old_total
    sample_right = sum(helpful[index] for index in decoys)
    share = sample_right / len(decoys) if decoys else 0.0
    estimated_right = sum(helpful[index] for index in same) + share * only_old_total
    estimated_wrong = len(old_answers) - other - estimated_right
    low, high = clopper_pearson(sample_right, len(decoys)) if decoys else (0.0, 1.0)
    print(f'Round 13: {len(old_answers)} answers; {len(same)} the candidate gives too ({sum(helpful[i] for i in same)} '
          f'helpful), {only_old_total} only it gives, of which a sample of {len(decoys)} has {sample_right} helpful '
          f'({100 * share:.1f}%, 95% interval {100 * low:.0f} to {100 * high:.0f}%), {other} changed by the candidate')
    print(f'    so about {estimated_right:.0f} helpful ({100 * estimated_right / max(1, len(old_answers) - other):.1f}% of its '
          f'answers) and {estimated_wrong:.0f} that do not help: {100 * estimated_wrong / questions:.2f}% of the questions')
    ratio = (wrong / questions) / (estimated_wrong / questions) if estimated_wrong else float('inf')
    print(f'the gate stays on if the candidate is at most 1% and at most a fifth of Round 13: {100 * wrong / questions:.2f}% '
          f'and {ratio:.3f} of Round 13 -> {"stays on" if wrong / questions <= 0.01 and ratio <= 0.2 else "goes back off"}')
    print('\nby where the question is from, and by what she answered with:')
    table = {}
    for index in hers:
        row = by_number[items[index]['number']]
        for key in (f"{row['source']} {row['stratum']}", f"kind {row['new_kind']}", f"from {row['source']}"):
            cell = table.setdefault(key, [0, 0])
            cell[0] += 1
            cell[1] += helpful[index]
    for key, (total, good) in sorted(table.items()):
        print(f'    {key:28s} {good:3d} helpful of {total:3d}')
    stopped = sum(row['new_kind'] == 'stop' for row in rows)
    offered = sum(1 for row in rows if row['new_kind'] == 'stop' and row['old_kind'] == 'note' and row['new']['related']
                  and row['new']['related'][0][0] == row['old']['title'])
    set_aside = sum(1 for row in rows if row['new_kind'] == 'stop' and row['old_kind'] == 'note')
    print(f'\nshe stops on {stopped} of {questions} ({100 * stopped / questions:.1f}%); of the {set_aside} notes of Round 13 '
          f'that she no longer says, {offered} are offered first under the stop')
    out = dict(questions=questions, candidate=dict(answers=len(hers), helpful=right),
               round13=dict(answers=len(old_answers), also_the_candidates=len(same), only_its=only_old_total,
                            sample=len(decoys), sample_helpful=sample_right, changed=other),
               passes=dict(same_grade=agree, same_side=same_side, graded=len(items)), by=table,
               stops=stopped, notes_set_aside=set_aside, offered_first=offered)
    (HERE / 'sealed-result.json').write_text(json.dumps(out, indent=1) + '\n', encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
