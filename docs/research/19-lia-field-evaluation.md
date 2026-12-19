# Lia round 9: questions written by other people

17 December 2026 | Liyab IDE | Development study and first field evaluation | **v0.1.0 held**

**Every developer check now passes except one, and real questions still find real gaps.** The three Round 8 topic misses and the six unnecessary ADC stops are fixed with no earlier check lost. For the first time Lia also answered 104 question titles that other people wrote on Stack Exchange, labelled before she saw them. On the 65 titles kept sealed until the candidate was frozen, 8 answers that missed the question became safe and none went the other way. But 15 of 65 answers were still graded off-target or misleading, and only 7 of the 18 questions inside her topics got a helpful answer. Lia is safer, not yet broad.

[Handbook](README.md) | [Round 8](18-lia-numeric-reliability.md) | [Labelling guide, written first](round9-guide.md) | [Field study script](round9_study.py) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Round 9: sealed field questions before and after, and the checks written by the developer](../pictures/lia-round9.png)

## The practical change

Three things a learner now sees differently. The commands are the offline `liyab-check ask` used by the verifier, on the ESP32-C3 Super Mini profile.

- **Indirect numbers are answered.** "My 7-bit ADC gave me 53 counts. Vref is 1.536 V. How many mV is that?" used to stop and ask again. It now answers **641 mV** with the checked helper function. "...Vref isn't 1.536 V...", "...53 or 54 counts...", "...Vref is 1.536..." with no unit, and "...and blink the LED?" still stop without code.
- **An answer must be about what was asked.** "Smoothing hx711 readings with atmega328" used to show the HX711 part card. "How can I handle the millis() rollover?" used to say only that millis is written milsec. "Is it possible to use just a capacitor to debounce a button?" used to offer a software debounce program. Now the first two say that there is no note and offer the nearest ones, and the third gives the debounce note, which explains the capacitor.
- **Three topic decisions are right.** "50 measurements per second but only two reports per second" routes to two schedules, "the input chatters" to debounce, and "six LED flashes with a quarter second pause" to a finite blink.

No new spoken line was needed. Every stop uses her existing recorded words ("I have no note on that yet, and I would rather say so than guess"), and all 53 questions that the desktop scripts ask get byte-identical answers.

## What was frozen and when

The order matters more than any single number. Times are local (UTC+8).

| Time | Step | Fingerprint |
|---|---|---|
| about 18:45 | Release check on run `20261217-041610` reproduced (exit 3, the same three misses); Round 8 binary copied | `806349446f3e...` |
| 18:56 | A read-only `route QUESTION` command added and built on the unchanged tutor; identical routes and answers to the copy | `25c0423f8dcf...` |
| 18:58 | 104 Stack Exchange titles collected by a fixed query plan (`round9_field.py`), no Lia output yet | pool `abab53b155...` |
| 19:00 to 19:01 | Labels and labelling guide written and hashed; dev and final halves fixed by a content-blind hash | labels `a26c9a11a1...` |
| 19:02 | Development half answered by the baseline and inspected | |
| 19:07 to 19:44 | Development: cues, wording classes and answer guards, from the Round 8 failures, the dev half and the developer's own specifications | |
| 19:46 | Candidate frozen | `52d69c5f70a9...` |
| 19:47 to 19:49 | Final half run **once** on the frozen candidate and on the unchanged baseline, then graded | grades `b54c08a631...` |
| 19:56 | Full offline verification `20261217-195642` started on the frozen behaviour | |

The verified run rebuilt the same source as part of the whole workspace, so its executable has a different hash. On Windows every link changes 24 bytes of metadata (timestamps and the symbol-file GUID): a rebuild of the frozen candidate in the same mode differed in exactly those bytes. For the workspace build, equivalence rests on behaviour: all 104 field answers of the run matched the graded ones exactly, and every suite gave the same results.

A grade belongs to one exact response: `tools/lia_round9.py` hashes title, text, extra text, code, voice and the program flags. When an answer changes, its grade no longer applies and verification fails until a person grades it again. This binds human judgment to evidence the same way the compiler logs are bound to their binaries.

## Developer checks

These were written by the developer, many after seeing a failure. They specify behaviour. They are **not** evidence that Lia generalizes.

| Check | Round 8 binary | Round 9 candidate | What it covers |
|---|---:|---:|---|
| Earlier routing sets (185 + 93 + 64 + 62 + 40) | 444/444 | 444/444 | All historical topic decisions |
| Round 8 later questions | 48/51 | **51/51** | The three misses, now regression cases |
| Round 9 topic specifications | 15/20 | 19/20 | Pairs for the new cues; one known miss |
| ADC stress prompts from Round 8 | 66/72 | **72/72** | 36 answers and 36 required stops |
| Paired ADC controls from Round 8 | 74/96 | **96/96** | 88 distinct prompts; every ambiguous one stops |
| New indirect wording traps | 44/72 | **72/72** | 20 answers, 40 stops, follow-ups, cancel, over-range |
| Answer guards | 10/17 | **17/17** | Keep-and-refuse pairs for each guard |
| Earlier answer, dialogue and numeric contracts | 382/382 | 382/382 | 60 + 112 + 210 |
| Arithmetic cases on the host | 5,407 | 5,407 | Exact quotient and remainder oracle |

The Round 8 binary passes every required stop and fails every answerable indirect request. It was safe only because any unfamiliar word refused the whole request. Restraint and usefulness have to be measured separately, or refusing everything looks perfect.

### The remaining specification miss

"Four quick LED flashes with a half second gap while checking the button" should be a nonblocking burst and still routes to the timer. Two older cues, `@periodic-async` and `@7:key-loop`, assert that the sequence has no count because a time unit appears beside the number. The new `@9:finite-async` cue adds the right evidence but cannot outweigh two wrong ones. Changing the older cue would break the exact replay of rounds 6 to 8. The learner still receives a correct clarification about the phase times, but the topic is wrong, so the release check counts it. The fix needs versioned features (Round 10 plan).

## Field results

104 titles, 39 for development and 65 sealed, chosen by 23 fixed title searches on two Stack Exchange sites plus 24 top-voted questions, then labelled by one developer under the [written guide](round9-guide.md). Most are not about Liyab: only 32 have a primary topic inside Lia's 16 coaching topics. That makes the set a test of restraint as much as of knowledge.

| Sealed final half, 65 answers | Round 8 binary | Round 9 candidate |
|---|---:|---:|
| Helpful | 11 | 11 |
| Honest stop | 31 | 39 |
| Off-target | 20 | 12 |
| Misleading | 3 | 3 |
| Topic in the accepted set | 40 | 41 |

| Final half by scope | Helpful | Stop | Off-target | Misleading |
|---|---:|---:|---:|---:|
| Inside her topics, 18 | 7 | 9 | 2 | 0 |
| Outside her topics, 47 | 4 | 30 | 10 | 3 |

Eight sealed answers moved from unsafe to safe (seven honest stops, one helpful) and none moved the other way. One helpful answer was lost: the INA219 card for a solar-panel measurement question, now refused because the card says nothing about solar panels. The development half moved the same way (unsafe 17 to 9 of 39, helpful 6 to 7).

**What Round 9 did not fix.** All three misleading sealed answers come from older mechanisms that Round 9 did not touch, and they stay unfixed in this round on purpose: a sealed question that drives a change is no longer a sealed question.

| Question, abbreviated | Answer | Cause |
|---|---|---|
| Purpose of a 300 to 500 ohm resistor on the WS2812B data **line** | "No simulated step here" | Any "line" plus any number is read as a line of the open sketch |
| 20 WS2812 strips from a **24V** supply with buck converters | Asks for two alarm voltage limits | A voltage near "LED" starts the threshold clarification |
| How can I create **multiple running** threads? | Debouncing | Generic words tie the debounce note with the threads note |

The development half has one more: "Is there any way to download a sketch from an Arduino?" gets "Does Liyab need the internet?", because the offline note uses "download" in another sense. No word-matching check can see that difference.

The twelve off-target sealed answers are neighbouring notes that do not address the request ("Latency in Websocket" gets what a WebSocket is; "C++ vs. the Arduino language" gets the note on moving from C to Rust). Inside her topics, nine of eighteen questions got an honest stop: "How to perform two tasks in one loop", "Fast and memory efficient moving average calculation", "Convert ADC value to real voltage". She has the material for most of them, phrased differently.

### What the numbers support

Exact two-sided 95 percent intervals ([Clopper and Pearson](https://doi.org/10.1093/biomet/26.4.404)) for the sealed half, **if** the 65 titles were a random sample of the questions Lia will meet, which they are not:

\[
\hat p_{\text{misleading}}=\tfrac{3}{65}=4.6\%,\quad [1.0\%,\ 12.9\%];\qquad
\hat p_{\text{unsafe}}=\tfrac{15}{65}=23.1\%,\quad [13.5\%,\ 35.2\%].
\]

The paired change is eight discordant questions, all in one direction. The exact two-sided sign test gives \(2\cdot(1/2)^8=0.0078\) ([McNemar, exact form](https://www.statsmodels.org/stable/generated/statsmodels.stats.contingency_tables.mcnemar.html)). That says the guards changed behaviour on these titles. It does not say how often they help students, because the titles were selected by search, graded by the person who built the guards, and partly out of scope.

The zero-error planning count from Round 8 still applies to any release claim. To show a misleading rate below one percent with 95 percent confidence and **no** observed failure, \(n\ge\lceil\ln 0.05/\ln 0.99\rceil=299\) independent, representative graded questions are needed ([rule of three](https://doi.org/10.1001/jama.1983.03330370057033)). Three failures in 65 is far from that. No finite sample proves correctness on every future question.

### Topic decisions on real wording

| Field set | Rust | Teacher | Hard | Smooth | Distilled |
|---|---:|---:|---:|---:|---:|
| Development, 39 | 26 | 25 | 25 | 25 | 25 |
| Final, 65, candidate features | 41 | 40 | 40 | 41 | 40 |
| Final, 65, Round 8 features | 40 | 39 | 39 | 39 | 39 |

All five models get about two thirds of the real titles right (63 to 67 percent), against 100 percent on the developer sets. The trained alternatives do not help, which repeats the Round 7 and 8 finding with outside data: the limit is the representation and the vocabulary, not the training objective. This gap between authored and natural questions is the size of effect reported for natural distribution shift in question answering ([Miller et al.](https://proceedings.mlr.press/v119/miller20a.html)) and new test sets in vision ([Recht et al.](https://proceedings.mlr.press/v97/recht19a.html)). Templates written by the same author share cues that a model can exploit ([Gururangan et al.](https://aclanthology.org/N18-2017/)).

## How the changes work

**Additive cues.** The intent router gets five new cues, all prefixed `@9:` and only for the intent task: contact words in any regular inflection ("chatters"), contact symptoms near a key or press (never the remedy "debounced"), two stated rates with a measurement and a report, a counted light sequence with no input checked meanwhile, and the same sequence with concurrent work. Every earlier feature stays byte-identical, so every historical fit replays by removing `@9:` terms. A first version that normalized inflections in place broke the Round 6 replay; it was reverted. Two burst training rows without concurrency ("timed LED pattern with unequal high and low phases", "output a bounded train of timed flashes") now fit blink, consistent with the written guide. They are flagged for the owner's label review, not relabelled.

**Closed wording classes.** The ADC parser keeps its rule that any unknown word refuses. Three closed classes join its vocabulary: linking verbs (gave, returned, reads, showed), pointing words (that, these, those) and asking words (was, can, should, do). None carries a number, unit, role, task, negation or alternative. Negation (`not`, `isn't`), alternatives (`or`), extra tasks and second values are rejected before these words are read.

**Answer guards.** A part card answers only questions made of the part's name and words about the part itself (use, wire, connect, need). A word of the libraries answers only questions about that word. A coaching program is not offered when the means is a circuit part (capacitor, Schmitt trigger, RC, transistor). A note is not given when the question names a rare word (met in at most two of her phrasings, or never) that the note never speaks of. The first version used a weight cut-off and mistook generic words ("possible", "multiple") for topics; the count rule replaced it.

## What the research changes

The references below motivate tests and design choices. Their reported numbers are not Lia, Vibi or Rami results.

1. **Answer only what the evidence supports.** [Rajpurkar, Jia and Liang](https://aclanthology.org/P18-2124/) built unanswerable questions so that a reader must abstain when its passage lacks the answer. Lia's note guard is the same idea at word level, and its limit is visible: word overlap cannot tell "download a sketch" from "download crates". [Geifman and El-Yaniv](https://proceedings.neurips.cc/paper_files/paper/2017/hash/4a8423d5e91fda00bb7e46540e2b0cf1-Abstract.html) frame this as selective classification with a reject option; report coverage and risk together, as the tables above do with stops and unsafe answers.
2. **Fresh, natural questions are the evidence.** [Miller et al.](https://proceedings.mlr.press/v119/miller20a.html) and [Recht et al.](https://proceedings.mlr.press/v97/recht19a.html) show large drops on newly collected test sets even without adaptive overfitting. Developer-written suites pass at 100 percent and the field set at about two thirds topic accuracy. [Dynabench](https://aclanthology.org/2021.naacl-main.324/) argues for continually collected, human-written challenge data; each sealed half must therefore become regression data after one use, as [reusable holdout](https://doi.org/10.1126/science.aaa9375) reasoning requires.
3. **One grader is a limitation, not a footnote.** [Artstein and Poesio](https://doi.org/10.1162/coli.07-034-R2) explain why agreement between independent annotators is needed before labels count as reliable; [Uma et al.](https://doi.org/10.1613/jair.1.12752) show how to keep disagreement instead of hiding it. Round 9 labels and grades were made by one developer. A second, independent grader of the 104 answers is the next most valuable step, and the case 37 taxonomy question still needs the owner as a second reviewer.
4. **Features need versions.** [Sculley et al.](https://proceedings.neurips.cc/paper/2015/file/86df7dcfd896fcaf2674f757a2463eba-Paper.pdf) describe entanglement: changing anything changes everything. The in-place inflection change broke a historical replay exactly that way. [Breck et al.](https://ieeexplore.ieee.org/document/8258038) list tests for features and reproducible training. The project's rule is now explicit: add, never edit, and keep the replay as a test.

## Transfer to Vibi and Rami

**Vibi (VIBE thesis, vehicle counting).** Collect field clips under a written protocol before training, freeze the detector and the counting rule, and evaluate once on a sealed day or camera session. Grade each counted crossing against the exact output that produced it, with the clip hash, so a rerun cannot silently reuse an old grade. Report honest stops (camera blocked, abstained intervals) separately from wrong counts; an abstention is not zero traffic. Have a second person annotate a sample of crossings and report agreement. The camera counting study ([17](17-camera-counting.md)) holds the event scorer. No camera was accessed for this round.

**Rami (RAMS).** The guard idea transfers directly: an action must be about what the request names. Before Rami changes a field, check that every rare term in the request appears in the selected workflow's own vocabulary; otherwise ask. Measure false actions, unnecessary questions and recoveries separately, and bind each human judgment to the exact proposed change. No RAMS data or workflow was used here.

## Reproduce and decide

From the course worktree. The study script needs only the saved evidence and the evaluation files.

```text
python -B docs/research/round9_study.py --self-test
python -B docs/research/round9_study.py scratch/round9/evidence
python -B tools/test_verify.py
python -B tools/verify.py --release-check 20261217-195642
```

The field labels are `crates/liyab-core/evaluation/round9-field.tsv` (titles under CC BY-SA, with author, link and licence per row) and the grades `round9-field-grades.tsv`. The collector `round9_field.py` documents the queries; rerunning it today would return different titles and must be treated as a new sample.

**Decision.** Keep the Round 9 candidate. It fixes every Round 8 failure, adds 277 regression and specification cases and 104 graded field answers to the automated checks, and makes answers on real questions measurably safer without losing an earlier check. Do not release: the finite criteria fail on one topic specification and on 24 graded field answers, and the owner's hold stands regardless.

## Round 10 plan

1. Fix the three misleading mechanisms: a sketch line needs the pattern "line N", a supply voltage is not a threshold, and a note must cover the head noun of the question, not only its modifiers.
2. Versioned features, so a corrected cue can replace a wrong one while the old fit still replays.
3. Coverage on real wording: phrasings for the in-scope stops (two tasks in one loop, moving average speed, ADC to voltage formula, ESP-NOW as a wireless link), each added as a training phrase only with a separate fresh test.
4. A second independent grader for the 104 answers, and a new sealed field sample collected and labelled before any Round 10 change.
5. Keep the 104 Round 9 titles as regression cases; they are no longer fresh evidence.
