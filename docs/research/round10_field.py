"""Round 10 field questions: a NEW sample, collected before any Round 10 change.

Python 3.11+, standard library only. Same method as round9_field.py with new phrases,
Rust-on-microcontroller questions from Stack Overflow and Raspberry Pi Pico questions.
Every Round 9 question is excluded. Titles are CC BY-SA by their authors.

    python -B docs/research/round10_field.py --collect OUT.json --exclude ROUND9_FIELD.tsv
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
    ('LED on and off', 'blink'), ('flashing LED', 'blink'), ('number of times', 'burst'),
    ('non-blocking', 'timer'), ('without using delay', 'timer'), ('at the same time', 'station'),
    ('simultaneously', 'station'), ('send sensor data', 'stream'), ('button bounce', 'debounce'),
    ('bouncing', 'debounce'), ('count presses', 'tally'), ('button counter', 'tally'),
    ('running average', 'smooth'), ('noisy readings', 'smooth'), ('threshold', 'hysteresis'),
    ('analogRead', 'adc-scale'), ('ADC value', 'adc-scale'), ('current sensor', 'amps'),
    ('INA219', 'amps'), ('hexadecimal', 'base'), ('binary format', 'base'),
    ('decimal places', 'decimal'), ('humidity sensor', 'dht'), ('addressable LED', 'pixel'),
    ('RGB LED', 'pixel'), ('Hz', 'frequency'),
]
SITES = (('arduino', 3), ('electronics', 2))
# Questions about Rust on microcontrollers, and about the Raspberry Pi Pico.
TAGGED = (('stackoverflow', 'rust;embedded', 12), ('stackoverflow', 'rust;esp32', 6),
          ('stackoverflow', 'rust;stm32', 6), ('stackoverflow', 'rust;arduino', 4),
          ('raspberrypi', 'pico', 8))
SPLIT_SALT = 'liyab-round10-field'
FINAL_SHARE = 0.7


def collect(excluded: set) -> dict:
    seen = {}
    for phrase, topic in QUERIES:
        for site, size in SITES:
            data = base.call('search/advanced', order='desc', sort='votes', title=phrase,
                             site=site, pagesize=size + 4)
            kept = 0
            for item in data['items']:
                key = (site, item['question_id'])
                if key in excluded or key in seen or kept == size:
                    continue
                seen[key] = base.row(item, site, phrase, topic)
                kept += 1
    for site, tags, size in TAGGED:
        data = base.call('questions', order='desc', sort='votes', site=site, tagged=tags, pagesize=size + 4)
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
    parser.add_argument('--exclude', type=Path, required=True, help='round9-field.tsv')
    args = parser.parse_args()
    if args.collect.exists():
        raise SystemExit('refusing to overwrite an existing pool')
    excluded = set()
    for line in args.exclude.read_text(encoding='utf-8').splitlines():
        if line and not line.startswith('#'):
            fields = line.split('\t')
            excluded.add((fields[1], int(fields[2])))
    args.collect.write_text(json.dumps(collect(excluded), ensure_ascii=False, indent=1), encoding='utf-8')
    print(args.collect)


if __name__ == '__main__':
    main()
