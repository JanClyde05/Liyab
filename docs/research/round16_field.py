"""Round 16 field questions: the parts and concepts rules of Round 14, taken deeper (round16-guide.md, section 3).

Python 3.11+, standard library only. Same API and row format as round9_field.py to round14_field.py. Two strata,
reported apart:

- parts: for each of the 60 PHRASES of Round 14, the 100 top-voted titles of Arduino and of Electrical Engineering
  that hold the phrase;
- concepts: for each of the 60 TAGS of Round 14, the titles in question form among the 200 top-voted.

Titles used in Rounds 9 to 14 are left out by their numbers, the sealed ones among them, unread. The split is by the
SHA-256 of a salt, the site and the question's number: one quarter is the development half, three quarters are
the sealed half. The whole pool is written to OUT.json with the SHA-256 of the guide it was collected under. Only
the development half is written as a sheet and only counts are printed. Every answer of the API is kept in a
cache folder, so that a run cut short by the daily quota goes on the next day without asking twice; the cache
holds sealed titles and is not to be opened. Titles are CC BY-SA by their authors.

    python -B round16_field.py --collect POOL.json --dev DEV.tsv --cache CACHE --exclude R9.tsv ... R14POOL.json
    python -B round16_field.py --sheet POOL.json final SHEET.tsv      # after the freeze, for the sealed run
"""
from __future__ import annotations

import argparse
import gzip
import hashlib
import json
from pathlib import Path
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
# Run from scratch/round16 before it is kept in docs/research: the earlier collectors are there.
sys.path.insert(1, str(HERE.parents[1] / 'docs' / 'research'))
import round9_field as base  # noqa: E402
import round14_concepts as concepts14  # noqa: E402
import round14_field as field14  # noqa: E402

GUIDE = HERE / 'round16-guide.md'
PHRASES = field14.PHRASES
PART_SITES = ('arduino', 'electronics')
PART_DEPTH = 100
TAGS = {site: tags for site, (_, tags) in concepts14.TAGS.items()}
TAG_PAGES = 2
QUESTION = concepts14.QUESTION
SPLIT_SALT = 'liyab-round16-field'
FINAL_SHARE = 0.75
COLUMNS = field14.COLUMNS
PAUSE = 0.4
QUOTA_FLOOR = 3


class Asker:
    """The API with a cache on disk, the waits it asks for, and a log of the quota (no titles in the log)."""

    def __init__(self, cache: Path):
        self.cache = cache
        self.cache.mkdir(parents=True, exist_ok=True)
        self.log = cache / 'requests.log'
        self.wait_until = {}
        self.asked = 0
        self.from_cache = 0
        self.quota = None

    def call(self, path: str, **params) -> dict:
        name = hashlib.sha256(json.dumps([path, sorted(params.items())]).encode()).hexdigest()[:20]
        kept = self.cache / f'{name}.json'
        if kept.exists():
            self.from_cache += 1
            return json.loads(kept.read_text(encoding='utf-8'))
        if self.quota is not None and self.quota <= QUOTA_FLOOR:
            raise SystemExit(f'quota left {self.quota}: stopped, run again after the daily reset')
        pause = self.wait_until.get(path, 0) - time.time()
        if pause > 0:
            time.sleep(pause)
        url = base.API + path + '?' + urllib.parse.urlencode(params)
        request = urllib.request.Request(url, headers={'Accept-Encoding': 'gzip',
                                                       'User-Agent': 'liyab-research/0.1'})
        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                raw = response.read()
                if response.headers.get('Content-Encoding') == 'gzip':
                    raw = gzip.decompress(raw)
        except urllib.error.HTTPError as error:
            raw = error.read()
            try:
                raw = gzip.decompress(raw)
            except OSError:
                pass
            self.note(path, params, f'HTTP {error.code} {raw[:300]!r}')
            raise SystemExit(f'the API refused ({error.code}): see {self.log}')
        data = json.loads(raw)
        if 'error_id' in data:
            self.note(path, params, f"error {data.get('error_id')} {data.get('error_name')}")
            raise SystemExit(f"the API answered an error: {data.get('error_name')}")
        self.asked += 1
        self.quota = data.get('quota_remaining')
        backoff = data.get('backoff', 0)
        self.wait_until[path] = time.time() + backoff + PAUSE
        kept.write_text(json.dumps(data, ensure_ascii=False), encoding='utf-8')
        self.note(path, params, f"items {len(data.get('items', []))} more {data.get('has_more')} "
                                f"quota {self.quota} backoff {backoff}")
        time.sleep(PAUSE)
        return data

    def note(self, path: str, params: dict, what: str) -> None:
        about = ' '.join(f'{key}={params[key]}' for key in ('site', 'title', 'tagged', 'page') if key in params)
        with self.log.open('a', encoding='utf-8', newline='\n') as handle:
            handle.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} {path} {about}: {what}\n")


def collect(excluded: set, asker: Asker) -> dict:
    seen = {}
    left_out = 0
    for phrase in PHRASES:
        for site in PART_SITES:
            data = asker.call('search/advanced', order='desc', sort='votes', title=phrase, site=site,
                              pagesize=PART_DEPTH)
            for item in data['items']:
                key = (site, item['question_id'])
                if key in excluded:
                    left_out += 1
                elif key not in seen:
                    seen[key] = dict(base.row(item, site, phrase, 'other'), stratum='parts')
    for site, tags in TAGS.items():
        for tag in tags:
            tagged = f'rust;{tag}' if site == 'stackoverflow' else tag
            for page in range(1, TAG_PAGES + 1):
                data = asker.call('questions', order='desc', sort='votes', site=site, tagged=tagged,
                                  pagesize=100, page=page)
                for item in data['items']:
                    key = (site, item['question_id'])
                    title = base.row(item, site, '', 'other')['title']
                    if key in excluded:
                        left_out += 1
                    elif key not in seen and QUESTION.match(title.strip()):
                        seen[key] = dict(base.row(item, site, f'(tagged {tagged})', 'other'), stratum='concepts')
                if not data.get('has_more'):
                    break
    return dict(plan=dict(phrases=PHRASES, part_sites=PART_SITES, part_depth=PART_DEPTH, tags=TAGS,
                          tag_pages=TAG_PAGES, question=QUESTION.pattern, salt=SPLIT_SALT,
                          final_share=FINAL_SHARE),
                guide_sha256=hashlib.sha256(GUIDE.read_bytes()).hexdigest(), left_out_as_used_before=left_out,
                requests=dict(asked=asker.asked, from_cache=asker.from_cache, quota_left=asker.quota),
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
        for key in (f"{item['stratum']}/{half(item['site'], item['id'])}",
                    f"{item['site']}/{half(item['site'], item['id'])}"):
            tally[key] = tally.get(key, 0) + 1
    return dict(sorted(tally.items()))


def used_before(paths: list) -> set:
    excluded = set()
    for path in paths:
        if path.suffix == '.json':
            for item in json.loads(path.read_text(encoding='utf-8'))['items']:
                excluded.add((item['site'], int(item['id'])))
            continue
        for line in path.read_text(encoding='utf-8').splitlines():
            if line and not line.startswith('#'):
                fields = line.split('\t')
                if fields[2].isdigit():
                    excluded.add((fields[1], int(fields[2])))
    return excluded


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--collect', type=Path)
    group.add_argument('--sheet', nargs=3, metavar=('POOL', 'HALF', 'SHEET'),
                       help='write one half of a pool as a sheet (the sealed half only after the freeze)')
    parser.add_argument('--dev', type=Path, help='where the development half is written')
    parser.add_argument('--cache', type=Path, help='folder that keeps every answer of the API')
    parser.add_argument('--exclude', type=Path, nargs='+', help='field files and pools of Rounds 9 to 14')
    args = parser.parse_args()
    if args.sheet:
        pool, which, out = Path(args.sheet[0]), args.sheet[1], Path(args.sheet[2])
        if which not in ('dev', 'final'):
            raise SystemExit('HALF is dev or final')
        if out.exists():
            raise SystemExit('refusing to overwrite an existing sheet')
        items = json.loads(pool.read_text(encoding='utf-8'))['items']
        out.write_text(sheet([item for item in items if half(item['site'], item['id']) == which]),
                       encoding='utf-8', newline='\n')
        print(out, counts(items))
        return
    if not args.dev or not args.exclude or not args.cache:
        raise SystemExit('--collect needs --dev, --cache and --exclude')
    if args.collect.exists() or args.dev.exists():
        raise SystemExit('refusing to overwrite an existing pool or sheet')
    excluded = used_before(args.exclude)
    asker = Asker(args.cache)
    pool = collect(excluded, asker)
    args.collect.parent.mkdir(parents=True, exist_ok=True)
    args.collect.write_text(json.dumps(pool, ensure_ascii=False, indent=1), encoding='utf-8', newline='\n')
    dev_items = [item for item in pool['items'] if half(item['site'], item['id']) == 'dev']
    args.dev.write_text(sheet(dev_items), encoding='utf-8', newline='\n')
    print(len(excluded), 'numbers used before;', pool['left_out_as_used_before'], 'left out;',
          pool['requests'], counts(pool['items']))


if __name__ == '__main__':
    main()
