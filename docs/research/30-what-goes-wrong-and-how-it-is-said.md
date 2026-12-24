# 30. What goes wrong, and how it is said

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 20, 22 to 24 December 2026

[Handbook](README.md) | [The files of the round](round20/README.md) | [Study 29](29-lia-notes-that-say.md) |
[How it is built](../DESIGN.md)

## In short

- A sketch that does not build is where a beginner needs Lia most. Her words for an error had only ever been tried on
  27 planted mistakes and 17 messages. This study wrote **1,372 wrong sketches the way beginners write them**, built
  every one with the real compiler, and looked at what she said.
- **Release 0.1.0 as it was frozen helps on 30 of the first 131:** the words fit and the change she proposes is right
  or good enough. On the others she says nothing, something vague, or something that leads away. "Put it in" could
  write `in` for `int`, and did only half of a proposal of two parts.
- She now has a module of her own for this, `slips`. It reads the compiler's marks and the sketch itself, says in
  plain words what is wrong, and writes the line anew. A mend is offered only when the sketch can still be read with
  it, and no language model runs on the computer.
- **98 wrong sketches that somebody else wrote, frozen before the rules had seen them:** the words fit on 96, a line
  is offered on 89, and all 89 lines mend the first mistake. 51 sketches build after one press and 86 of the 89 after
  at most three. The frozen release helps on 30 of the same 98.
- That set was easier than it looks: 44 of the 98 are one and the same mistake. Section 6 says what follows from it.
- **534 broken examples that no rule had seen:** a program broke the app's own examples in one place each. Lia's line
  brings 442 of them back letter for letter (83%), and 468 build after one press. The compiler's own proposals bring
  back 153 (29%). Section 8 has the numbers, and what they do not say.
- The card shows the change itself now: the line as it stands, struck through, and under it the line as it will stand.

## 1. What was asked

The owner asked for the bugs in Lia's responses to be found, for the internet to be searched for better ways, and for
a better one to be made where there is none. Her answers to questions had been measured in nineteen rounds. Her
answers to errors had not.

## 2. What is known about error messages

- **People read them, and they are hard to read.** Barik and others followed the eyes of 56 students in Eclipse: 13 to
  25% of the time went into reading error messages, reading one is about as hard as reading code, and how hard it was
  predicts how well the task went ([Barik et al. 2017](https://static.barik.net/barik/publications/icse2017/PID4655707.pdf)).
- **What makes one readable** was measured with novices: its length, its jargon, the way its sentences are built, and
  its words ([Denny et al. 2021](https://dl.acm.org/doi/10.1145/3411764.3445696)). A review of half a century of such
  messages ends in the same rules ([Becker et al. 2019](https://dl.acm.org/doi/10.1145/3344429.3372508)).
- **Better words change what people do.** With 8,762 students of an online course, messages written by a language model
  led to 23.1% fewer repeats of the error and 34.8% fewer attempts than the standard ones
  ([Wang, Mitchell and Piech 2024](https://dl.acm.org/doi/10.1145/3626252.3630764)).
- **Words written by hand are better still.** With 106 participants and six broken C programs, a language model's
  explanation beat the plain compiler in only one task of six. The handwritten ones beat both, in time and in what
  the participants thought of them ([Santos and Becker 2024](https://arxiv.org/abs/2409.18661)).
- **A compiler in the loop makes a mend trustworthy.** RustAssistant lets a large model propose changes and lets the
  compiler judge them, round after round, and mends about 74% of real compile errors
  ([Deligiannis et al. 2023](https://arxiv.org/abs/2308.05177)). That model needs a network and a data center.

So the plan was: words written by hand, short and without jargon, chosen by rules that read the sketch, with the
compiler as the judge while the rules are made, and nothing on the student's computer that could guess.

## 3. The wrong sketches

They were written in eight waves, each before the rules had seen it: what a person who knows Arduino, C or Python
writes; names that are misspelt or never made; kinds that do not fit; ownership; what is missing round a sketch; how a
single line is written; and whole sketches with one line wrong. Every one was built for an ESP32-C3 SuperMini with the
release's own toolchain, and the compiler's answer was kept beside it. About one in a hundred built after all, and was
taken out. The set is a test now (`crates/liyab-core/slips/tried.jsonl`): each row holds the sketch, what the compiler
says and what Lia says to it, and a change in any of her answers fails the build until somebody has read it.

**First tries were never good.** Before its own mends a new wave came out at one third to two thirds right, although
every earlier wave was at 100%. A rule judged on the rows it was planned from looks better than it is, every time.

## 4. How she answers

1. **Words from elsewhere.** About 150 words of Arduino, C and Python, and some 40 names of foreign libraries, each
   with the line that does it here. `digitalWrite(13, HIGH)` is answered with `board.led.on()`, not with "not found".
2. **Rules by the compiler's own number,** sorted by what went wrong: names, kinds, signs, sums, texts, values asked of
   a thing that does not have them, values handed over, lending, the shape of the sketch. A rule reads the lines round
   the mark: which things the sketch made, where, and what they are.
3. **Write the line anew and see whether it can be read.** For a line the compiler cannot parse, 38 small rules each
   write the marked line another way (`if count = 5 then` as `if count == 5 {`). A parser of Rust reads the whole
   sketch with each of them. Only a line with which the reading gets further is offered. This is "generate and
   validate", as in automatic program repair, with a parser as the judge.
4. **The compiler's own proposal, if it is a good one.** It is refused when it holds `unwrap()`, `unsafe`, `todo!` or a
   place to fill in, and when a rule knows better.
5. **Last looks at every line that would go in.** A part is never made inside the loop, where the second round would
   stop the board, and never on the pin of the board's own light or button, which are in use from the start. No line
   goes above `#![no_std]`. The change must alter the text, must not turn a sketch that can be read into one that
   cannot, and must bring the reading further where it could not be read before.

The principle behind all five: **a wrong line that goes in with one press is worse than none.**

## 5. The compiler as the judge

Reading the answers was not enough. Every sketch was written out as it stands after one press of the button and built
again. Of the first 755, 727 built. What the other 28 showed had been overlooked by reading: a line put above
`#![no_std]`, a value lent twice and taken back once, a reading that was used up in the second round.

Building is not enough either. Seven lines built and were wrong: a sum that is always 0, a button's question turned
round. The rules now know both, and the words say what the line does, so that a student can see it.

**A sketch that still fails after a press is not a wrong mend.** In the frozen set all 38 of them held a second,
different mistake. Mends are judged by the first error, and presses are counted until the sketch builds.

## 6. The frozen set

116 wrong sketches were written by a language model that played students of different kinds. It had the list of the
kit's words in its prompt. The files of the module were hashed first, on 23 December at 22:58. 15 of the sketches
built after all and three were doubles, so 98 were judged, once.

| On the same 98 | The words fit | A line is offered | It mends the mistake | Builds after one press | After at most three |
|---|---|---|---|---|---|
| Release 0.1.0 as frozen | 30 fit or are good enough | rarely | not judged one by one | - | - |
| This round, before its ten mends | 96 | 89 | 89 of 89 | 51 | 86 of 89 |

Two things weaken this result, and both are worth more than the number.

- **The set is uniform.** 44 of the 98 are one mistake: a part is handed the number of a pin (`Servo::new(PIN_A)`) and
  not the pin (`Servo::new(board.pin(PIN_A))`). A test set is varied by the sketches it starts from, not by how many
  writers it has.
- **That mistake is not the student's.** Whoever comes from Arduino writes the number of the pin, and 44 of 98 say so.
  The best mend is a mistake that cannot happen any more: the libraries were changed to take the number as well.

## 7. The neighbours of a rule

The libraries were changed to take the number of a pin, and new rules were needed for what can still go wrong there. For
each of them the sketches next to it were written as well: the same slip with another name, in small letters, in a
function of its own, over several lines, with one half of it right.

| What the sketches are about | Sketches | Weak or wrong answers when they were read |
|---|---|---|
| Pins and their numbers, first set | 76 | the rules were written from these |
| The neighbours of those rules | 83 | 16 |
| Parts on the I2C bus | 40 | **27** |
| Names without a number, pins given away | 42 | 7, with the rule for it already written |

**The bus is the lesson.** All the sketches of the eight waves were answered well at that time, and displays and sensors
on the bus were still at one third, because nobody had thought of planting a mistake there. A set that is at 100%
says how good the answers are where one has looked. It says nothing about where one has not.

After the mends all 241 were pressed and built again. 204 got a line, 197 build with it, and the other seven hold a
second, different mistake.

## 8. Broken examples: the slips nobody had to think of

So the next measure had to come from outside one's own head. The app has 49 examples that use the Liyab libraries, and
they cover every part. A program (`round20/mutants.py`) breaks each of them in one place, in every way a list of 93
habits knows: a letter lost, an `&` gone, `::` for `.`, a `for` of C, a text in single marks, a line forgotten, `True`,
`1,000`, a remark with one slash. The right answer is known, because it is the example. The compiler says whether a
sketch builds, and a comparison says whether it is the example again. The idea of breaking good code and letting the
compiler judge is that of Break-It-Fix-It, where a language model learns from it
([Yasunaga and Liang 2021](https://arxiv.org/abs/2106.06600)). Here no model learns. The rules do, through the person
who reads what they got wrong.

| | Broken | A line is offered | The example is back, letter for letter |
|---|---|---|---|
| First family of habits, before its mends | 226 | 199 | 172 (76%) |
| The same habits on fresh places, after them | 577 | 546 | 521 (90%) |
| Second family of habits, before its mends | 307 | 186 | 150 (49%) |
| All three after all mends | 1,110 | 1,066 | 1,022 (92%) |
| **Sealed half of both families, judged once** | **534** | **476 (89%)** | **442 (83%)** |
| The compiler alone, on the same 534 | 534 | 242 (45%) | 153 (29%) |

Of the sealed 534, 468 build after one press and 472 after at most three. In two sketches the line made it worse. What
the sealed half taught was mended after it had been judged, so a new one is needed for the next claim.

Not every example can come back. Where `wait_ms(1500)` has lost its number, or a text one of its places, nobody can know
what stood there, and a line that builds is all there is to offer.

**What reading alone had missed.** Among the lines the first family brought to light were `println!("{{}} of {{}} {} {}")`
for a print that was right but for its name, `keys = keys.wait_for_key();` for a missing `let`, and
`Some(far =>) {` for a missing bracket. One of them had stood in the tried set for a day and had been read as right.
Since then every line for a sketch that cannot be read has to bring a parser further through it, whoever proposes it.

**A parser is blind inside a macro.** `println!("the" lamp is {}, ...)`, for a mark that was missing further on, passed
it: between the brackets of a macro it only tells the pieces apart. The text and each value behind it are read by
themselves now. Two such lines had stood among the right answers of the test.

**What these numbers do not say.** Yasunaga and Liang write that programs trained on code broken by simple rules do not
carry over well to real mistakes. The same caution belongs here: these are single slips in good sketches, each at one
place. A student's sketch holds several, and some of them nobody has a list for.

## 9. Faults of the frozen release that this found

- "Put it in" made only the first change of a proposal that has several (`println!('hello')`). Cargo's own `rustfix`
  gathers all replacements of one piece of advice into one mend, and Liyab does now.
- It offered proposals of the compiler that lead away, even some the compiler calls safe to apply: `in` for `int`, `if`
  for the `int` in a C loop, `Ok` for `On`, `Lcd` for `Led`, `.try_into().unwrap()` where two kinds of numbers meet,
  `Tenths(25)` for "25 degrees", which is 2.5.
- It said "Did you mean" of a piece that is only put in.
- `[u8; 900_000]` crashes the compiler itself after two minutes. She says now what happened and what to do.

## 10. How it is shown

The card shows the lines as they are and as they will be, with their numbers, in red and green and with the changed
piece lit, and says who proposes it: Lia or the compiler. Its button is "Put it in", or "Take it out" for a line that
goes. The list of problems and the words over a red mark begin with the plain sentence too, and the compiler's own
stands under it, because a learner should meet both.

## 11. What this does not show

- No student has read these words yet. The studies above say that such words help. Whether these do is not measured.
- The sketches are the developer's and a language model's. Real ones will hold mistakes nobody thought of. For those
  the compiler's own words are shown, and Lia says nothing of her own.
- It was tried on the ESP32-C3. The rules read the sketch and the libraries, which are the same on every board. The
  rows that name a chip's own crate are few.
- Mistakes that build and do the wrong thing are not looked for yet: a part made inside the loop, a sum that wraps, a
  loop that never runs. A gentle warning for these is the next step on this road.
