# 28. Mends from two rounds, and a second set: the same answer

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 18, 20 December 2026

[Handbook](README.md) | [Guide](round18-guide.md) | [The files of the round](round18/README.md) |
[Study 27](27-lia-course-questions.md)

![Of the answers she gives, how many help: public questions, and the course questions of Rounds 17 and 18](../pictures/lia-round18.png)

## In short

- Round 17 left Lia one answer short of the owner's nine in ten on course questions. This round mended what its
  misses and those of Round 16 named, froze the program after a passing verification, and only then had another
  assistant write **533 new questions** by the same rule with other students.
- **She gives 64 answers, and 56 help: 87.5%** (exact 95% interval 77 to 94%). The gate asks for 90%: **not met.**
  The guide said this result stands whatever it is, and it does.
- Round 16's program, asked the same 533 questions, gives 52 answers of which 45 help: 86.5%. So the mends
  changed little here: twelve more helpful answers and one more that does not help.
- Over Rounds 17 and 18 together Round 16's program stands at 140 helpful of 158 answers, 88.6% (interval 83 to
  93%). **On course questions written by an assistant she is right about seven times in eight, a little under the
  gate, and three measurements now agree on that.**
- What the misses of both sets have in common is not the bar and not the kind of question. It is **notes that are
  found for a thing they name and do not explain**: "pin map", "read a register", "svd2rust", what PAC stands
  for. That is mended in the notes, and the notes are recorded in her voice.

## 1. What was mended

Everything was chosen on questions already read (Rounds 9 to 17). No question of this round existed until the
program was frozen ([guide](round18-guide.md), [ledger](round18/ledger.json)).

1. **What she says of the open sketch and board** now stands by the bar of the notes, 0.82, against the ways of
   asking for it. Round 14 had given it a bar of its own, 0.60. Of the nine such replies graded in Rounds 16 and
   17, five did not help: "What destroys a LED in the reverse direction?" came within 0.70 of "led reversed". The
   words "this" and "my" are no other kind of question here, because she sees the sketch they point at. A question
   about an error keeps its explanation when a failed build is behind it.
2. **A recipe is no answer to a why.** "why does my led turn on when i press the button?" is not asking for the
   lines that make a press switch a light.
3. **A point the SPI note declared and does not say** ("What is the difference between SPI and I2C?") was taken
   out.
4. **The 419 notes she set aside in Round 17 were all read beside their questions.** 151 questions to which the
   note is helpful are now declared by that note in `answers/asked.tsv`, with three that a look at the open sketch
   answered ([the sheet](round18/set-aside-notes-graded.tsv)). 375 were graded once, not blind: 130 helpful. The
   other 44 had been graded blind twice: 21 helpful.

Dropped: a rule against "how do I write a thing" answered by a note that says what the thing is. On Round 17's
answers it would have taken two misses and two or three helpful answers with them.

**On the questions already read** the mended program does what was meant. Of her 106 answers of Round 17 it keeps
the 95 helpful and 6 of the 11 others, and gives 151 more, the declared ones. On Round 16's 7,371 public questions
it gives 73 answers where there were 75: the two about LEDs as parts are gone, the 41 helpful ones are kept, and
none is new. On the teacher's 2,296 questions 12 replies differ. The verification's 1,357 questions give what they
gave, and none of the 628 earlier field answers changed.

## 2. The new set

Round 17's collector and prompt, with the students shifted by one, and one rule mended: a line is dropped when it
holds a link, not when it holds the letters "http". 22 requests gave 533 questions after 17 repeats of Round 17's
were dropped. The agent saved the replies unread. She gave 64 answers, which is at least 60, so no further pass
was made.

Three programs answered: the frozen one, Round 16's and Round 13's. On one sheet went the 64 answers of the frozen
program, the 2 that Round 16's program gives and the frozen one does not, and 40 of the 260 that only Round 13
gives. It was graded blind twice in two orders. The passes agree on all 106.

## 3. What was measured

| On the 533 new questions | Round 13 | Round 16's program | The mended program |
|---|---:|---:|---:|
| Answers | 326 | 52 | 64 |
| Answers that help | about 161 | 45 | 56 |
| Answers that do not help | about 165 | 7 | 8 |
| Share of the answers that help | about 49% | 86.5% (74 to 94%) | **87.5%** (77 to 94%) |
| Helpful answers in a hundred questions | about 30 | 8.4 | 10.5 |
| Answers that do not help in a hundred questions | about 31 | 1.3 | 1.5 |

Round 13's numbers are estimates from the 40 graded answers that only it gives (16 helpful). She stops on 469 of
the 533 questions, and 463 of those stops offer something to press.

**What the mends did here.** Two replies about the board's light are gone: one did not help ("how many pins can i
use for led at once") and one did ("why is my led dark even though i set the pin?"). The questions declared from
Round 17 brought 14 answers, 12 of them helpful: a new question comes within 0.82 of one of them less often than
hoped. So the 154 declared questions carried a little way, to about one question in forty.

## 4. The eight answers that do not help

| What she said | The question | Nearest thing declared |
|---|---|---|
| The words about the board | what is a pin map | "pin map", 0.92 |
| The note on registers | how do i read what is in a register | "read a register", 0.92 |
| The note on HAL and PAC | what is svd2rust for? | "svd2rust", 0.86 |
| The note on HAL and PAC | what does pac stand for | "What is a PAC?", 0.93 |
| The note on panics | why does it say panic_handler function required | "why does my code need a panic_handler?", 0.88 (declared from Round 17) |
| The note on breakpoints | what should I do when my code stops at a breakpoint? | "how do i set a breakpoint to stop the code?", 0.84 (declared from Round 17) |
| The card of the crate embedded-hal | what is an embedded hal and why do i need it for my sensors? | a card declares nothing |
| The word `write_read` of the libraries | what is the purpose of the register address in write_read? | a word declares nothing |

With Round 17's eleven that makes nineteen, and they sort like this:

- **Six are a note found for a thing it names and does not explain.** A way of asking such as "read a register",
  "svd2rust", "memory mapped", "static mut unsafe" or "why does my servo jitter" brings a question to the note,
  and the note says something else about the subject. The note on HAL and PAC never says what the letters stand
  for, nor the name of the tool.
- **Five are a question that asks for more than the nearest declared one:** how to write a bootloader or a panic
  handler, how to use a servo, what to do at a breakpoint, why the handler is required.
- **Six are replies that are not notes:** three about the build and the board's light (mended in this round), the
  words about the board for "what is a pin map", a crate's card, and a word of the libraries.
- **Two are a comparison and a recipe,** mended in this round.

Nearness cannot separate the first two kinds from right answers. The first kind is a fault of the notes: each
should say what its ways of asking claim, or not claim it.

## 5. What three measurements say

| | Answers | Helpful | Share | 95% interval |
|---|---:|---:|---:|---|
| Public questions, Round 16's program (Round 16) | 75 | 41 | 54.7% | 43 to 66% |
| Course questions, Round 16's program (Round 17) | 106 | 95 | 89.6% | 82 to 95% |
| New course questions, Round 16's program (Round 18) | 52 | 45 | 86.5% | 74 to 94% |
| New course questions, the mended program (Round 18) | 64 | 56 | 87.5% | 77 to 94% |
| Course questions, Round 16's program, both rounds | 158 | 140 | 88.6% | 83 to 93% |

With about sixty answers a share is known to within eight points either way. Round 17's 89.6% and this round's
87.5% are the same number as far as these sets can tell, and neither is above nine in ten. To see with fair
certainty that a program has moved from 88 to 93% takes about 300 graded answers (a two-sided test at 5% with
four chances in five of seeing it), which is some 2,500 questions at her present rate of answering.

So the next measurement should not be another sixty answers. The next step is the one the nineteen misses point
to, and it can be checked without sampling: for every note, read each way of asking and each point beside its
text, and either make the text say it or take the claim out.

## 6. What is not claimed

- These are questions an assistant wrote from lesson titles, not questions of students. One developer graded.
- The mends were chosen on Round 17's questions, which come from the same lessons and the same assistant.
- 375 of the notes read for mend 4 were graded once and not blind. Two of the fourteen answers they brought here
  did not help, and one of the two declarations behind those was a generous grade.
- A reply about the board comes with the board's picture in the window. On paper "what is a pin map" answered by
  the words about the board was graded off the point. In the window she also shows the map.
- Whether v0.1.0 is released is for the owner to say.

## 7. Next

1. **Notes that say what they claim.** Go through every note with its ways of asking and its points. Where the
   text does not say what one of them asks, add the sentence (and record it) or take the claim out. Begin with
   these: registers (how one is read, what a memory map is), HAL and PAC (what PAC stands for, the tool
   svd2rust and the SVD file), panics (why a handler is required and what to add), sharing with an interrupt (what
   `static mut` is and why it needs `unsafe`), servos (jitter), the BOOT button (what a bootloader is).
2. **Notes for what the lessons teach.** Across both sets, 37% of the questions get nothing from any program.
   `round17/questions.tsv` and `round18/questions.tsv` list them by shelf.
3. **Cards and words.** A crate's card and a word of the libraries answer a question about the thing as such.
   "Why do I need it" and "what is this argument for" are not that.
4. **A measurement large enough to see the change,** or classmates' questions, after the notes are mended.

## Files

`docs/research/round18-guide.md`, `docs/research/round18/` (the ledger, the collector, the grader, the 533
questions with what each program did, the 106 graded answers, the 419 notes of Round 17 as they were read, the
result, the script of the picture), `docs/pictures/lia-round18.png`. The program is commit "Round 18" on
`curriculum-and-lia`; quick verification `20261220-192256` passed on its source.
