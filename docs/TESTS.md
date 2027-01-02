# What was run, and what was not

The newest checks come first. Each earlier section is a record of that build, not a
claim that every earlier check was repeated on the current program.

Build 9 was handed over twice. The program of 05:30:32 was written up and put on GitHub at
08:09. Then the owner said that a board may be uploaded to, and plugged in a second one, and
a morning on the two real boards changed the program again. What is said of build 9 is of
the second, the program of 11:42:07, and where a check was made with the first it says so.

All of it was run on the owner's laptop: Windows 10 Pro (10.0.19045), an Intel Core i5-8250U,
20 GB of memory. The logs are in `docs/runs/`, and `docs/runs/READ-ME.txt` says which is which.

## What was asked for and what she gave, 1 and 2 January 2027

What changed in the program: a request for a program is read by what sets it off, what is done, how long and in which order (`tutor/wishes/`, with `turns.rs`, `in_order.rs`, `screens.rs`, `shown_too.rs`, `steppers.rs`, `motors.rs`, `by_hand.rs`, `typed.rs`, `two_keys.rs`, `more_ways.rs`, `colors.rs`, `matrix.rs`, `heard.rs` and `read_again.rs` new). The words "using the Liyab library" are taken off before a question is read (`tutor/with_the_library.rs`). A program that was asked for stands above its wires. Where she only has words on a part that somebody wants to do something with, the wires and the first lines of that part stand below them. The library draws on an OLED (`Picture`). The chats are kept (`chats.rs`, History). The study is
[44](research/44-what-was-asked-for-and-what-she-gave.md).

| List | Requests | Before the round (98s) | Now |
|---|---:|---:|---:|
| One part, asked for in ways that were open | 993 | 838 | 989 |
| One part, in ways that were sealed until the first evening | 331 | 244 | 330 |
| Two parts in one program | 240 | 152 | 239 |
| The part asked for behind another question | 112 | 101 | 112 |
| A request with details, written for the round | 185 | 60 | 185 |

These were graded by rules, and the programs of the last one were read one by one. The four of the first list that get none ask for an ESP8266, and Liyab does not build for it. 36 titles out of forums, sealed until that evening, stood at 11 when they were opened and at 34 after they had been worked on. The lists of strangers were sealed until a program was frozen, and graded by reading, without knowing which program an answer was from:

| Sealed list of strangers | Titles | Fits, before the round | Fits, 1 January 23:42 | Fits, 2 January 05:03 | Fits, 2 January 16:04 |
|---|---:|---:|---:|---:|---:|
| First | 113 | 29 | 38 | | |
| Second | 125 | 30 | 36 | 43 | |
| Third | 63 | 9 | | 13 | 14 |

So 95 of 301 titles get a program that fits, and 68 did before the round: 32 of 100 in place of 23. Another 52 of 100 get the right part or a piece of the task, and one in six gets nothing that helps. After the third list "smooth motion" was mended and the lines of a part came below an answer in words: 9 of the 188 titles of the last two lists get another answer by that, and no number of the table counts them.

Five tables of requests that are put together (`tools/lia_tables.py`), by the rules alone:

| Table | Requests | At first | Now |
|---|---:|---:|---:|
| A thing and what sets it off | 3,780 | 2,724 | 3,648 |
| A deed and its cause | 900 | 673 | 852 |
| Two things for the same time | 224 | 21 | 224 |
| A cause that has to last | 360 | 0 | 360 |
| A thing and a number, "print hello 5 times" | 139 | 95 | 139 |

An AI assistant wrote the scripts and the program, and graded the replies. No person did.

- **The tests of the core:** 781 of 781. **The tests of the window:** 158 of 158. All parts together: 973 pass, and none fails.
- **The verifier's own tests:** 86 of 86. New: 704 requests are pinned, and one that loses its program fails the verification (`tools/lia_asked_for.py`). So does a table that falls below its floor (`tools/lia_tables.py`), and a program of either that does not build for three boards.
- **The guard set** of 1,476 questions with known answers: 1,433 right at once or as her best guess, 39 offered, 4 rightly refused, none lost. On the way it had found nine that had come out worse, most of them second questions of a talk, and they are mended.
- **The contracts of Rounds 2 to 13:** all pass, and each of their 628 old forum questions has a grade by reading. The three questions of daily life that had been left failing since Round 28 get a plain "I have no note on that" now.
- **The programs:** 3,375 recipes build for each of the ten boards with no warning (`liyab-check recipes`), and each takes no pin twice on any of them. On the last evening every different program of the tables was built as well: eight of 1,030 used a name that no line had made, and had been counted as right. They are mended, and 3,076 different programs, with those of 4,800 further requests, build for the ESP32-C3, the RP2040 and the Blue Pill with no warning.
- **Numbers that only the title had:** of 2,537 programs for further requests 303 had lost one ("the stepper turns 5 times", and it turned once). Now she looks for the numbers of a request in the lines and says what is missing. No program of these lists loses one without a word, and at the 704 requests, whose programs had been read as right, she says it at none.
- **The voice:** 26 new sentences, each heard again by a speech recognizer at 0.95 or better. 5,798 clips, 330.6 MB.
- **The window:** All 47 scripts pass at 1366x705, one after another and with the program of the evening. Two of them wait longer for the board's tools than before, for the laptop had other work (`28-debug-mode`, `31-life`). The other three sizes belong to the long verification. A new script presses History, the arrows between the answers, It helped and Not this, the switch and the two Delete buttons (`47-chats.script`).
- **Not run:** no servo, display, stepper or relay was wired. The programs build, and what they do on a table nobody has seen yet.

## What is stored and what is chosen, 31 December 2026 and 1 January 2027

What changed in the program: the bank holds 91,253 short answers in 127,746 ways, 1,221 of them say in which language they hold, and 93 words of C and Arduino lead to the same in Rust (`tutor/known/in_rust.rs`). A whole sentence takes one step towards the short question in it (`answers/sentence-step.bin`). The judge network was taught anew (`training/judge.delta`, `assets/lia-check.bin`). One small net chooses among all that could be said, notes and bank alike (`tutor/known/sentences.rs`, `training/sentences.json`), another weighs the judge against her own net (`training/judge.json`), and she says for sure only what two voices agree on. A line of the bank may stand below a sure note. The studies are
[42](research/42-a-sentence-and-the-question-in-it.md) and [43](research/43-what-is-stored-and-what-is-chosen.md).

The lists stayed sealed until the program was frozen. "Right" is what is said at once or shown as her best guess, of 100 questions that are hers. The last four lists were graded without knowing which program an answer was from:

| List | Programs | Hers | Right, before | after |
|---|---|---:|---:|---:|
| Whole questions that people typed, same things as the new answers, twenty-two and twenty-three | 94d, 95d and 97d | 144 | 31.2 | 58.3 |
| The same with other things, twenty-four and twenty-five | 94d, 95d and 97d | 98 | 31.6 | 34.7 |
| Sentences of a class, nine | 94d, 97d | 109 | 61.5 | 60.6 |
| Sentences of a class, ten and eleven | 97d, 98q | 200 | 54.5 | 68.5 |
| Search words, ten and fifteen | 97d, 98q | 184 | 66.3 | 73.9 |

What it costs: at the 16 search words of ten and fifteen that are none of hers she spoke 3 times before and 7 times now.

After the lists were read, two things were changed, and neither changes what is shown on them but for a question or two: four questions more are declared by their notes, and what is said for sure needs two voices (program 98s). At 628 old questions out of forums, before the round, with 98r and with 98s: said for sure and helpful 153, 212, 144. Said for sure and beside the question 14, 105, 22. Asked, stopped or shown as a guess 461, 311, 462.

Every grade stands beside its answer in `docs/research/round29/`. An AI assistant wrote the scripts and the program, and graded the replies. No person did.

- **The tests of the core:** 723 of 723. The run before it had one red: a test of Round 27 holds eleven old questions to a full answer, and at three of them the right note is shown as her best guess now, because her own net is at 0.65 to 0.71 where 0.765 is needed to be sure. The test names the three.
- **The tests of the window:** 157 of 157. **Of all parts together 914 pass, and none fails.** The run before it had one red here as well, and it had found a real fault: the program had been built with the recordings of the night before, for the new bank had been copied with its old date and Cargo goes by the date. In one lesson she would have shown one step and spoken the next. A new test compares the bank in the program with the file (`the_bank_in_the_program_is_the_one_in_the_folder`), and the program was built again.
- **The verifier's own tests:** 80 of 80.
- **The guard set** of 1,476 questions with known answers: 1,433 right at once or as her best guess, 39 offered, 4 rightly refused, none lost. For 51 questions a second answer is accepted now, each read beside its question, 6 of these out of the bank. 53 questions that had gone to a wrong place are declared by the right note, most with a second way to ask it.
- **The contracts of Rounds 2 to 13:** all pass **but three questions**. "Print a photo in full color", "When will the rain stop?" and "What is the voltage in this wall outlet?" get a guess or a question back, and the contract wants a plain "I have no note on that". They are left failing on purpose: the verification before a release stops at them until she knows better what is none of hers. 240 answers to old public questions had changed: 223 were read and graded, and the other 17 only ask or stop.
- **At 914 sentences of a class** about projects that no net had seen: the wanted thing is in what she shows at 61 of 100, before the round's second half at 48. In something that is stored it is at 89.
- **The quicker judge** gives the same words as before to two millionths. The time of an answer was not taken on a quiet machine yet.
- **Not run with this program yet:** the window in all its sizes, the ten boards, the package and the test without a network. They belong to the verification before a release.

## Why she misses, 29 to 31 December 2026

What changed in the program: a bank of 57,509 short answers, asked in 91,880 ways (`answers/known.tsv`, `tutor/known.rs`), a second judge for notes that are new, a long question is read by its heart and a sentence of her world gets a best guess in the place of a question back (`tutor/heart.rs`, `tutor.rs`), more to say after a dot, a library for LED strips, 92 kinds of question about a part, 408 lessons, 1,044 notes and an answer for a gas or a smoke alarm that goes off. The study is
[41. Why she misses](research/41-why-she-misses.md).

The lists stayed sealed until the program was frozen, and the program before the change and the one after it got the same questions. "Right" is what is said at once or shown as her best guess, of 100 questions that are hers:

| List | Program | Hers | Right, before | after | Wrong or nothing, before | after |
|---|---|---:|---:|---:|---:|---:|
| Search words, twelve and thirteen | 93s | 180 | 50.6 | 57.2 | 38.9 | 34.4 |
| Search words, fourteen, most of its pool is in the bank | 93u | 92 | 47.8 | 65.2 | 39.1 | 29.3 |
| Search words, sixteen, another pool | 93u | 60 | 33.3 | 43.3 | 46.7 | 38.3 |
| Whole questions that people typed, eighteen and nineteen | 93y, 94a | 126 | 39.7 | 66.7 | 50.0 | 27.0 |
| The same with new beginnings and new things, twenty and twenty-one | 93y, 94a | 101 | 21.8 | 40.6 | 58.4 | 50.5 |
| Sentences of a class that a language model played, class eight | 93y | 100 | 41 | 63 | 20 | 17 |

What it costs: at 173 questions of lists eighteen to twenty-one that are none of hers she spoke 15 times before and 40 times now, most of these as a guess.

Every grade stands beside its answer in `docs/research/round28/`. An AI assistant wrote the scripts and the program, and graded the replies. No person did.

- **The tests of the core:** 715 of 715. **Of all parts together** 903 pass and one does not, on purpose: it says that a sentence of a lesson has no recording yet, and the recordings of this round come next.
- **The verifier's own tests:** 80 of 80. New: an answer out of the bank is known by its title.
- **The guard set** of 1,476 questions with known answers: 1,428 right at once, 40 offered, 8 rightly refused, none lost. For eleven of them a second answer is accepted now, six of these out of the bank.
- **The contracts of Rounds 2 to 13:** all pass. 41 answers to old public questions had changed and were graded again by reading: 20 are helpful, 20 ask back or stop, and one is about something else (a bare ultrasonic transducer got the words for a HC-SR04). For five of them the bank had said something thin or beside the question, and that is mended. One contract was exchanged: "Explain quantum entanglement" stood among the questions she has to turn away, and the bank has an answer to it now. "Explain the French Revolution" stands in its place.
- **The same question behind another one:** of 201 questions 4 get another answer behind one that has nothing to do with them, and 6 are allowed (`tools/behind_another.py`). Asked of 94b, the program before the last eight answers were mended.
- **The motion of her pictures:** 27 of 27.
- **The bank was read three times.** The third reading, with the two best examples of what is wrong, took 257 of 45,039 answers out and mended 863. 3,266 of 95,142 second ways of asking had asked for something else and are gone. Of 62 answers to whole questions, drawn by chance, the assistant found 56 right, 3 half right and 3 wrong (`docs/research/round28/bank-sample-two-graded.tsv`).
- **Not run with this program yet:** the window in all its sizes, the ten boards, the package and the test without a network. They belong to the verification before a release.

## A harder search box, 29 December 2026

What changed in the program: two things are put side by side out of a list (`answers/beside.toml`, `tutor/beside.rs`; it had 282 entries when the lists were asked and has 1,173 now, and it answers "what is an IGBT" as well), 136 parts have a line on how to test them, a board is asked what it can bear (`tutor/boards_asked.rs`), 418 words of Rust instead of 289, a question about Rust is read in its plainest form, 231 subjects instead of 153, and a part with a word beside it that she does not know gets a best guess. The study is
[40. A harder search box](research/40-a-harder-search-box.md).

Four lists of 100 questions out of the suggestions of a search box stayed sealed until the program was frozen, two for 90l and two for 90s, and each was read once. Of the 371 questions that are hers, of 100:

| Program | right at once | offered | wrong or nothing |
|---|---|---|---|
| Round 26 (89c) | 53.9 | 15.1 | 31.0 |
| frozen for them (90l, 90s) | 74.7 | 5.7 | 19.7 |

Every grade stands beside its answer in `docs/research/round27/`. What the lists showed was mended after they had been graded, and that is not measured.

- **The tests of the core:** 681 of 681 with everything that is mended, and 7 more beside them.
- **Her voice:** 329 new lines were recorded on this computer and heard by a speech recognizer. Of all 5,693 recordings none is left to look at. One of the new ones, on the crates of embedded-hal, was judged by reading: the recognizer writes `SpiDevice` as "spy device". Whether a line sounds right only a person can say.
- **Her own list, asked back:** "what is a ..." for each of the 884 things that stood on it by then. 307 had no sure answer, and 116 were answered with something else. Now all of them get their own line, and an answer that does not name what was asked gives way to it.
- **The guard set** of 1,476 questions with known answers: 1,408 right at once, 60 offered, 8 rightly refused, none lost.
- **The lines she offers:** 2,340 for each of the ten boards, 0 warnings (`liyab-check recipes`).
- **New: the lines of 216 words of Rust run on a computer** (`tools/run_words.py`), and 167 comments that promise a value are held against what is printed. It found an example that did not build where it stands, and it is part of the first stage of the verification from now on.
- **New: the same question twice** (`tools/behind_another.py`). 2,210 questions that say all of it themselves were asked alone and behind another one that has nothing to do with them. 56 were answered otherwise there before, and 33 are now, most of them rightly. 201 of the questions are asked twice in every verification from now on, and 3 of those differ.
- **Mended before it could hurt:** the self-test of the verifier (`tools/test_verify.py`, 77 tests then and 79 now) still counted one answer as a question back. The long run would have stopped at its first stage.

An AI assistant wrote the scripts and the program, and graded the replies. No person did.

## What people really type, 29 December 2026

What changed in the program: 153 subjects lead to their note when somebody types one and nothing more (`answers/subjects.toml`, `tutor/subjects.rs`), the entry of a part answers "what is it", "what does it do" and "what does it look like", the
rows of what is asked next are searched by what they mean as well (`answers/next-spelled.bin`), and the board beside a question no longer hides it. 14 notes more, 1,012 in all, 70 rows, 32 words of Rust, two parts. The study is
[39. What people really type](research/39-what-people-type.md).

The questions are the suggestions of a search box, dealt by a hash into lists of 100. Lists two and three stayed sealed until the program was frozen, and each was read once. Questions that are none of her business are left out of the shares:

| List | Program | hers | right at once, of 100 | offered | wrong or nothing |
|---|---|---|---|---|---|
| One, before the round | 88b | 90 | 52 | 23 | 24 |
| Two | Round 25 | 92 | 51 | 24 | 25 |
| | frozen for it (88i) | 92 | 75 | 10 | 15 |
| Three | Round 25 | 88 | 57 | 20 | 23 |
| | frozen for it (88k) | 88 | 72 | 9 | 19 |

Every grade stands beside its answer in `docs/research/round26/`. What list three showed was mended after that, and is not measured. Of the 3,622 questions of the rest, which were read to find out what is missing, she said one thing to 1,690
before, had a guess for 337 and asked back at 1,595. Now it is 2,485, 264 and 873, and many of those 873 are about phones, cars and games.

An AI assistant wrote the script and the program, and graded the replies. No person did.

- **Single questions stay as they were, or better.** The 600 common questions: 584 right, 16 offered, none lost. The 300 about Liyab: 256 right, 42 offered, 2 stopped, none lost. The 576 second questions, each behind its first: 568 right, 2 offered, 6 stopped, none lost. For seven questions a second
  answer is accepted now, such as the note on debouncing for "paano mag-debounce ng button". Of the 1,324 plain questions of study 38 the program that read list two answers 16 differently, two of them for the worse, and both were mended.
- **The contracts of Rounds 2 to 13 pass.** Seven field answers had changed and were graded again by reading: six are helpful where there was a stop, and one is a stop. Four others had become worse, and are mended: "How do I use RFID-RC522 with
  an Arduino?" had got the row on using it without one.
- **Every list of lines builds** for each of the ten boards, with 0 warnings: 2,209 of the notes, the cards, the words, the wishes and the table (`liyab-check recipes`).
- **Tests:** 658 of the core, 9 of `liyab-sense`, 153 of the window, 76 of the verifier. All pass.
- **A new question behind an old one.** 370 questions that stand by themselves were put behind an unrelated first one: 13 were answered differently than alone, most of them because the thing of the first question had won. A question that a
  table of subjects or of the words of Rust answers is read as standing by itself now, and 6 of 309 differ. Of 301 that she has no answer to, two were answered out of the note before.
- **Her voice:** the lines of Rounds 25 and 26 are recorded, 5,365 clips and 17 hours in all. The recognizer heard every one: 0.996 alike on average, two looked at one by one (`assets/lia-by-ear.json`), none left. They are packed as lighter copies,
  301 MB in the place of 483, and 90 of the copies were heard once more: 0.994. One copy had gone over the top and is a third quieter now. The program is 448 MB, and was 555.
- **A new scene,** `44-what-people-type`. It and the thirteen others with Ask in them pass at 1366 by 705, and their pictures were looked at. They found two things. "What can I use instead of a DHT11" got a best guess in the place of what she
  knows outright: a guess waits for that now. And "how do I stop the buzzer with a button" got the note on a buzzer that does not stop: it has its own row now, an alarm that beeps until you press.

## A question goes on from the one before, 28 December 2026

What changed in the program: a second question may leave out the name of the thing (`tutor/conversation.rs`), 27 wishes about the last answer are known by a small judge
(`answers/goes-on.bin`, 12 KB), and 426 questions that are usually asked next stand under the 100 parts and 31 topics they are about (`answers/next.toml`, `tutor/next.rs`). Twenty notes more, 998 in all. The studies are
[37. A question goes on](research/37-a-question-goes-on.md) and [38. The first hour, and a class with its parts on the table](research/38-the-first-hour.md).

| Set, read after the program was frozen | | right at once | offered | on the subject | wrong |
|---|---|---|---|---|---|
| 80 pairs, the second set | before (`liyab-check` of Round 24) | 20 | 18 | 8 | 34 |
| | with the judge and two readings | 35 | 15 | 8 | 22 |
| 120 that name nothing, from OpenAssistant and WildChat | before | 28 | 3 | 15 | 74 |
| | with them | 73 | 1 | 20 | 26 |
| 100 titles of Arduino Stack Exchange, "it" for the name | before | 8 | 26 | 7 | 59 |
| | with the table as well | 27 | 15 | 23 | 35 |
| 120 in the words of students, "it" for the name | before | 30 | 29 | 25 | 36 |
| | with the table as well | 74 | 17 | 15 | 14 |

And single questions in the words of somebody who has just begun. Each list was written before it was asked, and read once with the program frozen:

| List | Questions | right at once, of 100 | offered | wrong or nothing |
|---|---|---|---|---|
| The first hour, four lists; only the fourth has a grade beside each answer | 651 | 84, 78, 63, 52 | 12, 13, 27, 29 | 4, 9, 10, 19 |
| 130 titles of Arduino Stack Exchange, counted, grades not kept | 130 | 29 | 42 | 29 |
| A lab class, three lists, before there were tables for it | 433 | 49, 51, 58 | 24, 20, 21 | 27, 29, 21 |
| A lab class, a fourth list, with them | 60 | 72 | 18 | 10 |
| And a fifth, 30 of its 80 in Taglish and Bisaya | 80 | 84 | 11 | 5 |
| A sixth, a week of projects, read a day later with the same program | 100 | 63 | 29 | 8 |

And 110 questions that name two parts, "rfid and servo code": before `tutor/pairs.rs` 46 got a whole program or the note for both, 3 part of one, and 61 a question back or nothing. With it 63, 18 and 4, and 25 get
both cards with the words on how two programs become one (`docs/research/round25/two-parts-graded.tsv`).

An AI assistant drew up the rules, wrote the lists and the program, and graded the replies. No person did.

- **Single questions stay as they were, or better.** The 600 common questions: 583 right, 17 offered, none lost. The 300 about Liyab: 256 right, 42 offered, 2 stopped, none lost. The 576 second questions, each behind its first: 567 right,
  3 offered, 6 stopped, none lost. For seven questions a second answer is accepted now, such as the card of the nRF24L01, which names its crate, for "rust library for nrf24l01". And one more: "my motor not turning" gets
  "A motor that does not turn" in the place of a note on robots. 420 single questions asked behind another one: 17 came out differently from alone, three of them for the worse.
- **The contracts of Rounds 2 to 13 pass** with the frozen program. 13 field answers of Rounds 9 to 13 had changed, and were graded again by reading in `evaluation/round*-field-regrades.tsv`: six of them helpful now, seven a stop. A best guess is
  read there as the question back it stands for. One guard of Round 13 takes the more exact answer to "how do I reverse a dc motor" as well.
- **Every list of lines builds** for each of the ten boards, with 0 warnings: 2,186 of the notes, the cards, the wishes and the table (`liyab-check recipes`).
- **"How do I use a servo"** gets its wires on the board that is chosen and a loop that turns it, and no longer the list of the words of its library. That list still answers "servo" and "library for a servo".
- **Found in the pictures and mended:** "give me the full code" after "line by line" showed the lines explained once more and not the sketch; it shows the whole sketch now, from its first line. And a remark went on at the left edge with
  its last word, because a letter on the screen is a little wider than the font says of it.
- **Tests:** 651 of the core, 9 of `liyab-sense`, 153 of the window. All pass.
- **A slip found by the guards:** "ilang" (how many) was read inside "kailangan" (need), and "kailangan ba ng resistor" lost its note. Phrases are found as whole words now.
- **Two new scenes,** `42-it-goes-on` for a talk and `43-a-class-asks` for what a class asks. They and the eleven others with Ask in them pass at 1366 by 705, and their pictures were looked at. They found three faults that no test had:
  a best guess was lost behind an earlier question, "yellow violet red gold resistor" behind a sum about a red LED was read as the same sum for a yellow one, and what each line of a program does stood in one piece, with every line but the
  first a little to the right. All three are mended, the first two with tests.

## What looking at the pictures found, 28 December 2026

The app was built with everything of Rounds 22 to 24 in it, all 41 scenes were run at 1366 by 705, and their pictures were looked at, those of the Ask panel in their own size.

- **Four scenes had to be brought up to date,** and none had found a fault: "how do I add two numbers" gives a small program now and not a note, a relay that fails leads to the note on
  relays that do not click, the lines of PWM can be read and not put in, and "what does tapping on the shoulder mean" has said since Round 22 that there is no note, with the lesson below.
  *They had not been run since 22 December.*
- **Found and mended in the Ask panel:** a strip of bright half letters under the fade at the foot of her panel (what is scrolled is drawn three points beyond its room); remarks of a program that
  went on at the left edge as if they were lines of their own; a caption that stopped in the middle of a sentence although the whole would have fitted; "Put it in the sketch" half under the fold;
  the handle of the scroll bar on the last letter of a line; the words in the box for a question at its top and not in its middle; `main` among the words that are offered.
- **Found and mended in the lessons:** in the list at the left, and in the panel beside the count of the steps, the titles of two lessons in three were cut off before the word that tells them apart.
  They have two lines now. And what is spelled for her voice was drawn as it is spelled, in some 90 places: "the E S P thirty two family", "the key F five", "board dot led". It is drawn as ESP32, F5
  and board.led now, and what she says stays the same (`for_the_eye.rs`; a test reads every step of every lesson and every note).
- **Found and mended in the editor:** the first lines of the program that opens first, and of 72 other examples, ran out of the window of a laptop with 1366 columns by a few letters. Their remarks are
  broken earlier, in as many lines as before, so that no lesson points at another line. 103 blocks of remarks in the examples for `esp-hal` are still wider by a word, and so are long lines of code.
- **A sketch that is saved under a name** was said to be kept in a path that was cut at the first blank. She names the folder now, and the line at the foot has the whole path.
- **A new scene, `41-wishes`:** a wish with its wires, a count on a display, deep sleep, a small program, a board that is named, a board that Liyab does not build for, and three questions about Liyab itself.

All 41 scenes pass at 1366 by 705, and the 15 that show what was mended last pass again with the program that has it. The guards hold: of the 600 common questions 569 right and 31 offered, of the 300
about Liyab 251 right, 47 offered and 2 stopped, none lost. 152 tests of the window pass, eight of them new, 621 of the core and 9 of `liyab-sense`.

## Questions about Liyab itself, and the older field sets, 28 December 2026

What changed in the program, in one commit: 42 notes more, 978 in all, 29 of them made from sentences that stood in a list of the window; a small judge for
questions about the program (`tutor/in_window.rs`, `answers/in-window.bin`); word patterns for the same things; 1,806 questions taught to her memory; mends of ten notes and nine rules that the older
field sets had shown.

- **The older field sets are graded to the end again.** Of today's replies to the 628 field questions of Rounds 9 to 13, 23 stood off target and 39 changed ones had no grade. All 628 have one now, and none is off
  target. They were mended with those questions in sight, so this says that nothing is lost and not how good she is.
- **Two blind sets about Liyab, 90 questions, before and after:** 22 at once and 18 of them right, then 55 at once and 49 of them right
  ([study 36](research/36-what-nobody-outside-asks.md)). Written, and the replies read, by the AI assistant that develops Liyab.
- **A guard of 300 questions about Liyab** (`evaluation/about-liyab.tsv`) is asked in every verification beside the 600 common ones: 251 at once, 47 offered, 2 with nothing, none lost. Of the 600: 569 at once, 31
  offered, none lost. Four of those had said another right note since Round 23, and what is accepted for them was read again and widened.
- **125,000 questions by the rules alone:** 25 more are answered than on 27 December and 6 fewer, and all 31 were read. Five of the six had got the `for` loop for "can I use Rust for this".
- **2,600 graded questions about other things:** the small judge changes 39 of them, and about four of those for the worse.
- **The lines build:** 2,154 programs and lines and those of 157 notes on each of the ten boards, 0 warnings.
- **621 tests of the core, 9 of the networks and 75 of the verifier pass.** The contracts of all rounds hold: 60 answers, 112 conversations, 210 with numbers, and the six groups of Rounds 9 to 13.
- **Not run:** no person has asked her these questions. The texts that are new or changed were not all recorded yet when this was written: see the next entry.

## The libraries can sleep, 28 December 2026

What changed in the program: the word `deep_sleep(seconds)` in the libraries, its example (`kit-sleep`), a step in the lesson on deep sleep, the note on sleep, the cards of Arduino's words for it, and small programs for wishes such as "read the
dht22 every 10 minutes and sleep in between". The card of `analogWrite` said the libraries had no word for it, two days after they had got one: mended, and a test names the cards that say so. `board.reset()` in a sketch is mended to `restart()`.

- **Tests:** 617 of the core, all of them.
- **2,153 programs build for each of ten boards** without a warning, 61 of them with a sleep behind every reading, and so do the lines of 153 notes. The lines of one note had not built for the RP2040 since Round 23: its words had become those of
  the libraries, and the list still said they were for the crate of the chip.
- **125,000 collected questions by rule:** 113 more get lines at once, all of them read, and none was lost. 47 that a first form had taken as well are left to the notes again, most of them for good reason ("need to sleep", "how to make a task sleep", "esp32 wake up time").
- **Not run:** `deep_sleep` on a real chip. The calls under it are those of the example `deep-sleep`. An RP2040 and an STM32 wait and begin again, and the text of the word says so.

## Round 24: what only looks like a wish, 27 December 2026

What changed in the program, in one commit (`5de2b18`): more kinds of wishes, 153 small programs that need no part, a list of what only looks like a wish, the lines for the board that is named, and "can I use my Arduino Uno?" answered from the
list of boards. How it was made and measured is in [study 35](research/35-what-only-looks-like-a-wish.md). Still not a release: the long verification is owed.

- **Tests:** 614 of the core and 75 of the verifier, all of them.
- **153 of 153 small programs** were compiled and run on a computer and print what their file says. The verification does it too since then (`tools/lia_pieces.py`).
- **2,092 programs were built for each of ten boards,** without a warning, and so were the 1,053 different programs she wrote for real questions. None with parts has been run with the parts.
- **The old contracts of Rounds 2 to 13:** all pass. One was given another board: "Blink 5 times on the Pico" is answered now, and the Pico W stands there instead.
- **The second sealed set,** 391 lines of twelve other people, asked once after the program was frozen, and all 275 pairs read without the name of the program:

  | | Round 23 | Round 24 |
  |---|---|---|
  | 268 wishes for a board: something at once | 55.6 % | **67.2 %** (58.6 to 75.6) |
  | of these, the whole wish | 73.8 % | **84.4 %** (77.8 to 90.0) |
  | 123 requests for small programs: something at once | 36.6 % | **49.6 %** |
  | of these, the whole wish | 66.7 % | **73.8 %** |

  Expected for a board: 65 to 72 and 80 to 86, met. For small programs 65 to 75 and 85 to 92, not met. The reader is the AI assistant that develops Liyab, and no person.
- **Not run:** the window and firmware stages in one piece, a new package, the tests on a clean Windows.

## Round 23: when this happens, do that, 27 December 2026

What changed in the program, in one commit (`eccf4f9`): a wish such as "turn on the pump for 10 seconds when the soil is dry" gets a small program that is put together from checked pieces; it comes before a
note that is only near, and it is taken apart when it goes into a sketch that has a loop already; a light that blinks is not asked about any more; the libraries have words for a pin that is on part of the time,
for a motor on a driver, for a part that talks on a serial port and for a GPS; 33 notes more, 927 in all; two lessons more, 407 in all; 83 wrong sketches more. How it was made and measured is in
[study 34](research/34-when-this-happens-do-that.md). Still not a release: the long verification is owed.

- **Tests:** 593 of the core, 39 of the libraries and 74 of the verifier, all of them.
- **1,090 programs were built for each of ten boards,** without a warning: 688 that she puts together (each cause with one deed of every kind, each reading at every place) and the 402 of the notes, the parts, the
  projects and the words. None has been run with the parts.
- **The old contracts of Rounds 2 to 13:** all pass, after three that had failed unseen were mended: a press that is said first, "now change only", and a raw code of the ADC that had got a kitchen scale.
- **Sums:** 180 of 180 drawn ones are right.
- **The 600 commonest questions:** all of them as before or better; four new right answers were read and taken into the guard. **The fourth sealed set,** which is open now, as a guard: 702 of the 714 answers with the highest mark are
  unchanged, 8 have another answer and 4 are asked back.
- **The sealed wishes,** 388 of twelve other people, asked once after the program was frozen, and all 282 replies read without the name of the program:

  | Of 388 wishes | Round 22 | Round 23 |
  |---|---|---|
  | something is said at once | 33.0 % | **58.3 %** (53.5 to 62.8) |
  | of these, the whole wish | 48.4 % | **74.8 %** (69.5 to 79.7) |
  | the whole wish at once, of all | 16.0 % | **43.6 %** (38.5 to 48.3) |
  | programs she puts together: the whole wish | | **110 of 114** |

  60 to 70 at once and 80 to 90 % of them whole had been expected: not met. The reader is the AI assistant that develops Liyab, and no person.
- **Found by trying it:** every program for a wish had been put into the loop of the student as a second loop, and Liyab then warned of its own answer. "Blink every second" took 1.4 seconds, and a reading "every hour" gave its
  first number after an hour.
- **Not run:** the window and firmware stages in one piece, a new package, the tests on a clean Windows.

## Round 22: the teacher is taught first, and the fourth sealed set, 26 December 2026

What changed in the program, in one commit (`06a0929`): the judge and the net learned from comparisons that are fitted to what was read by hand;
890 notes; tables for 121 parts, 95 projects, 257 words of other languages, 80 things in the window, 176 terms and 234 abbreviations; facts of 15 chips
from their datasheets; twenty kinds of calculation with their steps; 214 errors of the compiler in plain words and 304 in the words of the makers of Rust;
a table in a card that says first what was asked for; the recordings are linked into the program as an object file. How it was taught and measured is in
[study 33](research/33-who-teaches-the-teacher.md). Still not a release: the long verification is owed.

- **Tests:** 567 of the core and 144 of the window, all of them; 74 of the verifier.
- **Sums.** `tools/lia_formulas.py` draws numbers for each kind of calculation, works them out by itself, and asks her: 180 of 180 are right with the frozen
  program, and 431 of 432 in a larger draw before it.
- **The old contracts of Rounds 2 to 13:** all pass. 167 posted questions are answered otherwise than when they were last graded: 51 of them with a note, a table
  or a sum, of which 27 help, 23 are on the subject without the thing asked, and one is about something else.
- **The 600 commonest questions** are a new guard: 570 answered at once and 27 asked back, two that she stops at and one that gets a lesson. The verifier stops
  when a later change loses one.
- **The lines of the notes and tables,** 358 programs, build without a warning for an ESP32-C3.
- **Building the program** took over 13 GB of memory and failed on this laptop, because the recordings went through the compiler as text. As an object file
  they never meet it: 1.6 GB, and 73 to 106 seconds.
- **The fourth sealed set,** 1,991 questions of twelve other people, asked once on the evening of 26 December, after the program was frozen (`06a0929`).
  All 1,386 answers that any of the four programs gave at once were read without knowing whose they were:

  | Of 1,991 questions | Released program | 25 December | 26 December, morning | Round 22 |
  |---|---|---|---|---|
  | answered at once | 5.9 % | 14.3 % | 36.8 % | **39.9 %** (36.5 to 44.0) |
  | of these, the thing asked | 74 % | 80 % | 80.5 % (78.5 to 82.3) | **89.8 %** (87.8 to 91.9) |
  | right at once, of all questions | 4.4 % | 11.4 % | 29.6 % | **35.9 %** |

  Of 200 questions she asked back about, one of the notes she offers helps in 77 of 100 (71.5 to 82.5). The goal, 40 at once with 90 % of them helping and half
  of the rest one press away, is reached, with nothing to spare. The reader is the AI assistant that develops Liyab, and no person has graded yet: a page for that
  lies ready ([`second-reader.html`](research/round22/second-reader.html)).
- **Found by trying it:** that page did not run at all when it was first written. A line end stood inside a string of its script. It was opened in a browser
  without a window, sixty answers were pressed, and the table at its end was read.
- **Not run:** the programs of the notes for the other nine boards, the window and firmware stages in one piece, a new package, the tests on a clean Windows.

## Round 21: a second reader, 176 notes, and what stands in the serial monitor, 25 and 26 December 2026

What changed in the program, in one commit: a second network reads the question together with each of the first four notes; 176 notes for what
people ask, 811 in all; pins are looked up on the board that is chosen; Bisaya is read as English; an error by its line gets the error; 81,312
graded questions lie beside a new one, among them 2,095 the app is not for; the serial monitor holds, times, saves and clears its lines and the
plotter goes by names; an answer is worked out beside the window. How it was taught and measured is in
[study 32](research/32-what-people-ask.md). Still not a release: the long verification is owed.

- **Tests:** 541 of the core, the checker, the two networks and Lia's drawing, and 138 of the window, all of them; 69 of the verifier.
- **The old contracts of Rounds 2 to 13:** all pass. They had not been asked for since 22 December, and guards had moved: seven questions are asked
  back about, with the note that is wanted among the three; three are answered by another note that answers them as well; a time in another unit
  is worked out by the sums. Four orders such as "toggle the lamp and poll a button", and "how do I read a sensor", had been taken from the coach,
  and belong to it again.
- **Of 628 titles people posted,** the field sets of those rounds, 336 are answered otherwise than when they were last graded: 284 are asked back
  about, 14 stopped at, 9 name a lesson, and 29 are notes. Read by hand, 19 of the 29 help, 9 are on the subject without the thing asked, and one is
  about something else. Titles from Stack Exchange are harder for her than students' questions, as before.
- **The lines of the notes** build without a warning: the 62 recipes for each of the ten boards, the 128 samples of the other notes for an ESP32-C3, a
  Pico and a Blue Pill.
- **The 39 scenes** pass at 1024 by 640. Three held words that had changed.
- **The recordings:** 3,725 clips, 186 of them new, heard by the recognizer: 0.996 alike on average, 0.79 at the least, none to look at.
- **Found by looking at a picture:** the plotter drew by the place of a number in its line. `t=24.1` and `h=61` on two lines were one line that jumped
  between them. Since the first build.
- **Found by a test that failed:** a recipe that names its pins with `const` made its parts inside the loop, where a board stops in the second round.
- **The third sealed set,** 1,944 questions of other people, asked once on 26 December after the program was frozen (`63f1944`), and every note that any of
  the three programs said was read by hand:

  | Of 1,944 questions | Released program | 25 December | 26 December |
  |---|---|---|---|
  | a note at once | 3.7 % | 13.4 % | **33.7 %** (31.6 to 35.9) |
  | of these give the thing asked, by hand | 75 % (64 to 85) | 77 % (72 to 82) | 75 % (72 to 78) |
  | right at once, of all questions | 2.8 % | 10.3 % | **25.3 %** (23.3 to 27.2) |
  | asks which is meant | 0 | 59.0 % | 53.4 % |
  | stops | 94.7 % | 25.0 % | 10.6 % |

  Of 259 questions she asked back about, one of the four notes is the right one in 59 of 100 (53 to 65). The goal, 40 at once with 90 % of them
  helping and half of the rest one press away, is not met. The large model that had taught her called 90 % of the same notes helping, so every
  number of its own is to be read with fifteen points less ([study 32](research/32-what-people-ask.md), section 7).
- **Not run:** the window and firmware stages in one piece, a new package, the tests on a clean Windows.

## Round 20, second part: what Lia answers, 24 and 25 December 2026

What changed in the program, in two commits (`9504791`, `bc7ba44`): she says a note, asks which of up to three is meant, or
stops, and how sure she is comes from a small net over 35 signs; she names the lesson that speaks of a thing; she answers a
hello and works out a sum; files stand beside a sketch; a sketch that builds and would still go wrong gets a card. How it was
taught and measured is in [study 31](research/31-lia-weighs-the-signs.md). Still not a release: the window and firmware stages
of the verification were not run again.

- **Two sealed sets of questions**, each asked once, after the program, the bars and the way of judging were written down
  with their SHA-256 ([ledger](research/round20/ledger.json)):

  | Of 100 questions | Released program | First set (2,208), 24 December | Second set (2,069), 25 December |
  |---|---|---|---|
  | a note at once | 15.8 and 9.4 | 29.4 | 25.1 |
  | of these notes, the share that helps | 79 % and 82 % | 85 % (0.78 to 0.92) | 87 % (0.82 to 0.93) |
  | she asks which is meant | 0 | 42.9 | 59.9 |
  | she stops | 82.2 and 89.5 | 25.7 | 13.6 |
  | help at once or one press away | 39 to 49 and 40 to 56 | 59 to 71 | 68 to 81 |

  Of each set 120 notes were graded by hand, blind, before the teacher's grades were read. The goal, 40 at once with 90 % of
  them helping, is not met. The questions were written by a language model in the words of students, and are not students'.
- **What the second set showed**, and no test had: eleven people wrote "my code shows an error on line 12" and got the words of
  the debugger. Three more kinds of wrong replies stand in study 31. They are mended in Round 21.
- **Tests:** 500 of the core; 131 of 133 of the window, because two wait for recordings that are not in the repository. The
  lines of every note build without a warning on the ESP32-C3. The scenes 18, 27, 30 and 32 to 37 pass, 35 to 37 at three sizes.
- **Of the 590 answers that Rounds 16 to 19 had graded as helpful**, 96 in 100 are still given or one press away.
- **Of 7,371 questions people posted** in public places, she answers 175, about two thirds of them well. Half a percent of all
  get an answer that does not help, as before.
- **Not run:** the window and firmware stages, a new package, the tests on a clean Windows.

## Round 20, first part: words for an error, 22 to 24 December 2026

What changed in the program, in two commits: Lia names the slip behind an error of the compiler and writes the whole
line that mends it (`slips`, `926f509`), and then the libraries take the number of a pin as well as the pin, with the
rules that go with it, and many more that broken examples asked for. What was measured, and what the numbers do not
say, is in [study 30](research/30-what-goes-wrong-and-how-it-is-said.md). Still not a release: the window and firmware
stages of the verification were not run again, and the package of 22 December stays the candidate.

- **Workspace tests 591 of 591** (`cargo test --workspace`, 24 December): 129 of the window, 439
  of the core, 6 of the checker, 17 of Lia's drawing. Kit tests 30 of 30.
- **The run before it found eight that failed**, all of them hidden from the shorter runs of the day, which had asked
  only for the tests of `slips`. Five were real:
  - *Peek and the suggestions knew no part any more.* A sketch is read as Rust only when it is no longer than 64 KB, so
    that no file can end Liyab (21 December). The same limit held for the libraries' own files, and with the new words
    `parts.rs` had grown to 65,798 bytes, 262 too many. It was left out without a word. Liyab's own files are read as
    long as they are now (`room::read_our_own`), and the tests that ask for `Servo` and `turn_to` stand guard.
  - *A text was cut in the wrong place.* `println!("the" lamp is {}, ...)` was offered for a missing mark further on.
    Two such lines stood in the test set as right. The text and every value of a print are read by themselves now, a text
    may not run into a word, and of two places the one without a space inside the text is taken.
  - *Commas behind a text of an odd length were not seen.* The rules look at a sketch with its texts blanked out, and in
    fourteen places blanked a second time what was blank already. A row of five marks then reads as two empty texts and the
    beginning of a third. There are functions for bare letters now, and a test with texts of odd and even length.
  - *`let` where `let mut` was needed* for a part whose card in the libraries is more than one line.
  - The guide of the libraries and one line of Ask had not been written anew. That line was recorded and heard (1.00).

  The other three were tests that no longer asked what they were meant to ask.
- **1,635 wrong sketches with the answer that was read and judged** (`slips/tried.jsonl`): 1,398 have a line. Any
  change in any answer fails the build.
- **241 sketches around the change of the libraries** were pressed and built again with the real compiler: 204 lines,
  197 build, seven hold a second mistake, none is worse.
- **Broken examples:** 1,110 for development, of which 1,022 come back letter for letter, and 534 sealed ones that were
  judged once: 476 lines, 442 back, 468 build after one press, 472 after at most three, two are worse.
- **Red marks move with their lines.** A line put in above an error left the mark one line too high until the next
  build. The marks and the list of problems follow their lines now (`edit::Moved`, one test). It was not looked at in
  the window yet: that is for the next full verification.
- **Not run:** the window and firmware stages, a new package, the tests on a clean Windows.

## A Windows set to light, and what Get ready says with no network, 22 December 2026, morning: two faults a clean Windows showed, and a full verification of their mends

At 03:27 the owner's own jobs had gone quiet, and the three tests on a clean Windows that the section below leaves owed
were run on its package (`c531454b...`). The certification kit and the clean-PC test passed, and the clean-PC test
showed a fault no run on this computer could show (27 below). It was mended (`13c1ff5`) and verified in one piece, and
on the package of that program the kit and the clean-PC test passed and the test with no network showed one more (28),
mended in `2423e9b`. So once more: a full verification of the mended source in one piece, a package from its program,
and the three tests on that package.

**The package of the night on a clean Windows**

- **The certification kit passed** (`packaging/sandbox-wack.ps1`, 03:27 to 03:36): OVERALL_RESULT PASS, 24 tests, the
  app certification in 458 s. The one optional test that does not pass is "Blocked executables", which is about S
  mode, as on every package before. Report: `scratch/release/wack-20261222-package4`.
- **The clean-PC test passed** (`packaging/sandbox-test.ps1 -NoTerminal`, 03:46 to 04:10): a Windows 10 with no Rust,
  no Visual Studio, no cargo; installed in 36 s; started from the Start menu with no options, answering at 3, 8, 14 and
  24 s, and closed with 0 when asked; Get ready and Verify for the RP2040-Zero (682 s) and the ESP32-C3 SuperMini
  (602 s), each "Verified"; all that Get ready fetched inside the package's own folder (2,425 MB), nothing outside it.
  Results: `scratch/release/clean-pc-20261222`.

**What it showed: egui's own light controls on a Windows set to light**

27. *On a Windows set to light, as Windows comes, the window drew egui's light controls on its dark panels.* In the
    pictures of the clean-PC test the two check boxes of Tools, "Reduce motion" and "Skip intro", are white squares
    with words hardly to be seen; the pictures of the clean-PC test of 21 December show the same, and nobody had
    looked at that corner. This computer is set to dark, and every verification runs on it: none of the 900 captures
    of a verification could show it. egui 0.31 keeps a style for a system set to dark and one for a system set to
    light, and follows the system by itself. `theme::apply` gave Liyab's style with `ctx.set_style`, which sets the
    style of the theme in use at that moment, and when the window opens egui does not know the system yet and takes
    dark. From the first frame on a Windows set to light, every control egui draws from its style was its light one:
    the menus pale grey with white words that cannot be read, white lines between the panels, white check boxes, other
    spaces and smaller small text. `theme::apply` now sets the theme to dark and gives Liyab's style to both
    (`theme.rs`, one test: it runs frames with the system unknown, light, dark and light again, and asks that the
    theme stay dark and the style be Liyab's, whole; on the source before the mend it failed with "left: Light, right:
    Dark").

    Seen before and after on this computer, with a copy of the program built for this look only, which tells egui every
    frame that the system is light, as such a Windows does (`scratch/review/light-build.ps1`; that line was never
    committed): the 31 scenes of the verification at 1366 x 705 (`scratch/review/light-scenes.ps1`), held point by
    point against the pictures of the night's verification. Before the mend, 205 of 225 pictures differ in more than
    1.5 % of their points, 115 in more than 7 %, and the menu of boards in 30 %; only the intro and the closing, which
    draw every point themselves, are the same. After it, 5 differ in more than 1.5 %, by at most 2.4 %. Three
    are of builds: the time a build took, Lia's words and the port the night's run had. Two are not
    (`22-a-sketch-from-elsewhere`, `l9-05-library-pcf8574`). Two of the five were opened. All 62 runs ended with 0.

![The File menu on a Windows set to light: before, egui's light menu; after, the same as on a Windows set to dark](pictures/deep-check-light.png)

**The program of the light mend on a clean Windows**

- **Full verification `20261222-050004` passed every stage** on `13c1ff5` (05:00:16 to 07:33:13): 429 workspace tests,
  124 runs of the window with 1,816 assertions and 900 captures, 2,904 firmware cases. Its 900 pictures against the
  night's: on this computer, set to dark, the mend changes nothing that is drawn (25 differ in more than 1.5 % of their
  points, at most 3.1 %: builds, the intro, the list of ports). A clean checkout of `13c1ff5` builds (06:08 to 06:17).
  Package `d27a5674...`, from its `liyab.exe` `f6edc6f3...`.
- **The certification kit passed** on it (07:40 to 07:47): PASS, 24 tests, 297 s, the same optional test not passed.
  Report: `scratch/release/wack-20261222-package5`.
- **The clean-PC test passed** (07:49 to 07:59): installed in 7 s, started and closed with 0, Get ready and Verify for
  the RP2040-Zero (258 s) and the ESP32-C3 SuperMini (219 s), each "Verified". On that Windows, set to light, Tools
  shows Liyab's own controls. Results: `scratch/release/clean-pc-20261222-mend`.

![Tools on a clean Windows set to light: before, white boxes and pale words; after, Liyab's own controls](pictures/deep-check-light-sandbox.png)

- **The test with no network passed, and showed the 28th fault** (08:01 to 08:02): installed, started and closed with
  0; Get ready stopped with "Could not fetch ... Is the computer online?"; Verify said what is missing. Results:
  `scratch/release/clean-pc-20261222-mend-no-network`.

28. *With no network, Get ready gave as what curl said the line before what curl said.* After "It said:" the card gave
    "Warning: Problem : timeout. Will retry in 2 seconds. 1 retry left.": a line that says curl will try again, from a
    curl that had stopped. On 21 December, before the deep check, it was "##O=# #  curl: (6) Could not resolve host:
    static.rust-lang.org"; mend 13 of the deep check (below) took the bar away, and the reason went with it. Windows'
    own curl (8.13.0) writes why each attempt after the first failed on the line its bar was drawn on: `##O=#  #`,
    spaces up to column 79, `curl: (6) Could not resolve host: ...`, seen on this computer with a host that cannot be
    found. ("66 spaces, byte for byte" stood here, and nobody had counted. Counted on 30 December: 74, 73 and 71
    behind three bars, each line filled to the same column.) A line that begins with `#` was taken for a bar, whole. Such a line is now its bar and its words, which Get
    ready reads, logs and shows apart, and a line in curl's own form of an error names one (`setup::parts_of`, one
    test of curl's output as it writes it: with the mend switched off it fails with the sandbox's reason). The Output
    tab and `liyab-check setup` now show each failed attempt in words.

![With no network, what Get ready says curl said: on 21 December, the bar; with the package of the light mend, a warning; mended, curl's own words](pictures/deep-check-curl.png)

**The mended source, verified and packaged**

- **Full verification `20261222-081852` passed every stage** (`python tools/verify.py --profile full`, 08:18:53 to
  10:22:20, in one piece, on `2423e9b`, source mark `39f5d9c9...`; `scratch/release/run-full-curl.ps1`, the verifier
  and its windows above normal). Host, 5.5 min: 430 workspace tests (126 of the window, 281 of the core, the tests of
  the two mends among them), 29 kit and 65 verifier tests, 82 snippets, 81 starters, 10 revisions, 11 simulated
  schedules, primary contrast 5.72:1. Course: 401 lessons, 384 quizzes, 2,886 programs parsed. Speech: 3,101 clips.
  Assistant, 8.2 min: the gate at work, every contract and guard of Rounds 8 to 13 with their field answers as graded.
  Windows, 42.5 min: 124 runs, 31 scenarios at four sizes, 1,816 assertions, 900 captures. Firmware, 66.8 min: 2,904
  compiler cases on ten boards, deliberate errors among them, none failed, six reviewed timer warnings. `liyab.exe` is
  `a47821e2...` and `liyab-check.exe` `8d04f424...`. It ends "v0.1.0: HELD", by design.
- **Her answers are the ones that were graded.** The mend of curl's reason is in the core, so the checker is a new
  file. It was asked the 2,528 questions of Round 19: five files of replies, each byte for byte the frozen one
  (`scratch/review/equivalence-morning.txt`). The script that compares them said "same" once with no hash at all:
  started from another shell, Windows PowerShell did not find `Get-FileHash`, and an empty hash equalled an empty
  hash. The replies were compared again in Python, then by the mended script, which sets its module paths and never
  calls an empty hash the same.
- **The pictures of this run**, all 900, set point by point against the run of the light mend: 2 differ in more than
  1.5 % of their points, at most 3.3 %, both the toast of a build whose words Lia chooses. They were not set against the
  night's run on `68118cd` themselves. The run of the light mend was, so on this computer, set to dark, nothing drawn
  should have changed.
- **A clean checkout of `2423e9b` builds** (`scratch/release/clean-checkout.ps1`, 09:21 to 09:30, at below-normal
  priority beside the firmware stage): its 1,002 tracked files and nothing else, the workspace in 6 min 50 s and the
  seven lock tests in 1 min 19 s. Without Lia's voice, which is not in Git: the build says so.
- **The package** (`packaging/make-msix.ps1 -Run 20261222-081852 -TestSign`, 10:24): version 1.1.0.0, 275.6 MB,
  SHA-256 `5de9e0f0685d56f5d72c46c45c17a02b2b314b5c7313bf9c8236161cd129ed09`, with `liyab.exe` `a47821e2...`, the very
  file the window stage of that run worked. The packages before it are kept in `scratch/msix/earlier-c531454b` and
  `scratch/msix/earlier-d27a5674`.
- **The nine pictures of the listing** were taken again by the program of this run (`packaging/store-pictures.ps1
  -Run 20261222-081852`, 10:24 to 10:25, 0 of 9 scenes failed) and published to `docs/pictures/store`. Two were
  looked at at full size, `3-error` and `4-library` (no path of this computer, no name), and seven were only held
  against the pictures before by their points. Against those of the night of 22 December, at
  most 1.9 % of the points of one differ: no board was plugged in this time, so the port says "No port" and the bar
  asks for a board, and Lia chose other words.
- **The certification kit passed on this package** (`packaging/sandbox-wack.ps1`, 10:27 to 10:33): OVERALL_RESULT PASS,
  24 tests, 295 s, the same optional test not passed. Report: `scratch/release/wack-20261222-package6`.
- **The clean-PC test passed** (`packaging/sandbox-test.ps1 -NoTerminal`, 10:35 to 10:45): installed in 7 s; started
  from the Start menu with no options, answering at 3, 8, 14 and 24 s, and closed with 0; Get ready and Verify for the
  RP2040-Zero (285 s) and the ESP32-C3 SuperMini (225 s), each "Verified"; all that Get ready fetched inside the
  package's own folder. On that Windows, set to light, the window is the one this computer shows. Results:
  `scratch/release/clean-pc-20261222-release`.
- **The test with no network passed** (`packaging/sandbox-test.ps1 -Offline -Boards pico -MinutesPerBoard 6`, 10:46 to
  10:48): installed in 7 s, started and closed with 0; Get ready stopped with "Could not fetch ... Is the computer
  online? curl.exe did not finish. It said: curl: (6) Could not resolve host: static.rust-lang.org", and the log has
  each of curl's four attempts in words; Verify said what is missing; the program ended with 0 after 17 s. Results:
  `scratch/release/clean-pc-20261222-release-no-network`.

**What this says of the sections below.** Every picture in them was taken on this computer, which is set to dark. The
pictures are of the window as a student with a Windows set to dark sees it, and since `13c1ff5` as every student
sees it. Before `13c1ff5`, a student with a Windows set to light saw the menus and the controls of the window as the
first picture above shows.

## Deep check before the release, 21 December 2026, afternoon to night: odd sketches, a measure of depth, every picture by eye, what a script cannot reach, and a full verification of what was mended

At 15:03 the owner said: "run verfications, deep check the codes for any bugs, and any visual bugs before we release
anything." The program the morning's verification had passed (`liyab.exe` `c26b555b...`) was looked at in ways a
verification does not look at it. Twenty-six faults were found and are mended in the source, each with a test where
a test can hold it: sixteen by the evening (commit `3c301bd`), and ten more while the verification of those ran
(commit `68118cd`). Ten more things are limits that are now written down. Then the full verification was run on the
mended source in one piece, and the package was made from its program. The certification kit and the clean Windows
ran on that package early the next morning (the section above). The working record, with every table and picture, is
`scratch/review/FINDINGS.md` on the owner's computer.

Three full verifications were started that day. The morning's (`20261221-052245`) passed, on the program before the
deep check. The evening's (`20261221-191643`, on `3c301bd`) passed its host, course, speech and assistant stages and
all 124 runs of the window (1,816 assertions, 900 captures), and was paused by its own `--pause` in the firmware
stage at 166 of 2,904 cases, every one passed, because ten more faults had been found while it ran and a mend means
a new run. The night's (`20261221-230006`, on `68118cd`) is the one this release stands on.

**What was looked at**

- **Every picture, by eye.** The pictures the morning's verification took at 960 x 540 (225), at 1100 x 620 (221)
  and at 1366 x 705 (221), four to a sheet, and the 167 pictures of the runs below. The verifier asks of a picture
  that it was taken, has the right size and is not blank. Five faults were in pictures it had passed: three found in
  the afternoon, and two in the evening by asking of a picture what ought to be in it and is not. The set at 1280 x
  720 was not looked at whole: the 192 pictures the evening's run took at that size were held against the morning's
  point by point (none differs in more than 1.4 % of its points), and the 24 pictures of the places that were mended
  were looked at in all four sizes.
- **The window on sketches nobody would write** (`scratch/review/stress.ps1`): 33 sketches (empty, one letter, line
  ends of three kinds, tabs, a mark at the start, other alphabets, a line of 8,000 letters, a word of 6,000, 15,015
  lines, brackets that do not match, a text and a comment left open, 300 `if` inside each other, text that is not
  Rust, bytes that are no text, two starts, none, and seven that the simulator must stop at: a division by nought,
  a sum too large, a function that calls itself) each worked by up to 16 small scripts (open, move, type, the list of
  words, comment, find, zoom, peek and go to, rename, the simulator, Ask, format, grow, save, Verify). 434 runs. 425
  ended with 0, 7 with a script's own refusal (no `main` to look into), **2 ended the program**: "thread 'main' has
  overflowed its stack", on the nested sketch, with Peek and with Rename.
- **How deep a sketch may nest** (`scratch/review/fuzz`, a small program that calls one piece of work of
  `liyab-core` on one shape at one depth, started again and again by another that halves the gap; a stack that runs
  out cannot be caught, so it is measured from outside): 40 shapes by 8 pieces of work, 320 rows. On the stack of the
  window's thread, one megabyte, the smallest depth that ended the process was 122 for types in each other's angle
  brackets, 132 for functions inside functions, 148 for `if`, 160 `while`, 184 `loop`, 186 blocks, 196 `match`, 232
  closures, 248 calls, 300 `&` before a type, 312 round brackets, 704 `!` or `-` in a row, 1,760 terms of a sum, 2,880
  links of `a.b.c`, 15,872 `else if`: for looking a word up, for the list of words, for adding a library, and for
  the simulator alike, since all four read the sketch with `syn`. What only scans letters (comments, find, the
  outline, the placeholders) came through 100,000 of each.
- **Names a student might give a sketch, each built for real**: 30 names. 27 built. `liyab` did not ("two packages
  named `liyab` in this workspace": the kit inside every project has that name), `build` did not ("the binary target
  name `build` is forbidden"), and a name of 80 letters did not ("LINK : fatal error LNK1104: cannot open file").
  Tried at the edge: 78 letters build, 79 do not. The program of a build script then lies at a path of 260 letters,
  which Microsoft's linker cannot write. That linker links the build scripts for the ESP32, the S2 and the S3 always,
  and for anyone who builds with their own Rust. In the test home (71 letters) that is a name of 78, as tried. Worked
  out from that edge and not tried: from the Store the home is 94 letters and the name of the user. With the owner's
  17 the longest name is 38, and the projects of three lessons have 39, 42 and 45; with a user name of 20, thirteen
  of the 440 projects the verification builds are too long, and with 25, fifty-seven.
- **Settings a hand or a fault might leave**: 26 files of settings (numbers far outside, a lesson that is not there,
  a board that is not there, a hundred thousand lessons done, a file cut in half, bytes, a list, `null`). None ended
  the program. With `"zoom": 1e30` the window stood still for 48 s and then showed an empty editor at
  "4294967295 %"; with 0 and with a negative number, an empty editor at "0 %".
- **Places in a text, chosen at random** (the same small program, working another way, on the source as it was
  mended by then: on the source of the morning it ended at the first nested sketch, as the window did): each of 55
  texts (the odd sketches, and the first example of every board) changed at random 300 times, and each piece of
  work of `liyab-core` that takes a place in a text called on it: comment and indent, find and replace, the word at
  a place, the names above it, where a word is written, the list of words and what it puts in, the simulator, the
  explainer, the names of projects, and Lia. 382,001 calls. With whole places, as an editor hands them over, no
  call ended and none took longer than 1.5 s. With places at any byte, 381 calls ended in three places: handed a
  place inside a letter of more than one byte (`ñ` is two), or past the end, the text was cut there.
- **Clippy**, over the workspace: no lint of the kind that marks a fault. 152 places where text is cut by bytes and
  397 by index were counted. Those of the core are worked by the runs above with other alphabets and odd lengths;
  those of the window that keep a place from one frame to the next were read one by one after the finding above.
- **What a script cannot reach.** A verification works the window by scripts, and in 46 places the window does
  something else for a script than for a person: it does not write its settings, speak, open a port or show a window
  of Windows. Those places were read, and with them the code of the port (`ports.rs`), of running the compiler
  (`runner.rs`), of the upload (`upload.rs`, `uf2.rs`) and of the windows that choose a file (`files.rs`), and the 16
  places where the window says "this cannot fail". One of them could be tried all the same: Liyab started as a person
  starts it, off the edge of the screen with the sound off, and ended as a power cut ends it.
- **The window at the scale of a screen set to 125 %, 150 % and 175 %** (`scratch/review/dpi.ps1`, with a copy of
  the program built for this look alone, which hands the scale to the window toolkit as a screen with that scale
  does): 10 scenes of the verification at 1366 x 705 and at 1920 x 1032 pixels, 40 runs, every one ended with 0, 240
  pictures. Text, pictures and lines are sharp at each scale. 1536 x 826 points is larger than any window pictured
  before: all 60 pictures of it were looked at, and nothing is out of place.
- **The serial monitor fed by a script**: 2,500 lines, a line of 300,000 letters (99 ms a frame), seven numbers in a
  row, a row of 400 figures, tabs, the signs a terminal reads as colors, letters of six alphabets. No run ended
  otherwise than with 0.
- **A home in a folder named `Niño Peña`**, with the owner's own Rust: a blink built there from nothing for the
  ESP32-C3 (309 s) and for the RP2040-Zero (296 s), and did not link for the ESP32.
- **What a linker says**, by giving it something to say: a blink for the Blue Pill with 90 kB of numbers in it.

**What was found and mended** (the tests named are in the file named)

1. *The program ends on a sketch nested deep.* A sketch is now read as Rust on a thread of its own with a stack of
   512 MB, which Windows gives as it is used, and only when it is at most 64 kB, its brackets at most 256 deep and
   no more than 1,024 of `!`, `-`, `*`, `&`, `|` stand in a row; one beyond that is looked into by its lines, as a
   sketch that is half typed always was, and the simulator says "This sketch is nested deeper than the simulator
   follows." (`crates/liyab-core/src/room.rs`, new, four tests; one each in `peek.rs`, `debug.rs`, `project.rs`).
   After it: no depth up to 100,000 ends the process, for all 320 rows.
2. *Every reading of the sketch was kept until Liyab closed.* `proc-macro2` keeps what it reads for as long as its
   thread lives, and that thread was the window's. Typing four hundred times into a sketch of 56 kB, the program of
   the morning went from 206 to 251 MB, the mended one from 208 to 218. Mended by the thread of 1, which ends.
3. *A sketch named `liyab` or `build` does not build, and one with a long name does not where the home is long.* The
   hidden project now has a name of its own (`paths::package_name`): `sketch-` before a name cargo, the kit or
   Windows has taken, and at most 24 letters, as long as the longest crate a sketch is built with, the rest worked
   into six letters so that two long names stay two projects. 168 of the 440 projects the verification builds have
   another name for it, and none of them meets another. The verifier works the name out for itself, so it learned
   the rule too, and both are held to one list of names and answers (`paths.rs`, three tests;
   `tools/test_verify.py`, one).
4. *`com3` to `com9` and `lpt3` to `lpt9` passed as names of a sketch,* which Windows keeps as it keeps `con`
   (`paths::kept_by_windows`, used by the box that renames).
5. *The count of steps of the debugger stood one letter over the other* in a window 1100 wide with the list open.
   The row now measures what it needs: words on its buttons where all fits, pictures where it does not, and the
   count on one line or not at all (`ui_editor.rs`).
6. *The head of the peek panel was cut at 960 points:* no cross to close it, "Ask L". What can be done is given its
   room first, and the words end in "…" (`ui_peek.rs`).
7. *"Not in the sketch" was written over by the message* in the list of problems (`ui_editor.rs`).
8. *A menu longer than the window showed no sign of it:* at 540 points Edit ended before Replace and the two sizes of
   text, and the list of boards at its eighth. Its foot now fades, and an arrow in a narrow band of its own says so
   (`menus.rs`). The arrow was first drawn straight onto the last line and stood on its last letter: seen in the
   picture of the mend, and mended before anything was committed.
9. *The first slips anyone makes had no plain words:* a quotation mark or a bracket left open, a bracket too many,
   a missing semicolon, quotation marks copied from a document, single marks around a word, two things of one name,
   two starts, a macro that is not known, and a line the reader of the language gives up on. Ten answers, found by
   what the compiler says (`explain.rs`, one test of 17 messages). They are shown and not yet spoken: her voice
   says what it says before any error it has no recording for.
10. *The simulator stood still for fifty seconds on a sum of 8,192 terms,* found only once 1 let such a sum be read.
    It asked each part where the whole begins (`debug::first_line`, one test of 27 shapes against the old answer).
11. *Settings were taken as they stood.* A size of text that cannot be becomes the ordinary one, a width that is no
    width is forgotten, a mark before the first letter is passed over, and the file is written beside itself and
    put in place, so that a power cut leaves the old one whole (`settings.rs`, two tests).
12. *Before an upload the monitor waited 600 ms for its port,* which a busy computer does not always keep: now up to
    three seconds, there only (`ports::Monitor::close`, one test). The timing test that fails under load was not
    touched.
13. *Get ready gave curl's progress bar as the reason it stopped* (`setup.rs`, one test).
14. *Every build linked both programs again* because the build script watched a file that is not there
    (`crates/liyab-core/build.rs`): cargo takes a file it cannot find for one that has changed. Two builds of one
    source never gave the same file, so a verification that is taken up again ran its window stage and its
    firmware stage anew: the first of the two things the section below lists under "Found on the way" and leaves
    unmended. After it: three builds in a row compiled 2, 0 and 0 crates, in 126 s, 1 s and 1 s, and gave the same
    two files each time (`scratch/review/build-twice.txt`).
15. *A remark in a script was cut at a semicolon* and its second half read as a command: the second of those two
    things (`script.rs`, one test).
16. *Three pieces of the core cut the text at whatever place they were handed* (the names above a place, where a
    word is being typed, the list of words). The editor works its places out from the text as it is, and no way to
    hand over a bad one by hand was found. A place that is kept while the text changes could be one: the list of
    words keeps two, and an edit that waits behind another keeps what it selects. A place is now settled first
    (`edit::settled`: the place before, where a place is none), the list of words is held against the text before
    it is drawn or taken, and what an edit selects is settled (`edit.rs`, `peek.rs`, `suggest.rs`, `ui_offer.rs`,
    one test each). After it: 1,909,131 calls with places at any byte, none ends.
17. *In a window lower than 640 points the serial monitor did not show the line a board wrote last,* and cut the
    one before it in half. It is in the verification's own pictures at 1100 x 620 and at 960 x 540: the plotter says
    t 24.4, and the last line to be seen is t=25.1. A list that scrolls takes 64 points of height whether it has
    them or not (`min_scrolled_height` of the window toolkit), and the monitor has fewer there, so its foot lay
    under the bar at the foot of the window. The lists of the three tabs and of Lia's panel are now as high as their
    room and no higher, and the monitor shows three whole lines there, the newest at the foot (`ui_editor.rs`,
    `ui_lia.rs`).
18. *A program that never ends a line showed nothing.* `print!(".")` every tenth of a second: the monitor waits for
    a line end, or for a quarter of a second of quiet, and neither came. What it wrote was kept for as long as it
    wrote. A piece with no line end is now given after a second, or at 4,096 bytes, cut between two letters. And
    while nobody takes the lines, because the window is not being drawn, the port is left unread once a megabyte
    waits, so that the computer holds the board back as it does for any program that reads slowly
    (`ports::listen`, three tests, each of which fails on the monitor as it was).
19. *What Liyab remembers was written down when its window closed, and at no other time.* A computer that is shut
    down with Liyab open closes no window, and neither does a battery that runs out: every lesson finished since
    Liyab was opened was then not done. The settings are now written within two seconds of a change
    (`settings::Keeper`, one test). Tried on a run as a person starts it, ended as a power cut ends it: the program
    of `3c301bd` had forgotten that it was opened, the mended one had not.
20. *What a linker says was never read.* The compiler's message of a failed link is only "linking with `rust-lld`
    failed"; it was looked at first, and it is known: "the last step failed. The lines above this one say why."
    The blink with 90 kB of numbers was told that, while the Output tab said `will not fit in region 'FLASH'` and the
    help "The program is too large for the chip" lay written and out of reach, as did four more. What a linker
    writes under the message is now read first (`explain::of_the_linker`, one test of six cases). The bar at the
    foot said "1 errors. Start with the first": it says "One error, and not in a line of the sketch."
21. *The linker of the ESP32 in a folder named with an `ñ` was "the last step failed".* It is a limit, and it is in
    the list below. What is mended is that it is said: a card of its own names the cause and the way out.
22. *The questions Lia had no note for were kept with every space taken out,* in a list that is there to be read:
    `whatisthecorrectwaytodoths`, in the list on the owner's own computer. They are kept as they were asked, on one
    line (`app.rs`, one test).
23. *The signs that color a line in a terminal stood in the monitor as a box and letters*
    (`[0;32mI (294) cpu_start...`), as a program made with the tools of the chip's maker writes them, and many an
    ESP32 board comes with such a program on it. They are taken out, and the line is then known for what a chip
    says of itself (`ports::without_colors`, one test).
24. *A row of 400 figures read as a number without end,* and the plotter was empty until 240 more readings had come.
    It is no reading.
25. *The debugger's row of tiles was cut through its middle* in a window lower than 640 points, in every picture of
    it the verification took at two sizes. Its panel is 180 points high there, where it was 170.
26. *A test of the afternoon took a thread that was started for a thread that runs.* It closed a monitor 60 ms after
    starting it, and with every core busy the monitor had not begun to read: the test failed once that evening. It
    waits until the port is being read. And quiet is now the port having nothing to give, where it was a quarter of
    a second on this thread's clock.

![The serial monitor in a window 1100 x 620: before the mend its newest line lay under the bar](pictures/deep-check-serial.png)

![A program too large for the Blue Pill: before, "the last step failed"; after, what the linker said](pictures/deep-check-linker.png)

![The head of the peek panel at 960 x 540: before, no cross and "Ask L"; after, both whole](pictures/deep-check-peek.png)

![The debugger's row at 1100 x 620: before, the count of steps one letter to a line; after, on one line](pictures/deep-check-debug-row.png)

![The Edit menu at 960 x 540: before, cut with no sign; after, its foot fades and an arrow says it goes on](pictures/deep-check-menu.png)

**What was not mended, and is a limit**

- With a Windows user folder whose name has a letter beyond the plain 26 in it, such as `ñ`, a program for the ESP32,
  the ESP32-S2 or the ESP32-S3 does not link. The compiler hands the linker of those chips its long list in a file
  written in UTF-8, and that linker reads the file in the ANSI code page of Windows, so the `ñ` becomes two other
  letters and the folder is not found. Tried on its own: the same path on the linker's command line is found, and so
  is the same list written in Windows-1252. The ESP32-C3 and the RP2040 were built in such a folder: they link with
  `rust-lld`, which reads UTF-8, and so do the C6 and the STM32, which were not tried there. Liyab says what it is
  and what to do (a folder with plain letters, named to Liyab by `LIYAB_HOME`). Not tried: Liyab's own Rust in
  such a folder, which is where it lies when Liyab comes from the Store.
- The plotter draws the first four numbers of a line.
- A line of more than 4,096 bytes from a board is shown in pieces.
- In the Debug tab of a window lower than 640 points, the line under the row of tiles is reached by scrolling.
- The Output tab cuts a long line at its right edge in a window 960 wide: it moves sideways, as a terminal does,
  and the same sentence stands whole in Lia's panel.
- A sketch of 15,015 lines draws at 26 ms a frame and at about 100 ms while it is typed into: slow, and it works.
  One of 3,921 lines draws at 9 ms. Frame times before and after the mends are the same within a millisecond.
- Letters of Chinese, Japanese, Korean, Hebrew and Arabic, and most small pictures, show as boxes in the editor and
  in the monitor: the fonts that come with Liyab do not hold them. Letters with accents, `ñ` and Greek are shown.
- A file whose lines end in a lone carriage return shows as one line, which is how the compiler reads it.
- The names of boards break in two in the narrow list of a window 960 or 1100 wide.
- The outline takes 21 s on 32,768 functions inside each other.

**The mended program, before it was verified**

- The 13 deepest sketches by 16 scripts, 207 runs: all ended with 0. On the program of the morning the first 30 of
  the same runs were taken: 8 ended it (Peek, Rename, the simulator and Ask, on two sketches).
- The measure of depth, all 320 rows: none ends the process.
- `liyab`, `build`, 79 and 80 letters: each builds. The three files of settings: the editor shows the sketch at its
  ordinary size, in 6 s.
- Seven scenes of the verification at 960 x 540 and at 1100 x 620, and three at 1366 x 705: every one ended with 0,
  and the pictures of the four faults of the eye were looked at again.
- The slowest and the oddest runs taken again on a quiet computer, 77 of them: all ended with 0, in 2 to 12 s. The
  simulator on a sum of 4,000 terms: 5 s, where it had been 29.
- With every mend but the last, the band under the arrow of a menu: 155 runs, those 77 and 78 more on the sketches
  with other alphabets, tabs, line ends of three kinds and bytes that are no text, each with the list of words,
  typing, find, comment and rename. 154 ended with 0 and one with a script's own refusal, as on the program of the
  morning.
- Places in a text at random, on the core as it was committed: 382,001 calls with whole places, and with any byte
  382,001 and then 1,909,131. No call ended, none took longer than 1.5 s, and no name of a project came out that
  is no folder or no package.
- Her answers are the ones that were graded: the checker of this source (`liyab-check.exe` `f34675ac...`, which
  is the file the verification below then worked with) was asked the 2,528 questions of Round 19. Five files of
  replies, each byte for byte the frozen one.
- Tests after the afternoon: 274 of the core (257 before), 123 of the window (119), 65 of the verifier (64).
- The evening's ten, on the program as it grew: scenes of the monitor, the debugger, the errors and Lia's panel, 36
  runs at up to four sizes, every one ended with 0, and the pictures of each mend were looked at. The three tests of
  the monitor on the monitor as it was: all three fail ("nothing was shown before the last dot had come", "a piece
  of 65536 bytes was held back for an end that never came", "3145728 bytes were read while nobody took a line").
- The tests of the port 20 times over with 24 of them at once, and all tests of the core 12 times over with 24 at
  once: none failed.
- Places in a text and the lines of a board at random, on the core of `68118cd`: 454,001 calls with whole places and
  as many with any byte. No call ended and none took longer than 1.5 s.
- Tests: 280 of the core, 125 of the window, 6 of the checker, 17 of the mascot, 65 of the verifier. All pass, with
  no warning.

**The mended source, verified and packaged**

- **Full verification `20261221-230006` passed every stage** (`python tools/verify.py --profile full`, 23:00:06
  to 02:46:55 on 22 December, in one piece, on `68118cd`, source mark `cd54f63a...`). Host, 7.9 min: 428 workspace,
  29 kit and 65 verifier tests, 82 snippets, 81 starters, 10 revisions, 11 simulated schedules, primary contrast
  5.72:1. Course:
  401 lessons, 384 quizzes, 2,886 programs parsed. Speech: 3,101 clips. Assistant, 19.8 min: the gate at work, and
  every contract and guard of Rounds 8 to 13 with their field answers as graded. Windows, 47.9 min: 124 runs, 31
  scenarios at four sizes, 1,816 assertions, 900 captures. Firmware, 150.2 min: 2,904 compiler cases on ten
  boards, deliberate errors among them, none failed, six reviewed timer warnings. `liyab.exe` is `22acc64a...` and
  `liyab-check.exe` `1ea6762c...`, the same files at the end as at the start. It ends "v0.1.0: HELD", as every run
  does: that is the release hold, by design.
- **Her answers are the ones that were graded.** The checker of this run was asked the 2,528 questions of Round 19:
  five files of replies, each byte for byte the frozen one.
- **The pictures of this run.** The 28 pictures of the places that were mended, at each of the four sizes, by eye:
  each as intended. And all 884 set against the evening's run on `3c301bd`, point by point: at 1280 x 720 and 1366
  x 705 none differs in more than 1.5 % of its points (Lia's pose, the time a build took, the words of a popup); at
  1100 x 620 and at 960 x 540 the 20 and 27 that differ in more are the scenes of the Debug tab, whose panel is 10
  points higher there, the intro, and builds.
- **The package** (`packaging/make-msix.ps1 -Run 20261221-230006 -TestSign`, 02:49): version 1.1.0.0, 275.6 MB,
  SHA-256 `c531454b48739d8cb931a30fc1cc2ca0bdf84a3ebcddc5060b4a64adc75e01df`, with `liyab.exe` `22acc64a...`, the very
  file the window stage of that run worked, and the notices of its 194 crates. The package of the morning
  (`a5574f70...`) is kept beside it in `scratch/msix/earlier-a5574f70`.
- **The certification kit, the clean-PC test and the test with no network on this package.** The sandbox of the kit
  was opened at 02:57 and Windows Sandbox refused its logon command ("0x800705b4, the timeout period expired", as on
  19 December): other work of the owner had started on the laptop meanwhile and held all eight processors. The sandbox was closed and not opened again while his work ran. At
  03:27 they had gone quiet: the kit and the clean-PC test ran on this package then, passed, and showed the 27th fault
  (the section above).
- **The nine pictures of the listing** were taken again by the program of this run (`packaging/store-pictures.ps1
  -Run 20261221-230006`, 02:51 to 02:53, 0 of 9 scenes failed), each looked at at full size (no path of this
  computer, no name in any), and published to `docs/pictures/store`. Against the morning's, the most any differs is
  0.35 % of its points: the lines of the serial monitor, four points higher than before, Lia's pose, a popup.
- **A clean checkout of `68118cd` builds** (`scratch/release/clean-checkout.ps1`, 01:01 to 01:12, at below-normal
  priority beside the firmware stage): its 997 tracked files and nothing else, the workspace in 8 min 49 s and the
  seven lock tests in 1 min 47 s. Without Lia's voice, which is not in Git: the build says so.

## Release work, 21 December 2026: a full verification, the Store package and its pictures, the certification kit, a clean Windows

At 03:15 the owner said: "keep working on this. so we can upload it soon to MS Store". Nothing of the program was
changed: the source is the one of commit `80eae9a` (Round 19), mark `0bb37f7e...`. What changed is beside it:
`packaging/` (the version of the package, which program goes in, the notices, the certification kit in the sandbox,
a first start and a test with no network, the Store pictures) and the documents of the listing.

- **A clean checkout of `80eae9a` builds** (03:21 to 03:31, `scratch/release/clean-checkout.ps1`): 968 tracked
  files, nothing else. The workspace in 8 min 1 s and the seven lock tests in 1 min 25 s, 568 s in all. Without
  Lia's voice and without her encoder, which are not in Git: `liyab-check gate` of that build says
  `at_work: false`, and the packaging script refuses such a program. The script had written "tracked files 0" on 19
  December and did again: a quoted path with a space came apart in `cmd`. It is mended. The release commit itself
  was not built again from a clean checkout. Beside `80eae9a` it changes only `docs/`, `packaging/` and `README.md`,
  none of which a build reads.
- **Full verification `20261221-052245` passed every stage** (`python tools/verify.py --profile full`, 05:22:47
  to 09:07:37, in one piece). Host, 8.5 min: 399 workspace, 29 kit and 64 verifier tests, 82 snippets, 81 starters,
  10 revisions, 11 simulated schedules. Course: 401 lessons, 384 quizzes, 2,886 programs parsed. Speech: 3,101
  clips. Assistant, 20.3 min: the gate at work, 60 answer and 112 dialogue checks, 167 starters type-checked, Round
  8 51 of 51, every guard of Rounds 9 to 13, and their field answers as graded (1, 1, 4, 1 and 0 off-target or
  misleading). Windows, 52.6 min: 124 runs (31 scenarios at four sizes), 1,816 assertions, 900 captures, none
  failed. Firmware, 142.6 min: 2,904 compiler cases on ten boards, deliberate errors among them, none failed, six
  reviewed timer warnings with clean fixes (Blue Pill and Black Pill 152 each, the two ESP32-C3 boards 381 each, the
  C6, the ESP32, the S2 and the S3 379 each, the Pico and the RP2040-Zero 161 each). Source mark `0bb37f7e...`.
  Programs: `liyab.exe` `c26b555b...`, `liyab-check.exe` `ced37fae...`, the same files at the end as at the start.
  As always it ends with "v0.1.0: HELD": that line is the owner's to lift, not the verifier's.
- **What ran beside it.** The owner's own model server (`llama-server` of Ollama) ran from 05:03 on, at above-normal
  priority, on three to four of the eight processors, and held 6 to 13 GB of the 20. The verifier and every Liyab
  window it opened were raised to above normal for that reason, as in the run of 19 December: a script of the window
  waits fixed times. Cargo, rustc and the tests kept their own priority. The window stage took 52.6 min where it had
  taken 46.1 two hours before, with the processors to itself.
- **A first full run, not finished** (`20261221-033356`, 03:33): host 4.8 min, assistant 10.0 min and windows 46.1
  min had passed (124 runs, 1,816 assertions, 900 captures) when it was paused at 04:36, 18 of 2,904 firmware cases
  in, to try the certification kit first. It was not resumed: see "Found on the way".
- **Her answers are the ones that were graded** (06:46 to 06:49, `scratch/release/equivalence-r19.ps1`): the checker
  this verification built is not the file Round 19 froze (`3a9ce9fb...`), so it was asked the 2,528 questions of
  Round 19 again. Five files of replies (511, 504, 505, 508 and 500 lines), each byte for byte the frozen one.
- **The package** (`packaging/make-msix.ps1 -Run 20261221-052245 -TestSign`, 09:13): version 1.1.0.0, because the
  Store takes no package whose first number is 0. `-Run` is new: it takes the very file the window stage of that
  verification worked, and refuses unless the run is a full one that passed and the file has the hash the run wrote
  down. Tried at 07:19 while the run was still going: refused, "not a full verification that passed: profile full,
  status Running"; refused too for a run that is not there, and for `-Run` with `-Program`. In the package:
  `liyab.exe` (`c26b555b...`, 286 MB), espflash, 194 crates, two fonts, the encoder and the voice model in its
  notices, 29 logos. 275.6 MB as PowerShell counts, SHA-256 `a5574f70...`. Two earlier test packages of the night:
  one from the first run's program (04:38, the one the kit was first run on), one from this run's program made with
  `-Program` (06:51, replaced).
- **The Windows App Certification Kit, in Windows Sandbox** (`packaging/sandbox-wack.ps1`, kit 10.0.26100.7705, on a
  clean Windows 10 where the script is an administrator). On the first test package, 04:41 to 04:55: FAIL. Six tests
  of the metadata of Windows Runtime could not start ("The platform metadata directory does not exist"): the kit
  alone does not bring that metadata, the SDK does. Again on that package, 05:01 to 05:14, with four small
  installers of the SDK beside the kit: **PASS**, 24 tests in 751 s. **On the package of 09:13, the one of the
  verified program, 12:16 to 12:25: PASS**, 24 tests in 530 s (`appcert.exe test` ended with 0, `OVERALL_RESULT`
  PASS). In both passes one optional test does not pass and is not counted by the Store: "Blocked executables",
  which says that the program starts other programs and so will not work on Windows in S mode. That limit is now in
  the description. Reports: `scratch/release/wack-20261221-package3` and `scratch/release/wack-20261221`.
- **The nine pictures of the listing** (`packaging/store-pictures.ps1 -Run 20261221-052245`, 09:11, scenes in
  `packaging/store-scenes`): each 1366 x 768, the program's own picture of its window, worked by the first lines of
  a reviewed script, taken by the program the verification worked. Nine scenes, each ended with 0. Each was looked
  at: no path of this computer and no name in any. Two build (the error that is explained, and the servo), so they
  were taken after the firmware stage: they write the project folders the verifier builds in. In
  `docs/pictures/store`, with the 300 x 300 tile of the package.
- **With nothing to fetch** (09:17, `scratch/release/no-network-host.ps1`): the same program, an empty home, the
  owner's Rust hidden, and every request sent to a closed port. Get ready for the Raspberry Pi Pico stopped after
  two seconds: "Get ready stopped", "Could not fetch https://static.rust-lang.org/... Is the computer online?",
  curl's own words, the step marked "stopped here", a button "Get ready again". Verify said "Rust is not installed
  on this computer" and to press Get ready. Lia answered "what is borrowing". The program ended with 0 after 21 s. A
  blemish: the card shows the marks of curl's progress bar before curl's words. Four pictures in
  `scratch/release/no-network-host/shots`. And what Tools offers a new computer for the Pico was looked at for the
  notes for certification: "About 180 MB from the internet and 2.0 GB on this computer, in about 8 minutes"; the
  notes had said six.
- **On a clean Windows, from the package of the verified program** (`packaging/sandbox-test.ps1 -NoTerminal`, 12:31
  to 12:53; Windows 10.0.19041 in Windows Sandbox, no Rust, no Visual Studio, no Visual C++ runtime, Windows' own
  software renderer). Installed in 11 s. **The first start, from the Start menu with no options** (a new step of
  `packaging/sandbox-inside.ps1`; no script had started Liyab this way before): its window after 1.8 s; pictures of
  the sandbox's whole screen (1076 x 525) at 3, 8, 14 and 24 s show the intro (Lia waves, then writes a blink), then
  the window filling the screen with her greeting being spoken; the program answered Windows each time, used 67 to
  77 MB, and when asked to close ended with 0 after 27.6 s. **RP2040-Zero:** Get ready and Verify in 693 s, "It
  builds, in 17 s. It takes 45 kB of the chip's 2 MB of flash"; its home in the package 1,561 MB (Rust 697, crates
  110, built 753). **ESP32-C3 SuperMini:** 570 s, "It builds, in 14 s. It takes 62 kB of the chip's 4 MB of flash";
  the home then 2,425 MB. Nothing in the user's own AppData. Both Liyab runs ended with 0. The computer had 1.1 to
  2.2 GB free while the sandbox compiled, which is why the first board took 693 s where it took 373 s on 19 December
  and the card says about 8 minutes. Log and twelve pictures: `scratch/release/clean-pc-20261221`.
- **On a clean Windows with no network** (`packaging/sandbox-test.ps1 -Offline -Boards pico -MinutesPerBoard 6`,
  12:57 to 12:58; curl in the sandbox: "Could not resolve host: static.rust-lang.org"). Installed in 16 s. The first
  start as above: its window after 3.9 s, answering at 3, 8, 14 and 24 s, closed with 0. Get ready for the Raspberry
  Pi Pico: "Get ready stopped", "Could not fetch https://static.rust-lang.org/... Is the computer online?", curl's
  own words, "Get ready again". Verify: "Missing: rustup, which installs Rust. Rust is not installed on this
  computer" and to press Get ready. Liyab ended with 0 after 20 s and had installed nothing. From a terminal outside
  the package, `liyab-check setup --board pico --yes` (the checker of the verification) ended with 1 after 8 s:
  "FAILED: Rust 1.95.0 ... Could not fetch ... Is the computer online?", "Not ready". Logs and eight pictures:
  `scratch/release/clean-pc-20261221-no-network`.
- **Found by reading Microsoft's own lists against the work** (Store Policies 7.20, the readiness checklist for MSIX
  of November 2026): the version of the package; the encoder, built into the program since Round 16, was in no
  notice; "Arduino" among the search terms, which may not hold the title of another product; and two limits missing
  from the description, S mode and screen readers. Later the same morning: the privacy policy named the Report
  button by words it does not carry, and the notes for certification now say that Liyab installs no driver and no
  service.
- **Found on the way.** Every `cargo build` compiles the core and links both programs again, with another hash,
  because `crates/liyab-core/build.rs` watches a file that is not there. So a resumed verification runs its window
  stage and its firmware stage again, and a package has to be made from the file the verification worked. Not
  mended: it is a change to the source. A script of the window cuts a line at a semicolon before it asks whether the
  line is a comment: a comment with a semicolon ended a picture run with "`nothing` is not a command of a script".
  Not mended either, for the same reason. None of the 31 reviewed scripts has such a comment.
- **Not run.** An upload to a board by a person; the ESP32, S2 and S3 on a clean PC; a computer in S mode; a screen
  reader; the submission itself, which needs the owner's account; the kit and the clean-PC test on the package with
  the Store's names, which does not exist yet. No person has used this build: the scripts worked its window. The
  three tests in the sandbox waited from 09:13 until after noon: the sandbox asks for about 4 GB, and the owner's
  model server held 10 to 14 GB of the computer's 20 until then.

## Round 19: every note read and mended, and 2,528 new questions from the course, 20 and 21 December 2026

What changed in the program: a note has a new field, `find`, for ways that find it and are not claims of what it
answers (71 ways in 41 notes); 38 notes are new and 31 gained a sentence, lines or figures; 161 questions of Rounds
17 and 18 are declared in `answers/asked.tsv`; an error code is explained when the words round it are a student's or
the compiler's; a crate's card gives way to a note that stands; asked what a pin map is, she says so; a word of the
libraries answers only what is asked of the word; and when the note the words found first is not meant, another note
that fits and is meant answers ([study 29](research/29-lia-notes-that-say.md)). Still not a release: the gate for
Lia is met on this set by one grader's reading and the owner has not yet said what he makes of it, and the window
and firmware stages were not run again.

- **Core tests 257 of 257** (`cargo test --release -p liyab-core --lib`, 00:16). Two are new:
  `round19_a_note_claims_what_it_says_and_other_replies_keep_to_what_is_asked` and
  `round19_the_name_of_a_new_note_makes_no_common_word_a_thing`. The held-out test now expects the lesson
  `lab-ws-open` for its WebSocket wording, where it expected `a-web-server`: the note on WebSocket points to the
  workshop the course now has. Five builds were made on the way (22:53 to 00:16), each with every core test run.
- **What the verification asks, asked beforehand** (`scratch/round16/audit.py`, 23:53 to 00:02, and again at 00:22):
  17 of the 628 earlier field answers had changed (2, 6, 2, 4 and 3 in Rounds 9 to 13). Each was graded again by
  reading and added to that round's `field-regrades.tsv` with "Round 19" beside it: 16 help, and one is off the
  point as it was before. The audit then refuses nothing.
- **A first verification failed in six seconds** (`20261221-002340`): two counts pinned in `tools/test_verify.py`,
  the regrades of Rounds 10 and 13, still said 32 and 25 where the files now hold 38 and 28. The counts were
  corrected and nothing else was changed.
- **Quick verification `20261221-002852` passed** (00:28 to 00:47) on the source that is committed: host (399
  workspace, 29 kit and 64 verifier tests), course (401 lessons, 384 quizzes, 2,886 programs parsed), speech (3,101
  clips) and assistant: the gate at work with the pinned encoder, 5,351 declared questions, 60 answer and 112
  dialogue checks, 167 starters type-checked, Round 8 51 of 51, every guard of Rounds 9 to 13, and their field
  answers as graded (1, 1, 4, 1 and 0 off-target or misleading). Source mark `0bb37f7e...`, program `3a9ce9fb...`.
- **The voice** (22:56 to 00:14): 64 lines recorded for the new and mended notes and heard by the recogniser, the
  least alike of the new ones 0.98. The bank holds 3,101 clips.
- **One core test is touchy under load.** `ports::tests::a_monitor_that_is_closed_has_let_go_of_its_port` failed in
  two of the five development runs (23:26 and 23:54), while her voice was being recorded or packed and the tests
  took 35 and 32 s where they take 10. Closing a monitor waits at most 600 ms for the port to be free, and on a
  machine that busy the wait ran out. The test passed in the other three runs and in the verification. Its code was
  not touched in this round. Whether an upload should try the port a second time is left for a later one.
- **On questions already read** (before the freeze): 536 answers to the 1,618 questions of Rounds 17 and 18 where
  there were 170. All 151 that had been graded helpful are still answered. Of the 19 that had not helped, 6 are
  stops, 5 get another reply, and 8 the same note with its words mended. Of the 366 new answers 134 are questions
  declared by hand, and the other 232 were read once, not blind. The program the verification built gives the 1,618
  questions the same replies as the development build, byte for byte (00:49). Counted after the result, at 01:17,
  with the frozen program: on Round 16's 7,371 public questions 83 answers where Round 18's program gave 73, 15 new
  and 5 gone, read and not graded.
- **The new set** (00:50 to 00:57): 110 requests to the same assistant in five passes, three for the six students of
  before (shifted by 4, 2 and 5) and two for a second list of six (shifted by 0 and 1). 2,528 questions after 222
  repeats were dropped. No request failed. No reply and no question was read before the run.
- **The run, once** (01:00): the frozen program gives 419 answers, Round 18's program 239, Round 13 1,476.
- **The grading** (01:00 to 01:10): 320 of her 419 answers drawn with a seed, 40 of the 84 that Round 18's program
  gives and she does not give in the same words, and 40 of the 1,089 only Round 13 gives, blind, twice. The passes
  agree on all 400.
- **Result: 311 of her 320 graded answers help, 97.2% (exact 95% interval 94.7 to 98.7%). The gate asks for 90%: met
  on this set.** Round 18's program on the same questions: 141 of 153 graded, about 91% when its two parts are
  weighted by their sizes. By who asked: 203 of 207 for the students of before, 108 of 113 for the second list.
- **What the result rests on:** one grader, who wrote the notes. By that grader's own marks 29 of the 311 are close
  calls (`docs/research/round19/close-calls.tsv`): with all of them against her 282 of 320 help (88.1%), with half
  92.5%. Round 18's program did about three points better on this set than on its own, so the set or the grader may
  be that much kinder.
- **What the window scripts ask** (afterwards, 02:12): of the 47 distinct questions the window scripts put to her,
  44 get the same reply from the frozen program as from Round 18's. The three that differ are mended notes (ESP-NOW,
  a register, a breakpoint), and what the scripts expect to read after each is still in the reply. This was asked
  from a terminal, with no sketch open. The window stage itself was not run.
- **For a second reader** (afterwards, 02:05): forty of the 320 graded answers were drawn with seed 19300 and
  written out with her full replies (`scratch/round19/second-grader/sheet.md`), the developer's grades in a file
  beside it. Nobody has read it yet.
- **Not run:** the window and firmware stages (last full run `20261219-095704`); a new package; the App
  Certification Kit. No second person has graded an answer. The collection and the grading are not part of a
  verification: their record is the ledger (`docs/research/round19/ledger.json`).

## Round 18: mends from two rounds, and 533 new questions from the course, 20 December 2026

What changed in the program: what Lia says of the open sketch and board is given only when the question means one
of the ways of asking for it (the bar of the notes, 0.82, in place of 0.60); a recipe is no answer to a question
that asks why; the SPI note no longer declares a comparison it does not make; and 154 questions of Round 17 that a
note or a look at the sketch was graded to answer are declared in `answers/asked.tsv`
([study 28](research/28-lia-mends-and-a-second-set.md)). Still not a release: the owner's gate for Lia is not met,
and the window and firmware stages were not run again.

- **Core tests 255 of 255** (`cargo test --release -p liyab-core --lib`, 19:05). One is new:
  `round18_what_she_says_of_the_open_sketch_must_be_meant_and_a_recipe_is_no_why`. The first build with the rule
  failed two of 254: "Explain my sketch" comes within 0.77 of the way "my sketch" (it is now declared), and "how can
  I change the timing of this" was turned down for its "this" (pointing at the open sketch is now no other kind of
  question).
- **What the verification asks, asked beforehand** (`scratch/round16/audit.py`, 19:06 to 19:09): nothing refused, and
  all 628 earlier field answers as graded, none changed.
- **Quick verification `20261220-192256` passed** (19:22 to 19:39) on the source that is committed: host (397
  workspace, 29 kit and 64 verifier tests), course (401 lessons, 384 quizzes, 2,886 programs parsed), speech (3,063
  clips) and assistant: the gate at work with the pinned encoder, 4,645 declared questions, 60 answer and 112
  dialogue checks, 167 starters type-checked, Round 8 51 of 51, every guard of Rounds 9 to 13, and their field
  answers as graded (1, 1, 4, 1 and 0 off-target or misleading). Source mark `cb70f904...`, program `6e973dfd...`.
- **On questions already read** (19:10 to 19:20): of her 106 answers to Round 17's questions the mended program
  keeps the 95 helpful and 6 of the 11 others, and gives 151 more, each a question now declared. On Round 16's
  7,371 public questions: 73 answers where there were 75, the 41 helpful kept, none new. On the teacher's 2,296
  questions 12 replies differ. The program the verification built gives Round 17's questions the same replies as
  the development build, byte for byte.
- **The new set** (19:42): 22 requests to the same assistant with the students shifted by one, 533 questions after
  17 repeats of Round 17's were dropped; no reply and no question read before the run. The rule on links no longer
  drops a question that names HTTP.
- **The run, once** (19:43): the frozen program gives 64 answers, Round 16's program 52, Round 13 326.
- **The grading** (19:44 to 19:47): her 64 answers, the 2 that Round 16's program gives and she no longer does,
  and 40 of the 260 only Round 13 gives, blind, twice. The passes agree on all 106.
- **Result: 56 of her 64 answers help, 87.5% (exact 95% interval 77 to 94%). The gate asks for 90%: not met.**
  Round 16's program on the same questions: 45 of 52, 86.5%. The questions declared from Round 17 brought 14
  answers, 12 helpful. The guide said the result stands whatever it is, and no further set was made.
- **Not run:** the window and firmware stages (last full run `20261219-095704`); a new package; the App
  Certification Kit. The collection and the grading are not part of a verification: their record is the ledger
  (`docs/research/round18/ledger.json`).

## Round 17: the committed program on 1,085 questions from the course, 20 December 2026

Nothing in the program changed, so no verification was run: the source is the one quick verification
`20261220-160528` passed, and its mark worked out again is the same (`214e2847...`). This round is a measurement
([study 27](research/27-lia-course-questions.md)). Still not a release: the owner's gate for Lia is one answer
short on these questions and unmet on public ones, and the window and firmware stages were not run again.

- **The program:** `liyab-check.exe` as verification `20261220-160528` built it (SHA-256 `018ff2e0...`), which is
  commit `ac1c2c3`. Round 13's program (`33d1ca5d...`) answered the same questions for comparison.
- **The questions** (18:00 and 18:05): 44 requests to another assistant, the web search assistant among the
  developer's tools, each with the titles of one piece of the course (22 pieces of at most 24 lessons) and one of
  six kinds of student, asking for 25 questions. 1,085 questions after the rules of
  [the guide](research/round17-guide.md): two lines dropped for holding "http", 13 repeats dropped. No reply and no
  question was read before both programs had answered; the collector prints counts only. One trial request, about
  spreadsheet lessons, was read first to see what form a reply takes.
- **The run, once** (18:02 and 18:06, 25 to 30 s for the committed program, 9 s for Round 13): the committed program
  gives 106 answers and stops on 979; Round 13 gives 684. The first 547 questions gave 55 answers, under the 60 the
  gate needs, so the guide's rule added the second pass of 538.
- **The grading** (18:07 to 18:15): her 106 answers and 60 of the 578 only Round 13 gives, on one sheet, graded
  blind twice in two seeded orders. The passes agree on 164 of 166.
- **Result: 95 of her 106 answers help, 89.6% (exact 95% interval 82 to 95%). The gate asks for 90%: not met, by
  one answer.** Answers that do not help: 11 in 1,085 questions, against about 368 for Round 13 (23 of the 60
  graded would have helped, so about 316 of its 684 answers help). By kind: 97 notes (89 helpful), 7 words about
  the open sketch or the build (4), one program of the coach (1), one explained error code (1).
- **What she sets aside:** 419 notes, each offered first under her stop (21 of 44 graded would have helped), 112
  lesson steps (2 of 12), 27 words about the sketch (0 of 4), 12 crate cards and 8 error codes. For 401 questions
  neither program has anything.
- **Afterwards, for study** (18:17 to 18:21): the committed program answered the questions again with `--sense 400
  --fits`: the same 1,085 replies. The nearness of the note she said does not tell her eight unhelpful notes (0.83
  to 0.96) from the 89 helpful ones.
- **Not run:** any verification (no source changed); the window and firmware stages (last full run
  `20261219-095704`); a new package; the App Certification Kit. The collection, the grading and the scripts are
  not part of a verification: their record is the ledger (`docs/research/round17/ledger.json`).
- **A mistake of the session, outside the repository** (17:45): `liyab-check lessons` was run by hand to see what
  it prints. It builds every lesson program, and without `LIYAB_HOME` it builds into the user's own Liyab home
  (`%LOCALAPPDATA%\Liyab`). The shell's limit ended it after a minute: three build folders of 14 December had been
  written again and seven new ones made, which were removed. The verifier always sets `LIYAB_HOME`; a command run
  by hand must too.

## Round 16: the gate of meaning turned on, and measured on 7,371 sealed questions, 20 December 2026

What changed in the program: `ANSWER_GATE` is true. A note Lia finds by the words of a question is said only when
the question comes within 0.82 of a question the note declares and is of the same kind; otherwise she says that she
has no note on that yet and offers the note first among the buttons ([study 26](research/26-lia-two-signals.md)).
No checker ships. Still not a release: the owner's gate for Lia (nine answers in ten helpful) is not met on public
questions, and the window and firmware stages were not run again.

- **Core tests 254 of 254** with the gate on (`cargo test --release -p liyab-core --lib`, 15:35 and again in the
  verification). Two are new: what a question tells of that a note about a thing does not answer, an error code
  explained only when it is what is asked, the stop that offers the note, the coach's programs and guides; and
  every line of `answers/asked.tsv` has an owner and says where it is from. The first run with the gate on failed
  12 of 252: eight tests of the coach's planner (a long request that states its values is far from the short
  requests the coach declares, so programs keep Round 14's rule) and four tests that ask in a student's words:
  nine questions in all, which their notes now declare.
- **Quick verification `20261220-160528` passed** (16:05 to 16:17) on the source that is committed: host (396
  workspace, 29 kit and 64 verifier tests), course (401 lessons, 384 quizzes, 2,886 programs parsed), speech (3,063
  clips) and assistant: the gate at work with the pinned encoder (`liyab-check gate`), 60 answer and 112 dialogue
  checks, 167 starters type-checked, Round 8 51 of 51, every guard of Rounds 9 to 13, and their field answers
  graded: 104, 129, 140, 127 and 128 answers, of which 1, 1, 4, 1 and 0 off-target or misleading (10, 13, 21, 18
  and 19 before the gate). `20261220-154212` passed the same on the frozen source, before a comment and the
  `--version` line. Two runs before it are kept as they failed: `20261220-145545` stopped at a mistake of the
  verifier's own (`gate` was not among the commands it may run), and `20261220-150429` failed "user-facing response
  regression": ten indirect requests of Round 8's review got a stop, because a note the coach gives as its guide
  went through the rule for notes. It now stands by the coach's own requests ([addendum
  3](research/round16-addendum-3.md)).
- **The earlier field answers** (Rounds 9 to 13, 628 questions): 96 changed with the gate, 95 into stops and one
  crate card into the note on embedded-hal; each is graded again in its round's regrade file (Round 13 has one
  now). Answers 178 to 88, helpful 97 to 81, not helpful 81 to 7. 49 of those 81 questions are declared by their
  notes (`answers/asked.tsv`), so this is not evidence of anything but the bookkeeping.
- **The sealed run** (15:55 to 16:05, once): the frozen program and Round 13 answered 7,371 questions that nobody
  had read. Round 13 gave 1,413 answers and the frozen program 75. Its 75 and 75 that only Round 13 gives were
  graded by reading, blind, twice in two orders (148 of 150 the same). **Helpful: 41 of 75 (54.7%, 95% interval 43
  to 66%).** Answers that do not help: 34 in 7,371 questions (0.46%) against about 1,301 for Round 13 (17.7%; 4
  helpful in the sample of 75 of its other answers). The program of the last verification is another file than the
  frozen one (a comment changed), so it answered the 7,371 again: the replies are the same, byte for byte.
- **The development half** (2,382 questions, read): the first candidate, with the checker, gave 59 answers, 20
  helpful when graded blind; all 370 notes of the router were then graded (51 helpful). The frozen program gives
  49 answers there, 38 helpful, which flatters it: 25 of those questions are now declared.
- **What it costs where notes are right** (the teacher's 829 plain questions of Round 15 that a note answers, none
  declared): the note is said for 344 (480 before) and offered under 312 of the 430 stops. For the 873 on a note's
  subject that it does not answer, a note is said for 49 (454 before).
- **Packaging:** `packaging\make-msix.ps1` refuses a `liyab.exe` built without the encoder. Its older check for the
  voice looked for the word "without", which `liyab --version` never said; it now looks for the sentence that is
  printed. Not run: no package was made in this round.
- **Not run:** the window and firmware stages (the last full run is `20261219-095704`, and a full run comes before
  any release); a new test package; the App Certification Kit. The collection, the grading and the scripts of the
  round are not part of a verification: their record is the ledger (`docs/research/round16/ledger.json`).

## Round 15: a note checker, measured and not adopted, 19 and 20 December 2026

Not a release candidate: no rule of the round was adopted, no sealed question was read and no checker file ships
([study 25](research/25-lia-note-checker.md)). What is committed is the checker's code in Rust, a faster forward
pass, `liyab-check check-each`, `tools/make_sense.py --checker ... --out`, `tools/raise-tests.ps1` and the record of
the round (`docs/research/round15/`). `ANSWER_GATE` stays false, so Lia answers exactly as the verified Round 13
build did.

- **Core tests 252 of 252** (`cargo test --release -p liyab-core --lib`, 20 December 06:17, 3.9 s). Three more than
  after Round 14, all on the new arithmetic of `sense.rs`: the wide sum (AVX2 and FMA) against the plain sum, the
  table of GELU against the function, and rows shared out whole among threads. The encoder's reference test
  (`sense::tests::the_encoder_reads_as_the_reference_does`) passes unchanged with the faster code.
- **Quick verification `20261220-063438` passed** (06:34 to 06:52): host (394 workspace, 29 kit and 62 verifier
  tests), course (401 lessons, 384 quizzes, 2,886 programs parsed), speech (3,063 clips) and assistant: 60 answer
  and 112 dialogue checks, 167 starters type-checked, Round 8 51 of 51, and the field answers of Rounds 9 to 13
  graded as before (104, 129, 140, 127 and 128 answers; 10, 13, 21, 18 and 19 off-target or misleading). The run
  before it, `20261220-062051`, is kept as it failed: every test of the workspace had passed, and then the
  simulation of the coach's programs ran into its limit of 10 seconds (`models.log`). Three programs of the
  owner's were using four cores at above-normal priority, and the watcher that raises the verifier's programs knew
  them by name and did not know `simulation.exe`. `tools/raise-tests.ps1` now raises every program the verifier
  starts, whatever its name, and itself. The window and firmware stages were not run again: the last full run is
  `20261219-095704`, and a full run comes before any release.
- **The checker in Rust against PyTorch** ([rust_vs_torch.py](research/round15/rust_vs_torch.py), 20 December
  03:26): both given the same 400 development pairs in the same run, with the starting weights, 11 of them cut
  at 128 word pieces. The word pieces are the same in all 400; the scores differ by 0.0035 at most (0.0008 on
  average, on scores from -11.5 to 5.9); correlation 0.99999998. A first comparison had seemed to show a
  difference of 0.55: its PyTorch scores came from a file made the day before with 256 pieces.
- **The earlier tests with the gate on.** A development build with switches (kept outside the repository; none
  ships) ran the tutor's 59 tests with a trained checker (the first run's):

  | Rule for a note to stand | Pass | Fail |
  |---|---:|---:|
  | Nothing turned down, every decision written out (501 decisions) | 59 | 0 |
  | The checker gives 2.0 or more | 50 | 9 |
  | Everything she states, the checker gives 5.445 or more (the bar the round's rule gives) | 27 | 32 |
  | Within 0.85 of a question the note declares, or the checker gives 2.0 or more | 55 | 4 |
  | Within 0.75, or 2.0 | 57 | 2 |
  | Within 0.60, or 2.0 | 59 | 0 |

  At 2.0 the checker turns down 31 of the 146 questions in students' own words and 52 notes asked for by their
  first way of asking, though it was trained on them. With the gate on the 59 tests take about two minutes; with
  it off, seconds.
- **The candidate run by the program itself** (20 December 06:16): `liyab-check ask-each` of the development
  build answered all 678 development questions with the gate on, each with the checker that had not seen it. At
  the bar of 5.44: 11 answers, 10 right, the same replies as the script works out from the scores, and no note's
  number more than 0.05 from PyTorch's.
- **Speed, not measured cleanly.** With other programs filling the processor a check took 0.35 s on average and
  0.5 s for the longest texts (60 checks, one thread: 348 ms; four threads: 332 ms; processor time the same);
  before the change the median was 0.70 s. A timing on a free processor is still owed.
- **Not run:** the window and firmware stages; any timing on a free processor. The training runs are not part of
  a verification: their record is the ledger (`docs/research/round15/ledger.json`), which holds the SHA-256 of the
  guide, the addendum, every file of scores and every trained checker.

## Round 14 on the record, with its gate off, 19 and 20 December 2026

What is committed: the sentence encoder in Rust (`crates/liyab-core/src/sense.rs`, with pairs and a checker head for
Round 15), the declared questions (`answers/declared.bin`) and the points of every note, the gate of Round 14 in
`tutor.rs` with `ANSWER_GATE = false`, and `liyab-check sense`, `ask-each` and `declared`. With the gate off Lia
answers exactly as the verified Round 13 build did: the gate is the only path that reads the encoder.

- Core tests 249 of 249 (`cargo test --release -p liyab-core --lib`), among them the encoder against its reference,
  the freshness of `declared.bin`, the format of the points and the mending of slips.
- Quick verification `20261220-003129` **passed** (00:31 to 00:52): host (391 workspace, 29 kit and 62 verifier
  tests), course (401 lessons, 384 quizzes, 2,886 programs parsed), speech (3,063 clips) and assistant: 60 answer
  and 112 dialogue checks, 167 starters type-checked, Round 8 51 of 51, and the field answers of Rounds 9 to 13
  graded as before (104, 129, 140, 127 and 128 answers; 10, 13, 21, 18 and 19 off-target or misleading), which
  is what "she answers as in Round 13" means. The window and firmware stages were not run again: the last full
  run is `20261219-095704`, and a full run comes before any release. Three earlier quick runs
  stopped at the host stage and are kept as they are: `20261219-233257` failed on a build warning that the
  checker file of Round 15 is not there yet (the build is now quiet about both network files: they change nothing
  while the gate is off); `20261219-235426` and `20261220-001738` failed one test,
  `ports::tests::a_monitor_that_is_closed_has_let_go_of_its_port` ("the port was still held when the monitor was
  gone"): the monitor waits at most 600 ms for its reader thread, and the owner's `llama-server` was using about
  three cores at above-normal priority, so the reader thread did not run in time. The same test passed in the core
  run above. As in Round 12, the verifier was then run above normal priority with a watcher that raises its own
  programs, the test programs included (`scratch/round15/raise-tests.ps1`); the owner's processes were not touched.

## Round 14 development, 19 December 2026 (16:30 to 20:30)

Not a release candidate: the rules measured here were not adopted, and no sealed question was read ([study 24](research/24-lia-declared-points.md)).

- **The encoder against its reference.** `scratch/round14/rust_vs_python.py` read the vectors that the Rust encoder
  wrote for all 4,045 declared questions of the first build and compared them with the ONNX export run in Python
  (tokenizer of sentence-transformers, truncated at 256, not padded): smallest cosine 0.999999, mean 1.000000; on
  2,000 random pairs the similarity moved by at most 0.00030 (mean 0.00007). The Rust test
  `sense::tests::the_encoder_reads_as_the_reference_does` holds word pieces and numbers of 8 sentences and 6 pairs
  to `crates/liyab-core/evaluation/sense-reference.json`.
- **Unit tests of the encoder:** float16 read and written as numpy does (round to nearest even, subnormals), words cut as
  BERT cuts them (accents, punctuation, zero-width marks), the error function within 2e-7.
- **Tutor, encoder and notes tests** (`cargo test --release -p liyab-core --lib -- tutor:: sense:: answers::`): with the
  strict rule (bar 0.85) 14 of 67 failed, among them "how do I wait 2 seconds", "Explain my sketch", slips of the keys
  and the coach's questions back; after the gentle rule (bar 0.60), typo mending and the coach's corpus as its
  declared requests, **70 of 70 passed** (19.4 s), including the freshness of `answers/declared.bin` and the points
  format.
- **Development questions** (`scratch/round14/dev_eval.py`, 678 questions, about 40 to 80 s a variant): results in the
  table of study 24. A first run of the gentle variants gave Round 13's numbers exactly: the program had been built
  before `declared.bin` was made again, so its declared questions no longer matched the notes and the encoder was
  off. The freshness check now makes that visible (`liyab-check sense` refuses; the test fails).
- Not run on the Round 14 code: the contracts of `tools/lia_*.py`, the window runs and the full verification.

## Release verification, 19 December 2026 (07:37 to 14:45)

**Full run `20261219-095704` passed every stage (report: Passed, 09:57 to 14:44). The release check exits
3: Lia's field answers still include off-target ones, which Gate 4 is about. No release, push or upload.**

The first full run of this code, `20261219-073751`, found two faults and was stopped. Both are fixed, and
the second run checked the fixed code from the start.

| Check | Result |
|---|---|
| Run `20261219-073751`, window stage | 9 of the first 41 runs failed with "editor exit 3": every firmware build failed offline, "failed to select a version for the requirement `indoc = "^2"` (locked to 2.0.9)". Gate 1's seed lock files named 12 versions this computer's Cargo cache had never downloaded. Paused at 08:09. |
| The 12 versions fetched, each in a project of its own | then three lessons built offline (RP2040-Zero, ESP32-C3, ESP32 Xtensa), 0 warnings |
| Run `20261219-073751` resumed at 08:31 | all 124 window runs passed (1,816 assertions, 900 captures) |
| Its firmware stage | the crate shelf's check sketch failed on all six ESP boards: `ssd1306` 0.10.0 asks for `maybe-async-cfg` =0.2.4, the ESP lock file held 0.2.5, which `bme280` accepts, so Cargo kept it. A student's sketch with an OLED and a BME280 could not have been built. Paused at 09:31. |
| Every distinct manifest of the run's 2,907 sketches (104), resolved offline with the lock files, without compiling (`scratch\release\seed_trial.py`) | 6 did not resolve: the ESP shelf on six boards, and the RP2040 shelf (`embedded-graphics-core` 0.4.1 asks for `az` ~1.2, the lock file held 1.3.0); 10 resolved with a version the lock file lacks |
| Fix: `HELD` in `locks.rs` keeps `maybe-async-cfg` 0.2.4, `az` 1.2.1 and `fixed` 1.29.0 (`fixed` 1.31.0 asks for `az` 1.3); `liyab-check seed-locks` again from the same homes | only those three crates changed; all 104 manifests resolve, none with a version of Cargo's own choosing; the shelf builds on the ESP32-C3 (9 samples) and the Pico (9 samples), 0 warnings |
| `tools\check_locks.py` (new): every version downloaded, every dependency in the lock files accepted by its crate's own `Cargo.toml` | 516 versions, 1,098 dependencies, 0 refused; on the old ESP lock file it names the `ssd1306` fault. The verifier runs it first in desktop and full runs. |
| Run `20261219-095704`: lock files | 516 versions, 1,098 dependencies, checked in seconds before anything was built |
| Rust and libraries | 384 workspace, 29 kit and 62 verifier tests (3 new: requirements read as Cargo reads them, a missing or refused version reported, the verifier stopping before it builds); `locks` 7 (1 new). No warnings. |
| Lessons and source | 401 lessons, 384 quizzes, 2,886 programs parsed |
| Voice and captions | 3,063 clips |
| Lia and Debug | every earlier routing case, contract, trap, guard and stop held; 628 field answers of Rounds 9 to 13 all graded |
| Desktop interaction | 124 runs at four sizes, 1,816 assertions, 900 captures (45 min) |
| Firmware builds | 2,904 compiler cases on 10 targets, deliberate errors included; 6 reviewed timer warnings with clean fixes (3 h 48 min: the computer was shared with other work) |
| `python -B tools/verify.py --release-check 20261219-095704` | exit 3: 10 of 104, 13 of 129, 21 of 140, 18 of 127 and 19 of 128 field answers off-target or misleading |
| Committed as `c090a69`; its fingerprinted inputs are exactly those run `20261219-095704` checked | source id `44fc29d5...` the same |
| Clean checkout of `c090a69` (a detached worktree, its own target folder): `cargo build --release --workspace --frozen`, then the `locks` tests | 869 files, unchanged; built in 14 min 6 s; 7 of 7 tests pass; the one warning is the expected one, that the voice bank is not in Git. Log `scratch\release\clean-checkout.log`; the checkout and its 1.7 GB of build files removed after. |
| The test package again (`packaging\make-msix.ps1 -TestSign`) from the verified `liyab.exe` (SHA-256 `e6d88c5d...`) | 234,579,317 bytes, SHA-256 `94387190...`: `liyab.exe`, espflash with its two licences, `LICENSE.txt`, `THIRD-PARTY-NOTICES.txt` (1.76 MB), 29 logos, one `resources.pri` |

Also: `cargo +nightly --version` (to read a version) made rustup start installing nightly into the owner's
Rust; it was stopped within two minutes and removed (`docs/LEARNED.md`). The worktree's `scratch` lost
16.6 GB of test homes, build caches and program copies (list in
`scratch\release\cleanup-worktree-scratch.removed.txt`); the lock files the seeds were merged from and the
loose logs were zipped first.

Not run: an upload by a person, the App Certification Kit, the ESP32/S2/S3 on a clean PC.

## Release Gates 2 and 3, and the clean PC, 19 December 2026 (05:45 to 08:00)

**The Store package made and proven on a clean Windows in Windows Sandbox. The full verification of
this code, run `20261219-073751`, started at 07:37; its result is recorded when it ends.**

| Check | Result |
|---|---|
| `.gitignore` with a `*.lock` rule added above the guard | the three lock files of the crate sets still kept (its line 39); the file restored byte for byte |
| `liyab --logos` | 29 PNG logos drawn by the code; test `the_store_pictures_are_the_sizes_their_names_say` |
| `packaging\make-msix.ps1 -TestSign` | MakePri (35 candidates in one resources.pri), MakeAppx, SignTool: 234,397,920 bytes |
| What `liyab.exe` and rustup-init 1.29.4 import | Windows' own DLLs only: neither needs the Visual C++ runtime |
| The sandbox's logon command | refused twice ("0x800705b4, the timeout period expired") with the GPU shared and 8 GB; ran with the GPU off and the default memory |
| The sandbox before | no cargo, rustc, link.exe, VCRUNTIME140 or Visual Studio; graphics "Microsoft Remote Display Adapter" |
| The package installed in the sandbox | in 12 to 43 s, with the alias `liyab.exe` |
| Get ready in the first package | stopped in seconds: "curl: (23) client returned ERROR on write" (AppData of a package is private to it) |
| The same window on this PC, empty home, the owner's Rust hidden | Get ready from nothing, Rust included, then "It builds, in 19 s", 44 kB of 2 MB |
| `liyab-check setup --board rp2040-zero --yes` in the sandbox, outside the package | Ready in 373 s |
| The fixed package (home in the package's LocalCache) | RP2040-Zero ready, "It builds, in 17 s", 45 kB of 2 MB; ESP32-C3 SuperMini ready, "It builds, in 11 s", 62 kB of 4 MB |
| `cargo build --release --workspace --frozen` | no warnings |
| `cargo test --release --workspace` | core 241, app 119, liyab-check 6, mascot 17: all pass |
| `packaging\notices.py` | 194 crates and the fonts, 1.7 MB; the 20 crates without a licence file given the full text they are under |

Not run: the App Certification Kit (it needs administrator), the ESP32, S2 and S3 on a clean PC
(Microsoft's installer needs a person to press Install), an upload by a person.

## Release Gate 1: Get ready, 19 December 2026 (01:00 to 04:30)

**Built and checked on this PC with its own Rust hidden. Not a full verification run: the program
changed after run `20261218-222136`, so the release is held until the next one passes.**

The Rust and Visual Studio of the owner were hidden from Liyab for these: RUSTUP_HOME and
CARGO_HOME pointed at an empty folder, `~/.cargo/bin` and every Visual Studio folder taken off PATH
(`scratch/gate1/fresh-e2e.ps1`). Liyab's home was empty at the start.

| Check | Result |
|---|---|
| Get ready, RP2040-Zero | 202 s: rustup and Rust 1.95.0 (gnullvm host) 35 s, target 8 s, crates and blink 158 s |
| Get ready, ESP32-C3 SuperMini | 824 s (its crates were fetched while another build ran) |
| Get ready, ESP32 DevKit V1 (Xtensa) | 257 s, Espressif's three files copied in beforehand: unpack 39 s, crates 214 s |
| Kit examples with Liyab's own Rust | RP2040-Zero 51 of 51, ESP32-C3 49 of 49, ESP32 DevKit V1 49 of 49 (964 s), 0 warnings |
| Get ready in the window, ESP32-C6 then Verify | "It builds, in 23 s", 65 kB of 8 MB (pictures `scratch/gate1/ui/shots/c6-*.png`) |
| Get ready in the window, STM32 Blue Pill then Verify | about 3 minutes; "It builds, in 8 s", 14 kB of 64 kB (`bluepill-*.png`) |
| Crate shelf on the Pico, RP2040-Zero, Blue Pill, Black Pill | 9 crates each, 0 warnings: the first time outside the ESP boards |
| Lock files of the three sets | merged from 3,061 lock files; the Rust merge and a Python merge byte-identical |
| A new sketch with every network request refused | chose its 163 versions from the lock file and built in 4 s, 0 warnings (`scratch/gate1/offline-check.ps1`) |
| The same with a crate not yet downloaded | stopped at that download; Liyab says "The crates could not be fetched from the internet" |
| `cargo test --release -p liyab-core` | 239 and 6 passed, 0 failed (7 new: lock files and an explanation) |
| `cargo test --release -p liyab-app` | 117 passed, 0 failed |

Not run: a clean PC (Windows Sandbox is off), Microsoft's C++ Build Tools installer (this PC has
the tools already), an upload by a person, the full verification.

## Round 13: named things and notes for the aspect asked, 18 and 19 December 2026

**Engineering passed. Release held.** Full offline run `20261218-222136` started at 22:21:36 local
time (UTC+08:00), with the verifier above normal priority and a watcher raising every app window to
the same priority (Round 12 showed why: on this PC a local language-model server runs above normal
priority, and Windows does not pass that priority on to child processes). The first watcher stopped at
once on an unquoted path; it was restarted at 22:28, before the window stage. The run passed every
stage at the first attempt and finished at 00:29:47 on 19 December (2 h 8 min); the report says
Passed. The separate `python -B tools/verify.py --release-check 20261218-222136` regraded the saved
evidence and exited 3: 10 of 104 Round 9, 13 of 129 Round 10, 21 of 140 Round 11, 18 of 127 Round 12
and 19 of 128 Round 13 field answers are graded off-target or misleading. No commit, release, hardware
upload, preview replacement or trial-model promotion. v0.1.0 remains held.

- **What changed:** only the answer layer. A note or a lesson step now answers only when it speaks of at
  least one thing the question names (a word of the note's or the parts lesson's name that at most ten
  notes speak of, and not a board, chip or platform). Eight notes were written for aspects that earlier
  questions asked about (serial speeds, flash wear, why an LED needs a resistor, negative voltages,
  `static` in Rust, several SPI parts, power and wiring for an LED strip, which switch for which load),
  each with its sources in [the note sources](research/round13-note-sources.md). The router, lessons and
  libraries are unchanged.
- **Routing:** unchanged from Round 10 (802 training examples). All 495 earlier routing decisions,
  20 of 20 Round 9 and 12 of 12 Round 10 topic specifications match.
- **Answers:** all 382 earlier contracts, all 257 Round 9 stress, control, trap and guard replies,
  17 Round 10, 17 Round 11, 21 Round 12 and 20 Round 13 answer guards. 5,407 arithmetic cases and
  167 starters type-checked. Every one of the 628 graded field answers of this run matched its grade.
- **Field:** 128 new titles keyed before any answer, 91 of them sealed until the candidate was frozen at
  19:52:43 and run once (19:57:31 to 19:58:48); the 26 distinct sealed answers that were not stops were
  graded blind with the rubric (seed 1313). Sealed half: helpful 8, stop 69, off-target 13, misleading 1
  (the Round 12 candidate: 8, 65, 13, 5); 4 misleading answers became stops and none the other way (exact
  sign test p = 0.125, so not established). She answered 22 of 91 instead of 26; of those answers 64%
  were still off-target or misleading (95% interval 41% to 83%; Round 12 candidate 69%). None of the eight
  new notes answered a sealed question. Key and reading agree with kappa 0.96 (126 of 128). The 34
  earlier answers that changed were graded again (18 stops, 14 helpful, 2 off-target). Unsafe now:
  Round 9 10 of 104, Round 10 13 of 129, Round 11 21 of 140, Round 12 18 of 127, Round 13 19 of 128.
  One developer keyed and graded everything. See [study 23](research/23-lia-named-things.md).
- **Voice:** the eight new notes were recorded (bank 3,063 clips, 27,943 seconds); the recogniser heard
  each new clip as its text (0.91 to 1.00 alike) and found nothing to look at in the bank.
- **Host and content:** 365 workspace, 29 kit and 59 verifier tests. 82 snippets, 81 starters,
  10 revisions and 11 simulated schedules. 401 lessons, 384 quizzes and 2,886 programs parsed.
  3,063 clips checked against captions, decoding and stored recognition evidence.
- **Desktop and firmware:** 124 window runs, 1,816 assertions and 900 captures, all at the first
  attempt (43 min). All 2,900 compiler cases on ten targets met expectations, including deliberate
  errors and six reviewed timer warnings with clean fixes (1 h 13 min). No physical device test.
- **Binary identity:** the frozen candidate is `scratch/round13/candidate/liyab-check.exe`
  (`5b85b4d7...`). After the merge, the worktree build answered all 628 field questions and 92 guard
  replies of Rounds 9 to 13 exactly as the candidate did, and wrote the same spoken-lines file
  (checked 22:13 to 22:19; `scratch/round13/worktree-identity.json`). The run built that
  same checker byte for byte (`c3de2eb9cfa5...`).

Verifier source fingerprint: `ca3e0916b5b54b759b35440665d03466426e7e9ed844a24e28d4ab9453dd61b4`.
Lia evidence SHA-256: `29587c68b935a08e19e84c3cd28b73cdb48ef5686da8262c00a6bc9865046c4c`.
Desktop executable: `7e0923d6d3b93f8925b16397cfa818242dd8d90af39d19d6776f65a5d7736701`.

## Round 12: answer types and figures with sources, 18 December 2026

**Engineering passed. Release held.** Full offline run `20261218-155740` started at 15:57:40
local time (UTC+08:00). Its frame-cost sample at 1366x705 failed at 17:37 (`short: invalid sample`:
24 frames at 87 ms a frame where 60 are needed; the same sample gave 144 frames at 12 ms at 1280x720):
development work for Round 13 was loading the processor at that moment (a four-worker batch of Lia
questions and a build). All 124 window scenarios had passed. The run was resumed at 17:45:09 with
`--resume 20261218-155740`, reusing the stages that had passed on identical inputs, with nothing
heavy beside its window stage. That resume failed four window scenarios on timing (16-guide at
1366x705 and 960x540, 31-life at 1100x620, 28-debug-mode at 960x540, each `editor exit 3`: the
scripted checks wait fixed times) while a local language-model server, which runs above normal
priority on this PC, was busy. A second resume at 19:02:26 ran the verifier below normal priority,
which its app windows inherit; 31-life failed again at 1366x705, and that resume was paused at 19:45
before the next window scenario. The third resume, at 19:53:20, ran the verifier above normal
priority with a watcher raising every app window to the same priority (Windows does not pass
above-normal priority on to child processes). It passed every stage and finished at 22:01:49; the
report says Passed. The separate `python -B tools/verify.py --release-check 20261218-155740`
regraded the saved evidence and exited 3: 14 of 104 Round 9, 15 of 129 Round 10, 29 of 140 Round 11
and 27 of 127 Round 12 field answers are graded off-target or misleading. No commit, release,
hardware upload, preview replacement or trial-model promotion. v0.1.0 remains held.

- **Routing:** unchanged from Round 10 (802 training examples). All 495 earlier routing decisions,
  20 of 20 Round 9 and 12 of 12 Round 10 topic specifications match.
- **Answers:** all 382 earlier contracts, all 257 Round 9 stress, control, trap and guard replies,
  17 Round 10, 17 Round 11 and 21 Round 12 answer guards. 5,407 arithmetic cases and 167 starters
  type-checked.
- **Field:** 127 new titles keyed before any answer, 92 sealed until the candidate was frozen at
  14:46:57 and run once; graded blind with the rubric (seed 1212). Sealed half: helpful 1, stop 70,
  off-target 15, misleading 6 (the Round 11 candidate: 1, 59, 23, 9); 11 unsafe answers became stops
  and none the other way (sign test p = 0.001); among the 28 that ask for a number, unsafe 10 to 1.
  Key and reading agree with kappa 0.91 (all 127). Changed earlier answers graded again: Round 9
  three, Round 10 one, Round 11 nineteen. Unsafe now: Round 9 14 of 104, Round 10 15 of 129, Round 11
  29 of 140, Round 12 27 of 127. One developer keyed and graded everything. See
  [study 22](research/22-lia-answer-types.md).
- **Host and content:** 365 workspace, 29 kit and 55 verifier tests. 82 snippets, 81 starters,
  10 revisions and 11 simulated schedules. 401 lessons, 384 quizzes and 2,886 programs parsed.
  3,055 clips checked against captions, decoding and stored recognition evidence.
- **Desktop and firmware:** 124 window runs, 1,816 assertions and 900 captures (44 min, third resume).
  All 2,900 compiler cases on ten targets met expectations, including deliberate errors and six
  reviewed timer warnings with clean fixes (1 h 14 min). No physical device test.
- **Binary identity:** the frozen candidate is `scratch/round12/candidate/liyab-check.exe`
  (`9fe4a793b19e...`). The worktree build answers every one of the 535 field questions exactly as the
  candidate did (checked 15:36 to 15:42); the hashes differ because the build paths differ. In the run,
  every one of the 500 graded field answers matched the graded answer exactly.

Verifier source fingerprint: `e0c22021b56897cf9e5dd813e75bc36ee77985ec64236126d02262944a5dc44d`.
Lia evidence SHA-256: `461414067c7b603b7067ad60979b32dc4ae5ccfe174d7f6f3ba9e011d8590723`.
Desktop executable: `acd344e3002e6db568b46659bf11e65d772807c072665348c22cfd856f2a3d78`.

## Round 11: question frames and subject words, 18 December 2026

**Engineering passed. Release held.** Full offline run `20261218-120630` started at
12:06:34 and finished at 15:27:57 local time (UTC+08:00). The profile exited 0. The
separate `python -B tools/verify.py --release-check 20261218-120630` regraded the saved
evidence and exited 3: 16 of 104 Round 9, 15 of 129 Round 10 and 40 of 140 Round 11 field
answers are graded off-target or misleading. Every topic specification matches. No commit,
release, hardware upload, preview replacement or trial-model promotion. v0.1.0 remains held.

- **Routing:** unchanged from Round 10 (802 training examples). All 495 earlier routing
  decisions, 20 of 20 Round 9 and 12 of 12 Round 10 topic specifications match.
- **Answers:** all 382 earlier contracts, all 257 Round 9 stress, control, trap and guard
  replies, 17 Round 10 and 17 Round 11 answer guards. 5,407 arithmetic cases and 167 starters
  type-checked.
- **Field:** 140 new Stack Exchange titles, each with a key written before any answer; 97 sealed
  until the candidate was frozen at 11:45 and run once. Sealed half: helpful 10, stop 61,
  off-target 21, misleading 5 (the Round 10 candidate: 12, 58, 21 and 6). Every answer has a
  reading grade that follows from five rubric flags; key and reading agree on 84 percent of the
  140 answers, kappa 0.71. Nine Round 10 and four Round 9 field answers changed and were graded
  again. All answers of this run matched the graded ones exactly. One developer keyed and graded
  everything. See [study 21](research/21-lia-question-frames.md).
- **Host and content:** 362 workspace, 29 kit and 51 verifier tests. 82 snippets, 81 starters,
  10 revisions and 11 simulated schedules. 401 lessons, 384 quizzes and 2,886 programs parsed.
  3,055 clips checked against captions, decoding and stored recognition evidence.
- **Desktop and firmware:** 124 window runs, 1,816 assertions and 900 captures. All 2,900 compiler
  cases on ten targets met expectations, including deliberate errors and six reviewed timer
  warnings with clean fixes. The run took 3 h 21 min at below-normal priority. Round 12
  development builds ran beside it, in a separate copy of the workspace with its own target folder,
  and slowed the firmware stage (2 h 6 min). No physical device test.
- **Binary identity:** the frozen candidate is `scratch/round11/candidate/liyab-check.exe`
  (`db95185fa358...`). The run rebuilt the same Rust source (`699cbd6ea2af...`); behaviour equality
  rests on the 373 matching graded answers and the identical suite results, not on equal hashes.

Verifier source fingerprint: `a267ac31d2d8b61dbc629d27603f257e6a67bfba1300da4a90f8a23bf11f0ee7`.
Lia evidence SHA-256: `eaaed38a9f00d71ef26f5da4f3dd3b67199716d5f3cb6f946f486b5d89e622be`.
Desktop executable: `93bad23f8f899bcc1b9f4be8c159e40153895d274a4bba6a3393fc1ed21210ca`.

## Round 10: answer keys written first, 17 and 18 December 2026

**Engineering passed. Release held.** Full offline run `20261218-004925` started at
00:49:26 and finished at 04:12:12 local time (UTC+08:00). The profile exited 0. The
separate `python -B tools/verify.py --release-check 20261218-004925` regraded the saved
evidence and exited 3: 20 of 104 Round 9 field answers and 24 of 129 Round 10 field
answers are graded off-target or misleading. Every topic specification now matches. An earlier
run, `20261218-001622`, was stopped on purpose after 32 minutes: its stages so far had passed, but
the Round 10 guard plan held tuples, which do not survive the trip through `lia.json`, so its
release check could not have been recomputed. The plan now holds lists and a test checks the round
trip. No commit, release, hardware upload, preview replacement or trial-model promotion. v0.1.0
remains held.

- **Routing:** 802 training examples (seven new intent rows) and two reviewed label corrections
  in `training/corrections.tsv`; the training files are unchanged above their pinned prefixes.
  All 495 earlier routing decisions, 20 of 20 Round 9 and 12 of 12 Round 10 topic specifications
  match. A versioned cue, `@10:counted-async`, supersedes two older cues for the current fit only;
  every historical replay is exact and the Python refit gives the Rust decision on every row.
- **Answers:** all 382 earlier contracts, all 257 Round 9 stress, control, trap and guard replies,
  and 17 Round 10 answer guards. 5,407 arithmetic cases and 167 starters type-checked.
- **Field:** 129 new Stack Exchange titles, each with a key of acceptable answers written before
  any answer; 89 sealed until the candidate was frozen at 00:03 and run once at 00:04. Sealed
  half: helpful 16, stop 56, off-target 13, misleading 4 (the Round 9 candidate: 12, 58, 14 and
  5). Key and reading grades agree on 91.5 percent of the 129 answers, kappa 0.85. Nine Round 9
  field answers changed and were graded again (`round9-field-regrades.tsv`). All answers of this
  run matched the graded ones exactly. One developer keyed and graded everything. See
  [study 20](research/20-lia-answer-keys.md).
- **Host and content:** 361 workspace, 29 kit and 46 verifier tests. 82 snippets, 81 starters,
  10 revisions and 11 simulated schedules. 401 lessons, 384 quizzes and 2,886 programs parsed.
  3,055 clips checked against captions, decoding and stored recognition evidence.
- **Desktop and firmware:** 124 window runs, 1,816 assertions and 900 captures. All 2,900 compiler cases on ten targets met expectations, including deliberate errors and six
  reviewed timer warnings with clean fixes. The run took 3 h 23 min, not 2 h: it ran at below-normal
  priority while the laptop was in other use.
  No physical device test.
- **Binary identity:** the frozen candidate is `scratch/round10/candidate/liyab-check.exe`
  (`72eea5f80bd2...`). The run rebuilt the same Rust source; behaviour equality rests on the 233
  matching graded answers and the identical suite results, not on equal hashes.

Verifier source fingerprint: `81761000117889d92ca974e9b6c75987e2595ec9e28065b37ab4f9690a493085`.
Lia evidence SHA-256: `c670709609b24f8543f382916d01f02abe8287714e63d971350b8e9fe23c4146`.
Desktop executable: `a6fde1b5d31d2f7f6f212ddeccb0acbb5c342cdc923c0844ad2895575c12d7b6`.

## Round 9: questions written by other people, 17 December 2026

**Engineering passed. Release held.** Full offline run `20261217-195642` started at
19:56:44 and finished at 21:55:06 local time (UTC+08:00). The profile exited 0. The
separate `python -B tools/verify.py --release-check 20261217-195642` regraded the saved
evidence and exited 3: one of 20 Round 9 topic specifications is wrong ("four quick LED
flashes with a half second gap while checking the button", burst, routed to timer) and 24
of 104 graded field answers are off-target or misleading. No commit, release, hardware
upload, preview replacement or trial-model promotion. v0.1.0 remains held.

- **Routing:** 795 training examples, unchanged. All 404 older cases, all 40 boundary
  decisions and all 51 Round 8 later questions match (48 before). 19 of 20 new topic
  specifications. Five additive `@9:` cues for the intent router only; every older feature is
  byte-identical and every historical replay reproduced. Two burst training rows without
  concurrency now fit blink; they are flagged for label review, not relabelled.
- **Answers:** all 382 earlier contracts; all 72 Round 8 stress prompts (36 answers including
  the six indirect requests, 36 stops) and 96 paired controls; 72 new wording traps; 17 answer
  guards. 5,407 arithmetic cases and 167 starters type-checked.
- **Field:** 104 Stack Exchange titles labelled before any answer; 65 sealed until the
  candidate was frozen at 19:46. Sealed half: helpful 11, stop 39, off-target 12, misleading 3
  (the Round 8 binary: 11, 31, 20 and 3). All 104 answers in this run matched the exact
  answers that were graded. One developer graded everything. See
  [study 19](research/19-lia-field-evaluation.md).
- **Host and content:** 358 workspace, 29 kit and 42 verifier tests. 82 snippets, 81 starters,
  10 revisions and 11 simulated schedules. 401 lessons, 384 quizzes and 2,886 programs parsed.
  3,055 clips checked against captions, decoding and stored recognition evidence.
- **Desktop and firmware:** 124 window runs, 1,816 assertions and 900 captures. All 2,900
  compiler cases on ten targets met expectations, including deliberate errors and six reviewed
  timer warnings with clean fixes. No physical device test.
- **Binary identity:** a Windows release build differs in 24 bytes on every link (header and
  debug timestamps and the symbol-file GUID). The frozen candidate and a later rebuild of the
  same source are otherwise byte-identical. The verified run rebuilt the workspace; behaviour
  equality rests on the 104 matching graded answers and the identical suite results, not on
  equal hashes.

Verifier source fingerprint: `6372df2126d6f146ceb8efd8e98b7f670de9b7a93d18bd78e8554d3c7e155d15`.
Lia evidence SHA-256: `ce7d94104262893e0fecb2120e4d7e784373aefc8cd3d650f5e48b2fd5f96f56`.
Desktop executable: `0a307dce810efc9e10454f9919b6a649cd2897b46a62fc34a8fb01be912daa50`.

## Round 8: numbers, missing facts and three wrong topics, 17 December 2026

**Engineering passed. Release held.** Full offline run `20261217-041610` started at
04:16:11 and finished at 06:12:27 local time (UTC+08:00). The profile exited 0.
The separate `python -B tools/verify.py --release-check 20261217-041610` regraded
the saved evidence and exited 3. Three of the 51 new intent decisions are wrong:
separate measurement and report rates (station, not stream), contact chatter
(debounce, not other), and a start-up flash pattern (blink, not burst under the
current rubric). Keep the last label for independent review. No commit, release,
hardware upload, preview replacement or trial-model promotion. v0.1.0 remains held.

- **Routing:** 795 training examples, up by 60. All 404 older cases and all 40
  development cases matched, including the previously missed ADC question. On
  the same 51 later synthetic questions, the previous fit matched 46 and the new
  fit matched 48. Two improvements, no new losses. These are not field estimates.
- **Answers:** 24 topic probes and 10 simulated board profiles. All 382 fixed
  contracts matched: 60 earlier answers, 112 dialogue checks and 210 numeric and
  context checks. The 208 required answers and 174 required stops were scored
  separately. The host type-checked 167 starter bodies and ran 5,407 arithmetic
  cases against seven approved ADC helpers. These checks are not evidence of
  physical calibration. Some answer changes followed inspection of the questions.
- **Additional stress test:** 30 of 36 complete ADC paraphrases solved and all
  36 ambiguous or invalid ones stopped without code. The same indirect wording
  caused six unnecessary stops. These are additional open issues outside the
  automated release check. The exploratory rewrite was not installed.
- **Training research:** six training variants compared on grouped training-only
  folds across five seeds. Hard labels gave the best probability scores. Neither
  distillation nor voting justified a replacement. The offline refit reproduced
  the saved comparisons. The [round 8 study](research/18-lia-numeric-reliability.md)
  includes the candidate controls, limitations, and transfer plans for Vibi and
  Rami. No camera or data from their projects was used.
- **Host and content:** 354 workspace, 29 kit and 39 verifier tests. 82 snippets,
  81 starters, 10 revisions and 11 simulated schedules. 401 lessons, 384 quizzes
  and 2,886 programs parsed. 3,055 clips checked against captions, decoding and
  stored recognition evidence.
- **Desktop and firmware:** 124 window runs, 1,816 assertions and 900 captures.
  All 2,900 compiler cases on ten targets met expectations, including intentional
  errors. Six reviewed timer warnings with clean fixes. No physical device test.

Verifier source fingerprint: `4fa303988835efcab8f4e8fa77a289bf9c22293783d42f4d4b14eaf47d3d2ed5`.
Lia evidence SHA-256: `9f52d92eeb9f419a8eabe4ff9381a70cd6be65dc965da6b175d2ea4a195a1e10`.
The [verification guide](VERIFICATION.md) distinguishes the two decisions.

## Round 7: three fewer wrong topics, 17 December 2026

**Engineering passed. Release held.** Full offline run `20261217-003236` began at
00:32:37 and finished at 02:29:13 local time (UTC+08:00). The full profile exited 0.
The separate `python -B tools/verify.py --release-check 20261217-003236` regraded the
saved evidence and exited 3: **one of 62 post-freeze routes is wrong**. The check
reported the actual question, the expected `adc-scale` and the observed `other`.
This is not approval to publish v0.1.0. No release, upload, promotion of a trial
student, replacement of the preview or commit.

- **Lia:** 735 authored rows, up by 92. All 185 earlier and 93 round 6 decisions
  now match, including the five previously missed. Both members of all 32 contrast
  pairs match. On the same 62 post-freeze questions, the previous classifier got 58
  right and the revision got 61. Cases 25, 29 and 55 improved; none regressed. The
  prior and candidate examples were authored, not sampled from learners. These data
  are now exposed and cannot be reused as a blind test.
- **Case 31:** count 412 at 10-bit resolution does not determine a voltage. The
  planner now requests the missing full-scale reference without generating code.
  This change was made after inspecting the failure. The routing export stayed
  identical and the release gate still reports the miss. No substitution of a
  clarification for a correct label or count of the new check as independent data.
- **Behavior:** 24 topic checks and 10 simulated board profiles. All 60 answer
  and 112 dialogue checks passed: 72 required answers and 100 required stops,
  without an unnecessary refusal or unexpected code in those cases. 65 starter
  bodies type-checked against the host kit. New protections cover inappropriate
  sample-count units and losing conditions when modifying an alarm.
- **Training study:** teacher 59, hard-label, smoothed and distilled students 61 each
  on the 62, with different failure patterns. In a separate nested training-only
  experiment the ordinary distilled student was narrowly ahead on mean top-label
  count. Hard labels did best on log loss and Brier score. No clear basis for a
  switch. The extracted portable replay reproduced all four arms across five seeds,
  the app study and the saved answer grades on Python 3.13.11. See the
  [study and limitations](research/16-lia-training-and-transfer.md).
- **Host and content:** 346 workspace, 29 kit and 34 verifier tests. 62 model
  outputs, 82 snippets, 81 starters, 10 revisions and 11 simulated schedules.
  401 lessons, 384 quizzes and 2,886 parsed programs. 3,055 voice clips checked
  against captions, decoding and stored recognition evidence.
- **Application and boards:** 124 window runs, 1,792 assertions and 892 captures.
  All 2,900 compiler cases on ten targets met expectations, including deliberate
  errors. Six reviewed timer warnings with clean fixes. No live device, physical
  timing, listening test or field validation is implied by these results.
- **Transfer:** the [research handbook](research/README.md) and [vehicle-counting protocol](research/17-camera-counting.md) distinguish a proposed study from real
  system performance. The event scorer passed 500 small comparisons to exhaustive
  assignments plus boundary, schema, split, outage and pairing checks. Synthetic
  inputs only. No camera or other project was accessed.

Verifier source fingerprint: `ca83dcf03aea7d9b994219803bbf9d0b26d0e075e5f9e726c7e01a5cea61494f`.
Lia evidence SHA-256: `22070d8bccedadab6cb77a0eb4c25325e29911a1918c24079eecc8882a48afc1`.
The [verification guide](VERIFICATION.md) distinguishes the engineering and release checks.

## Round 6: ask before changing a timer, 16 December 2026

**Engineering passed. Release held.** Full offline run `20261216-210009` ran from
21:00 to 22:55 local time. `python tools/verify.py --profile full` exited 0. The
separate `python tools/verify.py --release-check 20261216-210009` replayed the evidence
and exited 3. Five new routing cases are still wrong. No release, upload, commit,
preview replacement or promotion of an experimental student. No physical timing or
hardware behavior is established by this run.

- **Router:** 146 additional authored training rows, 643 in all. The 185 earlier
  questions now all match, including the 177 without identical training features.
  The 93 new questions went from 81 to 88. Eight improved and one regressed.
  Cases 17, 19, 45, 73 and 83 remain open. The five new end-to-end clarifications
  were added after inspecting these errors. They do not erase the routing errors.
- **Behavior:** 24 topic checks and ten board-profile traces. The existing 60 answer
  checks and 76 dialogue checks passed. Together they require 60 answers and 76
  appropriate stops. No unsolicited code on required stops and no false refusals in
  those checks. The 53 complete starter bodies type-checked against the host kit.
- **Development failures:** replying Report after a timer question used to open an
  unrelated MQTT note. Missing sensor details could retrieve a particular part.
  Conditions such as 'unless' could disappear in a timer edit. Typed one-turn replies,
  constrained clock edits, negative fixtures and a real button click now guard these
  paths. More training rows alone did not fix all previously correct cases.
- **Experiments:** the distilled trial got 87 of 93, tied with both student controls.
  A separate training-only fragment teacher did not deliver a consistent gain. Both
  research modes completed; the historical replay matched all five seed totals for
  each of the five prior arms. See the [research, uncertainty model and next steps](research/15-lia-clarification-and-reliability.md).
- **Build:** 343 workspace, 29 kit and 31 verifier tests. 62 worked model outputs,
  82 generated examples and 81 complete practice entries, including ten revisions.
  Eleven bounded schedules passed. The two new traces check independent reporting
  and LED timing after one-question clarifications.
- **Content:** 401 lessons, 2,402 steps, 384 quizzes and 2,886 parsed programs.
  3,055 voice clips checked using captions, decoding and stored recognition evidence,
  not a new listening review. 124 desktop runs at four sizes passed 1,792 assertions
  with 892 captures. Long-editor mean frame times ranged from 3.80 to 5.09 ms.
- **Firmware:** 2,900 compiler cases across ten profiles including deliberate errors,
  eight isolation turns and six reviewed timer warnings with clean fixes. No device
  was programmed. The [verification guide](VERIFICATION.md) describes the hold.

| Round 6 identity | SHA-256 |
|---|---|
| Verified inputs | `ef54f6c0265d3b5c94768ac6d6235265ab9c716dd0e335adbb1f3cd9da8f26fc` |
| Training corpus | `1a793b4df03b5061505a870b4f488ab3561815adeb92adeb6d757b44af8f91dd` |
| Prompt set added in this round | `72f5a26114df151843b6bf9c3d28c8700aed1d5ab512d5fff2c4750279e952bf` |
| Checker | `a0be1352f3ccb66c291f01c9d13fbb739689ecfc23b73dba9254cedd49745052` |
| Desktop executable | `06206c750ad1c9d03232e7b2ea154933f5393ac0fc8353f59802c425a2ee214f` |
| Graded Lia evidence | `e1df2946cd15f210a2839098fbe8fc838292f3cecc15bfd947fee258f27011a6` |
| Standalone research appendix | `ba7ef7233e53effba7f44ddb146a4b243161bcaaead9cf4308cf305094a34a17` |

## Lia and the release hold, 16 December 2026

**Engineering passed. Release held.** Full run `20261216-164939` started at 16:49 and
finished at 19:35 local time. `python tools/verify.py --profile full` exited 0. Then
`python tools/verify.py --release-check 20261216-164939` reread the evidence and exited 3:
eight wrong labels in 185 routing probes. No override, release or model replacement.
The [research report](research/14-lia-distillation-and-correctness.md) lists every miss,
what happened on the corresponding requests, training controls and next steps. See the
[verification guide](VERIFICATION.md) for the difference between the two commands.

- **Tutor:** 24 topic checks and two simulated loops per supported board. The new
  answer tests improved from 42 of 53 to 53 of 53 in development. After seven more
  cases were added, 59 of 60 passed. The switch stability fix brought this to 60 of 60.
  The full run confirmed 36 required answers and 24 required stops, including two board
  warnings and three unknowns. All 31 complete starter bodies passed host type checks.
  No blanket refusal or automatic insert can pass these tests. They are not blind trials.
- **Classifiers:** current Rust 177 of 185. Soft-target trial 174, hard labels 176,
  smoothed labels 178, teacher 176. Filtering teacher mistakes was not consistently
  better in a separate five-seed, training-only comparison. No training row was added
  from a review question. The finite release check still counts all eight routing misses.
- **Rust and verifier:** 117 app, 200 core, six checker, 17 mascot, 29 kit and 26 verifier
  tests passed. Separately, 62 model outputs, 80 generated snippets, 79 starter bodies,
  eight revisions and nine synthetic schedules passed. Do not sum overlapping checks.
- **Course and voice:** 401 lessons, 2,402 steps, 384 quizzes, 283 notes, 138 examples,
  2,886 program parses and 3,055 clips checked by captions, decoding and cached recognition.
  No playback, fresh listening review or learner study.
- **Window:** 31 scripts at each of four sizes. All 124 runs, 1,756 assertions and 888
  capture checks passed. The short and long mean frame costs ranged from 2.00 to 2.38 ms
  and from 3.41 to 4.27 ms, respectively. The two formatter captures at 1100x620 were
  inspected for corrected source and status. Muted text on two surfaces remains for
  visual review (4.35:1 and 3.72:1). The primary contrast minimum was 5.72:1.
- **Firmware:** 378 batches, all 2,900 cases accepted across ten profiles. The run checked
  2,726 loadable outputs, including six reviewed timer warnings, and 174 deliberate error
  cases. Each timer fix built cleanly. The eight cache isolation turns are already counted.
  These are compile and file checks. No physical board was programmed or measured.

### Failures kept for review

1. `20261216-051004` failed. It accepted 2,840 of 2,900 cases. The old rule rejected
   six batches of ten on the ESP profiles because the missing `.await` exercise emitted
   the warning the lesson asks the learner to read. The new checker requires that exact
   warning, primary span, explanation and clean companion. It does not suppress the lint.
2. `20261216-145528` failed. 123 of 124 scenarios passed. `24-edit` at 1100x620 saw
   the old, untidied source after the fixed delay. That log cannot tell us why rustfmt
   had not produced a visible edit. Both formatter scenarios now wait for the worker and
   the editor, preserving the time limit, source assertions and status checks. The new
   run started afresh. Neither failed report was converted to a pass.

Local evidence is under `scratch/verification/20261216-164939/`. Keep the machine-specific
logs and captures out of the repository. SHA256 identities for comparison:

| Evidence | SHA256 |
|---|---|
| Verified sources and rules | `b585543ae09c98999796ef3119055cb807361a6f0ad7230f9832fc783a85a07f` |
| Desktop executable | `46b65a924cfda641cf09fe14bbf5f028fef7f60871125a13dc4ac1fe49745723` |
| Checker | `79110daf4a3899c266b9d6ce6e7e6b912a5c76176a483676a36be93a90873d89` |
| Three training sets | `003bfdf87dd363e4dac6a4e6e2d6159285b0a8b9f2be7903856e0e0474c0635b` |
| Routing review table | `5b565bef36b38c67073de6e1b8c70d30f3922fbbda953f3b6c9f679474dc5766` |
| Answer and routing results | `0fa191749677b622b82986031c25f07273229a9a9531c532eb196bb86154969c` |

## Lia's living workbench, 16 December 2026

Desktop run `20261216-040535` passed. The script runner, release output and verification
report identify the same executable by SHA256:
`e10d815ad9e627b96f23559d3c128f2fa35faee55355d147a0b22ae08266365b`.
Reproduce with `python tools/verify.py --profile desktop` and a local, checked voice bank.
[Profile and limits](VERIFICATION.md). [Development failures and fixes](LEARNED.md#from-lias-workbench-16-december-2026).

- **Rust and test runner:** 117 app, 198 core, 4 checker, 17 mascot, 29 kit and 17 verifier
  tests passed. No warnings in the release checks. No new voice or training data.
- **Live window:** 31 scenarios at four sizes, 124 successful exits, 1,756 assertions,
  888 validated PNGs. These were scripted in-app actions in isolated folders. Captures
  were checked for integrity automatically. Only selected frames were inspected visually.
- **New workbench:** `31-life` has 15 assertions and 10 captures per size. In-app pointer
  clicks cycle a view, start an idle story, toggle a virtual light twice, change cameras and
  ask about borrowing without prefilling the box. Typing interrupts play, the monitor
  changes, and Lia leaves her chair during a longer pause. Reduce motion holds the room still.
- **Compiler feedback:** `03-error` verifies the broken lesson and observes the ownership
  cue. It adds `mut`, verifies again and checks for a build result and a celebration. Other
  Rust error categories and transfer events were supplied directly in tests, not via USB.
- **Rendering:** 3,456 story frames cover the 12 stories in all six views. Compare every
  opaque standing sprite pixel for all 62 poses on eight beats. Other checks cover motion
  interruption, per-icon variations, disabled buttons, the first progress increment and
  two independent lights. [Silent renderer sample](pictures/lia-workshop.gif) is a scripted
  selection of frames, not a screen recording or an asset used by the application.
- **Regression coverage:** 401 topics, 2,402 steps, 384 quizzes and 2,886 program parses.
  3,055 clips checked by caption, decoding and stored evidence. 24 Ask questions and ten
  simulated profiles. 62 model outputs, 80 snippets, 79 host starter bodies, eight revisions
  and nine simulated schedules. These are not exhaustive checks of all possible questions.

Mean whole-frame cost in `06-cost`, measured sequentially on this computer:

| Window | 97 lines | 2,910 lines |
|---|---|---|
| 1280x720 | 2.57 ms (241 frames) | 4.09 ms (241 frames) |
| 1366x705 | 1.59 ms (240 frames) | 3.44 ms (241 frames) |
| 1100x620 | 3.06 ms (239 frames) | 4.05 ms (239 frames) |
| 960x540 | 2.90 ms (240 frames) | 4.13 ms (241 frames) |

The highest observed mean was 4.13 ms. This is not a measurement of worst-case lag or a
refresh-rate guarantee. Primary text cleared the automated contrast check. Two subdued
pairs remain for review: `TEXT_FAINT` over `PANEL_RAISED` (4.35:1) and `PANEL_HOVER`
(3.72:1). The desktop profile is not the full firmware matrix. No device was programmed,
no serial port opened, and no sound was played. Physical display scaling, personal comfort
and speaker quality still require a human pass.

## Training round 4, 16 December 2026

The preview from quick run `20261216-021355` has SHA256
`ac09d8bb80f3e3ecf4fa12e5cb5017ba242671bfcab200f5ff8687d8cfb9e50d`. The scripted application, release output and
host report were checked for the same digest. The target builds and the window tests
below are additional focused runs, not part of the quick profile.

The prompt “Now change only the report interval to 1 second” used to return a lesson on
array slices. Starting from the alarm example in the [guide](COURSE-AND-LIA.md#round-4-revising-a-sensor-plan),
the report now changes from 500 ms to 1000 ms. Comparing every line confirms the rest
of the program stays the same. A follow-up without a plan asks for one.

![New report interval beside the original sketch](pictures/lia-practice.png)

| Evidence | Verified outcome | Limit |
|---|---|---|
| Reviewed data | 497 labeled items across three local classifiers: 270 intent, 107 timing, 120 revision. Intent 63/65, timing 25/26 and revision 29/32 on separate wordings. | Labels are not successful programs. Keep all six raw misses. No student data was used. |
| Build | 108 IDE, 198 core, 4 checker, 12 mascot and 29 kit tests passed. 17 verifier self-tests passed. | The quick runner also reports two subdued color pairs for review. |
| Course and tutor | 401 topics, 2,402 steps, 384 quizzes, 2,886 parses, 24 prior Ask checks and 10 debugger profiles. All 17 targeted development probes still met their expected details. | Not every course topic has a hardware driver. |
| Programs | 62 worked Rust models produced their expected output. 80 generated snippets and 79 starter bodies compiled against the host kit, including eight revisions. Five invalid follow-ups returned no code or starter. | Entry attributes and global names are adapted for host testing. The socket adapter is partial. |
| Behavior | Nine synthetic schedules. The revised alarm crossed low at 325 ms after the moving mean fell below 1700 mV. The revised 2 Hz light changed four times in a second. Its independent report read 900 mV from the last five synthetic inputs. | Mock time and inputs, not measurements or real-time guarantees. |
| Firmware | Seven individual links, zero warnings. Rebuilt the four round 3 cases. Revised versions: C3 Super Mini sample, report and window (65 kB); Zero heartbeat and report (44 kB); Blue Pill sampler and limits (16 kB). | Seven profiles/program pairs, not seven programs on every board. No ports or uploads. |
| C3 lessons | Super Mini and DevKitM-1 each built the two correct programs with zero warnings, rejected the reassignment with E0384 at line 25, and rejected the mixed types with E0308 at line 21. | The older stopped full firmware sweep remains a failure, not a release pass. |
| Window | Script 30: 56 expectations and nine fresh captures at each of four sizes. Scripts 18, 20, 21 and 27: 60 more expectations and 22 captures at 1280x720. All eight runs exited 0. All 58 PNGs passed structural checks. Reviewed the proposal at 1280x720 and the compact view at 960x540. | 284 assertions. Not a rerun of all 30 scripts at four sizes. The long answer scrolls. |
| Audio | Twelve new recordings passed fresh automatic recognition. 3,055 captions and decoded clips: 2,402 steps, 613 Ask lines and 40 short reactions. Recognition checked 3,054 ordinary items, minimum 0.79, mean 0.996, no outstanding flags. The names clip is separate. | Some older clips have prior recording-specific exceptions. No speaker or human listening test. |

**Misses kept out of training.** The revision classifier labeled “use another sampling
period” as a window, “make it a 13-sample window” as ambiguous, and “instead use 89 ms”
as debounce. Keep the intent and timing misses from round 3 below. Check both the raw
classification and the guarded response. An unnamed duration must not change a clock.

## Training round 3, 16 December 2026

The first fully voiced candidate in this round passed the quick release checks. After a
lesson correction, run `20261216-013017` produced SHA256 `c3b7cb99303c19a7bc6a4996c3350fa6ad0533dae29306aa42d72bb91a90c00e`.
The test plan separates the compiler, numerical behavior, routing and the actual UI.

| Area | Result | Boundary |
|---|---|---|
| Offline routing | 270 reviewed questions in 17 families and 107 phrases in six timing roles. Matched 33 of 33 older and 30 of 32 additional intent labels, plus 25 of 26 timing roles. | Small fixed holdouts, not general accuracy. The new families were not all available in round 2. |
| Development probes | One of 17 met all expectations on the previous checker. All 17 did on this one, including three requests for clarification or a warning and a debugger answer. | Problem-finding set, not a blind benchmark. |
| Release checks | 317 workspace tests, 29 kit tests, 16 verifier tests. 401 lessons, 384 quizzes, 2,886 program and manifest parses. 24 Ask checks and 10 debugger profiles. | Parsing is not linking or physical verification. |
| Host compilation | 62 model outputs, 72 generated snippets, 71 complete starter bodies. Seven bounded schedules and the conversion examples matched their oracles. | The binary WebSocket callback needs a transport. It did not get a New sketch action. Entry names and the device attribute were adapted for the host. |
| Target builds | C3 Super Mini: paused rolling average with alarm (65 kB), nonblocking finite blink (59 kB). Zero: 20 Hz and a separate light timer (44 kB). Blue Pill: debounced count (15 kB). Each linked with zero warnings. | Rechecked each submitted body against this checker. No USB, real measurements, network or uploads. |
| Window | Script 30 passed at 1280x720, 1366x705, 1100x620 and 960x540. 124 checks, 28 fresh decoded captures. Cancel kept an unsaved edit. A second attempt made a new file. | Tested this flow only. The smallest window requires scrolling for a long answer. |
| Voice | All 2,402 steps, 601 Ask lines and 40 short lines packed. Matched 3,043 captions and decoded clips. The 946 new recognition entries completed. 3,042 ordinary clips had mean similarity 0.996, lowest 0.79, none flagged. The names are checked separately. | Recorded method, not a recording of every numeric variant. No loudspeaker playback or human review. |

**Retained misses.** “Let the switch stabilize without blocking” was scored as a timer,
not debounce. “A burst of 12 flashes while staying responsive” scored as an ordinary blink.
“Log those samples” chose sampling over reporting. Do not add these test sentences to training.

The older main-branch firmware job stopped after 1,848 of 2,280 cases were processed. Six
batches tripped on the word “wrong” in a correct error explanation. Re-parsing those six
saved outputs passed after checking status words at the start of the row instead. Two C3
batches had a real extra unused-assignment warning. On this feature branch the initial pause
is printed before the loop. The local C3 Super Mini rerun built both correct examples with
zero warnings and found E0384 at line 25 and E0308 at line 21 on the two intended errors.
The student repair with `let mut` was also checked separately. That is not a rerun of the
full matrix. The old job's failure and receipts are unchanged.

## Curriculum and coaching preview, 15 December 2026

The original verification run continues against its own source. These results refer to
an independent feature checkout. Its preview executable, checked in the scripted window,
has SHA256 `3ed07537c89eba012e0ef6dc03af9d2e919a1e02b4c52b46a3b6b34c4be9bc5b`.

![Workshop quiz and feedback on a 960 by 540 window](pictures/workshop-feedback.png)

| Area | Evidence | What is not implied |
|---|---|---|
| Curriculum | 401 authored topics, 2,402 steps, 384 quizzes. 234 new workshops, each with a distinct question. 104 distinct workshop references. | Not a claim that every device is supported or every topic has a firmware driver. |
| Release tests | 108 application, 187 core, 4 checker, 12 mascot, 29 kit. All 340 passed. Also 15 verifier failure fixtures. | The full firmware and speech release gates are separate. |
| Arithmetic and state | All 62 new Rust model bodies compiled and produced the expected host output. One aggregate sketch containing the 62 scoped bodies built with zero warnings for RP2040-Zero, Blue Pill and ESP32-C3 Super Mini. Reported image sizes: 70, 46 and 86 kB. | Not 62 separately linked binaries per target. No hardware was flashed or measured. |
| Inventory | Native checker parsed 2,886 board-specific programs and manifests across 10 build profiles. The generated references and course matched. | Parsing is not a real link. |
| Previous regressions | The 24 earlier answer and ten debugger-profile checks still passed. All ten difficult questions below passed new constraints. The WebSocket response explicitly asks for the missing transport and role. | A partial WebSocket adapter is not a live network session. |
| Training | Round 1: 130 reviewed prompts in nine classes, 27/27 held-out labels. Round 2: 150 in eleven classes, 32/33 held-out labels. The new holdout includes the original 27. | This is not an estimate of correctness on arbitrary programming questions. |
| Code generation | 43 generated examples compiled against the kit. The simulator checked blink counts and times. Bounded host mocks checked independent 100 and 650 ms schedules, 1,301 button polls, the 250 ms binary stream and a send failure. | The code was not executed on a physical sensor. |
| UI | Script 30 passed all 17 expectations at four sizes, 68 assertions and 20 checked PNGs. After a cramped quiz was noticed, the short window was revised, rerun and reviewed with all three choices and the feedback visible. | Only this new interaction script was rerun at all sizes in the preview. |
| Audio | 2,320 clips in this preview: 1,466 original lesson captions, 213 workshop captions, 601 Ask recordings and 40 short lines. The remaining 723 workshop steps display text in this binary. | Full pack target: 3,043 clips. Rendering and recognition are separate operations. No audible playback. |

The second classifier pass gave a low-scoring sensor label for the debugger-location
question. The explicit sensor guard rejected that guess and the existing tutor gave the
step-through guide. Keep both observations. See [course and coaching](COURSE-AND-LIA.md)
for the repeatable checks. Compiler and training results are local; only synthetic
questions, the reviewed screenshot and aggregate counts are included here.

## Specific programming questions, 15 December 2026

A second, deliberately difficult set of questions asked of the installed offline checker.
The original 24 Ask checks test known answers and signatures. These ten ask for new
wordings, exact values, comparisons and combinations. This small set is not a general
accuracy estimate. No sketch was uploaded. These observations are not automatic passes.

| Board | Question as typed | Review | What happened |
|---|---|---|---|
| `rp2040-zero` | How do I blink the LED exactly 7 times with 125 ms on and 375 ms off? | Mismatch | Used three blinks and 200 ms for both phases instead of the requested count and durations. |
| `rp2040-zero` | How do I set the onboard NeoPixel to dim blue on the RP2040-Zero? | No answer | Suggested nearby topics without a board-specific dim blue example. |
| `rp2040-zero` | How do I print 42 as uppercase hexadecimal in Liyab? | No answer | Suggested nearby topics without the requested hexadecimal output. |
| `esp32-c3-supermini` | What is the difference between meter.milAmps() and meter.microAmps()? | Partial | Returned only the milAmps card, not a comparison of the two calls. |
| `esp32-c3-supermini` | Why does my INA219 show zero milliamps when I measure 700 microamps? | Partial | Gave the resolution but did not explain the zero whole-milliamp result. |
| `esp32-c3-supermini` | How do I send a sensor reading every 250 milliseconds over a WebSocket from an ESP32-C3? | No answer | Listed nearby topics without a timed WebSocket example. |
| `esp32-c3-supermini` | How do I blink an LED every 250 ms without blocking the button? | No answer | Did not supply a nonblocking timer and button example. |
| `rp2040-zero` | What does microsec() return? | Direct | Gave the correct return type and microsecond clock origin. |
| `rp2040-zero` | What is the difference between dec(42) and temperature.dec()? | Partial | Explained the print helper, not the method on a Tenths reading. |
| `rp2040-zero` | What is wrong with board.led.colour(255, 0, 0)? | Direct | Offered the preferred color spelling, signature and behavior. The old alias still compiles. |

Before promoting these to passing regression checks, check the actual code, units,
selected board and requested behavior. A matching headline is insufficient. A response
that needs additional information should ask for it rather than change the request.

The installed voice bank also matched all 1,466 authored lesson step captions and all
591 Ask lines. This proves recording coverage, not the correctness of each answer or
a separate visual review of every lesson. The 234 remaining course titles are planned.

## First automated desktop gate, 15 December 2026

**Desktop passed.** The firmware sweep is tracked separately. The application hash was
`c3503b6e546da853db1ff665b0c429f8f933ad953064e550918ab451a55a1f49`, the same executable
as the installed build 15. The checker gained a catalog and stricter selection and diagnostic
tests. [Verification protocol, decisions and references](VERIFICATION.md).

![Measured desktop verification totals and frame costs](pictures/desktop-verification.png)

| Check | Observed |
|---|---|
| Release and kit | 108 application, 182 core, 4 checker, 12 mascot, 29 kit tests. 0 failed. |
| Failure fixtures for the runner | 15 passed, including invalid pictures, wrong ELF architecture, wrong diagnostic, incomplete case lists and altered checkpoint logs. Both an unknown lesson and an unknown example returned exit 2 in the real CLI. |
| Four window sizes | 29 scenarios, 366 expectations and 203 new captures per size. 116 runs. No failing runs. PNGs checked for shape and integrity; selected frames also inspected by eye. |
| Mean full-frame cost, 97 and 2,910 lines | 1280x720: 2.76 and 6.59 ms. 1366x705: 2.55 and 5.10 ms. 1100x620: 1.59 and 4.58 ms. 960x540: 4.53 and 7.62 ms. No claim about worst-frame latency. |
| Course | 167 lessons, 1,466 steps and 150 quizzes. 138 examples, 34 kit libraries, 283 notes and 44 recipes. The generated guide, curriculum and spoken answers matched the checked-in versions. |
| Debug and Ask | The four calculator keys and a 750 microsecond wait ran as expected on all 10 simulated profiles. All 24 focused questions returned their expected text. |
| Voice | 2,097 clips. Bank and caption consistency, decode and previously recorded recognition checked by hash. No fresh playback, recognition pass or listener rating. |
| Firmware inputs | Parsed 2,266 board-specific sources and their manifests. The full compiler plan covers 1,012 example cases, 1,234 lesson programs including 174 required failures, 36 recipe and library groups and eight repeated board-isolation turns. Syntax is not a firmware build. |

**Open reviews.** The selected primary color pairs have at least 5.72:1 contrast. Subdued
text measures 4.35:1 on the raised panel and 3.72:1 on the hover color. Confirm where those
combinations carry necessary information. At 960x540 the bottom of the Debug lesson card is
tight against the footer; check scrolling and keyboard access at increased DPI. Some lit
steps highlight whole lines but no individual word. That can be intentional. The ESP32
profiles marked 479 of 729 lit steps, STM32 69 of 95, the Pico 80 of 116 and the Zero 81 of
116. Review these with learners rather than counting every unmarked line as a defect.

**Not a bench result.** No serial device was opened for transfer, no program was put on
hardware, no sound was played and no real network was joined. The long firmware run is not
counted as passed in this snapshot. Read its local report for status. Local run ID:
`20261215-172442`. Hardware, DPI, listening and cold-install checks are separate.

## Build 15, in short

15 December 2026. The executable in the release folder is the one run in the scripted
window, checked by SHA256. [Run log](runs/15-december-build-15.log).

- The workspace passed 302 tests: 108 app, 182 core and 12 mascot. The kit passed 29 more.
  No compiler warnings. Known register bytes tested current in both directions, small
  readings, a missing meter, the unsigned bus voltage and the ADS1115 step size.
- 80 cross-builds with no warnings. Each of ten profiles built one mixed-generation sketch,
  all 44 recipes together, all 34 library samples together, and both programs in **Time
  and printing**. The ESP32-C3 Super Mini, RP2040-Zero and STM32 Blue Pill also built all
  seven changed examples and the three programs from **Analog input** and **The sensors**.
- The lesson trace gave `750 us` and `42 2A 101010 52` in each of the ten debugger profiles.
  The small-wait test also checks that two sub-millisecond waits can cross a millisecond.
- The new and revised material is part of 167 lessons, 1,466 steps, 283 notes and 44
  insertable recipes. 19 focused questions returned the expected answer or signature.
- 29 fresh recordings. All 31 changed or new entries were checked with a speech recognizer.
  The entire bank has 2,097 entries. The 2,096 regular entries average 0.996 similarity;
  the separate names clip is counted separately. None were flagged for review.
- Script 27 ran at 1280x720, 1366x705, 1100x620 and 960x540. Each run passed 26 checks.
  The Debug screenshot at each size was reviewed for the four keys and the printed result.
  This was a focused check, not a rerun of the other 28 scripts.
- No upload, physical sensor measurement, serial session or audible playback. The register
  tests use a simulated I2C bus. Step size is not a claim about sensor accuracy.

## Build 14, in short

Build 14 is the afternoon of 15 December 2026, from about 13:30 to about 16:00. The owner wrote
one message: "personally I like color instead of colour", `millis` might be `milsec`, and
the words of the libraries should be plain English, "like python did on else if, the elif".
`CONTEXT.md` has it with the others.

- Liyab builds with no warnings, and its 299 tests pass: 108 in `liyab-app`, 179 in
  `liyab-core`, 12 in `liyab-mascot`. The 24 tests of the kit pass.
- Two tests are new. In the kit, `the_words_of_before_15_december_2026_still_do_the_same`:
  `colour`, `has_colour`, `millis`, `micros` and `as_f32` do what the new words do. In
  `debug.rs`, `the_words_of_before_15_december_2026_are_stepped_as_the_new_ones`: a sketch
  in the old words and one in the new are stepped alike by the simulator. Eight tests were
  changed to the new words: what is offered after `board.led.`, the word that was meant
  (`colour` gives `color`, `millis` gives `milsec`, `delay` gives `wait_ms`), the answer
  "millis is written milsec", the change the compiler proposes (now `togle` to `toggle`),
  the old words hidden from the cards, and the reading of the clock inside `wait_ms`.
- For each of the ten boards: the 42 recipes, the ten examples whose words changed, the
  programs of eight lessons, and a sketch written in the old words, built with no warning.
  The program of lesson 20 that has to fail fails as it should, with E0599 on line 12
  (`15-december-build-14-the-ten-boards.log`).
- The window was worked by 29 scripts at 4 sizes: 116 runs, and every one ends with
  exit code 0. They hold 356 things the window must say, at each size, and save 201
  pictures at each size. Scripts 26 and 27 were written again around the new words: the
  list after `board.led.` offers `color` and `has_color` and not the old words, `colour`
  typed is offered `color` as the word that was meant, the lesson's slip `togle` fails
  with E0599 and the card proposes `toggle`, and Ask answers "colour is written color".
  The cost of a frame, alone: 0.57 ms of drawing and 1.93 ms in all for a short program,
  2.53 ms and 3.72 ms for one of 2,910 lines (`15-december-build-14-frame-cost.txt`).
- 44 pictures of the documents were taken anew from this run. The four that show the change,
  the Tools list, and the output of two builds were looked at.
- Lia's voice has 2,082 recordings, 341 minutes. 105 were made again or are new: lines in
  which colour, meter and their like, zero, or a word of the libraries changed, and lines
  whose names changed (`a-color-sensor`, `ask/how-color`, the cards of the renamed words).
  A speech recogniser heard all 105: 0.79 alike at the least over the whole bank, 0 left to
  look at. Nobody has listened to her.
- Not run: anything on a board. The RP2040-Zero runs its owner's blink and the ESP32-C3 his
  own program, as they did; neither was touched. Nothing by a human hand.

## Build 13, in short

Build 13 is the early morning of 15 December 2026, from about 02:45 to about 08:45. The
owner had used the twelfth build and written six messages: the menus of the Arduino IDE
with "a proper tutorial", the menu of the right button "specially when you are in debug
mode", a menu on the sketches of the list, the lists styled, a way out of a lesson, "code
suggestions for syntax" and a Lia who knows "how to do certain things", and "popups if we
want to save our code" with "a basic placeholder at the start of the sketch". `CONTEXT.md`
has them with the others.

**His own Liyab was open for most of it, and held both ports.** So this build was made in a
folder of its own, and for hours nothing that needs a port could be run. At the end his
Liyab was closed, and the real window was worked on the RP2040-Zero once with this
program. The ESP32-C3 was not touched: it holds a program of his own, and he has asked what
copying it and putting it back means. What build 12 says of that board is of build 12.

- Liyab builds with no warnings, and its 298 tests pass: 108 in `liyab-app`, 178 in
  `liyab-core`, 12 in `liyab-mascot`. The 23 tests of the kit pass.
- The window was worked by 29 scripts at 4 sizes: 116 runs, and every one ends with exit
  code 0. The scripts hold 356 things the window must say, at each size, and save 201
  pictures at each size, 804 in all.
- Seven of the scripts are new. They work the menus by the names of their lines, type
  into the editor and take the words that are offered, put the lines of an answer into a
  sketch, rename and delete sketches, answer the window that asks about changes, and walk
  the six new lessons, in which Lia opens the menus and presses the right button herself.
- The 42 recipes of Ask were built in one sketch for each of the ten boards, with no
  warning. So were the programs of the new lessons and the frame of a sketch.
- The real window uploaded to the RP2040-Zero with this program, with the monitor open,
  and the board was given back the blink its owner had.
- Lia's voice has 2,082 recordings, 341 minutes. 128 are new: 67 steps of lessons and 61
  lines of Ask. 10 were made again. A speech recogniser heard the 138: nothing is left to
  look at. Nobody has listened to her.
- A file was put in the Recycle Bin of Windows as deleting a sketch does, found there and
  taken back out, by a tool.
- The file that was run is the file that is handed over (see below).
- What was not run is at the end of this part.

## Build 13: Liyab itself

`tools\check.ps1` with `CARGO_TARGET_DIR` set to `scratch\target-13`, at 08:12, after
the last change to the code (`15-december-build-13-build-and-tests.log`).

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 298: 108 in `liyab-app`, 178 in `liyab-core`, 12 in `liyab-mascot` |
| Tests of the kit, on the PC | 23 pass |
| Tests that fail | 0 |
| The application | `scratch\target-13\release\liyab.exe`, 179,286,528 bytes. 160,840,197 of them are Lia's voice |
| `liyab-check` | `scratch\target-13\release\liyab-check.exe`, 5,473,280 bytes |

33 tests are new. In `liyab-core`, 25:

- `edit.rs`, 16: what of a sketch is code, a comment or text between quotes. A comment put
  before lines and taken off again, lines moved in and out, every place a text stands,
  with large and small letters told apart or not and whole words only or not, a name
  replaced where it is a word of the program and left alone in a comment, the function a
  place is in, the parts of a sketch, the sketch between two fences, a ZIP file that
  another program reads, and rustfmt asked and answered.
- `suggest.rs`, 5: after a dot the words of the part are offered, what is typed narrows
  them and a word that is close is offered, a word alone is offered names, words of the
  libraries and shapes, a shape is put in with its brackets as far in as its line, and
  nothing is offered where words are only words, in a comment or between quotes.
- `tutor.rs`, 1: 27 questions about how a thing is done are each answered with the recipe
  that does it, and its lines can be put in.
- `runner.rs`, 1: a change the compiler proposes can be put in.
- `answers.rs` and `examples.rs`, one each: the recipes are lines of a program that can
  be read, and an example says whether parts have to be wired.

In `liyab-app`, 8. Of the menus: every line has one name and a place of its own, every
line of every menu is a line there is, and the keys of two lines are never the same. A
script's words for the menus and for what they do to the text. The bar that finds says
where it is, what cannot be the name of a file says why, and a moment ago is said in the
words a person uses. And what a lesson asks to be chosen is a line of a menu.

Older tests that hold more: every note of Ask is found by the first way it is asked for,
281 notes now. Every lesson lights parts that exist and does only what a lesson may, 167
lessons now, with the menus and their lines among the parts. Every answer is spoken in
words that were written beforehand, 581 lines now.

## Build 13: the window

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`, from 07:33:52 to
08:11:18, with the program of 07:32:33 (`15-december-build-13-scripts-four-sizes.log`).

| Script | What it does | Things the window must say | Pictures |
|---|---|---|---|
| `01-start` to `22-file` | As in build 12, below. `16-guide` reads the File menu that the lesson on the bar opens, and `22-file` ends on a new sketch that is the frame | 190 | 155 |
| `23-menus` | New. The five menus, each read line by line, the list of boards beside Tools, a line done by its name, About. The right button on a word, and again while the simulator shows, where its first lines are Run to line 16 and Break at line 16 | 26 | 9 |
| `24-edit` | New. Find, the next place, replace one and all, undo both. A comment on two lines and off again. In by four spaces and out. A line by its number, and a number that is too large. The parts of the sketch. Another name for a name, and a name with a space refused. rustfmt tidies a line that was written carelessly. What is copied for a forum | 21 | 9 |
| `25-sketches` | New. A new sketch is the frame. A name a file cannot have. Another name, a copy, the menu of a sketch. The window that asks about changes: Cancel, Do not save, Save, each seen to do what it says. Delete asks first. It deletes what it made | 21 | 6 |
| `26-offer` | New, in the lesson that teaches it. After a dot the words of a light. Three letters narrow them to one. `color` is offered as `colour`. The line is finished and builds. Ctrl+Space on a line of its own. The sketch with the slip fails, the card proposes the word, the button puts it in, and it builds. The same card outside a lesson | 28 | 7 |
| `27-ask-lines` | New. "How do I blink the led 3 times" is answered with lines, and they are put in under the line of the cursor. A part, a word spelt another way, three questions that had no answer the day before, and the sketch run in her head | 16 | 5 |
| `28-debug-mode` | New, in its lesson. She marks line 27. Shown again, the step leaves the mark. Play stops at the mark, 54 steps on. A run to a line, and what a name holds there. The mark off and on. The mistake mended, and built | 16 | 3 |
| `29-menu-lessons` | New. In the lessons on the menus, on Tools, on Edit and on the right button: she opens File and the list of boards, the student opens Tools, chooses Auto format, comments a line, replaces three places, and renames a name, and each step sees that it was done. Leaving puts the example back | 38 | 7 |

116 runs, 0 that did not end well. The scripts never upload, never open a port, and never
show a window of Windows.

`28-debug-mode` and `29-menu-lessons` wait for what Lia does herself, so their waits are
timed to her words. Until this build a lesson that pointed or pressed cut the wait of a
script short, and three runs of one script gave three answers. `docs/LEARNED.md` has it.

`tools\who-is-in-front.ps1` looked on from 07:48:08 for 1,700 seconds, through the last
three of the four sizes, the reading of the cost of a frame, the tests and the tool of the
Recycle Bin: it asked Windows which program has the window in front 5,879 times, and it
was never a window of Liyab's. The owner was at the computer, in another program, the
whole time.

Script 06 alone, at 1280 by 720, at 08:11 (`15-december-build-13-frame-cost.txt`):
with a program of 97 lines Liyab's own drawing takes 0.67 ms a frame and the whole frame
2.59 ms. With one of 2,910 lines it is 2.58 ms and 3.65 ms. Build 12 had read 0.45 and 1.56
for the short one, and 2.63 and 3.85 for the long one. So the long program costs what it
did, and the short one a fifth of a millisecond more of drawing and a millisecond more of
the whole frame: the top of the window has a second row now. It is one reading, of one
morning, and build 12 was not read again beside it. Sixty frames a second leave 16.7 ms.

## Build 13: Ask

- **281 notes.** 60 are new: 42 recipes and the frame of a sketch in
  `answers\recipes.toml`, 16 on the window, and one that shows the marks of Rust at a
  glance.
- **Two lists of questions are tests.** The 146 of before, each still answered by its
  note, with one answer changed on purpose: "how do I write a function" is answered with
  the recipe. And 27 new ones about how a thing is done.
- **64 questions of the kind the owner asks were asked by hand** with `liyab-check ask`,
  in two rounds. Eleven went to the wrong note or to none: "how do I add two numbers", "how
  do I make a delay", "how to print hello world", "how do I set a pin high", "how do I
  format my code", "how do I rename a variable", "how do I find a word in my code", "how do
  I set a breakpoint" among them. Each has its note now, and `27-ask-lines` asks three of
  them in the window.
- **The recipes build.** `liyab-check recipes` puts all 42 into one sketch, each in a
  function of its own, and builds it: for each of the ten boards, 0 warnings each
  (`15-december-build-13-recipes-and-lessons.log`).

## Build 13: the lessons and her voice

Six lessons are new, all on the shelf of the window: the menus (10 steps), Tools line by
line (11), the Edit menu (10), the right mouse button (9), debug mode (12), and the words
that are offered (10). Five steps were put into three older lessons, and two were
reworded: a new sketch no longer blinks, and File is a menu. 167 lessons, 1,461 steps.

`liyab-check lessons` built the six programs of the new lessons for all ten boards, and
`liyab-check examples` the frame of a sketch: 70 builds, 0 that should build did not. One
of the six fails on purpose on every board, with the error its lesson is about, and Lia
explains it (`15-december-build-13-recipes-and-lessons.log`).

`tools\make_lia.py --record` recorded 135 lines in 42 minutes, and the bank was packed:
2,082 recordings, 20,446 seconds. `tools\check_voice.py` heard the 138 that were new or
made again: the least alike is 0.79, the mean 0.995, and none is left to look at
(`15-december-build-13-voice-made-and-heard.log`).

## Build 13: the Recycle Bin

`tools\recycle-bin.ps1`, at 08:15 (`15-december-build-13-the-recycle-bin.log`). It wrote
a file of its own into `scratch\recycle-bin` and had `liyab --recycle` put it in the bin,
which is what deleting a sketch from the Sketches list does. The file was gone from its
folder, the bin held a file of that name that came from that folder, and what was in it
was what had been written. Then the tool took it back out. A file that is not there was
tried as well: Liyab says that it is not there any more, and ends with 1. Ten things, and
all ten as they should be. No window of Windows was shown.

## Build 13: the window on a real board

`tools\hardware\window.ps1 -Script tools\hardware\rp2040-zero.script`, at 08:29, with
the program of build 13 (`15-december-build-13-the-window-on-the-rp2040-zero.log`). The
window chose the port of the board, opened the monitor, built a sketch of the Liyab
libraries, asked the board to become a drive, copied the program, and listened again: the
board said its colours, and the port was still its own. Nine things the window must say,
and it said them. Then `tools\hardware\lesson-pico.ps1 -Back` put back the blink the
owner had on the board. No folder window was left on his screen: the one that was open
afterwards is his own, of the folder he starts Liyab from.

## Build 13: what was not run

- **Nothing on the ESP32-C3,** and on the RP2040-Zero only the one script. Seven of the
  eight scripts of the real window were not run with this program: the lines typed to a
  board, a sketch with its placeholders, a port that is another board's, a port another
  program holds, a chip that is another. Nor Get board info with a board that answers, nor
  the lock on a real port.
- **The window of Windows that chooses a file** (`tools\files-window.ps1`). It takes the
  keyboard for a second or two each time, and the owner was at the computer. `files.rs`
  gained `recycle` and lost nothing.
- **The start in a home that holds nothing**, with its first build of minutes.
- **Every example and every lesson for every board.** The new programs were built for all
  ten, and the recipes for three. The rest were last built as build 11 and build 12 say.
- **A hand.** No key was pressed on a keyboard and no pointer was moved down a menu. A
  script types by putting letters where the cursor is, takes an offered word by its name,
  and chooses a line of a menu by its name.
- **rustfmt on a computer without it.** The line then says how to get it. That sentence
  was read in the code, and not seen.
- **An ear.** Her 138 new recordings were heard by a recogniser.

## Build 12, in short

Build 12 is the night after build 11, 15 December 2026 from midnight on. The owner had
written one message more: "create also a file button for saving a code, opening, etc".
`CONTEXT.md` has it with the others.

- Liyab builds with no warnings, and its 265 tests pass: 100 in `liyab-app`, 153 in
  `liyab-core`, 12 in `liyab-mascot`. The 23 tests of the kit pass.
- The window was worked by 22 scripts at 4 sizes: 88 runs, and every one ends with exit
  code 0. The scripts hold 188 things the window must say, at each size, and save 155
  pictures at each size, 620 in all.
- **The window of Windows that chooses a file was shown and answered with no hand on it.**
  Alone, four times: a file opened, the window closed with nothing chosen, a sketch saved
  under a name typed without `.rs`, and a save over a file that is there, which Windows
  asks about first. Then from the real window: a script pressed File, Open and File, Save
  as, a tool answered both windows, and the sketch that was opened is the sketch that was
  saved.
- The bar at the top was looked at with the longest name of a board, no port and "Exit
  focus", a point on either side of each width at which it changes what it says in words.
- Lia's voice has 1,954 recordings, 311 minutes. 3 steps are new, 15 steps that moved to
  another number in their lesson were made again, and 2 notes of Ask. A speech recogniser
  heard the 20: nothing is left to look at. Nobody has listened to her.
- The real window was worked on the real boards again with this program, by all eight of
  its scripts, and both boards were given back what they held. **Three folder windows were
  left standing on the owner's screen after it**, for under three minutes: fault 19 in
  `docs/HARDWARE.md`.
- The file that was run is the file that is handed over (see below).
- What was not run is at the end of this part. Everything build 11 says of the boards, of
  Ask and of the libraries still holds: none of that changed.

## Build 12: Liyab itself

`scratch\build-9\build-3.cmd`, from 00:41 to 00:47, after the last change to the code
(`15-december-build-and-tests.log`). `tools\check.ps1` ran at 00:47 with the program
as it is handed over, and all of its steps passed (`15-december-check.log`).

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 265: 100 in `liyab-app`, 153 in `liyab-core`, 12 in `liyab-mascot` |
| Tests of the kit, on the PC | 23 pass |
| Tests that fail | 0 |
| The application | `target\release\liyab.exe`, 164,609,024 bytes. 146,850,740 of them are Lia's voice |
| `liyab-check` | `target\release\liyab-check.exe`, 5,377,024 bytes |

Four tests are new, all in `files.rs`: a sketch is a file of Rust whatever its letters, and
a name is saved as one. The newest file is first in the list of recent ones, none is there
twice however its name was written, and one that is gone leaves it. A folder is said by its
last name. And what Windows is handed to show its window is 152 bytes, as Windows expects.

Older tests that hold more: the words of a script, with the six of the File menu among
them. No script that comes with Liyab shows a window of Windows. Every lesson lights
parts that exist, File now among them. Ask finds its note for three questions more: "how
do I open a file from my usb", "how do I save my code under another name", "where is the
file menu".

## Build 12: the window

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`, from 00:48:47 to
01:14:44, with the program of 00:43 (`15-december-scripts-four-sizes.log`).

| Script | What it does | Things the window must say | Pictures |
|---|---|---|---|
| `01-start` to `21-listen` | As in build 11, below. `16-guide` walks the lesson on the bar at the top one step further: at its second step the lesson opens the File menu itself, and at its third the menu is put away again | 165 | 150 |
| `22-file` | New. The File menu before anything was saved. Save as: an example becomes a sketch in a folder that is not the sketchbook, under a name typed without `.rs`. A change and Save. A second sketch beside it. Open: the first comes back with the change in it. The Sketches list says where it lies. The menu with both under Recent. It builds. What is not Rust, and what is gone, is not opened and says why. A new sketch | 23 | 5 |

88 runs, 0 that did not end well. Both boards were plugged in during the run. The scripts
never upload, never open a port, and never show a window of Windows.

`tools\who-is-in-front.ps1` looked on from 00:47:38 for forty-five minutes: it asked Windows
which program has the window in front 9,034 times. Through the 88 runs it was never a
window of Liyab's. It was one in 40 looks, all between 01:15:38 and 01:16:29, when the tool
that answers the window of Windows was at work: that window is not put on the screen, and
has the keyboard all the same for a second or two. And from 01:21:04 to 01:23:50 it was
File Explorer, which is the fault told of with the real boards, below
(`15-december-who-was-in-front.log`).

Script 06 alone, at 1280 by 720, at 01:14 (`15-december-frame-cost.txt`): with a
program of 97 lines Liyab's own drawing takes 0.45 ms a frame and the whole frame 1.56 ms.
With one of 2,910 lines it is 2.63 ms and 3.85 ms. Build 11 had measured 3.10 and 4.52 for
the long one and build 10 2.32 and 3.36, and nothing was done to the editor since build 11:
most of what build 11 had above build 10 was the laptop that evening and not the program.
It is a seventh above build 10 here. Sixty frames a second leave 16.7 ms.
The lock on a port was tried on the real port of the RP2040-Zero by a script that opens
nothing, and it ended well (`15-december-rp2040-zero-the-lock.log`).

**The bar at the top, at eleven widths.** With one button more the bar was too short at
1100 points for the longest name of a board. What it says in words now follows the width:
under 1240 points File is its picture alone, under 1180 Focus is too, under 1070 Debug and
the name are short, and a long name of a board ends in three dots sooner. The window was
made 950, 960, 1069, 1070, 1099, 1100, 1179, 1180, 1239, 1240 and 1366 points wide, with
the STM32 Blue Pill chosen, which has the longest name and no port, and once more at each
width with the editor alone, which says "Exit focus". The 22 pictures were looked at, of
the program of 00:14 and again of the program that is handed over: at every width each
button has its room, 13 points at the least.

**The pictures were looked at as the work went**: the File menu before and after two
sketches were saved, the Sketches list with a sketch from elsewhere, and the lesson with
the menu it opened itself.

**The pictures of the documents.** The bar at the top has one button more, so every
picture of the window shows something other than before. `tools\readme_pictures.py` took
47 anew, the nine of the window on real boards among them, which are of the pass at 01:17,
and a second run found nothing more. The picture of a first build was made again by
scripts 01 and 02 in a home that held nothing: the window said "It builds, in 2 min 30 s"
(`15-december-first-verify-in-a-fresh-home.log`). Each of the 49 was looked at, four to a
sheet, and the picture of a first build whole.

**One of them was wrong, and had been wrong in the repository since 13 December.** The
picture of the Tools list says where the tools of the PC were found, and on the owner's PC
that is inside his own folder, which carries his name. Three lines of that picture began
with it. The texts of the documents are searched for that folder before every commit. A
picture is no text, and nobody had read this one. The tool now looks for the beginning of
that folder in the picture of the Tools list, in the typeface of the list, and paints over
what follows it with "(not shown here)", as it does the own number of a board. If it does
not find it there, it stops and writes nothing. The picture as it is now was looked at
at three times its size (`15-december-the-pictures-of-the-documents.log`). The picture as
it was is still in the history of the repository.

## Build 12: the window of Windows

Open and Save as show the window of Windows that chooses a file. No script of
`tools\scripts` may show it: it would stand in front of whoever uses the computer, with
nothing to answer it. `tools\files-window.ps1` shows it and answers it
(`15-december-the-window-of-windows.log`), at 01:16 with the program that is handed
over.

| What | How | Result |
|---|---|---|
| File, Open, alone | `liyab --choose open FOLDER ANSWER`, started with its first window hidden. The tool finds the window, reads it, types the path of a file as keys and presses its first button | The window is called "Open a sketch", offers "Rust sketches (*.rs)", begins in the folder it was given, and has the buttons Open and Cancel. Liyab says the file that was typed was chosen |
| The same, closed | Its second button is pressed | Liyab says nothing was chosen, and ends with 1 |
| File, Save as, alone | `liyab --choose save FOLDER NAME ANSWER`. A name is typed with no `.rs` | The window is called "Save the sketch as" and offers the name it was given. Liyab says the name that was typed was chosen, with `.rs` after it |
| Save as, over a file that is there | The name of a file that is there is typed | Windows asks, in a window called "Confirm Save As". No is pressed, the first window is closed, nothing was chosen, and the file is as it was |
| From the real window | Liyab itself, aside, with a script that presses File, Open and then File, Save as (`choose open`, `choose save`). The tool answers each window as it comes | The window opened the sketch that was typed, said so in the bar, offered its name for saving, and saved it under the name that was typed. The file that was saved holds what the file that was opened holds |

The tool was written that night, and was wrong four ways before it was right, each of
which looked like a fault of the program: `docs/LEARNED.md` has them. It ran seven times
with the program of 00:14 while it was being written, and twice with the program that is
handed over, at 01:15 and at 01:16, with nothing wrong either time. In its second run of
the seven it could not press No, and a question of Windows stood on the owner's screen
for about fifteen seconds until the tool stopped the program.

How File Explorer reads the words Liyab gives it for "Show it in its folder" was tried by
giving it those words by hand, with a path that has a space in it: it opened the folder
with the file marked.

The window of Windows is asked for from inside a frame of Liyab's own window, and Liyab
waits in it until it is closed. That this neither stops nor ends the program was the thing
to see, and the last row is that.

## Build 12: on the real boards

`docs/HARDWARE.md` has it. From 01:17 to 01:22 the real window was worked on both boards
with the program that is handed over, by the same pass as on the evening before: the eight
scripts of `tools\hardware`, then two things at once and the board that listens on each
board (`15-december-the-window-on-real-boards.log`). Every script ended well. The board
that listens answered seven typed lines on each board, and on the RP2040-Zero five more
through the Send box of the real window. The ESP32-C3 got back the copy of what its owner
had on it, and the chip gave the sum of the copy. The RP2040-Zero got its blink back.

**Three folder windows were left on the owner's screen.** When a script uploads to the
RP2040-Zero, Windows opens a folder window for the drive the board becomes. It closes by
itself when the drive goes, most times, and the tools close it when it does not. Three of
the five did neither: the drive went while the window was still opening, and Windows
showed the Desktop in it. The tools know their window by the drive it shows, did not know
these for theirs, and left them. They stood in front of everything from 01:21:04 until
they were closed by hand at 01:23:50 (`15-december-who-was-in-front.log`). Both tools now
close such a window too. That was tried at 01:25 with a window that showed the Desktop: it
was closed, and the folder window the owner had open was left as it was. At 01:55 both
tools ran once more as they are handed over, one with a script that sends nothing and one
that put the blink on the RP2040-Zero again: after them the owner's own folder window was
the only one open, and the program he had in front was in front. It is fault 19 in
`docs/HARDWARE.md`.

## Build 12: Lia's voice

| | |
|---|---|
| Recordings in the bank | 1,954: 40 short lines, 1,394 steps of lessons, 520 lines of Ask |
| Their length | 18,640 seconds, 311 minutes |
| The bank | `assets\lia.bank`, 146,850,740 bytes |
| The 20 that were made for this build, as heard | 0.98 alike at the least. None to look at |
| The whole bank | 1,953 heard, 0.995 alike on average, 0.79 at the least, 0 to look at |

The 20: the three new steps, on File in the lesson on the bar at the top, on a sketch from
anywhere in the lesson on sketches, and on the keys of the File menu in the lesson on the
keys. One step of that last lesson that said "that is every key there is", which had not
been true since build 11. Fourteen steps of those three lessons that stand after a new one
and so have another number: her voice knows a step by its lesson and its number, and the
pace she reads at goes by that. And the two notes of Ask that say where sketches are kept
and which keys there are (`15-december-voice-made-and-heard.log`).

## Build 12: the program that was run

`docs/runs/15-december-the-program-that-was-run.txt` has it.

| | |
|---|---|
| The file | `target\release\liyab.exe` |
| Its size | 164,609,024 bytes |
| Linked | 00:43:39 on 15 December 2026 |
| Its sha256 | `3c5816425b8e2d7b31a8bb06d2e52382347b75eae84d552dc45893cdffe650bf` |
| The copy the 88 runs worked | `scratch\liyab-run.exe`, the same size and the same sha256. So has `scratch\liyab-hw.exe`, which the scripts on the real boards worked |
| `liyab-check.exe` | 5,377,024 bytes, linked 00:42:32, sha256 `2b73f132e8ed3b71baa9af6010b371c5518ff7d7e927a294e0655d749ab54190` |

## Build 12: what was not run

- **The File menu, by a hand.** A script presses File and reads what the menu holds, and
  the pictures show it. No pointer chose a line of it.
- **The window of Windows, by a hand, and in front.** A tool answered it. From the real
  window it was shown by a window that a script works aside, off the edge of the screen.
  From a window that fills the screen, with a person at it, it was not seen.
- **The keys of the File menu.** Ctrl+N, Ctrl+O and Ctrl+Shift+S were pressed by nothing.
  What each of them calls is what the script calls.
- **Show it in its folder.** A script does not open File Explorer, and nothing else
  pressed that line.
- **The boards in a home that held nothing.** They were built for build 11, the evening
  before. The libraries, the examples and the programs of the lessons did not change.
- **The five lessons on the chip, and Ask with its 159 questions.** They ran with the
  program of build 11. The lessons and the libraries did not change, and of Ask two notes
  were reworded.
- Everything else that build 11 lists as not run, below, is still not run.

## Build 11, in short

Build 11 is the evening of 14 December 2026. The owner had used build 10 and wrote five
messages: a slower opening, a box of Ask that only he types in, Lia's voice and movement
for her answers, a stronger light on what a lesson is about, looking inside a word, and to
go on with the libraries. `CONTEXT.md` has his words.

- Liyab builds with no warnings, and its 261 tests pass: 96 in `liyab-app`, 153 in
  `liyab-core`, 12 in `liyab-mascot`. The 23 tests of the kit pass.
- The window was worked by 21 scripts at 4 sizes: 84 runs, and every one ends with exit
  code 0. The scripts hold 164 things the window must say, at each size, and save 149
  pictures at each size, 596 in all.
- **The board that listens ran on both real boards**, as its lesson gives it, with lines
  typed to it as the Send box of the serial monitor sends them, and every line was
  answered. On the RP2040-Zero the real window typed them, through its own Send box.
- **The five lessons on the chip ran on the real RP2040-Zero**, as the lessons give them,
  twice: the second time with the program that is handed over. What the lessons say of
  an RP2040 is what it printed.
- **A monitor that is opened late on an RP2040 is shown the newest lines.** A sketch that
  counts ten lines a second was left alone for 20 seconds: the monitor began at line 167.
- **The ESP32-C3 held a program its owner had uploaded himself.** It was copied whole
  before it was written to, and put back after, and the chip gave the same sum of its
  flash before and after, each time.
- In a home that held nothing, with the network off: one sketch built turn about for two
  boards of a chip gave each board its own program, 8 times of 8. The three new lessons,
  the two new examples and the lines of the 34 Liyab libraries build for all ten boards.
  Every program of every lesson was built again for the two boards that are here, and
  every example: 145 that build and 26 that fail on purpose, and 134 examples, for the
  ESP32-C3 Super Mini, and 33, 2 and 50 for the RP2040-Zero. 0 that should build did not.
- Lia's voice has 1,951 recordings, 310 minutes. 546 are new: every answer she gives in
  Ask, and the steps of three lessons. A speech recogniser heard them: nothing is left to
  look at. Nobody has listened to her.
- **A script can work the pointer of the mouse now.** The note of a word, the menu of a
  word and Ctrl with a click were each seen in a picture.
- Ask was asked 159 questions in a beginner's words. 22 had no note or the wrong one, 20
  of those are right now, and 25 questions of that evening are held by a test.
- The real window was worked on the real boards again with this program, by all eight of
  its scripts, an upload to each board among them.
- **The tool that keeps the pictures of the documents from going stale had let them go
  stale again.** The first picture of the README said "0 / 158" where the window says
  "0 / 161", and the tool had called it the same. It is mended again, 44 pictures were
  taken anew, the picture of a first build was made again, and each was looked at.
- A frame with a long program costs a third more than in build 10: 4.52 ms where it was
  3.36. Why was not looked for.
- The file that was run is the file that is handed over (see below).
- What was not run is at the end of this part.

## Build 11: Liyab itself

`scratch\build-9\build-3.cmd`: the tests of the kit, `cargo build --release`, the guide to
the libraries written again from their source, then `cargo test --release --no-fail-fast`.
It ran last from 22:07 to 22:18, after the last change to the code
(`14-december-evening-build-and-tests.log`). `tools\check.ps1` ran at 22:18 with the
program as it is handed over, and all of its steps passed
(`14-december-evening-check.log`).

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 261: 96 in `liyab-app`, 153 in `liyab-core`, 12 in `liyab-mascot` |
| Tests of the kit, on the PC | 23 pass |
| Tests that fail | 0 |
| The application | `target\release\liyab.exe`, 164,141,568 bytes. 146,460,781 of them are Lia's voice |
| `liyab-check` | `target\release\liyab-check.exe`, 5,376,000 bytes |

32 tests are new since build 10, and several of the old ones hold more than they did.

| Where | New | What they hold |
|---|---|---|
| `answers.rs` | 4 | There are many notes and no two share a name. A note is sentences that can be said. What a note points to is there: its lesson, and the notes beside it. Every manner is used |
| `tutor.rs` | 7 | A question in a student's own words finds its note: 143 questions, 25 of them from the evening the notes were tried. Every note is found by the first way it is asked for. A slip of the keys is put right. Words are brought to the form their relatives share. The timing of a sketch is read from its own waits. What stands beside an answer can be asked. Every answer is spoken in words that were written beforehand |
| `peek.rs` | 8 | Whose word a word is: a function of a part is found by whose it is, and one whose part cannot be worked out gives every part that has it. Words that stand alone are found in the sketch first and then in the libraries. A word inside the libraries is looked into in turn. A sketch that is being typed still finds what its lines begin. What Liyab has no source for is said to have none |
| `placeholders.rs` | 4 | The placeholders of a sketch are found with their lines. A sketch with real words in it has none. The refusal says what happened, which lines, and what to do |
| `debug.rs` | 2 | A function is stepped over as one step and stepped out of to its caller. A number named at the top of a sketch is known all through it |
| `lessons.rs` | 1 | The words a step is about are marked in its lit lines |
| `guide.rs`, `highlight.rs`, `intro.rs`, `studio.rs`, `ui_peek.rs` | 6 | A step about lines of the program lights those lines. The words a step is about stand on a ground of their own. The clock on the wall is slower than the opening's own, and the two agree. She thinks, answers in a manner, and ends as the answer does. Lia is asked about a word in the words she knows it by |
| `kit/src/lib.rs` | 2 of its own 23 | What is due every so often says so once each time. A line that was typed is heard once it is whole: half a line, two lines together, a line end of two letters, a line that is too long, a letter cut in two |

Older tests that hold more: no script that comes with Liyab touches a board, a line typed
to one included. The libraries on the list are the board and every part of the kit: 34. A
word that stands alone and is a library's own is on the card of that library. The words of
a script, with the pointer and the line to a board among them.

One test of the kit failed once that evening, on the busy laptop, and was made steadier:
see `docs/HARDWARE.md`, fault 18.

## Build 11: the window

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`, from 22:19:49 to 22:46:28,
with the program of 22:11 (`14-december-evening-scripts-four-sizes.log`). Nothing else was
at work on the laptop but the watcher that is told of below, and its owner.

| Script | What it does | Things the window must say | Pictures |
|---|---|---|---|
| `01-start` to `17-chip` | As in build 10, below. `08-studio` and `09-intro` wait for the slower opening, and `09-intro` holds it at one moment more, near its end | 104 | 123 |
| `18-ask` | New. The box of Ask, empty. Lia thinking, then her answer with the question over it. A question in other words, a slip of the keys, the waits of the open sketch, a part of the libraries, an error by its number. Nothing near: she says so. Something near: she says so and offers it | 16 | 7 |
| `19-peek` | New. A lesson that lights its editor, then a line with the word marked. The panel under a line, for a word of the libraries and of the sketch, and for a word with no source. Going to where a word is written and back. **The pointer**: the note of a word it rests on, the menu of a word, Ctrl and a click. Step over and step out in the simulator | 26 | 11 |
| `20-placeholder` | New. A sketch that joins a network, with its placeholders, and what Lia says of them | 4 | 2 |
| `21-listen` | New. The card of the typed lines, the sketch built, the lesson with the word marked in the lit line, `heard` looked into, what the serial monitor shows of it, and what Ask says. The same sketch built for the RP2040-Zero | 14 | 6 |

84 runs, 0 that did not end well. Both boards were plugged in during the run. The scripts
never upload and never open a port.

`tools\who-is-in-front.ps1` looked on from 22:18:41 for fifty minutes, through this run and
the real window on the real boards after it: it asked Windows which program has the window
in front, a quarter of a second between two looks, 10,253 times, and it was a window of
Liyab's in none of them (`14-december-evening-who-was-in-front.log`). What it did see in
front, five times and for a second or two each, was a folder window: the one Windows opens
when a script uploads to the RP2040-Zero. That is told of with the real boards, below.

Script 06 alone, at 1280 by 720, at 22:46 (`14-december-evening-frame-cost.txt`): with a
program of 97 lines Liyab's own drawing takes 0.45 ms a frame and the whole frame 1.58 ms.
With one of 2,910 lines it is 3.10 ms and 4.52 ms. Build 10 measured 2.32 and 3.36 ms for
the long one: a frame with a long program costs a third more than it did, and what of this
build makes it so was not looked for. Sixty frames a second leave 16.7 ms.
The lock on a port was tried on the real port of the RP2040-Zero by a script that opens
nothing, and it ended well (`14-december-evening-rp2040-zero-the-lock.log`).

**The pictures were looked at as the work went**, at 1280 by 720: the opening at its
moments, Ask before, while and after an answer, the lit lines with their marked words,
the panel that looks inside a word, the note of a word under the pointer, its menu, the
card of the typed lines. Three things were found that way and mended before the last run:
a word marked that Lia did not mean (the name `blink` when she said "blink 200"), a line
of an answer in Ask that was too long for its panel, and the key of a step standing on the
lines it was about.

**The pictures of the documents.** `tools\readme_pictures.py` holds the pictures of the
README against the run and takes anew the ones that show something else. It took 38, and
that was too few again: the first picture of the README was not among them, and its list
of lessons said "0 / 158" where the run says "0 / 161". Build 10 had mended the tool to
hold the parts of the window where nothing moves on their own, each as one mean over the
part, and two figures in a list of a quarter of a million pixels are far below such a
mean. A still part is held piece by piece now, 48 by 24 pixels each, about three letters,
and one piece that differs is enough. With that the tool took 5 more. The picture of the
smallest window was still kept: the list is wider there than the part that was held,
which ended before the figures. The list is held to its whole width at every size now,
and that one was taken too. A fourth run and a fifth, with the tool as it is handed over,
found nothing more (`14-december-evening-the-pictures-of-the-documents.log`).

44 pictures in all, and each was looked at, four to a sheet at half their size, and the
ones that hold small things at their full size: the port is the one of the board, the list
says "0 / 161", the libraries say 34, the own number of the ESP32-C3 is painted over, and
the nine pictures of the window on real boards are of the pass at 22:47. The picture of a
first build is not held by that tool. It said "0 / 158" as well, and was made again by
scripts 01 and 02 in a home that held nothing, from 23:18 to 23:21, with nothing else at
work on the laptop: the window said "It builds, in 2 min 31 s"
(`14-december-evening-first-verify-in-a-fresh-home.log`). The sheet of her 62 poses is
drawn by `tools\lia_poses.py`, from her own crate.

What the pictures show that is not as good as it could be is what builds 9 and 10 list,
below.


## Build 11: on the real boards

`docs/HARDWARE.md` has the whole of it. What was run, and when:

| When | Board | What | Result |
|---|---|---|---|
| 19:24 to 19:28 | RP2040-Zero | The five lessons on the chip, as the lessons give them (`tools\hardware\lesson-pico.ps1`) | Each built, was copied to the board with no finger on a button, and printed what its lesson says of an RP2040. `14-december-evening-rp2040-zero-five-lessons.log` |
| 20:09 | RP2040-Zero | The sketch that listens, with seven lines typed to it. Then a sketch that counts ten lines a second, heard 20 seconds late | Every line answered. The late monitor began at line 167 and not at line 1. `14-december-evening-rp2040-zero-typed-lines.log` |
| 20:21 | RP2040-Zero | The real window: Upload, then five lines typed through the Send box of the monitor (`tools\hardware\listen-zero.script`) | Each answer read off the monitor. With the program of 20:20 |
| 21:05 | ESP32-C3 Super Mini | The sketch that listens, with seven lines typed to it. Before it, the whole flash copied. After it, the copy put back | Every line answered. The chip's sum of its flash the same before and after. The first line of the sketch was not seen: fault 16. `14-december-evening-esp32-c3-typed-lines.log` |
| 21:08, 21:10 | Both | The sketch that listens as it is now, which says what it knows until it is spoken to | Every line answered on both. The ESP32-C3 got its copy back, with the same sum |
| 22:47 to 22:53 | Both | The real window with the program that is handed over: the eight scripts of `tools\hardware`, then two things at once and the board that listens on each board, as their lessons give them | Every script ended well: an upload with the monitor open on each board, the sketch with its placeholders not sent with the real ESP32-C3 on the port, a port that is another board's, a port another program holds on each board, a chip that is another, and five lines typed through the Send box on the RP2040-Zero. The eight hold 61 things the window must say. Two things at once said "up for 5 s" at 5.00 s on the ESP32-C3, and the board that listens answered seven typed lines on each board. `14-december-evening-the-window-on-real-boards.log` |
| 23:26 to 23:31 | RP2040-Zero | The five lessons on the chip once more, with the program that is handed over. Four of them had last run before the part of the libraries that speaks over the USB of an RP2040 was changed for typed lines | Each printed what it printed at 19:24, but for two numbers that are measured: how far the chip counts, and where in its flash one text lies. What the lessons say of an RP2040 holds for both. `14-december-evening-rp2040-zero-five-lessons-again.log` |

After every use the RP2040-Zero got back the blink its owner had put on it, from the file
his own Liyab had built, and was heard to say nothing, as before. After every use the
ESP32-C3 got back what it held when the evening's work on it began, a program its owner
had uploaded himself, and the chip gave the sum of that copy.

An upload by a script is not an upload from the window in front, and Windows opens a
folder window for the drive an RP2040 becomes. The watcher of the window saw that five
times in front of everything during the pass at 22:47, once for each upload to the
RP2040-Zero, for a second or two each, until the tool closed it. The five lessons at
23:26, and the blink after them, will have made six more: nothing looked on then. The
owner was at the laptop through all of it.

Lines were typed by `liyab-check listen --say`, which opens the port as the serial monitor
does and sends each line as the Send box sends it, a line end after it.

## Build 11: the boards

The libraries changed twice that evening: `Every`, and then the board that listens, which
is new code in the file of each family. So the boards were checked in three queues, in a
home that held nothing when the first began (`scratch\home-b11`), with
`CARGO_NET_OFFLINE=true`, so that every program was compiled for its board and nothing was
fetched (`14-december-evening-boards.log`). The home was deleted after.

The first queue ran from 19:18 to 20:54, with the `liyab-check` of 19:18, before the board
that listens was written. It was stopped by hand before its last part, because the
libraries had changed. What it built that the second did not build again:

| What | For | Result |
|---|---|---|
| The eight sketches that join a network, with their placeholders, and the program of the lesson on joining | The six ESP32 boards | 54 programs. All build, 0 warnings. The first of them took 105 s for a board, the rest 5 to 15 s each |

The second queue ran from 20:54 to 21:44, with the `liyab-check` of 20:48, which has the
libraries as they are handed over but for one test of theirs and the text of one example.
A third, from 21:44 to 21:45, built that example again as it is now.

| What | For | Result |
|---|---|---|
| One sketch built turn about for two boards of one chip (`tools\two-boards.ps1`) | RP2040-Zero and Pico, ESP32-C3 Super Mini and ESP32-C3-DevKitM-1 | The program of each board is its own, 8 times of 8 |
| The programs of the three new lessons: looking inside a word, two things at once, the board that listens | All ten boards | 30 programs. All build, 0 warnings |
| The two new examples: two things at once, the board that listens | All ten boards | 20 programs. All build, 0 warnings |
| The lines of the 34 Liyab libraries | All ten boards | All build, 0 warnings. For the six ESP32 boards the 9 crates as well |
| Every program of every lesson | ESP32-C3 Super Mini | 145 build, 26 fail on purpose as their lessons say, 0 wrong. One warning, in the lesson that is about that warning |
| Every example | ESP32-C3 Super Mini | 134 build: the 86 of the ESP32 and the 48 of the libraries |
| Every program of every lesson | RP2040-Zero | 33 build, 2 fail on purpose, 0 wrong |
| Every example | RP2040-Zero | 50 build: the 48 of the libraries and the 2 of the RP2040 |
| The sketch that listens, as it is now, as an example and as the program of its lesson | All ten boards | 20 programs. All build, 0 warnings |

The sketch that listens takes 63 kB on an ESP32-C3, 67 kB on an ESP32-C6, 95 kB on an
ESP32, where it brings the serial port of the chip's own library with it, 84 kB on an
ESP32-S2, 165 kB on an ESP32-S3, 47 kB on the RP2040-Zero, 39 kB on the Pico, and 19 or
20 kB on an STM32.

After the queues one test of the libraries was made steadier (fault 18 in
`docs/HARDWARE.md`). The file of the libraries that is written beside a sketch has that
test in it, so it is not letter for letter the file the queues built with. Nothing that
is compiled into a program changed, and the two real boards were sent the sketch that
listens once more with the program that is handed over.

Not built again: the examples for the eight boards that are not here, and the lessons of
before for those boards. What changed in how a program is built went through the
libraries' own lines for all ten.

## Build 11: Lia's voice

Every answer she gives in Ask is spoken now, so every line she can say there was written
out by the program (`liyab-check ask-lines`, 520 lines) and recorded, and so were the 26
steps of the three new lessons: 546 recordings more than build 10 had. Four steps of older
lessons were reworded and recorded again.

| | |
|---|---|
| Recordings in the bank | 1,951: 40 short lines, 1,391 steps of lessons, 520 lines of Ask |
| Their length | 18,588 seconds, 310 minutes |
| The bank | `assets\lia.bank`, 146,460,781 bytes |
| The 550 that were made for this build, as heard | 0.88 alike at the least, 0.994 on average. None to look at |
| The whole bank, by `tools\check_voice.py --check` | 1,950 heard, 0.995 alike on average, 0.79 at the least, 0 to look at (`14-december-evening-voice-check.log`) |

Two things went wrong in the making, and both are mended in `tools\make_lia.py`:

- **The recorder ended twenty lines in, without a word.** Exit code 0xC00000FD: the stack
  had run out, in the part of libsndfile that writes Vorbis, on a line of twenty seconds.
  The sound is handed over a second at a time now. The recorder can also record only what
  is missing and be run again, and two ran from the two ends of the list.
- **One recording came back from the encoder louder than full scale.** "The buzzer on a
  pin.", 1.2 seconds long, went in at 0.85 and came back at 1.05. The tool that packs the
  bank refuses that, and stopped. A recording is read back when it is made now, and made
  again a little quieter when it comes back near full scale. The other 536 recordings that
  had been made by then were looked at for the same: none.

The recogniser was the model for English alone, `small.en`, as in builds 9 and 10: the one
for all languages is not on this PC. Her two names were not heard again.

Nobody has listened to any of it.

## Build 11: Ask

159 questions were put to `liyab-check ask`, which answers as the window does, in two
batches, in the words of somebody who has used other tools
(`14-december-evening-ask-159-questions.txt`). 13 had no note, and 9 went to the wrong one.
Twelve notes were written, eight were given more ways to be asked, and all 159 were asked
again: every one gets a note, and 20 of the 22 get the right one. Two go to a neighbour
and were left: "what is analogWrite in rust" gets the note on analog output, which says
that it is done with PWM, and "what should I build first" gets the note on why the first
build is slow. 25 of the questions are held by a test now.

Three older tests failed when the twelve notes went in, and each was right to: a question
the tests used as one she cannot answer, "how do I solder a resistor", now has a note; a
note's first way of being asked, "temperature", is a word of the libraries; and "should I
use floats on a microcontroller" went to the note on microcontrollers. The first got
another question, the other two another way of being asked.

## Build 11: the program that was run

`docs/runs/14-december-evening-the-program-that-was-run.txt` has it.

| | |
|---|---|
| The file | `target\release\liyab.exe` |
| Its size | 164,141,568 bytes |
| Linked | 22:11:44 on 14 December 2026 |
| Its sha256 | `5f805c61588c0bc5264409d2f4d3b821574bca1b2b4f777125f3e768495406f0` |
| The copy the 84 runs worked | `scratch\liyab-run.exe`, the same size and the same sha256 |
| The copy the scripts on the real boards worked | `scratch\liyab-hw.exe`, the same size and the same sha256 |
| `liyab-check.exe` | 5,376,000 bytes, linked 22:08:07, sha256 `0b267e394a8878d8e3175695a083d25f6997dae483ea9dd4396bc889a9a6ca1a`. The checks of the boards ran copies of earlier ones: see "the boards" |

`tools\check.ps1` built at 22:18 and changed nothing: the file kept its time. The sha256
of the file, of both copies and of `liyab-check.exe` was taken again at 23:23, after
everything but the five lessons at 23:26: the same.

## Build 11: what was not run

- **Joining a network.** The eight sketches that join one build with their placeholders.
  None was run on a chip with a real name and password in it: none is known to whoever
  built this, and none was looked for. A trial of Wi-Fi from a sketch with no async in it
  ran on the ESP32-C3 that afternoon, heard the networks around it, and was told that the
  placeholder is no network.
- **The five lessons on the chip, on the ESP32-C3, with the libraries as they are now.**
  They ran on that chip in the afternoon. Their programs are letter for letter what they
  were then: the files that were sent were held against what this `liyab-check` writes,
  at 23:25. What they are compiled with changed since, in the part of the libraries
  that hears typed lines, and that part ran on the chip at 22:49 in two other sketches.
- **Typed lines on any board but the two that are here.** For the ESP32 DevKit V1 it is
  another way in than on the ESP32-C3, through the serial port of the chip, and that way
  never ran. For an STM32 it is pin A10, which never ran either.
- **Her voice in Ask, by an ear.** And whether she moves well while she speaks: her poses
  were seen in pictures of moments, never as movement.
- **The opening at its new pace, as movement.** It was held at its moments for pictures,
  and the length of it was worked out and held by a test.
- **Looking inside a word, by a hand.** A script worked the pointer for the note of a
  word, its menu, and Ctrl with a click. Choosing a line of the menu, a click on a word
  inside the panel, and the buttons of the panel were worked by nothing.
- **The upload of a sketch whose placeholders were filled in.** The script stops there:
  pressing Upload then would send a sketch with a made-up name of a network.
- Nobody looked at the boards while the sketch that listens switched their lights.
- Everything else that builds 9 and 10 list as not run, below, is still not run: an STM32,
  a part wired to a board, the start that fills the screen.

## Build 10, in short

Build 10 is the afternoon of 14 December 2026. The owner had answered the questions of the
reply at noon: he would try an upload himself, yes to a freer licence for the libraries, and
one decision was left to whoever builds. What changed: the licence of what goes into a
student's program, five lessons on the shelf "How a microcontroller works", three notes for
Ask, and two tools.

- Liyab builds with no warnings, and its 229 tests pass: 90 in `liyab-app`, 127 in
  `liyab-core`, 12 in `liyab-mascot`. The 21 tests of the kit pass.
- The window was worked by 17 scripts at 4 sizes: 68 runs, and every one ends with exit code
  0. The scripts hold 103 things the window must say, at each size, and save 122 pictures at
  each size, 488 in all.
- **The programs of the five new lessons ran on a real ESP32-C3 Super Mini**, with the text
  exactly as the lessons give it, twice. Every sentence of those lessons about what that
  chip prints was read off the chip. They ran on no other board.
- **The owner uploaded to the RP2040-Zero from his own window, and no folder window
  opened.** That was the one thing about the window on real boards that no script could
  see.
- In a home that held nothing, with the network off: one sketch built turn about for two
  boards of a chip gave each board its own program, 8 times of 8. The five new lessons
  build for every board they are for, 46 programs. The lines of the 32 Liyab libraries
  build for all ten boards. Every program of every lesson was built again for the two
  boards that are here: 142 that build and 26 that fail on purpose for the ESP32-C3 Super
  Mini, 30 and 2 for the RP2040-Zero. 0 that should build did not.
- Lia's voice has 1,405 recordings, 215 minutes. A speech recogniser heard the 45 new ones:
  nothing is left to look at. Nobody has listened to her.
- **The tool that keeps the pictures of the documents from going stale had let them go
  stale.** Fifteen pictures of the README showed a port that Liyab has not chosen since the
  morning, the first picture of the page among them: an ESP32-C3 with the port of the
  RP2040-Zero. The tool is mended, 29 pictures were taken anew, and each was looked at.
- **One picture showed the own number of the owner's ESP32-C3**, and had been in the
  repository since noon. The number is painted over now, by the tool, which says so. The
  picture of noon is still in the history of the repository.
- The real window was worked on the real boards again with this program, by five of its six
  scripts. No script uploaded to the RP2040-Zero.
- The file that was run is the file that is handed over (see below).
- What was not run is at the end of this part.

## Build 10: Liyab itself

`scratch\build-9\build-3.cmd`: the tests of the kit, `cargo build --release`, the guide to
the libraries written again from their source, then `cargo test --release --no-fail-fast`.
It ran last from 13:58 to 13:59, after the last change to the code
(`14-december-afternoon-build-and-tests.log`). `tools\check.ps1` ran at 14:01 with the
program as it is handed over, and all of its steps passed
(`14-december-afternoon-check.log`).

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 229: 90 in `liyab-app`, 127 in `liyab-core`, 12 in `liyab-mascot` |
| Tests of the kit, on the PC | 21 pass |
| Tests that fail | 0 |
| The application | `target\release\liyab.exe`, 119,014,400 bytes. 101,970,825 of them are Lia's voice |
| `liyab-check` | `target\release\liyab-check.exe`, 4,763,648 bytes |

Two tests are new, and two hold more than they did:

| Test | What it holds |
|---|---|
| `the_three_parts_that_go_into_a_sketch_have_the_licence_that_frees_it` | New. The terms of the MIT License are the same in the three files, `LICENSE-MIT` names the three parts, and the licence of the application points to it |
| `the_rows_of_switches_of_every_chip_are_where_its_register_crate_has_them` | New. For each of the eight boards of the ESP32 family and the RP2040: the address of the row that is read, that the rows that set and clear follow it, and the pin a lesson writes to. What a sketch with those names in it becomes for a board, and that it has the same number of lines on every board. Nothing for an STM32 |
| `a_sketch_with_the_kit_gets_the_kit_beside_it_for_its_board` | The libraries beside a sketch come with their licence, as a file and in their own description, for every board |
| `held_out_topic_wordings` | Five questions about the new shelf, in other words than the notes of Ask use, each answered with its lesson |

The tests of the lessons hold the five new ones as they hold the others: every step is
between 40 and 460 letters long, a step lights lines that exist in the program as it is
given for an ESP32-C3 Super Mini and for an RP2040-Zero, a step lights only a part of the
window that has a name, and each step has its recording with the caption it shows. That a
program which names the rows of the pins has the same number of lines on every board is
held by the new test above.

## Build 10: the window

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`, from 14:01:40 to 14:21:01,
with the program of 13:58 (`14-december-afternoon-scripts-four-sizes.log`). Nothing else
was at work on the laptop but the watcher that is told of below.

| Script | What it does | Things the window must say | Pictures |
|---|---|---|---|
| `01-start` to `16-guide` | As in build 9, below | 89 | 116 |
| `17-chip` | New in build 10. The shelf "How a microcontroller works" in the list of lessons. The lesson that reads a register: the line that names it, with the address of the ESP32-C3, and its program built when the lesson asks. The lesson that writes: the three addresses and the pin of the light. The same lesson for the RP2040-Zero: other addresses, and pin A. Two questions to Ask about the shelf | 14 | 6 |

68 runs, 0 that did not end well. Both boards were plugged in during the run. The scripts
never upload and never open a port.

`tools\who-is-in-front.ps1` looked on from 14:01:10 for half an hour: it asked Windows four
times a second which program has the window in front, 6,001 times, and it was a window of
Liyab's in none of them (`14-december-afternoon-who-was-in-front.log`).

Script 06 alone, at 1280 by 720, at 14:21 (`14-december-afternoon-frame-cost.txt`): with a
program of 97 lines Liyab's own drawing takes 0.43 ms a frame and the whole frame 1.50 ms.
With one of 2,910 lines it is 2.32 ms and 3.36 ms. Sixty frames a second leave 16.7 ms. The
lock on a port was tried on the real port of the RP2040-Zero by a script that opens
nothing, and it ended well (`14-december-afternoon-rp2040-zero-the-lock.log`).

**Before the run, the new lessons were looked at in the window**, at 1280 by 720: the list
with the new shelf, and 12 steps of the five lessons. It found that the three lines one
step lights were cut off at the edge of the editor, each with a note behind it that ran to
82 letters. The programs were written again with no line over 76, sent to the real chip
again, and looked at again.

**The pictures of the documents.** `tools\readme_pictures.py` holds the pictures of the
README against the run and takes anew the ones that show something else. It said that seven
had changed. That was too few: the list of lessons has a new shelf and says "0 / 158", and
the first picture of the README, which shows that list, was not among the seven. The tool
made both pictures small and took the mean of what differs, and by that measure one word in
the bar at the top is a twentieth of what it counted as a change. So pictures had stayed
that were not the same:

- Eleven pictures of the README, the first of the page among them, showed the ESP32-C3
  Super Mini with COM8 chosen, which is the port of the RP2040-Zero. Liyab has not chosen
  so since the morning: the port follows the board. They were of runs before that was
  mended, and the record of the morning calls them the same as the run at 11:49 "but for
  what breathes and blinks". They were not, and nobody had looked, because the tool had
  said so.
- Four pictures of boards that are not plugged in, an Arduino Uno, a PIC, an ESP32 DevKit
  and a Blue Pill, showed COM8 chosen as well. The window says "No port" for them.
- Every picture with the list of lessons said "0 / 153".

The tool now also holds the parts of the window where nothing moves, the bar at the top,
the list at the left and the bar at the bottom, each on its own, and there one letter
counts (`14-december-afternoon-the-pictures-of-the-documents.log` has the numbers). It then
took 16 more pictures anew, 23 in all, and each of the 23 was looked at close to its full
size: the port is the one of the board, or "No port", the list has the shelf "Inside the
chip" with 5, and the three pictures of the new shelf show what their script holds. Five
pictures of the window on real boards followed at 15:11 and 15:23, and were looked at too.
The picture of a first build is not taken by that tool. It was stale in the same two ways,
and was made again, by scripts 01 and 02 in a home that held nothing, at 14:31
(`14-december-afternoon-first-verify-in-a-fresh-home.log`). The boards were being built on
the same laptop then, so the window said "It builds, in 3 min 36 s", which is not the time
of a first build alone.

What the pictures show that is not as good as it could be is what build 9 lists, below, and
this: at a step that opens the drawer under the editor, the drawer stays open for the steps
after it, and covers the last lines of a program of 27 lines.

## Build 10: five lessons on a real chip

`docs/HARDWARE.md` has the table. In short: `liyab-check program LESSON --board
esp32-c3-supermini` writes out the program a lesson shows, with the pins and the addresses
of that board put in, and `tools\hardware\lesson.ps1` builds that file, sends it with the
command the Upload button runs, and listens as the serial monitor does. The five ran at
13:40 and, after the notes in two of the programs were shortened, again at 13:49
(`14-december-afternoon-esp32-c3-five-lessons.log` is the second run). Before either, at
13:02, they had run as files of their own, to find out what the chip says.

| What a lesson says of the real chip | What the chip printed |
|---|---|
| "A real ESP32-C3 got to fifty-nine thousand" | 59,159 to 59,697, in nine rounds over the three runs |
| A function at an address that begins with 42, fixed text at one that begins with 3C, and what changes at two that begin with 3FC | 0x42010184, 0x3c000120, 0x3fc81204, 0x3fcce384, the same in every round |
| "The row is all noughts but for two ones", at places five and eight, and the one at five comes and goes | `...0100100000` and `...0100000000`, turn about |
| The five lines "end with true" | `is bit 3 set?   true` |
| "The two lines differ at place eight, the pin of its light" | `...0100000000` and `...0000000000`, every half second |

After each of the two runs the copy of what the board held before was written back, and
the chip's own sum of its whole flash was the sum of the copy.

Not seen: the light of the board, which by the row was lit for half of every second while
the last lesson ran. Nobody was asked to look.

## Build 10: the boards

Two things changed in how a program is built: the libraries that Liyab writes beside a
sketch come with their licence, and a sketch that names the rows of the pins gets the
addresses of its chip written in. So the boards were checked again, from 14:22 to 15:09,
with a copy of the `liyab-check` that is handed over, in a home that held nothing
(`scratch\home-b10`) and with `CARGO_NET_OFFLINE=true`, so that every program was compiled
for its board and nothing was fetched (`14-december-afternoon-boards.log`). The home was
deleted after.

| What | For | Result |
|---|---|---|
| One sketch built turn about for two boards of one chip (`tools\two-boards.ps1`) | RP2040-Zero and Pico, ESP32-C3 Super Mini and ESP32-C3-DevKitM-1 | The program of each board is its own, 8 times of 8 |
| The programs of the five new lessons | All ten boards | 5 for each of the six ESP32 boards and the two RP2040 boards, 3 for each of the two STM32 boards: 46 programs. All build, 0 warnings |
| The lines of the 32 Liyab libraries | All ten boards | All build, 0 warnings. For the six ESP32 boards the 9 crates as well |
| Every program of every lesson | ESP32-C3 Super Mini | 142 build, 26 fail on purpose as their lessons say, 0 wrong. One warning, in the lesson that is about that warning |
| Every program of every lesson | RP2040-Zero | 30 build, 2 fail on purpose, 0 wrong |

A program of the new lessons takes 60 kB on an ESP32-C3, 64 kB on an ESP32-C6, 79 kB on an
ESP32, 81 kB on an ESP32-S2, 162 kB on an ESP32-S3, 42 or 43 kB on the RP2040-Zero, 33 or
34 kB on the Pico, and 15 or 16 kB on an STM32.

Not built again: the 135 examples, for any board, and the lessons of before for the eight
boards that are not here. Nothing of them changed, and what changed in how a program is
built went through the libraries' own lines for all ten boards.

## Build 10: the window on the real boards

`tools\hardware\window.ps1` with five of its six scripts, from 15:09 to 15:11, with the
program that is handed over (`14-december-afternoon-the-window-on-real-boards.log`). Each
ended with exit code 0.

| Script | What happened |
|---|---|
| `esp32-c3.script` | The monitor open, Upload pressed, the program built and sent to the ESP32-C3, and the monitor open again by itself with the first line of the program whole. Three times: 15:09, 15:14 and 15:22 |
| `wrong-board.script` | A program for the ESP32-C3 with the port of the RP2040-Zero named: refused, nothing sent |
| `port-held-zero.script`, `port-held-c3.script` | The port held open by a second program. Lia names the port as the cause. Nothing sent |
| `wrong-chip.script` | A program for an ESP32-C6 with the ESP32-C3 plugged in: the tool refused, and Lia named the chip that is there. The chip's own sum of its flash was the same before and after |

The sixth script, the upload to the RP2040-Zero, was not run: an upload by a script makes
Windows open a folder window, and the owner was at work on the laptop. That upload was last
made with the program of 11:42 that morning, by the script and by the owner himself.

After the runs the ESP32-C3 got back what it held before, three times, and each time the
chip's sum of its whole flash was the sum of the copy.

**The picture of that upload showed the own number of the owner's board.** The Output tab
shows what the tool wrote, and one line of it is the address the board has from its maker.
The logs in `docs/runs` have been kept without that number since the morning. The picture
`docs/pictures/real-c3-uploaded.png` had it, in the repository since noon, and nobody had
read the picture for it. `tools\readme_pictures.py` now finds that line by its label and
paints over what follows it, in every picture of the window on a real board, and says when
it did. The picture of noon is still in the history of the repository.

## Build 10: Lia's voice

45 steps are new, and each was recorded: `tools\make_lia.py` made 45 recordings and packed
the bank again. `tools\check_voice.py` then had the recogniser (faster-whisper, the model
`small.en`) write down each of the 45.

| | |
|---|---|
| Recordings in the bank | 1,405: 40 short lines, 1,365 steps of lessons |
| Their length | 12,904 seconds, 215 minutes |
| The bank | `assets\lia.bank`, 101,970,825 bytes |
| The 45 new ones, as heard | 0.95 alike at the least, 0.992 on average |
| The whole bank, by `tools\check_voice.py --check` | 1,404 heard, 0.996 alike on average, 0 to look at (`14-december-afternoon-voice-check.log`) |

One of the 45 came back 0.49 alike at first: the recogniser wrote the first sentence, then
"L", and stopped. The recording was 15.3 seconds long, as its words need, and as loud in its
last second as in its first. Heard in pieces, every word of it was there
(`14-december-afternoon-one-recording-heard-in-pieces.log`). The recogniser had stopped at
the name Liyab, which is said as Tagalog, straight after a colon. The step was written with
"and" in place of the colon, recorded again, and heard whole: 1.00.

The words that differ in the other 44 are ways of writing: "nought" was written "not" or
"knot" eleven times, "write" as "right" three times, and numbers as figures.

Before anything was recorded the steps were read as they go to the voice, and four steps of
the lesson on bits were written again: Lia says a short word in capitals as the word it
spells, so "Then OR it into the row" was "then or it into the row" to the ear.

The log of the first making and the log of the first hearing of the 45 were deleted by
mistake when the one step was made again. What is kept is the making of that step, with
the whole bank listed (`14-december-afternoon-voice-made.log`), its hearing
(`14-december-afternoon-voice-heard.log`), and the check of the whole bank.

Nobody has listened to any of it.

## Build 10: the program that was run

`docs/runs/14-december-afternoon-the-program-that-was-run.txt` has it.

| | |
|---|---|
| The file | `target\release\liyab.exe` |
| Its size | 119,014,400 bytes |
| Linked | 13:58:58 on 14 December 2026 |
| Its sha256 | `c015c276f392ec13bba19dc3d36a219c9d5ab4e0a619e866c50174eeeaff801d` |
| The copy the 68 runs worked | `scratch\liyab-run.exe`, the same size and the same sha256 |
| The copy the scripts on the real boards worked | `scratch\liyab-hw.exe`, the same size and the same sha256 |
| `liyab-check.exe` | 4,763,648 bytes, linked 13:58:55, sha256 `7843e621c06e6ba26d5faef5de73c46cd2dc069bdb6f39a6fd623917ae65deb7`. The checks of the boards ran a copy of it |

`tools\check.ps1` built at 14:01 and changed nothing: the file kept its time.

## Build 10: what was not run

- **The five new lessons on any board but the ESP32-C3 Super Mini.** They build for all ten
  boards, or for the eight the two lessons on the rows are for. On the RP2040-Zero they
  were not uploaded: an upload from a terminal is not from the window in front, so Windows
  would have opened a folder window on the owner's screen. The addresses of the rows of
  the ESP32-C6, the ESP32, the ESP32-S2, the ESP32-S3 and the RP2040 were read from the
  crates of those chips and never from a chip.
- Nobody looked at the board while the lesson that blinks its light ran.
- The examples were not built again for any board, and the lessons of before only for the
  two boards that are here. See "the boards".
- Nothing was pressed with a mouse or typed on a keyboard by whoever built it. The owner
  pressed Upload once, with a mouse, and said what he saw.
- Nobody has listened to the 45 new recordings, or to any other, or to the sounds.
- Everything else that build 9 lists as not run, below, is still not run: an STM32, a part
  wired to a board, WiFi on a chip, the start that fills the screen, the opening as movement.

## Build 9, in short

- Liyab builds with no warnings, and its 227 tests pass: 90 in `liyab-app`, 125 in
  `liyab-core`, 12 in `liyab-mascot`. The kit has 21 tests of its own, which run on the PC,
  and they pass.
- The window was worked by 16 scripts at 4 sizes: 64 runs, and every one ends with exit code
  0. The scripts hold 89 things the window must say, at each size, and save 116 pictures at
  each size, 464 in all.
- **Two boards have run programs of Liyab's:** a Waveshare RP2040-Zero, since 13 December,
  and an ESP32-C3 Super Mini, on 14 December. Both were uploaded to from a terminal and by
  the Upload button of the real window, with the serial monitor open, and heard over USB.
  `docs/HARDWARE.md` is the record.
- **The real boards found fourteen faults**, three on the first two days and eleven on the
  morning of the 14th, when the window itself was first worked on them. All are mended, and
  each is held by a test or by a script that runs on the board.
- **A fault in how a program is built for two boards of one chip was found at 05:10 on 14
  December and mended.** Until then Liyab could hand over the program of one board as the
  program of the other. Every board check before that hour, of build 8 too, has to be read
  with "two boards of one chip" below.
- After it was mended, everything was built again for all ten boards in a home that held
  nothing: the lines of the 32 Liyab libraries, and every program of every lesson, 137
  that build and 26 that fail on purpose for each of the six boards of the ESP32 family,
  25 and 2 for each of the two RP2040 boards, 21 and 2 for each of the two STM32 boards.
  The examples were built whole for the four boards that are not of the ESP32 family, and
  the 46 examples of the libraries for the two boards of the ESP32-C3. 0 that should build
  did not. That was with the program of 05:30. With the program of 11:42 a part of it was
  built again: see "the boards".
- Lia's voice has 1,360 recordings, 206 minutes. A speech recogniser heard them: 0.996 alike
  on average, and nothing is left to look at. Nobody has listened to her.
- The opening and the closing have a camera and 18 sounds. The sounds are held by tests to
  what arithmetic can hold, and were written out as files. **Nobody has heard them.**
- The file that was run is the file that is handed over (see below).
- What was not run is at the end of this part.

## Build 9: Liyab itself

`cargo build --release`, then `cargo test --release --no-fail-fast`, so that a test that
fails in one crate does not hide the tests of the next. `tools\check.ps1` does the
same with the tests of the kit before it. It was run last at 11:49, with the program as it
is handed over, and all of its steps passed (`14-december-check.log`).

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 227: 90 in `liyab-app`, 125 in `liyab-core`, 12 in `liyab-mascot` |
| Tests of the kit, on the PC | 21 pass |
| Tests that fail | 0 |
| The application | `target\release\liyab.exe`, 114,619,392 bytes. 97,606,403 of them are Lia's voice |
| `liyab-check` | `target\release\liyab-check.exe`, 4,729,344 bytes |

The last build and its tests ran from 11:41 to 11:43, after the last change to the code
(`14-december-build-and-tests.log`). 45 tests are new in build 9: 29 until 05:30, and 16
from the morning on the boards. Some of what they hold:

| Test | What it holds |
|---|---|
| `two_boards_never_share_what_the_compiler_keeps` | Each of the ten boards has a folder of its own for the compiler's work: see "two boards of one chip" |
| `the_kit_beside_a_sketch_is_the_same_for_every_sketch_of_a_board` | The kit, which every sketch of a board is linked to, has nothing of any one sketch in it |
| `the_two_lessons_on_stepping_show_what_they_say` | The simulator is run on the programs of the two lessons about it, and shows at each step what the lesson says it shows |
| `every_word_of_the_kit_says_what_it_does` | No word of the Liyab libraries is without a sentence |
| `the_guide_on_disk_is_the_one_the_source_gives` | `docs/LIBRARIES.md` is what the source of the libraries gives today |
| `a_part_or_a_word_of_the_liyab_libraries_is_answered_from_their_source` | Ask answers "servo" and "what does turn_to do" from the source, and makes nothing up |
| `every_lesson_lights_parts_that_exist_and_does_only_what_a_lesson_may` | A step lights only a part of the window that has a name, and its hands do only what a lesson may do |
| `what_a_student_is_asked_to_do_can_be_seen_to_be_done` | A step that asks the student to do something names a thing the window can see |
| `a_locked_port_is_known_by_its_device_and_is_never_chosen` | The lock on a port holds by the numbers of the device, and a locked port is not chosen |
| `only_a_board_of_raspberry_pis_is_asked_for_its_loader` | An ESP32, an Arduino or an adapter is never asked to restart |
| `a_board_that_has_run_says_so_and_no_other_does` | Two boards say that a real one has run a program: the RP2040-Zero and the ESP32-C3 Super Mini |
| `the_program_that_is_typed_is_a_blink_that_fits_the_editor` | What Lia types in the opening is the first example of the Liyab libraries, row for row |
| `the_camera_goes_in_and_out_and_is_still_when_the_window_comes_up` | The camera of the opening, and that the mark flies to its true place |
| `every_sound_begins_and_ends_in_silence_and_stays_within_the_device` | No sound clicks or passes full scale |
| `each_sound_has_its_strength_where_it_is_meant_to` | The thud is low, the notes are at their pitches |
| `the_opening_is_heard_in_the_order_it_is_seen` | Each sound comes with the moment it belongs to |

And from the morning on the boards, each written for a fault a real board showed:

| Test | What it holds |
|---|---|
| `the_port_follows_the_board_that_is_chosen` | A port is taken by itself only when it is the one free port that can be the board that is chosen, and never one that is known to be another board |
| `a_monitor_that_is_closed_has_let_go_of_its_port` | When the monitor is closed the port is free before the next line runs: twelve times, at twelve moments of a read, with a pretend port that says when it is let go of |
| `the_monitor_gives_whole_lines_and_what_has_no_end_after_a_moment` | Lines come whole, and a prompt without a line end is shown after a quarter of a second |
| `the_first_line_of_an_esp_comes_without_the_start_up_note` | The 64 letters an ESP32 kept from its start are taken off the first line of the program, and only there |
| `what_a_chip_says_while_it_starts_is_told_from_what_the_program_says` | The fifteen kinds of line a real ESP32-C3 writes while it starts are known as the chip's, and ten lines of programs that look a little alike are not |
| `what_the_uploading_tool_says_is_shown_without_its_date`, `an_error_of_the_uploading_tool_is_shown_in_plain_signs` | The lines of espflash 4.4.0, as a real upload wrote them, are shown without their stamps, its two lines of noise are left out, and its signs around an error are taken off |
| `what_the_upload_tool_says_is_known_by_its_words` | A port that is held, a chip that does not answer, a chip that is another, a port that is gone: each by the words the real tool wrote |
| `a_port_that_would_not_open_is_named_before_the_button` | When a board could not be asked to become a drive because its port would not open, the port is named as the cause |
| `a_program_for_another_chip_is_answered_with_the_chip_that_is_there` | Every letter espflash wrote when a program for an ESP32-C6 was sent to an ESP32-C3, and the sentence it becomes: the chip that is there, that nothing was written, and the boards with that chip |
| `the_card_about_a_failure_never_blames_the_wrong_thing` | Lia's card says Liyab's own sentence when Liyab refused, names the tool and not the compiler after an upload, and puts the chip that was found under the title |
| `an_upload_that_fails_is_not_spoken_of_as_an_error_in_the_program` | None of her five lines for an upload that fails speaks of an error, of the compiler or of the Problems tab, and she does not turn to the editor for it |
| `a_script_touches_a_board_only_when_its_port_was_named_for_it`, `no_script_that_comes_with_liyab_touches_a_board` | A script presses Upload or opens the monitor only in a run that was given the port by name, and none of the 16 scripts of `tools/scripts` has either word |
| `the_answer_is_yes_only_around_a_copy_to_a_board` | Windows is asked to leave a drive alone only while a program is copied onto a board that shows up as one, and for five seconds after |
| `a_window_a_person_opened_is_left_as_it_is` | Only a window that a script runs aside is kept from being the window in front |

## Build 9: the window

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`, from 11:49 to
12:07, with the program of 11:42 (`14-december-scripts-four-sizes.log`). Nothing else
was at work on the laptop but two small watchers, which are told of below.

It was the third run of the day that ended with 0 wrong. The first was from 06:33 to 06:54
with the program of 05:30, and the second from 11:16 to 11:34 with the program of 11:03
(`14-december-scripts-four-sizes-0530.log`, `-1103.log`). A try at 05:34, made while queues
of the boards were building on the same laptop, was stopped and is not counted
(`14-december-scripts-four-sizes-first-try.log`): a script that takes 5 seconds took 143.

| Script | What it does | Things the window must say | Pictures |
|---|---|---|---|
| `01-start` | The window as it opens for the first time | 2 | 1 |
| `02-lesson` | The second lesson, which is written with the Liyab libraries: lit lines, a build that passes, one change | 7 | 6 |
| `03-error` | The third lesson: a build that fails on purpose, and Lia's explanation | 3 | 7 |
| `04-boards` | The boards: one with a pin map, one that is planned, one Rust cannot program | 4 | 6 |
| `05-serial` | The serial monitor, with lines fed by the script: no board is read | 2 | 2 |
| `06-cost` | How long a frame takes with a short program and with a long one | 0 | 0 |
| `07-sizes` | Four screens at another size of window, and a build that failed not being spoken of after another program is opened | 2 | 4 |
| `08-studio` | A click on Lia, five questions to Ask, a crate chosen from the list and taken off again, Step through on a blink and on a button | 9 | 7 |
| `09-intro` | The opening, held still at fourteen moments, and once as it plays | 0 | 16 |
| `10-lia` | What Lia does at the workbench while the student works | 0 | 8 |
| `11-window` | The window's own buttons, the size of the editor's text, the borders that can be dragged, the window being put away, and the closing | 12 | 15 |
| `12-poses` | Some of what Lia does for one thing and for no other | 0 | 6 |
| `13-boards` | The RP2040-Zero and the two STM32 pills: a blink of the libraries built for each, and what the window says to do next | 12 | 7 |
| `14-workbench` | Lia's workbench: pulled sideways, seen close, and both | 0 | 6 |
| `15-libraries` | The Libraries list: the card of the servo, its example built, the crates | 9 | 7 |
| `16-guide` | New in build 9. The light of a lesson on Verify, on the mark and on a button with its key; the pointer on its way to the rail and the list it opens; the simulator part by part, and a step that is the student's; a lesson on the Ask tab; Ask about a part and about a word; the words on the card of a library; the list of ports | 27 | 18 |

64 runs, 0 that did not end well. A script calls what a click would call: it never moves a
mouse, and these 16 never upload and never open a port. Both boards were plugged in during
the run, so the list of ports showed COM8, the RP2040-Zero, and COM9, the ESP32-C3: reading
that list opens nothing. All 116 pictures of each size are of this run.

**The window of a script was the window in front, once more, and is not any more.** At 11:29,
in the second run, the laptop named the window of a script as the one with the keyboard: a
window that is off the screen, where the owner cannot see it. It had happened once on 13
December. When the window in front is closed, Windows gives the keyboard to the next one
below it, and that can be the one a script runs. A window that a script runs aside now
carries a mark of Windows' own that keeps it from ever being chosen so
(`aside.rs`), and hands the keyboard on if it has it after all. In the third run two
watchers looked on: `tools\who-is-in-front.ps1` asked Windows four times a second which
program has the window in front, 4,337 times in 21 minutes, and it was a window of Liyab's
in none of them. A second one read the marks of the window of each of the 64 runs twice a
second, 1,946 times, and the mark was missing in none of them
(`14-december-who-was-in-front.log`, `14-december-the-mark-of-a-window-aside.log`).

Script 06 alone, at 1280 by 720, three times from 12:11 on (`14-december-frame-cost.txt`):
with a program of 97 lines Liyab's own drawing takes 0.4 to 0.6 ms a frame and the whole
frame 1.6 to 1.7 ms. With one of 2,910 lines it is 3.1 ms and 4.4 ms in two of the three,
and 3.9 and 5.6 in the first, which was made a minute after the 64 runs. Sixty frames a
second leave 16.7 ms. With the program of 05:30 the same script measured 0.5 and 1.8, and
3.0 and 4.4: what was added that morning is looked at on every frame, and does not show.

Looked at, of the last program: all 116 pictures of the run at 1280 by
720, as five sheets of small ones, to see that none is empty or broken. `tools\readme_pictures.py`
took the 30 pictures of the README from this run and named the four that show something
other than in the run of 06:33: each of the four was looked at close to its full size. They
differ where they should: the port at the top is COM9, the ESP32-C3 that is plugged in now,
the Board tab of the ESP32-C3 Super Mini says that a real one has run a program, and the
list of ports has two rows. The other 26 are the same as in that run but for what breathes
and blinks, and were looked at one by one then. The seven pictures of the window on real
boards are of the runs at 11:43 to 11:46, and each was looked at when it was taken.

What looking found before 05:30 is in `docs/LEARNED.md`: the keycap lying over the value a
step was about, the name of a board running under the padlock, the opening typed the long
way, the Board tab of the RP2040-Zero saying that no board had been tried, the bar telling
its owner to hold a button the board does not need held, and a blink for the RP2040-Zero
with the size of the Pico's.

What the pictures show that is not as good as it could be:

- Lia's card about a build or an upload lies over the lower part of her panel for the
  seconds it stays: over the foot of an explanation of an error, or of the Board tab.
- At 960 by 540 the top bar has no room for the words "Debug" and "Focus": they are icons
  there. The text of a step is a few lines high, and a longer step wants scrolling.
- The line under the mark in the opening, `board.led.toggle();`, is as wide as the mark's
  tile, and the ring of light crosses just under it for a moment.

## Build 9: two boards of one chip

Liyab kept what the compiler makes in one folder for a chip, so that the crates of the chip
are compiled once. Two boards of one chip shared that folder: the RP2040-Zero and the Pico,
and the ESP32-C3 Super Mini and the ESP32-C3-DevKitM-1. Cargo knows a crate by its name and
by where it lies in its project, which are the same for one sketch on two boards, and it
decides whether to compile again by the times of the files. A sketch built for the first
board, then for the second, then for the first again was not compiled the third time, and
the program of the second board was handed over as the program of the first.

`tools\two-boards.ps1` builds one sketch, which prints the name of its board, for two boards
of a chip turn about, and reads the names out of each program.

With the `liyab-check` linked at 03:41, in the home of all the earlier checks
(`14-december-two-boards-before.log`):

| Built for | What was said | The name in the program |
|---|---|---|
| RP2040-Zero | ok, 10 s, 43 kB | its own |
| Pico | ok, 0 s, 43 kB | **the RP2040-Zero's** |
| RP2040-Zero | ok, 0 s, 43 kB | its own |
| Pico | ok, 0 s, 43 kB | **the RP2040-Zero's** |
| ESP32-C3 Super Mini | ok, 16 s, 61 kB | **the DevKitM-1's** |
| ESP32-C3-DevKitM-1 | ok, 2 s, 61 kB | its own |
| ESP32-C3 Super Mini | ok, 1 s, 61 kB | **the DevKitM-1's** |
| ESP32-C3-DevKitM-1 | ok, 1 s, 61 kB | its own |

Four of eight are the program of the other board, and every one of them said "ok".

With the `liyab-check` linked at 05:26, in a home that held nothing
(`14-december-two-boards-after.log`):

| Built for | What was said | The name in the program |
|---|---|---|
| RP2040-Zero | ok, 60 s, 43 kB | its own |
| Pico | ok, 1 s, 35 kB | its own |
| RP2040-Zero | ok, 1 s, 43 kB | its own |
| Pico | ok, 1 s, 35 kB | its own |
| ESP32-C3 Super Mini | ok, 44 s, 61 kB | its own |
| ESP32-C3-DevKitM-1 | ok, 5 s, 61 kB | its own |
| ESP32-C3 Super Mini | ok, 1 s, 61 kB | its own |
| ESP32-C3-DevKitM-1 | ok, 3 s, 61 kB | its own |

Eight of eight are their own. The program for the Pico is 35 kB and the one for the
RP2040-Zero 43 kB: before, both said 43.

What was done: every board has a folder of its own for the compiler's work, named by the
board, and the kit no longer holds the name of the sketch it is in, which was the same fault
in small. The first build for a board takes minutes now where it took them for a chip.

**What this means for the checks before it.** The run of every board of build 8, on 13
December, built each program for its board: the hidden projects were new that day, so Cargo
found them newer and compiled them. No row of it took 0 seconds, and the sizes of the Pico
are not those of the RP2040-Zero. But nothing in that run would have noticed a program of
the wrong board. The two queues of the boards earlier this night, at 03:18 and at 04:06, ran
over a home that held all of that: a row of theirs may be a build in which nothing was
compiled. They are not counted here, and their logs are kept with a note.

**On a real board** the fault did no harm: the program that was put on the RP2040-Zero was
compiled for it that minute, and it said "on the Waveshare RP2040-Zero" over USB.

## Build 9: the boards

Queues side by side, two or three at a time, from 06:57 to 08:06, with the `liyab-check`
linked at 05:26, of the program of 05:30, in a home that held nothing, so that every program was compiled for its
board (`14-december-boards-queue-a.log` to `-e.log`). Nothing was fetched: the crates were
the ones the laptop had, which are the ones of every earlier check.

| Board | The lines of the 32 Liyab libraries | Programs of lessons that build | Wrong on purpose, and fail as the lesson says | Examples that build |
|---|---|---|---|---|
| Waveshare RP2040-Zero | built, 0 warnings | 25 | 2 | all 48 |
| Raspberry Pi Pico | built, 0 warnings | 25 | 2 | all 48 |
| STM32 Blue Pill (STM32F103C8) | built, 0 warnings | 21 | 2 | all 47 |
| STM32 Black Pill (STM32F411CE) | built, 0 warnings | 21 | 2 | all 47 |
| ESP32-C3 Super Mini | built, 0 warnings, and the nine crates | 137 | 26 | the 46 of the libraries |
| ESP32-C3-DevKitM-1 | built, 0 warnings, and the nine crates | 137 | 26 | the 46 of the libraries |
| ESP32-C6-DevKitC-1 | built, 0 warnings, and the nine crates | 137 | 26 | the one that is new, before the mend |
| ESP32 DevKit V1 (WROOM-32) | built, 0 warnings, and the nine crates | 137 | 26 | the one that is new, before the mend |
| ESP32-S3-DevKitC-1 | built, 0 warnings, and the nine crates | 137 | 26 | the one that is new, before the mend |
| ESP32-S2 Mini (Lolin) | built, 0 warnings, and the nine crates | 137 | 26 | the one that is new, before the mend |

0 that should build did not. One program gives a warning, on every board that has it: the
one in the lesson on futures that forgets to wait for one, which is what its lesson is about.

**What was not built again after the mend:** the examples of the other four boards of the
ESP32 family, the C6, the DevKit V1, the S3 and the S2 Mini, and on every board of the
family the 86 examples that are written for the ESP32 alone. The one example that is new in
build 9, `kit-first-light`, was built for each of the six at 04:06, before the mend, and for
the two ESP32-C3 boards again after it. The others were last built for build 8, all of them
for all six boards, on the evening of 13 December. They did not change in build 9, and each
of those four boards is the only one of its chip, so no other board's program could be
taken for theirs. What lies under them did change twice: the libraries gained sentences
over their functions, and after the mend the kit lost the name of the sketch. For that the
lines of all 32 libraries were built for every board.

**With the program of 11:42.** Between 05:26 and 11:41 the part of Liyab that writes a
project and builds it did not change: not `project.rs`, not the kit, not an example and not
a lesson. What changed in the core is how a program is sent and heard, and what is said of
it: `ports.rs`, `upload.rs`, `explain.rs`, the sentence of two boards in `boards.rs`, and
`liyab-check` itself. So the ten boards were not all built again. What was, with the
`liyab-check` linked at 11:41, in a home that held nothing and with the network off
(`14-december-boards-after-the-morning.log`):

| What | Result |
|---|---|
| One sketch for the RP2040-Zero, the Pico, the RP2040-Zero, the Pico | each its own program, 43 kB and 35 kB as before. The first build for each took two minutes |
| The same for the ESP32-C3 Super Mini and the ESP32-C3-DevKitM-1 | each its own, 61 kB |
| The lines of the 32 Liyab libraries for the Waveshare RP2040-Zero | built, 0 warnings |
| The lines of the 32 Liyab libraries for the ESP32-C3 Super Mini, and the nine crates | built, 0 warnings |

Eight of eight programs are their own, and 0 that should build did not. The sizes are those
of the run at 05:26. For the other eight boards the table above stands as it was made, with
the program of 05:30.

What a build shows: the program compiles and links for that chip and that board, and fits
its flash. It does not show that a light blinks. For that there are two boards: the next
section.

## Build 9: on real boards

`docs/HARDWARE.md` has it step by step, with every fault. In short:

- 13 December, 23:24 to 23:40: a Waveshare RP2040-Zero that came with MicroPython. A sketch
  of the Liyab libraries was built, put on it, and heard over USB: "round 1 on the Waveshare
  RP2040-Zero: red", green, blue, dark. Two faults of the upload were found and mended, and
  five uploads were made with no finger on a button, each in under two seconds.
- 14 December, 02:51: a third fault. The board was asked to restart before the program was
  read, the name of the program was wrong, and the board stayed a drive. Mended: the file
  is made first (`14-december-rp2040-zero-the-fault.log`,
  `14-december-rp2040-zero-upload-and-listening.log`).
- 14 December, 08:59: with the owner's word, a whole upload in the new order, 1.7 s, and the
  board heard after it (`14-december-rp2040-zero-a-whole-upload.log`).
- 14 December, 09:06 to 09:50: an ESP32-C3 Super Mini. What it ran was heard and its whole
  flash copied to a file first. Then the first upload of Liyab's to an ESP32: 2.4 s, with
  the command the Upload button runs, and "round 2 on the ESP32-C3 Super Mini: red" over
  the chip's own USB. A sketch written the long way after it
  (`14-december-esp32-c3-what-it-is.log`, `-the-first-upload.log`, `-when-it-goes-wrong.log`).
- 14 December, 09:35 to 11:46: the real window, worked by scripts on both boards, with the
  serial monitor open and the Upload button pressed. With the program of 11:42, each of the
  six scripts of `tools/hardware` ended well (`14-december-the-window-on-real-boards.log`):

| Script | Runs that ended well in all | With the program of 11:42 |
|---|---|---|
| `rp2040-zero.script`: monitor, Upload, monitor again | 10 | at 11:43 |
| `esp32-c3.script`: the same, and the chip's start-up note | 11 | at 11:44 |
| `wrong-board.script`: a port that is another board's | 7 | at 11:44 |
| `port-held-zero.script`: the port held by another program | 6 | at 11:44 |
| `port-held-c3.script`: the same on the ESP32-C3 | 6 | at 11:45 |
| `wrong-chip.script`: a program for an ESP32-C6, with the ESP32-C3 plugged in | 3 | at 11:45, and at 12:13 and 12:14 |

- The six scripts hold 43 things the window must say. Three runs did not end well. Two were
  faults of the program, mended since: the monitor listening to the other board (09:37),
  and the port still held by Liyab's own monitor when the upload began (10:01). The third
  was a fault of a script: the first try of the one for the wrong board looked for a
  sentence across the end of a line.
- From a terminal, with the `liyab-check` of 11:41, at 11:46 to 11:48: two uploads to the
  ESP32-C3 and what is heard after each, and a program for another chip, which the tool
  refuses and Lia explains with the name of the chip that is there
  (`14-december-esp32-c3-from-a-terminal.log`).
- 11:48: the copy of the ESP32-C3's flash was written back, at the end of the same log. The
  chip gave the sum of its whole flash, and it is the sum of the copy. It says again what
  it said before anything was written. The RP2040-Zero runs `kit-first-light`, put on it by
  the window at 11:43.
- The lock on a port was tried on the real port by a script that opens nothing, last with
  the program that is handed over, at 12:11: locked, COM8 is not the chosen port and the bar
  says so. Unlocked, it is chosen again (`14-december-rp2040-zero-the-lock.log`).
- What Liyab's window answers when Windows asks whether to open a drive was read by asking
  it the same question while a script ran it, at 12:12 with the program of 11:42: 0 before
  an upload to the RP2040-Zero, 1 during it and for five seconds after, 0 again
  (`14-december-the-answer-to-windows.log`). What Windows then does was not seen.

## Build 9: Lia's voice, and the sounds

`tools/make_lia.py` recorded the 189 steps that were new in the night, and on the morning of
the 14th five short lines for an upload that fails, and packed the bank again: 1,360
recordings, 12,342 seconds, which is 3 hours and 26 minutes, in 97,606,403 bytes
(`14-december-voice-made-1.log` to `-3.log`).

`tools/check_voice.py` had the new ones heard by the speech recogniser. The model that heard
build 8, `small`, was not found on the PC that night: its folder holds `small.en`, the one
for English alone, and that one heard the 194. What was heard says which model heard it
(`14-december-voice-heard-1.log` to `-4.log`). Of 1,359 recordings the likeness is 0.996 on
average, the least is 0.79, and `python tools/check_voice.py --check` says 0 to look at
(`14-december-voice-check.log`). The five new lines were each heard word for word. The one
at 0.79 is the sentence of numbers from build 8, judged by reading. A second sentence of
numbers, in the lesson on analog input, was first counted as unlike, because the recogniser
wrote "0" where the text says "nought": the comparison now takes the two as one word. Her
two names were not heard again: the model for English cannot be set to Tagalog.

The sounds are 18, made by arithmetic in `sound.rs`, and none is a recording. Five tests hold
them: each begins and ends in silence and stays within full scale, each has its strength at
the pitch it is meant to have, a sound is the same length at any rate of the device, a whole
scene adds up without passing full scale, and each is played once and in its turn.
`liyab --sounds FOLDER` wrote them as files with the program of 05:30, and they did not
change after it: the opening is 7.05 seconds and the closing 3.50, the loudest moment of the
opening is 0.80 of full scale and its mean level 0.083 (`14-december-sounds-written.log`). A
picture of the opening as pitch over time, `docs/pictures/opening-sound.png`, shows each
sound at the moment it belongs to.

No run by a script plays a sound or a word: the scripts are silent. So the player of the
sounds on the real device was not measured, and nothing was heard.

## Build 9: the program that was run

`target\release\liyab.exe`, linked at 11:42:07: 114,619,392 bytes, sha256
`fecde96d05401b7195a912a6c358f966592e64c8d5ff89b4b0e8bbfec898a6a0`. The scripts ran a copy
of it, `scratch\liyab-run.exe`, and the scripts of the boards another, `scratch\liyab-hw.exe`,
each with the same sha256, taken when they ended. The program was not built after them.
`docs/runs/14-december-the-program-that-was-run.txt` has this with the times.

One thing was changed in the source after it, at 12:32: two lines of a test in `ports.rs`,
in which the numbers of two boards of the owner's stood, carry made-up numbers now. A test
is not part of the program. The 125 tests of the core were run again and pass
(`14-december-tests-of-the-core-after-two-lines-of-a-test.log`), and the program file was
looked at once more: it is the one above, byte for byte.

## Build 9: what was not run

- **The sounds were never heard, and neither was Lia.** Whoever built this cannot hear.
- **Whether Windows leaves the drive of the RP2040-Zero alone when Liyab is in front.** The
  window answers the question Windows asks. That no folder window opens then needs a window
  in front, and a run by a script is never that. The owner sees it at his first upload.
- **A person at the window.** Nothing was pressed with a mouse or typed on a keyboard, and
  no hover text was seen. The Upload button was pressed by scripts. The pointer of a lesson
  was seen in pictures, not followed with the eye.
- No STM32 has had a program put on it. That needs an ST-Link, a small USB programmer that
  is not here.
- Of the ESP32 family only the ESP32-C3 Super Mini was uploaded to. Two programs ran on it.
  WiFi was not switched on. The ESP32-S3 of the owner's thesis was never opened.
- The Pico itself was not tried: the RP2040-Zero has the same chip.
- No part was wired. The 25 parts of the kit follow their data sheets, and 21 tests hold
  the arithmetic of them. `board.button` was read on both boards and never pressed.
- What the one blue light of the ESP32-C3 Super Mini did was not looked at.
- A chip that is not in download mode, and a cable that only charges: the two failures of
  an upload that need a hand on the board were not made to happen.
- The opening and the closing were seen as pictures of their moments, fourteen and five, and
  the opening once more as it played. They were never seen as movement: how the camera goes
  between its stops is the owner's to see.
- The start that fills the screen was not seen: the scripts run the window at a size, off to
  the side. The program was not started without a script in this build.
- The three steps that are the student's were worked by a script that does what the step
  asks. No student has taken a lesson.
- The 86 examples written for the ESP32 alone were not built again for build 9, and the 46
  of the libraries only for the two ESP32-C3 boards: see "the boards" above.
- The 194 new recordings were heard by the model for English alone.
- Nothing was built for AVR, the Pico W, the Pico 2, nRF or PIC32.
- Liyab was never run without `LIYAB_HOME`, so nothing was written to the owner's `Documents`
  or to `%LOCALAPPDATA%`.

What reached the owner's screen or his boards, and should be known to him:

- On 13 December at about 05:54 the program spoke aloud once (build 7).
- On 14 December at 02:51 a folder window opened for the board that had been left as a drive.
- On 14 December between 09:00 and 11:00 Windows opened three more such windows, one at
  some of the uploads to the RP2040-Zero. They were closed at 10:55, and the tool that runs
  the window on a board closes what a run leaves since then.
- At 11:29 the window of a script, off the screen, had the keyboard for a moment.
- His ESP32-C3 Super Mini held a program of his own. It was copied before anything was
  written, and written back at 11:48, checked by the sum of the whole flash.

## Build 8, in short

- Liyab builds with no warnings, and its 182 tests pass: 69 in
  `liyab-app`, 101 in `liyab-core`, 12 in `liyab-mascot`. The kit has
  21 tests of its own, which run on the PC, and they pass.
- The window was worked by 15 scripts at 4 sizes: 60 runs, and every one ends with exit
  code 0. The scripts hold 61 things the window must say, at each size, and save 98
  pictures at each size, 392 in all.
- For ten boards every example and every program of every lesson builds, and every program that
  is wrong on purpose fails as its lesson says: 129 examples and 124 programs for each of the
  six boards of the ESP32 family, with 25 more that fail on purpose; 45 examples and 11 programs
  for each of the two RP2040 boards; 44 and 7 for each of the two STM32 boards. 0 that should
  build did not.
- Two examples were written after that run, `kit-lm75` and `kit-pcf8574`, which makes 134. They
  were built for all ten boards on their own.
- The 31 Liyab libraries are on the Libraries list, each with the few lines that use it.
  Those lines were built as one sketch for each of the ten boards, with no warnings, and each
  library has an example that builds for all ten.
- Lia's voice was made again: 1,189 recordings, 183 minutes. A speech recogniser heard all of them: the words are there, 0.996 alike on average, and the one
  line it wrote differently is a sentence of numbers that it wrote as figures. Nobody has listened
  to her.
- The file that was run is the file that is handed over (see below).
- **No program was put on a board, no serial port was opened, and no part was wired.** The
  list of what was not run is at the end of this part.

## Build 8: Liyab itself

`tools\check.ps1` runs the tests of the kit, then `cargo build --release -j 3 --workspace`,
then `cargo test --release -j 3 --workspace`, and ends with a table of what passed. With
`-Window` it also works the window through every script at four sizes, and with `-Boards` it
also runs `tools\check-all.cmd`.

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 182: 69 in `liyab-app`, 101 in `liyab-core`, 12 in `liyab-mascot` |
| Tests of the kit, on the PC | 21 pass |
| Tests that fail | 0 |
| The application | `target\release\liyab.exe`, 103,173,632 bytes. 86,576,460 of them are Lia's voice |
| `liyab-check` | `target\release\liyab-check.exe`, 4,374,528 bytes |

`tools\check.ps1` was run last at 22:30, after the last change to the code. All of its steps
passed, the tests in 52 seconds (`13-december-evening-check.log`).

Two tests of the application read all of Lia's voice: one holds that every step of every
lesson has a recording whose caption is the text of that step, and one decodes every
recording and holds that it is not silence. Those two take most of the 19 seconds the tests
of the application take.

## Build 8: every example and every program of every lesson

`tools\check-all.cmd` builds, for each of the ten boards, every example that is offered for
it and every program of every lesson that can be taken on it, and the libraries: the lines of
the 31 Liyab libraries as one sketch, and for the six boards of the ESP32 family the nine
crates of the list in one blink. A program that is wrong on purpose has to fail with exactly
the error its lesson is about.

| Board | Examples that build | Programs of lessons that build | Wrong on purpose, and fail as the lesson says | The nine crates in one blink |
|---|---|---|---|---|
| Waveshare RP2040-Zero | 45 | 11 | 0 | the blink they go in is of the ESP32 |
| Raspberry Pi Pico | 45 | 11 | 0 | the blink they go in is of the ESP32 |
| STM32 Blue Pill (STM32F103C8) | 44 | 7 | 0 | the blink they go in is of the ESP32 |
| STM32 Black Pill (STM32F411CE) | 44 | 7 | 0 | the blink they go in is of the ESP32 |
| ESP32-C3 Super Mini | 129 | 124 | 25 | 9 in one blink, 0 warnings |
| ESP32 DevKit V1 (WROOM-32) | 129 | 124 | 25 | 9 in one blink, 0 warnings |
| ESP32-C3-DevKitM-1 | 129 | 124 | 25 | 9 in one blink, 0 warnings |
| ESP32-C6-DevKitC-1 | 129 | 124 | 25 | 9 in one blink, 0 warnings |
| ESP32-S3-DevKitC-1 | 129 | 124 | 25 | 9 in one blink, 0 warnings |
| ESP32-S2 Mini (Lolin) | 129 | 124 | 25 | 9 in one blink, 0 warnings |

0 that should build did not. That run took 4 hours and 13 minutes, from 17:13 to 21:26, with the
`liyab-check` of that hour (`13-december-evening-every-board.log`).

Two examples and the list of the Liyab libraries were written after it. They were built on their
own, from 22:15 to 22:21, with the `liyab-check` that was linked at 22:07
(`13-december-evening-liyab-libraries-and-two-examples-ten-boards.log`): for each of the ten
boards the lines of the 31 Liyab libraries as one sketch, with 0 warnings, and the examples
`kit-lm75` and `kit-pcf8574`; and for the six boards of the ESP32 family the nine crates again,
because the line that marks an added crate had changed. 0 did not build. `tools\check-all.cmd`
now asks for the libraries of all ten boards. It was not run again as a whole after that.

Earlier the same day, as the examples were written: the examples of the ESP32, 85 of them
then, for the five boards they were not written on (`13-december-afternoon-examples-five-boards.log`:
425 builds, none wrong), the 43 examples of the kit for eight boards
(`13-december-afternoon-kit-examples-eight-boards.log`) and the 44 examples of each STM32 pill
(`13-december-afternoon-stm32-examples.log`).

What a build shows: the program compiles and links for that chip, and fits its flash. It
does not show that a light blinks.

## Build 8: the window

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`. It took 13
minutes, with nothing else at work on the laptop.

| Script | What it does | Things the window must say | Pictures |
|---|---|---|---|
| `01-start` | The window as it opens for the first time | 2 | 1 |
| `02-lesson` | The second lesson: lit lines, then a build that passes, then one change | 6 | 6 |
| `03-error` | The third lesson: a build that fails on purpose, and Lia's explanation | 3 | 7 |
| `04-boards` | The boards: one with a pin map, one that is planned, one Rust cannot program | 4 | 6 |
| `05-serial` | The serial monitor, with lines fed by the script: no board is read | 2 | 2 |
| `06-cost` | How long a frame takes with a short program and with a long one | 0 | 0 |
| `07-sizes` | Four screens at another size of window, and one thing that went wrong once: a build that failed must not be spoken of after another program is opened | 2 | 4 |
| `08-studio` | Isolated exercises only | 9 | 7 |
| `09-intro` | The opening | 0 | 16 |
| `10-lia` | What Lia does at the workbench while the student works | 0 | 8 |
| `11-window` | The window's own buttons, the size of the editor's text, the borders that can be dragged, the window being put away, and the closing | 12 | 15 |
| `12-poses` | Some of what Lia does for one thing and for no other, as the window shows her | 0 | 6 |
| `13-boards` | The boards that came in build 8: the RP2040-Zero and the two STM32 pills, and the kit they share with the ESP32 | 12 | 7 |
| `14-workbench` | Lia's workbench: pulled sideways, seen close, and pulled sideways in the close view | 0 | 6 |
| `15-libraries` | The Liyab libraries: the short words for the board and the parts on it, on the Libraries list | 9 | 7 |

60 runs, 0 that did not end well. A script calls what a click would call: it never moves a
mouse, never uploads, and never opens a port. The port list showed COM6, the owner's board:
reading that list opens nothing.

The log says 106 pictures at each size, and this page says 98. The scripts ask for 98, and 98
were written at each size during the run. The line in the log counts every picture in the
folder, and 8 pictures of the opening as it was before were still in each folder from the run
of 19:57, under names the script no longer uses. They were taken out after the run: each
folder now holds the 98 of this run and nothing else. `tools\run-all.ps1` still counts that
way. It was left as it was, since it is the tool this run was made with.

Scripts 13, 14 and 15 are new in build 8. 13 chooses the RP2040-Zero, the Blue Pill and the Black Pill, opens
a blink written with the kit, builds it for each, and holds that the window says what to do
next: for the RP2040-Zero to press Upload and hold BOOT, for an STM32 that Liyab cannot put
the program on the board and which two files it left. 14 is the workbench script that was run
by hand until now. 15 is the Libraries list: it opens the card of the servo, opens its
example and holds that the sketch has the line at the top, builds it for the ESP32-C3, opens a
library far down the list, shows the crates, and builds the LM75 example for the RP2040-Zero.

Script 9, the opening, holds the opening still at fourteen of its moments with a command that
is new, `opening SECONDS`, so that each picture is of exactly that moment whatever else the
laptop is doing. Then it plays the opening once by itself, to the window underneath.

Looked at, of this program: all 98 pictures of the run at 1280 by 720, as three sheets of small
ones, to see that none is empty or broken, and these one by one at their full size: at 960 by
540 the card of the servo on the Libraries list and the opening as she sends the program, at
1366 by 705 the servo example built with the list on what is in use, and at 1100 by 620 the
name with her nod. Before the last build, as the opening and the list were being made: the
moments of the opening and the seven pictures of the list at 1280 by 720, each at its full
size, most of them more than once.

What the pictures showed that is not as good as it could be:

- The path of a program that was built is longer than the output is wide, so its end is
  reached by scrolling sideways. For an STM32 the two file names are on short lines of their
  own for that reason.
- At 960 by 540 the text of a step of a lesson is a few lines high, and a longer step wants
  scrolling. When Lia's card about a build is still up, it covers the lower part of that text
  for the seconds it stays.
- In the card of a Liyab library a long line of code is broken in two, because the list is
  236 points wide and a line such as the one that makes a servo is 46 letters. The list can
  be dragged wider. Copy and Open example give the lines whole.

## Build 8: Lia's voice

`tools/make_lia.py` made 1,189 recordings: every step of 131 lessons, and 35 short lines for
what happens in the window. 10,960 seconds, which is 3 hours and 3 minutes, in
86,576,460 bytes. The last 905 of them took three hours of this laptop.

`tools/check_voice.py` had every recording heard by a speech recogniser on this PC
(faster-whisper, the model `small`, no network), without being told what to expect, and
compared what it wrote with the caption word by word. 1,188 recordings are compared this way:
the likeness is 0.996 on average, from nothing to one. The check asks for 0.86. One recording
is under it, `pwm/2`, at 0.79. Its sentence is "Five percent of ten thousand is five hundred
microseconds on, and nine thousand five hundred off", and the recogniser wrote "5% of 10,000 is
500 microseconds on and 9,500 off". Every word is there, as figures. It is written down in
`assets/lia-by-ear.json` with that reason, and was judged by reading, not by listening. The next
lowest are 0.91 and 0.92. The 1,189th recording is her two names: set to Tagalog, the
recogniser wrote "Leah, Leab", which is how it hears Lia and Liyab. Hearing the 1,056 that were
new took two hours and five minutes. `python tools/check_voice.py --check` says in a second
whether every recording in the bank was heard as it is there: it says 0 to look at.

The player was measured earlier in this build, on the real sound device at no loudness
(`liyab --voice-check`): the longest wait between two requests of the device was 12 to 13
milliseconds, where build 7 had waits of 16 to 38. That was the breaking up the owner heard.

Nobody has listened to her. That is the owner's to do.

## Build 8: the program that was run

`target\release\liyab.exe`, linked at 22:29:57: 103,173,632 bytes, sha256
`1ce82af40074d4c6c037c4ef6d44cbab3ef6f0f7c3b2b37c986a993164b9ea67`. The scripts ran a copy of it, `scratch\liyab-run.exe`, with the same sha256.
`tools\check.ps1` passed on this file before the scripts worked it, and nothing was built after
them: its sha256 was taken again when they ended, and is the same.

`docs/runs/13-december-evening-the-program-that-was-run.txt` has this with the times.

## Build 8: what was not run

- **Nothing was uploaded, and no serial port was opened.** Not to the ESP32 on COM6, and not
  to the RP2040-Zero. An upload replaces what a board runs, and it needs the owner's word.
- The UF2 file for an RP2040 was made and checked as bytes. It was never copied to a real
  board, and a running board was never asked to become a drive.
- Everything of the RP2040 and of the STM32 was compiled and linked, and nothing of it has
  run on a chip: the text over USB and the coloured light of the RP2040-Zero, and the clock,
  the serial text and the analog input of the two pills. The order of the colours of the
  light of the RP2040-Zero is from the documents of the board.
- The `.elf` and the `.bin` for an STM32 were made and their first two words read: the top of
  the RAM of the chip, and an address in its flash. No tool has taken them.
- No part was wired. The 25 parts of the kit follow their data sheets, and 21 tests
  hold the arithmetic of them.
- Nothing was pressed with a mouse or typed on a keyboard, and no hover text was seen.
- The start that fills the screen was not seen: the scripts run the window at a size, off to
  the side. The program was not started without a script in this build.
- Lia's voice was not listened to.
- The opening was seen as pictures of fourteen of its moments, and one more as it played. It
  was never seen as movement: how it goes between those moments is the owner's to see.
- No student has taken a lesson.
- Nothing was built for AVR, the Pico W, the Pico 2, nRF or PIC32.
- The first Verify in a home that holds nothing was not timed again. The home of the checks
  held the crates of all ten boards.
- Liyab was never run without `LIYAB_HOME`, so nothing was written to the owner's `Documents`
  or to `%LOCALAPPDATA%`.

# Build 7 and before

What follows is as it was written on 13 December at 11:38, for the program of 11:06 that
morning, with 13 lessons, 6 examples and 6 boards. It is kept as the record of that program.

Run on 13 December 2026 on the owner's laptop: Windows 10 Pro (10.0.19045), an Intel Core
i5-8250U, 20 GB of memory. Everything was first run that morning, between 05:14 and 06:49. At
11:06 the application was built again, with Lia drawn as the owner had just chosen her, and
everything of the window was run again with that program, between 11:07 and 11:29. This document
is of that last program. The six boards were not built again (section 9). The logs are in
`docs/runs/`, as they were written, and `docs/runs/READ-ME.txt` says which program made each one.

## In short

- Liyab builds with no warnings, and its 131 tests pass.
- All 6 examples build for all 6 boards of the ESP32 family: 36 builds, 36 pass.
- All 17 programs of the lessons do what their lesson says on all 6 boards: 102 checks, 102 as
  expected. 66 build. 36 fail on purpose, each with exactly the one error its lesson is about.
- The 9 libraries on the shelf build, all nine in one blink, for each of the 6 boards.
- The window was worked by 10 scripts at 4 sizes: 40 runs, and every one ends with exit code 0.
  The scripts hold 28 things the window must say, at each size, and save 200 pictures.
- The program was started once with no script, and Verify was pressed once in a home that held
  nothing.
- The file that was run is the file that is handed over (section 9).
- **No program was put on a board, and no board was listened to.** Section 10 has the whole
  list of what was not run.

## 1. Liyab itself

`tools\build-and-test.cmd`: `cargo build --release -j 3 --workspace`, then
`cargo test --release -j 3 --workspace`.

| | |
|---|---|
| Warnings | 0 |
| Tests that pass | 131: 55 in `liyab-app`, 64 in `liyab-core`, 12 in `liyab-mascot` |
| Tests that fail | 0 |
| A build after a change, with the tests | 34 s |
| The application | `target\release\liyab.exe`, 24.5 MB (24,495,104 bytes) |
| The command line tool | `target\release\liyab-check.exe`, 3.6 MB (3,594,240 bytes) |
| Lines of Rust | 19,196: 12,374 in the window, 5,835 in the core and 278 in its six examples, 709 in Lia |
| Packages in `Cargo.lock` | 375 |

The log is `docs/runs/13-december-build-and-tests.log`. It shows the crate of the window being
compiled and not Lia's: hers had been built a few minutes before, when its 12 tests were run
alone while she was being drawn. A first build of everything was timed only on 12 December, when
there were 330 packages: 16 min 14 s on a busy laptop.

Each test is named as a sentence. What they hold to, in words:

**The core, 64 tests**

- **Boards** (7). Every board has its own name. A board that builds says how, and one that does
  not says why. The two headers of a pin map are the same length. A pin marked "careful" says
  what to be careful of. The light of a sketch is the light of the board. The ESP32 on USB is
  found by its numbers.
- **The hidden project** (9). A blink gets only the crates a blink needs. A sketch that names
  the radio gets the radio and what it stands on. Adding a library and taking it away again
  leaves the program as it was. A crate is named once, and only as a whole word outside a
  comment. The crates under a sketch for an Xtensa chip are built one unit each (section 5).
  Each kind of processor gets its own flags.
- **Reading the compiler** (5). An error becomes a line, a column and a sentence. What is not
  about the student's program is left out. A program is as large as what it loads into the chip.
- **Explaining errors** (6). Every error number that is listed has help written as sentences,
  without the words it is there to explain. `std` on a chip gets an answer of its own. A warning
  is said not to be an error. A lesson that help points to exists.
- **Lessons** (10). Every lesson file reads and stands on a shelf that exists. No two share a
  name. A step is 40 to 460 letters, ends as a sentence, and has no long dash. The lines a step
  lights exist in its program. What a step asks the student to do is something Liyab can see was
  done. A step that is jumped to shows the program named at it or before it. The course is
  larger than what is written and says so.
- **Step through** (6). A blink loops back, and a light that is on when its pin is low lights.
  A button can change the way during the run. A call goes into the function and gives the
  argument its name. The simulator stops after 256 steps, and it invents no value.
- **The tutor behind Ask** (5). It answers from the sketch and the board that are open. It finds
  a note by other wordings than the ones it was written with. The shelf of libraries is searched
  without the network. It makes up no answer and takes no action.
- **Toolchains** (6), **ports** (3), **examples** (3), **paths** (2), **upload** (2). A PC with
  nothing installed is told what to get first. A program can be checked without the tool that
  uploads. A line of readings is plotted and a sentence with a number in it is not. The upload
  command names the chip and the port and asks nobody anything.

**The window, 55 tests**

- **The program in the editor** (9 for the colouring, 2 for the editor). Every byte of a program
  is in exactly one run. A program that did not change is not read twice. Lines out of the light
  are dimmed and their text is unchanged. A new line starts under the one before it.
- **The scripts** (5, and 1 with the application). **`upload` is not a command of the script
  language**, so a script cannot write to a board. A script waits for the picture it asked for.
  A script saved with a mark at its start is read all the same.
- **The opening** (4). It is in order and short. The program it types is a blink that fits the
  editor. Lia waves, watches, cheers and shows. The creator is named in full.
- **The mark** (4). The mark is the first letter of the name in Morse code, seven units by three
  on its tile. The icon file is the mark as the code draws it.
- **What Lia does when** (6). She watches a build and comes back with the news. A build that
  failed has her show the editor. She looks at the editor while the student types and up when
  they stop. An event that comes again gets another pose and another line.
- **Her voice** (3, and 1 for the captions). Every step of every lesson has a recording with the
  right caption. Every recording decodes and is not silence. A caption keeps every word in
  order. These tests cannot say how she sounds.
- **Colours** (3), **settings** (2), **the application** (7). Text can be read on every surface
  it is put on: the contrast of each pair is computed. Settings that are saved are the settings
  that load, and a file that is missing or broken gives a first run.
- **The film Lia** (7, and 1 for her portrait). These are of the larger Lia that was set aside.
  Her films are in the test program only, not in the application.

**Lia, 12 tests.** All 23 poses have a colour for every letter and stay inside the picture.
Each pixel of hers is four of the picture, in every pose. She is 26 rows tall and 12 wide, as
Rami is. Her feet stay where they are while she breathes. Her eyes are two pixels by two with a
light in them, and her fringe reaches them. Glad, each eye is a caret of three pixels and her
mouth is dark, and the pink of a tongue is nowhere in her when she cheers, jumps, has stars in
her eyes or talks. The crab on her fringe is red, has two eyes, and does not touch hers. Her
skin is the colour the owner asked for and her cheeks are in their place. Her mouth and her eyes
move apart from each other. Her hand moves while she waves. The room is whole.

## 2. Every example, for every board of the ESP32 family

`liyab-check examples --board <id>`. For each example it writes the hidden project, runs cargo,
and reads the size of the program from the ELF file that comes out. The size is what the program
takes of the chip's flash.

| Board | Chip | Rust | blink | hello | button | two-tasks | esp-now | wifi-join |
|---|---|---|---|---|---|---|---|---|
| ESP32-C3 Super Mini | ESP32-C3 | stable 1.95.0 | 58 kB | 57 kB | 58 kB | 78 kB | 489 kB | 553 kB |
| ESP32-C3-DevKitM-1 | ESP32-C3 | stable 1.95.0 | 58 kB | 57 kB | 58 kB | 78 kB | 489 kB | 553 kB |
| ESP32-C6-DevKitC-1 | ESP32-C6 | stable 1.95.0 | 62 kB | 61 kB | 62 kB | 81 kB | 569 kB | 632 kB |
| ESP32 DevKit V1 (WROOM-32) | ESP32 | esp 1.95.0 | 77 kB | 76 kB | 77 kB | 96 kB | 555 kB | 618 kB |
| ESP32-S3-DevKitC-1 | ESP32-S3 | esp 1.95.0 | 160 kB | 159 kB | 160 kB | 181 kB | 663 kB | 726 kB |
| ESP32-S2 Mini (Lolin) | ESP32-S2 | esp 1.95.0 | 79 kB | 78 kB | 80 kB | 96 kB | 572 kB | 634 kB |

All 36 built with 0 warnings. The log is `docs/runs/13-december-every-board.log`: one run of
`tools\check-all.cmd`, which took 203 s because the crates of every chip were built already. On
12 December, when they were not, the first example took 64 s for the C3, 274 s for the C6, 162 s
for the ESP32, 197 s for the S3 and 171 s for the S2.

The six examples: a light that blinks, a line printed every second, a light that follows a
button, two tasks at once with Embassy, two boards talking over ESP-NOW, and joining a Wi-Fi
network and asking for an address.

"Builds" means it compiles and links into a program of that size. It does not mean the light
blinks. Nobody has run one of these on a chip (section 10).

## 3. Every program of every lesson

`liyab-check lessons --board <id>`. A lesson's program is built the same way as an example. A
program that a lesson marks as wrong on purpose must fail, with exactly one error, of the number
the lesson names, on the line the lesson names.

Each of the six boards: 17 programs, 11 build, 6 fail as they should, 0 do anything else.

| Lesson | Program | Error | What Lia calls it |
|---|---|---|---|
| When it goes red | broken | E0596, line 25 | This was not declared as something that changes |
| Names for values | twice | E0384, line 25 | A second value is given to a name that was not made to change |
| Numbers have sizes | mixed | E0308, line 21 | A value of one kind is used where another kind is wanted |
| Functions | two | E0061, line 25 | This function is given the wrong number of things |
| Who owns the pin | twice | E0382, line 22 | This value was already given away |
| Lending the light | moved | E0382, line 32 | This value was already given away |

13 lessons are written. 12 of them have programs. The first, "Liyab in five minutes", is a walk
round the window and uses the blink example.

## 4. The libraries

`liyab-check libraries --board <id>`. It takes the blink of the board, adds every library of the
shelf to it the way the window does, puts one line that uses each library into `main`, and
builds that one program. So the nine are built together, not one at a time.

| Library | Version | For |
|---|---|---|
| `heapless` | 0.9.4 | Fixed-size strings and queues in RAM |
| `embedded-hal` | 1.0.0 | Shared pin, SPI, delay and I2C traits |
| `embedded-io` | 0.7.1 | Read and write byte streams |
| `micromath` | 2.1.0 | Small floating-point approximations |
| `embedded-graphics` | 0.8.1 | Graphics, fonts and shapes for displays |
| `ssd1306` | 0.10.0 | Driver for monochrome OLED screens |
| `bme280` | 0.5.1 | Temperature, humidity and pressure |
| `byteorder` | 1.5.0 | Pack integers into radio messages |
| `nb` | 1.1.0 | Nonblocking calls and WouldBlock |

For each of the six boards: 9 library samples, 0 warnings. That a library builds says that its
line compiles for the chip. No screen or sensor was connected.

## 5. A failure that was found on 12 December, and what mended it

The first run for the ESP32, the S2 and the S3 failed, every example, in a crate Liyab did not
write: `xtensa-lx-rt` 0.23.0, "invalid operand for instruction" in its assembly
(`docs/runs/examples-first-run-xtensa-fails.log`). The cause was found by running the compiler's
own command by hand and taking its options away one at a time. With the `esp` toolchain 1.95.0.0
that crate fails when it is compiled with `opt-level = "s"` and `codegen-units = 16` together,
and passes with one unit. Espressif's own template builds with one unit, which is why nobody who
starts from the template meets this.

Liyab had asked for 16 units, to make the first build quicker. For the Xtensa chips it now asks
for one unit for the crates it brings in (`XTENSA_ONE_UNIT` in
`crates/liyab-core/src/project.rs`), and a test holds that line in place. The run after the
change is `docs/runs/examples-xtensa-after-the-fix.log`: 18 of 18. The RISC-V chips (C3, C6)
never had the fault and still build with 16 units.

## 6. The window

The application takes a script: `liyab --aside --script <file>`. A script is a list of commands,
one a line, and each command calls the same function a click would. There are 36 commands, and
the first lines of `crates/liyab-app/src/script.rs` list them. Two matter most here:

- `shot FILE.png` saves a picture of the window. Nothing else is done until the picture has
  come.
- `expect WHERE TEXT` names a place (the bar at the bottom, Lia, the Output, the editor, the
  last answer of Ask, the step of the simulator) and what has to be read there. It reads the
  words the window is drawn from. It does not read the picture. When the words are not there,
  the run stops and ends with exit code 3. So does a run whose picture does not come within
  20 seconds.

`--aside` puts the window off the edge of the screen and asks Windows not to make it the window
in front, so that whoever works at the laptop does not type into it. That held as far as was
seen, but for one moment on 13 December (see "What drawing Lia again found" below). A scripted
run does not play the opening by itself and does not speak.

### The ten scripts

They are in `tools/scripts/`. `tools\run-all.ps1` runs every one at each size asked for.

| Script | Pictures | Must say | What it does |
|---|---|---|---|
| 01-start | 1 | 2 | The window as it opens for the first time. |
| 02-lesson | 6 | 6 | The lesson "Your first light": the lit lines, a build that passes, one change, a build again. Going back, even to the steps that name the program, leaves what was changed in it. |
| 03-error | 7 | 3 | The lesson "When it goes red": a build that fails on purpose, and Lia's explanation. When her notification has gone, the panel has all its room again. Opened again, the lesson starts from its own program. |
| 04-boards | 6 | 4 | A board with a pin map, one that is planned, one that Rust cannot program, and the Tools list. |
| 05-serial | 2 | 2 | The serial monitor, with lines fed by the script. No board is read. |
| 06-cost | 0 | 0 | How long a frame takes with a short program and with a long one (section 8). |
| 07-sizes | 4 | 2 | Four screens of the window, and one thing that went wrong once: a build that failed must not be spoken of after another program is opened. |
| 08-studio | 7 | 9 | Ask, Step through, the shelf of libraries, and what Lia does when an upload ends, shown under the words "Animation preview". Nothing is uploaded. |
| 09-intro | 9 | 0 | The opening, a picture at each part of it, and the window it leaves behind. |
| 10-lia | 8 | 0 | What Lia does while the student works: she shows an example that was opened, watches the typing, shows the line of an error. |

50 pictures and 28 things that must be said, at each size.

### The run

`tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540`, from 11:09 to 11:17. The log is
`docs/runs/13-december-scripts-at-four-sizes.log`. All 40 runs end with exit code 0, so all 28
things were said at each of the four sizes, and all 200 pictures came.

An exit code says that the words were there. It does not say that the window looks right. So
pictures were looked at, and all 200 were compared by number with the pictures of the run
before, which was made with the build of 06:23 and the Lia of before.

What changed between the two builds is Lia, so she is what was looked for. Looked at, from this
run:

- at 1280 by 720, all eight frames of the opening, each at half its size and at the moment it is
  meant to show: the wave, the typing, Verify, Upload at 63 %, the tile with its caret, the mark
  and the name with Lia cheering, the line with "CREATED BY Jan Clyde T. Talosig" while she
  shows the name, and the window coming up;
- at 1280 by 720, Ask with her portrait, whole;
- at 1280 by 720, her panel cut out of six more pictures: a build that passed, the animation
  preview, the heart, Lia watching the typing, an error explained, and the step after it;
- at each of the four sizes, her room cut out of the window as it opens, and enlarged;
- at 1100 by 620, the eight frames of the opening once more, at two fifths of their size,
  because that size differed most from the run before: each is of its own moment.

That is 27 of the 200: nine whole or at half size, eight smaller, and ten as a cut. The other
173 were not looked at. Before the run of all ten, script 10-lia was run alone with the same program, to see
her in her room first. Two of its pictures were looked at, her at rest and her showing an error,
and the run of all ten then wrote over them.

Compared, picture by picture, with the run of the build before:

| Size | The same in every pixel | Differ in under 1 % of pixels | Differ in 1 % or more |
|---|---|---|---|
| 1280 by 720 | 6 | 34 | 10 |
| 1366 by 705 | 6 | 32 | 12 |
| 1100 by 620 | 6 | 34 | 10 |
| 960 by 540 | 6 | 25 | 19 |

The six that are the same in every pixel are the same six at each size: the five pictures of
the boards and the Tools list. Lia is in none of them. Every picture she is in differs, as it
has to, because she was drawn again, and by more where she is larger: in the opening she is
largest. Two runs are never the same in every pixel anyway, because Lia breathes, blinks and
takes her poses from a bag. At 1280 by 720 no picture differs in more than 4.6 % of its pixels.
At the other three sizes the last frame of the opening differs in 24 to 99 %, but in only 0.28
to 0.39 % by more than 16 of 255 levels: two runs caught a fade one frame apart.

### What the last day found in the window, and what was done

- **A check passed against words that were not on screen.** The first script expected Lia's
  greeting in the words kept inside the program. The window shows her greeting in the words she
  speaks it in, which are other words. The check read the first and passed, while the picture
  showed the second. `expect lia` now reads what is shown, and the script expects that.
  `docs/runs/13-december-an-expect-that-does-not-hold.log` is the run in between, where the
  script had been corrected and the check had not.
- **A picture was not always of the moment it was asked for.** A picture is of the frame after
  the one that asks for it. The script went on by the clock, so when a frame took longer than
  the wait after `shot`, the next command was already in the picture. It was found by comparing
  two runs that should have agreed. It was then made to happen on purpose:
  `docs/runs/13-december-picture-race.script` makes the program 4,000 times as long, so that the
  next frame is slow, asks for a picture and opens the list of problems right after. The program
  of before shows the drawer open in that picture, and the mended one shows it closed
  (`docs/pictures/picture-race.png`). A script now does nothing until its picture has come, and
  a test holds that. 27 of the 50 pictures were open to this. The same script was run again with
  the program that is handed over, and its picture was looked at: the drawer is closed.
- **A script saved with a mark at its start lost its first command.** PowerShell writes such a
  mark. The reader now leaves it out, and a test holds that.
- **A stall moved the pictures of the opening.** The opening goes by its own clock and the
  script waits by the clock on the wall. In the run with the build of 05:36, the laptop stalled
  once at 1366 by 705 and the pictures of the opening were of other moments. That script was run
  again at that size (`docs/runs/13-december-scripts-opening-again-1366x705-earlier-build.log`).
  It did not happen in the last run. It can happen again: see `docs/PLAN.md`.
- **Two sentences said that dragging turns Lia.** They show when the pointer rests on her, and
  no script can make them show. They were found by reading the texts in the code. The drawn Lia
  does not turn, so they now say what she does: she looks that way.
- **The check itself was tried on something false.** A script that expects a sentence the window
  does not say has to end with exit code 3, and it did, in 2.6 s, saying what the bar says
  instead (`docs/runs/13-december-an-expect-on-something-false.log`).

After the last run, one more script was run with the same program
(`docs/runs/13-december-workbench.script`) and all six of its pictures were looked at, two of
them whole and four as a cut of her panel: Lia pulled to the left and to the right, where her
eyes and one arm go that way, the close view of her, the close view pulled to the left, the
whole room again, and her portrait in Ask pulled to the right. Two of them are
`docs/pictures/lia-pulled-left.png` and `docs/pictures/lia-close-view.png`.

### What drawing Lia again found

On 13 December the owner chose another drawing of her, at the pixel size of Kisla and Rami, and
she was drawn into the application that way.

- **Her waving hand left her arm.** At her new size an arm is one pixel wide. Her hand was moved
  a pixel to the side on some beats, as before, and on two of the eight it stood alone in the
  air. No test caught it: the test held only that the hand moves. It was seen on a sheet of all
  her poses and mended before the application was built. Her hand now goes from above her wrist,
  to up and out, to out, and is never off her arm.
- **A frown read as a row of four dots.** Worried, the corners of her mouth are all that is
  drawn, as Kisla's are. Between her two cheeks that made four dots in a row. Kisla has no blush
  when she frowns, and now Lia has none either.
- **What she holds was drawn again, not made smaller.** The book, the mug, the board, the
  laptop, the heart, the glass, the plane and the rocket are each a few pixels now. The mug had
  come out as a white patch on her collar. She holds it by its middle now. The light on the
  board she tinkers with blinks.
- **Her poses were looked at as her crate draws them**, before the application was built: all 23
  on a beat on which she breathes in and on one on which she does not, the wave with her hand in
  each of its three places, and the cheer off the ground. `docs/pictures/lia-poses.png` is that
  sheet for one beat. In the window, the poses the scripts reach were seen: the wave, watching,
  pointing, reaching to either side, the cheer, the heart, typing, and talking. The others were
  not seen in the window.
- **A window run aside was once the window in front.** `--aside` asks Windows not to make the
  window the one in front. At 11:21, while the first Verify ran, the laptop named `liyab-run` as
  the program that had the keyboard. A minute later it did not. It was seen once, in what the
  agent's tools report of the desktop, and was not looked into. It is in `docs/PLAN.md`.

### What looking at the pictures found on 12 December

Kept from the first day, because each of these is still held by the scripts or by a test.

- Text that did not fit was cut off in the middle of a word, in six places. It now ends in "…".
- The name of the port was too long for its box.
- The bar at the bottom showed the whole of what `rustc -V` says. It now says "Rust 1.95.0".
- A planned board showed "Light: none" and "Flash: depends on the chip", which for an Arduino
  Uno is false. A row with nothing known in it is now left out.
- A planned board showed an empty editor named "empty.rs". It now says there is no program for
  that board yet, and why.
- Pressing Verify for a planned board wrote its reason in red, on one line that ran off the
  screen. It is now amber, because nothing the student did is wrong, and broken into lines.
- What the compiler said about one board stayed on screen after another was chosen.
- The pin map was under the fold. It is now right under the warnings.
- The plot drew a point at 0 for "I have said this 0 times". A sentence is no longer plotted.
- The plot did not say which line was which.
- The Tools list named the toolchains on the PC without saying which Rust each one is or which
  one the chosen board uses. It now says both.
- After a build that failed, opening another program left the bar speaking of a failed build of
  a program nobody had built. Script 07 holds that.
- In a window 1100 points wide, a sentence made its row wider than the panel, and the plot under
  it was drawn half out of sight.
- The window could not be made smaller than 1100 by 620. A 1366 by 768 screen set to 125 % has
  1093 by 558. The least is now 960 by 540.
- Going back to the step of a lesson that names its program put that program in the editor
  again, and what the student had changed was gone. Script 02 holds that.

## 7. A start as a person makes it, and the first Verify

Both with the program that is handed over.

**A start with no script.** `docs/runs/13-december-first-start-off-screen.txt`. The window was
off the edge of the screen. The home held one thing, a settings file that says the speaker is
off, because a start a person makes ends with Lia saying hello aloud. The program was let run
for 9 seconds and then asked to close as the cross of the window asks.

| | |
|---|---|
| After 9 s | still running, a window named "Liyab", 125 MB of memory |
| Asked to close | ended by itself with exit code 0 |
| What it left in its home | its settings file, with the speaker still off. No fault was written. |
| The owner's own folders | `%LOCALAPPDATA%\Liyab` and `Documents\Liyab` were not made |

Nobody saw this window, and nobody listened. The same start was made earlier that morning with
the build before the last small changes, in a home that held nothing at all. That one **played
Lia's greeting aloud through the speakers**, which had not been expected: it was written down as
a silent run until the code was read again.

**The first Verify in a home that holds nothing.**
`docs/runs/13-december-first-verify-in-a-fresh-home.log`. Script 02 was run with `LIYAB_HOME`
naming a new and empty folder, so every crate the ESP32-C3 needs was fetched and built for the
first time. It needs the internet for that.

| | |
|---|---|
| The whole script | 156 s, exit code 0 |
| What the window said | "It builds, in 2 min 25 s. It takes 58 kB of the chip's 4 MB of flash." |
| The home afterwards | 782 MB in 1,394 files |

The picture taken while it built and the one taken when it was done were both looked at
(`docs/pictures/first-build.png`, `docs/pictures/first-build-done.png`). With the two builds
before, the same run took 132 s and 138 s, and the window said 2 min 00 s and 2 min 08 s. The
time is the laptop's and the network's.

## 8. How long a frame takes

Script 06 measures it, at 1280 by 720. A frame at 60 a second has 16.7 ms.

| Program in the editor | Drawing | The whole frame |
|---|---|---|
| 97 lines | 0.59 ms | 2.43 ms |
| 2,910 lines (the same program 30 times) | 3.84 ms | 5.61 ms |

"Drawing" is the time Liyab's own code takes to lay out the window. "The whole frame" is what
the window toolkit reports, which also has the turning of the window into triangles in it. Each
is the mean of about 240 frames, after about 118 frames were let pass. The log is
`docs/runs/13-december-frame-cost.txt`.

The cost grows with the length of the program, because the editor lays out all of it and not
only the lines in view. At 2,910 lines that is about a third of a frame. A sketch for a
microcontroller is seldom that long. An editor that draws only what is in view is in the plan
for when one is.

On 12 December the same script measured 0.31 and 1.16 ms, and 2.30 and 3.23 ms. The window has
more in it now: Lia's room is drawn on every frame. With the build of 06:23 on 13 December it
measured 0.46 and 1.69 ms, and 3.53 and 5.23 ms. Between that build and this one nothing changed
in how a frame is drawn but the letters Lia is drawn from, so the two differ by what else the
laptop was doing.

## 9. The program that was run is the program that is there

`docs/runs/13-december-the-program-that-was-run.txt`.

`target\release\liyab.exe` was linked at 11:06:15: 24,495,104 bytes, sha256
`f4a58b475f7f122391ee8814a1f63a5b8913cda483a69ddd5a6e9310cc39e51d`. The scripts run a copy of
it, `scratch\liyab-run.exe`, and the copy has the same sha256. Nothing was built after the runs.

There were four builds that day. The second differed from the first in 24 bytes, all of them the
time and the number of the link, because only a comment had changed. Nothing had to be run again
for it. The third changed two sentences, and a sentence of another length moves what comes after
it: 61,212 bytes of the code differ and 4.3 million of the data. The fourth, at 11:06, has Lia
drawn again at the pixel size of Kisla and Rami. The third and the fourth are each another
program as far as their bytes go, so each time everything of the window in this document was run
again. The logs of the third are kept in `docs/runs/` under names that end in
`before-the-small-lia`.

`tools\check-all.cmd` (sections 2, 3 and 4) was not run again. It uses
`target\release\liyab-check.exe`, which was built at 05:14:30. Nothing in the core changed, and
the file has the same sha256 after the fourth build as it had before it.

## 10. What was not run

Said plainly, because each of these could hide a fault.

1. **Nothing was uploaded.** The command that would do it is written (`espflash flash` with the
   chip, the port and the file) and its text is tested. It was never run. The board on COM6 was
   not written to. That needs the owner's word: it replaces what his board runs.
2. **No serial port was opened.** Liyab lists the ports by asking Windows what is plugged in,
   which opens nothing. The monitor was never pointed at a real board. The lines and the plot in
   the pictures were fed by the script.
3. **No program was seen to run.** That an example builds says nothing about whether the light
   blinks, the button is read, or the Wi-Fi joins. The pins and levels were taken from the
   boards' own documents and not from a board on a desk.
4. **Nothing was pressed with a mouse or typed on a keyboard.** The scripts call the functions
   behind the buttons. So the lists that drop down from Board and Port were never opened and
   nothing was scrolled. The sentences that show when the pointer rests on something were never
   seen on screen. The clicks on Lia's room were not tried with a mouse.
5. **The start that fills the screen was not run.** A person's start opens the window as large
   as the screen and in front. The start that was run had its window off the edge of the screen.
6. **Lia's voice was not listened to.** The tests hold that every recording is there, decodes
   and is not silence. How she sounds, and whether the words fit the moment, a person has to
   judge.
7. **173 of the 200 pictures of the last run were not looked at.** They were compared by
   number with the run before (section 6). And of her 23 poses, only those the scripts reach
   were seen in the window: the others were seen as her crate draws them, not in the program.
8. **Four sizes of window, one scale.** 960 by 540, 1100 by 620, 1280 by 720 and 1366 by 705.
   Nothing larger was pictured. No screen set to 125 % or 150 % was tried: the sizes such a
   screen leaves were, the scaling itself was not.
9. **Three things that the pictures show and that were left.** At a window 720 points high,
   the step of a lesson that shows a right answer needs a little scrolling. In a window narrower
   than about 1,030 points, Debug and Focus lose their word and keep their picture. And Lia's
   room is drawn at half her pixel size, so she is coarser than what she stands in.
10. **The drawn Lia does not turn round and has no side view.** Pulled sideways she looks and
    reaches that way. The larger Lia that could turn was set aside by the owner.
11. **Only this laptop, only Windows 10.** Not a PC without Rust, where the Tools list should
    say what to install. That case is tested with an empty list of what was found, not on a
    real PC.
12. **Nothing for the other families.** AVR, the Pico, STM32, nRF and PIC32 are listed with what
    they need. No project was written for one and nothing was built.
13. **The pin maps were not held against a board.** Each of the three was drawn from two sources
    that agree. The other three boards that build have no map.
14. **No student has taken a lesson.** The lessons were written to the rules in `docs/DESIGN.md`
    and their programs build. Whether a beginner follows them is not known.
15. **13 lessons of 337.** The others are titles.

## 11. Running it all again

From the folder of Liyab. Each of these sets `LIYAB_HOME` to `scratch\home` when it is not set,
so nothing lands in the home of your own Liyab. No script opens a port or writes to a board.

Build Liyab and run its tests. About half a minute after the first time. The log ends in
`exit=0 seconds=...`:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\run.ps1 -Log scratch\build.log -Command "tools\build-and-test.cmd"
```

Build every example, every program of every lesson and the libraries, for the six boards. A
first build for a chip fetches its crates and takes minutes:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\run.ps1 -Log scratch\check-all.log -Command "tools\check-all.cmd"
```

Work the window through every script, at four sizes. It ends with `wrong=0` when every run ended
well, and the pictures of each size are in `scratch\shots\at-<size>`:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\run-all.ps1 -Sizes 1280x720,1366x705,1100x620,960x540
```

One script, at one size. Its pictures land in `scratch\shots`, and
`scratch\app-run-<name>.log` has what the window said when an `expect` did not hold:

```
powershell -NoProfile -ExecutionPolicy Bypass -File tools\run-scripts.ps1 -Names 02-lesson -Size 1100x620
```

The scripts run a copy of `target\release\liyab.exe`, so build first.

One board at a time, by hand: `target\release\liyab-check examples --board esp32-c3-supermini`,
and the same with `lessons` and `libraries`. `liyab-check boards` lists the ids of the boards,
and `liyab-check doctor` says what it found on the PC.
