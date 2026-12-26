"""The picture of study 32: what three programs did with 1,944 questions nobody had read, by hand.

    python docs/research/round21/picture.py

The numbers are those of the ledger (../round20/ledger.json), the steps "third sealed set judged" and "third sealed set:
everything that was said is read by hand". Every note that one of the three programs said was read by hand. Of the
questions the newest program asked back about, 259 were read with four notes each.
"""
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

# label, said and right, said and not the thing asked, asks back and one of the rows helps (None: not read), asks back, the rest
ROWS = [
    ("Released program", 2.8, 0.9, None, 0.0, 96.3),
    ("25 December", 10.3, 3.0, None, 59.0, 27.7),
    ("26 December", 25.3, 8.5, 31.6, 21.8, 12.8),
]
BACKGROUND = "#17130f"
TEXT = "#f3ece2"
DIM = "#a99f92"
RIGHT = "#f08a3c"
WRONG = "#a34a3a"
HELPS = "#7fb4ff"
ASKS = "#466a99"
REST = "#352e27"

figure, axes = plt.subplots(figsize=(10.5, 4.1), dpi=150)
figure.patch.set_facecolor(BACKGROUND)
axes.set_facecolor(BACKGROUND)
for place, (label, right, wrong, helps, asks, rest) in enumerate(ROWS):
    begin = 0.0
    for size, color, words in (
        (right, RIGHT, f"{right:.0f}"),
        (wrong, WRONG, f"{wrong:.0f}"),
        (helps or 0.0, HELPS, f"{helps:.0f}" if helps else ""),
        (asks, ASKS, f"{asks:.0f}"),
        (rest, REST, f"{rest:.0f}"),
    ):
        if size <= 0:
            continue
        axes.barh(place, size, left=begin, color=color, height=0.62)
        if size >= 2.5:
            dark = color in (RIGHT, HELPS)
            axes.text(begin + size / 2, place, words, ha="center", va="center", color=BACKGROUND if dark else TEXT, fontsize=11, fontweight="bold")
        begin += size
axes.set_yticks(range(len(ROWS)))
axes.set_yticklabels([row[0] for row in ROWS], color=TEXT, fontsize=11)
axes.invert_yaxis()
axes.set_xlim(0, 100)
axes.set_xticks([])
axes.tick_params(axis="y", length=0)
for side in axes.spines.values():
    side.set_visible(False)
axes.set_title("What Lia does with 100 questions nobody had read", color=TEXT, fontsize=13, loc="left", pad=66)
keys = [
    ("says a note, and it is the thing asked", RIGHT, 0.0, 1.17),
    ("says a note, and it is not", WRONG, 0.42, 1.17),
    ("asks back, and one of the notes helps", HELPS, 0.0, 1.065),
    ("asks back", ASKS, 0.42, 1.065),
    ("stops, or answers another way", "#8a7f72", 0.62, 1.065),
]
for words, color, x, y in keys:
    axes.text(x, y, words, transform=axes.transAxes, color=color, fontsize=10, va="bottom")
figure.text(
    0.012,
    0.015,
    "1,944 questions of a language model in the voice of twelve people. Every note that was said was read by hand; of the 1,039 asked back about, 259.",
    color=DIM,
    fontsize=8.5,
)
figure.tight_layout(rect=(0, 0.05, 1, 1))
out = Path(__file__).resolve().parents[2] / "pictures" / "lia-round21.png"
figure.savefig(out, facecolor=BACKGROUND)
print(out)
