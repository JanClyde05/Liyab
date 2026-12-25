"""The picture of study 31: what Lia does with questions nobody had read, before and after Round 20.

    python docs/research/round20/picture.py

The numbers are those of the ledger (prereg.json): the steps "sealed set judged" and "second sealed set judged". What lies
one press away is the middle of the two ways to count it: both passes of the teacher say yes, or one of them.
"""
from pathlib import Path

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt

ROWS = [
    # label, helps at once, at once or one press away (low, high)
    ("First set, 2,208 questions\nreleased program", 12.4, 39.1, 49.4),
    ("24 December", 25.0, 59.2, 71.1),
    ("Second set, 2,069 questions\nreleased program", 7.7, 40.3, 56.4),
    ("24 December", 20.0, 64.0, 76.2),
    ("25 December", 21.9, 68.0, 81.4),
]
BACKGROUND = "#17130f"
TEXT = "#f3ece2"
DIM = "#a99f92"
AT_ONCE = "#f08a3c"
PRESS = "#7fb4ff"
SPREAD = "#466a99"
REST = "#352e27"

figure, axes = plt.subplots(figsize=(10.5, 4.9), dpi=150)
figure.patch.set_facecolor(BACKGROUND)
axes.set_facecolor(BACKGROUND)
places = [0, 1, 2.6, 3.6, 4.6]
for place, (label, at_once, low, high) in zip(places, ROWS):
    axes.barh(place, 100, color=REST, height=0.68)
    axes.barh(place, high, color=SPREAD, height=0.68)
    axes.barh(place, low, color=PRESS, height=0.68)
    axes.barh(place, at_once, color=AT_ONCE, height=0.68)
    axes.text(at_once / 2, place, f"{at_once:.0f}", ha="center", va="center", color=BACKGROUND, fontsize=11, fontweight="bold")
    axes.text((at_once + low) / 2, place, "one press away", ha="center", va="center", color=BACKGROUND, fontsize=9)
    axes.text(high + 1.2, place, f"{low:.0f} to {high:.0f} of 100", ha="left", va="center", color=TEXT, fontsize=10)
axes.set_yticks(places)
axes.set_yticklabels([label for label, *_ in ROWS], color=TEXT, fontsize=10)
axes.invert_yaxis()
axes.set_xlim(0, 104)
axes.set_xticks([0, 25, 50, 75, 100])
axes.tick_params(axis="x", colors=DIM, length=0)
axes.tick_params(axis="y", length=0)
for side in axes.spines.values():
    side.set_visible(False)
axes.set_title("Of 100 questions of people who never took part, how many get help from Lia", color=TEXT, fontsize=13, loc="left", pad=26)
axes.text(0, -0.62, "a note that helps, said at once", color=AT_ONCE, fontsize=10, va="bottom")
axes.text(34, -0.62, "help stands among what she offers", color=PRESS, fontsize=10, va="bottom")
axes.text(71, -0.62, "between the two ways to count it", color="#7d9cc4", fontsize=10, va="bottom")
figure.text(0.012, 0.012, "The questions are a language model's, and so is the judge; 240 were read by hand.", color=DIM, fontsize=8.5)
figure.tight_layout(rect=(0, 0.03, 1, 1))
out = Path(__file__).resolve().parents[2] / "pictures" / "lia-round20.png"
figure.savefig(out, facecolor=BACKGROUND)
print(out)
