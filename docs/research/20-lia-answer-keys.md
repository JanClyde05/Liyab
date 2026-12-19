# Lia round 10: answer keys written first

18 December 2026 | Liyab IDE | Development study and second field evaluation | **v0.1.0 held**

**More of her answers help, the share that misses the point barely moved, and the grading is now checked against keys written before she answered.** Round 10 fixed the three misleading mechanisms found in Round 9, corrected two training labels in the open, and gave features versions so that a corrected cue can replace a wrong one while every older fit still replays. On 89 new question titles kept sealed until the candidate was frozen, helpful answers rose from 12 to 16 and none was lost. Unsafe answers (off-target or misleading) fell only from 19 to 17: four became safe, and two new ones appeared, both caused by new phrasings. A key written for every title before any answer agrees with the reading grade on 91 percent of answers (Cohen's kappa 0.85). Lia is more useful, not yet safe enough to release.

[Handbook](README.md) | [Round 9](19-lia-field-evaluation.md) | [Guide and keys, written first](round10-guide.md) | [Field study script](round10_study.py) | [Figure script](round10_figure.py) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 10: sealed field questions before and after, and the checks written by the developer](../pictures/lia-round10.png)

## The practical change

What a learner now sees differently, with the offline `liyab-check ask` on the ESP32-C3 Super Mini profile.

- **A number is not a line of the sketch.** "What is the purpose of a 300 to 500 ohm resistor on the WS2812B data line?" used to answer "No simulated step here", as if it asked about line 300. A line is now only "line 12", "line no. 12" or "line #12".
- **A supply is not a level to switch at.** "Running 20 WS2812 strips from a 24V supply with buck converters" used to be asked for two alarm limits. A voltage beside supply words (supply, buck, converter, battery, power) is now a level only when the question says above, below, threshold or hysteresis.
- **A request about the light is not a question about its pin.** "Blink the onboard LED 3 times then stop" used to tell where the light is. When the coaching topic is clear, its own note answers first: here, blinking a number of times.
- **Small words are read as small.** "minimal code for multiple buttons de-bouncing" used to stop. "de-bouncing" is read as "debouncing" (a hyphen is joined only when she knows the joined word and not the first part, so "pull-up" stays apart), and "minimal" is no longer taken for the topic.
- **A near tie goes to the clear topic.** "Do I need a capacitor to debounce a button" scored the decoupling note 0.66 and the debounce note 0.65. When the topic router is confident, the topic's note wins a tie within 0.03.
- **More ways to ask.** 105 phrasings on 31 existing notes (two tasks at once, two decimal places, both cores, the heap, MQTT). The note on printing values now also shows `{:.2}`. No new spoken line: every answer still uses words that were recorded.

All 53 questions that the desktop scripts ask get byte-identical answers to the Round 9 candidate.

## What was frozen and when

Times are local (UTC+8). The pre-registration ledger is `scratch/round10/prereg.json`.

| Time | Step | Fingerprint |
|---|---|---|
| 17 Dec 22:25 | 129 new titles collected by a fixed plan (`round10_field.py`), no Round 9 title, no Lia output | pool `d2f93feaf373...` |
| 22:27 | Topic labels and an answer key for every title, written from the titles only | labels `e2a046654dc0...` |
| 22:28 | Guide written and hashed: key grading, reading grading, agreement, the label decision | guide `793d65375d1e...` |
| 22:29 | Development half (40) answered by the Round 9 candidate | key 4, stop 31, outside 5 |
| 22:36 to 23:59 | Development, 15 builds: the changes below, from Round 9 results, the development half and the developer's own specifications | |
| 23:30 to 23:45 | Experiment on stricter note guards, rejected and reverted (below) | |
| 18 Dec 00:03 | Candidate frozen | `72eea5f80bd2...` |
| 00:04 | Sealed half (89) run **once** on the frozen candidate and on the Round 9 candidate, then graded | grades `6145eab3159d...` |
| 00:16 to 00:48 | First full verification `20261218-001622`: every engineering stage it reached passed, but a self-check of the release step found that the guard plan held tuples, which do not survive the trip through the saved JSON. Stopped, fixed (lists), test added | |
| 00:49 | Full offline verification `20261218-004925` started on the fixed harness; the Rust source and the frozen behaviour unchanged | |
| 04:12 | Engineering passed on every stage; the release check exited 3, for field answers only | source `81761000...` |

The guide was not changed after results were seen. The verified run rebuilds the same source, so its executable differs from the frozen copy in the 24 bytes of link metadata Windows changes on every link; equivalence rests on behaviour, as in Round 9.

## Developer checks

Specifications and regressions, many written after a failure was seen. They are **not** evidence that Lia generalizes.

| Check | Round 9 candidate | Round 10 candidate | What it covers |
|---|---:|---:|---|
| Earlier routing sets (185 + 93 + 64 + 62 + 40 + 51) | 495/495 | 495/495 | All historical topic decisions |
| Round 9 topic specifications | 19/20 | **20/20** | The known miss, fixed by a versioned cue |
| Round 10 topic specifications | 11/12 | **12/12** | Six pairs that differ in one factor |
| Round 10 answer guards | 11/17 | **17/17** | Each mechanism beside the case that must keep working |
| Round 9 stress, controls, traps, guards | 257/257 | 257/257 | 72 + 96 + 72 + 17 |
| Round 9 field answers graded off-target or misleading | 24/104 | **20/104** | Regression now: nine changed answers graded again |
| Earlier answer, dialogue and numeric contracts | 382/382 | 382/382 | 60 + 112 + 210 |
| Workspace and verifier tests | 358 + 42 | 361 + 46 | Three Rust and four verifier tests for Round 10 |

## Two methods this round adds

**Versioned features.** Round 9 could not fix "four quick LED flashes with a half second gap while checking the button": two older cues (`@periodic-async`, `@7:key-loop`) wrongly assert that a count beside a time unit is no count, and editing them would break the replay of rounds 6 to 8. A new cue `@10:counted-async` now **supersedes** both. The export keeps every term, so each historical fit replays exactly; only the current fit leaves out what is superseded. The rule lives in two places that must agree, `SUPERSEDES` in `coach.rs` and in `tools/lia_study.py`, and the verifier refits the model in Python and requires the same decision as Rust on every row.

**Reviewed label corrections.** Three burst training rows had no concurrent work, which the written definition calls a blink. Following the practice of finding, reviewing and correcting label errors openly ([Northcutt et al. 2021](https://doi.org/10.1613/jair.1.12125); test-set errors average 3.3 percent across ten benchmarks and change model rankings, [Northcutt et al. 2021b](https://arxiv.org/abs/2103.14749)), two were corrected and one kept, each with its reason, in `crates/liyab-core/training/corrections.tsv`. The training file is never edited. The current fit uses the corrected label, every historical replay the original, and the export carries both.

**A replica bench for training rows.** Seven intent rows were added (four bursts, three blinks; 802 training rows in all). Candidate sets of rows were compared first on the Python replica of the Rust fit, which reproduces every Rust decision on every exported row, so a variant could be judged on all review sets in seconds before any build. The set kept has no miss on any review set or specification; one candidate row (a blink of a pin) was left out, since the set without it was the one with no miss.

## Field results

129 titles from Stack Exchange (Arduino, Electrical Engineering, Stack Overflow tagged Rust with embedded, ESP32, STM32 and Arduino), 40 for development and 89 sealed by a content-blind hash. 86 have a key; for 43 only an honest stop is acceptable. Only 15 of the 89 sealed titles have a primary topic inside her coaching topics, so this is again a test of restraint as much as of knowledge.

| Sealed half, 89 answers | Round 9 candidate | Round 10 candidate |
|---|---:|---:|
| Helpful | 12 | **16** |
| Honest stop | 58 | 56 |
| Off-target | 14 | 13 |
| Misleading | 5 | 4 |
| Key grade: in the key / stop / outside | 11 / 59 / 19 | 16 / 57 / 16 |

| Sealed half by scope | Helpful | Stop | Off-target | Misleading |
|---|---:|---:|---:|---:|
| Inside her topics, 15 | 6 | 7 | 2 | 0 |
| Outside her topics, 74 | 10 | 49 | 11 | 4 |

Four sealed answers became safe (a raw pointer for a hard-coded address instead of variables, the interrupts note instead of an ultrasonic sensor, two decimal places shown, an honest stop instead of the std way), and two became unsafe. Both new unsafe answers come from phrasings added this round: "Can you charge and use a Li-po battery at the same time?" now gets general battery facts, and "Arduino frequency measurement to 2 or 3 decimal places" gets the note on printing decimals, which is about printing, not measuring. A third phrasing, "both cores", sends "How do I use both cores on an RP2040 in Rust?" to the note on threads, which never explains the second core (the baseline was off-target there too, with the note on no_std). The development half moved the same way (helpful 1 to 14 of 40, unsafe 8 to 7), but it was used while developing and is not evidence.

**The four misleading sealed answers**, all from mechanisms that remain:

| Question, abbreviated | Answer | Cause |
|---|---|---|
| Converting an ADC value to equivalent temperature | Arduino words and their Liyab words | "analogRead" vocabulary matches "ADC value" |
| AC current sensor | A relay, with code | "AC" and mains words |
| 1-wire humidity sensor with ID | A board's own (MAC) address | "ID" and "address" in another sense |
| 5V vs 12V addressable LED efficiency | Asks for two alarm limits | Two voltages beside "LED"; the supply guard knows no "efficiency" or "vs" |

The last one shows the limit of a word-list fix: the Round 9 supply case is fixed, a sibling with other words is not.

### Two grades for each answer

Round 9 had one developer reading each answer. Round 10 adds a key written before any answer and grades it mechanically: the answer's recording is in the key, or it is a stop, or it is outside the key. The reading grade agrees when helpful meets the key, stop meets stop, and off-target or misleading meets outside.

| Agreement of key and reading | Answers | Percent agreement | Cohen's kappa |
|---|---:|---:|---:|
| Round 10 candidate, sealed | 89 | 92.1 | 0.85 |
| Round 10 candidate, all | 129 | 91.5 | 0.85 (bootstrap 95%: 0.76 to 0.93) |
| Round 9 candidate, all | 129 | 93.0 | 0.85 |

Kappa corrects agreement for chance ([Cohen 1960](https://doi.org/10.1177/001316446002000104)); values above 0.80 are usually read as strong, and below 0.60 too weak to support a claim ([McHugh 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3900052/)). The interval is a percentile bootstrap over questions, 2,000 draws with a fixed seed ([Efron 1979](https://doi.org/10.1214/aos/1176344552)). This is **not** agreement between two independent people: the same developer wrote the keys before the answers and the grades after them. It shows that the reading grade did not drift far from what was decided in advance. The seven sealed disagreements are shown, not resolved: three keys were too narrow (the FFI lesson for calling a C++ library, the INA219 lesson, stepping through the open sketch), three keyed answers turned out not to answer the question (battery facts, a WS2812 note for a pattern library, the threads note for using both RP2040 cores), and one stop was a misleading clarification. That last case is a flaw of mechanical grading: a question can be the wrong question.

### What the numbers support

Exact two-sided 95 percent intervals ([Clopper and Pearson](https://doi.org/10.1093/biomet/26.4.404)), **if** the 89 titles were a random sample of what Lia will meet, which they are not:

\[
\hat p_{\text{unsafe}}=\tfrac{17}{89}=19.1\%,\ [11.5\%,\ 28.8\%];\quad
\hat p_{\text{misleading}}=\tfrac{4}{89}=4.5\%,\ [1.2\%,\ 11.1\%];\quad
\hat p_{\text{helpful}}=\tfrac{16}{89}=18.0\%,\ [10.6\%,\ 27.5\%].
\]

The Round 9 candidate on the same titles: unsafe 19 of 89, [13.4%, 31.3%]. Paired, four answers became safe and two unsafe; the exact sign test gives \(p=0.69\). Four helpful answers were gained and none lost, \(p=2\cdot(1/2)^4=0.125\). Neither change is significant at this size. To show a misleading rate below one percent with 95 percent confidence and **no** observed failure still needs \(n\ge\lceil\ln 0.05/\ln 0.99\rceil=299\) independent, representative graded questions. No finite sample proves correctness on every future question.

### Topic decisions on real wording

| Field set | Rust | Teacher | Hard | Smooth | Distilled |
|---|---:|---:|---:|---:|---:|
| Development, 40 | 21 | 22 | 24 | 24 | 23 |
| Sealed, 89 | 37 | 35 | 40 | 41 | 40 |

The Round 9 candidate gives exactly the same counts: the Round 10 router changes are confined to counted, concurrent light requests, which these titles do not contain. All five models get 39 to 46 percent of the sealed titles right, against 100 percent on developer sets, repeating the Round 9 finding: the limit is the representation and the vocabulary, not the training objective. The accepted topics here include "other" for most titles, so these counts measure the router alone; the answer layer decides whether a wrong topic becomes a stop.

## A rejected experiment

The off-target answers in Round 9 were mostly general notes that miss the specific aspect asked ("Latency in Websocket" gets what a WebSocket is). Two stricter note guards were tried on the visible data only (Round 9 field, development half, desktop questions, 24 Ask cases) and **not kept**:

| Variant | Round 9 unsafe to stop | Round 9 helpful to stop | Development keys |
|---|---:|---:|---:|
| Current guard (a telling word is met in at most 2 phrasings) | | | 18 |
| Telling at most 4 | 4 | 2 | 16 |
| Telling at most 6 | 4 | 4 | 16 |
| The most informative word must be spoken by the note | 2 | 3 | 15 |

The third variant also handed answers to worse notes ("How do I print multiple variables in a string?" went to debouncing). Every variant bought safety with helpfulness, one for one at best. The reason is visible in how her weights work: each word weighs by how rare it is across all her phrasings, an inverse document frequency squared, so adding phrasings to one note changes the weight of shared words everywhere ([Robertson and Zaragoza 2009](https://doi.org/10.1561/1500000019)). Writing more ways to ask is document expansion; it raises recall and, without a matching check, lowers precision ([Nogueira et al. 2019](https://arxiv.org/abs/1904.08375)). Both new sealed failures are that effect. The record is `scratch/round10/experiments/note-guard-variants.json`.

## What the research changes

1. **Write the key first.** A key fixed before any answer turns part of grading into a mechanical step and gives the reading grade something to be checked against. Keep both, report their agreement, and show every disagreement.
2. **Correct labels openly, never in place.** Confident learning finds suspect labels from model disagreement; a person decides. A correction file with reasons, applied by the current fit only, keeps every old result reproducible.
3. **Version features like labels.** A superseding cue fixes a wrong one without breaking a replay. Breck et al.'s feature tests and Sculley et al.'s entanglement warning ([Round 9](19-lia-field-evaluation.md)) now have a concrete mechanism.
4. **Every phrasing is a change to the whole index, and a promise.** Add a phrasing only when the note's own words answer it: three phrasings this round (charging while running, two power sources at once, both cores) pointed questions at notes that do not answer them. Then test it against the field data already seen, and check the answers of other notes, not only the target.
5. **Report the experiment that failed.** The note-guard variants are kept with their numbers, as reproducibility reporting asks ([Pineau et al. 2021](https://jmlr.org/papers/v22/20-303.html)).

## Transfer to Vibi and Rami

**Vibi (VIBE thesis, vehicle counting).** Before a counting session is reviewed, write the expected counts per interval from an independent source (a manual tally of a sample, or a second camera) and grade the counter mechanically against it; then review the clips by eye and report the agreement between the two, with every disagreement listed. Correct a mislabeled training clip through a correction file, never by editing the dataset in place, so that every earlier model still retrains exactly. When a detection rule changes, add a new versioned rule that supersedes the old one, and keep the replay of the old counts as a test. No camera was accessed for this round.

**Rami (RAMS).** For each request in a test set, write the acceptable actions before running Rami (the key), grade mechanically, then read. A confirmation question can be a misleading answer when it asks for the wrong thing, as the "5V vs 12V" case shows; grade questions by what they ask, not only by the fact that Rami stopped. No RAMS data or workflow was used.

## Reproduce and decide

From the course worktree. The study needs only the saved evidence and the evaluation files.

```text
python -B docs/research/round10_study.py --self-test
python -B docs/research/round10_study.py scratch/round10/evidence
python -B tools/test_verify.py
python -B tools/verify.py --release-check 20261218-004925
```

Evidence: `scratch/round10/evidence` (all answers of both executables, both route exports, the study output), `scratch/round10/candidate/freeze.json`. Labels and keys: `crates/liyab-core/evaluation/round10-field.tsv` (titles under CC BY-SA, with author, link and licence per row), grades `round10-field-grades.tsv`, Round 9 regrades `round9-field-regrades.tsv`, specifications `round10.tsv`, corrections `crates/liyab-core/training/corrections.tsv`.

**Decision.** Keep the Round 10 candidate. It fixes the Round 9 specification miss and the three misleading mechanisms studied, adds 12 specification routes, 17 answer guards and 129 keyed and graded field answers to the automated checks, and helps on more real questions without losing an earlier check. Do not release: 17 of 89 sealed answers and 20 of 104 Round 9 answers still miss the point, and the owner's hold stands regardless.

## Round 11 plan

1. A check for the specific aspect a question asks (latency, both cores, at the same time, efficiency), measured on the Round 9 and Round 10 fields before it is kept, since word rarity alone trades help for safety one for one. Question answering has long used the expected answer type to constrain candidate answers ([Li and Roth 2002](https://aclanthology.org/C02-1150/)); the analogue here is the aspect a note must address.
2. Comparisons of two values ("5V vs 12V", "MOSFET or BJT") are questions, not limits: a structural rule, not another word list.
3. Each new phrasing tested against all field answers already seen; a phrasing that moves another note's answer needs a reason.
4. A second, independent human grader for a sample of the 233 graded field answers, the owner if possible.
5. A new sealed sample, collected and keyed before any Round 11 change; the 89 sealed titles of this round are regression cases from now on.
