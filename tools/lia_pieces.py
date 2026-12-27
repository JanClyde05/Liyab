"""Runs every small program of Lia's that needs no part, on this computer, and compares what it prints with what the file says.

    python -B tools/lia_pieces.py --checker PATH_TO_LIYAB_CHECK [--keep FOLDER]

The pieces of `crates/liyab-core/answers/pieces.toml` need no part and no pin, so the Rust of this computer can run them as they
are. What the Liyab libraries give them besides, `random` and `wait_ms`, stands in here with a few lines. A "~" in what a piece
shows is a figure or a word that is another one each time.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

# How many there were when this was written. A file that lost some would otherwise pass with what is left of it.
FEWEST = 153

HEAD = """#![allow(unused, dead_code)]
use std::sync::atomic::{AtomicU32, Ordering};

static SEED: AtomicU32 = AtomicU32::new(2_463_534_242);

fn random(below: u32) -> u32 {
    let mut value = SEED.load(Ordering::Relaxed);
    value ^= value << 13;
    value ^= value >> 17;
    value ^= value << 5;
    SEED.store(value, Ordering::Relaxed);
    if below == 0 { 0 } else { value % below }
}

fn wait_ms(_milliseconds: u32) {}

"""
MARK = "---- piece "


def program(pieces: list[dict]) -> str:
    """All of them in one file, each in a function of its own."""
    bodies = []
    for at, piece in enumerate(pieces):
        lines = "\n".join("    " + line if line else "" for line in piece["lines"].splitlines())
        bodies.append(f"fn piece_{at}() {{\n{lines}\n}}\n")
    calls = "\n".join(f'    println!("{MARK}{at}");\n    piece_{at}();' for at in range(len(pieces)))
    return HEAD + "\n".join(bodies) + "\nfn main() {\n" + calls + "\n}\n"


def is_as_said(shows: str, printed: str) -> bool:
    pattern = r"[^\s,\]]+".join(re.escape(part) for part in shows.strip("\n").split("~"))
    return re.fullmatch(pattern, printed.strip("\n")) is not None


def score(pieces: list[dict], printed: str) -> dict:
    """Which of them print what the file says of them. `printed` is all that the one program wrote."""
    parts = re.split(rf"^{MARK}\d+\n", printed.replace("\r\n", "\n"), flags=re.M)[1:]
    wrong = []
    for at, piece in enumerate(pieces):
        part = parts[at] if at < len(parts) else "nothing"
        if not is_as_said(piece["shows"], part):
            wrong.append(f"{piece['name']}: the file says {piece['shows']!r}, and it prints {part!r}")
    return dict(total=len(pieces), right=len(pieces) - len(wrong), wrong=wrong)


def engineering(summary: dict) -> list[str]:
    failed = []
    if summary.get("total", 0) < FEWEST:
        failed.append(f"{summary.get('total', 0)} small programs, and there were {FEWEST}")
    if summary.get("wrong") != []:
        failed.append("wrong: " + "; ".join(summary.get("wrong", ["?"])[:5]))
    if summary.get("right") != summary.get("total"):
        failed.append("not all of them print what the file says")
    return failed


def release_reasons(summary: dict) -> list[str]:
    return ["A small program is not right: " + reason for reason in engineering(summary)]


def line(summary: dict | None) -> str:
    return f"Small programs, run: {summary['right']} of {summary['total']} right. " if summary else ""


def main() -> int:
    asked = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    asked.add_argument("--checker", required=True)
    asked.add_argument("--keep", default="")
    options = asked.parse_args()
    listed = subprocess.run([options.checker, "pieces"], capture_output=True, check=True).stdout
    pieces = json.loads(listed.decode("utf-8"))
    with tempfile.TemporaryDirectory() as folder_name:
        folder = Path(options.keep or folder_name)
        folder.mkdir(parents=True, exist_ok=True)
        source, built = folder / "pieces.rs", folder / "pieces.exe"
        source.write_text(program(pieces), encoding="utf-8", newline="\n")
        made = subprocess.run(["rustc", "--edition", "2021", "-o", str(built), str(source)], capture_output=True)
        if made.returncode != 0:
            print(made.stderr.decode("utf-8", "replace")[-6000:])
            return 1
        printed = subprocess.run([str(built)], capture_output=True, timeout=60).stdout.decode("utf-8")
    summary = score(pieces, printed)
    for row in summary["wrong"]:
        print("WRONG", row)
    print(f"{summary['right']} of {summary['total']} pieces print what the file says")
    return 1 if engineering(summary) else 0


if __name__ == "__main__":
    sys.exit(main())
