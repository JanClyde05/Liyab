# Round 13 guide: the plan, written before the sample

Written 18 December 2026, about 16:25 (UTC+8), before the Round 13 sample was collected and before
any Round 13 change. The topic definitions of the [Round 9 guide](round9-guide.md), the key and
reading grades of the [Round 10 guide](round10-guide.md), the rubric of the
[Round 11 guide](round11-guide.md) and the stricter key of the [Round 12 guide](round12-guide.md)
apply. Changes to this file after results are seen must be reported with the old and the new
result side by side.

## What the earlier rounds leave

Of the 500 field answers graded in Rounds 9 to 12, the Round 12 candidate gives 77 helpful answers,
338 honest stops, 74 off-target and 11 misleading ones. Of the 85 unsafe answers, about 70 come
from notes, the rest from coaching replies, library answers and lesson steps. Read one by one, they
fall into two groups:

- **A thing named and not spoken of.** The question names something Lia knows as the subject of
  another note or lesson, and the note she chose never mentions it: "Multiple SPI device" got the
  note on debouncing, "Static objects in rust" the note on structs, "OLED display crashes when
  connecting USB" the note on panics, "ESP32 IR remote" Ohm's law.
- **The right subject, another aspect.** "Why does a resistor need to be on the anode of an LED?"
  got what an LED and its resistor are; "What standard UART rates are there?" got what UART is.

## What Round 13 tries

1. **Named things.** A note, a lesson step or a coaching reply answers only if it speaks of every
   thing the question names, where a thing is a word that is the subject of one of her notes or
   lessons (in a note's name, title or subject words, or a lesson's title). Board, chip, platform
   and language names are context, not things. This is the head word of a question
   ([Huang, Thint and Qin 2008](https://doi.org/10.3115/1613715.1613835)) used as a filter, and the
   Round 12 exploratory finding turned into a rule.
2. **A near tie is a question back.** When two candidates on different subjects both pass every
   check and fit within 0.03 of each other, she does not choose: she says both fit and offers both,
   the margin of the two best ([Scheffer, Decomain and Wrobel 2001](https://doi.org/10.1007/3-540-44816-0_31))
   used as a reject rule ([Chow 1970](https://doi.org/10.1109/TIT.1970.1054406)), and a clarifying
   question rather than a guess ([Aliannejadi et al. 2019](https://doi.org/10.1145/3331184.3331265)).
3. **Notes for asked aspects.** Eight new notes, chosen now from the Round 9 to 12 answers graded
   off-target or misleading, each written with its source beside it and each answering in its own
   words the aspect it is for:
   - why an LED needs a resistor, what happens without one, and that either side works;
   - standard serial (UART) speeds, and that both ends must use the same one;
   - several devices on one SPI bus: shared clock and data lines, one chip-select line each;
   - a transistor, a MOSFET or a relay: which one for which job;
   - `static` in Rust: one value at a fixed place for the whole program, and how to share it safely;
   - wiring a strip of addressable LEDs: current per LED, a resistor in the data line, a capacitor
     across the supply, a common ground;
   - making flash and EEPROM last: write only what changed, spread the writes;
   - measuring a negative voltage with an ADC: shift it up into the converter's range.
   Their ways of asking (`ask`) are written from these subjects before the sample is collected.
   After collection, a phrasing may be added only from the development half or earlier rounds.
4. The router is not changed (Round 12 found the gap to the students is their saying "other" more).

## The sample

Collected by `round13_field.py` after this guide is hashed. No Round 9 to 12 question.

- **repeat**: the 24 phrases of Round 12 (16 general, 8 that ask for a number), with the top-voted
  titles not used before, 2 from Arduino and 1 from Electrical Engineering each, and the two tagged
  searches of Round 12 (8 Stack Overflow questions tagged rust and embedded, 6 Arduino questions
  tagged esp32). This stratum asks whether what was learned from earlier questions carries to new
  questions of the same kind; the new notes are expected to help here if anywhere.
- **new**: 16 phrases on parts her lessons teach that no round has searched (rotary encoder,
  joystick, keypad, load cell, infrared, real time clock, LCD, shift register, RFID, GPS, soil
  moisture, photoresistor, PIR, MPU6050, web server, DC motor), 2 from Arduino and 1 from
  Electrical Engineering each. This stratum asks whether the rules carry to subjects never studied.

Split by SHA-256 of `liyab-round13-field:SITE:ID`: sealed when the first 8 bytes divided by 2^64
are below 0.7.

## The sealed half stays unread until the freeze

In Rounds 9 to 12 every title, sealed ones included, was labelled before development, so the
developer had read the sealed questions while writing rules and notes. Seeing a test set while
building a model is leakage of the plainest kind ([Kapoor and Narayanan 2023](https://doi.org/10.1016/j.patter.2023.100804)).
From this round:

- the collector writes the whole pool to `scratch/round13/field/pool.json` and the development half
  alone to `scratch/round13/field/dev.tsv`, and prints only counts;
- the development half is labelled and keyed now; nothing of the sealed half is read;
- after the candidate is frozen, the sealed titles are written out and keyed from the titles alone,
  with the time and hash of the keys recorded before either executable answers them;
- the sealed half is then run once, on the frozen candidate and on the Round 12 candidate
  (`9fe4a793b19e...`), and graded blind to the executable with the Round 11 rubric, in a seeded order.

## Decision rules

- A mechanism (items 1 and 2) is kept only if, on all 500 graded Round 9 to 12 answers, it turns at
  least two unsafe answers into stops for every helpful answer it loses, and every earlier routing
  case, contract, trap, guard and stop still holds.
- Every earlier field answer that changes is graded again with the rubric before verification.
- Primary outcome: answers graded off-target or misleading on the sealed half, paired with the
  Round 12 candidate, exact sign test. Secondary: helpful answers (overall and in the repeat
  stratum), misleading answers, each stratum alone, and the agreement of key and reading grades
  (kappa below 0.60 means the grading cannot support a claim). Exact Clopper-Pearson intervals.
- The sealed half is reported whatever it shows and is never fresh evidence again.
- v0.1.0 stays held by the owner, whatever the finite checks show.

## Addendum, 18 December 2026, about 17:50, before any Round 13 sample exists

Also reported, for every field set and half: coverage (answers given, stops excluded, over all
questions) and selective risk (answers graded off-target or misleading over answers given), with exact
intervals, the two quantities of selective prediction ([El-Yaniv and Wiener 2010](https://jmlr.org/papers/v11/el-yaniv10a.html)).
They are functions of the counts above and add no new choice. Reason: on the Round 12 sealed half the
Round 12 candidate answered 22 of 92 questions and 21 of those answers were unsafe (selective risk
0.95); her safety on fresh questions comes from stopping, and the owner's aim of always being right is
a statement about selective risk.
Item 2 (a near tie as a question back) and the coaching-reply part of item 1 were tried on the Round 9 to
12 answers and rejected or dropped before the sample; item 1 was kept in a weaker form (at least one
named thing spoken). The numbers are in `scratch/round13/design.md` and are reported in the chapter.
