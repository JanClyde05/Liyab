"""Round 21: the contracts and field sets of Rounds 2 to 13 with one checker, as the assistant stage of verify.py asks
them, and what fails: for finding out before the long run.

    assistant_check.py CHECKER OUT.json [round9 round10 ...]
"""
from __future__ import annotations

import json
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[3]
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
checker, out_path = Path(sys.argv[1]), Path(sys.argv[2])
wanted = sys.argv[3:] or ['answers', 'dialogues', 'numeric', 'round9', 'round10', 'round11', 'round12', 'round13']
kept: dict = {}


talk = subprocess.Popen([str(checker), 'talk'], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, encoding='utf-8',
                        cwd=str(ROOT), creationflags=0x08004000)


def run(board, turns):
    """One program for all of them (`liyab-check talk`), as verify.py asks since Round 21."""
    key = (board, tuple(turns))
    if key not in kept:
        talk.stdin.write(json.dumps(dict(board=board, turns=list(turns)), ensure_ascii=False) + '\n')
        talk.stdin.flush()
        line = talk.stdout.readline()
        if not line:
            raise SystemExit(f'{turns} on {board}: no answer')
        kept[key] = json.loads(line)
    return kept[key]


exported = json.loads(subprocess.run([str(checker), 'routes'], capture_output=True, text=True, encoding='utf-8', cwd=str(ROOT),
                                     creationflags=0x08004000).stdout)
routes = lia.routing(CORE, exported)
started = time.time()
report: dict = {}
for name in wanted:
    module = dict(answers=lia, dialogues=reliability, numeric=numeric, round9=round9, round10=round10, round11=round11,
                  round12=round12, round13=round13)[name]
    if name == 'answers':
        results = lia.evaluate(run)
        report[name] = dict(score=lia.score_answers(results), results=results)
    elif name == 'dialogues':
        results = reliability.dialogues(run)
        report[name] = dict(score=reliability.score_dialogues(results), results=results)
    elif name == 'numeric':
        results = numeric.evaluate(run)
        report[name] = dict(score=numeric.score(results), results=results)
    else:
        results = module.evaluate(run, CORE)
        scored = module.score(CORE, results)
        if name in ('round9', 'round10'):
            scored = scored | dict(spec=module.spec_routes(CORE, routes))
        report[name] = dict(score=scored, failed=module.engineering(scored), results=results)
    out_path.write_text(json.dumps(report, ensure_ascii=False, indent=1), encoding='utf-8')
    print(f'{name}: {time.time() - started:.0f} s', flush=True)
