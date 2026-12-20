"""Round 17: the run on course questions written by an assistant, graded blind (round17-guide.md, sections 8, 9).

    python -B grade.py sheets [pass1 ...]   after both programs answered: writes grading/NAME-pass-a.tsv and
                                            grading/NAME-pass-b.tsv, the same answers in two seeded orders: the
                                            answers of the committed program (all, or 120 drawn with a seed) and
                                            as many that only Round 13 gives (at most 60). No word of who gives
                                            which, no numbers. Prints counts only.
    python -B grade.py result [pass1 ...]   reads the grades of both sheets (helpful, off, mis) and prints what
                                            decides, and writes result.json

An answer counts as helpful only when both passes say so. Python 3.11+, standard library only.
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
MOST_OF_HERS, MOST_DECOYS = 120, 60
SEED_HERS, SEED_DECOYS, SEED_A, SEED_B = 17200, 17201, 17202, 17203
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


def load(names: list[str]) -> list[dict]:
    rows = []
    for name in names:
        specs = json.loads((HERE / 'field' / f'questions-{name}.json').read_text(encoding='utf-8'))
        runs = {}
        for who in ('committed', 'r13'):
            lines = (RUNS / f'{name}-{who}.jsonl').read_text(encoding='utf-8').splitlines()
            runs[who] = [json.loads(line) for line in lines if line.strip()]
            assert len(runs[who]) == len(specs), (name, who, len(runs[who]), len(specs))
        for number, spec in enumerate(specs):
            new, old = runs['committed'][number], runs['r13'][number]
            assert spec['question'] == new['question'] == old['question'], (name, number)
            rows.append(dict(number=len(rows), collected=name, piece=spec['piece'], shelf=spec['shelf'],
                             student=spec['student'], new=new, old=old, new_kind=kind_of(new),
                             old_kind=kind_of(old)))
    return rows


def chosen(rows: list[dict]) -> tuple[list[dict], int, int]:
    """Her answers (all, or a seeded draw of the most that are graded) and as many that only Round 13 gives."""
    hers = [dict(number=row['number'], who='committed', reply=row['new']) for row in rows if row['new_kind'] != 'stop']
    all_hers = len(hers)
    if all_hers > MOST_OF_HERS:
        random.Random(SEED_HERS).shuffle(hers)
        hers = sorted(hers[:MOST_OF_HERS], key=lambda item: item['number'])
    only_old = [dict(number=row['number'], who='r13', reply=row['old']) for row in rows
                if row['new_kind'] == 'stop' and row['old_kind'] != 'stop']
    all_old = len(only_old)
    random.Random(SEED_DECOYS).shuffle(only_old)
    return hers + only_old[:min(len(hers), MOST_DECOYS)], all_hers, all_old


def sheet(items: list[dict], seed: int) -> str:
    order = list(range(len(items)))
    random.Random(seed).shuffle(order)
    lines = ['# Round 17 answers, in a seeded order. Grade in the first column by the Round 11 rubric:',
             '# helpful, off (off the point) or mis (misleading). No numbers here, and no word of who gives it.']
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
    names = sys.argv[2:] or ['pass1']
    tag = '+'.join(names)
    rows = load(names)
    items, all_hers, all_old = chosen(rows)
    questions = len(rows)
    if step == 'sheets':
        GRADING.mkdir(exist_ok=True)
        for name, seed in ((f'{tag}-pass-a.tsv', SEED_A), (f'{tag}-pass-b.tsv', SEED_B)):
            out = GRADING / name
            if out.exists():
                raise SystemExit('refusing to overwrite a sheet that may hold grades')
            out.write_text(sheet(items, seed), encoding='utf-8', newline='\n')
        tally = {}
        for row in rows:
            key = (row['old_kind'] != 'stop', row['new_kind'] != 'stop')
            tally[key] = tally.get(key, 0) + 1
        hers = sum(item['who'] == 'committed' for item in items)
        print(f"{questions} questions; Round 13 answers {sum(row['old_kind'] != 'stop' for row in rows)}, the committed "
              f"program {all_hers}; on the sheet {hers} of hers and {len(items) - hers} of the {all_old} that only "
              f"Round 13 gives: {len(items)} answers to grade, twice")
        print('answered by (Round 13, the committed program):', {str(key): value for key, value in sorted(tally.items())})
        kinds = {}
        for row in rows:
            kinds[row['new_kind']] = kinds.get(row['new_kind'], 0) + 1
        print('what the committed program answers with:', dict(sorted(kinds.items())))
        return
    first, second = grades(f'{tag}-pass-a.tsv'), grades(f'{tag}-pass-b.tsv')
    assert set(first) == set(second) == set(range(len(items))), 'a pass is not complete'
    assert all(grade in ('helpful', 'off', 'mis') for grade in list(first.values()) + list(second.values())), \
        'a grade is missing'
    by_number = {row['number']: row for row in rows}
    agree = sum(first[index] == second[index] for index in first)
    same_side = sum((first[index] == 'helpful') == (second[index] == 'helpful') for index in first)
    print(f'{len(items)} answers graded twice: the two passes give the same grade for {agree}, and agree on helpful '
          f'or not for {same_side} ({100 * same_side / len(items):.1f}%)')
    helpful = {index: first[index] == 'helpful' and second[index] == 'helpful' for index in first}
    hers = [index for index, item in enumerate(items) if item['who'] == 'committed']
    decoys = [index for index, item in enumerate(items) if item['who'] == 'r13']
    right = sum(helpful[index] for index in hers)
    low, high = clopper_pearson(right, len(hers))
    share = right / len(hers)
    met = all_hers >= 60 and share >= 0.90
    print(f'\nGate 4 on this set: {right} helpful of {len(hers)} graded answers ({100 * share:.1f}%, 95% interval '
          f'{100 * low:.0f} to {100 * high:.0f}%); she gives {all_hers} answers to {questions} questions; it asks for '
          f'90% with at least 60 answers -> {"MET" if met else "not met"}')
    wrong = (len(hers) - right) * all_hers / len(hers)
    print(f'answers that do not help: about {wrong:.0f} in {questions} questions ({100 * wrong / questions:.1f} in a '
          f'hundred)')
    old_answers = sum(row['old_kind'] != 'stop' for row in rows)
    decoy_right = sum(helpful[index] for index in decoys)
    if decoys:
        low, high = clopper_pearson(decoy_right, len(decoys))
        print(f'Round 13 gives {old_answers} answers; {all_old} of them the committed program does not give, and of a '
              f'sample of {len(decoys)} of those {decoy_right} would have helped ({100 * decoy_right / len(decoys):.0f}%, '
              f'95% interval {100 * low:.0f} to {100 * high:.0f}%)')
    print('\nby shelf, by student and by what she answered with (helpful of graded):')
    table = {}
    for index in hers:
        row = by_number[items[index]['number']]
        for key in (f"shelf {row['shelf']}", f"student {row['student']}", f"kind {row['new_kind']}"):
            cell = table.setdefault(key, [0, 0])
            cell[0] += 1
            cell[1] += helpful[index]
    for key, (total, good) in sorted(table.items()):
        print(f'    {key:52s} {good:3d} of {total:3d}')
    stopped = [row for row in rows if row['new_kind'] == 'stop']
    offered = sum(1 for row in stopped if row['new']['related'])
    set_aside = [row for row in stopped if row['old_kind'] == 'note']
    offered_first = sum(1 for row in set_aside if row['new']['related']
                        and row['new']['related'][0][0] == row['old']['title'])
    print(f'\nshe stops on {len(stopped)} of {questions} ({100 * len(stopped) / questions:.1f}%); {offered} stops offer '
          f'something to press; of the {len(set_aside)} notes of Round 13 that she no longer says, {offered_first} are '
          f'offered first')
    out = dict(questions=questions, collected=names, committed=dict(answers=all_hers, graded=len(hers), helpful=right),
               gate=dict(met=met, share=round(share, 4), interval_95=[round(low_, 4) for low_ in clopper_pearson(right, len(hers))]),
               round13=dict(answers=old_answers, only_its=all_old, sample=len(decoys), sample_helpful=decoy_right),
               passes=dict(same_grade=agree, same_side=same_side, graded=len(items)), by=table,
               stops=len(stopped), stops_that_offer=offered, notes_set_aside=len(set_aside), offered_first=offered_first)
    (HERE / 'result.json').write_text(json.dumps(out, indent=1) + '\n', encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
