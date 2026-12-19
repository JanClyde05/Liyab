"""Round 15: fetch the starting point of the note checker, cross-encoder/ms-marco-MiniLM-L6-v2 (Apache-2.0), at the
revision the Hub names now, and record that revision and the SHA-256 of every file in base/SOURCE.json.
"""
from __future__ import annotations

import hashlib
import json
from pathlib import Path
import urllib.request

HERE = Path(__file__).resolve().parent
REPO = 'cross-encoder/ms-marco-MiniLM-L6-v2'
FILES = ('config.json', 'model.safetensors', 'vocab.txt', 'tokenizer.json', 'tokenizer_config.json',
         'special_tokens_map.json', 'README.md')


def get(url: str) -> bytes:
    request = urllib.request.Request(url, headers={'User-Agent': 'liyab/0.1'})
    with urllib.request.urlopen(request, timeout=600) as response:
        return response.read()


def main() -> None:
    info = json.loads(get(f'https://huggingface.co/api/models/{REPO}'))
    revision = info['sha']
    out = HERE / 'base'
    out.mkdir(exist_ok=True)
    record = dict(repo=REPO, revision=revision, license=info.get('cardData', {}).get('license'), files={})
    for name in FILES:
        try:
            data = get(f'https://huggingface.co/{REPO}/resolve/{revision}/{name}')
        except Exception as error:  # a file the repository does not have
            print('skipped', name, error)
            continue
        (out / name).write_bytes(data)
        record['files'][name] = dict(bytes=len(data), sha256=hashlib.sha256(data).hexdigest())
        print('fetched', name, len(data))
    (out / 'SOURCE.json').write_text(json.dumps(record, indent=1), encoding='utf-8')
    print(json.dumps(record, indent=1))


if __name__ == '__main__':
    main()
