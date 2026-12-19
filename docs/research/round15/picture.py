"""Round 15: the picture of the round (docs/pictures/lia-round15.png).

Left: of the development questions that were sampled as the sealed ones were, how many a note answers, how many of
those the encoder and the router find, and how many answers the checker keeps at its bar. Right: the two sides of
the bar: the share of kept development answers that help (out of fold), and the share of the 146 questions in
students' own words that the checker would still let through.

Needs matplotlib and numpy:  PYTHON picture.py v2-fold0+v2-fold12+v2-fold34 2.0
"""
from __future__ import annotations

import json
from pathlib import Path
import sys
import tomllib

import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt
import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
ROUND14 = HERE.parent / 'round14'
STOP_TITLES = {'I have no note on that yet', 'One detail first', 'ADC conversion', 'Check the board'}
INK, PAPER, EMBER, MUTED, GOOD = '#18181b', '#fafafa', '#ff6b2c', '#a1a1aa', '#0f766e'


def main() -> None:
    names, bar = sys.argv[1], float(sys.argv[2])
    known = set()
    for path in (ROOT / 'crates' / 'liyab-core' / 'answers').glob('*.toml'):
        known |= {note['id'] for note in tomllib.loads(path.read_text(encoding='utf-8'))['note']}
    specs = json.loads((ROUND14 / 'dev-questions.json').read_text(encoding='utf-8'))
    runs = [json.loads(line) for line in (ROUND14 / 'dev-run-r13sense.jsonl').read_text(encoding='utf-8').splitlines() if line.strip()]
    scores = []
    for name in names.split('+'):
        scores += json.loads((HERE / 'scores' / f'{name}.json').read_text(encoding='utf-8'))
    router_score = {(row['question'], row['note']): row for row in scores if row['router']}
    scored_questions = {row['question'] for row in scores}

    funnel = dict(asked=0, answerable=0, three=0, nearest=0, router=0, kept=0, kept_right=0, scored=0)
    for spec, run in zip(specs, runs):
        if not spec['source'].startswith('round14'):
            continue
        question = spec['question'].replace('\n', ' ').strip()
        keys = [key for key in spec['keys'] if key in known]
        near = [owner for owner, _ in run.get('sense', []) if owner in known]
        voice = run['voice'] or ''
        router = voice[4:] if voice.startswith('ask/') and voice[4:] in known and not run['unknown'] else None
        funnel['asked'] += 1
        funnel['answerable'] += bool(keys)
        funnel['three'] += bool(set(near[:3]) & set(keys))
        funnel['nearest'] += bool(near[:1] and near[0] in keys)
        funnel['router'] += bool(router and router in keys)
        funnel['scored'] += question in scored_questions
        row = router_score.get((question, router))
        if row and row['score'] >= bar:
            funnel['kept'] += 1
            funnel['kept_right'] += row['label'] == 1.0

    students = {(pair['question'], pair['note']) for pair in json.loads((ROUND14 / 'probe-pairs.json').read_text(encoding='utf-8'))['pairs']
                if pair['kind'] == 'students-words'}
    logged = {}
    for line in (HERE / 'runs' / 'tests-all.jsonl').read_text(encoding='utf-8').splitlines():
        if line.strip():
            row = json.loads(line)
            logged[(row['question'], row['note'])] = row['check']
    lowered = {(question.lower(), note): value for (question, note), value in logged.items()}
    in_scope = np.array([lowered[(question.lower(), note)] for question, note in students if (question.lower(), note) in lowered])
    router_rows = sorted((row for row in scores if row['router']), key=lambda row: -row['score'])
    bars = np.linspace(-3, 6, 91)
    share_right, answers, students_kept = [], [], []
    for value in bars:
        kept = [row for row in router_rows if row['score'] >= value]
        answers.append(len(kept))
        share_right.append(100 * sum(row['label'] == 1.0 for row in kept) / len(kept) if len(kept) >= 5 else np.nan)
        students_kept.append(100 * float(np.mean(in_scope >= value)))

    plt.rcParams.update({'font.family': 'DejaVu Sans', 'font.size': 11})
    figure, (left, right) = plt.subplots(1, 2, figsize=(13.5, 5.6), facecolor=PAPER, gridspec_kw=dict(width_ratios=[1.05, 1]))
    steps = [
        ('questions sampled as the sealed ones were', funnel['asked'], MUTED),
        ('a note answers the question', funnel['answerable'], MUTED),
        ('that note is among the three the encoder finds nearest', funnel['three'], MUTED),
        ('it is the nearest', funnel['nearest'], MUTED),
        ("it is the note the router gives", funnel['router'], INK),
        (f"answers the checker keeps at its bar ({funnel['kept_right']} of them right)", funnel['kept'], EMBER),
    ]
    for place, (label, count, colour) in enumerate(steps):
        y = len(steps) - 1 - place
        left.barh(y, count, color=colour, height=0.62)
        left.text(count + 2.5, y, f'{count}', va='center', ha='left', fontsize=13, fontweight='bold', color=INK)
        left.text(0, y + 0.44, label, va='bottom', ha='left', fontsize=10.5, color=INK)
    left.set_xlim(0, funnel['asked'] * 1.12)
    left.set_ylim(-0.6, len(steps) - 0.05)
    left.axis('off')
    left.set_title('Where the answers are lost', loc='left', fontsize=14, fontweight='bold', color=INK, pad=14)
    left.text(0, -0.55, f"Development questions of Round 14 ({funnel['scored']} of {funnel['asked']} scored by a checker that had not seen them).",
              fontsize=9, color='#52525b', va='top')

    right.set_facecolor(PAPER)
    right.plot(bars, share_right, color=EMBER, linewidth=2.6, label='kept field answers that help (out of fold)')
    right.plot(bars, students_kept, color=GOOD, linewidth=2.6, label="students' questions the checker lets through")
    right.axhline(90, color=INK, linewidth=1, linestyle=(0, (4, 4)))
    right.text(-2.9, 91.5, 'the gate: 90%', fontsize=9.5, color=INK)
    right.axvline(bar, color=MUTED, linewidth=1, linestyle=(0, (2, 3)))
    right.set_xlabel("the checker's bar (a note stands when its number is at least this)")
    right.set_ylabel('percent')
    right.set_ylim(40, 101)
    right.set_xlim(-3, 6)
    for side in ('top', 'right'):
        right.spines[side].set_visible(False)
    right.legend(frameon=False, loc='lower left', fontsize=10)
    right.set_title('One bar cannot serve both sides', loc='left', fontsize=14, fontweight='bold', color=INK, pad=14)
    figure.tight_layout(w_pad=3)
    out = ROOT / 'docs' / 'pictures' / 'lia-round15.png'
    figure.savefig(out, dpi=150, facecolor=PAPER)
    print(json.dumps(dict(funnel=funnel, students_in_log=int(len(in_scope)), out=str(out),
                          students_kept_at_bar=float(np.mean(in_scope >= bar))), indent=1))


if __name__ == '__main__':
    main()
