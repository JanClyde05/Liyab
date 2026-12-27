"""The picture of study 34: what two programs did with 388 wishes nobody had read.

    python docs/research/round23/picture.py

The numbers are those of the ledger (../round20/ledger.json), the step "sealed wishes judged". Everything that one of the two
programs said at once was read by the AI assistant that develops Liyab, without the name of the program. Of the 116 wishes
Round 23 asked back about, 100 were read with the notes it offers.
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
HELPS = "#7fb4ff"
ASKS = "#466a99"
REST = "#352e27"
DARK_ON = (MADE, RIGHT, HELPS)

WISHES = 388
# label, and of 388 wishes: put together and whole, a note and whole, a part or something else, asked back with the whole
# wish one press away (None: not read), asked back, no note
ROWS = [
    ("Round 22", 0, 62, 66, None, 184, 76),
    ("Round 23", 110, 59, 57, 0.36 * 116, 0.64 * 116, 46),
]

figure, axes = plt.subplots(figsize=(10.5, 3.7), dpi=150)
figure.patch.set_facecolor(BACKGROUND)
axes.set_facecolor(BACKGROUND)
for place, (label, made, right, part, helps, asks, rest) in enumerate(ROWS):
    begin = 0.0
    for count, color in ((made, MADE), (right, RIGHT), (part, PART), (helps or 0, HELPS), (asks, ASKS), (rest, REST)):
        size = 100 * count / WISHES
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
axes.set_yticks(range(len(ROWS)))
axes.set_yticklabels([row[0] for row in ROWS], color=TEXT, fontsize=11)
axes.invert_yaxis()
axes.set_xlim(0, 100)
axes.set_xticks([])
axes.tick_params(axis="y", length=0)
for side in axes.spines.values():
    side.set_visible(False)
axes.set_title("What Lia does with 100 wishes nobody had read", color=TEXT, fontsize=13, loc="left", pad=84)
keys = [
    ("puts the program together, and it is the whole wish", MADE, 0.0, 1.30),
    ("says it from her notes, and it is the whole wish", RIGHT, 0.0, 1.18),
    ("says something at once, and it is a part of it, or not it", PART, 0.0, 1.06),
    ("asks back, and one press gives the whole wish", HELPS, 0.56, 1.30),
    ("asks back", ASKS, 0.56, 1.18),
    ("has no note", "#8a7f72", 0.56, 1.06),
]
for words, color, across, up in keys:
    axes.text(across, up, words, transform=axes.transAxes, color=color, fontsize=10, va="bottom")
figure.text(
    0.012,
    0.02,
    "388 wishes of a language model in the voice of twelve people. All 282 replies were read without the name of the program; of the 116 asked back about, 100.",
    color=DIM,
    fontsize=8,
)
figure.tight_layout(rect=(0, 0.06, 1, 1))
out = Path(__file__).resolve().parents[2] / "pictures" / "lia-round23.png"
figure.savefig(out, facecolor=BACKGROUND)
print(out)
