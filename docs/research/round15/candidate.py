"""Round 15, development only: what would a whole candidate answer, and how many of its answers help?

evaluate.py looks at the router's notes alone. Gate 4 counts every answer Lia gives, so this puts her whole reply
together for each development question whose fold is scored, as addendum 1 of the guide says:
  - Round 13's reply (round14/dev-run-r13sense.jsonl) is a stop (no note, a question back, the wrong board), a
    note, or something else: a step of a lesson, the card of a crate, a program of the coach, a word about the
    open board and sketch, what an error code means;
  - a note is kept when the checker's out-of-fold score for it is at least the bar;
  - variant A: a step and a card are not given; the rest stays as Round 14's gentle rule leaves it
    (round14/dev-run-v060.jsonl);
  - variant B (with --replies NAME, made by score_replies.py): a step, a card and a program of the coach are kept
    under the same bar, by the score of their own title and words.
A kept reply is right when its note is in the question's key or the same reply was graded helpful before, wrong
when it was graded off-target or misleading, or a note outside the key. A reply that is not a note and was never
graded counts as wrong until it is read: --to-grade FILE writes those, without scores and in a seeded order, and
--grades FILE reads the grades back (a line each: helpful or not, a tab, the voice, a tab, the question).
The bar is the lowest one for which the share is at least 0.90 at every bar from it upward that gives at least ten
answers.

    venv/Scripts/python.exe candidate.py v2-fold0+v2-fold12+v2-fold34 [--replies v2-replies] [--list BAR]
                                         [--only round14 | --without round14]
--only PREFIX counts the questions whose source begins with PREFIX alone (round14: those sampled as the sealed
questions were), --without PREFIX the others; neither writes candidate-a.json or candidate-b.json.
"""
from __future__ import annotations

import json
from math import comb
from pathlib import Path
import random
import sys

from evaluate import load
import score_replies
import train_checker as tc

HERE = Path(__file__).resolve().parent
ROUND14 = HERE.parent / 'round14'
ENOUGH = 10
SHARE = 0.90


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


def gentle() -> dict:
    lines = (ROUND14 / 'dev-run-v060.jsonl').read_text(encoding='utf-8').splitlines()
    return {row['question']: row for row in (json.loads(line) for line in lines if line.strip())}


def main() -> None:
    names = [word for word in sys.argv[1:] if not word.startswith('--')]
    option = {word: sys.argv[index + 1] for index, word in enumerate(sys.argv)
              if word.startswith('--') and index + 1 < len(sys.argv)}
    names = [name for name in names if name not in option.values()]
    rows = load(names[0])
    scored = {(row['question'], row['note']): row['score'] for row in rows if row['router']}
    in_folds = {row['question'] for row in rows
                if row['source'].startswith(option.get('--only', ''))
                and not ('--without' in option and row['source'].startswith(option['--without']))}
    extra = {}
    if '--replies' in option:
        extra = {(row['question'], row['voice']): row['score'] for row in load(option['--replies'])}
    known = tc.notes()
    judged = {}
    for row in json.loads((ROUND14 / 'judge-data.json').read_text(encoding='utf-8'))['rows']:
        judged.setdefault(row['question'].strip(), {})[row.get('voice') or ''] = bool(row['helpful'])
    read = {}
    if '--grades' in option:
        for line in Path(option['--grades']).read_text(encoding='utf-8').splitlines():
            if line.strip() and not line.startswith('#'):
                grade, voice, question = line.split('\t', 2)
                read[(question.strip(), voice.strip())] = grade.strip() == 'helpful'
    kept_gently = gentle()
    replies = []
    for reply in score_replies.replies(known):
        if reply['question'] not in in_folds:
            continue
        kind, voice, question = reply['kind'], reply['voice'], reply['question']
        note = voice[4:] if kind == 'note' else None
        graded = judged.get(reply['raw_question'].strip(), {}).get(voice)
        if graded is None:
            graded = read.get((question, voice))
        if note and note in reply['keys']:
            grade = 'right'
        elif graded is not None:
            grade = 'right' if graded else 'wrong'
        else:
            grade = 'wrong' if note else 'unread'
        one = dict(reply, note=note, grade=grade)
        if kind == 'stop':
            one['kept'] = False
        elif kind == 'note':
            one['score'] = scored[(question, note)]
        elif kind in ('step', 'crate', 'coach') and extra:
            one['score'] = extra[(question, voice)]
        elif kind in ('step', 'crate'):
            one['kept'] = False
        else:
            # A program of the coach in variant A, a word about what is open, an error code: as Round 14 leaves it.
            after = kept_gently[question]
            one['kept'] = not after['unknown'] and (after['voice'] or '') == voice
        replies.append(one)

    variant = 'B, everything she states' if extra else 'A, notes only'
    answers = [reply for reply in replies if reply['kind'] != 'stop']
    by_kind = {}
    for reply in answers:
        by_kind.setdefault(reply['kind'], []).append(reply)
    print(f"variant {variant}; {len(in_folds)} development questions scored out of fold")
    print(f"Round 13 as it is: {len(answers)} answers, {sum(r['grade'] == 'right' for r in answers)} right "
          f"({100 * sum(r['grade'] == 'right' for r in answers) / max(1, len(answers)):.0f}%); "
          f"{sum(r['kind'] == 'stop' and not r['title'].startswith('I have no note') for r in replies)} questions back")
    for kind, group in sorted(by_kind.items()):
        print(f"   {kind:6s} {len(group):3d} answers, {sum(r['grade'] == 'right' for r in group):3d} right, "
              f"{sum(r['grade'] == 'unread' for r in group):2d} never graded")
    always = [reply for reply in answers if reply.get('kept')]
    print(f"kept whatever the bar: {len(always)} ({sum(r['grade'] == 'right' for r in always)} right, "
          f"{sum(r['grade'] == 'unread' for r in always)} never graded)")

    def kept_at(bar: float) -> list[dict]:
        return [reply for reply in answers if reply.get('kept') or (reply.get('score') is not None and reply['score'] >= bar)]

    bars = sorted({reply['score'] for reply in answers if reply.get('score') is not None}, reverse=True)
    table = []
    for bar in bars:
        kept = kept_at(bar)
        right = sum(reply['grade'] == 'right' for reply in kept)
        table.append(dict(bar=bar, answers=len(kept), right=right, unread=sum(r['grade'] == 'unread' for r in kept),
                          share=right / len(kept), interval=clopper_pearson(right, len(kept))))
    print('     bar   answers  right  never graded   share     95% interval')
    for line in table:
        if line['answers'] <= 60 or line['answers'] % 10 == 0:
            print(f"  {line['bar']:7.3f}   {line['answers']:4d}    {line['right']:4d}      {line['unread']:3d}        "
                  f"{100 * line['share']:5.1f}%    {100 * line['interval'][0]:.0f} to {100 * line['interval'][1]:.0f}%")
    chosen = None
    for line in table:  # from the highest bar down
        if line['answers'] < ENOUGH:
            continue
        if line['share'] < SHARE:
            break
        chosen = line
    if chosen:
        print(f"the bar by the rule of addendum 1: {chosen['bar']:.3f}: {chosen['right']} right of {chosen['answers']} answers "
              f"({100 * chosen['share']:.1f}%, 95% interval {100 * chosen['interval'][0]:.0f} to {100 * chosen['interval'][1]:.0f}%), "
              f"{100 * chosen['answers'] / len(in_folds):.1f}% of the questions answered")
    else:
        print(f'no bar: the share is under {SHARE:.0%} at the highest bar that gives {ENOUGH} answers, or fewer than {ENOUGH} answers are given')
    if '--list' in option:
        listed = float(option['--list'])
        print(f'\nreplies kept at bar {listed}:')
        for reply in sorted(kept_at(listed), key=lambda r: -(r['score'] if r.get('score') is not None else 99)):
            score = f"{reply['score']:6.2f}" if reply.get('score') is not None else '  kept'
            print(f"  {score} {reply['grade']:6s} {reply['kind']:5s} {reply['voice']:30s} {reply['question'][:95]}")
    if '--to-grade' in option:
        unread = [reply for reply in answers if reply['grade'] == 'unread']
        random.Random(1520).shuffle(unread)
        lines = ['# helpful or not, a tab, the voice, a tab, the question. Read with the Round 11 rubric; no scores here.']
        for reply in unread:
            lines.append(f"?\t{reply['voice']}\t{reply['question']}")
            lines.append(f"#   {reply['title']}: {reply['text'][:400]}")
        Path(option['--to-grade']).write_text('\n'.join(lines) + '\n', encoding='utf-8')
        print(f"{len(unread)} replies never graded written to {option['--to-grade']}")
    if '--only' in option or '--without' in option:
        return
    (HERE / ('candidate-b.json' if extra else 'candidate-a.json')).write_text(
        json.dumps(dict(variant=variant, scores=names[0], replies=option.get('--replies'), questions=len(in_folds),
                        chosen=chosen, table=table), indent=1), encoding='utf-8')


if __name__ == '__main__':
    main()
