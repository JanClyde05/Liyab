"""What people really type about everything on Lia's own list of things (Round 29, the eleventh pool).

36,665 new questions about 480 things brought the reach on questions about other things from 13 of 100 to 13. So a bank of answers
does not grow into what it was not asked about, and the way is to ask about every thing. `answers/beside.toml` lists 1,173 of them.
Those with fewer than 100 stored questions are asked here.

    python -B search_box_eleven.py things CORE OURS.json THINGS.json
    python -B search_box_eleven.py collect THINGS.json RAW-0.json 0 5
"""

import json
from pathlib import Path
import re
import sys
import tomllib

for folder in (Path(__file__).resolve().parents[1] / "round27", Path(__file__).resolve().parent):
    sys.path.insert(0, str(folder))
import search_box_nine as nine

OF_A_PART = [
    "how does {}", "what is {}", "what does {}", "is {}", "can {}", "why {}", "how to use {}", "how to connect {}", "how to test {}", "how to make {}",
    "{} vs", "{} not working", "{} arduino", "{} esp32", "{} circuit", "{} voltage",
]
OF_A_WORD = [
    "rust {}", "rust {} vs", "what is {} in rust", "how to use {} in rust", "when to use {} in rust", "rust {} example", "rust {} error", "what is {} in programming",
    "{} in programming", "c++ {}",
]
WELL_KNOWN = 100


def things(core, ours_file):
    """Each thing of the list that few stored questions name, by the first of its names."""
    core = Path(core)
    stored = []
    for line in (core / "answers" / "known.tsv").read_text(encoding="utf-8").split("\n"):
        cells = line.split("\t")
        if len(cells) > 2 and not line.startswith("#"):
            stored += cells[1].split("|")
    stored += json.loads(Path(ours_file).read_text(encoding="utf-8"))
    joined = "\n".join(" " + " ".join(re.findall(r"[a-z0-9.+#]+", form.lower())) + " " for form in stored)
    chosen = []
    for thing in tomllib.loads((core / "answers" / "beside.toml").read_text(encoding="utf-8"))["thing"]:
        names = [name.strip().lower() for name in thing["names"].split("|") if name.strip()]
        count = sum(joined.count(" " + name + " ") + joined.count(" " + name + "s ") for name in names)
        if count < WELL_KNOWN:
            chosen.append({"name": names[0], "stored": count, "word": bool(thing.get("code"))})
    return chosen


def beginnings(things_file):
    for thing in json.loads(Path(things_file).read_text(encoding="utf-8")):
        for frame in OF_A_WORD if thing["word"] else OF_A_PART:
            yield "word" if thing["word"] else "part", thing["name"], frame.format(thing["name"])


if __name__ == "__main__":
    if sys.argv[1] == "things":
        chosen = things(sys.argv[2], sys.argv[3])
        Path(sys.argv[4]).write_text(json.dumps(chosen, ensure_ascii=False, indent=0), encoding="utf-8")
        print(len(chosen), "things,", sum(one["word"] for one in chosen), "of them words of a program")
    else:
        nine.collect(sys.argv[3], int(sys.argv[4]), int(sys.argv[5]), lambda: beginnings(sys.argv[2]))
