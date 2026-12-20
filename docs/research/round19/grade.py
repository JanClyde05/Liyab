"""Round 19: the mended program on a larger set of course questions written by an assistant, graded blind
(round19-guide.md, sections 5 to 7).

    python -B grade.py sheets [pass1 ...]   after the three programs answered: writes grading/NAME-pass-a.tsv and
                                            grading/NAME-pass-b.tsv, the same answers in two seeded orders: the
                                            answers of the frozen program (all, or 320 drawn with a seed); of the
                                            answers Round 18's program gives and the frozen one does not, all or
                                            40 drawn with a seed; and 40 of those only Round 13 gives.
                                            No word of who gives which, no numbers. Prints counts only.
    python -B grade.py result [pass1 ...]   reads the grades of both sheets (helpful, off, mis), prints what
                                            decides and writes result.json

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
MOST_OF_HERS, MOST_MIDS, MOST_DECOYS = 320, 40, 40
SEED_HERS, SEED_DECOYS, SEED_A, SEED_B, SEED_MIDS = 19200, 19201, 19202, 19203, 19204
STOP_TITLES = frozenset({'I have no note on that yet', 'One detail first', 'ADC conversion', 'Check the board'})
PROGRAMS = ('frozen', 'r18', 'r13')
# The notes this round wrote or changed, listed before the freeze (notes-changed.json).
CHANGED = json.loads((HERE / 'notes-changed.json').read_text(encoding='utf-8'))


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
    # The light of a board is said as ask/led-<board id>; ask/led-why-resistor is a note (Round 17's script took
    # it for a word about the sketch).
    if voice in ('ask/a-line', 'ask/the-sketch', 'ask/not-reached', 'ask/the-timing', 'ask/no-timing',
                 'ask/verify-first', 'ask/no-led') or (voice.startswith(('ask/led-', 'ask/board-'))
                                                         and voice != 'ask/led-why-resistor'):
        return 'open'
    if voice.startswith('ask/'):
        return 'note'
    return 'step'


def same(a: dict, b: dict) -> bool:
    return (a['voice'], a['text'], a['also'], a['code']) == (b['voice'], b['text'], b['also'], b['code'])


def load(names: list[str]) -> list[dict]:
    rows = []
    for name in names:
        specs = json.loads((HERE / 'field' / f'questions-{name}.json').read_text(encoding='utf-8'))
        runs = {}
        for who in PROGRAMS:
            lines = (RUNS / f'{name}-{who}.jsonl').read_text(encoding='utf-8').splitlines()
            runs[who] = [json.loads(line) for line in lines if line.strip()]
            assert len(runs[who]) == len(specs), (name, who, len(runs[who]), len(specs))
        for number, spec in enumerate(specs):
            new, mid, old = (runs[who][number] for who in PROGRAMS)
            assert spec['question'] == new['question'] == mid['question'] == old['question'], (name, number)
            rows.append(dict(number=len(rows), collected=name, piece=spec['piece'], shelf=spec['shelf'],
                             student=spec['student'], students=spec.get('students', 'first'), new=new, mid=mid,
                             old=old, new_kind=kind_of(new), mid_kind=kind_of(mid), old_kind=kind_of(old)))
    return rows


def chosen(rows: list[dict]) -> tuple[list[dict], dict]:
    """Her answers, a draw of what Round 18's program answers otherwise, and a draw of what only Round 13 gives."""
    hers = [dict(number=row['number'], who='frozen', reply=row['new']) for row in rows if row['new_kind'] != 'stop']
    all_hers = len(hers)
    if all_hers > MOST_OF_HERS:
        random.Random(SEED_HERS).shuffle(hers)
        hers = sorted(hers[:MOST_OF_HERS], key=lambda item: item['number'])
    mids = [dict(number=row['number'], who='r18', reply=row['mid']) for row in rows
            if row['mid_kind'] != 'stop' and (row['new_kind'] == 'stop' or not same(row['new'], row['mid']))]
    all_mids = len(mids)
    if all_mids > MOST_MIDS:
        random.Random(SEED_MIDS).shuffle(mids)
        mids = sorted(mids[:MOST_MIDS], key=lambda item: item['number'])
    only_old = [dict(number=row['number'], who='r13', reply=row['old']) for row in rows
                if row['new_kind'] == 'stop' and row['mid_kind'] == 'stop' and row['old_kind'] != 'stop']
    all_old = len(only_old)
    random.Random(SEED_DECOYS).shuffle(only_old)
    decoys = only_old[:MOST_DECOYS]
    return hers + mids + decoys, dict(hers=all_hers, mids=all_mids, only_old=all_old)


def sheet(items: list[dict], seed: int) -> str:
    order = list(range(len(items)))
    random.Random(seed).shuffle(order)
    lines = ['# Round 19 answers, in a seeded order. Grade in the first column by the Round 11 rubric:',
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
    items, counts = chosen(rows)
    questions = len(rows)
    if step == 'sheets':
        GRADING.mkdir(exist_ok=True)
        for name, seed in ((f'{tag}-pass-a.tsv', SEED_A), (f'{tag}-pass-b.tsv', SEED_B)):
            out = GRADING / name
            if out.exists():
                raise SystemExit('refusing to overwrite a sheet that may hold grades')
            out.write_text(sheet(items, seed), encoding='utf-8', newline='\n')
        on_sheet = {who: sum(item['who'] == who for item in items) for who in PROGRAMS}
        print(f"{questions} questions; answers: the frozen program {counts['hers']}, Round 18's "
              f"{sum(row['mid_kind'] != 'stop' for row in rows)}, Round 13 {sum(row['old_kind'] != 'stop' for row in rows)}")
        print(f"on the sheet: {on_sheet['frozen']} of the frozen program's, {on_sheet['r18']} of the {counts['mids']} "
              f"that Round 18's gives and the frozen one does not, {on_sheet['r13']} of the {counts['only_old']} that "
              f"only Round 13 gives: {len(items)} answers to grade, twice")
        kinds = {}
        for row in rows:
            kinds[row['new_kind']] = kinds.get(row['new_kind'], 0) + 1
        print('what the frozen program answers with:', dict(sorted(kinds.items())))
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
    hers = [index for index, item in enumerate(items) if item['who'] == 'frozen']
    mids = [index for index, item in enumerate(items) if item['who'] == 'r18']
    decoys = [index for index, item in enumerate(items) if item['who'] == 'r13']
    right = sum(helpful[index] for index in hers)
    low, high = clopper_pearson(right, len(hers))
    share = right / len(hers)
    met = counts['hers'] >= 60 and share >= 0.90
    print(f"\nGate 4 on this set: {right} helpful of {len(hers)} graded answers ({100 * share:.1f}%, 95% interval "
          f"{100 * low:.0f} to {100 * high:.0f}%); she gives {counts['hers']} answers to {questions} questions; it asks "
          f"for 90% with at least 60 answers -> {'MET' if met else 'not met'}")
    wrong = (len(hers) - right) * counts['hers'] / len(hers)
    print(f'answers that do not help: about {wrong:.0f} in {questions} questions ({100 * wrong / questions:.1f} in a '
          f'hundred)')
    # Round 18's program: what it shares with the frozen one (graded there when on the sheet) and what only it
    # gives, of which a draw is graded when there are more than MOST_MIDS.
    graded_of_hers = {items[index]['number']: helpful[index] for index in hers}
    mid_total = sum(row['mid_kind'] != 'stop' for row in rows)
    shared = [row for row in rows if row['mid_kind'] != 'stop' and row['new_kind'] != 'stop' and same(row['new'], row['mid'])]
    shared_graded = [row for row in shared if row['number'] in graded_of_hers]
    mid_right = sum(graded_of_hers[row['number']] for row in shared_graded) + sum(helpful[index] for index in mids)
    mid_graded = len(shared_graded) + len(mids)
    if mid_graded:
        low_m, high_m = clopper_pearson(mid_right, mid_graded)
        print(f"Round 18's program on the same questions: {mid_total} answers, {mid_graded} graded, {mid_right} helpful "
              f"({100 * mid_right / mid_graded:.1f}%, 95% interval {100 * low_m:.0f} to {100 * high_m:.0f}%); it gives "
              f"{counts['mids']} answers that the frozen program does not give so, and of {len(mids)} of those graded "
              f"{sum(helpful[index] for index in mids)} helped")
    # The notes this round wrote or changed, among her graded answers.
    def note_of(index: int) -> str:
        voice = items[index]['reply']['voice'] or ''
        return voice[4:] if voice.startswith('ask/') else ''

    groups = dict(new=set(CHANGED['new']), said_or_shown_changed=set(CHANGED['said_or_shown_changed']),
                  gained_declared_questions=set(CHANGED['gained_declared_questions']) - set(CHANGED['new']))
    by_group = {}
    for name, ids in groups.items():
        mine = [index for index in hers if note_of(index) in ids]
        by_group[name] = [len(mine), sum(helpful[index] for index in mine)]
    touched = set().union(*groups.values())
    rest = [index for index in hers if note_of(index) not in touched]
    by_group['other_replies'] = [len(rest), sum(helpful[index] for index in rest)]
    print('her graded answers by what this round did to the note (helpful of graded): '
          + '; '.join(f'{name} {good} of {total}' for name, (total, good) in by_group.items()))
    old_answers = sum(row['old_kind'] != 'stop' for row in rows)
    decoy_right = sum(helpful[index] for index in decoys)
    if decoys:
        low_d, high_d = clopper_pearson(decoy_right, len(decoys))
        print(f"Round 13 gives {old_answers} answers; {counts['only_old']} of them neither later program gives, and of "
              f"a sample of {len(decoys)} of those {decoy_right} would have helped ({100 * decoy_right / len(decoys):.0f}%, "
              f"95% interval {100 * low_d:.0f} to {100 * high_d:.0f}%)")
    print('\nby shelf, by student and by what she answered with (helpful of graded):')
    table = {}
    for index in hers:
        row = by_number[items[index]['number']]
        for key in (f"shelf {row['shelf']}", f"students {row['students']} {row['student']}",
                    f"list of students: {row['students']}", f"kind {row['new_kind']}"):
            cell = table.setdefault(key, [0, 0])
            cell[0] += 1
            cell[1] += helpful[index]
    for key, (total, good) in sorted(table.items()):
        print(f'    {key:52s} {good:3d} of {total:3d}')
    stopped = [row for row in rows if row['new_kind'] == 'stop']
    offered = sum(1 for row in stopped if row['new']['related'])
    print(f'\nshe stops on {len(stopped)} of {questions} ({100 * len(stopped) / questions:.1f}%); {offered} stops offer '
          f'something to press')
    out = dict(questions=questions, collected=names,
               frozen=dict(answers=counts['hers'], graded=len(hers), helpful=right),
               gate=dict(met=met, share=round(share, 4), interval_95=[round(low, 4), round(high, 4)]),
               round18=dict(answers=mid_total, graded=mid_graded, helpful=mid_right, not_given_so_now=counts['mids'],
                            of_those_graded=len(mids), of_those_helpful=sum(helpful[index] for index in mids)),
               by_what_this_round_did=by_group,
               round13=dict(answers=old_answers, only_its=counts['only_old'], sample=len(decoys),
                            sample_helpful=decoy_right),
               passes=dict(same_grade=agree, same_side=same_side, graded=len(items)), by=table,
               stops=len(stopped), stops_that_offer=offered)
    (HERE / 'result.json').write_text(json.dumps(out, indent=1) + '\n', encoding='utf-8', newline='\n')


if __name__ == '__main__':
    main()
