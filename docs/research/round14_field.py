"""Round 14 field questions: learners' questions, collected after the Round 14 guide is hashed and
before any Round 14 change. The sealed share is not shown to the developer.

Python 3.11+, standard library only. Same API and row format as round9_field.py to round13_field.py.
Two strata, reported separately (see round14-guide.md):

- rust: every Stack Overflow question tagged rust together with one of TAGS;
- parts: for each of PHRASES, the top-voted Arduino and Electrical Engineering titles not used before.

The whole pool is written to OUT.json with the SHA-256 of the guide it was collected under. Only the
development half is written to DEV.tsv, and only counts are printed: the sealed titles stay unread
until the candidate is frozen, when `--sealed POOL SHEET` writes them out for keying. Titles are
CC BY-SA by their authors.

    python -B docs/research/round14_field.py --collect OUT.json --dev DEV.tsv --exclude R9.tsv ... R13.tsv
    python -B docs/research/round14_field.py --sealed OUT.json SHEET.tsv
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# Run from scratch/round14 before it is kept in docs/research: round9_field is there.
sys.path.insert(1, str(HERE.parents[1] / 'docs' / 'research'))
import round9_field as base  # noqa: E402

GUIDE = HERE / 'round14-guide.md'
TAGS = ['embedded', 'esp32', 'stm32', 'arduino', 'microcontroller', 'raspberry-pi-pico', 'rp2040', 'avr',
        'cortex-m', 'i2c', 'spi', 'uart', 'gpio', 'interrupt']
PHRASES = [
    'PWM', 'I2C', 'servo', 'relay', 'potentiometer', 'voltage divider', 'thermistor', 'pull-up resistor',
    'interrupt', 'EEPROM', 'deep sleep', 'ESP-NOW', 'WiFi', 'access point', 'HTTP request', 'UDP', 'NTP',
    'JSON', 'OTA update', 'SD card', 'DS18B20', 'BME280', 'H-bridge', 'MOSFET', 'transistor',
    'level shifter', 'brownout', 'bootloader', 'watchdog', 'DMA', 'CAN bus', 'I2S', 'LoRa', 'e-paper',
    'touch sensor', 'hall sensor', 'seven segment', 'MAX7219', 'HX711', 'gas sensor', 'TM1637', 'INA219',
    'ADS1115', 'capacitor', 'LED resistor', 'logic level', '3.3V', '5V', 'ground', 'analog input',
    'digital input', 'serial monitor', 'baud rate', 'flash memory', 'RAM', 'stack overflow', 'delay',
    'timer', 'callback', 'struct',
]
SITES = (('arduino', 3), ('electronics', 1))
SPLIT_SALT = 'liyab-round14-field'
FINAL_SHARE = 0.8
COLUMNS = ('site', 'id', 'stratum', 'query', 'title', 'link', 'author', 'license')


def collect(excluded: set) -> dict:
    seen = {}
    for tag in TAGS:
        page = 1
        while True:
            data = base.call('questions', order='desc', sort='votes', site='stackoverflow',
                             tagged=f'rust;{tag}', pagesize=100, page=page)
            for item in data['items']:
                key = ('stackoverflow', item['question_id'])
                if key not in excluded and key not in seen:
                    seen[key] = dict(base.row(item, 'stackoverflow', f'(tagged rust;{tag})', 'other'),
                                     stratum='rust')
            if not data.get('has_more'):
                break
            page += 1
    for phrase in PHRASES:
        for site, size in SITES:
            data = base.call('search/advanced', order='desc', sort='votes', title=phrase, site=site,
                             pagesize=size + 30)
            kept = 0
            for item in data['items']:
                key = (site, item['question_id'])
                if key in excluded or key in seen or kept == size:
                    continue
                seen[key] = dict(base.row(item, site, phrase, 'other'), stratum='parts')
                kept += 1
    return dict(plan=dict(tags=TAGS, phrases=PHRASES, sites=SITES, salt=SPLIT_SALT, final_share=FINAL_SHARE),
                guide_sha256=hashlib.sha256(GUIDE.read_bytes()).hexdigest(),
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
    parser.add_argument('--exclude', type=Path, nargs='+', help='earlier field files (Rounds 9 to 13)')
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
                if fields[2].isdigit():
                    excluded.add((fields[1], int(fields[2])))
    pool = collect(excluded)
    args.collect.parent.mkdir(parents=True, exist_ok=True)
    args.collect.write_text(json.dumps(pool, ensure_ascii=False, indent=1), encoding='utf-8')
    dev_items = [item for item in pool['items'] if half(item['site'], item['id']) == 'dev']
    args.dev.write_text(sheet(dev_items), encoding='utf-8', newline='\n')
    print(len(excluded), 'excluded;', counts(pool['items']))


if __name__ == '__main__':
    main()
