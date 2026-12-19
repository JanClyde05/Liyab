"""Make assets/lia-sense.bin: the small sentence encoder with which Lia measures how near a question is to the
questions her notes declare that they answer (Round 14, crates/liyab-core/src/sense.rs).

The encoder is all-MiniLM-L6-v2 of sentence-transformers (Apache License 2.0), at a fixed revision, checked by
the SHA-256 of its weights. Its 22.7 million weights are stored as float16 (45 MB): measured against the float32
network, no similarity between two sentences moved by more than 0.0004. The file is not in the repository, as
Lia's voice is not: it is large and is made again from its source. Liyab builds without it, and Lia then answers
as she did before Round 14.

    python tools/make_sense.py                 download the pinned files, then write assets/lia-sense.bin
    python tools/make_sense.py --from DIR      use model.safetensors, vocab.txt and config.json from DIR
    python tools/make_sense.py --checker WEIGHTS --base DIR [--out FILE]
                                               Round 15: write assets/lia-check.bin, the note checker, from
                                               the trained WEIGHTS (safetensors) and the vocabulary and
                                               configuration of its starting model in DIR; with --out, write
                                               FILE instead, for a checker that is studied and not shipped

Needs numpy. Format: b'LSEN0001', a little-endian u32 length, a JSON header (source, revision, SHA-256 of the
weights, config, and for each tensor its name, shape and byte offset), then the tensors as little-endian float16,
then the vocabulary as UTF-8 text, one token a line.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import struct
import urllib.request

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'assets' / 'lia-sense.bin'
CHECK_OUT = ROOT / 'assets' / 'lia-check.bin'
REPO = 'sentence-transformers/all-MiniLM-L6-v2'
REVISION = '1110a243fdf4706b3f48f1d95db1a4f5529b4d41'
WEIGHTS_SHA256 = '53aa51172d142c89d9012cce15ae4d6cc0ca6895895114379cacb4fab128d9db'
FILES = ('model.safetensors', 'vocab.txt', 'config.json')


def fetch(directory: Path) -> None:
    directory.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        target = directory / name
        if target.exists():
            continue
        url = f'https://huggingface.co/{REPO}/resolve/{REVISION}/{name}'
        request = urllib.request.Request(url, headers={'User-Agent': 'liyab/0.1'})
        with urllib.request.urlopen(request, timeout=300) as response:
            target.write_bytes(response.read())
        print('fetched', name)


def tensors(path: Path) -> dict[str, np.ndarray]:
    raw = path.read_bytes()
    size = struct.unpack('<Q', raw[:8])[0]
    header = json.loads(raw[8:8 + size])
    data = raw[8 + size:]
    found = {}
    for name, info in header.items():
        if name == '__metadata__' or info['dtype'] != 'F32':
            continue  # embeddings.position_ids is a buffer of 0, 1, 2 ... and not a weight
        start, end = info['data_offsets']
        found[name] = np.frombuffer(data[start:end], dtype='<f4').reshape(info['shape'])
    return found


def write(out: Path, found: dict, vocab: bytes, config: dict, header_extra: dict) -> None:
    entries, chunks, offset = [], [], 0
    for name in sorted(found):
        half = found[name].astype('<f2').tobytes()
        entries.append(dict(name=name, shape=list(found[name].shape), offset=offset))
        chunks.append(half)
        offset += len(half)
    header = dict(
        header_extra,
        config={key: config[key] for key in ('hidden_size', 'num_hidden_layers', 'num_attention_heads',
                                             'intermediate_size', 'max_position_embeddings', 'vocab_size',
                                             'layer_norm_eps')},
        tensors=entries, vocab=dict(offset=offset, length=len(vocab)),
    )
    encoded = json.dumps(header, separators=(',', ':')).encode('utf-8')
    out.parent.mkdir(parents=True, exist_ok=True)
    with out.open('wb') as handle:
        handle.write(b'LSEN0001')
        handle.write(struct.pack('<I', len(encoded)))
        handle.write(encoded)
        for chunk in chunks:
            handle.write(chunk)
        handle.write(vocab)
    print(f'{out}: {out.stat().st_size:,} bytes, {len(entries)} tensors, SHA-256 '
          f'{hashlib.sha256(out.read_bytes()).hexdigest()}')


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--from', dest='source', type=Path, help='a folder with the three files')
    parser.add_argument('--checker', type=Path, help='Round 15: trained weights of the note checker')
    parser.add_argument('--base', type=Path, help='Round 15: the folder of the checker\'s starting model')
    parser.add_argument('--out', type=Path, help='Round 15: where to write the checker, if not into assets')
    args = parser.parse_args()
    if args.checker:
        if not args.base:
            raise SystemExit('--checker needs --base, the folder of its starting model')
        raw = args.checker.read_bytes()
        source = json.loads((args.base / 'SOURCE.json').read_text(encoding='utf-8'))
        write(args.out or CHECK_OUT, tensors(args.checker), (args.base / 'vocab.txt').read_bytes(),
              json.loads((args.base / 'config.json').read_text(encoding='utf-8')),
              dict(source=f"Liyab note checker, fine-tuned from {source['repo']}", revision=source['revision'],
                   licence='Apache-2.0', weights_sha256=hashlib.sha256(raw).hexdigest()))
        return
    source = args.source or ROOT / 'scratch' / 'sense-source'
    if args.source is None:
        fetch(source)
    weights_raw = (source / 'model.safetensors').read_bytes()
    digest = hashlib.sha256(weights_raw).hexdigest()
    if digest != WEIGHTS_SHA256:
        raise SystemExit(f'model.safetensors is not the pinned file: {digest}')
    config = json.loads((source / 'config.json').read_text(encoding='utf-8'))
    write(OUT, tensors(source / 'model.safetensors'), (source / 'vocab.txt').read_bytes(), config,
          dict(source=REPO, revision=REVISION, licence='Apache-2.0', weights_sha256=digest))


if __name__ == '__main__':
    main()
