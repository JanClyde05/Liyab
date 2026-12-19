"""Round 15, development only: the checker's score for what Lia says when it is not a note.

Addendum 1, variant B: a step of a lesson, the card of a crate and a program of the coach are given under the same
bar as a note, each checked against its own title and words. This scores those replies of Round 13
(round14/dev-run-r13sense.jsonl) to the development questions, each by the kept checker of the run that held its
question out, and writes scores/OUT.json: question, voice, kind, title, fold, score.

    venv/Scripts/python.exe score_replies.py v2-replies v2-fold0 v2-fold12 v2-fold34
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

import torch
from safetensors.torch import load_file
from tokenizers import Tokenizer

import train_checker as tc

HERE = Path(__file__).resolve().parent
ROUND14 = HERE.parent / 'round14'
# The titles of an honest stop (tools/lia_round10.py): no note, one detail first, an ADC detail first, wrong board.
STOP_TITLES = frozenset({'I have no note on that yet', 'One detail first', 'ADC conversion', 'Check the board'})


def kind_of(reply: dict, known: dict) -> str:
    """What a reply is: a stop, a note, or one of the things that are not notes."""
    voice = reply['voice'] or ''
    if reply['unknown'] or reply['title'] in STOP_TITLES:
        return 'stop'
    if voice.startswith('ask/') and voice[4:] in known:
        return 'note'
    if voice.startswith('ask/crate-'):
        return 'crate'
    if voice.startswith('ask/coach-') or not voice:
        return 'coach'
    if voice.startswith('ask/code-'):
        return 'code'
    if voice.startswith('ask/'):
        return 'open'  # about the board and the sketch that are open
    return 'step'  # LESSON/NUMBER


def replies(known: dict) -> list[dict]:
    specs = json.loads((ROUND14 / 'dev-questions.json').read_text(encoding='utf-8'))
    lines = (ROUND14 / 'dev-run-r13sense.jsonl').read_text(encoding='utf-8').splitlines()
    found = []
    for spec, reply in zip(specs, [json.loads(line) for line in lines if line.strip()]):
        question = spec['question'].replace('\n', ' ').strip()
        assert question == reply['question']
        found.append(dict(question=question, raw_question=spec['question'], voice=reply['voice'] or '',
                          title=reply['title'], text=reply['text'], kind=kind_of(reply, known),
                          fold=tc.fold_of(question), source=spec['source'], keys=spec['keys']))
    return found


def main() -> None:
    out, runs = sys.argv[1], sys.argv[2:]
    threads_file = HERE / 'threads.txt'
    torch.set_num_threads(int(threads_file.read_text(encoding='utf-8').split()[0]) if threads_file.exists() else 2)
    known = tc.notes()
    tokenizer = Tokenizer.from_file(str(tc.BASE / 'tokenizer.json'))
    tokenizer.enable_truncation(max_length=tc.MAX_LEN, strategy='longest_first')
    tokenizer.no_padding()
    wanted = [reply for reply in replies(known) if reply['kind'] in ('step', 'crate', 'coach')]
    rows = []
    for run in runs:
        folds = {int(digit) for digit in run.rsplit('fold', 1)[1]}
        mine = [reply for reply in wanted if reply['fold'] in folds]
        model = tc.Checker()
        stored = load_file(str(HERE / 'checker' / f'{run}.safetensors'))
        model.load_state_dict({key: stored[tc.hub_name(key)] for key in model.state_dict()})
        model.eval()
        encoded = tokenizer.encode_batch([(reply['question'], f"{reply['title']}. {reply['text']}") for reply in mine])
        with torch.no_grad():
            for reply, one in zip(mine, encoded):
                ids = torch.tensor([one.ids])
                kinds = torch.tensor([one.type_ids])
                score = float(model(ids, kinds, torch.ones_like(ids))[0])
                rows.append(dict(question=reply['question'], voice=reply['voice'], kind=reply['kind'],
                                 title=reply['title'], fold=reply['fold'], run=run, score=score, router=False,
                                 note=reply['voice'], label=0.0, source=reply['source']))
        print(f'{run}: {len(mine)} replies that are not notes scored', flush=True)
    (HERE / 'scores' / f'{out}.json').write_text(json.dumps(rows, indent=0, ensure_ascii=False), encoding='utf-8')


if __name__ == '__main__':
    main()
