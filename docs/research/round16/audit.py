"""Round 16: what the verification asks Lia (tools/verify.py, study_audit), asked of a program that is named,
without the rest of a verification: to see, while developing, which guards a change breaks and which field
answers of Rounds 9 to 13 change. Python 3.11+, standard library only.

    python -B audit.py PROGRAM OUT.json [--workers 3]
PROGRAM is a liyab-check.exe. Every question is asked once (a process each, as the verification does) and kept in
OUT.json, so a second run of an unchanged program asks nothing again. Prints what the verification would refuse.
"""
from __future__ import annotations

from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import lia_numeric as numeric  # noqa: E402
import lia_reliability as reliability  # noqa: E402
import lia_round10 as round10  # noqa: E402
import lia_round11 as round11  # noqa: E402
import lia_round12 as round12  # noqa: E402
import lia_round13 as round13  # noqa: E402
import lia_round9 as round9  # noqa: E402
import lia_study as lia  # noqa: E402

CORE = ROOT / 'crates' / 'liyab-core'


def main() -> None:
    program, out = Path(sys.argv[1]), Path(sys.argv[2])
    workers = int(sys.argv[sys.argv.index('--workers') + 1]) if '--workers' in sys.argv else 3
    env = {key: value for key, value in os.environ.items() if not key.upper().startswith('LIYAB_')}
    env['LIYAB_HOME'] = str(ROOT / 'scratch' / 'home')
    digest = hashlib.sha256(program.read_bytes()).hexdigest()
    kept = {}
    if out.exists():
        stored = json.loads(out.read_text(encoding='utf-8'))
        if stored.get('program') == digest:
            kept = stored['replies']

    def cli(args: list[str]) -> str:
        done = subprocess.run([str(program), *args], capture_output=True, env=env, cwd=ROOT, timeout=120)
        if done.returncode:
            raise RuntimeError(f"{args}: {done.stderr.decode('utf-8', 'replace')[:300]}")
        return done.stdout.decode('utf-8')

    def key_of(board: str, turns: list[str]) -> str:
        return json.dumps([board, list(turns)], ensure_ascii=False)

    def really_ask(key: str) -> dict:
        board, turns = json.loads(key)
        args = ['ask', turns[0], '--board', board, '--json']
        for turn in turns[1:]:
            args.extend(['--then', turn])
        return json.loads(cli(args))

    exported = json.loads(cli(['routes']))
    routes = lia.routing(CORE, exported)

    def everything(ask) -> dict:
        return dict(answers=lia.evaluate(ask), dialogues=reliability.dialogues(ask), numeric=numeric.evaluate(ask),
                    exposure=numeric.expose(ask, routes), round9=round9.evaluate(ask, CORE),
                    round10=round10.evaluate(ask, CORE), round11=round11.evaluate(ask, CORE),
                    round12=round12.evaluate(ask, CORE), round13=round13.evaluate(ask, CORE))

    # First with what is kept and one real reply for the rest, to learn every question that is asked.
    wanted = []
    sample = None

    def learning(board, turns):
        nonlocal sample
        key = key_of(board, turns)
        if key in kept:
            return kept[key]
        if key not in wanted:
            wanted.append(key)
        if sample is None:
            sample = really_ask(key)
            kept[key] = sample
        return sample

    everything(learning)
    missing = [key for key in wanted if key not in kept]
    print(f'{len(kept)} replies kept, {len(missing)} to ask with {workers} at a time', flush=True)
    with ThreadPoolExecutor(max_workers=workers) as pool:
        for number, (key, reply) in enumerate(zip(missing, pool.map(really_ask, missing)), 1):
            kept[key] = reply
            if number % 200 == 0:
                print(f'   {number} asked', flush=True)
                out.write_text(json.dumps(dict(program=digest, replies=kept), ensure_ascii=False), encoding='utf-8')
    out.write_text(json.dumps(dict(program=digest, replies=kept), ensure_ascii=False), encoding='utf-8')

    data = everything(lambda board, turns: kept[key_of(board, turns)])
    summary = dict(routing=lia.score_routing(CORE, routes), answers=lia.score_answers(data['answers']),
                   transfer=reliability.transfer(CORE, exported, routes),
                   dialogues=reliability.score_dialogues(data['dialogues']),
                   numeric=numeric.score(data['numeric']), exposure=numeric.exposure(data['exposure'], routes),
                   **reliability.round7(CORE, exported, routes), **numeric.round8(CORE, exported, routes),
                   round9=round9.score(CORE, data['round9']) | dict(spec=round9.spec_routes(CORE, routes)),
                   round10=round10.score(CORE, data['round10']) | dict(spec=round10.spec_routes(CORE, routes)),
                   round11=round11.score(CORE, data['round11']), round12=round12.score(CORE, data['round12']),
                   round13=round13.score(CORE, data['round13']))
    refused = []
    for name, module in (('round9', round9), ('round10', round10), ('round11', round11), ('round12', round12),
                         ('round13', round13)):
        refused += [f'{name}: {reason}' for reason in module.engineering(summary[name])]
    for section in ('answers', 'dialogues', 'numeric'):
        if summary[section]['failed']:
            refused.append(f"{section} failed: {', '.join(summary[section]['failed'])}")
    if summary['routing']['missed']:
        refused.append('routing missed')
    if summary['transfer']['missed']:
        refused.append('transfer missed')
    # The rest of what study_audit refuses, but for the programs it compiles.
    if summary['contrast']['missed'] or summary['contrast']['complete_pairs']['rust'] != lia.CONTRAST_TOTAL // 2:
        refused.append('a contrast pair')
    if (summary['audit']['missed'] or summary['boundary']['missed']
            or summary['boundary']['complete_pairs']['rust'] != lia.BOUNDARY_TOTAL // 2):
        refused.append('a prior audit or ADC pair')
    if not set(summary['novel']['missed']) <= numeric.FIRST_MISSES or summary['novel']['lost']:
        refused.append('a new intent')
    if summary['exposure']['minimum_failed'] or summary['exposure']['detail_missing']:
        refused.append(f"user-facing responses: {summary['exposure']['minimum_failed']} {summary['exposure']['detail_missing']}")
    report = dict(program=digest, refused=refused,
                  guards={name: summary[name].get('guards') for name in ('round9', 'round10', 'round11', 'round12',
                                                                             'round13')},
                  field={name: dict(total=summary[name]['field']['total'], graded=summary[name]['field']['graded'],
                                    ungraded=summary[name]['field']['ungraded'],
                                    grades=summary[name]['field'].get('grades'))
                         for name in ('round9', 'round10', 'round11', 'round12', 'round13')})
    out.with_suffix('.report.json').write_text(json.dumps(report, indent=1, ensure_ascii=False), encoding='utf-8')
    print(json.dumps(dict(refused=refused), indent=1, ensure_ascii=False))
    for name, field in report['field'].items():
        print(f"{name}: {field['graded']} of {field['total']} field answers as graded, {len(field['ungraded'])} changed")


if __name__ == '__main__':
    main()
