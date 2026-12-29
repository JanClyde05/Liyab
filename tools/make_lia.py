"""Build Lia's offline voice bank. Python 3.10+, kokoro-onnx 0.6.1, scipy, soundfile.

    PYTHON tools/make_lia.py MODEL            records what has no recording yet, packs the bank
    PYTHON tools/make_lia.py MODEL --record   records what has no recording yet, and packs
                                              nothing: for many new lines, run until none is left
    PYTHON tools/make_lia.py MODEL --record-back
                                              the same from the last line to the first, to run
                                              beside the other and meet it in the middle
    PYTHON tools/make_lia.py MODEL --say X    prints how the line X is given to the voice

MODEL is the folder of kokoro-v1.0.onnx and voices-v1.0.bin. No network or speech API.
Only this build tool needs Kokoro. The player in Liyab is native Rust.

A recording is kept in scratch/lia-ogg under the mark of what was said and how, so a line
that did not change is not recorded again. `tools/check_voice.py` then listens to the bank.

    PYTHON tools/make_lia.py MODEL --lighter  packs the bank anew with every recording pressed
                                              harder: 260 MB and not 421. Do it when all of the
                                              bank was heard: what was heard in a recording holds
                                              for its lighter copy, which is measured against it.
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
# The same recordings as they go into a light bank. The writer gives every file another serial number, so a file that was
# made once is kept: its mark stays.
LIGHT_CACHE = ROOT / 'scratch' / 'lia-ogg-light'
# How hard a recording is pressed when it is made, and for the light bank: from nothing to one.
AS_MADE = 0.52
LIGHT = 0.8
# How far a lighter copy may be from its recording: how alike the two waves are, and by how many decibels the loudness of 24
# bands may move on average. 80 of them, measured on 28 December 2026, had 0.970 and 1.8 at the worst.
WAVES_ALIKE = 0.955
BANDS_APART = 2.5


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
    # What comes back out of the encoder is not sample for sample what went in, and a short
    # hard sound can come back louder than it went: "The buzzer on a pin." went in at 0.85
    # of full scale and came back at 1.05, which a player has to cut off (14 December 2026).
    # So a recording is read back, and one that comes back near full scale is made again
    # a little quieter.
    for loudest in (0.85, 0.72, 0.6):
        data, back = pressed(pcm * (loudest / abs(pcm).max()), hz, AS_MADE)
        if np.isfinite(back).all() and abs(back).max() < 0.98:
            break
    return data


def pressed(samples, hz, level):
    """The samples as a file, and what comes back out of it."""
    data = io.BytesIO()
    # A second at a time. Handed a long line in one piece, the Vorbis writer of
    # libsndfile runs out of stack on Windows and takes Python with it, with no word of
    # why: found on 14 December 2026, when the lines of Ask were first recorded
    # (0xC00000FD, in soundfile.write, for a line of about twenty seconds).
    with sf.SoundFile(data, mode='w', samplerate=hz, channels=1, format='OGG', subtype='VORBIS',
                      compression_level=level) as out:
        for start in range(0, len(samples), hz):
            out.write(samples[start:start + hz])
    back, _ = sf.read(io.BytesIO(data.getvalue()))
    return data.getvalue(), back


def in_bands(samples):
    """How loud each of 24 bands is, in decibels, in frames of 25 milliseconds."""
    frames = np.lib.stride_tricks.sliding_window_view(samples, 600)[::240] * np.hanning(600)
    power = np.abs(np.fft.rfft(frames, axis=1)) ** 2
    edges = np.unique(np.geomspace(2, power.shape[1] - 1, 25).astype(int))
    return np.stack([10 * np.log10(power[:, low:high].mean(axis=1) + 1e-7) for low, high in zip(edges[:-1], edges[1:])], axis=1)


def apart(samples, back):
    """How alike two waves are, and how far the loudness of their bands is apart where somebody speaks."""
    own, other = in_bands(samples), in_bands(back)
    speaks = own.max(axis=1) > own.max() - 45
    return float(np.corrcoef(samples, back)[0, 1]), float(np.abs(own - other)[speaks].mean())


def lighter(file):
    """The recording of a file pressed harder. It is made once, and measured against what it was made from."""
    light = LIGHT_CACHE / file.name
    if light.is_file():
        return light.read_bytes()
    samples, hz = sf.read(file)
    # Pressing lifts single peaks: one recording of 5,365 went over the top until it was made a third quieter.
    for quieter in (1.0, 0.9, 0.8, 0.7, 0.6):
        data, back = pressed(samples * quieter, hz, LIGHT)
        if np.isfinite(back).all() and abs(back).max() < 0.98:
            break
    else:
        raise ValueError(f'{file.name}: its lighter copy goes over the top')
    alike, decibels = apart(samples * quieter, back)
    if len(back) != len(samples) or alike < WAVES_ALIKE or decibels > BANDS_APART:
        raise ValueError(f'{file.name}: the lighter copy is {alike:.3f} alike and {decibels:.2f} dB apart')
    part = light.with_suffix('.part')
    part.write_bytes(data)
    part.replace(light)
    return data


def voice(model):
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 3
    opts.inter_op_num_threads = 1
    session = ort.InferenceSession(str(model/'kokoro-v1.0.onnx'), opts, providers=['CPUExecutionProvider'])
    return Kokoro.from_session(session, str(model/'voices-v1.0.bin'))


def clip(tts, key, text):
    """Where the recording of a line is kept, and how the line is given to the voice."""
    words, phonemes = said(tts, text)
    speed = (0.945, 0.96, 0.95, 0.94)[sum(map(ord, key)) % 4] if '/' in key else 0.98
    how = 'sounds-1' if phonemes else 'heart-1.1'
    digest = hashlib.sha256(f'{how}/{speed}/{words}'.encode()).hexdigest()
    return CACHE / (digest+'.ogg'), words, speed, phonemes


def record(model, backwards=False):
    """Records every line that has no recording yet, and nothing else: no bank is packed.

    Hundreds of new lines in one go ended the voice without a word on 14 December 2026,
    twenty lines in. So the lines that are missing are recorded here first, the voice is
    started afresh every so often, and a run that is cut short is simply run again: what
    it recorded is kept. The number of lines still missing is what the run ends with.
    """
    CACHE.mkdir(exist_ok=True, parents=True)
    tts = voice(model)
    missing = [(key, text) for key, text in lines() if not clip(tts, key, text)[0].is_file()]
    if backwards:
        # A second run beside the first takes the lines from the other end.
        missing.reverse()
    print(f'{len(missing)} lines have no recording yet', flush=True)
    made = 0
    for n, (key, text) in enumerate(missing, 1):
        file, words, speed, phonemes = clip(tts, key, text)
        if file.is_file():
            # Another run has recorded it in the meantime.
            continue
        made += 1
        if made % 12 == 0:
            # A voice that has spoken for a while is let go, and a new one started.
            del tts
            tts = voice(model)
        data = render(tts, words, speed, phonemes)
        part = file.with_suffix('.part')
        part.write_bytes(data)
        part.replace(file)
        print(f'{n:4}/{len(missing)}  {key:34} {len(data)} bytes', flush=True)
    return 0


def carry_over(marks):
    """What was heard in a recording, and what was judged by ear, holds for its lighter copy: the marks go over to it."""
    for name in ('lia-heard.json', 'lia-by-ear.json'):
        path = ROOT / 'assets' / name
        if not path.is_file():
            continue
        entries = json.loads(path.read_text(encoding='utf8'))
        went = 0
        for key, (as_made, light) in marks.items():
            entry = entries.get(key)
            if entry and entry.get('mark') == as_made:
                entry['mark'] = light
                entry['heard_in'] = as_made
                went += 1
        path.write_text(json.dumps(entries, ensure_ascii=False, indent=1), encoding='utf8')
        print(f'{name}: {went} marks went over', flush=True)


def main(model, light=False):
    CACHE.mkdir(exist_ok=True, parents=True)
    if light:
        LIGHT_CACHE.mkdir(exist_ok=True, parents=True)
    tts = voice(model)
    marks = {}
    index = {}
    body = bytearray()
    total = 0
    made = 0
    for key, text in lines():
        file, words, speed, phonemes = clip(tts, key, text)
        if not file.is_file():
            file.write_bytes(render(tts, words, speed, phonemes))
            made += 1
        data = file.read_bytes()
        if light:
            as_made = data
            data = lighter(file)
            marks[key] = [hashlib.sha256(one).hexdigest()[:20] for one in (as_made, data)]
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
    if light:
        carry_over(marks)
    print(f'{len(index)} clips, {made} recorded now, {total:.1f} seconds in {len(pack)} bytes')


if __name__ == '__main__':
    folder = Path(sys.argv[1])
    if len(sys.argv) > 3 and sys.argv[2] == '--say':
        engine = voice(folder)
        for line in sys.argv[3:]:
            print(line)
            print('   ', *said(engine, line))
    elif len(sys.argv) > 2 and sys.argv[2] in ('--record', '--record-back'):
        sys.exit(record(folder, backwards=sys.argv[2] == '--record-back'))
    else:
        main(folder, light='--lighter' in sys.argv[2:])
