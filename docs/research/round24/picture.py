"""The picture of study 35: what two programs did with 391 lines nobody had read.

    python docs/research/round24/picture.py

268 of them want something of a board and 123 a small program without parts. The numbers are those of `sealed-wishes.tsv` beside
this file. Everything that one of the two programs said at once was read by the AI assistant that develops Liyab, without the
name of the program.
"""
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

BACKGROUND = "#17130f"
TEXT = "#f3ece2"
DIM = "#a99f92"
MADE = "#ffc46b"
RIGHT = "#f08a3c"
PART = "#a34a3a"
ASKS = "#466a99"
REST = "#352e27"
DARK_ON = (MADE, RIGHT)

# label, place, how many, and of these: written by her and whole, a note and whole, a part or something else, asked back, no note
ROWS = [
    ("Wishes for a board\nRound 23", 0.0, 268, (74, 36, 39, 66, 53)),
    ("Round 24", 0.8, 268, (105, 47, 28, 47, 41)),
    ("Small programs\nRound 23", 2.0, 123, (3, 27, 15, 58, 20)),
    ("Round 24", 2.8, 123, (20, 25, 16, 45, 17)),
]

figure, axes = plt.subplots(figsize=(10.5, 5.0), dpi=150)
figure.patch.set_facecolor(BACKGROUND)
axes.set_facecolor(BACKGROUND)
for label, place, how_many, parts in ROWS:
    begin = 0.0
    for count, color in zip(parts, (MADE, RIGHT, PART, ASKS, REST)):
        size = 100 * count / how_many
        if size <= 0:
            continue
        axes.barh(place, size, left=begin, color=color, height=0.62)
        axes.text(
            begin + size / 2,
            place,
            f"{size:.0f}",
            ha="center",
            va="center",
            color=BACKGROUND if color in DARK_ON else TEXT,
            fontsize=11,
            fontweight="bold",
        )
        begin += size
axes.set_yticks([row[1] for row in ROWS])
axes.set_yticklabels([row[0] for row in ROWS], color=TEXT, fontsize=11)
axes.invert_yaxis()
axes.set_xlim(0, 100)
axes.set_xticks([])
axes.tick_params(axis="y", length=0)
for side in axes.spines.values():
    side.set_visible(False)
axes.set_title("What Lia does with 100 lines nobody had read", color=TEXT, fontsize=13, loc="left", pad=84)
keys = [
    ("writes the program, and it is the whole wish", MADE, 0.0, 1.21),
    ("says it from her notes, and it is the whole wish", RIGHT, 0.0, 1.13),
    ("says something at once, and it is a part of it, or not it", PART, 0.0, 1.05),
    ("asks back, with the notes that come near", "#7fa4d6", 0.58, 1.21),
    ("has no note", "#8a7f72", 0.58, 1.13),
]
for words, color, across, up in keys:
    axes.text(across, up, words, transform=axes.transAxes, color=color, fontsize=10, va="bottom")
figure.text(
    0.012,
    0.02,
    "391 lines of a language model in the voice of twelve people. All 275 replies were read by an AI assistant without the name of the program.",
    color=DIM,
    fontsize=8,
)
figure.tight_layout(rect=(0, 0.05, 1, 1))
out = Path(__file__).resolve().parents[2] / "pictures" / "lia-round24.png"
figure.savefig(out, facecolor=BACKGROUND)
print(out)
