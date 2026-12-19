# 22. Lia, Round 12: answer types, figures with sources, and the guide's sealed test

[Handbook](README.md) | [Round 11](21-lia-question-frames.md) | [Guide and keys, written first](round12-guide.md) | [Field study script](round12_study.py) | [Figure script](round12_figure.py) | [Figure sources](round12-figure-sources.md) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 12 on one page: on the sealed questions she became safer, not more helpful](../pictures/lia-round12.png)

**In one line.** A question that asks for a number is now answered only by a note that gives a number of that kind, for the chip in front of the student, with its source. On 92 sealed questions that nobody tuned on, 11 unsafe answers became honest stops and none went the other way (exact sign test \(p=0.001\)); among the 28 that ask for a number, unsafe answers fell from 10 to 1. She did not become more helpful: one helpful answer before, one after. v0.1.0 stays held.

## What changed

Six changes, all in the answer layer. The router, the lessons and the libraries are untouched.

1. **Answer types.** A question is read for the kind of number it wants: a count, a current, a resistance, a capacitance, a frequency, a speed, a duration, an endurance, a voltage, a length or a plain quantity ("how many", "how much current", "which resistor", "what is the frequency"). A note answers it only when a sentence of what she says, or a figure shown under it, gives a number with a unit of that kind about the thing asked. Otherwise she stops. This is the answer type of question answering ([Li and Roth 2002](https://aclanthology.org/C02-1150/)) checked against the passage that would answer, as Watson checked each candidate against the expected type ([Murdock et al. 2012](https://doi.org/10.1147/JRD.2012.2187036)). A "why" question is never read as asking for a number.
2. **Figures with sources.** A note can carry datasheet figures, each for one chip and each with its source: the internal pull-ups of the ESP32-C3, RP2040 and STM32F103, how much current a pin can drive, the ADC ranges and the ADC2 conflict with Wi-Fi, which pins can interrupt, I2C pull-up limits, EEPROM and flash endurance, and choosing a flyback diode (18 figures in all, every one read from its datasheet or application note on 18 December; the list is in [round12-figure-sources.md](round12-figure-sources.md)). They are shown under the answer, never spoken and never put into the sketch. The figure shown is the one for the selected board's chip, or for a chip the question names; for a board Liyab does not build for, such as an Arduino Uno, no figure of another chip is shown.
3. **The comparison rule repaired.** "VS Code" is a name, not a comparison. A comparison is answered by a note that speaks of each thing compared, the board named beside them aside, and, if the note has no comparison phrase of its own, says how they differ ("than", "unlike", "instead", "faster"...).
4. **Two things at once** needs a note that speaks of both things, not only of "at the same time".
5. **Subject words** for the notes on scaling, restarts and random numbers: "Convert String to IPAddress" no longer gets the note on map, and a button that changes by itself gets the note on floating pins, not the one on restarts.
6. **A recipe does not answer a fault.** Developer questions come in kinds that want different answers: how-to, discrepancy, error, conceptual and others ([Treude, Barzilay and Storey 2011](https://doi.org/10.1145/1985793.1985907); [Beyer et al. 2020](https://doi.org/10.1007/s10664-019-09758-x)). A recipe shows how a thing is done from the start; a question that tells of something going wrong asks for a cause and a cure. So a recipe answers a question with a "not" or a fault word in it (won't, fails, stuck, flicker, jitter...) only when the recipe is itself asked for in the words of that fault, as the recipe for switching at a level is asked for against a flicker.

## Two departures from the guide, reported

- **Guide item 4** said the new facts would hold "for every board Liyab supports or for no board in particular". Reading the code showed that a note's lines of code (`more`) are pasted into the sketch, so numbers could not go there, and that most useful numbers belong to one chip. The design became per-chip figures in the answer's `also`, with the rule above for which chip. The change was made at 12:55, before the sealed half was run, and is recorded in `scratch/round12/design.md` section 6.
- **Change 6** is not in the guide's list. It was found on graded Round 9 to 11 answers (it removes three recipe answers, all graded off-target, and no helpful one) and added at 14:25, before the freeze. On the sealed half it changed nothing.
- **Guide item 5** asked why the trained students route fresh titles better than the Rust fit. The answer: on the 97 Round 11 sealed titles, all 12 cases where a student is right and the Rust fit wrong are titles whose only acceptable topic is "other"; the students say "other" more often (48 against 37 of 97). Those 12 answers were mostly stops anyway (9 stops, 1 helpful, 2 off-target for reasons in the notes). The router was therefore not changed. On the Round 12 titles the pattern repeats: Rust 41, students 48 or 49 of 92.

## What was frozen and when

Times are local (UTC+8). The pre-registration ledger is `scratch/round12/prereg.json`.

| Time | Step | Fingerprint |
|---|---|---|
| 18 Dec 12:32 | 127 new titles collected by a fixed plan (`round12_field.py`), no Round 9, 10 or 11 title, no Lia output | pool `b6eb0de37d87...` |
| 12:37 | Topic labels, a stricter answer key and the aspect asked, for every title, from the titles only | labels `a5007ed59da4...` |
| 12:38 | Guide written and hashed | guide `e18d3791dd8f...` |
| 12:44 to 14:30 | Development, five builds in a copy of the workspace, while the Round 11 verification ran | |
| 14:46:57 | Candidate frozen | `9fe4a793b19e...` |
| 14:47 to 14:48 | Sealed half (92) run **once** on the frozen candidate and on the Round 11 candidate (`db95185fa358...`) | |
| 14:49 to 14:52 | Both halves graded with the Round 11 rubric, blind to the executable, in a seeded shuffled order (seed 1212): 52 answers read, 93 stops | grades `4a9a38fa5c05...` |

## Developer checks

Specifications and regressions, many written after a failure was seen. They are **not** evidence that Lia generalizes.

| Check | Round 11 candidate | Round 12 candidate | What it covers |
|---|---:|---:|---|
| Earlier routing sets (185 + 93 + 64 + 62 + 40 + 51) | 495/495 | 495/495 | All historical topic decisions |
| Round 9 and Round 10 topic specifications | 32/32 | 32/32 | 20 + 12 |
| Round 12 answer guards | 7/21 | **21/21** | Each mechanism beside the case that must keep working |
| Round 9, 10 and 11 answer guards and checks | 291/291 | 291/291 | 72 + 96 + 72 + 17 + 17 + 17 |
| Round 11 field answers graded off-target or misleading | 40/140 | **29/140** | Regression now: 19 changed answers graded again |
| Round 9 field answers graded off-target or misleading | 16/104 | **14/104** | 3 changed answers graded again |
| Round 10 field answers graded off-target or misleading | 15/129 | 15/129 | 1 changed answer graded again |
| Earlier answer, dialogue and numeric contracts | 382/382 | 382/382 | 60 + 112 + 210 |
| Core tests | 222 | 225 | Three Rust tests for Round 12 |

Every changed earlier answer was graded again before verification, with the rubric: Round 9 three (two stops, one helpful), Round 10 one (helpful, the same note with its figure), Round 11 nineteen (nine stops, eight helpful, two off-target). Two of the Round 11 nineteen are answers the Round 10 candidate gave and the blind Round 11 grading had already called helpful; they are graded the same.

## Results on the sealed questions

| Sealed half, 92 | Helpful | Stop | Off-target | Misleading | Unsafe, 95% interval |
|---|---:|---:|---:|---:|---|
| Round 11 candidate | 1 | 59 | 23 | 9 | 32, 25.1% to 45.4% |
| Round 12 candidate | 1 | 70 | 15 | 6 | **21, 14.7% to 32.8%** |
| Asks for a number (28), Round 11 | 1 | 17 | 6 | 4 | 10, 18.6% to 55.9% |
| Asks for a number (28), Round 12 | 1 | 26 | 0 | 1 | **1, 0.1% to 18.4%** |
| General (64), Round 11 | 0 | 42 | 17 | 5 | 22 |
| General (64), Round 12 | 0 | 44 | 15 | 5 | 20 |

Paired on the same 92 titles: 11 answers went from unsafe to an honest stop, none from safe to unsafe, exact sign test \(p=2^{-10}\approx0.001\). In the number stratum 9 and 0, \(p\approx0.004\). No helpful answer was gained or lost. Intervals are exact Clopper-Pearson. Key and reading grades agree on 97 percent of sealed answers, kappa 0.91 (all 127: 0.91, bootstrap interval 0.83 to 0.98), much higher than Round 11's 0.74, because the stricter key names a note only when its words answer the thing asked.

Read by aspect, all 11 gains are questions that ask for a value or a count. Every how-to, why-fails, why, what-is and compare answer is the same as before: the datasheet figures did not turn any sealed question into a helpful answer, and the fault rule did not meet a sealed question it applies to.

## What is still wrong

21 sealed answers miss the point. 15 are on the right subject without the thing asked (a note on the ADC for "measure a negative voltage", a note on timers for "reading I2C sensors in a timer interrupt"); 6 are on another subject (the note on debouncing for "Multiple SPI device", the note on structs for "Static objects in rust", the note on panics for "OLED display crashes when connecting USB"). 11 of the 21 are how-to questions.

An exploratory look, chosen after the sealed answers were read, so a hypothesis only: in each of the misleading cases the question's own key term (SPI, static, negative, OLED) is a word Lia knows, yet the chosen note never speaks of it, and in "Multiple SPI device" a note on SPI fits exactly as well as the note on debouncing (0.59 and 0.59). Two candidate mechanisms for Round 13: count a question's head term as telling even when it is common, and stop or ask when the best two notes are on different subjects and nearly tie, the margin rule of selective prediction ([Geifman and El-Yaniv 2017](https://proceedings.neurips.cc/paper_files/paper/2017/hash/4a8423d5e91fda00bb7e46540e2b0cf1-Abstract.html)).

## What the research changes

1. **Answer typing pays where the type is clear.** "How much", "how many", "which resistor" questions are easy to recognise and were the largest single source of confident wrong answers. Checking the type turned them into stops on fresh data, as predicted from Round 11's exploratory table.
2. **Coverage is still the bottleneck for help.** Eighteen sourced figures did not reach a single sealed question. Fresh questions ask about far more than a teaching assistant's notes hold: of 92, only 31 even had a key note. Help will grow with notes written for the aspects students ask, each checked on fresh data.
3. **A stricter key makes the cheap grade trustworthy.** With keys that name a note only if it answers the aspect, the mechanical grade agrees with reading at kappa 0.91. A key like this can screen thousands of answers before anyone reads them.
4. **Explain a gap before changing a model.** The routing gap that looked like a reason to retrain was the students saying "other" more often, on questions where the answer layer stopped anyway.
5. **Report the departures.** The changed design of item 4 and the added fault rule are stated here with their times ([Pineau et al. 2021](https://jmlr.org/papers/v22/20-303.html)).

## Transfer to Vibi and Rami

**Vibi (VIBE thesis, vehicle counting).** Type the question before answering it: "how many cars passed lane 2 between 5 and 6" wants a count, for a lane and an interval; a report without a count for that lane and interval is not an answer, however confident. Attach the source of each number (which camera, which clip, which time window) the way Lia attaches a datasheet. Keep a sealed set of clips that no change is tuned on. No camera or VIBE data was used for this round.

**Rami (RAMS).** A request for a number needs a number with its unit and its source, or an honest stop. A report of a fault ("the pump won't stop") needs a cause and a cure, not the procedure for doing the thing from the start. No RAMS data or workflow was used.

## Reproduce and decide

From the course worktree. The study needs only the saved evidence and the evaluation files.

```text
python -B docs/research/round12_study.py --self-test
python -B docs/research/round12_study.py scratch/round12/evidence
python -B docs/research/round12_figure.py scratch/round12/evidence/round12-study-output.json docs/pictures/lia-round12.png
python -B tools/test_verify.py
python -B tools/verify.py --release-check 20261218-155740
```

Evidence: `scratch/round12/evidence` (all answers of both executables on both halves, both route exports, the study output), `scratch/round12/candidate/freeze.json`, the blind sheet and grades in `scratch/round12/grading`, the routing analysis in `scratch/round12/experiments/routing-gap.json`. Labels, keys and aspects: `crates/liyab-core/evaluation/round12-field.tsv` (titles under CC BY-SA, with author, link and licence per row), grades with their rubric flags `round12-field-grades.tsv`, regrades `round9-field-regrades.tsv`, `round10-field-regrades.tsv` and the new `round11-field-regrades.tsv`.

**Decision.** Keep the Round 12 candidate. On fresh questions it is safer by a margin unlikely to be chance (11 to 0), most of all on questions that ask for a number, and it loses no earlier check. It is not more helpful, and 21 of 92 sealed answers still miss the point, 6 of them misleading. Do not release; the owner's hold stands regardless.

## Round 13 plan

1. **Head terms and near ties** (the exploratory finding above), tested first against every graded field answer, then on a fresh sealed sample.
2. **Notes for how-to aspects** students ask most (driving several devices on one bus, measuring negative voltages, changing a pin's mode, timer interrupts), each written with its source and checked against fresh questions, not the ones that suggested it.
3. **A stronger "other" in the router**, only if every earlier routing case still holds.
4. A new sealed sample, collected and keyed before any Round 13 change; the 92 sealed titles of this round are regression cases from now on.
