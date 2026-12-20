# 27. Questions from the course, written by another assistant: nine in ten, less a hair

Liyab IDE | Created by Jan Clyde T. Talosig | Study of Round 17, 20 December 2026

[Handbook](README.md) | [Guide](round17-guide.md) | [The files of the round](round17/README.md) |
[Study 26](26-lia-two-signals.md)

![What she says to 1,085 questions from the course, and how many of her answers help](../pictures/lia-round17.png)

## In short

- Round 16 ended with a prediction: on questions about the course, most of what Lia answers would be right. This
  round measured it on questions the developer did not write: **1,085 questions written by another assistant from
  the titles of the 401 lessons**, sealed until she had answered them.
- Nothing of Lia was changed. The program is the one committed as `ac1c2c3`.
- **She answers 106 of the 1,085, and 95 of those answers help: 89.6%** (exact 95% interval 82 to 95%). The
  owner's gate asks for 90% of at least 60 answers. **It is not met, by one answer.** On public questions the same
  program stands at 41 of 75 (54.7%).
- Her answers that do not help: 11 in 1,085 questions, one in a hundred. Round 13, which answers by the words
  alone, gives 684 answers to the same questions, and about 368 of them do not help: 34 in a hundred.
- What that costs: she answers one question in ten where Round 13 answered six in ten. Of the 578 answers she
  sets aside, 38% would have helped (23 of 60 graded). For 419 of them, the notes, the note is the first button
  under her stop, and about half of those notes would have helped (21 of 44).
- For 401 questions (37%) neither program has anything to say. What she lacks most is not judgement. It is notes.

## 1. Why this round

The owner's gate for Lia is a share of the answers she gives: at least nine in ten must help, on at least 60
answers to sealed questions of learners. Round 16 measured 55% on 7,371 public questions and showed with a model
why no rule of this size can reach 90% there: of the notes her router finds for public questions, one in seven is
right. The same model said where the gate could be met: on questions about the course.

That had been worked out from questions the developer wrote from the notes' own words, and a developer who knows
the notes asks what the notes answer. The plan of 19 December gave two ways out: classmates write the questions,
or another assistant does, from the course list alone. The owner was asked three times and said to go on without
him. So this round took the second way with what was at hand.

## 2. How the questions were made

Everything was fixed in [the guide](round17-guide.md) before the first request, and the guide's SHA-256 opens
[the ledger](round17/ledger.json).

- **Who wrote them.** The web search assistant among the developer's tools: an answer engine that writes from
  what it finds on the web. It was given a prompt with lesson titles and nothing else. It has not seen her notes,
  the questions her notes declare, or any question of an earlier round.
- **The prompt** is the one of the plan, for one student and one part of the course at a time: write 25 questions
  this student would type to the assistant while taking these lessons, short, in their own words, with a few
  typos, one a line.
- **The course in pieces.** The 401 lesson titles of `docs/CURRICULUM.md`, shelf by shelf, in pieces of at most 24
  lessons: 22 pieces.
- **Six students,** one for each piece in turn: a first-year electronics student who has never programmed; one
  who has used an Arduino a little; a second-year who knows C; a second-year who knows Python; a hobbyist with
  years of Arduino; a computer science student who knows Rust on a PC and is new to electronics.
- **Sealed.** The agent sent the 22 requests and saved every reply without reading it. The collector printed
  counts only. Both programs answered before a single question was read.
- **A second pass.** The guide said: if she gives fewer than 60 answers, collect a second pass with the students
  shifted by three. She gave 55 to the first 547 questions, so 538 more were collected (12 repeats dropped). The
  rule looks at the count of answers only, never at a grade.

One trial request came first, about lessons on spreadsheets, to see whether the assistant writes such a list at
all. It did, in two seconds. That reply was read. No reply about the course was.

A flaw in the rules, found from the counts: a line that holds "http" was to be dropped, to keep links out. It
also drops a question that names HTTP. Two lines went that way. The rule stood as written, so questions that name
HTTP are not in this measurement.

## 3. The run and the grading

Both programs answered every question once with `liyab-check ask-each`, for the ESP32-C3 SuperMini with its first
example as the sketch, as in every sealed run.

On one sheet went all 106 answers of the committed program and 60 of the 578 that only Round 13 gives, drawn with
a seed. The sheet was graded twice in two seeded orders, with no word of which program gave an answer and no
number: helpful, off the point or misleading, by the rubric of Round 11. In the second pass a reply that had
come up already was shown by its title. An answer counts as helpful only when both passes say so. The two
passes agree on 164 of the 166.

## 4. What was measured

| | Round 13 (by the words alone) | As committed (the gate of meaning on) |
|---|---:|---:|
| Questions | 1,085 | 1,085 |
| Answers | 684 (63%) | 106 (9.8%) |
| Answers that help | about 316 | 95 |
| Answers that do not help | about 368 (34 in a hundred questions) | 11 (1.0 in a hundred) |
| Share of the answers that help | about 46% | **89.6%** (95% interval 82 to 95%) |
| Stops | 401 | 979, of which 972 offer something to press |

Round 13's numbers are estimates: its answers are the 105 the committed program gives unchanged, and the 578 it
alone gives, of which 60 were graded (23 helpful, 38%, interval 26 to 52%).

What she answered with: 97 notes (89 helpful), seven words about the open sketch or the build (4), one program of
the coach (1) and one explained error code (1). The script's table counts the note on why an LED needs a
resistor among the words about the sketch, because its name begins with `led-`; the counts here put it right.

| Shelf | Questions | Round 13 answers | She answers | Helpful | Neither answers |
|---|---:|---:|---:|---:|---:|
| Start here | 50 | 36 | 6 | 6 | 14 |
| The window, part by part | 50 | 44 | 9 | 8 | 6 |
| The Liyab libraries | 49 | 31 | 5 | 4 | 18 |
| Rust from nothing, on a chip | 100 | 68 | 16 | 16 | 32 |
| How a microcontroller works | 98 | 57 | 11 | 9 | 41 |
| Pins, buses and parts, one by one | 148 | 86 | 13 | 10 | 62 |
| The ESP32 and the internet of things | 197 | 121 | 14 | 12 | 76 |
| Async and Embassy | 98 | 52 | 8 | 8 | 46 |
| Board by board | 97 | 70 | 11 | 11 | 27 |
| Tools, and finding what is wrong | 50 | 34 | 3 | 3 | 16 |
| Writing drivers and libraries | 50 | 28 | 2 | 2 | 22 |
| Mastery | 98 | 57 | 8 | 6 | 41 |
| All | 1,085 | 684 | 106 | 95 | 401 |

By student, helpful of her answers: 29 of 31, 19 of 20, 12 of 14, 8 of 9, 18 of 21 and 9 of 11. The beginner who
has never programmed gets the most answers. The student who knows Python gets the fewest: 9 to 199 questions.

## 5. The model of study 26, with these numbers

Study 26 wrote the share of right answers as

\[ p = \frac{\pi T}{\pi T + (1-\pi) F} \]

where \(\pi\) is the share of the answers found by words that are right, \(T\) the share of the right ones the
gate lets through and \(F\) the share of the wrong ones it lets through.

Here \(\pi = 316/684 = 0.46\), \(T = 94/316 = 0.30\) and \(F = 11/368 = 0.030\), so \(T/F = 10\) and

\[ p = \frac{0.46 \times 0.30}{0.46 \times 0.30 + 0.54 \times 0.030} = 0.895 \]

which is the measured share but for rounding, as it must be. What the model adds is what a gate needs at this
\(\pi\):

\[ \frac{T}{F} \ge \frac{9\,(1-\pi)}{\pi} = 10.5 \text{ for nine in ten}, \qquad \frac{T}{F} \ge \frac{19\,(1-\pi)}{\pi} = 22 \text{ for nineteen in twenty.} \]

The gate has 10. On public questions, where \(\pi = 0.14\), nine in ten needed 56.

**Where the prediction was wrong.** Study 26 said about 95% "with four notes in five right". The gate behaved as
measured there. The base rate did not: an assistant asked to imagine students asks many things her notes do not
hold, and under half of what the words find is right (0.46), not four in five. A guess about \(\pi\) is not a
measurement of it.

## 6. The eleven answers that do not help

| What she said | The question | Why it does not help |
|---|---|---|
| The note on registers | what is a memory map | On the subject, without the thing asked. |
| The note on PWM | how do i use a servo with pwm | Says a servo reads the on time, not what to send it. |
| The note on panics | how do I write a panic handler | Says what the handler does, not how to write one. |
| The note on the BOOT button | what is a bootloader and how do i write one? | A sentence on what it is, nothing on writing one. |
| The note on sharing with an interrupt | what does static mut actually do and why is it always unsafe | Says to avoid it, not what it is or why. |
| The note on SPI | is spi the same as i2c | A comparison, answered by a note on one side. |
| The note on servos | why is my servo jittering when i turn the knob | Helpful in one pass, off in the other: it speaks of power, not of jitter. |
| The recipe for a press that switches the light | why does my led turn on when i press the button? | A recipe given to a question that asks why. |
| "Press Verify first" | why does the build say no main | The student has an error already. |
| "Press Verify first" | why did my build fail with a partition error? | The same. |
| The light of the board | how do i turn on a led when the room is dark? | She took a question about a light sensor for one about the board's light. |

Three things stand out.

- **Seven are notes on the right subject that lack the thing asked,** as on public questions. Nearness does not
  tell them apart: the eight notes that do not help came in between 0.83 and 0.96, among 89 helpful ones from 0.82
  up. A higher bar would not have mended it: at 0.90 she keeps 46 notes, 44 helpful.
- **Three are words about the open sketch or the build.** Their own bar is 0.60, and Round 16 already found it
  wrong twice of twice on public questions. In Liyab's window a failed build comes with its error, and she
  explains that error. The run has no build behind a question, so she can only say "Press Verify first". Two of
  the three are of that kind.
- **One is a comparison** that the rule of Round 11 does not know as one ("is X the same as Y").

## 7. What the gate costs here

She sets aside 578 answers Round 13 gives: 419 notes, 112 lesson steps, 27 words about the sketch, 12 crate cards
and 8 explained error codes. Of the 60 graded, 23 would have helped: 21 of 44 notes, 2 of 12 lesson steps and
none of 4 words about the sketch.

So of every hundred questions from the course she now gives 9 answers that help and 1 that does not, where Round
13 gave 29 and 34. For about 18 more the note that would have helped is the first button under "I have no note on
that yet". That is the trade the owner's gate asks for, and the picture shows it.

**The bar cannot buy the answers back.** Of the 419 notes set aside, 67 came within 0.75 to 0.82 of a declared
question, 70 within 0.70 to 0.75, 122 within 0.60 to 0.70 and 152 under 0.60. In the graded sample the notes that
would have helped are spread over all of it (2 of 5, 8 of 11, 4 of 11 and 7 of 16). Lowering `STANDS` to 0.75
would add about 67 answers of which perhaps half help, and take the share far under nine in ten.

**What she has nothing for.** 401 questions get no answer from either program. A sample of them: what a last will
is in MQTT, the difference between GAP and GATT, whether BLE and Wi-Fi run at the same time, why the RMT
peripheral suits LED strips, what a heap is and why it costs, whether a variable can be shadowed to change its
type, where methods of a struct are written, why the compiler says "use of moved value" for a pin. The lessons
teach all of these. Her notes do not hold them yet.

## 8. What is not claimed

- **These are not students' questions.** An assistant that is shown lesson titles asks about what the titles
  name, in tidy sentences. Students also ask about what goes wrong on their desk, and less clearly. The result
  stands for course questions written by an assistant and wants confirming with questions classmates write.
- **One developer graded,** blind as to which program answered, twice. Several answers are close calls: a note
  that answers the first half of a two-part question was graded helpful; a lesson's first step that names the
  right lesson without the thing asked was graded off. A stricter grader would land a few points lower.
- **The share sits on the line.** 95 of 106 is 89.6%; 96 would be 90.6%. The interval, 82 to 95%, is the honest
  statement. One answer was helpful in one pass and off in the other, and the rule counts it as not helpful.
- **No build stands behind a question.** In the window she sees the compiler's error. Here she does not.
- **Questions that name HTTP are missing,** by the flaw of section 2.
- The questions are read now. From here on they are development questions.

## 9. Next

1. **Mend what two rounds now name.** Words about the open sketch and the build get the gate of meaning too, in
   place of their bar of 0.60. A question that asks how to write or make a thing is not answered by a note that
   only says what the thing is. "The same as" is a comparison. A word of the libraries is not explained wherever
   it stands (Round 16). Then measure again on a new set made by the same rule, with the students shifted by one,
   and let that result stand whatever it is.
2. **Write the notes students ask for.** The 401 questions nobody answers and the 578 she sets aside are a list
   of what the course's students ask, sorted by shelf (`round17/questions.tsv`). Each new note needs its facts
   from a source, the questions it declares, and its recording.
3. **Classmates' questions,** when the owner can get them, as the confirmation this round cannot give.

## Files

`docs/research/round17-guide.md` (the rules, fixed first), `docs/research/round17/` (the ledger, the collector,
the grader, the 1,085 questions with what each program did, the 166 graded answers, the result, the script of
the picture), `docs/pictures/lia-round17.png`. The replies of the assistant and of both programs stay in the
working folder; the ledger holds their SHA-256.
