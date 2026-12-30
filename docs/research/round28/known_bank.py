"""The signs of the bank of answers, counted in Python as `crates/liyab-core/src/tutor/known.rs` counts them, and the tools that add
answers to the bank (Round 28).

    python -B known_bank.py check CORE            the signs of evaluation/known-reference.json, worked out anew
    python -B known_bank.py add CORE NEW.json     adds entries [{"q": [form, ...], "a": answer, "t": title}, ...] to answers/known.tsv
    python -B known_bank.py tidy CORE             takes out the second forms that ask for something else, after every add
    python -B known_bank.py numbers CORE OLD.tsv OLD.bin FORMS.json ROWS.npy
                                                  writes answers/known.bin anew: old rows are kept, new forms get theirs from an encoder
    python -B known_bank.py reference CORE        works the signs of the reference out anew, after the bank has grown

CORE is the folder crates/liyab-core. A word that stands in few of the stored questions tells more, so the counts change with the
bank, and the reference has to be written anew with it.
"""

from collections import Counter
import hashlib
import json
import math
from pathlib import Path
import re
import sys

import numpy as np

FRAMES_FROM, FRAMES_TO = 12, 32


def read_entries(path):
    """The entries of the bank: title, forms, answer, and what else a line holds."""
    entries = []
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            if not line.startswith("#"):
                entries.append(line.rstrip("\n").split("\t"))
    return entries


class Picker:
    """The lists of words and the net of training/known.json, and how often each word stands in the bank."""

    def __init__(self, core):
        self.core = Path(core)
        self.file = json.loads((self.core / "training" / "known.json").read_text(encoding="utf-8"))
        self.little = set(self.file["little"].split(" "))
        self.names = set(self.file["names"].split(" "))
        self.endings = self.file["endings"].split(" ")
        self.same_as = self.file["same_as"]
        self.frames = [[phrase.split(" ") for phrase in phrases.split("|")] for _, phrases in self.file["frames"]]
        self.forms = [form for entry in read_entries(self.core / "answers" / "known.tsv") for form in entry[1].split("|")]
        self.counts = Counter()
        for form in self.forms:
            self.counts.update(set(self.told_words(form)))

    def flat_words(self, text):
        words, word = [], ""
        for letter in text.lower() + " ":
            of_a_word = letter.isascii() and (letter.islower() or letter.isdigit()) or letter in "+#"
            if of_a_word or word and letter in ".-":
                word += letter
            elif word:
                flat = word.rstrip("-.").replace("-", "")
                if flat:
                    words.append(flat)
                word = ""
        return words

    def stem(self, word):
        if len(word) <= 3 or any(letter.isdigit() for letter in word):
            return word
        for ending in self.endings:
            if word.endswith(ending) and len(word) - len(ending) >= 3:
                return word[: len(word) - len(ending)]
        return word

    def told_words(self, text):
        told = []
        for word in self.flat_words(text):
            if word not in self.little:
                stem = self.stem(word)
                told.append(self.same_as.get(word) or self.same_as.get(stem) or stem)
        return told

    def names_of(self, text):
        return {word for word in self.flat_words(text) if any(letter.isdigit() for letter in word) or word in self.names}

    def frames_of(self, text):
        words = [word.strip(".") for word in re.split(r"[^a-z0-9.+#]", text.lower()) if word]

        def fits(word, wanted):
            return word.startswith(wanted[:-1]) if wanted.endswith("*") else word == wanted

        def stands(phrase):
            return any(all(fits(word, wanted) for word, wanted in zip(words[at:], phrase)) for at in range(len(words) - len(phrase) + 1))

        return [any(stands(phrase) for phrase in phrases) for phrases in self.frames]

    def is_of_rust(self, text):
        words = self.flat_words(text)
        named = any(word.startswith(("rust", "crate")) or word in ("cargo", "tokio", "serde", "clippy") for word in words)
        return named or any(one == "borrow" and two == "checker" for one, two in zip(words, words[1:]))

    def weight(self, word):
        return math.log(len(self.forms) / (1.0 + self.counts.get(word, 0)))

    def told_by(self, asked, stored):
        joined = "".join(stored)
        whole = there = missed = 0.0
        for word in set(asked):
            weight = self.weight(word)
            whole += weight
            if word in stored or len(word) >= 5 and word in joined:
                there += weight
            else:
                missed = max(missed, weight)
        return (there / whole if whole > 0 else 1.0), missed

    def signs(self, question, stored, near, others, second, hers):
        told, told_there = self.told_words(question), self.told_words(stored)
        share_of_asked, missing_in_stored = self.told_by(told, told_there)
        share_of_stored, missing_in_asked = self.told_by(told_there, told)
        names, names_there = self.names_of(question), self.names_of(stored)
        words, words_there = len(question.split()), len(stored.split())
        out = [
            near, near - others[0], near - others[1], second, share_of_asked, share_of_stored, missing_in_stored, missing_in_asked,
            float(len(names - names_there)), float(len(names_there - names)), math.log1p(words), words / max(1.0, words_there),
        ]
        frames = [float(here) - float(there) for here, there in zip(self.frames_of(question), self.frames_of(stored))]
        out += frames
        out += [sum(abs(frame) for frame in frames), float(self.is_of_rust(question)), hers]
        return out

    def chance(self, signs):
        file = self.file
        scaled = np.clip((np.array(signs) - np.array(file["middle"])) / np.array(file["spread"]), -6, 6)
        inside = np.maximum(np.array(file["units"]) @ scaled + np.array(file["unit_bias"]), 0.0)
        return float(1 / (1 + math.exp(-(float(inside @ np.array(file["worth"])) + file["bias"]))))


def reference_path(core):
    return Path(core) / "evaluation" / "known-reference.json"


def check(core, write=False):
    """The signs of the reference anew. How far any of them is from what stands there."""
    picker = Picker(core)
    reference = json.loads(reference_path(core).read_text(encoding="utf-8"))
    most = 0.0
    for case in reference["cases"]:
        signs = picker.signs(case["question"], case["stored"], case["near"], case["others"], case["second"], case["hers"])
        most = max([most] + [abs(one - other) for one, other in zip(signs, case["signs"])])
        most = max(most, abs(picker.chance(signs) - case["chance"]))
        if write:
            case["signs"] = [round(sign, 5) for sign in signs]
            case["chance"] = round(picker.chance(signs), 5)
    print(len(reference["cases"]), "cases, forms", reference["forms"], "in the reference and", len(picker.forms), "in the bank; the largest difference", round(most, 5))
    if write:
        reference["forms"] = len(picker.forms)
        text = json.dumps(reference, ensure_ascii=False, indent=1) + "\n"
        reference_path(core).write_text(text, encoding="utf-8", newline="\n")


# Words that say little of a thing: a form that has lost only these still asks for the same.
SOFT = set(
    "connect code use work test check modul module sensor make need best much what mean fix trouble troubl explain example basic tutorial guide "
    "beginn project board kit system electronic electr circuit versus used type price cost program good know tell possible".split()
)
# Names that nearly every question has, and words that are a name only elsewhere: the CAN bus, the language C.
NO_NAME_OF_ITS_OWN = set("can c motor relay speaker two arduino rust esp32 led usb pwm".split())


def is_no_form(picker, first, title, form):
    """Whether a second way of asking has lost what the first one is about, or is an answer and no question.

    The teacher was asked for another short way to type the same. For "why is my ground wire sparking" it gave "check ground", for "how to read a
    gpio pin in stm32" it gave "pin state", and for "how to set up esp32 on arduino ide" it gave "use board manager". Whoever typed these got an
    answer to something else."""
    told_first = set(picker.told_words(first)) | set(picker.told_words(title))
    told_form = set(picker.told_words(form))
    if not told_form:
        return True
    shares = bool(told_first & told_form) or any(len(one) >= 4 and (one in other or other in one) for one in told_form for other in told_first)
    names_form = picker.names_of(form) - NO_NAME_OF_ITS_OWN
    names_first = picker.names_of(first) - NO_NAME_OF_ITS_OWN
    if not shares and not picker.names_of(form) and len(told_form) <= 3:
        return True
    if names_first - names_form and not names_form and len(told_form) <= 3:
        return True
    if len(told_form) > 2 or not shares or not told_form <= told_first | SOFT:
        return False
    lost = set(picker.told_words(first)) - told_form - SOFT
    return any(picker.counts[word] < 400 and not any(word in other or other in word for other in told_form) for word in lost)


def tidy(core):
    """Takes the forms out that are none (`is_no_form`). The first form of an entry is the question as it was typed, and stays."""
    picker = Picker(core)
    path = Path(core) / "answers" / "known.tsv"
    lines, gone = [], 0
    with open(path, encoding="utf-8") as handle:
        for line in handle:
            if line.startswith("#"):
                lines.append(line.rstrip("\n"))
                continue
            fields = line.rstrip("\n").split("\t")
            forms = fields[1].split("|")
            kept = forms[:1] + [form for form in forms[1:] if not is_no_form(picker, forms[0], fields[0], form)]
            gone += len(forms) - len(kept)
            lines.append("\t".join([fields[0], "|".join(kept), *fields[2:]]))
    path.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")
    print(gone, "forms taken out")


def add(core, new_path):
    """Adds what is new. A form that is there already is left out, and an entry without a form of its own as well."""
    path = Path(core) / "answers" / "known.tsv"
    seen = {form for entry in read_entries(path) for form in entry[1].split("|")}
    lines, forms_added = [], []
    for entry in json.loads(Path(new_path).read_text(encoding="utf-8")):
        forms = [form for form in dict.fromkeys(entry["q"]) if form not in seen and "|" not in form and "\t" not in form]
        if not forms or entry["q"][0] not in forms:
            continue
        seen.update(forms)
        forms_added.extend(forms)
        lines.append("\t".join([entry["t"], "|".join(forms), entry["a"]]))
    with open(path, "a", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(lines) + "\n")
    out = Path(new_path).with_suffix(".forms.json")
    out.write_text(json.dumps(forms_added, ensure_ascii=False), encoding="utf-8")
    print(len(lines), "entries and", len(forms_added), "forms added;", out)


def row_of(vector):
    """The numbers of one form, two of them in a byte, as `Coarse::write` of liyab-sense writes them."""
    most = float(np.abs(vector).max())
    step = np.float32(most / 7.0) if most > 0 else np.float32(1.0)
    steps = (np.floor(np.abs(vector / step) + 0.5) * np.sign(vector)).astype(np.int16) + 7
    first, second = steps[:192].astype(np.uint8), steps[192:].astype(np.uint8)
    return np.float32(step).tobytes() + (first | (second << 4)).astype(np.uint8).tobytes()


def numbers(core, old_tsv, old_bin, forms_path, rows_path):
    """Writes answers/known.bin for the bank as it stands now. What was there before keeps its row, and the new forms get theirs from an
    encoder. So entries may be added, taken out and put in another order."""
    raw = Path(old_bin).read_bytes()
    length = int.from_bytes(raw[8:12], "little")
    header = json.loads(raw[12 : 12 + length].decode("utf-8"))
    body = raw[12 + length :]
    old_forms = [form for entry in read_entries(old_tsv) for form in entry[1].split("|")]
    assert len(body) == len(old_forms) * 196, (len(body) // 196, len(old_forms))
    rows = {form: body[at * 196 : at * 196 + 196] for at, form in enumerate(old_forms)}
    for form, vector in zip(json.loads(Path(forms_path).read_text(encoding="utf-8")), np.load(rows_path).astype(np.float32)):
        rows.setdefault(form, row_of(vector))
    forms = [form for entry in read_entries(Path(core) / "answers" / "known.tsv") for form in entry[1].split("|")]
    missing = [form for form in forms if form not in rows]
    if missing:
        raise SystemExit(f"{len(missing)} forms have no numbers, the first: {missing[:3]}")
    digest = hashlib.sha256()
    for form in forms:
        digest.update(form.encode("utf-8") + b"\n")
    header["texts"] = digest.hexdigest()
    encoded = json.dumps(header, separators=(",", ":")).encode("utf-8")
    path = Path(core) / "answers" / "known.bin"
    path.write_bytes(raw[:8] + len(encoded).to_bytes(4, "little") + encoded + b"".join(rows[form] for form in forms))
    print(len(forms), "rows,", round(path.stat().st_size / 1e6, 1), "MB")


if __name__ == "__main__":
    task = sys.argv[1]
    if task == "check":
        check(sys.argv[2])
    elif task == "reference":
        check(sys.argv[2], write=True)
    elif task == "add":
        add(sys.argv[2], sys.argv[3])
    elif task == "tidy":
        tidy(sys.argv[2])
    elif task == "numbers":
        numbers(*sys.argv[2:7])
