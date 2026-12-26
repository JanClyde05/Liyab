"""The picture of study 33: what four programs did with 1,991 questions nobody had read.

    python docs/research/round22/picture.py

The numbers are those of the ledger (../round20/ledger.json), the step "fourth sealed set judged". Everything that one of the
four programs said at once was read by the AI assistant that develops Liyab, which did not see who had said it. Of the 847
questions Round 22 asked back about, 200 were read with the notes it offers.
"""
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

# label, said and right, said and not the thing asked, asks back and one of the notes helps (None: not read), asks back, the rest
ROWS = [
    ("Released program", 4.4, 1.6, None, 0.0, 94.1),
    ("25 December", 11.4, 2.9, None, 60.5, 25.2),
    ("26 December, morning", 29.6, 7.2, None, 52.3, 10.9),
    ("Round 22", 35.9, 4.1, 32.8, 9.8, 17.5),
]
BACKGROUND = "#17130f"
TEXT = "#f3ece2"
DIM = "#a99f92"
RIGHT = "#f08a3c"
WRONG = "#a34a3a"
HELPS = "#7fb4ff"
ASKS = "#466a99"
REST = "#352e27"

figure, axes = plt.subplots(figsize=(10.5, 4.8), dpi=150)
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
    ("says it at once, and it is the thing asked", RIGHT, 0.0, 1.14),
    ("says it at once, and it is not", WRONG, 0.44, 1.14),
    ("asks back, and one of the notes helps", HELPS, 0.0, 1.05),
    ("asks back", ASKS, 0.44, 1.05),
    ("stops, or answers another way", "#8a7f72", 0.62, 1.05),
]
for words, color, x, y in keys:
    axes.text(x, y, words, transform=axes.transAxes, color=color, fontsize=10, va="bottom")
figure.text(
    0.012,
    0.015,
    "1,991 questions of a language model in the voice of twelve people. All 1,386 answers were read without knowing whose they were; of the 847 asked back about, 200.",
    color=DIM,
    fontsize=8,
)
figure.tight_layout(rect=(0, 0.05, 1, 1))
out = Path(__file__).resolve().parents[2] / "pictures" / "lia-round22.png"
figure.savefig(out, facecolor=BACKGROUND)
print(out)
