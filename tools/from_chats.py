"""Turns saved chats with Lia into a list to learn from.

    python tools/from_chats.py "My chats with Lia.jsonl" [more of them] [--out LIST.tsv]
    python tools/from_chats.py --check

Liyab keeps every chat on the computer of the student and sends nothing. Whoever wants to help saves a copy, in Ask under History, with a name that ends
in .jsonl, and hands the file over. This makes one list of all such files: each question once, with what Lia said, and those first that she has to learn
from, the ones marked "Not this", then those she had no answer to, then her guesses. Addresses, long numbers and the answers themselves are left out.

The list is what a round of training begins with: each question is read beside its answer and graded, and then it goes where the older ones are
(training/taught.tsv, answers/asked.tsv, or a list that stays sealed for the next exam, drawn by chance before anybody reads it).
"""

import argparse
import json
import re
import sys
from pathlib import Path

STOPS = {"ask/unknown", "ask/nothing-near"}
ASKS_BACK = {"ask/which-one", "ask/in-a-lesson", "ask/coach-clarify"}
ORDER = ["not this", "no answer", "asked back", "a guess", "said", "it helped"]


def without_addresses(said):
    """A question as it may be kept: no address of a person, no web address with a name in it, and no number as long as that of a phone."""
    said = re.sub(r"[\w.+-]+@[\w-]+\.[\w.]+", "(address)", said)
    said = re.sub(r"https?://\S+", "(web address)", said)
    return re.sub(r"\+?\d[\d ()-]{8,}\d", "(number)", said).replace("\t", " ").strip()


def what_came(row):
    """How she did at a question, by the mark of the student first and by her own voice behind it."""
    if row.get("helped") is not None:
        return "it helped" if row["helped"] else "not this"
    answer = row.get("answer") or {}
    voice = answer.get("voice") or ""
    if voice in STOPS:
        return "no answer"
    if voice in ASKS_BACK:
        return "asked back"
    return "a guess" if answer.get("guess") else "said"


def gathered(lines):
    """Every question once, with the worst that came of it and how often it was asked."""
    found = {}
    for line in lines:
        try:
            row = json.loads(line)
        except ValueError:
            continue
        asked = without_addresses(str(row.get("asked") or ""))
        if not asked:
            continue
        answer = row.get("answer") or {}
        key = " ".join(re.findall(r"\w+", asked.lower()))
        new = {"asked": asked, "came": what_came(row), "title": answer.get("title") or "", "voice": answer.get("voice") or "", "board": row.get("board") or "", "times": 1}
        old = found.get(key)
        if old is None:
            found[key] = new
            continue
        new["times"] = old["times"] + 1
        found[key] = new if ORDER.index(new["came"]) < ORDER.index(old["came"]) else {**old, "times": new["times"]}
    return sorted(found.values(), key=lambda one: (ORDER.index(one["came"]), -one["times"], one["asked"]))


def as_table(rows):
    lines = ["question\twhat came of it\ttimes\tboard\twhat she said\tvoice"]
    lines += ["\t".join([row["asked"], row["came"], str(row["times"]), row["board"], row["title"].replace("\t", " "), row["voice"]]) for row in rows]
    return "\n".join(lines) + "\n"


def check():
    """Four chats, as Liyab writes them, and what has to come of them."""
    said = [
        {"at": 1, "board": "pico", "asked": "servo code", "answer": {"title": "Servo: wires and code", "voice": "ask/wire-servo"}, "helped": True},
        {"at": 2, "board": "pico", "asked": "Servo code?", "answer": {"title": "A servo that shakes", "voice": "ask/servo-shakes", "guess": True}, "helped": False},
        {"at": 3, "board": "pico", "asked": "mail ana@example.com or +63 900 000 0000", "answer": {"title": "I have no note on that yet", "voice": "ask/unknown"}},
        {"at": 4, "board": "pico", "asked": "what is a pin", "answer": {"title": "Pins", "voice": "ask/pins"}},
    ]
    rows = gathered([json.dumps(row) for row in said] + ["no line of JSON", ""])
    told = [(row["asked"], row["came"], row["times"]) for row in rows]
    wanted = [("Servo code?", "not this", 2), ("mail (address) or (number)", "no answer", 1), ("what is a pin", "said", 1)]
    if told != wanted:
        sys.exit(f"from_chats.py is wrong: {told}")
    print("4 chats, 3 questions: right")


def main():
    reads = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    reads.add_argument("files", nargs="*", type=Path)
    reads.add_argument("--out", type=Path, help="where the list goes. Without it, it is printed")
    reads.add_argument("--check", action="store_true", help="tries it on four made-up chats")
    given = reads.parse_args()
    if given.check:
        return check()
    if not given.files:
        reads.error("name the saved chats")
    lines = [line for file in given.files for line in file.read_text(encoding="utf-8-sig").splitlines()]
    rows = gathered(lines)
    if given.out:
        given.out.write_text(as_table(rows), encoding="utf-8", newline="\n")
        print(f"{len(rows)} questions in {given.out}")
    else:
        sys.stdout.reconfigure(encoding="utf-8")
        print(as_table(rows), end="")
    return None


if __name__ == "__main__":
    main()
