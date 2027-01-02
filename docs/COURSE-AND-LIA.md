# Liyab IDE: course and coaching preview

Created by Jan Clyde T. Talosig

## What a student gets

All 401 titles in the original plan have teaching content, and seven lessons came later. The
174 full lessons are joined by 234 short workshops. They are not 234 new hardware drivers. Each workshop
has an explanation, a worked example, a prediction with three choices and feedback, and
a transfer exercise. 62 include a runnable calculation or state model, explicitly labeled
as such. These measure no physical signals. The remaining workshops use diagrams, reading,
reasoning, design or bench-planning exercises. In total: 408 lessons, 2,489 steps and 391 quizzes.

| Shelf | Full lessons | Workshops | Rust models in them | Quizzes in all |
|---|---:|---:|---:|---:|
| Start here | 5 | 5 | 1 | 10 |
| The window, part by part | 21 | 1 | 0 | 10 |
| The Liyab libraries | 18 | 3 | 3 | 16 |
| Rust from nothing, on a chip | 27 | 8 | 5 | 35 |
| How a microcontroller works | 5 | 25 | 10 | 30 |
| Pins, buses and parts, one by one | 59 | 12 | 4 | 71 |
| The ESP32 and the internet of things | 24 | 64 | 22 | 88 |
| Async and Embassy | 9 | 16 | 0 | 25 |
| Board by board | 6 | 37 | 9 | 43 |
| Tools, and finding what is wrong | 0 | 22 | 1 | 22 |
| Writing drivers and libraries | 0 | 15 | 4 | 15 |
| Mastery | 0 | 26 | 3 | 26 |

### A route from zero to an independent project

1. **Start and navigate.** Use a known board profile. Trace Verify versus Upload, read a
   pin map, identify ground and a suitable resistor. Demonstrate saving a copy and stopping
   in the learning debugger. A physical board is not needed for the desktop exercises.
2. **Use the kit.** Read a knob, distinguish a missing measurement from zero and model a
   light without blocking a button. Compare whole and smaller units. Explain two or more
   independent schedules before adding a network service.
3. **Read Rust and the chip.** Explain ownership, error paths, integer ranges, startup,
   peripherals and interrupt handling. Annotate one generated manifest and one memory map.
4. **Choose hardware.** Use the selected board's pin map and actual chip manual. Study
   unsupported boards on paper. A lesson about a particular chip does not change its
   toolchain, wiring, target support or upload status.
5. **Build an IoT pipeline.** Separate link, address, transport, message, data validation
   and presentation. First run the sample-rate calculation in the WebSocket graph workshop.
   Then draw connection, disconnect, backpressure and recovery states. The end-to-end
   application needs a transport implementation and authorized network testing.
6. **Design and verify.** Write a portable conversion, exercise a mock bus and a timing
   model, identify the failure modes, and justify the selected memory and recovery policy.
   A capstone should include a test matrix with evidence, not only a successful compile.

### What is voiced

The course has 2,489 narrated steps, including 936 workshop steps. The 3,055 clips in the
local bank also include 613 Ask lines and 40 short reactions. The UI still says Read if
an installation lacks a recording. A rendering check includes decoding, matching the
captions and checking the measured recognition records. That is not a human listening test.
Generated numbers and code appear on screen. The corresponding recorded explanation
teaches the method; Lia does not invent audio for numbers she has not recorded.

## What Lia learns

There are two cooperating systems. The original tutor retrieves notes, compiler explanations,
lesson steps and library signatures. The Rust coach fits three offline classifiers from
reviewed labeled questions, using weighted words and neighboring word pairs. It computes
class centroids once per process. It has no network API, GPU dependency or background upload.
The models propose an intent, timer role or edit. Checked values and Rust builders control the
code. Some unambiguous forms are parsed directly. This is not a general language model and
a classifier result is not a correctness guarantee.

Try these on a compatible board profile:

- Blink exactly 7 times with 125 ms on and 375 ms off.
- Set my onboard NeoPixel to dim blue on the RP2040-Zero.
- Make the LED green at 1 Hz for 8 seconds.
- Print 42 as uppercase hexadecimal.
- Compare meter.milAmps() and meter.microAmps().
- Explain dec(42) versus temperature.dec().
- Sample analog every 100 ms and toggle the LED every 650 ms while checking a button.
- Send a sensor reading every 250 ms over a WebSocket from an ESP32-C3.

The WebSocket answer is the sampling and binary payload stage for an existing connection.
The transport callback must be supplied by the application. It is not a Wi-Fi setup, browser
handshake, complete WebSocket implementation or a tested network deployment. Lia asks for
missing details. A whole-loop answer is not silently inserted inside an existing loop.
Use the editor's Verify action before deploying any code. Timing in these examples is
nominal. Real I/O, pin selection, USB logging, clock drift and scheduling can affect it.

## Round 3: building a complete sketch

Choose the **ESP32-C3 Super Mini** profile and ask:

> Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V and off below
> 1.7 V. Report the average every 500 ms. Use the button to pause and resume.

The answer has a **New sketch** button above the code. It uses an exclusive new file
in the sketchbook. It respects unsaved changes and the selected board. A lesson has to
be closed first. Opening the proposal neither builds it nor writes to a device. Inspect
it, check the wiring and press Verify. A fragment such as the WebSocket callback does
not qualify for that button. It needs a real transport and a connection policy.

What to look for in this example:

1. The sampler and reporter use different clocks. A 20 Hz sensor is sampled every 50 ms,
   not used as the LED frequency. Times that cannot be represented without rounding
   are rejected or require a different timing layer.
2. A bounded ring holds the most recent readings. The sum uses a wider integer. While the
   ring fills, division is by the number of actual readings, not by a zero-padded window.
3. The LED changes state only when it crosses the specified high or low limit. Equality
   and the space between the limits keep the current state. A heartbeat and an alarm
   cannot independently control the same light.
4. Raw button readings and the time of the last transition produce one stable press.
   The ordinary kit method `was_pressed()` waits while contacts settle. The concurrent
   code uses `is_pressed()` instead so the timing loop does not sleep on an edge.
5. A pause freezes sampling and reporting without clearing the history or the LED state.
   A held button does not toggle repeatedly. Serial output, ADC conversion, GPIO writes
   and a physical switch still need bench timing checks.

Other probes: ask for a six-flash burst with 80 ms on, 220 ms off and the button still
responsive; `0x2A` printed as eight binary digits; or a 10-bit raw ADC code converted
against a 3300 mV reference. The latter is an endpoint model, not a claim about a real
pin's calibration. The stamped board name is a reminder to check the profile again.

### How training is separated from evaluation

The 270 labeled prompts in `crates/liyab-core/training/intents.tsv` cover 17 intent
families. A second set of 107 labeled phrases in `crates/liyab-core/training/timing.tsv`
teaches six roles: sampling, reporting, lamp, debounce, on and off. Rust fits separate
weighted centroids once per process. A trained time role proposes which action owns a
quantity. Units, the governing verb, board support, required input slots, contradictory
outputs and arithmetic limits are checked before code is emitted. The operation builders
are bounded Rust logic, not free-form token generation. The program wrapper takes only
reviewed generator outputs. No student source is spliced into a new file.

The held-out intent checks compared the same phrasing on the previous and new routers.
The original 33 queries moved from 32 to 33 matching labels. On 32 additional queries the
previous router matched 6 and the new router matched 30. Several new labels did not exist
before, so the latter comparison measures coverage as well as selection. The timing
classifier matched 25 of 26 independent phrases. Do not turn these small results into a
claim about general programming accuracy. The three misses are retained in the test set,
not copied into training.

The separate development challenge of 17 requests was used to find and correct defects.
Only one met all its checks before the changes. All 17 met the revised checks afterward.
Some require a clarification or board warning rather than runnable code. This is a
regression set, not an unbiased benchmark. The release harness also tests the actual
code by compiling the emitted functions and running closed, synthetic I/O scenarios.

## Round 4: revising a sensor plan

Use the high-voltage example above. You can open it using **New sketch** or keep the
proposal in Ask. When **Sensor plan** appears, try these as separate messages:

1. **Now change only the report interval to 1 second.** Compare the highlighted change
   with the old program. The editor still has its 500 ms timer. The proposed file uses
   1000 ms. Sampling at 20 ms and the two alarm levels are unchanged.
2. **Now change it to 50 ms.** Both the sample and the report have a timer. Lia should
   ask which setting you mean, not silently retime both. No sketch is offered here.
3. **Change the sampling rate to 40 Hz.** Check the new 25 ms sample period and the
   unchanged 1000 ms report. The rejected turn did not erase the proposal.
4. **Use an 8-sample window instead.** The sketch now has eight buffer slots. The
   pause button, both limits, the sample period and the reporting interval stay intact.

![The proposed timer change alongside the unchanged editor](pictures/lia-practice.png)

**New sketch** creates a separate file. A proposal is not the student's current source:
manual edits to the open file are not merged. Keep those edits before switching files.
**Start fresh** clears the proposal, not the editor. A new question on an unrelated topic,
a switch to another file or a change of board also ends the plan. There is no saved chat
history used to train this feature. The earlier local list of unanswered questions is
separate and is never included automatically in the training data.

The follow-up feature supports one setting per turn: sample period, report period,
window size, debounce, heartbeat timing or a pair of alarm limits. For a heartbeat,
2 Hz means a light transition every 250 ms. A 2 Hz *toggle* means one change every
500 ms. Try an alarm **on below 800 mV and off above 1.4 V** to reverse the polarity.
Use absolute settings. This is not an editor for arbitrary programs. It does not
substitute an Internet connection or new sensor driver for an unsupported request.

The third offline classifier fits 120 additional reviewed utterances in eight classes
from `crates/liyab-core/training/revisions.tsv`. Six are settings, two are ambiguous
requests and fresh topics. It matched 29 of 32 held-out labels. The classifier proposes a
field; the code checks explicit names, units, device, range and conflicting jobs. Only
validated numeric values and choices for the previous proposal are carried into this
calculation. No generated chat text is compiled as a new instruction. See the [test
record](TESTS.md) for misses and the actual traces.

To repeat a conversation from the terminal after a default local release build:

```powershell
.\target\release\liyab-check.exe ask "Sample analog every 20 ms and report every 500 ms" --board esp32-c3-supermini --then "Change only the report interval to 1 second."
```

Repeat `--then` to chain revisions. Add `--practice` to print a complete starter. This
option reports an error for clarifications and incomplete fragments. It never uploads.

## Round 5: check the program Lia actually proposes

Try **Blink 5 times with 38 ms off then 12 ms on**. The light should first be on for
12 ms and then off for 38 ms, even though the question gave the off time first. Looking
only at the total duration misses inverted phases. Try a request for GPIO12 or two
conflicting on times as well. Lia should not silently give you a different program.

The current tutor still fits the three supervised classifiers above. The new offline
[distillation study](research/14-lia-distillation-and-correctness.md) compares them
with a teacher and three candidate students using project examples only. The distilled
student did worse and was not adopted. The 185 classification probes and 60 final-answer
checks are different tests. All 60 answer checks passed in development. Eight raw routing
mistakes remained in that round. [Verification](VERIFICATION.md) reports them separately and keeps
v0.1.0 on hold. These are regression checks, not a promise about the next question.

## Round 6: finishing a request together

With **Sensor plan** active, ask **Change it to 50 ms.** Choose **Sample** or **Report**
in the reply. Only timers in that plan appear. A monitor with a button can also offer
**Debounce**. A monitor with a heartbeat can offer **LED toggle**. An alarm that uses the
LED is not a heartbeat. These buttons answer the question, not the editor's Save button.

Lia can also ask for just the time: **Change the reporting interval**, then **0.25 s**.
Check that the proposed report is now 250 ms and the sample clock did not change.
Only one missing timer detail carries over to the next message. **Cancel** drops it and
keeps the previous plan. **Start fresh** forgets the plan. For a different board or a
new feature, describe the full project again. Review and Verify any offered practice
sketch. The prototype cannot answer every possible coding or hardware question.

At round 6 the three offline classifiers used 643 authored training examples. The 185 earlier
routing tests all matched. Five of the additional 93 did not. That build asked for the
missing details on those five rather than proposing code, but the wrong labels were still
release blockers. The separate 60 answer and 76 dialogue checks passed. The
[research, mathematical model and remaining failures](research/15-lia-clarification-and-reliability.md)
explain why sorting by a score is not enough. No trial student replaced the runtime.

## Round 7: ask for the missing evidence

If you ask for the voltage of a raw ADC count, the number of bits is not enough.
Give the full-scale reference with units, the raw count and resolution together.
Lia now asks for that reference instead of substituting a general ADC example in the
checked cases. With a monitor proposal, a window needs a whole sample count, not
another kind of unit. A conditional alarm change cannot become an unconditional
one just because two voltage levels appear in the request.

The round 7 runtime fitted 735 supervised rows. Both sides of 32 development pairs
matched. On a separate set of 62 questions written after the router was fixed,
61 matched instead of the previous 58. At that point case 31 still went to the wrong topic;
the separate clarification test passes but cannot cancel that miss. v0.1.0 is held.
No experimental student was adopted. See the [round 7 study](research/16-lia-training-and-transfer.md)
and [transfer handbook](research/README.md) for the full comparison and limitations.

## Round 8: what quantity does that number represent?

For an unsigned ADC exercise, Ask can now retain a raw count, resolution and
full-scale voltage across short replies on the same board. Ask “What is the voltage
represented by count 412 at 10 bit resolution?” then “2.5 V”. Lia should ask for the
reference before giving 1007 mV in this endpoint model. Cancel to drop the pending
values. No real calibration, automatic sketch edit or upload is implied. A conversion
of 450 uA to mA needs no new sketch. Asking to poll a key during a flash sequence
must not silently produce a blocking delay.

The task classifier, timer classifier and follow-up classifier now use 795 supervised
rows altogether. The earlier 404 routes, including case 31, passed. The 20 new
boundary pairs passed. Three of 51 later intents still missed. A separate phrasing
study found six unnecessary stops. These are release blockers. The [round 8 record](research/18-lia-numeric-reliability.md)
separates code checks from first-exposure outcomes and documents the experiments,
including why the trial students and the phrasing rewrite are not in the runtime.

## Round 9: answer what was asked

Ask "My 7-bit ADC gave me 53 counts. Vref is 1.536 V. How many mV is that?" and Lia
answers 641 mV in the same unsigned endpoint model. Add "isn't", "or 54", a missing unit
or "and blink the LED" and she still stops without code. A question that names a part
but asks something else of it ("smoothing hx711 readings", "is the dht22 more accurate
than the bme280") no longer gets the part card, and a question about a circuit part
("just a capacitor to debounce a button") gets the debounce note instead of a program.
When a question names something her best note never mentions, she says she has no note
and offers the nearest ones. The three Round 8 topic misses now match.

For the first time Lia answered 104 question titles written by other people on Stack
Exchange, labelled before she saw them. On the 65 kept sealed until the candidate was
frozen, 11 answers were helpful, 39 were honest stops, 12 were off-target and 3 were
misleading (previously 11, 31, 20 and 3). Her topic choice was right for about two
thirds of real titles, against 100 percent on the developer's own questions. Every
earlier check still passes; one new topic specification and 24 graded field answers
still block release. The [round 9 study](research/19-lia-field-evaluation.md) lists
every failure, its cause and the Round 10 plan.

## Round 10: keys written first

"Blink the onboard LED 3 times then stop" now gets blinking a number of times, not the pin
of the light. "What is the purpose of a 330 ohm resistor on the data line" is no longer read
as line 330 of the sketch, and "Running 10 LED strips from a 24V supply with buck converters"
is no longer asked for two alarm limits. "de-bouncing" is read as "debouncing", "minimal" is
not taken for the topic, and in a near tie between two notes the clear coaching topic wins.
105 new ways to ask reach 31 existing notes, and the note on printing values shows `{:.2}`.
"Four quick LED flashes with a half second gap while checking the button" is a burst at last:
a newer cue supersedes two older ones for the current fit, while every older fit still
replays. Two training labels were corrected in the open, with reasons, in
`crates/liyab-core/training/corrections.tsv`.

Lia answered 129 new titles from Stack Exchange, each with a key of acceptable answers
written before she saw it. On the 89 kept sealed, 16 answers were helpful, 56 honest stops,
13 off-target and 4 misleading (the Round 9 candidate: 12, 58, 14 and 5). The key and the
reading grade agree on 91 percent of answers (kappa 0.85). Two of the remaining failures
came from new phrasings that promised more than their notes say. Every earlier check still
passes; 17 sealed answers and 20 Round 9 answers still block release. The
[round 10 study](research/20-lia-answer-keys.md) lists them with their causes and the
Round 11 plan.

## Round 11: question frames and subject words

"Relay vs transistor for a small motor" no longer gets the note on a transistor alone, and
"12V vs 24V LED strip efficiency" is no longer asked for two alarm limits: a question that
compares, asks for two things at once or asks for a recommendation is answered only by a note
that speaks of the same frame. Eight general notes (relay, MAC address, Arduino words, offline
use, C and Rust, decoupling, why Rust, boot mode) answer only questions that name their subject,
so "AC current sensor for a fridge" no longer gets wiring for a relay. A note that stands in for
a vetoed one must speak what the first was found by. Three phrasings that promised more than
their notes say were removed.

Lia answered 140 new titles, keyed before she saw them and graded with a written rubric. On the
97 kept sealed, 10 answers were helpful, 61 honest stops, 21 off-target and 5 misleading (the
Round 10 candidate: 12, 58, 21 and 6). Only three answers changed. Thirteen earlier unsafe field
answers became honest stops and every earlier check still passes. A learned abstention check was
tried and not kept. The main finding: in 7 of the 12 sealed answers from the right topic note,
the note did not answer the specific thing asked. The
[round 11 study](research/21-lia-question-frames.md) lists every case and the Round 12 plan.

## Round 12: answer types and figures with sources

"How much current can an ESP32-C3 pin source?" is now answered with the number, its unit and
where it comes from: a figure for the chip in front of the student, read from its datasheet and
shown under what she says. A question that asks for a number (how many, how much current, which
resistor, what frequency) is answered only by a note that gives a number of that kind; otherwise
she stops. Eighteen figures were added for the ESP32-C3, RP2040 and STM32F103 (pull-ups, pin
current, ADC ranges and the ADC2 conflict with Wi-Fi, interrupt pins, I2C pull-ups, EEPROM and
flash endurance, flyback diodes). "VS Code" is a name, not a comparison, and a recipe no longer
answers a question that reports a fault, such as "Servo won't stop rotating".

Lia answered 127 new titles, keyed before she saw them with a stricter key. On the 92 kept
sealed, 1 answer was helpful, 70 honest stops, 15 off-target and 6 misleading (the Round 11
candidate: 1, 59, 23 and 9). Eleven unsafe answers became honest stops and none went the other
way; on the 28 questions that ask for a number, unsafe answers fell from 10 to 1. She is safer,
not more helpful. The [round 12 study](research/22-lia-answer-types.md) lists the remaining 21
and the Round 13 plan.

## Round 13: name the thing

A note or a lesson step now answers only when it speaks of at least one thing the question names:
SPI, an OLED, EEPROM, `static`, MQTT, and not words such as value, pin or time. "ESP32 IR remote"
no longer gets the note on Ohm's law. Eight notes were written for aspects that earlier questions
had asked about: serial speeds, flash wear, why an LED needs a resistor, negative voltages,
`static` in Rust, several SPI parts on one bus, power and wiring for an LED strip, and which
switch suits which load.

Lia answered 128 new titles, keyed before she saw them. On the 91 kept sealed, 8 answers were
helpful, 69 honest stops, 13 off-target and 1 misleading (the Round 12 candidate: 8, 65, 13 and
5). Of the answers she gave, 64% still did not help. None of the eight new notes reached a sealed
question. See the [round 13 study](research/23-lia-named-things.md).

## Rounds 14 and 15: two judges that were built and not used

Round 14 had every note declare the questions it answers, in its own words, and gave Lia a small
sentence encoder (all-MiniLM-L6-v2, 45 MB, running in Rust inside Liyab, offline). It measures
how near a student's question comes to the questions a note declares. No rule built on it reached
nine helpful answers in ten on development questions without breaking earlier tests, so the gate
was built and left off ([round 14 study](research/24-lia-declared-points.md)).

Round 15 trained a second small network to read a question and a note together and say whether
the note answers the question. It learned from 2,296 questions written out of the notes' own
words. It was right where it was surest and nearly blind elsewhere, and at its bar 32 of 59
earlier tests failed. It was not adopted and no checker file ships
([round 15 study](research/25-lia-note-checker.md)).

## Round 16: say a note only when the question means it

Since Round 16 the gate is on. A note that Lia finds by the words of a question is said only when
the question comes near a question that note declares, and is of the same kind: a question that
tells of a fault is not answered by a note that says what a part is. Otherwise she says "I have
no note on that yet" and puts that note first among the buttons under her reply, so it is one
press away. Programs from the coach and sums with units are given as before.

This was measured once on 7,371 questions that other people posted and nobody had read. The
Round 13 program gave 1,413 answers, of which about 1,300 did not help. With the gate she gives
75 answers: 41 help and 34 do not, which is 0.46% of the questions. The owner's bar for release,
nine helpful answers in ten, is not met on such questions (41 of 75). The
[round 16 study](research/26-lia-two-signals.md) shows with a model why no judge tried so far can
meet it there: of the notes her router finds for public questions one in seven is right, so a
judge would have to let through 56 times as large a share of the right notes as of the wrong
ones. The judges that were tried separate the two far less well (an AUC of about 0.70, where
about 0.93 is needed).

What it costs: on 829 plain questions written from her own notes she now says the right note
for 344 (480 before) and offers it as a button under 312 of her stops. Counting an offered note
as found, the right note is in front of the student for 79% of them, against 58% said before.
She says less, and what she says is wrong about a tenth as often.

## Round 17: questions from the course, written by another assistant

Nothing of Lia changed in this round. It asked how she does on questions about the course that the developer did
not write. Another assistant was given the titles of the lessons, a part of the course at a time, and one of six
kinds of student, and wrote 1,085 questions. They were saved unread and she answered them once.

She gives 106 answers, and 95 of them help: 89.6%, one answer short of the owner's nine in ten. Her answers that
do not help are one in a hundred questions; without the gate they would be 34 in a hundred. The other side of
that: she answers one question in ten, puts the note that would have helped first among the buttons for about two
more, and for more than a third of the questions she has no note at all. Students ask what a last will is in
MQTT, whether BLE and Wi-Fi run together, where the methods of a struct are written. The lessons teach these, and
her notes do not hold them yet. See the [round 17 study](research/27-lia-course-questions.md).

## Round 18: mends, and the same measure again

What Lia says by looking at the open sketch and board (the pin of the light, the timing, a walk through the
program) is now given only when the question means one of the ways of asking for it, by the same bar as her notes.
"What destroys a LED in the reverse direction?" is no longer answered with the pin of the board's light. A recipe
is not given to a question that asks why. And 154 questions of Round 17 that one of her notes answers are now
questions that note declares, so she says the note where she used to offer it.

Measured again on 533 new questions from the course, written the same way: 64 answers, 56 helpful, 87.5%. The
program before the mends gives 52 answers to the same questions, 45 helpful. So she answers a little more and is
right as often as before: about seven times in eight, a little under the owner's nine in ten. What keeps her
there is in her notes. Several are found for a thing they name and do not explain, such as what PAC stands for or
how a register is read. See the [round 18 study](research/28-lia-mends-and-a-second-set.md).

## Round 19: notes that say what they claim

Every one of Lia's notes was read once, beside the ways it is asked for and the questions of Rounds 17 and 18 that
had found it and that it had not answered. Three things were done with what the reading showed.

Thirty-one notes gained what was asked of them: what PAC stands for, how a register is read, why a servo twitches,
why `static mut` is unsafe, the difference between BOOT and reset. Thirty-eight notes are new, for what students
ask next: the panic handler a program must have, why a global variable will not do, what happens before main, the
linker's "region FLASH overflowed", a hard fault, a screen that stays dark, a DHT22 that will not read, a captive
portal, the last will in MQTT, whether Wi-Fi and Bluetooth run together. Each points to the lesson that goes
further, and each is recorded in her voice. And a note may now be found by a word without claiming to answer it:
asked how to save data to an SD card, she says that she has no note on that yet and offers the note on SPI, where
she used to tell what SPI is.

Measured on 2,528 new questions from the course, written the same way, with six more kinds of student: she gives 419
answers, one question in six where it was one in ten. Of the 320 that were graded, 311 help: 97%. The program before
the mends gives 239 answers to the same questions, and about 91% of them help. That is over the owner's nine in ten
for the first time. It was graded by the developer who wrote the notes, and 29 of the helpful answers are close
calls: with half of those counted against her it is 92.5%. No second reader has checked it yet. On questions that
other people post in public she is where she was. See the [round 19 study](research/29-lia-notes-that-say.md).

## Round 20: she weighs the signs, asks back, and knows her lessons

She had been right when she spoke, and she hardly spoke. This round made three things of that, in three days.

**She has words for an error.** When a sketch does not build she names the slip in plain words and writes the line anew. That is
[study 30](research/30-what-goes-wrong-and-how-it-is-said.md).

**She has three replies in place of two.** She says a note when she is sure, asks which of up to three is meant when she is fairly
sure, and says that she has none otherwise. How sure she is comes from 35 signs that a small net weighs. It learned that from the
grades a large language model gave to more than 120,000 pairs of a question and a note, on this computer and once; no such model
is in the program. 306 notes were written for what nobody had a note for, and at the end of the round there were 635.

**She knows her lessons.** Where no note is sure, the lesson that speaks of the thing stands beside what she offers, and opens at the
step that does.

Measured twice on questions of people who had not taken part, each time with the program frozen first:

| Of 100 questions | Released program | First set, 2,208 | Second set, 2,069 |
|---|---|---|---|
| a note at once | 16 and 9 | 29 | 25 |
| of these notes, how many help | 79 % and 82 % | 85 % | 87 % |
| a note that helps, at once or one press away | 39 to 49, 40 to 56 | 59 to 71 | 68 to 81 |

The goal that had been set, 40 answered at once with 90 % of them helping, was not met. The questions are a language model's and
not real students'. See the [round 20 study](research/31-lia-weighs-the-signs.md).

## Round 21: a second reader, and what people ask

**She reads the question and the note together before she says it.** The net of Round 20 sees that a note is about the same thing. It does not
see that the note leaves out what was asked. A second network of 23 MB does. It was taught on half a million of the teacher's grades, on the
graphics card of the laptop, and a line weighs its word beside the net's. An answer is worked out beside the window, which goes on moving.

**176 more notes, for what people ask and no lesson is called after.** A language model was asked to type as eighty-eight people would: a farmer
with a fish pond, a girl of eleven, a retired seaman, an engineer who comes from C. One question in four had no good note. The largest groups of
those were written for: which pin to take, something at a time of day, a scale, a door lock, which kit to buy. She has 811 notes now, 62 of
them with lines to put into the sketch.

**What the program can look up, she looks up.** "What is pin 5" and "where is ground" are read off the board that is chosen. "An error on line 12"
gets the error that is open. A question in Bisaya is read as English, as one in Tagalog is.

**She stops at what she is not for.** 2,095 questions that have lost their way (a crate of mangoes, rust on a car, a broken phone) are part of what
she learned. Of such questions that she had never seen she says a note to 1 in 100, asks which is meant in 18, and stops at 81. Before, it was 2, 28 and 70.

**Measured on 1,944 questions nobody had read,** the program frozen first, and every note that was said read by hand:

| Of 100 questions | Released program | 25 December | 26 December |
|---|---|---|---|
| a note at once | 4 | 13 | 34 |
| of these notes, how many give the thing asked | 75 % | 77 % | 75 % |
| the right note at once | 3 | 10 | **25** |

For another 32 of 100 the right note is among those she asks about. The goal, 40 at once with 90 % of them helping, is not met. See the
[round 21 study](research/32-what-people-ask.md).

## Round 22: she says what was asked

**Her teacher was taught first.** On the third set 75 of 100 of her notes had given the thing asked, and the large model that had taught her called 90 of the same
100 helping. So she had learned to pick the notes that model is too kind to. Now it has to answer a question itself and then compare four notes, and its word is
fitted to 2,652 pairs that were read one by one. Her judge and her net learned from 36,910 questions that were compared like that.

**She had a gap where nobody looked.** "My upload failed", "which pin for the sensor", "why did my program crash": the plainest sentences had no note of their own, and
the kind grades had hidden it. She has 890 notes now, 48 of them for those.

**What stands in a table she reads from a table.** How 121 parts are wired to the pins of your own board, with their code. What `Serial.begin`, `std::vector` or
`time.sleep` is in Rust. What an error number means, what an abbreviation stands for, how much RAM your chip has and which page of the datasheet says so. And she
works things out, with every step: the resistor for an LED, a voltage divider, how long a battery lasts, a number in binary.

**Measured on 1,991 questions nobody had read,** the program frozen first, and every answer read without knowing which program had given it:

| Of 100 questions | Released program | 25 December | This morning | Round 22 |
|---|---|---|---|---|
| answered at once | 6 | 14 | 37 | **40** |
| of these answers, how many give the thing asked | 74 % | 80 % | 80 % | **90 %** |
| the right answer at once | 4 | 11 | 30 | **36** |

For another 33 of 100 the right note is one press away, among the two or three she asks about. That is the goal that was set in Round 20, just reached. The
questions are a language model's, and the reader was the AI assistant that develops Liyab: what real students ask, and what a person says of the answers, is still
to be seen. See the [round 22 study](research/33-who-teaches-the-teacher.md).

## Round 23: when this happens, do that

**Most of what people type into such a box is a wish and no question.** "Beep when the door opens", "show the temperature on the OLED". A note about reed switches
does not help somebody who wants a program. So Lia takes a wish apart: what sets it off, what is done then, how often and for how long. For each of these pieces
she has the lines of the Liyab libraries, and out of them she writes the whole program, with the wires to the pins of your own board.

**She writes only what she has understood to the last word.** One word she does not know, and she gives a note or asks. A value nobody named, such as how dark dark
is, is said beside the program with the number that stands there, so that it can be changed.

**Measured on 388 wishes in the voice of twelve people, which nobody had read before** the program was frozen:

| Of 100 wishes | Round 22 | Round 23 |
|---|---|---|
| answered at once | 33 | **58** |
| of these, how many are the whole wish | 48 % | **75 %** |
| the whole wish at once | 16 | **44** |

Of the programs she put together 110 of 114 did all that was wished, and of her notes about half: a note explains, and a wish wants a program. The wishes are a
language model's, and the reader was the AI assistant that develops Liyab. See the [round 23 study](research/34-when-this-happens-do-that.md).

## Round 24: what only looks like a wish, and small programs

**More wishes, and more ways to say them.** At an hour of the day, until something happens, two things that must both be so, several lights, a word that is typed, a stepper that makes ten steps. "Keep the room cool" is a fan
that runs when it is warm. A slip of the keys is read as what was meant, in Tagalog and Bisaya as well as in English.

**She learned to leave alone what is no wish.** "My led wont blink" is trouble and no order to blink, and "how do I read a speed sensor" has nothing to do with the speed of a motor. That was found by asking her 125,000 real questions and reading
everything that was new.

**Small programs, for learning Rust itself.** "Find the lowest number in the array", "write a function that adds two numbers", "count down from ten": 153 of them, with the numbers of your request put in. Every one was compiled and run on a
computer, and prints what it should.

**Measured on 391 lines in the voice of twelve other people, which nobody had read before** the program was frozen:

| Of 100 lines | Round 23 | Round 24 |
|---|---|---|
| wishes for a board: answered at once | 56 | **67** |
| of these, how many are the whole wish | 74 % | **84 %** |
| the whole wish at once | 41 | **57** |
| small programs: answered at once | 37 | **50** |
| the whole thing at once | 24 | **37** |

The lines are a language model's, and the reader was the AI assistant that develops Liyab. See the [round 24 study](research/35-what-only-looks-like-a-wish.md).

## Round 25: a question goes on

**Nobody says the name twice.** "How do I use a servo?" "Can I use two?" "It shakes." "Give me the full code." Lia knows now what was asked before. She reads a short question once by
itself and once behind the one before it, and takes the surer reading. Over her answer stands what it goes on from.

**She can do more with an answer than say it.** Shorter, in simpler words, line by line, the whole sketch, slower, on another pin, on the Pico, with a relay instead: 27 such wishes are
known by a small judge of 12 KB, and the answer is worked out from the one before.

**What is asked next about a thing stands in a table.** How many servos one board can move, how far a motion sensor sees, why a DS18B20 says 85 degrees: 426 usual questions about 100
parts and 31 topics, 257 of them with words of their own. A question is compared only with those of its own thing.

**Measured on 120 second questions in the words of students,** drawn by a rule and read by nobody before the program was frozen:

| Of 120 | Round 24 | Round 25 |
|---|---|---|
| right at once | 30 | **74** |
| asked back, with the right one among the rows | 29 | 17 |
| on the subject, and not what was asked | 25 | 15 |
| wrong | 36 | 14 |

The questions are a language model's, and the reader was the AI assistant that develops Liyab. See the [round 25 study](research/37-a-question-goes-on.md).

### The first hour, and a class with its parts on the table

**The sets before had the wrong kind of question in them.** They came from language models and forums, and Lia was right at once in about 90 of 100. A class types five words: "servo and button code", "my stepper is not working",
"which sensor detects smoke". On the first reading of three such lists she was right at once in 49, 51 and 58 of 100.

**So each usual kind of question got a way of its own.** What a part is and how it works, for 109 parts. What measures a thing, for 47 things. Two parts in one breath, which become a program. A part that does not work. The library of a
part, and its pins. Some 4,000 plain sentences were declared for 330 notes as well, and 15 notes are new: 998 in all.

**"My best guess".** A note that is nearly sure is shown at once with an amber mark, and the others stand below it.

| Lab class, read once with the program frozen | right at once | offered | wrong or nothing |
|---|---|---|---|
| 1, 2 and 3, of 100 | 49, 51, 58 | 20 to 24 | 21 to 29 |
| 4, with all of this, of 100 | **72** | 18 | 10 |
| 5, a robot, a page of the board, and 30 of 80 in Taglish and Bisaya, of 100 | **84** | 11 | 5 |
| 6, a week of projects, read a day later | 63 | 29 | 8 |

The lists were written and graded by the AI assistant that develops Liyab. A real class will ask other things. See the [study](research/38-the-first-hour.md).

## Round 26: what people really type

**This time nobody wrote the questions.** A search box was asked what it suggests to 674 fixed beginnings about 48 parts, 40 subjects and 50 words of Rust, and that is what many people have typed before. 3,922 different questions were
dealt by a hash into three sealed lists and a rest to learn from.

**People name a subject and stop.** "esp32 uart code", "raspberry pi pico interrupt pins", "what is pwm in arduino". A part that is named alone had its card, and a subject had nothing: Lia asked back which of three notes was meant. Now 153
subjects lead to their note, and to another one where "pins", "not working" or "range" stands beside them.

**More of the usual kinds.** What is it, what does it do, what does it look like. Can it work without a board. "DHT11 not working with ESP32", where the board says where and not what. The pins of SPI and of the serial port, read off the
board that is chosen. 14 notes are new, 1,012 in all, and 70 rows on what is asked next, 32 words of Rust and two parts.

**Measured on two lists that stayed sealed until the program was frozen,** 180 questions that are about her subjects:

| Of 100 | Round 25 | Round 26 |
|---|---|---|
| right at once | 54 | **73** |
| asked back, with the right one among the rows | 22 | 9 |
| wrong or nothing | 24 | 17 |

The assistant that develops Liyab graded all of them. See the [round 26 study](research/39-what-people-type.md).

## Round 27: a harder search box

**The same box, asked with other beginnings.** 1,166 of them gave 5,334 questions that were not in the first pool. Of these Lia said one answer to 49 of 100, and the round before had ended at 69 on its own pool. So most of what had been learned were those questions, and little of what is behind them.

**Kinds that no note can hold got tables.** A list of 1,173 things, each with what it is and mostly when to take it: 966 parts, boards, tools and terms of the trade, and 207 words of a program. It answers "A or B", and "what is an IGBT" where no note does. How to find out whether a part is broken, for 136 parts. What a board can be fed with, how long it lasts on a battery, whether Linux runs on it. 418 words of Rust instead of 289, and a question about Rust is read in its plainest form, so that "rust add item to vector" and "how to append to a vector in rust" are one question.

**Measured on four lists that stayed sealed until the program was frozen,** 371 questions that are about her subjects:

| Of 100 | Round 26 | Round 27 |
|---|---|---|
| right at once | 54 | **75** |
| asked back, with the right one among the rows | 15 | 6 |
| wrong or nothing | 31 | 20 |

**What the examples promise is run.** The lines of 216 words of Rust run on a computer in each verification, and what the comments beside them say is compared with what is printed.

The assistant that develops Liyab graded all of them. See the [round 27 study](research/40-a-harder-search-box.md).

## Round 28: why she misses

**First the misses were read, all 142 of the lists of Round 27.** For 72 nothing was written that answers, 38 times she had it and only asked back, 21 times she picked another one, and 11 times a rule took the question. So perfect finding alone would have given 87 of 100.

**A new note got no chance.** The judge that says whether a note may be said had learned from notes with a history. A new note got 0.04 where it helps and an old one 0.61. A second judge for new notes gives them 0.62.

**The teacher writes answers now, and is not only asked for a verdict.** What people type and no note covers gets a short answer from a large language model, is read twice more with a strict eye, and goes into a bank: some 57,000 answers, asked in some 92,000 ways. She says one where no note of hers answers, and calls it what it is: something out of her notebook.

**A whole sentence is read by its heart,** and where she is not sure she shows her best guess, called one, with the others below it, in the place of a question back. A sentence with nothing of her world in it still gets none.

**Measured on lists that stayed sealed until the program was frozen,** right at once or as the best guess, of 100 questions that are about her subjects:

| List | Hers | Before | After |
|---|---:|---:|---:|
| Search words, four lists | 332 | 47 | **57** |
| Whole questions that people typed, two lists | 126 | 40 | **67** |
| The same with new beginnings and new things, two lists | 101 | 22 | **41** |
| Sentences of a class that a language model played | 100 | 41 | **63** |

It costs something: at 173 questions of the same lists that are none of hers she spoke 15 times before and 40 times now, mostly as a guess.

The assistant that develops Liyab graded all of them. See the [round 28 study](research/41-why-she-misses.md).

## Round 29: what is stored and what is chosen

**The bank grew where it was thin.** Electricity as a school teaches it, computers, C, Rust in general and whole projects: 91,253 answers now, asked in 127,746 ways. On a sealed list about the same things she came from 34 to 63 right of 100, and on one about other things from 30 to 34. Answers reach as far as the things they were written for.

**An answer that holds in C says so.** "In C", "In C++" or "With Arduino" stands at the front of 1,221 of them, and rows below lead to the same in Rust.

**Then all that could be said was graded, and not only what she said.** For 4,800 sentences of a class something that is stored answered 89 of 100, and what she showed answered 44. So the choosing was the weak part. The network that judges an answer had never been asked about a whole sentence or about a line of the bank. It was taught on both, and one small net chooses among all of them now: the six nearest, her own first three notes, and what she would have said.

**Taught on the new, the network forgot the old.** Questions about the window of Liyab went wrong that she had known for weeks. A short lesson with some of both, and the middle of the weights before and after it, brought them back.

**Measured on lists that stayed sealed until the program was frozen,** and graded without knowing which program an answer was from:

| List | Hers | Before | After |
|---|---:|---:|---:|
| Sentences of a class that a language model played, two lists | 200 | 54.5 | **68.5** |
| Search words, two lists | 184 | 66.3 | **73.9** |

"Before" is the program after the first half of the round. It costs something: at the 16 search words that are none of hers she spoke 3 times before and 7 times now.

**For sure is only what two voices agree on.** At 628 old questions out of forums the new choice alone was sure of 105 answers that were beside the question. Now the older voice has to say the same, or it is shown as her best guess: 22 are left, and of what she says for sure there 87 of 100 are right.

The assistant that develops Liyab graded all of them. See the studies [42](research/42-a-sentence-and-the-question-in-it.md) and [43](research/43-what-is-stored-and-what-is-chosen.md).

## Round 30: what was asked for and what she gave

**Nobody had measured how often somebody who wants a program gets the program he wants.** The owner had asked her for an OLED and for a servo "using the Liyab library", and got a card about a library, or how a servo works. She read the library as the
thing he asks about, and of a request with details she heard the part and lost the rest.

**So a request is read by what it is made of:** what sets it off, what is done, how far, how long, and in which order. "Turn the servo to 45, wait 2 seconds and go back to 0", "turn on the pump for 10 seconds every 6 hours", "show hello in the center of
the OLED", "start the stepper with one switch and stop it with another". Each word has to be known, or she says which ones she left out. What nobody said she puts in, and names it: "For how long you did not say: 5 seconds stand here." The title says what
she understood, and the program stands above its wires.

**Measured on three sealed lists of titles that strangers had written in forums,** each opened after a program was frozen, and graded without knowing which program an answer was from:

| Sealed list | Titles | A fitting program, before | After |
|---|---:|---:|---:|
| First | 113 | 29 | **38** |
| Second | 125 | 30 | **43** |
| Third | 63 | 9 | **14** |

That is 23 and 32 of 100. Another half get the right part or a piece of the task, and one in six gets nothing that helps. Her own list, which the assistant had written itself, had stood at 100 of 100 on the same evening: whoever writes a test knows the
words that are known.

**Tables found what titles did not.** Every thing with every cause, every deed with every cause, two things for the same time, a cause that has to last, a thing with a number: 5,403 requests. They showed that an LED of three colors had no program with any of 27 inputs, and that
"turn on the pump and the valve for 10 seconds" left the pump running. 97 of 100 of them get their program now, and each verification asks them again.

**She reads her own program before she gives it.** "Turn the stepper one turn 5 times" had a title with the 5 in it, and a program that turned once. Now the numbers of a request are looked for in the lines, and what is missing is said: "Not in
these lines yet: 3 times."

**Her chats are kept,** on the student's own computer, under History, until they are deleted there. Under an answer stand "It helped" and "Not this".

The assistant that develops Liyab graded all of it, and no part was wired: the programs build for every board, and none of those with parts has run with its part. See [study 44](research/44-what-was-asked-for-and-what-she-gave.md).

## Improvement loop

1. Reproduce an issue with a synthetic question, selected board and no private data. Keep
   student sketches, SSIDs, passwords, addresses and device identifiers out of the corpus.
2. Decide whether the failure is in intent selection, slot extraction, board compatibility,
   generated code, response delivery or course facts. A new synonym cannot implement an API.
3. Add reviewed examples to the tab-separated training corpus. Add distinct paraphrases and
   a behavioral counterexample to the coach tests. Keep the evaluation questions out of
   training, and never learn silently from unreviewed student input.
4. Rebuild. The classifiers fit the revised corpora at first use. Run the tests and
   inspect the misses and any old-question regressions. Expand a generator only with
   explicit preconditions, bounds and a refusal or clarification case.
5. Check the output, not just the title. Compile against the real kit, run controlled
   simulation inputs and compare actual timestamps and values. Check a target build and
   complete a separate bench test before claiming a new hardware capability.

Reproducible local commands from this feature checkout:

```powershell
cargo build --release --workspace --frozen -j 2
cargo test --release --frozen -p liyab-core tutor::coach -- --nocapture
python tools/check_models.py
cargo test --release --workspace --frozen -j 2 --no-fail-fast
```

The generated practice cases are controlled teaching fixtures only. Do not use the host
harness to run arbitrary student submissions. The runner compiles all 62 model bodies and
checks their exact output. It also compiles parameterized examples against the host kit and
runs selected bounded scheduler tests with mock time, sensors and a mock binary-message sink.
Only the fixture clock, loop bound and isolated I/O are substituted for those schedule runs.
No physical board is flashed. The local practice receipt identifies the checker and all three training sets by hash.

## Sources and research decisions

The compiled course index lists the primary reference for each lesson. The new workshops
use 104 distinct references, including the local kit and IDE manuals. The references inform
original examples; the book chapters and data sheets are not redistributed. Recheck vendor
revisions and Rust crate features before treating example names as stable APIs.

- **Teaching:** [Raspberry Pi Foundation on worked examples](https://static.raspberrypi.org/files/curriculum/quickreads/2-Pedagogy_Summary_Worked_Examples_V6_2023.pdf)
  and [review of worked examples in programming](https://dl.acm.org/doi/fullHtml/10.1145/3560266).
  Each new topic goes from a worked case to a question, corrective feedback and a different application.
- **Rust:** [Rust Book](https://doc.rust-lang.org/book/), [Embedded Rust Book](https://docs.rust-embedded.org/book/),
  [Discovery](https://docs.rust-embedded.org/discovery/), [Embedonomicon](https://docs.rust-embedded.org/embedonomicon/),
  [Nomicon](https://doc.rust-lang.org/nomicon/) and [embedded-hal](https://github.com/rust-embedded/embedded-hal).
  Volatile access is not a lock; a pinned DMA buffer is not by itself a lifetime or cancellation proof.
- **Boards:** [Pico family](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html),
  [Arduino Uno R3](https://docs.arduino.cc/hardware/uno-rev3/), [micro:bit board details](https://tech.microbit.org/hardware/)
  and the STM32 AN2606 tables. Distinguish the ordinary Pico light from the Zero pixel,
  target support from a programmer, and silicon capabilities from board routing.
- **Concurrency:** [Embassy](https://embassy.dev/book/), [RTIC](https://rtic.rs/dev/book/en/),
  [Rust on ESP](https://docs.espressif.com/projects/rust/book/) and [esp-hal support](https://docs.espressif.com/projects/rust/esp-hal/main/index.html).
  Do not assume all chips have a second core or the same radio and peripheral set.
- **Web:** [RFC 6455 section 5.1](https://www.rfc-editor.org/rfc/rfc6455#section-5.1),
  [MDN WebSockets](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API),
  [MQTT](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html), [ESP-NOW](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/network/esp_now.html).
  One search summary reversed masking. The standard governs: client frames are masked;
  server frames are not. A TCP read is not a message. Radio delivery is not application acknowledgment.
- **Assessment:** [functional evaluation of generated code](https://arxiv.org/abs/2107.03374)
  and [avoiding training leakage](https://scikit-learn.org/stable/common_pitfalls.html#data-leakage).
  Separate intent scores from actual code behavior. Passing a finite test set does not mean
  that open-ended code is correct. Keep unmet capabilities visible.

## Measured progress in this preview

- First training pass: 130 reviewed examples and nine classes. All 27 separate routing
  probes matched. The second added frequency and sensor-interface requests. It used 150
  examples in eleven classes and matched 32 of 33 probes. One debugger question was routed
  poorly by the classifier, but did not satisfy the hardware guard and was correctly handled
  by the main tutor. This is a small diagnostic set, not a general accuracy percentage.
- Compiled examples grew from 43 in round 2 to 72 in round 3 and 80 in round 4.
  The final set includes eight revised programs. The host kit compiled all 79 complete
  starter bodies. The remaining example is the deliberately partial socket adapter.
  Nine bounded schedules passed. The harness retains hashes and a local history under
  `scratch/host-models`. Generated answers do not retrain the models by themselves.
- [Test record and screenshot](TESTS.md). [Every topic and its sources](CURRICULUM.md).
- New voice material is cached locally. If recording was interrupted, run the project's
  existing recording procedure in this checkout. Reuse the cache. The complete pack must
  pass one-to-one caption checks, actual decoding and recognition review before release.
  The preview is a separate binary and is not silently overwritten.
