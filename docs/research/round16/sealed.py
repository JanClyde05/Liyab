"""Round 16: the sealed questions as one file to ask, made without showing a title.

Round 14's sealed halves (pool.json and concepts-pool.json, 663 questions) and Round 16's (field/pool.json, 6,708).
Writes runs/sealed-questions.txt (a title a line, for liyab-check ask-each) and runs/sealed-questions.json (site,
id, stratum and where it is from, in the same order). Prints counts only.

    python -B sealed.py
"""
from __future__ import annotations

import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# The collectors are beside the working folder's copy, or one folder up in the record (docs/research).
sys.path.insert(1, str(HERE.parent))
sys.path.insert(2, str(HERE.parents[1] / 'docs' / 'research'))
import round14_field as field14  # noqa: E402
import round16_field as field16  # noqa: E402

ROUND14 = HERE.parent / 'round14' / 'field'


def main() -> None:
    out = HERE / 'runs' / 'sealed-questions.txt'
    if out.exists():
        raise SystemExit('the sealed questions are written already')
    rows = []
    for name in ('pool.json', 'concepts-pool.json'):
        for item in json.loads((ROUND14 / name).read_text(encoding='utf-8'))['items']:
            if field14.half(item['site'], item['id']) == 'final':
                rows.append(dict(site=item['site'], id=item['id'], stratum=item['stratum'], source='round14',
                                 question=' '.join(item['title'].split())))
    for item in json.loads((HERE / 'field' / 'pool.json').read_text(encoding='utf-8'))['items']:
        if field16.half(item['site'], item['id']) == 'final':
            rows.append(dict(site=item['site'], id=item['id'], stratum=item['stratum'], source='round16',
                             question=' '.join(item['title'].split()), link=item['link'], author=item['author'],
                             license=item['license']))
    assert all(row['question'] for row in rows)
    assert len({(row['site'], row['id']) for row in rows}) == len(rows)
    out.write_text('\n'.join(row['question'] for row in rows) + '\n', encoding='utf-8', newline='\n')
    (HERE / 'runs' / 'sealed-questions.json').write_text(json.dumps(rows, ensure_ascii=False, indent=0) + '\n',
                                                        encoding='utf-8', newline='\n')
    tally = {}
    for row in rows:
        key = f"{row['source']}/{row['stratum']}"
        tally[key] = tally.get(key, 0) + 1
    print(len(rows), 'sealed questions;', dict(sorted(tally.items())))


if __name__ == '__main__':
    main()
