# Round 16, addendum 2: what the tests asked of the second candidate

Written 20 December 2026, about 14:40 (UTC+8), after the second candidate was written into the program and run
against the tests and the questions of the verification, and before any sealed question is read. It settles three
things that [addendum 1](round16-addendum-1.md) left as the guide had them.

## 1. The coach, as in Round 14

The guide held every reply of the coach to the bar of 0.45, its programs too. With that, eight tests of the planner
fail: a long request that states every value ("Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V
and off below 1.7 V. Report the average every 500 ms.") comes less near than 0.45 to the short requests the coach
declares, and ten sums between units ("Convert 125Hz to kHz") are turned down as well. So the candidate keeps
Round 14's rule: a whole program stands (the planner makes one only from a request that states its values), a
sum between units and the other narrow replies stand, a note the coach gives goes by the rule for notes, and a
question back or a word about the board needs 0.45. On the development half this changes nothing: all five replies
of the coach there are above 0.45 (two of them helpful).

## 2. Questions that notes and the coach now declare

A new file, `crates/liyab-core/answers/asked.tsv`, holds questions that a note declares besides its own points, each
with where it is from. 98 lines:

- 9 questions of the program's tests and 12 of the verification's guards (13 lines: one is asked of two notes),
  written by the developer in a student's words, which the rule turned down: each is asked of the note that
  answers it, as the guide says;
- 2 requests of a contract of the verification about a camera, declared by the coach, whose question back they
  are for;
- 51 questions of Rounds 9 to 13 and 25 of the development halves of Rounds 14 and 16 that people posted and to
  which her note was graded helpful (74 lines: two are among the guards already): real wordings of what a note
  answers. A question that tells of a fault, only announces a question or points at something is declared only
  where the note answers that very fault (7 of them); the others become stops, and so do the helpful answers of
  the development half that were helpful only weakly (16). Titles are CC BY-SA and keep their link and author.

No sealed question is among them, and the sealed questions exclude every earlier one by its number. They make the
candidate answer a little more on questions like those people asked before.

## 3. What changes in the earlier rounds' field answers

Of the 628 field questions of Rounds 9 to 13, the first build of the candidate turned 148 answers into stops: 59
notes that had been graded off the point or misleading, 57 graded helpful, 20 lesson steps (10 helpful), 4 crate
cards and others. After the declarations of section 2 the helpful notes stand again except those left as stops
above. Each answer that still changes is graded again as the rounds' rules ask (a stop is a stop), in the regrade
files of its round, before the verification.

Section 5 of addendum 1 stands as written: the freeze, the one sealed run, the two passes of blind grading, and
what decides.
