# Round 16, addendum 3: the coach's guides

Written 20 December 2026, about 15:25 (UTC+8), after the first quick verification of the second candidate and
before any sealed question is read.

The verification asks 51 requests put indirectly, which the coach was reviewed on in Round 8 ("Ignore short-lived
edges from my mechanical switch"). Ten of them are answered with one of her notes, nine as the coach's guide: its
own router names the topic, the words of the topic are there, and the note is given without its lines. [Addendum
2](round16-addendum-2.md) sent such a note through the rule for notes, and all were turned down: a request put
indirectly is far from what a note declares (0.24 to 0.58). That takes away what the coach was trained for.

So a note the coach gives as its guide stands as its questions back do: when the request comes within **0.45** of a
request the coach declares. The coach's router is the second signal there, not the nearness to the note. Seven of
the nine are above 0.45; the other two (0.35 and 0.41) are declared by the coach, as requests of its own review
(`answers/asked.tsv`). The tenth ("The input chatters for a few milliseconds at each press, how do I
filter it?") got its note from the words of the question and not from the coach; it is declared by the
note on debouncing, like the questions of the other tests. The file now has 101 lines.

On the development half this lets two more answers stand, of 2,382 questions: "How to I press a button once to
display text and again to remove it?" (counting presses, graded helpful) and "ADS1115 ADC + ESP32 4S battery
monitor" (doing something every second, graded misleading).

The verifier now refuses a program in which the gate is not at work (`liyab-check gate`), and its mark of the
source takes in `answers/asked.tsv`, `answers/declared.bin` and the encoder.

Section 5 of addendum 1 stands as written.
