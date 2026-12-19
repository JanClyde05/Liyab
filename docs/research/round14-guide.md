# Round 14 guide: the plan, written before the sample

Written 19 December 2026, about 11:20 (UTC+8), during the release verification, before the Round 14
sample is collected and before any Round 14 change to Lia. The collector records its SHA-256 in the
pool it writes; it is kept as `docs/research/round14-guide.md`, unchanged. The topic definitions of
the [Round 9 guide](round9-guide.md), the keys of the [Round 10 guide](round10-guide.md), the rubric
of the [Round 11 guide](round11-guide.md) and the stricter key of the [Round 12 guide](round12-guide.md)
apply. Any change to this file after results are seen is reported with the old and the new result
side by side.

## Why this round is different

The owner set the gate for Lia on 19 December 2026: "at least 90%-95% is ok". In the release plan
(`docs/RELEASE-0.1.0.md`, Gate 4) that is: on a new set of learners' questions, written and sealed
before Lia is changed for it and graded blind, at least 90% of the answers she gives are helpful (95%
is the aim), with at least 60 answers given. Honest stops are not answers; how many there are is
reported beside the share.

In Round 13's sealed half, 8 of her 22 answers were helpful (36%). Rounds 11 to 13 made her safer by
stopping more, not by answering better. The groundwork (`scratch/round14/groundwork.md`) found that
none of the cheap signals tried (her own scores, word coverage, two sentence-embedding models, two
cross-encoders) separates a helpful answer from an off-target one well enough: AUC 0.57 to 0.62. Her
off-target answers are on the right subject but miss the point the question asks.

## What Round 14 tries: notes that declare the points they answer

1. **Points.** Every note gets `points`: two to six short entries, each one thing the note answers,
   with the kind of question it answers (what something is, how to do it, why it happens, which one
   to choose, how much or how many) and the things it must be about. A point is written from the
   note's own `say`, `more` and `figures` only, and only where those words answer it: a reader can
   check every point against the note. It is never written from a field question. The PWM note says
   "frequency" in passing, so "frequency" is in its text but not in its points. The points are
   written by the developer; a sample of them should be read by someone else (Gate 5).
2. **An answer needs a point.** After the router and every existing guard, a note answers only when
   the question matches one of its points: the question asks that kind of thing, and names the
   point's things and no other thing (a thing as in Round 13: a word that names the subject of a
   note or a lesson; a board, chip, platform or language is context). Otherwise she stops and offers
   the nearest lessons, as she does now.
3. **Lesson steps the same way.** A lesson step answers only when the question matches a point of
   its lesson, written the same way from the lesson's own steps, or it is not offered as an answer.
4. Nothing else changes: the router, the notes' text, the lessons, the libraries and the coaching
   replies stay as they are. New notes are not written in this round: Round 13 showed that notes
   written from earlier questions did not reach new ones.

The matching details (how a kind is read from a question, which words count as the same thing) are
chosen on development data only, by the decision rule below.

## The sample: questions from learners

Collected by `round14_field.py` after this guide is hashed. No question of Rounds 9 to 13.

- **rust**: every Stack Overflow question tagged `rust` together with any of `embedded`, `esp32`,
  `stm32`, `arduino`, `microcontroller`, `raspberry-pi-pico`, `rp2040`, `avr`, `cortex-m`, `i2c`,
  `spi`, `uart`, `gpio` or `interrupt` (about 300 on 19 December 2026). These are people learning
  Rust on a microcontroller, the subject of Liyab.
- **parts**: for each of 60 phrases on subjects the course teaches (below), the three top-voted
  Arduino titles and the top-voted Electrical Engineering title not used before (about 240). These
  are people learning to program and wire a microcontroller, in any language.

Phrases: PWM, I2C, servo, relay, potentiometer, voltage divider, thermistor, pull-up resistor,
interrupt, EEPROM, deep sleep, ESP-NOW, WiFi, access point, HTTP request, UDP, NTP, JSON, OTA update,
SD card, DS18B20, BME280, H-bridge, MOSFET, transistor, level shifter, brownout, bootloader, watchdog,
DMA, CAN bus, I2S, LoRa, e-paper, touch sensor, hall sensor, seven segment, MAX7219, HX711, gas
sensor, TM1637, INA219, ADS1115, capacitor, LED resistor, logic level, 3.3V, 5V, ground, analog
input, digital input, serial monitor, baud rate, flash memory, RAM, stack overflow, delay, timer,
callback, struct.

Split by SHA-256 of `liyab-round14-field:SITE:ID`: sealed when the first 8 bytes divided by 2^64 are
below 0.8 (more questions sealed than before, because the gate needs at least 60 answers given and
she answered about one question in four in Round 13).

As in Round 13, the collector writes the whole pool to `scratch/round14/field/pool.json` and the
development half alone to `scratch/round14/field/dev.tsv`, and prints only counts. The development
half is labelled and keyed now; nothing of the sealed half is read until the candidate is frozen.
Then the sealed titles are written out and keyed from the titles alone, with the time and hash of
the keys recorded before either executable answers them, run once on the frozen candidate and on
the Round 13 candidate, and graded blind to the executable with the Round 11 rubric in a seeded order.

## Decision rules

- Development evidence: the 628 graded questions of Rounds 9 to 13 (every half of them; a sealed half
  that has been reported is never fresh evidence again) and the new development half, labelled and
  keyed with the stricter key of Round 12 before any Round 14 output on it.
- Among the variants tried, keep the one that answers the most development questions while at least
  90% of its development answers are helpful. If none reaches 90%, keep the most precise one that
  still answers at least 15% of the new development half, and say before the sealed run that the
  gate is not expected to be met.
- Every earlier routing case, contract, trap, guard and stop still holds; every earlier field answer
  that changes is graded again with the rubric before verification.
- **Primary outcome (the gate):** on the sealed half, helpful answers over answers given, with an
  exact Clopper-Pearson 95% interval, and the number of answers given. The gate is met when the share
  is at least 0.90 and at least 60 answers were given.
- Secondary: coverage and selective risk overall and per stratum; off-target and misleading answers
  paired with the Round 13 candidate (exact sign test); agreement of key and reading grades (kappa
  below 0.60 means the grading cannot support a claim).
- If the sealed half gives fewer than 60 answers, the gate is not measured. A further sample is then
  taken by the same rule (the next unused titles of the same phrases) before any further change, run
  on the same frozen candidate, and pooled with this one.
- Questions written by the owner's classmates, if they come before the freeze, are a third stratum,
  sealed whole and reported apart as well as pooled.
- The sealed half is reported whatever it shows and is never fresh evidence again.
- v0.1.0 stays held until the owner releases it, whatever the finite checks show.

## Addendum 1, 2026-12-19 16:30 (UTC+8), before the concept sample is collected and before any Round 14 change to Lia

Hash of this guide before this addendum: 5cfcbe38c21344215e6def791151cd99914fd974bf88c80fdecfbb87b712bf18.

Why. The first look at the development data (`scratch/round14/first-look.md`) found that only about 15% of
public titles taken by phrase are questions one of her notes answers at all: even a perfect filter would give
about 55 answers on the 356 sealed titles, under the gate's 60. Asked whose questions should measure the gate
(classmates, another AI from the course list, or many more public titles), the owner answered on 19 December:
"go do what ever we need here." Questions written by classmates or by another AI cannot be had by the
developer alone, so a third stratum of learners' questions is added, by a rule fixed here, before it is
collected and before Lia is changed.

- **concepts**: learners asking about the subjects of the course, in their own words. For each tag below, the
  site's top-voted questions (one page of 100) whose title begins with a question word (what, whats, what's,
  how, why, which, when, where, can, could, is, are, does, do, did, should, would, will), not used in Rounds 9 to
  14: the first 8 on Arduino, the first 5 on Electrical Engineering, the first 6 on Stack Overflow among
  questions tagged rust and the tag.
  - Arduino: led, button, pwm, analogread, i2c, spi, serial, interrupt, millis, timers, eeprom, servo, motor,
    relay, transistor, lcd, esp8266, esp32, wifi, shift-register, voltage-level, temperature-sensor, debounce,
    neopixel, rtc, mqtt.
  - Electrical Engineering: led, resistors, pwm, adc, i2c, spi, uart, microcontroller, mosfet, transistors,
    relay, diodes, decoupling-capacitor, voltage-divider, motor, h-bridge, servo, debounce, interrupts, eeprom.
  - Stack Overflow (with rust): borrow-checker, lifetime, ownership, traits, closures, generics, iterator,
    macros, enums, pattern-matching, error-handling, async-await, unsafe, static.
- Same split as the other strata (SHA-256 of `liyab-round14-field:SITE:ID`, sealed below 0.8), collected by
  `round14_concepts.py`, which prints only counts and writes the development part alone.
- The gate is computed on the sealed questions of all three strata together; each stratum is also reported
  alone. Nothing else in this guide changes.

## Addendum 2, 2026-12-19 20:00 (UTC+8), after the development results and before anything sealed is read

Hash of this guide before this addendum: debe6d86648ca22b589ce07c9b52322ce3ba2823536528627c3d2d06133b18d7.

The development results are in `scratch/round14/development.md`. No variant reaches 90% helpful on the
development questions: answering only when a question comes within 0.85 of what a note declares gives 81 to 83%
of 24 to 26 answers but stops in-scope questions and breaks 14 earlier tests; keeping the router's note when the
question comes within 0.50 to 0.75 keeps every earlier test and gives 58 to 66%. By the fallback rule above (the
most precise variant that still answers at least 15% of the new development half), only the Round 13 candidate
qualifies. So Round 14 freezes no new candidate. The 663 sealed questions (356 public titles, 307 concept
questions) stay sealed and unread for the next candidate, under this guide's split and keying rules; their pool
files and hashes are unchanged. The gate is not expected to be met by declared points alone.
