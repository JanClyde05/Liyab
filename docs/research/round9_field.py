"""Round 9 field questions: titles written by other people, collected by a fixed plan.

Python 3.11+, standard library only. The plan below was written before any of these
titles were shown to Lia. Collect once, label under the written guide, then seal.
Question titles from Stack Exchange are licensed CC BY-SA by their authors; every
row keeps its link, author name and licence for attribution.

    python -B docs/research/round9_field.py --collect OUT.json   # needs the internet
    python -B docs/research/round9_field.py --split LABELS.tsv   # deterministic halves
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
import html
import json
import time
import urllib.parse
import urllib.request
from pathlib import Path

API = 'https://api.stackexchange.com/2.3/'
# (title phrase, intended topic of the search). The topic only chooses what to search
# for. Every returned question is labelled on its own text, often as 'other'.
QUERIES = [
    ('blink', 'blink'), ('flash an LED', 'blink'), ('without delay', 'burst'),
    ('millis', 'timer'), ('two tasks', 'station'), ('different intervals', 'station'),
    ('websocket', 'stream'), ('debounce', 'debounce'), ('count button', 'tally'),
    ('moving average', 'smooth'), ('smoothing', 'smooth'), ('hysteresis', 'hysteresis'),
    ('ADC reading', 'adc-scale'), ('convert ADC', 'adc-scale'), ('milliamps', 'amps'),
    ('current measurement', 'amps'), ('leading zeros', 'base'), ('in binary', 'base'),
    ('DHT22', 'dht'), ('DHT11', 'dht'), ('frequency of an LED', 'frequency'),
    ('NeoPixel', 'pixel'), ('WS2812', 'pixel'),
]
SITES = (('arduino', 3), ('electronics', 2))
BACKGROUND = (('arduino', None, 16), ('electronics', 'microcontroller', 8))
SPLIT_SALT = 'liyab-round9-field'
FINAL_SHARE = 0.6


def call(path: str, **params) -> dict:
    url = API + path + '?' + urllib.parse.urlencode(params)
    request = urllib.request.Request(url, headers={'Accept-Encoding': 'gzip',
                                                   'User-Agent': 'liyab-research/0.1'})
    with urllib.request.urlopen(request, timeout=30) as response:
        raw = response.read()
        if response.headers.get('Content-Encoding') == 'gzip':
            raw = gzip.decompress(raw)
    time.sleep(0.25)
    data = json.loads(raw)
    if 'error_id' in data:
        raise RuntimeError(data)
    return data


def row(item: dict, site: str, query: str, topic: str) -> dict:
    return dict(site=site, id=item['question_id'], title=html.unescape(item['title']),
                link=item['link'], score=item['score'], license=item.get('content_license', ''),
                author=html.unescape(item.get('owner', {}).get('display_name', 'unknown')),
                created=item['creation_date'], query=query, searched_for=topic)


def collect() -> dict:
    seen = {}
    for phrase, topic in QUERIES:
        for site, size in SITES:
            data = call('search/advanced', order='desc', sort='votes', title=phrase,
                        site=site, pagesize=size)
            for item in data['items']:
                seen.setdefault((site, item['question_id']), row(item, site, phrase, topic))
    for site, tag, size in BACKGROUND:
        params = dict(order='desc', sort='votes', site=site, pagesize=size)
        if tag:
            params['tagged'] = tag
        for item in call('questions', **params)['items']:
            seen.setdefault((site, item['question_id']), row(item, site, '(top voted)', 'other'))
    return dict(plan=dict(queries=QUERIES, sites=SITES, background=BACKGROUND),
                collected=time.strftime('%Y-%m-%dT%H:%M:%S%z'), items=list(seen.values()))


def half(site: str, question: int) -> str:
    """A fixed, content-blind split: the hash of the site and question number."""
    digest = hashlib.sha256(f'{SPLIT_SALT}:{site}:{question}'.encode()).digest()
    return 'final' if int.from_bytes(digest[:8], 'big') / 2**64 < FINAL_SHARE else 'dev'


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--collect', type=Path, help='write the raw pool to this new JSON file')
    group.add_argument('--split', type=Path, help='print dev/final counts for a labelled TSV')
    args = parser.parse_args()
    if args.collect:
        if args.collect.exists():
            raise SystemExit('refusing to overwrite an existing pool')
        args.collect.write_text(json.dumps(collect(), ensure_ascii=False, indent=1), encoding='utf-8')
        print(args.collect)
    else:
        counts = {}
        for line in args.split.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                site, question = line.split('\t')[:2]
                key = half(site, int(question))
                counts[key] = counts.get(key, 0) + 1
        print(counts)


if __name__ == '__main__':
    main()
