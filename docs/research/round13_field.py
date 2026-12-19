"""Round 13 field questions: a NEW sample, collected after the Round 13 guide and before any
Round 13 change. The sealed half is not shown to the developer.

Python 3.11+, standard library only. Same search method as round9_field.py to round12_field.py:
top-voted titles for fixed phrases, every earlier field question excluded, split by a
content-blind hash. Two strata, reported separately (see round13-guide.md):

- repeat: the phrases and tagged searches of Round 12 again, with titles not used before;
- new: phrases on parts her lessons teach that no round searched.

The whole pool is written to OUT.json. Only the development half is written to DEV.tsv, and only
counts are printed: the sealed titles stay unread until the candidate is frozen, when
`--sealed POOL SHEET` writes them out for keying. Titles are CC BY-SA by their authors.

    python -B docs/research/round13_field.py --collect OUT.json --dev DEV.tsv --exclude R9.tsv R10.tsv R11.tsv R12.tsv
    python -B docs/research/round13_field.py --sealed OUT.json SHEET.tsv
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import round9_field as base  # noqa: E402
import round12_field as previous  # noqa: E402

REPEAT = previous.GENERAL + previous.NUMBER
NEW = [
    ('rotary encoder', 'other'), ('joystick', 'other'), ('keypad', 'other'), ('load cell', 'other'),
    ('infrared', 'other'), ('real time clock', 'other'), ('LCD', 'other'), ('shift register', 'other'),
    ('RFID', 'other'), ('GPS', 'other'), ('soil moisture', 'other'), ('photoresistor', 'other'),
    ('PIR', 'other'), ('MPU6050', 'other'), ('web server', 'other'), ('DC motor', 'other'),
]
SITES = (('arduino', 2), ('electronics', 1))
TAGGED = previous.TAGGED
SPLIT_SALT = 'liyab-round13-field'
FINAL_SHARE = 0.7
COLUMNS = ('site', 'id', 'stratum', 'query', 'title', 'link', 'author', 'license')


def collect(excluded: set) -> dict:
    seen = {}
    for stratum, queries in (('repeat', REPEAT), ('new', NEW)):
        for phrase, topic in queries:
            for site, size in SITES:
                data = base.call('search/advanced', order='desc', sort='votes', title=phrase,
                                 site=site, pagesize=size + 14)
                kept = 0
                for item in data['items']:
                    key = (site, item['question_id'])
                    if key in excluded or key in seen or kept == size:
                        continue
                    seen[key] = dict(base.row(item, site, phrase, topic), stratum=stratum)
                    kept += 1
    for site, tags, size in TAGGED:
        data = base.call('questions', order='desc', sort='votes', site=site, tagged=tags,
                         pagesize=size + 60)
        kept = 0
        for item in data['items']:
            key = (site, item['question_id'])
            if key in excluded or key in seen or kept == size:
                continue
            seen[key] = dict(base.row(item, site, f'(tagged {tags})', 'other'), stratum='repeat')
            kept += 1
    return dict(plan=dict(repeat=REPEAT, new=NEW, sites=SITES, tagged=TAGGED),
                collected=time.strftime('%Y-%m-%dT%H:%M:%S%z'), items=list(seen.values()))


def half(site: str, question: int) -> str:
    digest = hashlib.sha256(f'{SPLIT_SALT}:{site}:{question}'.encode()).digest()
    return 'final' if int.from_bytes(digest[:8], 'big') / 2**64 < FINAL_SHARE else 'dev'


def sheet(items: list) -> str:
    lines = ['\t'.join(COLUMNS)]
    for item in sorted(items, key=lambda item: (item['site'], item['id'])):
        values = [str(item[column]).replace('\t', ' ').replace('\n', ' ') for column in COLUMNS]
        lines.append('\t'.join(values))
    return '\n'.join(lines) + '\n'


def counts(items: list) -> dict:
    tally = {}
    for item in items:
        key = f"{item['stratum']}/{half(item['site'], item['id'])}"
        tally[key] = tally.get(key, 0) + 1
    return dict(sorted(tally.items()))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--collect', type=Path)
    group.add_argument('--sealed', type=Path, nargs=2, metavar=('POOL', 'SHEET'),
                       help='after the freeze: write the sealed titles out for keying')
    parser.add_argument('--dev', type=Path, help='where the development half is written')
    parser.add_argument('--exclude', type=Path, nargs='+',
                        help='earlier field files (round9-field.tsv to round12-field.tsv)')
    args = parser.parse_args()
    if args.sealed:
        pool, out = args.sealed
        if out.exists():
            raise SystemExit('refusing to overwrite an existing sheet')
        items = json.loads(pool.read_text(encoding='utf-8'))['items']
        out.write_text(sheet([item for item in items if half(item['site'], item['id']) == 'final']),
                       encoding='utf-8', newline='\n')
        print(out, counts(items))
        return
    if not args.dev or not args.exclude:
        raise SystemExit('--collect needs --dev and --exclude')
    if args.collect.exists() or args.dev.exists():
        raise SystemExit('refusing to overwrite an existing pool or sheet')
    excluded = set()
    for path in args.exclude:
        for line in path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                fields = line.split('\t')
                excluded.add((fields[1], int(fields[2])))
    pool = collect(excluded)
    args.collect.parent.mkdir(parents=True, exist_ok=True)
    args.collect.write_text(json.dumps(pool, ensure_ascii=False, indent=1), encoding='utf-8')
    dev_items = [item for item in pool['items'] if half(item['site'], item['id']) == 'dev']
    args.dev.write_text(sheet(dev_items), encoding='utf-8', newline='\n')
    print(len(excluded), 'excluded;', counts(pool['items']))


if __name__ == '__main__':
    main()
