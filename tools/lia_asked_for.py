"""Who asks for a program gets one: the requests of Round 30, asked again in each verification. Python 3.11+, standard library only.

The owner asked Lia for the code of an OLED and of a servo "using the Liyab library" and did not get what he wanted, and no
list of the rounds before had such a request in it (docs/research/44-what-was-asked-for-and-what-she-gave.md). The file has
six kinds of them:
- part: one part, by each of its names, in one of 24 ways to ask;
- pair: two parts in one program ("code for potentiometer with oled using the liyab library");
- second: the part is asked for behind another question, with a tab between the two;
- details: "servo to 90 when the button is pressed and back to 0 when it is released";
- forum: titles that people wrote in forums;
- table: some of the combinations that lia_tables.py asks of the rules alone, asked of the whole of her.

Behind each request stand patterns, and each of them has to be found in the lines she gives. That is a coarse grade. It
cannot say that a program does what was asked: for that each was read once, by the developer. It shows when one is lost,
and one that is lost fails the verification. Never execute arbitrary text.
"""
from __future__ import annotations

from collections import Counter
import re

import lia_round9 as round9
import lia_study as study
from lia_study import require

C3 = study.C3
FILE = 'asked-for.tsv'
SHA = '1dd366b93d160bd8580f6e7e3fb1056430df4f4d19c45de8ea5b00a1d785122e'
KINDS = {'part': 111, 'pair': 80, 'second': 56, 'details': 185, 'forum': 128, 'table': 144}
TOTAL = sum(KINDS.values())
BETWEEN = ' && '


def rows(core):
    """The kind, the request (a tab stands between two turns), and the patterns its program has to have."""
    found = round9._pinned(core, FILE, SHA)
    require(all(len(row) == 4 and row[2] and row[3] for row in found), 'incomplete set of requests for a program')
    require(dict(Counter(row[0] for row in found)) == KINDS, 'requests for a program are missing')
    asked = [(kind, (first + '\t' + then) if first else then, patterns.split(BETWEEN))
             for kind, first, then, patterns in found]
    require(len({(kind, question.lower()) for kind, question, _ in asked}) == len(asked), 'repeated request for a program')
    return asked


def has_all(patterns, answer):
    lines = answer.get('code') or ''
    return bool(lines) and all(re.search(pattern, lines) for pattern in patterns)


def evaluate(ask, core):
    return [dict(question=question, answer=ask(C3, question.split('\t'))) for _, question, _ in rows(core)]


def score(core, records):
    asked = rows(core)
    require([record['question'] for record in records] == [question for _, question, _ in asked],
            'the requests for a program changed')
    got, lost = Counter(), []
    for (kind, question, patterns), record in zip(asked, records):
        if has_all(patterns, record['answer']):
            got[kind] += 1
        else:
            lost.append(question)
    return dict(total=len(asked), got=dict(got), lost=lost)


def engineering(summary):
    failed = []
    if summary.get('total') != TOTAL:
        failed.append('requests missing')
    if summary.get('lost') != []:
        failed.append('no fitting program: ' + ', '.join(summary.get('lost', ['?'])[:12]))
    return failed


def release_reasons(summary):
    return ['A request for a program is lost: ' + reason for reason in engineering(summary)]


def line(summary):
    if not summary:
        return ''
    return f"Requests for a program: {sum(summary['got'].values())} of {summary['total']} got a fitting one. "
