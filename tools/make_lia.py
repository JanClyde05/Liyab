"""Build Lia's offline voice bank. Python 3.10+, kokoro-onnx 0.6.1, scipy, soundfile.

    PYTHON tools/make_lia.py MODEL            records what has no recording yet, packs the bank
    PYTHON tools/make_lia.py MODEL --say X    prints how the line X is given to the voice

MODEL is the folder of kokoro-v1.0.onnx and voices-v1.0.bin. No network or speech API.
Only this build tool needs Kokoro. The player in Liyab is native Rust.

A recording is kept in scratch/lia-ogg under the mark of what was said and how, so a line
that did not change is not recorded again. `tools/check_voice.py` then listens to the bank.
"""
import hashlib
import io
import json
from pathlib import Path
import re
import struct
import sys

import numpy as np
import onnxruntime as ort
import soundfile as sf
from scipy.signal import resample_poly
from kokoro_onnx import Kokoro

from lia_words import BANK, NAME, ROOT, SOUND, WORDS, lines, speak_as

CACHE = ROOT / 'scratch' / 'lia-ogg'


def sounds(tts, words):
    """A line with one of her names in it, as sounds. The rest is turned to sounds the usual
    way, piece by piece, and the name is put between them as it is said in Tagalog."""
    out = ''
    parts = NAME.split(words)
    for n, part in enumerate(parts):
        if n % 2:
            out += SOUND[part]
            continue
        if part.startswith("'s"):
            # Lia's: the s of belonging is a z after a vowel.
            out += 'z'
            part = part[2:]
        marks = re.match(r'[!?.,;:]*', part).group(0)
        out += marks
        part = part[len(marks):]
        if not part.strip():
            out += ' ' if part else ''
            continue
        if part[0].isspace() and out:
            out += ' '
        out += tts.tokenizer.phonemize(part.strip(), 'en-us')
        if part[-1].isspace():
            out += ' '
    return out.strip()


def said(tts, text):
    """What goes to the voice for a caption, and whether it is sounds or words."""
    words = speak_as(text)
    if NAME.search(words):
        return sounds(tts, words), True
    return words, False


def render(tts, words, speed, phonemes):
    pcm, hz = tts.create(words, voice='af_heart', speed=speed, lang='en-us', is_phonemes=phonemes)
    if hz != 24000:
        raise ValueError(f'Unexpected rate: {hz}')
    # A little brighter than Rami. Keep the same model and the same speaker throughout.
    pcm = resample_poly(pcm, 100, 110)
    hot = np.flatnonzero(abs(pcm) > 0.008)
    if not hot.size:
        raise ValueError(f'Empty speech: {words}')
    pcm = pcm[max(0, hot[0]-1440):hot[-1]+3840].copy()
    pcm[:192] *= np.linspace(0, 1, 192)
    pcm[-192:] *= np.linspace(1, 0, 192)
    pcm *= 0.85 / abs(pcm).max()
    data = io.BytesIO()
    sf.write(data, pcm, hz, format='OGG', subtype='VORBIS', compression_level=0.52)
    return data.getvalue()


def voice(model):
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 3
    opts.inter_op_num_threads = 1
    session = ort.InferenceSession(str(model/'kokoro-v1.0.onnx'), opts, providers=['CPUExecutionProvider'])
    return Kokoro.from_session(session, str(model/'voices-v1.0.bin'))


def main(model):
    CACHE.mkdir(exist_ok=True, parents=True)
    tts = voice(model)
    index = {}
    body = bytearray()
    total = 0
    made = 0
    for key, text in lines():
        words, phonemes = said(tts, text)
        speed = (0.945, 0.96, 0.95, 0.94)[sum(map(ord, key)) % 4] if '/' in key else 0.98
        how = 'sounds-1' if phonemes else 'heart-1.1'
        digest = hashlib.sha256(f'{how}/{speed}/{words}'.encode()).hexdigest()
        file = CACHE / (digest+'.ogg')
        if not file.is_file():
            file.write_bytes(render(tts, words, speed, phonemes))
            made += 1
        data = file.read_bytes()
        samples, rate = sf.read(io.BytesIO(data))
        if key == 'hello':
            sf.write(ROOT / 'docs' / 'lia.wav', samples, rate)
        if key == 'name':
            sf.write(ROOT / 'docs' / 'lia-names.wav', samples, rate)
        duration = len(samples)/rate
        assert np.isfinite(samples).all() and abs(samples).max() < 1
        assert 0.35 < duration < 45 and rate == 24000 and np.std(samples) > 0.009, (key, duration)
        assert key not in index
        index[key] = [len(body), len(data), len(samples), text]
        body.extend(data)
        total += duration
        print(f'{len(index):4}  {key:34} {duration:5.2f} s', flush=True)
    head = json.dumps(index, ensure_ascii=False).encode()
    pack = struct.pack('<I', len(head)) + head + body
    if not BANK.exists() or BANK.read_bytes() != pack:
        BANK.write_bytes(pack)
    short = {key: entry[3] for key, entry in index.items() if '/' not in key}
    written = json.dumps(short, ensure_ascii=False, indent=1, sort_keys=True) + '\n'
    WORDS.write_text(written, encoding='utf-8', newline='\n')
    print(f'{len(index)} clips, {made} recorded now, {total:.1f} seconds in {len(pack)} bytes')


if __name__ == '__main__':
    folder = Path(sys.argv[1])
    if len(sys.argv) > 3 and sys.argv[2] == '--say':
        engine = voice(folder)
        for line in sys.argv[3:]:
            print(line)
            print('   ', *said(engine, line))
    else:
        main(folder)
