# Lia round 11: question frames, subject words, and a check that was not kept

18 December 2026 | Liyab IDE | Development study and third field evaluation | **v0.1.0 held**

**The new rules fixed the failures they were written for, and fresh questions barely moved.** Round 11 taught Lia to notice when a question compares two things, asks for two things at once or asks for a recommendation, gave eight general notes a list of the subjects they may answer, and made a stand-in answer prove that it speaks what the first one was found by. Thirteen earlier field answers that missed the point are now honest stops, and no earlier check was lost. On 97 new titles kept sealed until the candidate was frozen, only three answers changed: unsafe answers went from 27 to 26 and helpful answers from 12 to 10. A learned abstention check, trained on the 233 graded answers of Rounds 9 and 10, failed its pre-registered rule and was not kept. A stricter written rubric, checked by a second grading pass, found the main lesson of the round: in 7 of the 12 sealed answers where Lia found the right topic note, the note did not answer the specific thing asked.

[Handbook](README.md) | [Round 10](20-lia-answer-keys.md) | [Guide and keys, written first](round11-guide.md) | [Field study script](round11_study.py) | [Figure script](round11_figure.py) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 11: sealed field questions before and after, and the checks written by the developer](../pictures/lia-round11.png)

## The practical change

What a learner now sees differently, with the offline `liyab-check ask` on the ESP32-C3 Super Mini profile.

- **A comparison needs a note that compares.** "Relay vs transistor for a small motor" no longer gets the note on a transistor alone; it gets an honest stop. "What is the difference between flash and RAM" still gets the note on flash and RAM, which speaks of both.
- **Two values compared are a question.** "12V vs 24V LED strip efficiency" is no longer asked for two alarm limits.
- **A general note answers only its own subject.** The relay note needs a relay, mains, a lamp or a load in the question, so "AC current sensor for a fridge" no longer gets wiring for a relay. "Humidity sensor with an ID" no longer gets the board's MAC address, "the equivalent temperature of this ADC value" no longer gets the table of Arduino words, and "how do I download a program from a board" no longer gets "Does Liyab need the internet?". Eight notes have such lists: relay, MAC address, Arduino words, offline use, C and Rust, decoupling, why Rust, and boot mode.
- **A stand-in must speak what the first answer was found by.** "Blink an LED with just a capacitor" used to get the note on decoupling capacitors, and after the first fix the note on blinking. Neither speaks of a capacitor blinking a light, so she now says she has no note.
- **Three phrasings removed.** "Charge and use a battery", "USB and external power at once" and "both cores" pointed questions at notes that do not answer them (found in Round 10).

All 53 questions the desktop scripts ask get the same answers as from the Round 10 candidate.

## What was frozen and when

Times are local (UTC+8). The pre-registration ledger is `scratch/round11/prereg.json`.

| Time | Step | Fingerprint |
|---|---|---|
| 18 Dec 10:18 | 140 new titles collected by a fixed plan (`round11_field.py`), no Round 9 or Round 10 title, no Lia output | pool `80e078a5393c...` |
| 10:22 | Topic labels and an answer key for every title, from the titles only | labels `bacc5648548e...` |
| 10:23 | Guide written and hashed: frames, the learned check and its keep rule, phrasing review, second grading pass | guide `21b36a5fd3d5...` |
| 10:24 | Development half (43) answered by the Round 10 candidate | key 11, stop 24, outside 8 |
| 10:24 to 10:26 | Second grading pass on 60 earlier answers, with the rubric | kappa 0.89 |
| 10:30 to 11:23 | Development, five builds: the changes above, from Round 9 and 10 results, the development half and the developer's own specifications | |
| during development | Learned abstention check tried and rejected (below) | |
| 11:45 | Candidate frozen | `db95185fa358...` |
| 11:45 to 11:50 | Sealed half (97) run **once** on the frozen candidate and on the Round 10 candidate. The first baseline attempt was cut off by a tool time limit before any of its answers were saved or read; the unchanged, deterministic baseline was run again | |
| 11:50 to 11:58 | Both halves graded with the rubric, blind to the executable, in a seeded shuffled order | grades `8cd567feb4f4...` |
| 12:06 | Full offline verification `20261218-120630` started | |
| 15:28 | Verification finished: all six stages passed (124 window runs, 2,900 compiler cases); profile exit 0 | Lia evidence `eaaed38a9f00...` |
| 15:29 | `--release-check 20261218-120630` exit 3: 16 of 104, 15 of 129 and 40 of 140 field answers off-target or misleading | |

The guide was not changed after results were seen. Two departures from it are reported here rather than hidden: the guide named a fourth frame, a question that asks for a limit or a quantity, which was **not built** in this round, so nothing below tests it; and the calibrator's threshold was chosen as the guide says, but the guide did not fix the risk level, so three levels are reported.

## Developer checks

Specifications and regressions, many written after a failure was seen. They are **not** evidence that Lia generalizes.

| Check | Round 10 candidate | Round 11 candidate | What it covers |
|---|---:|---:|---|
| Earlier routing sets (185 + 93 + 64 + 62 + 40 + 51) | 495/495 | 495/495 | All historical topic decisions |
| Round 9 and Round 10 topic specifications | 32/32 | 32/32 | 20 + 12 |
| Round 11 answer guards | 10/17 | **17/17** | Each mechanism beside the case that must keep working |
| Round 10 answer guards | 17/17 | 17/17 | |
| Round 9 stress, controls, traps, guards | 257/257 | 257/257 | 72 + 96 + 72 + 17 |
| Round 10 field answers graded off-target or misleading | 24/129 | **15/129** | Regression now: nine changed answers graded again |
| Round 9 field answers graded off-target or misleading | 20/104 | **16/104** | Regression now: four changed answers graded again |
| Earlier answer, dialogue and numeric contracts | 382/382 | 382/382 | 60 + 112 + 210 |
| Core and verifier tests | 221 + 46 | 222 + 51 | One Rust test and five verifier tests for Round 11 |

Every changed earlier answer was graded again before verification, as the guide requires: all thirteen are honest stops (`round9-field-regrades.tsv`, `round10-field-regrades.tsv`). One limitation was found and left: "can I sleep and keep the watchdog running at the same time" still gets the note on threads, because that note speaks of things at the same time without speaking of sleep or the watchdog.

## Three mechanisms

**Question frames.** Question answering has long used the type of answer a question expects to rule out candidates that cannot be right ([Li and Roth 2002](https://aclanthology.org/C02-1150/)); IBM's Watson checked each candidate against the expected type ([Murdock et al. 2012](https://doi.org/10.1147/JRD.2012.2187036)). Here the frame plays that part. A question put as a comparison (vs, versus, difference, compare, better than, tradeoff), as two things at once (at the same time, simultaneously, together, both) or as a recommendation (alternative, recommend, cheapest, what makes a good) is answered by a note only when the note itself speaks of the same frame, in its ways of being asked, its title or its text. A comparison is also answered by a note that speaks of every thing compared.

**Subject words.** A general note can carry a list of subjects, and then answers only a question that names one of them. This is the narrow form of a precondition: the relay note is right for "switch a lamp with a relay" and wrong for anything that merely says "AC".

**Stand-ins.** When the best note is vetoed, a later candidate stands in only if it speaks every word the first was found by. And when every candidate is set aside, a confident topic still decides: "is it possible to use just a capacitor to debounce a button" keeps the debounce note.

## The learned check that was not kept

Selective question answering under domain shift trains a small calibrator on features of the model's own behaviour to decide when to abstain ([Kamath, Jia and Liang 2020](https://doi.org/10.18653/v1/2020.acl-main.503)). Round 11 tried the same on Lia: a ridge logistic regression on eleven features of her retrieval (best score, how much of the question it covers, margin to the next candidate, question length, whether the answer is a note, and six frame flags), trained on the 96 graded Round 9 and Round 10 answers that were not stops (44 unsafe, 52 helpful). Cross-validation left out one field set at a time, so no prediction came from a model that had seen its set.

The withholding threshold was chosen in each fold by conformal risk control ([Angelopoulos et al. 2024](https://arxiv.org/abs/2208.02814)). With the loss of a question \(L_i(t)=\mathbb{1}[\hat p_i<t \text{ and the answer is unsafe}]\), which can only grow as the threshold \(t\) rises, stops counted with loss 0, and the bound \(B=1\):

\[
\hat t=\sup\Big\{t:\ \tfrac{n}{n+1}\hat R_n(t)+\tfrac{B}{n+1}\le\alpha\Big\},\qquad \hat R_n(t)=\tfrac1n\sum_{i=1}^{n}L_i(t).
\]

The pre-registered rule kept the check only if, over the held-out sets, it removed at least twice as many unsafe answers as helpful answers it withheld.

| Risk level \(\alpha\) | Unsafe removed | Helpful withheld | Kept |
|---:|---:|---:|:---:|
| 0.05 | 30 | 25 | no |
| 0.10 | 17 | 11 | no |
| 0.15 | 8 | 7 | no |

Out of fold, the calibrator ranks an unsafe answer above a helpful one with probability 0.62 (area under the ROC curve). Its single best features are the ones already used: a lower best score (0.65), lower coverage (0.61) and a smaller margin (0.60) go with unsafe answers; the frame flags alone are near chance (0.51 to 0.55). The largest cut that would have met two to one withholds 10 answers (7 unsafe, 3 helpful), but it was found after the fact and cannot be used. An earlier exploratory pass gave 21 removed and 18 withheld, the same conclusion; the saved script is the record (`scratch/round11/experiments/calibrator.py`).

The reason is the main finding of this round, seen from the other side: an answer from the right subject that misses the specific thing asked **looks like a good match** to every feature of word matching. The conformal guarantee also assumes that future questions are exchangeable with the graded ones, which searched forum titles and future students are not; it would have been reported as conditional on that.

## A second grading pass and a stricter rubric

The owner asked the developer to grade. A seeded random 60 of the 233 graded Round 9 and Round 10 answers (seed 11) were graded again from the question and the answer only, in shuffled order, without the earlier grades open, using five written yes or no questions: is it a stop; is the question one she should answer; is the answer on the same subject; does it address the specific thing asked; is it correct for the context. A stop is a stop; another subject or a wrong claim is misleading; the same subject without the thing asked is off-target; otherwise helpful.

The two passes agree on 56 of 60 answers (93.3 percent, Cohen's kappa 0.89; 0.92 with off-target and misleading merged). All four disagreements went the same way: the rubric was stricter (three helpful to off-target, one off-target to misleading). This measures one grader's consistency over time, not agreement between independent people. Round 11 is graded with the rubric, both executables alike, so its paired comparison is fair, but its rates are **not** directly comparable with the holistic grades of Rounds 9 and 10.

## Field results

140 titles from Stack Exchange (Arduino, Electrical Engineering) and Stack Overflow (Rust with embedded, ESP32 or STM32; Arduino with ESP32), from 22 phrases on the parts and techniques her lessons teach and two comparison phrases. 43 for development, 97 sealed by a content-blind hash. 69 have a key; for 71 only an honest stop is acceptable.

| Sealed half, 97 answers | Round 10 candidate | Round 11 candidate |
|---|---:|---:|
| Helpful | 12 | 10 |
| Honest stop | 58 | 61 |
| Off-target | 21 | 21 |
| Misleading | 6 | 5 |
| Key grade: in the key / stop / outside | 13 / 59 / 25 | 12 / 62 / 23 |

| Sealed half by scope, Round 11 candidate | Helpful | Stop | Off-target | Misleading |
|---|---:|---:|---:|---:|
| Inside her topics, 13 | 5 | 5 | 3 | 0 |
| Outside her topics, 84 | 5 | 56 | 18 | 5 |

**The three sealed answers that changed:**

| Question | Round 10 candidate | Round 11 candidate | Why |
|---|---|---|---|
| Disabling i2c internal pull up resistors | How to comment lines out (misleading) | Honest stop | The pull-up and I2C notes never speak of disabling; the note on commenting lines out may no longer stand in, since it never speaks of pull-ups |
| Warning when verifying sketch with VS code | What a warning is (helpful) | Honest stop | "VS" in "VS Code" was read as a comparison |
| Arduino USB Power vs External Power Supply | Power for the board (helpful) | Honest stop | The comparison check asks the note to speak every word of the question, and the note never says "Arduino", which names the board, not a thing compared |

Both lost helpful answers come from the comparison frame, one from a product name and one from a coverage rule that is too strict. The development half moved the same way in miniature (unsafe 16 to 14 of 43, helpful 3 to 3), and it was used while developing.

### Right subject, wrong thing

The key grade says only whether the answer came from the note the key names. Of the 12 sealed answers that met their key, 7 did not answer the question:

| Question | Answer | What was missing |
|---|---|---|
| How do I calculate the required value for a pull-up resistor? | Ohm's law | Any guidance on a pull-up value |
| Is there a correct resistance value for I2C pull-up resistors? | I2C | A value: the note says only that pull-ups are needed |
| What is the real lifetime of EEPROM? | Keeping a value without power | A figure beyond "many thousands of writes" |
| Multiple buttons on single interrupt, how to debounce? | Debouncing | Several buttons on one interrupt |
| When should I use a transistor, mosfet, and when a relay? | A transistor as a switch | When to choose a relay |
| How to choose a flyback diode for a relay? | The diode across a coil | How to choose one |
| Sharing values between functions in rust | Sharing a value with an interrupt | Passing values between functions |

The development half had 8 more of the same kind. So the key grade overstates help, and the reading grade is the one that matters. Lia usually reaches the right subject now; what she lacks is a note for the **aspect** asked: a value, a count, a choice, a failure.

### What the numbers support

Exact two-sided 95 percent intervals ([Clopper and Pearson 1934](https://doi.org/10.1093/biomet/26.4.404)), **if** the 97 titles were a random sample of what Lia will meet, which they are not:

\[
\hat p_{\text{unsafe}}=\tfrac{26}{97}=26.8\%,\ [18.3\%,\ 36.8\%];\quad
\hat p_{\text{misleading}}=\tfrac{5}{97}=5.2\%,\ [1.7\%,\ 11.6\%];\quad
\hat p_{\text{helpful}}=\tfrac{10}{97}=10.3\%,\ [5.1\%,\ 18.1\%].
\]

The Round 10 candidate on the same titles: unsafe 27 of 97, [19.2%, 37.9%]. Paired, one answer became safe and none unsafe, exact sign test \(p=1.0\); no helpful answer was gained and two were lost, \(p=0.5\). Nothing changed significantly. Key and reading agree on 87 percent of sealed answers (kappa 0.74) and on 84 percent of all 140 (kappa 0.71, percentile bootstrap 95 percent interval 0.61 to 0.80, 2,000 draws, seed 11), above the 0.60 floor ([McHugh 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3900052/)) but lower than Round 10's 0.85, because the stricter rubric reads more keyed answers as off-target. To show a misleading rate below one percent with 95 percent confidence and no observed failure still needs \(n\ge\lceil\ln 0.05/\ln 0.99\rceil=299\) representative graded questions.

### Topic decisions on real wording

| Field set | Rust | Teacher | Hard | Smooth | Distilled |
|---|---:|---:|---:|---:|---:|
| Development, 43 | 16 | 19 | 20 | 19 | 20 |
| Sealed, 97 | 51 | 52 | 62 | 62 | 62 |

The router did not change in this round (both exports are identical), so the baseline gives the same counts. On these titles the three trained students pick an accepted topic more often than the Rust fit, 62 against 51 of 97, a wider gap than in Round 10 (40 or 41 against 37 of 89). Most accepted topics here are "other", which favours a model that says "other" more readily; why the students do so is a question for Round 12.

## An exploratory finding for the next round

Chosen **after** the Round 11 answers were read, so it is a hypothesis, not a result: every answered field question that asks for a number ("how many", "what is the frequency", "a correct value", "how high", "the real lifetime", "choose the value") was off-target, in all three field sets. Seven were answered, none helpfully; two were honest stops. A note that gives no number cannot answer a question that asks for one, which is exactly the limit-or-quantity frame the guide named and the build left out. Such a veto can only turn an answer into a stop. The literature adds a warning: the unanswerable questions of SQuAD 2.0 were written to contain a plausible answer of the right type so that type matching alone would fail ([Rajpurkar, Jia and Liang 2018](https://doi.org/10.18653/v1/P18-2124)), and a separate verifier that checks the answer against the question did better ([Hu et al. 2019](https://doi.org/10.1609/aaai.v33i01.33016529)). A number in a note is necessary, not sufficient.

## What the research changes

1. **Fresh data decides.** The mechanisms fixed 13 known unsafe answers on data already seen and 1 on new data. Rules written from observed failures cure those failures; new wording brings new ones. Without the sealed half this round would have looked like a large gain.
2. **Grade the aspect, not the topic.** A key that names only a topic note overstated help in 7 of 12 sealed cases. Keys should name the subject and the aspect asked (for example `pull-up:value`).
3. **A learned check needs features that see the failure.** Scores of word matching cannot tell a right-subject, wrong-aspect answer from a good one. A calibrator is only as good as its features, and conformal control only spends the signal it is given.
4. **Write the rubric down and grade twice.** The written rubric was consistent with itself (kappa 0.89) and stricter than holistic reading; it exposed the leniency of the topic key. The price is comparability with earlier rounds, which is stated wherever rates are compared.
5. **Report the deviation and the failed experiment.** The frame left out, the interrupted baseline run and the rejected calibrator are all in the record with their numbers ([Pineau et al. 2021](https://jmlr.org/papers/v22/20-303.html)).

## Transfer to Vibi and Rami

**Vibi (VIBE thesis, vehicle counting).** A counter can be on topic and still wrong in the aspect that matters: it sees vehicles but counts the wrong direction, the wrong lane, or a stopped car twice. Grade each count by aspect (class, direction, lane, interval), not only by whether a vehicle was seen. A confidence score built only from detector scores will not see a direction error, just as Lia's calibrator could not see a missing aspect; give it a feature that measures the aspect, such as how consistent a track's direction is. Keep a sealed set of clips that no change is tuned on. No camera was accessed for this round.

**Rami (RAMS).** A request put as a comparison, as two tasks at once, or as a recommendation needs a response that addresses that frame, and a request for a number (how much, how long, how many) needs a number or an honest stop. Check product names before reading "vs" as a comparison. No RAMS data or workflow was used.

## Reproduce and decide

From the course worktree. The study needs only the saved evidence and the evaluation files.

```text
python -B docs/research/round11_study.py --self-test
python -B docs/research/round11_study.py scratch/round11/evidence
python -B scratch/round11/experiments/calibrator.py
python -B tools/test_verify.py
python -B tools/verify.py --release-check 20261218-120630
```

Evidence: `scratch/round11/evidence` (all answers of both executables on both halves, both route exports, the study output), `scratch/round11/candidate/freeze.json`, the calibrator data and result in `scratch/round11/experiments`, the second grading pass in `scratch/round11/regrade`. Labels and keys: `crates/liyab-core/evaluation/round11-field.tsv` (titles under CC BY-SA, with author, link and licence per row), grades with their rubric flags `round11-field-grades.tsv`, regrades `round9-field-regrades.tsv` and `round10-field-regrades.tsv`.

**Decision.** Keep the Round 11 candidate. It turns 13 known unsafe answers into honest stops, adds 17 answer guards and 140 keyed, rubric-graded field answers to the automated checks, and loses no earlier check. On fresh questions it is as safe as Round 10 within any measurable difference and slightly less helpful, both losses from the comparison rule. Do not release: 26 of 97 sealed answers still miss the point, 5 of them misleading, and the owner's hold stands regardless.

## Round 12 plan

1. **Answer types.** A question that asks for a number (a count, a value, a frequency, a duration, a limit) is answered only by a note that gives one for that attribute. Test it first against every graded field answer (no helpful answer may be lost), then on a fresh sealed sample.
2. **Aspect keys.** Keys name the subject and the aspect, so the mechanical grade stops overstating help.
3. **Repair the comparison rule.** "VS Code" is a name. A comparison needs a note that compares, not one that merely contains both words (the notes on EEPROM and on a relay passed that way in development and still did not compare), and only the things compared should count, not a word that names the board.
4. **Two things at once** needs a note that speaks of both things, not only of "at the same time".
5. **Notes for the aspects most asked**, written with their sources: typical pull-up values, the interrupt pins of common boards, PWM frequencies, EEPROM and flash endurance, choosing a flyback diode. Coverage of aspects, not routing, is now the bottleneck.
6. **Routing:** find out why the trained students route fresh titles better than the Rust fit (62 against 51 of 97).
7. A new sealed sample, collected and keyed before any Round 12 change; the 97 sealed titles of this round are regression cases from now on.
