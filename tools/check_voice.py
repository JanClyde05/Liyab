"""Listens to Lia's recordings with a speech recogniser, and keeps what it heard.

    PYTHON tools/check_voice.py MODELS            hears every recording that was not heard yet
    PYTHON tools/check_voice.py MODELS rust- esp-  only those whose name begins so
    PYTHON tools/check_voice.py MODELS --model small.en
                                                  with another model than `small`: the one for
                                                  English alone hears the sentences as well, and
                                                  cannot hear the two names as Tagalog
    python tools/check_voice.py --check           hears nothing: says whether every recording
                                                  in the bank was heard as it is there, and
                                                  says the words of its caption

Whoever makes the voice may not be able to hear it. A recogniser (faster-whisper, run on
this computer, no network) writes down each recording as it is in `assets/lia.bank`, the
file the program plays from, and what it wrote is compared with the caption word by word.
A line that comes back with other words is one to listen to.

What was heard is kept in `assets/lia-heard.json`: for each recording the mark of its bytes,
what the recogniser wrote, and how alike that is to the caption, from nothing to one. A
recording is heard once; when it is made again its mark changes and it is heard again.
`--check` needs no recogniser and takes a second. It fails when a recording was never
heard, was heard in another shape than it has now, or is less than ALIKE like its caption
and is not among those judged one by one in `assets/lia-by-ear.json` (the recording, its
mark, and why it is right although the recogniser wrote something else).

The two names are checked on their own, in the recording `name`: set to Tagalog, the
recogniser should write Lia (or Liya) and Liyab.

PYTHON is one with faster-whisper; MODELS is the folder its models are kept in.
"""
import hashlib
import io
import json
import sys
from pathlib import Path

from lia_words import ROOT, alike, bank, words

HEARD = ROOT / 'assets' / 'lia-heard.json'
BY_EAR = ROOT / 'assets' / 'lia-by-ear.json'
# How alike what was heard and what was meant have to be, from nothing to one.
ALIKE = 0.86


def mark(data):
    return hashlib.sha256(data).hexdigest()[:20]


def load(path):
    return json.loads(path.read_text(encoding='utf8')) if path.is_file() else {}


def names_right(heard):
    """Both names, as a recogniser set to Tagalog writes them."""
    said = words(heard)
    return 'lia' in said and 'liyab' in said


def judge(clips, heard, by_ear):
    """What is wrong with the bank, as lines to print. Empty when all is well."""
    wrong = []
    for key, (data, _, text) in clips.items():
        entry = heard.get(key)
        if entry is None:
            wrong.append(f'{key}: was never heard')
            continue
        if entry['mark'] != mark(data):
            wrong.append(f'{key}: was heard in another shape than it has now')
            continue
        if key == 'name':
            if not names_right(entry['tagalog']):
                wrong.append(f"name: the names were heard as: {entry['tagalog']}")
            continue
        score, differ = alike(text, entry['heard'])
        excused = by_ear.get(key, {}).get('mark') == entry['mark']
        if score < ALIKE and not excused:
            wrong.append(f"{key}: {score:.2f} alike. Meant: {text} Heard: {entry['heard']} ({'; '.join(differ)})")
    for key in heard:
        if key not in clips:
            wrong.append(f'{key}: was heard, and is not in the bank any more')
    return wrong


def listen(models, only, name='small'):
    from faster_whisper import WhisperModel
    model = WhisperModel(name, device='cpu', compute_type='int8', download_root=str(models), local_files_only=True)
    clips = bank()
    heard = {key: entry for key, entry in load(HEARD).items() if key in clips}
    todo = [key for key, (data, _, _) in clips.items()
            if heard.get(key, {}).get('mark') != mark(data) and (not only or key.startswith(tuple(only)))]
    if name.endswith('.en') and 'name' in todo:
        # A model for English alone cannot be set to Tagalog.
        todo.remove('name')
        print('The two names are left unheard: they need the model of all languages, `small`.', flush=True)
    print(f'{len(clips)} recordings in the bank, {len(todo)} to hear with the model {name}', flush=True)
    for n, key in enumerate(todo, 1):
        data, samples, text = clips[key]
        # The caption is not given as a hint: a hint makes a recogniser write what it expects.
        parts, _ = model.transcribe(io.BytesIO(data), language='en', beam_size=5, condition_on_previous_text=False)
        said = ' '.join(part.text.strip() for part in parts)
        entry = {'mark': mark(data), 'heard': said}
        if name != 'small':
            # Which model heard it, when it was not the usual one.
            entry['by'] = name
        if key == 'name':
            parts, _ = model.transcribe(io.BytesIO(data), language='tl', beam_size=5)
            entry['tagalog'] = ' '.join(part.text.strip() for part in parts)
        score, differ = alike(text, said)
        entry['alike'] = round(score, 3)
        heard[key] = entry
        flag = '' if score >= ALIKE or key == 'name' else '   <-- ' + '; '.join(differ)
        print(f'{n:4}/{len(todo)}  {key:34} {score:.2f}{flag}', flush=True)
        if n % 20 == 0:
            HEARD.write_text(json.dumps(heard, ensure_ascii=False, indent=1), encoding='utf8')
    HEARD.write_text(json.dumps(heard, ensure_ascii=False, indent=1), encoding='utf8')
    return clips, heard


def main(args):
    if args and args[0] == '--check':
        clips, heard = bank(), load(HEARD)
    elif args:
        rest = args[1:]
        name = 'small'
        if '--model' in rest:
            at = rest.index('--model')
            name = rest[at + 1]
            rest = rest[:at] + rest[at + 2:]
        clips, heard = listen(Path(args[0]), rest, name)
    else:
        print(__doc__)
        return 2
    wrong = judge(clips, heard, load(BY_EAR))
    for line in wrong:
        print(line)
    scores = [alike(text, heard[key]['heard'])[0] for key, (_, _, text) in clips.items()
              if key in heard and key != 'name']
    if scores:
        print(f'{len(scores)} heard. Least alike {min(scores):.2f}, mean {sum(scores) / len(scores):.3f}. '
              f'{len(wrong)} to look at.')
    if 'name' in heard:
        print(f"The names, heard as Tagalog: {heard['name'].get('tagalog')}. As English: {heard['name']['heard']}.")
    return 1 if wrong else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
