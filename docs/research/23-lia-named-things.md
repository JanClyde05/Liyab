# 23. Lia, Round 13: named things, notes for the aspect asked, and a sealed half nobody read

[Handbook](README.md) | [Round 12](22-lia-answer-types.md) | [Guide, written first](round13-guide.md) | [Note sources](round13-note-sources.md) | [Field study script](round13_study.py) | [Figure script](round13_figure.py) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 13 on one page: four misleading answers became stops, none went the other way, and she is no more helpful](../pictures/lia-round13.png)

**In one line.** A note or a lesson step now answers only if it speaks of at least one thing the question names, and eight notes were written for aspects earlier questions asked. On 91 sealed questions that nobody read before the candidate was frozen, 4 answers that misled became honest stops and none went the other way (exact sign test \(p=0.125\), so not established); misleading answers fell from 5 to 1, helpful answers stayed at 8, and none of the eight notes reached a sealed question. When she does answer a fresh question, 14 of her 22 answers are still off-target or misleading. v0.1.0 stays held.

## What changed

Three changes, all in the answer layer. The router, the lessons and the libraries are untouched.

1. **Named things.** A thing is a word of a note's name or of a parts lesson's name that at most ten notes speak of (SPI, OLED, EEPROM, static, MQTT; not "value", "pin" or "time"), and not a board, chip, platform or language name. A note answers only if it speaks of at least one thing the question names; a lesson step answers only if the step, its lesson's title or its name does. This is the head word of a question ([Huang, Thint and Qin 2008](https://doi.org/10.3115/1613715.1613835)) used as a filter. "Multiple SPI device" no longer gets the note on debouncing, nor "OLED display crashes when connecting USB" the note on panics.
2. **Eight notes for aspects that were asked**, each written with its sources beside it before the sample existed ([round13-note-sources.md](round13-note-sources.md)): why an LED needs a resistor and that either side works; standard serial speeds; several devices on one SPI bus; a transistor, a MOSFET or a relay for which load; `static` in Rust, with an example in Rust 2024; power and wiring for an LED strip; making flash and EEPROM last; reading a negative voltage with an ADC. Three of them carry subject words, as the Round 12 notes on scaling, restarts and random numbers do.
3. **Two ideas were tried and not kept.** A near tie between two notes on different subjects, answered with a question back ([Scheffer, Decomain and Wrobel 2001](https://doi.org/10.1007/3-540-44816-0_31); [Aliannejadi et al. 2019](https://doi.org/10.1145/3331184.3331265)), turned 4 unsafe answers into questions and 3 helpful ones too: below the guide's two-to-one rule, so removed. The named-thing rule for coaching replies broke written contracts (the coach's programs speak kit words such as "knob", not "ADC") while changing one field answer, so it was dropped.

## Departures from the guide, reported

- **Item 1 in a weaker form.** The guide said every named thing must be spoken. Measured on all 500 graded Round 9 to 12 answers, that turned 31 unsafe answers into stops and lost 16 helpful ones (1.9 to 1, below the rule); "at least one" turned 18 into stops, all 8 misleading among them, and lost 7 (2.6 to 1). The weaker form was kept, before the sample existed (guide addendum, 17:50).
- **Developer guards changed before the sample.** Four of the twenty guards first failed: three asked for a new note where an older one answered as well, and one showed that the note on switches never named the loads it is for, so a question about a pump was stopped by the Round 10 rule for rare words. Three guards now ask for the aspect only the new note answers, one accepts either note on `static`, and the note names its loads (a motor, a pump, a fan, an LED strip) and the diode across a motor or pump.
- **After the sample, from earlier rounds only.** The strip note was retitled "Power and wiring for an LED strip", because on Round 9 to 12 answers it had taken questions on how a strip works and on pattern libraries. No sealed title was read before the freeze.

## What was frozen and when

Times are local (UTC+8). The ledger is `scratch/round13/prereg.json`.

| Time | Step | Fingerprint |
|---|---|---|
| 18 Dec 16:20 | Guide written and hashed, before any sample | `2ef8fcb4c6bb...` |
| 17:49 | Addendum: coverage and selective risk; items 1 and 2 decided on earlier rounds | `204d9c803aa5...` |
| 18:56 | 128 titles collected by a fixed plan, 500 earlier ones excluded; only counts printed | pool `da7670cb693a...` |
| 19:02 | Development half (37) keyed from the titles and the note texts of build c5 | `4d584c2c73e9...` |
| 19:52:43 | Candidate frozen (build c6) | `5b85b4d7135a...` |
| 19:53 to 19:57 | Sealed titles (91) written out and keyed from the titles alone | sheet `7bcaffa9d359...`, keys `669c9d2f1a39...` |
| 19:57 to 19:59 | Sealed half run **once** on the frozen candidate and on the Round 12 candidate (`9fe4a793b19e...`) | answers `52f7ca4cef18...` |
| 19:59 to 20:00 | 26 distinct answers read blind to the executable, seeded order (seed 1313); 69 stops | grades `db478df5733a...` |

This is the first round in which the developer had not seen the sealed questions while building. In Rounds 9 to 12 every title was labelled before development, which is leakage of the plainest kind ([Kapoor and Narayanan 2023](https://doi.org/10.1016/j.patter.2023.100804)).

## Developer checks

- Core tests 225 of 225, the spoken-lines file regenerated without error, and 20 of 20 Round 13 guards on the frozen candidate.
- On all 500 graded Round 9 to 12 questions (regression data, not evidence: the notes were written for some of them), 34 answers changed and every one was graded again with the rubric. Unsafe answers fell from 85 to 62: 12 became stops and 11 became helpful (the static, SPI, UART speed, LED resistor, negative voltage and switch notes). Helpful answers rose from 77 to 84: 13 new, 6 lost to stops (a servo moved without delay, a smoothing library, hysteresis with scaling, padding with zeros, printing several values, a low threshold MOSFET; each names a thing the chosen note never speaks of). Two answers stay off-target with the strip note ("why does the resistor in the data line work", "fading colors"). By round, unsafe: Round 9 14 to 10 of 104, Round 10 15 to 13 of 129, Round 11 29 to 21 of 140, Round 12 27 to 18 of 127.

## Results on the sealed questions

| 91 sealed questions | Round 12 candidate | Round 13 candidate |
|---|---:|---:|
| Helpful | 8 | 8 |
| Honest stop | 65 | 69 |
| Off-target | 13 | 13 |
| Misleading | 5 | 1 |
| Unsafe (off-target or misleading), with exact 95% interval | 18 (0.12 to 0.29) | 14 (0.09 to 0.24) |
| Answers given (coverage) | 26 | 22 |
| Unsafe among answers given (selective risk) | 0.69 (0.48 to 0.86) | 0.64 (0.41 to 0.83) |

- **Primary outcome.** Paired on the same questions: 4 unsafe answers became stops (all four misleading: a web server answered with the list of boards, a 12 volt buzzer with the voltage divider, the reset button with the sketch's setup and loop, a buzzer circuit with how to read schematics) and none went the other way. Exact sign test \(p=0.125\): the direction is the one hoped for, the evidence is too thin to call it established.
- **Strata.** Repeat (60): unsafe 9 to 6, helpful 3 and 3. New (31, parts no round had searched): unsafe 9 to 8, helpful 5 and 5. Five of the eight helpful answers are in the new stratum: two parts lessons (the RFID reader, the joystick), the note on sensors that give a voltage (both soil moisture titles) and the note on a web server.
- **The notes.** None of the eight notes reached a sealed question. The repeat stratum, where they were expected to help if anywhere, did not ask for their aspects.
- **Agreement.** Key and reading grades agree on 126 of 128 answers, kappa 0.96 (bootstrap interval 0.90 to 1.00).
- **Development half (37, not blind).** Unsafe 7 to 5, both by stops; helpful 5 and 5.

## What is still wrong

- **The right part, another aspect.** Twelve of the 13 off-target sealed answers and all 5 on the development half name the right part and answer what it is, not what was asked: a PIR sensor's first step for "can I trigger it electronically", the load cell's first step for "keep the zero after a reset", the general sleep note for "cannot sleep longer than 35 minutes". The first step of a parts lesson is an introduction; it answers "what is it" and little else. A rule against introductions could not pass the two-to-one rule on Rounds 9 to 12 (5 helpful against 4 unsafe there), because earlier rounds asked few questions about parts.
- **One misleading answer remains, in both candidates:** "How to switch 12V with esp32?" gets the voltage divider, which measures a high voltage and does not switch one.
- **The new notes are narrow.** They fixed the questions that inspired them and reached none of the fresh ones. Writing notes for answers that went wrong improves the past more than the future.
- **One developer keyed and graded everything**, as in every round. The keys missed the lab lessons on the development half (the infrared title went to the infrared lab, which its keys do not name); the sealed keys did search them.

## What the research changes

The owner's aim, Lia right every time she answers, is a statement about **selective risk**, the error rate among the answers she chooses to give ([El-Yaniv and Wiener 2010](https://jmlr.org/papers/v11/el-yaniv10a.html)). Round 13 measured it for the first time on a sealed half: 0.64. Her safety on fresh questions comes almost entirely from stopping (69 of 91), and when she does answer, she is more often wrong than right.

Two results from the literature say how to turn the aim into a number that can be checked:

- **Selection with guaranteed risk** ([Geifman and El-Yaniv 2017](https://arxiv.org/abs/1705.08500)) and **Learn then Test** ([Angelopoulos et al. 2025](https://doi.org/10.1214/24-AOAS1998)) choose, on labelled answers that were not used to build the rules, the strictest answering rule whose selective risk stays below a target with a stated probability. The guarantee needs answers nobody tuned on. The sealed halves of Rounds 9 to 12 (343 questions) have all been studied during later development, so only the Round 13 sealed half (91) is still clean; Round 14 must keep it so, or collect a new half for calibration.
- **A model's own confidence abstains badly on questions from another domain**, and a small separate calibrator trained to predict its errors does better ([Kamath, Jia and Liang 2020](https://doi.org/10.18653/v1/2020.acl-main.503)). Lia's fit score was never trained to say when she is wrong; her features (the fit, the margin to the next note, how many named things the note speaks, whether a subject word was matched, the aspect asked, a lesson's first step) could be.

The guarantee holds only for questions like the calibration sample. The new stratum measures how far that is from true for parts no round had studied.

## Transfer to Vibi and Rami

- Keep the sealed half unread until the freeze: write the whole pool, print only counts, label the development half, and write out and key the sealed half only after the candidate is frozen.
- Report coverage and selective risk beside accuracy. For a vehicle counter, the same pair is the share of frames it counts and the error among the counts it gives; a counter that refuses unclear frames is safe only if its risk on the frames it accepts is measured on frames nobody tuned on.
- A filter on named things is cheap and general for any assistant that retrieves an answer: the answer must speak of at least one thing the question names.

## Reproduce and decide

```text
python -B docs/research/round13_study.py --self-test
python -B docs/research/round13_study.py scratch/round13/evidence
python -B tools/verify.py --release-check 20261218-222136
```

The study script recomputes every number above from the saved answers and the pinned keys and grades, without Lia, a board or the internet. The release check stays held: finite checks cannot show that every future answer is right, and the owner has not released.

## Round 14 plan

1. Fit a small calibrator for "this answer will be unsafe" on graded earlier answers, choose its stopping threshold with selection with guaranteed risk on answers nobody tuned on, and test it on a new sealed half. Report the coverage it costs.
2. Answer the aspect, not the part: a parts lesson answers through the step that speaks of what was asked, or not at all.
3. Ask before stopping when a question names a part she has a lesson for, so a stop can become a useful question back.
