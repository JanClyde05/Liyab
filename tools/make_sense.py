"""Make the two networks Lia reads with: assets/lia-sense.bin and assets/lia-check.bin.

The encoder (Round 14, crates/liyab-sense) gives a sentence its numbers, with which she measures how near a question
is to the questions her notes declare that they answer. It is all-MiniLM-L6-v2 of sentence-transformers (Apache
License 2.0). Its 22.7 million weights are stored as float16 (45 MB): measured against the float32 network, no
similarity between two sentences moved by more than 0.0004.

The judge (Round 21) reads a question and a note together and says how well the note answers it. It is
ms-marco-MiniLM-L6-v2 of cross-encoder (Apache License 2.0), taught anew. Its tables of weights are in steps: a
float32 for each row, the size of a step, and then a byte for each number, from -127 to 127. That is 23 MB in the
place of 45.

Both are pinned: a fixed revision, checked by the SHA-256 of its weights. Neither file is in the repository, as Lia's
voice is not: they are large and are made again from their source. Liyab builds without them. Without the encoder she
answers as she did before Round 14, and without the judge the net of Round 20 decides alone.

What the teaching changed is small, and is in the repository: crates/liyab-core/training/encoder.delta and judge.delta
hold, for every weight, how many steps of a fixed size it moved. The pinned files and these steps make the networks
that Liyab carries, the same on every computer.

    python tools/make_sense.py                 download the pinned files, then write both files into assets
    python tools/make_sense.py --from DIR      the encoder alone, with its three files from DIR
    python tools/make_sense.py --judge-from DIR
                                               the judge alone, with its three files from DIR
    python tools/make_sense.py --taught DIR [--from DIR]
                                               write training/encoder.delta anew: the difference between the
                                               pinned weights and those of the taught encoder in DIR
    python tools/make_sense.py --judge-taught DIR [--judge-from DIR]
                                               the same for training/judge.delta
    python tools/make_sense.py --checker WEIGHTS --base DIR --out FILE
                                               a judge that is studied and not shipped, from its trained WEIGHTS
                                               and the vocabulary and configuration of its starting model in DIR

Needs numpy. Format: b'LSEN0001', a little-endian u32 length, a JSON header (source, revision, SHA-256 of the
weights, config, and for each tensor its name, shape and byte offset), then the tensors as little-endian float16,
then the vocabulary as UTF-8 text, one token a line. The judge, with its tables in steps, is b'LSEN0002'.
"""
from __future__ import annotations

import argparse
from dataclasses import dataclass
import hashlib
import json
import lzma
from pathlib import Path
import struct
import urllib.request

import numpy as np

ROOT = Path(__file__).resolve().parents[1]
TRAINING = ROOT / 'crates' / 'liyab-core' / 'training'
WORDS = 'embeddings.word_embeddings.weight'
REPO = 'sentence-transformers/all-MiniLM-L6-v2'
REVISION = '1110a243fdf4706b3f48f1d95db1a4f5529b4d41'
WEIGHTS_SHA256 = '53aa51172d142c89d9012cce15ae4d6cc0ca6895895114379cacb4fab128d9db'
FILES = ('model.safetensors', 'vocab.txt', 'config.json')


@dataclass(frozen=True)
class Network:
    """Where a network comes from, what it was taught, and the file Liyab reads."""
    name: str
    repo: str
    revision: str
    weights_sha256: str
    delta: Path
    out: Path
    pinned: Path
    taught_in: str
    steps: bool


ENCODER = Network('encoder', REPO, REVISION, WEIGHTS_SHA256, TRAINING / 'encoder.delta', ROOT / 'assets' / 'lia-sense.bin',
                  ROOT / 'scratch' / 'sense-source', 'Round 20', steps=False)
JUDGE = Network('judge', 'cross-encoder/ms-marco-MiniLM-L6-v2', '233902d25c440f23af6f7d6e94d2946bac0bee0a', '821d1aa69520101d6e0737f78a042ae25b19e5cb9160701909d10434f4aeb0ae',
                TRAINING / 'judge.delta', ROOT / 'assets' / 'lia-check.bin', ROOT / 'scratch' / 'judge-source', 'Round 22',
                steps=True)


def fetch(network: Network) -> None:
    network.pinned.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        target = network.pinned / name
        if target.exists():
            continue
        url = f'https://huggingface.co/{network.repo}/resolve/{network.revision}/{name}'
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


def write_delta(base: dict, taught: dict, network: Network) -> None:
    """How far each weight moved, in steps of half the middle move of its tensor: a whole number from -127 to 127.
    Of the list of words only those that moved are kept, about one in ten."""
    entries, chunks = [], []
    for name in sorted(taught):
        moved = taught[name].astype(np.float64) - base[name].astype(np.float64)
        rows = None
        if name.endswith(WORDS):
            rows = np.flatnonzero(np.abs(moved).max(axis=1) > 2e-4).astype('<u4')
            moved = moved[rows]
        step = float(np.float32(0.5 * np.sqrt((moved ** 2).mean()) + 1e-12))
        steps = np.clip(np.rint(moved / step), -127, 127).astype(np.int8)
        entries.append(dict(name=name, shape=list(steps.shape), step=step, rows=None if rows is None else len(rows)))
        if rows is not None:
            chunks.append(rows.tobytes())
        chunks.append(steps.tobytes())
    header = json.dumps(dict(base=network.repo, revision=network.revision, weights_sha256=network.weights_sha256,
                             tensors=entries)).encode('utf-8')
    packed = lzma.compress(b''.join(chunks), format=lzma.FORMAT_XZ, preset=9 | lzma.PRESET_EXTREME)
    network.delta.write_bytes(b'LDEL0001' + struct.pack('<I', len(header)) + header + packed)
    print(f'{network.delta}: {network.delta.stat().st_size:,} bytes, {len(entries)} tensors')


def with_delta(base: dict, network: Network) -> tuple[dict, str]:
    """The pinned weights with the steps added, and the name of the result: the SHA-256 of both together."""
    raw = network.delta.read_bytes()
    if raw[:8] != b'LDEL0001':
        raise SystemExit(f'{network.delta} is not a file of steps')
    size = struct.unpack('<I', raw[8:12])[0]
    header = json.loads(raw[12:12 + size])
    if header['weights_sha256'] != network.weights_sha256:
        raise SystemExit(f'{network.delta} was made from other weights: {header["weights_sha256"]}')
    data, at, found = lzma.decompress(raw[12 + size:]), 0, {}
    for entry in header['tensors']:
        name, shape, rows = entry['name'], entry['shape'], None
        if entry['rows'] is not None:
            rows = np.frombuffer(data, dtype='<u4', count=entry['rows'], offset=at)
            at += 4 * entry['rows']
        count = int(np.prod(shape))
        moved = np.frombuffer(data, dtype=np.int8, count=count, offset=at).reshape(shape).astype(np.float32)
        at += count
        weights = base[name].astype(np.float32).copy()
        moved = moved * np.float32(entry['step'])
        if rows is None:
            weights += moved
        else:
            weights[rows] += moved
        found[name] = weights
    if at != len(data):
        raise SystemExit(f'{network.delta} holds more than its list says')
    return found, hashlib.sha256(network.weights_sha256.encode() + raw).hexdigest()


def in_steps(table: np.ndarray) -> bytes:
    """A table with every number as one of 255 steps: the size of a step for each row, and then the steps."""
    table = table.astype(np.float32)
    step = np.abs(table).max(axis=1) / 127.0
    step[step == 0] = 1.0
    steps = np.clip(np.rint(table / step[:, None]), -127, 127).astype(np.int8)
    return step.astype('<f4').tobytes() + steps.tobytes()


def is_a_table(name: str, shape: tuple) -> bool:
    """What is multiplied or looked up by the row, and large: the words and the weights of the layers."""
    return len(shape) == 2 and shape[0] > 2 and not any(part in name for part in ('LayerNorm', 'position', 'token_type'))


def write(out: Path, found: dict, vocab: bytes, config: dict, header_extra: dict, steps: bool = False) -> None:
    entries, chunks, offset = [], [], 0
    for name in sorted(found):
        entry = dict(name=name, shape=list(found[name].shape), offset=offset)
        if steps and is_a_table(name, found[name].shape):
            entry['steps'] = True
            chunk = in_steps(found[name])
        else:
            chunk = found[name].astype('<f2').tobytes()
        entries.append(entry)
        chunks.append(chunk)
        offset += len(chunk)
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
        handle.write(b'LSEN0002' if steps else b'LSEN0001')
        handle.write(struct.pack('<I', len(encoded)))
        handle.write(encoded)
        for chunk in chunks:
            handle.write(chunk)
        handle.write(vocab)
    print(f'{out}: {out.stat().st_size:,} bytes, {len(entries)} tensors, SHA-256 '
          f'{hashlib.sha256(out.read_bytes()).hexdigest()}')


def make(network: Network, source: Path | None, taught: Path | None, out: Path | None, untaught: bool) -> None:
    """The pinned files, the steps of the teaching, and from both the file that Liyab reads."""
    if source is None:
        fetch(network)
        source = network.pinned
    digest = hashlib.sha256((source / 'model.safetensors').read_bytes()).hexdigest()
    if digest != network.weights_sha256:
        raise SystemExit(f'model.safetensors is not the pinned file of the {network.name}: {digest}')
    config = json.loads((source / 'config.json').read_text(encoding='utf-8'))
    found = tensors(source / 'model.safetensors')
    if taught:
        write_delta(found, tensors(taught / 'model.safetensors'), network)
    name = network.repo
    if network.delta.exists() and not untaught:
        found, digest = with_delta(found, network)
        name = f'{network.repo}, taught by Liyab in {network.taught_in}'
    write(out or network.out, found, (source / 'vocab.txt').read_bytes(), config,
          dict(source=name, revision=network.revision, licence='Apache-2.0', weights_sha256=digest), steps=network.steps)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--from', dest='source', type=Path, help='a folder with the three files of the encoder')
    parser.add_argument('--judge-from', type=Path, help='a folder with the three files of the judge')
    parser.add_argument('--taught', type=Path, help='the folder of a taught encoder, to write the steps from')
    parser.add_argument('--judge-taught', type=Path, help='the folder of a taught judge, to write the steps from')
    parser.add_argument('--untaught', action='store_true', help='leave the steps out: the networks as they were pinned')
    parser.add_argument('--checker', type=Path, help='trained weights of a judge that is studied')
    parser.add_argument('--base', type=Path, help='the folder of its starting model')
    parser.add_argument('--out', type=Path, help='where to write the file, if not into assets')
    args = parser.parse_args()
    if args.checker:
        if not args.base or not args.out:
            raise SystemExit('--checker needs --base, the folder of its starting model, and --out')
        raw = args.checker.read_bytes()
        source = json.loads((args.base / 'SOURCE.json').read_text(encoding='utf-8'))
        write(args.out, tensors(args.checker), (args.base / 'vocab.txt').read_bytes(),
              json.loads((args.base / 'config.json').read_text(encoding='utf-8')),
              dict(source=f"A judge under study, taught from {source['repo']}", revision=source['revision'],
                   licence='Apache-2.0', weights_sha256=hashlib.sha256(raw).hexdigest()), steps=True)
        return
    only_encoder, only_judge = args.source or args.taught, args.judge_from or args.judge_taught
    if only_encoder or not only_judge:
        make(ENCODER, args.source, args.taught, args.out, args.untaught)
    # Without the steps of its teaching the judge is of no use: it was made to judge pages of the web.
    if only_judge or (not only_encoder and JUDGE.delta.exists()):
        make(JUDGE, args.judge_from, args.judge_taught, args.out, args.untaught)


if __name__ == '__main__':
    main()
