"""Round 14, the concepts stratum (Addendum 1 of round14-guide.md): learners asking about the subjects of the
course, in question form, taken by the sites' own tags. Collected before any Round 14 change to Lia. Only counts
are printed and only the development part is written as a sheet; the sealed part stays unread until the
candidate is frozen. Titles are CC BY-SA by their authors.

    python -B round14_concepts.py --collect POOL.json --dev DEV.tsv --exclude R9.tsv ... R13.tsv R14POOL.json
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys
import time

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(1, str(HERE.parents[1] / 'docs' / 'research'))
import round9_field as base  # noqa: E402
import round14_field as field  # noqa: E402

GUIDE = HERE / 'round14-guide.md'
TAGS = {
    'arduino': (8, ['led', 'button', 'pwm', 'analogread', 'i2c', 'spi', 'serial', 'interrupt', 'millis', 'timers',
                    'eeprom', 'servo', 'motor', 'relay', 'transistor', 'lcd', 'esp8266', 'esp32', 'wifi',
                    'shift-register', 'voltage-level', 'temperature-sensor', 'debounce', 'neopixel', 'rtc', 'mqtt']),
    'electronics': (5, ['led', 'resistors', 'pwm', 'adc', 'i2c', 'spi', 'uart', 'microcontroller', 'mosfet',
                        'transistors', 'relay', 'diodes', 'decoupling-capacitor', 'voltage-divider', 'motor',
                        'h-bridge', 'servo', 'debounce', 'interrupts', 'eeprom']),
    'stackoverflow': (6, ['borrow-checker', 'lifetime', 'ownership', 'traits', 'closures', 'generics', 'iterator',
                          'macros', 'enums', 'pattern-matching', 'error-handling', 'async-await', 'unsafe', 'static']),
}
QUESTION = re.compile(r"^(what|whats|what's|how|why|which|when|where|can|could|is|are|does|do|did|should|would|will)\b",
                      re.IGNORECASE)


def collect(excluded: set) -> dict:
    seen = {}
    shortfall = {}
    for site, (size, tags) in TAGS.items():
        for tag in tags:
            tagged = f'rust;{tag}' if site == 'stackoverflow' else tag
            data = base.call('questions', order='desc', sort='votes', site=site, tagged=tagged, pagesize=100)
            kept = 0
            for item in data['items']:
                key = (site, item['question_id'])
                title = base.row(item, site, '', 'other')['title']
                if kept == size or key in excluded or key in seen or not QUESTION.match(title.strip()):
                    continue
                seen[key] = dict(base.row(item, site, f'(tagged {tagged})', 'other'), stratum='concepts')
                kept += 1
            if kept < size:
                shortfall[f'{site}:{tagged}'] = kept
    return dict(plan=dict(tags=TAGS, question=QUESTION.pattern, salt=field.SPLIT_SALT, final_share=field.FINAL_SHARE),
                guide_sha256=hashlib.sha256(GUIDE.read_bytes()).hexdigest(), shortfall=shortfall,
                collected=time.strftime('%Y-%m-%dT%H:%M:%S%z'), items=list(seen.values()))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--collect', type=Path, required=True)
    parser.add_argument('--dev', type=Path, required=True)
    parser.add_argument('--exclude', type=Path, nargs='+', required=True)
    args = parser.parse_args()
    if args.collect.exists() or args.dev.exists():
        raise SystemExit('refusing to overwrite an existing pool or sheet')
    excluded = set()
    for path in args.exclude:
        if path.suffix == '.json':
            for item in json.loads(path.read_text(encoding='utf-8'))['items']:
                excluded.add((item['site'], int(item['id'])))
            continue
        for line in path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                fields = line.split('\t')
                if fields[2].isdigit():
                    excluded.add((fields[1], int(fields[2])))
    pool = collect(excluded)
    args.collect.write_text(json.dumps(pool, ensure_ascii=False, indent=1), encoding='utf-8')
    dev_items = [item for item in pool['items'] if field.half(item['site'], item['id']) == 'dev']
    args.dev.write_text(field.sheet(dev_items), encoding='utf-8', newline='\n')
    print(len(excluded), 'excluded;', field.counts(pool['items']), 'short tags:', len(pool['shortfall']))


if __name__ == '__main__':
    main()
