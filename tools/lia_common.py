"""The 600 questions that stand for the most others, 300 about Liyab itself, and second questions. Python 3.11+, standard library only.

Study 32 asked language models for the questions of students: 116,354 different ones, though many are one wish
in other words. A greedy cover of their meanings (cosine above 0.84) leaves 600 that stand for 21,581 of them.
They are short and bare ("how to delay", "what baud rate"), and the first thing a beginner types. The developer
read all of her replies to them and wrote down which note answers each (docs/research/33-who-teaches-the-teacher.md).

Nobody outside asks about Liyab, so those hold no question about the program. 300 of them were written, and stand in a
file of their own (docs/research/36-what-nobody-outside-asks.md).

And nobody asks one question alone. A third file has pairs: a question, and one that goes on from it and mostly names
nothing ("how do i use a servo", "it shakes"). Only the second answer is graded (docs/research/37-a-question-goes-on.md).

This is a guard, not a measure: the questions were open while notes were written for them. It says that no later
change lost one of them. A reply is
- right: she says a note, an answer out of the bank, or answers by a rule, that is accepted for the question;
- offered: she asks back or guesses, and one of the notes she offers is accepted;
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
COMMON_SHA = 'ea5cf11653dcd30a546e0d3195bfdaa59f200ae58fd55aeabfdffc46527767b1'
OFTEN = 600
ABOUT_FILE = 'about-liyab.tsv'
ABOUT_SHA = 'c958ef948f04ae3a60b37e71dc8935d050c8968f6bf8333694983bd435047cc5'
ABOUT = 300
TALKS_FILE = 'talks.tsv'
TALKS_SHA = '77b8687b45f54d232544985ada6f0788b0c3f904bbd89d06e21d9bd69ae8f46f'
TALKS = 576
COMMON_TOTAL = OFTEN + ABOUT + TALKS
# The files as they are, for the evidence.
SETS = COMMON_SHA + '+' + ABOUT_SHA + '+' + TALKS_SHA
KEPT = ('right', 'offered', 'stopped')
# What she says when she is not sure: these stand over what she offers.
UNSURE = ('which-one', 'in-a-lesson', 'the-lessons', 'unknown', 'nothing-near', 'not-said')
# At least so many are answered at once: a change that turns answers into questions back shows here.
RIGHT_FLOOR = 560
ABOUT_FLOOR = 240
TALKS_FLOOR = 546


def common_rows(core):
    """How many questions it stands for, the question, and what is accepted: notes, `rule:`, `bank:` with a title, and `stop`.

    A pair is one row, with a tab between the two questions."""
    rows = round9._pinned(core, COMMON_FILE, COMMON_SHA)
    require(len(rows) == OFTEN and all(len(row) == 3 and row[0].isdigit() for row in rows),
            'incomplete set of common questions')
    about = round9._pinned(core, ABOUT_FILE, ABOUT_SHA)
    require(len(about) == ABOUT and all(len(row) == 3 for row in about), 'incomplete set of questions about Liyab')
    talks = round9._pinned(core, TALKS_FILE, TALKS_SHA)
    require(len(talks) == TALKS and all(len(row) == 3 and all(row) for row in talks), 'incomplete set of second questions')
    for some in (rows, about):
        require(len({row[1].lower() for row in some}) == len(some), 'repeated common question')
    require(len({(first.lower(), then.lower()) for first, then, _ in talks}) == len(talks), 'repeated pair of questions')
    return ([(int(count), question, accepted.split(',')) for count, question, accepted in rows]
            + [(1, question, accepted.split(',')) for _, question, accepted in about]
            + [(1, first + '\t' + then, accepted.split(',')) for first, then, accepted in talks])


def titles(core):
    """The notes by their titles: what she offers when she asks back is shown by its title."""
    found = {}
    for path in sorted((core / 'answers').glob('*.toml')):
        for note in tomllib.loads(path.read_text(encoding='utf-8')).get('note', []):
            found[note['title']] = note['id']
    return found


def bank_titles(core):
    """The titles of the bank. Many of its answers share one spoken line, so the guard knows them by their titles."""
    lines = (core / 'answers' / 'known.tsv').read_text(encoding='utf-8').splitlines()
    return {line.split('\t', 1)[0] for line in lines if line and not line.startswith('#')}


def grade(accepted, answer, by_title):
    voice = (answer.get('voice') or '').removeprefix('ask/')
    if voice and any(voice == one or (one.startswith('rule:') and voice.startswith(one[5:])) for one in accepted):
        return 'right'
    if voice.startswith('known-') and 'bank:' + answer.get('title', '') in accepted:
        return 'right'
    offered = {by_title.get(pair[0]) for pair in answer.get('related') or []}
    if (voice in UNSURE or answer.get('guess')) and offered & set(accepted):
        return 'offered'
    if voice in ('unknown', 'nothing-near') and 'stop' in accepted:
        return 'stopped'
    return 'lost'


def evaluate(ask, core):
    return [dict(question=question, answer=ask(C3, question.split('\t'))) for _, question, _ in common_rows(core)]


def score(core, records):
    rows = common_rows(core)
    require([record['question'] for record in records] == [question for _, question, _ in rows],
            'the common questions changed')
    by_title = titles(core)
    grades = [grade(accepted, record['answer'], by_title) for (_, _, accepted), record in zip(rows, records)]
    weight = Counter()
    for (count, _, _), given in zip(rows, grades):
        weight[given] += count
    second = OFTEN + ABOUT
    return dict(total=len(rows), counts=dict(Counter(grades[:OFTEN])), about=dict(Counter(grades[OFTEN:second])),
                talks=dict(Counter(grades[second:])), stands_for=dict(weight),
                lost=[question for (_, question, _), given in zip(rows, grades) if given == 'lost'])


def engineering(summary):
    failed = []
    if summary.get('total') != COMMON_TOTAL:
        failed.append('common questions missing')
    if summary.get('lost') != []:
        failed.append('lost: ' + ', '.join(summary.get('lost', ['?'])[:12]))
    if summary.get('counts', {}).get('right', 0) < RIGHT_FLOOR:
        failed.append(f"only {summary.get('counts', {}).get('right', 0)} answered at once, {RIGHT_FLOOR} wanted")
    if summary.get('about', {}).get('right', 0) < ABOUT_FLOOR:
        failed.append(f"only {summary.get('about', {}).get('right', 0)} about Liyab answered at once, {ABOUT_FLOOR} wanted")
    if summary.get('talks', {}).get('right', 0) < TALKS_FLOOR:
        failed.append(f"only {summary.get('talks', {}).get('right', 0)} second questions answered at once, {TALKS_FLOOR} wanted")
    return failed


def release_reasons(summary):
    return ['A common question is lost: ' + reason for reason in engineering(summary)]


def line(summary):
    if not summary:
        return ''
    parts = []
    for name, total, counts in (('Common questions', OFTEN, summary['counts']), ('About Liyab', ABOUT, summary['about']),
                                ('Second questions', TALKS, summary['talks'])):
        parts.append(f"{name}: {counts.get('right', 0)} of {total} answered at once, {counts.get('offered', 0)} offered, "
                     f"{counts.get('stopped', 0)} stopped. ")
    return ''.join(parts) + f"{len(summary['lost'])} lost. "
