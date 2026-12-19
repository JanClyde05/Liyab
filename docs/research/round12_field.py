"""Round 12 field questions: a NEW sample, collected before any Round 12 change.

Python 3.11+, standard library only. Same method as round9_field.py to round11_field.py: the
top-voted titles for fixed phrases, every earlier field question excluded, split by a
content-blind hash. Two strata, reported separately:

- general: phrases on parts and techniques her lessons teach that earlier rounds did not search;
- number: phrases that ask for a number (how many, how much, what value, how fast, how long,
  maximum, frequency). Round 11 found every answered question of this kind off-target, so the
  stratum exists to test the planned answer-type check on enough cases.

Titles are CC BY-SA by their authors.

    python -B docs/research/round12_field.py --collect OUT.json --exclude R9.tsv R10.tsv R11.tsv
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

GENERAL = [
    ('analogRead', 'adc-scale'), ('ADC', 'adc-scale'), ('UART', 'other'), ('SPI', 'other'),
    ('timer interrupt', 'timer'), ('LED', 'blink'), ('button', 'debounce'), ('temperature sensor', 'other'),
    ('ultrasonic', 'other'), ('stepper', 'other'), ('OLED', 'other'), ('MQTT', 'other'),
    ('battery', 'other'), ('RGB LED', 'pixel'), ('buzzer', 'other'), ('moving average', 'smooth'),
]
NUMBER = [
    ('how many', 'other'), ('how much current', 'other'), ('what value', 'other'),
    ('which resistor', 'other'), ('maximum current', 'other'), ('how fast', 'other'),
    ('how long', 'other'), ('frequency', 'other'),
]
SITES = (('arduino', 3), ('electronics', 2))
TAGGED = (('stackoverflow', 'rust;embedded', 8), ('arduino', 'esp32', 6))
SPLIT_SALT = 'liyab-round12-field'
FINAL_SHARE = 0.7


def collect(excluded: set) -> dict:
    seen = {}
    for stratum, queries in (('general', GENERAL), ('number', NUMBER)):
        for phrase, topic in queries:
            for site, size in SITES:
                data = base.call('search/advanced', order='desc', sort='votes', title=phrase,
                                 site=site, pagesize=size + 8)
                kept = 0
                for item in data['items']:
                    key = (site, item['question_id'])
                    if key in excluded or key in seen or kept == size:
                        continue
                    seen[key] = dict(base.row(item, site, phrase, topic), stratum=stratum)
                    kept += 1
    for site, tags, size in TAGGED:
        data = base.call('questions', order='desc', sort='votes', site=site, tagged=tags,
                         pagesize=size + 40)
        kept = 0
        for item in data['items']:
            key = (site, item['question_id'])
            if key in excluded or key in seen or kept == size:
                continue
            seen[key] = dict(base.row(item, site, f'(tagged {tags})', 'other'), stratum='general')
            kept += 1
    return dict(plan=dict(general=GENERAL, number=NUMBER, sites=SITES, tagged=TAGGED),
                collected=time.strftime('%Y-%m-%dT%H:%M:%S%z'), items=list(seen.values()))


def half(site: str, question: int) -> str:
    digest = hashlib.sha256(f'{SPLIT_SALT}:{site}:{question}'.encode()).digest()
    return 'final' if int.from_bytes(digest[:8], 'big') / 2**64 < FINAL_SHARE else 'dev'


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--collect', type=Path, required=True)
    parser.add_argument('--exclude', type=Path, nargs='+', required=True,
                        help='earlier field files (round9-field.tsv, round10-field.tsv, round11-field.tsv)')
    args = parser.parse_args()
    if args.collect.exists():
        raise SystemExit('refusing to overwrite an existing pool')
    excluded = set()
    for path in args.exclude:
        for line in path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                fields = line.split('\t')
                excluded.add((fields[1], int(fields[2])))
    args.collect.parent.mkdir(parents=True, exist_ok=True)
    args.collect.write_text(json.dumps(collect(excluded), ensure_ascii=False, indent=1), encoding='utf-8')
    print(args.collect, len(excluded), 'excluded')


if __name__ == '__main__':
    main()
