"""Round 11 field questions: a NEW sample, collected before any Round 11 change.

Python 3.11+, standard library only. Same method as round9_field.py and round10_field.py,
with new phrases chosen to put more titles inside Lia's topics (the parts, buses and
techniques her lessons teach) and to include comparisons ("vs", "difference between"),
which Round 10 showed she misreads. Every Round 9 and Round 10 question is excluded.
Titles are CC BY-SA by their authors.

    python -B docs/research/round11_field.py --collect OUT.json --exclude R9.tsv R10.tsv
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

QUERIES = [
    ('pull-up', 'other'), ('interrupt', 'other'), ('PWM', 'other'), ('servo', 'other'),
    ('I2C', 'other'), ('serial monitor', 'other'), ('deep sleep', 'other'), ('watchdog', 'other'),
    ('EEPROM', 'other'), ('millis', 'timer'), ('debounce', 'debounce'), ('potentiometer', 'adc-scale'),
    ('voltage divider', 'other'), ('MOSFET', 'other'), ('relay', 'other'), ('WS2812', 'pixel'),
    ('DHT22', 'dht'), ('average', 'smooth'), (' vs ', 'other'), ('difference between', 'other'),
    ('blink', 'blink'), ('counter', 'tally'),
]
SITES = (('arduino', 3), ('electronics', 2))
TAGGED = (('stackoverflow', 'rust;embedded', 12), ('stackoverflow', 'rust;esp32', 6),
          ('stackoverflow', 'rust;stm32', 4), ('arduino', 'esp32', 8))
SPLIT_SALT = 'liyab-round11-field'
FINAL_SHARE = 0.7


def collect(excluded: set) -> dict:
    seen = {}
    for phrase, topic in QUERIES:
        for site, size in SITES:
            data = base.call('search/advanced', order='desc', sort='votes', title=phrase,
                             site=site, pagesize=size + 8)
            kept = 0
            for item in data['items']:
                key = (site, item['question_id'])
                if key in excluded or key in seen or kept == size:
                    continue
                seen[key] = base.row(item, site, phrase, topic)
                kept += 1
    for site, tags, size in TAGGED:
        data = base.call('questions', order='desc', sort='votes', site=site, tagged=tags,
                         pagesize=size + 30)
        kept = 0
        for item in data['items']:
            key = (site, item['question_id'])
            if key in excluded or key in seen or kept == size:
                continue
            seen[key] = base.row(item, site, f'(tagged {tags})', 'other')
            kept += 1
    return dict(plan=dict(queries=QUERIES, sites=SITES, tagged=TAGGED),
                collected=time.strftime('%Y-%m-%dT%H:%M:%S%z'), items=list(seen.values()))


def half(site: str, question: int) -> str:
    digest = hashlib.sha256(f'{SPLIT_SALT}:{site}:{question}'.encode()).digest()
    return 'final' if int.from_bytes(digest[:8], 'big') / 2**64 < FINAL_SHARE else 'dev'


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--collect', type=Path, required=True)
    parser.add_argument('--exclude', type=Path, nargs='+', required=True,
                        help='earlier field files (round9-field.tsv, round10-field.tsv)')
    args = parser.parse_args()
    if args.collect.exists():
        raise SystemExit('refusing to overwrite an existing pool')
    excluded = set()
    for path in args.exclude:
        for line in path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                fields = line.split('\t')
                excluded.add((fields[1], int(fields[2])))
    args.collect.write_text(json.dumps(collect(excluded), ensure_ascii=False, indent=1), encoding='utf-8')
    print(args.collect, len(excluded), 'excluded')


if __name__ == '__main__':
    main()
