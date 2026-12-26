# 29. Notes that say what they claim, and a measurement large enough to see

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 19, 20 and 21 December 2026

[Handbook](README.md) | [Guide](round19-guide.md) | [The files of the round](round19/README.md) |
[Where the notes' facts come from](round19-note-sources.md) | [Study 28](28-lia-mends-and-a-second-set.md)

![Of the answers she gives, how many help: public questions, and the course questions of Rounds 17, 18 and 19](../pictures/lia-round19.png)

## In short

- Rounds 17 and 18 put Lia at about seven helpful answers in eight on course questions, a little under the
  owner's nine in ten, and said why: notes found for a thing they name and do not explain. The owner chose to go
  on: mend the notes, then measure on a set large enough to see a change.
- **Every note was read once** beside its ways of being asked, its points, and the questions of Rounds 17 and 18
  it had been found for and had not answered: 291 notes, 2,709 ways, 866 points. 31 notes gained a sentence, lines
  or figures. 38 notes are new. 71 ways go on finding their note and are no longer claims of what it answers. 161
  questions she had set aside are declared by the note that answers them. 64 lines were recorded in her voice.
- The program was frozen after a passing verification, and only then did another assistant write **2,528 new
  questions**, with a second list of six students beside the first.
- **She gives 419 answers, one question in six. Of 320 graded blind, 311 help: 97.2%** (exact 95% interval 94.7
  to 98.7%). **The gate of nine in ten is met on this set.** Her answers that do not help are about 12 in 2,528
  questions, one in two hundred.
- Round 18's program, asked the same questions, gives 239 answers, and about 91% of them help. So on the same
  footing the mends brought three answers where there were less than two, and about six points.
- What this number rests on is said in section 8: one reader wrote the notes and graded the answers (the AI assistant
  that develops Liyab with its author, [not a person](README.md#who-graded-by-hand)), 29 of the
  311 are close calls, and the questions are an assistant's. Counting half of the close calls against her leaves
  92.5%. Counting all of them leaves 88%.

## 1. The reading

The guide was written and hashed before anything was changed ([guide](round19-guide.md),
[ledger](round19/ledger.json)). Everything below was chosen on questions already read: the field sets of Rounds
9 to 16 and the 1,618 course questions of Rounds 17 and 18.

A sheet was made with every note as it stood: its title, what she says, its ways of being asked, its points, and
under them the questions of Rounds 17 and 18 that the words had sent to that note and that it had not answered
([the sheet](round19/notes-audit-sheet.txt), 444 such questions under 159 notes). The developer read it from end
to end. A count of words could not do this work: two ways in three hold a word the note never uses, because a
way is how a student says it and a note is how she says it.

Three things were found.

1. **Claims the text did not back.** "sd card" among the ways of the note on SPI, which says only that SD cards
   use that bus. "prescaler" for the note on timers, "brown out" for the note on power, "label" for the note on
   break, "static mut unsafe" for a note that said only to avoid it. Each was settled one of two ways: the note
   gained the sentence, or the way stopped being a claim.
2. **What students ask of a note next.** Under the note on panics stood 21 questions, most of them about the
   handler a program must have and the error when it is missing. Under the note on const and static, 13 about
   why a global variable will not do. Under the note on flash and RAM, the linker's "region FLASH overflowed".
   These are subjects of their own, and each got a note.
3. **Notes that had gone stale.** The notes on Bluetooth, WebSocket and updates over the air said that Liyab has
   no lesson on the subject. The course has had them since the workshops were written.

## 2. What was written

**31 notes gained what they claimed or what was asked of them.** A microprocessor beside a microcontroller. What
memory mapped means, and the lines that read a register. What PAC stands for, svd2rust and the SVD file. Why a
servo twitches. The PLL, the clock tree, and why some libraries make you freeze it. The brownout. The difference
between BOOT and reset, and a board stuck waiting for a download. The prescaler. Rising and falling edges, and
that an interrupt handler never waits or prints. Why a DS18B20 needs its wait. Anode and cathode. Debug and
release builds. A label to leave two loops. Why static mut is unsafe. The waker. no_main. Bare metal, and which
crates work on a chip. A static address. Access point and station at once. ESP-NOW beside Wi-Fi, and how far it
reaches. Figures by chip, each with its source: memory, the pins that are not free, hardware for floats.

**38 notes are new**, each linked to the lesson that goes further:

| Subject | Notes |
|---|---|
| Inside the chip | what a peripheral is; what happens before main; memory.x; when the program does not fit; a hard fault; whether you write a bootloader; a chip and a board; how the three families differ; the ESP32 family; which crate for which chip |
| Tools | a debug probe; RTT and defmt; tests on the computer; where the documentation is; the target |
| Parts | a screen that stays dark; a DHT22 that will not read; active and passive buzzers; how many parts on I2C and how fast; two drivers on one bus |
| Rust on a chip | the panic handler; taking the peripherals once; a pin used twice; a critical section; why not a global variable; println on a chip; std on an ESP32 or not |
| Tasks | sharing a pin between tasks; a mutex, a channel or a signal; a timeout; join and select |
| Networks | a captive portal; keeping the Wi-Fi password; QoS, retain and the last will; mDNS; GAP and GATT; when the phone does not find the board; Wi-Fi and Bluetooth together |

Where their facts come from is in [the list of sources](round19-note-sources.md): the lesson each points to
with that lesson's own sources, and the documents beside it. One figure was looked up while writing, the reach
of ESP-NOW on Espressif's page. The others were written from the datasheets named under them and agree with the
lessons and with `boards.rs`. Nobody else has checked the notes.

**71 ways in 41 notes only find.** A note has a new field, `find`: ways the router reads as it reads `ask`, and
that are not among the questions the note declares. A question that means one of them is offered the note and
not told it. "How do I save data to an SD card" now gets "I have no note on that yet" with SPI as the first
button, where a student used to be told what SPI is.

**161 questions of Rounds 17 and 18 are declared** by the note that answers them, in `answers/asked.tsv` with
"read round19" beside them. These were read once, by the developer, not blind. Study 28 warned that such a
reading is kinder than a blind one, so only the plain cases were taken.

## 3. What changed in how she answers

1. **When the note the words found first is not meant, another note that fits and is meant answers.** With more
   notes side by side, the nearest by words is less often the one the question means. "whats a pac and why is it
   different from a hal" was found by the new note on which crate to take, and means the note on the three
   layers (0.94). Until now she stopped there and offered the first note. Now a note that passes the router's
   bars, speaks of what is asked, and stands by the gate of meaning takes its place. Both signals still agree on
   every note she says. This was not among the mends the guide planned. It was added during development, on
   questions already read, when four answers that had been graded helpful were lost to new neighbours.
2. **An error code is explained when the words round it are a student's or the compiler's.** Of thirteen
   questions of Rounds 17 and 18 that name a code, the rule of Round 16 let one through. "i keep getting error
   e0382 what does it mean" and "E0382 use of moved value" are questions about the code. "i get error E0382 when
   using my bme280 and ssd1306 together" is still another question.
3. **A crate's card gives way to a note.** Named as a crate, or by its name alone, a crate is its card. Asked
   what the thing is and why it is needed, the note is said.
4. **Asked what a pin map is, she says so** under what she says of the board.
5. **A word of the libraries answers what is asked of the word,** and nothing more. "What is the purpose of the
   register address in write_read?" is not answered by what write_read does.

One thing was learned the hard way. A word of a note's name is a thing she knows by name when few notes speak
of it, and a note then answers a question that names it only if the note speaks of it. A new note named
`startup` made "at startup" such a thing, and "how do I flash the on-board LED a few times at startup" lost its
recipe. Sixteen of the new notes were renamed before the freeze, and a core test now holds that no common word
is such a thing.

## 4. Before the freeze, on questions already read

| | Before | The frozen program |
|---|---|---|
| Answers to the 1,618 questions of Rounds 17 and 18 | 170 | 536 |
| Of the 151 answers graded helpful then | 151 | 151 still answered (3 by a note that fits better) |
| Of the 19 graded not helpful then | 19 | 6 are stops, 5 get another reply, 8 the same note with its words mended |
| Core tests | 255 | 257 |
| Declared questions | 4,645 | 5,351 |

Of the 366 new answers, 134 are questions declared by hand. The other 232 were read by the developer, not
blind: about six did not help, and the three ways behind them were taken out. Of 38 answers by a note that was
not the first the words found, two were doubtful.

The bar of 0.82 was left where it is. Among her graded notes of Round 17, 27 of 30 help between 0.82 and 0.86,
18 of 21 up to 0.90, 33 of 34 up to 0.95 and 11 of 12 above. The misses do not gather at the bar.

Of the 628 earlier field answers that the verification holds, 17 changed. Each was graded again by reading: 16
help (among them "Active vs Passive Buzzer" and "What is the Rust equivalent of Serial.println", which had been
stops), and one is off the point as it was before.

Quick verification `20261221-002852` passed on the source, and the program it built was kept. It gives all 1,618
questions the same replies as the development build, byte for byte.

One count of this kind was made after the result, at 01:17, with the frozen program: on the 7,371 public
questions of Round 16 she gives 83 answers where Round 18's program gave 73. 15 are new and 5 are gone, among
those the three words of the libraries that had not helped. They were read and not graded.

## 5. The new set

Round 18's collector and prompt, with what the guide announced. The assistant is the web search assistant among
the developer's tools. It is given the titles of one piece of the course and one kind of student, and writes 25
questions. The agent saved every reply unread, and the collector printed counts only.

| Pass | Students | Shift | Questions kept | Repeats dropped |
|---|---|---|---|---|
| 1 | the six of Rounds 17 and 18 | 4 | 511 | 39 |
| 2 | the same | 2 | 504 | 46 |
| 3 | the same | 5 | 505 | 45 |
| 4 | the second list | 0 | 508 | 42 |
| 5 | the second list | 1 | 500 | 50 |

110 requests, each answered once, no request failed. After five passes there were 2,528 questions, so the rule
of the guide stopped the collection. A repeat is a question of Rounds 17 or 18 or of an earlier pass.

The second list: a senior-high student in a robotics club who has used block coding only; a third-year
electronics student doing a thesis with sensors, who knows Arduino well; a teacher of electronics preparing a
class, new to Rust; a web developer who knows JavaScript and is new to hardware; a technician who repairs
electronics and has never programmed; a second-year computer engineering student who knows C++ and a little
Rust.

## 6. What was measured

Three programs answered every question once: the frozen one, Round 18's and Round 13's. The sheet held 320 of
the frozen program's 419 answers, drawn with a seed; 40 of the 84 answers Round 18's program gives and the frozen
one does not give in the same words; and 40 of the 1,089 that only Round 13 gives. It was graded twice in two
seeded orders, with no word of who gives which. An answer counts as helpful only when both passes say so.

| | The frozen program | Round 18's program | Round 13 |
|---|---|---|---|
| Answers to 2,528 questions | 419 (16.6%) | 239 (9.5%) | 1,476 (58%) |
| Graded | 320 | 153 | 40 of the 1,089 only it gives |
| Helpful | **311, 97.2%** (94.7 to 98.7%) | 141, 92.2% (87 to 96%) | 11 of the 40, 28% (15 to 44%) |
| Answers that do not help, in a hundred questions | about 0.5 | about 0.9 | at least 31 |

**Gate 4 on this set is met:** at least 60 answers, and at least 90% of the graded ones helpful.

What Round 18's program shares with the frozen one, word for word, is 155 answers. Of its other 84, 65 are the
same note before it was mended, 12 are another reply now, and 7 are stops now. Of 40 of those 84 that were
graded, 32 helped. Weighting the two parts by their sizes puts Round 18's program at about 91% on these
questions. The frozen program gives 187 answers where Round 18's stops.

Her graded answers, by what this round did:

| The reply is | Graded | Helpful |
|---|---|---|
| a new note | 111 | 109 |
| a note whose words were mended | 70 | 68 |
| a note that only gained ways, points or declared questions | 37 | 36 |
| a note this round did not touch | 92 | 88 |
| not a note (an error code, a look at the open sketch, the coach, a word of the libraries) | 10 | 10 |

A third of her note answers are by a note that did not exist a day earlier (141 of 405). 52 are by a note that
was not the first the words found: 42 of those were graded, and 41 help.

By who asked: the six students of the earlier rounds, 203 of 207 (98.1%). The second list, 108 of 113 (95.6%,
interval 90 to 98.5%). She answers 17.4% of the first list's questions and 15.4% of the second's.

She stops on 2,109 questions, 83%. All but nine of those stops offer something to press. Of the 1,089 answers
that only Round 13 would give, about 300 would have helped (between 160 and 480).

## 7. The nine answers that do not help

| Question | What she said | What is wrong |
|---|---|---|
| which sensor is better for room temperature | the six temperature parts | it lists and does not choose |
| how do i run my code on the board? | Step through, which runs with no board | the opposite of what is asked |
| what is a memory map and why does it matter? | registers, and "memory mapped" | the note on memory.x says what a memory map is; both are found by the same two words, and the older one wins the tie |
| what is an associated type in the embedded-hal traits? | what embedded-hal is | it names the traits and not their types |
| why do i need no_std and no_main at the start | where the chip starts | it says no_main, and half the question is no_std |
| why is the board not showing up in the list? | how the board is chosen | the note on ports says why |
| how do i blink an led without using main? | the blink | nothing can be done without main, and it does not say so |
| how do i know if my dht22 timing is right? | the new note on the DHT22 | it gives the timing and not how to check it |
| how do i write a reset handler myself | the new note on what happens before main | it says that you do not have to, and not how |

Four are a note beside the right one. Three ask the next thing of a note that stops one sentence short. Two ask
for something no note can give as it stands. None says anything false.

## 8. How far to trust the number

- **Close calls.** The rubric counts an answer as helpful when it holds the main thing asked, correctly. A
  question in two parts counts when the main part is answered, and a "how do I" counts when the reply says what
  to do, with or without lines of a program. While grading, the developer marked the helpful answers that stood
  on those rules. Among the frozen program's 311 there are 29 ([the list](round19/close-calls.tsv)): "how do i
  send sensor data over mqtt" answered by what publishing is, "what is an executor and how many should i have"
  answered by what an executor is, "which board should i choose" answered by where the board is chosen. With
  every one of them against her: 282 of 320, 88.1% (84 to 91.5%). With half: 92.5% (89 to 95%). The same rubric
  gave 89.6% and 87.5% in Rounds 17 and 18.
- **The same program did better on this set than on its own.** Round 18's program had 56 of 64 on Round 18's
  questions (87.5%) and has about 91% here. The intervals overlap. Still, the set or the grader may be three
  points kinder this time, and that much should be taken off before the result is compared with earlier ones.
- **One grader, who wrote the notes.** A new note's title tells that grader which program gave it, so the sheet
  is blind in its order and not in everything. The second pass came minutes after the first and agreed on all
  400. It catches a slip. It does not catch a habit.
- **The questions are an assistant's,** written from the titles of the lessons. The mends were chosen on 1,618
  earlier questions of the same assistant about the same lessons. The second list of students was new, and she
  does a little less well there, within the interval.
- **Public questions have not moved.** On other people's questions she stood at 55% in Round 16, and nothing in
  this round changes that: she answers 83 of 7,371 now and stops on the rest.

Read together: on course questions of this kind she is over nine in ten by this rubric, and the mends are worth
about six points and three quarters more answers on the same footing. What would settle the rest is another
grader. [`round19/graded.tsv`](round19/graded.tsv) holds the 400 answers with both grades, and
[`round19/questions.tsv`](round19/questions.tsv) every question with what each program did.

## 9. What is not claimed

- These are not students' questions, and the grades are not a second person's.
- The share is of the answers she gives. She gives one for one question in six. For the other five she says
  that she has no note on that yet, and offers what is nearest.
- The notes are true as far as their writer knows and their sources say. Nobody else has read them.
- The verification was the quick one. The window and firmware stages were not run on this source. Of the 47
  questions the window scripts ask, three get a mended note now, and what the scripts expect to read is still in
  each reply.
- Whether v0.1.0 is released is for the owner to say.

## 10. Next

1. **A second grader.** Forty of the graded answers, read by the owner or a classmate, would say whether this
   grader is kind. It is the cheapest check there is, and the only one the developer cannot do. A sheet of
   forty, drawn with a seed after the result, is ready in the working folder with her full replies
   (`scratch/round19/second-grader/sheet.md`). `close-calls.tsv` holds the 29 where a second reader is most
   likely to differ.
2. **The nine misses name the next mends:** "run on the board" belongs to the note on Verify and Upload; "memory
   map" to memory.x; a board that does not show to the note on ports; the note on temperature can say which part
   suits a room; the two new notes can say the one sentence they lack.
3. **More notes of the same kind.** A third of her answers came from notes one day old, and 98% of those help.
   The questions she sets aside are in `round19/questions.tsv` by shelf.
4. **The release steps** are unchanged by this round and wait for the owner: the full verification on an idle
   desktop, a new package with this Lia, the App Certification Kit, Partner Center.

## Files

`docs/research/round19-guide.md`, `docs/research/round19-note-sources.md`, `docs/research/round19/` (the ledger,
the collector, the grader, the 2,528 questions with what each program did, the 400 graded answers, the 29 close
calls, the result, the sheet the notes were read from, the list of notes written and changed, the script of the
picture), `docs/pictures/lia-round19.png`. The program is commit "Round 19" on `curriculum-and-lia`; quick
verification `20261221-002852` passed on its source.
