"""The 600 questions that stand for the most others. Python 3.11+, standard library only.

Study 32 asked language models for the questions of students: 116,354 different ones, though many are one wish
in other words. A greedy cover of their meanings (cosine above 0.84) leaves 600 that stand for 21,581 of them.
They are short and bare ("how to delay", "what baud rate"), and the first thing a beginner types. The developer
read all of her replies to them and wrote down which note answers each (docs/research/33-who-teaches-the-teacher.md).

This is a guard, not a measure: the questions were open while notes were written for them. It says that no later
change lost one of them. A reply is
- right: she says a note, or answers by a rule, that is accepted for the question;
- offered: she asks back, and one of the notes she offers is accepted;
- stopped: she says that it is not hers or that she has no note, where the file accepts that;
- lost: anything else. One of these fails the verification.
Never execute arbitrary text.
"""
from __future__ import annotations

from collections import Counter
import tomllib

import lia_round9 as round9
import lia_study as study
from lia_study import require

C3 = study.C3
COMMON_FILE = 'common-600.tsv'
COMMON_SHA = '81b306a17271cb38f53effdcb51fbf38f32a99abf205a71ef42ee9a9839f89da'
COMMON_TOTAL = 600
KEPT = ('right', 'offered', 'stopped')
# What she says when she is not sure: these stand over what she offers.
UNSURE = ('which-one', 'in-a-lesson', 'the-lessons', 'unknown', 'nothing-near', 'not-said')
# At least so many are answered at once: a change that turns answers into questions back shows here.
RIGHT_FLOOR = 560


def common_rows(core):
    """How many questions it stands for, the question, and what is accepted: notes, `rule:` and `stop`."""
    rows = round9._pinned(core, COMMON_FILE, COMMON_SHA)
    require(len(rows) == COMMON_TOTAL and all(len(row) == 3 and row[0].isdigit() for row in rows),
            'incomplete set of common questions')
    require(len({row[1].lower() for row in rows}) == len(rows), 'repeated common question')
    return [(int(count), question, accepted.split(',')) for count, question, accepted in rows]


def titles(core):
    """The notes by their titles: what she offers when she asks back is shown by its title."""
    found = {}
    for path in sorted((core / 'answers').glob('*.toml')):
        for note in tomllib.loads(path.read_text(encoding='utf-8')).get('note', []):
            found[note['title']] = note['id']
    return found


def grade(accepted, answer, by_title):
    voice = (answer.get('voice') or '').removeprefix('ask/')
    if voice and any(voice == one or (one.startswith('rule:') and voice.startswith(one[5:])) for one in accepted):
        return 'right'
    offered = {by_title.get(pair[0]) for pair in answer.get('related') or []}
    if voice in UNSURE and offered & set(accepted):
        return 'offered'
    if voice in ('unknown', 'nothing-near') and 'stop' in accepted:
        return 'stopped'
    return 'lost'


def evaluate(ask, core):
    return [dict(question=question, answer=ask(C3, [question])) for _, question, _ in common_rows(core)]


def score(core, records):
    rows = common_rows(core)
    require([record['question'] for record in records] == [question for _, question, _ in rows],
            'the common questions changed')
    by_title = titles(core)
    grades = [grade(accepted, record['answer'], by_title) for (_, _, accepted), record in zip(rows, records)]
    weight = Counter()
    for (count, _, _), given in zip(rows, grades):
        weight[given] += count
    return dict(total=len(rows), counts=dict(Counter(grades)), stands_for=dict(weight),
                lost=[question for (_, question, _), given in zip(rows, grades) if given == 'lost'])


def engineering(summary):
    failed = []
    if summary.get('total') != COMMON_TOTAL:
        failed.append('common questions missing')
    if summary.get('lost') != []:
        failed.append('lost: ' + ', '.join(summary.get('lost', ['?'])[:12]))
    if summary.get('counts', {}).get('right', 0) < RIGHT_FLOOR:
        failed.append(f"only {summary.get('counts', {}).get('right', 0)} answered at once, {RIGHT_FLOOR} wanted")
    return failed


def release_reasons(summary):
    return ['A common question is lost: ' + reason for reason in engineering(summary)]


def line(summary):
    if not summary:
        return ''
    counts = summary['counts']
    return (f"Common questions: {counts.get('right', 0)} of {summary['total']} answered at once, "
            f"{counts.get('offered', 0)} offered, {counts.get('stopped', 0)} stopped, {len(summary['lost'])} lost. ")
