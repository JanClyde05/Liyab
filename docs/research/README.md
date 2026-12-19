# Training and testing small assistants

Liyab IDE | Created by Jan Clyde T. Talosig | Research handoff, 18 December 2026 (Round 13)

**Start with the task, not the teacher.** If the system can give the right label and still do the wrong thing, it needs two tests. In Lia, classifying a question is not the same as producing a correct Rust program. In traffic counting, recognizing a vehicle in one image is not the same as counting its crossing once. Transfer the test design between projects. Do not transfer scores, canned answers, calibration thresholds or model weights by assumption.

## Find the evidence

[Import 105 references into your citation manager](ai-references.bib). These are the sources linked here and in studies 16 to 24, including preprints, published papers, benchmark definitions, statistics documentation and public guidance. They are not 90 replications. Cite the specific source that supports each claim; check for a final published version and any changes to applicable rules before submitting a thesis. Separate published findings, our synthetic experiments and planned work on your camera.

| Question | Record |
|---|---|
| What happened in the latest round? | [24. Notes that declare what they answer, a sentence encoder in Rust, and no candidate](24-lia-declared-points.md): every note lists the questions it answers and a small encoder in Rust measures how near a question comes to them; no rule reached 90% on development questions without breaking earlier tests, so no candidate was frozen and the 663 sealed questions stay sealed. |
| And Round 13? | [23. Named things, notes for the aspect asked, and a sealed half nobody read](23-lia-named-things.md): a note or a lesson step answers only when it speaks of at least one thing the question names, and eight notes were written for aspects earlier questions asked; on 91 sealed titles 4 misleading answers became honest stops and none went the other way, helpful answers stayed at 8, and none of the new notes reached a sealed question. Her error rate among the answers she gives, measured for the first time: 0.64. [Guide and keys, written first](round13-guide.md). |
| And Round 12? | [22. Answer types, figures with sources, and a sealed test](22-lia-answer-types.md): a question that asks for a number is answered only by a note that gives one, with datasheet figures for the chip in front of the student; on 92 sealed titles 11 unsafe answers became honest stops and none went the other way, but she is not more helpful. [Guide and keys, written first](round12-guide.md). |
| Can I rerun the Round 13 study? | [Field study](round13_study.py) and [figure](round13_figure.py) from saved evidence, [collector](round13_field.py), [labels, keys and strata](../../crates/liyab-core/evaluation/round13-field.tsv), [grades with rubric flags](../../crates/liyab-core/evaluation/round13-field-grades.tsv), [where the new notes' facts come from](round13-note-sources.md). |
| Can I rerun the Round 12 study? | [Field study](round12_study.py) and [figure](round12_figure.py) from saved evidence, [collector](round12_field.py), [labels, keys and aspects](../../crates/liyab-core/evaluation/round12-field.tsv), [grades with rubric flags](../../crates/liyab-core/evaluation/round12-field-grades.tsv), [figure sources](round12-figure-sources.md) and [Round 12 contracts](../../tools/lia_round12.py). |
| And Round 11? | [21. Question frames, subject words, and a check that was not kept](21-lia-question-frames.md): a third sealed field sample graded with a written rubric, a second grading pass, a learned abstention check rejected by its pre-registered rule, and the finding that a right topic note often misses the thing asked. [Guide and keys, written first](round11-guide.md). |
| Can I rerun the Round 11 study? | [Field study](round11_study.py) and [figure](round11_figure.py) from saved evidence, [collector](round11_field.py), [labels and keys](../../crates/liyab-core/evaluation/round11-field.tsv), [grades with rubric flags](../../crates/liyab-core/evaluation/round11-field-grades.tsv) and [Round 11 contracts](../../tools/lia_round11.py). |
| And Round 10? | [20. Answer keys written first](20-lia-answer-keys.md): a second sealed field sample, keys written before any answer, agreement of key and reading grades, versioned features and open label corrections. [Guide and keys, written first](round10-guide.md). |
| Can I rerun the Round 10 study? | [Field study](round10_study.py) and [figure](round10_figure.py) from saved evidence, [collector](round10_field.py), [labels and keys](../../crates/liyab-core/evaluation/round10-field.tsv), [grades](../../crates/liyab-core/evaluation/round10-field-grades.tsv), [label corrections](../../crates/liyab-core/training/corrections.tsv) and [Round 10 contracts](../../tools/lia_round10.py). |
| And Round 9? | [19. Questions written by other people](19-lia-field-evaluation.md): the first sealed field evaluation, with grades bound to exact answers. [Labelling guide](round9-guide.md). |
| Can I rerun the field study? | [Field study](round9_study.py) from saved evidence, [collector](round9_field.py), [field labels](../../crates/liyab-core/evaluation/round9-field.tsv), [grades](../../crates/liyab-core/evaluation/round9-field-grades.tsv) and [Round 9 contracts](../../tools/lia_round9.py). |
| What happened before that? | [18. Did Lia preserve the numbers?](18-lia-numeric-reliability.md) separates training, answer changes, code execution and remaining failures. |
| Can I rerun the new controls? | [Extra study](round8_probe.py), [numeric checks](../../tools/lia_numeric.py), [ADC pairs](../../crates/liyab-core/evaluation/round8.tsv) and [new intent questions](../../crates/liyab-core/evaluation/round8-audit.tsv). |
| What led to this round? | [16. Lia: which changes actually helped?](16-lia-training-and-transfer.md) includes the negative results, held-out miss and training protocol. |
| Can this be used in Vibi's camera thesis? | [17. Vehicle crossing study](17-camera-counting.md) and [offline scorer](vehicle_events.py). Design and synthetic tests only. No recordings or trained vision model. |
| What made the earlier student fail? | [14. Distillation and correctness](14-lia-distillation-and-correctness.md) and [training-only filter experiment](14-teacher-filter.py). |
| How can an assistant decide to ask? | [15. Clarification and reliability](15-lia-clarification-and-reliability.md), a worked multi-turn decision model. |
| How are the app and trial students checked? | [Verification](../VERIFICATION.md), [test history](../TESTS.md), [training and answer contracts](../../tools/lia_study.py), [independent scorer](../../tools/lia_reliability.py). |
| What can I rerun without a board, camera, network or GPU? | [Four-way student trial](distill_study.py) and [event scorer](vehicle_events.py). The portable snapshot contains a training-only input, saved study outputs, replay instructions and SHA-256 inventory. |

The experimental Python components need Python 3.11 or newer and the standard library. The student trial imports the accompanying study module from this tree; preserve the relative folder layout. The counting tool is self-contained. Only a full Liyab checkout with the development toolchain and local prerequisites can rebuild the actual app. Run from the checkout or extracted snapshot root:

```text
python -B docs/research/distill_study.py --self-test
python -B docs/research/vehicle_events.py --self-test
python -B docs/research/vehicle_events.py --demo
```

The notes below are a reuse protocol, not evidence of any VIBE or RAMS performance. No VIBE or RAMS files, student conversations, camera feeds, annotator identities or learner sketches were used. All reported Lia measurements use authored project examples. This is a selected primary-source review, not a systematic review of all AI research. Inspect the originals and your institution's requirements before citing or collecting data.

## Worked lesson from Lia

**In:** a learner asks what voltage a raw count represents at a given bit width. **Missing:** the reference and scale model. **Bad response:** assume the supply voltage or answer a nearby lesson. **Useful response:** request the missing reference; once specified, verify the computation against an independent model. **Separate scores:** topic match, appropriateness of the question, correctness of the result, and whether any unjustified code was offered. Scoring only the nicest-looking result hides failure. See [case 31](16-lia-training-and-transfer.md#case-31-why-the-answer-and-the-route-disagree).

**Round 8 update.** Lia now asks for the reference and uses the supplied value across turns. The old topic miss was fixed. The new trial produced three other topic errors and six unnecessary requests for clarification in a supplementary wording test. Two of the three topic misses were shared by every compared model. An agreeing panel is not an independent reference. [Follow the numbers from the question to the result](18-lia-numeric-reliability.md).

**Round 9 update.** All Round 8 failures are fixed, and Lia answered 104 titles written by other people, labelled before she saw them. Developer checks pass at 100 percent; the same router gets about two thirds of topics right on the real titles, and 15 of the 65 sealed answers were still off-target or misleading. The answer guards turned 8 unsafe answers safe and none the other way. Authored tests measure the specification; only outside questions measure the assistant. [See what the real questions found](19-lia-field-evaluation.md).

**Round 10 update.** A key of acceptable answers was written for each of 129 new titles before Lia answered any of them. On the 89 sealed titles, helpful answers rose from 12 to 16 with none lost, but unsafe answers fell only from 19 to 17: two new ones came from phrasings added this round. The key and the reading grade agree on 91 percent of answers (kappa 0.85), which checks the grading, not the assistant. Every phrasing changes the weights of the whole index and must be answered by its note's own words. [See what the keys showed](20-lia-answer-keys.md).

**Round 11 update.** Lia learned to notice comparisons, two things at once and requests for a recommendation, and eight general notes now answer only questions that name their subject. Thirteen earlier answers that missed the point became honest stops, yet on 97 fresh sealed titles only three answers changed: unsafe 27 to 26, helpful 12 to 10. A learned abstention check failed its pre-registered two-to-one rule and was not kept. A written rubric, graded twice, showed that 7 of the 12 sealed answers from the right topic note still missed the specific thing asked. Rules written from seen failures fix those failures; only fresh questions show whether the assistant improved. [See what the frames and the rubric showed](21-lia-question-frames.md).

**Round 14 update.** Every note now declares the questions it answers, written from its own words, and a small sentence encoder (all-MiniLM-L6-v2, 45 MB, run in Rust and held to its reference) measures how near a question comes to them. On 678 development questions, answering only when a question comes very near gives 81 to 83% helpful answers but answers few and stops questions students type in the window; keeping her usual answer only when it comes near enough keeps every earlier test but gives 58 to 66%. By the guide's fallback rule no candidate was frozen: the gate is in the code switched off, she answers as in Round 13, and the sealed questions stay unread for Round 15: a note checker trained by distillation, and more notes. [Study 24](24-lia-declared-points.md).

**Round 13 update.** A note or a lesson step now answers only when it speaks of at least one thing the question names (SPI, OLED, EEPROM, static, MQTT; not words like value, pin or time), and eight notes were written for aspects that earlier questions asked about. On 91 fresh sealed titles that nobody read before the candidate was frozen, 4 misleading answers became honest stops and none went the other way (exact sign test p = 0.125, so not established); misleading answers fell from 5 to 1, helpful answers stayed at 8, and none of the eight notes reached a sealed question. When she does answer a fresh question, 14 of her 22 answers are still off-target or misleading. [See what naming the thing changed](23-lia-named-things.md).

**Round 12 update.** Lia now reads what kind of answer a question wants. A question that asks for a number (how many, how much current, which resistor, what frequency) is answered only by a note that gives a number of that kind, and eighteen datasheet figures, each with its source, are shown for the chip in front of the student. On 92 fresh sealed titles, 11 unsafe answers became honest stops and none went the other way (exact sign test p = 0.001); on the 28 that ask for a number, unsafe answers fell from 10 to 1. Helpful answers did not rise (one before, one after): the figures reached none of the sealed questions. [See what typing the answer changed](22-lia-answer-types.md).

For **Vibi**, annotate crossings independently of the detector and count matched events, not just total cars. For **Rami**, mark which fields authorize a proposed action and which changes require a new question. In both projects, split by origin, test on omitted or conflicting fields, and compare a simple baseline, a student with and without the teacher, and a rule-based check of the final result. No VIBE or RAMS evidence was collected in this round.

## One experiment other researchers can reuse

1. **Define the outcome.** Choose the smallest decision whose correctness can be checked independently of the teacher. Record supported tasks and what to do if data are missing, contradictory or outside scope. Write down the cost of a wrong action and of an unnecessary interruption. Never count an abstention as a correct substantive answer.
2. **Make a reference set.** Include unambiguous positives, minimal pairs where one word must change the action, paraphrases where the action must not change, hard negatives sharing vocabulary, no-information cases, conflicts and recovery turns. Label both intention and required outcome *before* examining predictions. Double-label a stratified portion; preserve disagreement and adjudication, not just the final label. Synthetic fixtures improve coverage, not population representativeness.
3. **Split by origin first.** Keep each problem, template, user session, source document, road scene, augmentation and teacher rewrite with its parent. Separate model fitting, development/choice of settings, confidence calibration and a last untouched test. Never send audit rows to a teacher for generating training material. Check exact and normalized duplicates, near-neighbors and meaning manually. For future performance, hold out later times. For new-site claims, reserve entire sites. Once a result drives a change, that set is development evidence forever.
4. **Build an inexpensive comparison.** Include the current system, a reference implementation with known limits, a supervised student, the same student with label smoothing, and the student with teacher targets. Use the same rows, feature budget, seeds, optimization budget and scoring rules. Add rows alone and features alone as separate controls. When practical, measure the teacher itself. A larger teacher does not make its outputs ground truth.
5. **Fit without self-grading.** For a fitted teacher, generate soft labels out of fold, excluding all siblings of each example. Inside every outer fold, fit transforms, retrieval indexes, teacher and students without that fold. Compare soft teacher scores only for aligned labels. If only hard examples or text are available, call it supervised or synthetic-data training, not soft-logit distillation. Reject malformed, unsupported or unverified solutions; retain a review queue rather than silently discarding the hardest cases. No online learning from unreviewed user input.
6. **Check the final action.** Apply deterministic constraints to required units, compatible devices, approved documents, valid ranges or geometry. A classifier proposes, it cannot supply missing facts or permission. Check both a valid mutation and a forbidden one on the same starting state. Compare final behavior to an independent oracle, not string similarity to the teacher. For code, use explicit contracts, negative fixtures, compiler diagnostics and controlled traces. Compilation alone is not correctness.
7. **Choose once.** Predeclare the primary metric and margins, including which subgroup regressions are unacceptable. Use development and calibration data only. If a candidate is tied, worse on critical slices or outside the resource budget, keep the simpler validated system. Record first exposure, every change, failures, missing data, compute/latency and the rollback point. Evaluate once on a separately controlled audit. If gates fail, keep the hold. No result in this folder authorizes deployment.

### A field sample in one afternoon (Round 9)

What Round 9 did, in an order any project can repeat:

1. **Collect before you look.** Write the source and the selection rule (search phrases, sites, how many per query, the date) in a script. Collect once and keep the raw pool with its hash.
2. **Label before you run.** Write the label definitions, then label every item, listing every acceptable label rather than forcing one. Hash the guide and the labels together with the time.
3. **Split by a rule that cannot see content.** Hash each item's stable identifier with a fixed salt; a fixed share goes to a sealed half. Nobody runs the sealed half until the candidate is frozen.
4. **Freeze, then run once.** Record the candidate's hash. Run the sealed half on the candidate and on the unchanged baseline in the same minute. Grade both under rules written before.
5. **Bind each grade to the exact output.** Store a hash of what the system said next to the grade. A later run that says anything different has no grade until a person gives one.
6. **Retire the sealed half.** After one use it is regression data. The next claim needs a new sample.

For **Vibi**, the item is a counted crossing in a sealed day of video, the output hash is the event record, and an abstained interval is graded as unobserved, not as zero. For **Rami**, the item is a request with its proposed change, and the grade separates false actions, unnecessary questions and successful recoveries.

### Write the key before the answer (Round 10)

1. **Key every item when you label it.** List the outputs that would genuinely help, or mark that only an honest stop is acceptable. Hash the key with the labels.
2. **Grade twice.** First mechanically from the key (in the key, stop, outside), then by reading. Report percent agreement and Cohen's kappa, and list every disagreement instead of resolving it.
3. **Read the stops too.** A clarifying question can ask for the wrong thing; the mechanical grade calls it a stop.
4. **Correct labels in a file, never in place.** Each correction names the original, the new label and the reason; the current model uses it, every historical replay ignores it.
5. **Version features.** A new rule may supersede an older one for the current fit, while the export keeps both so that old fits replay exactly.

For **Vibi**, the key is an independent tally of crossings for a sampled interval, written before the counter runs; a relabelled clip goes through a correction file. For **Rami**, the key lists acceptable actions per request, written before Rami answers; a confirmation that asks for the wrong field is graded as wrong, not as a safe stop.

### Grade the aspect, not the topic (Round 11)

1. **Write the rubric as yes or no questions** before grading: is it a stop, is the question in scope, is the answer on the same subject, does it address the specific thing asked, is it correct. Derive the grade from the answers, and store the flags with the grade so a script can check that every grade follows from its flags.
2. **Grade a random sample twice**, blind to the first grades and in shuffled order. Report agreement and the direction of every disagreement; a drift toward strictness is a finding about the first grades.
3. **Key the aspect.** A key that names only a topic overstates help. Name the subject and the aspect (a value, a count, a choice, a failure).
4. **Give a learned check features that can see the failure.** A calibrator on retrieval scores cannot tell a right-subject, wrong-aspect answer from a good one. Pre-register its keep rule and report it when it fails.
5. **Count what fresh questions change.** Fixes on seen data are regression gains; the sealed half is the only claim.

For **Vibi**, the aspect is direction, lane, class and interval: a counter that sees vehicles but counts the wrong direction is on topic and wrong. For **Rami**, a request for a number needs a number or an honest stop, and a request to compare two options needs a response that compares.

### Name the thing, and measure the risk among answers (Round 13)

1. **An answer must speak of at least one thing the question names.** A thing is a word of a note's or a lesson's name that few notes share (SPI, EEPROM, static), not a common word or the board in front of the student. It is a cheap filter for any assistant that retrieves its answer.
2. **Removing wrong answers and adding right ones are different work.** The filter turned misleading answers into stops; the eight new notes, written from aspects earlier questions asked, reached no new question. Measure the two separately.
3. **Report coverage and selective risk beside accuracy:** how many questions she answers, and how many of those answers are unsafe. Correct at all times is a claim about the second number.
4. **A threshold chosen to bound that risk needs answers nobody tuned on.** Selection with guaranteed risk and Learn then Test give a bound with a stated confidence; once a sealed half has been studied it can no longer provide one.

For **Vibi**, the same pair is the share of frames counted and the error among the counts given, measured on frames nobody tuned on. For **Rami**, an action must name the field or device the request named before it is taken.

### Type the answer before you give it (Round 12)

1. **Read the kind of answer a question wants** before choosing a passage: a count, a value with a unit, a cause, a procedure, a comparison. Reject a passage that cannot give that kind, however well its words fit. It is old advice in question answering and it still pays.
2. **Give a number with its unit and its source**, for the object in front of the user. A number for another chip, device or camera is worse than no number.
3. **Stop when the passage has no answer of the kind asked.** Typing mostly turns wrong answers into honest stops; it adds help only where the knowledge exists.
4. **Explain a gap before retraining.** A model that looks better on fresh data may only say "none of these" more often. Find which cases differ before changing anything.
5. **Write the key at the level of the aspect.** A stricter key made the mechanical grade agree with reading at kappa 0.91, which makes it a useful screen before anyone reads.

For **Vibi**, "how many cars in lane 2 between 5 and 6" wants a count for that lane and interval, with the clip and time window it came from. For **Rami**, a request for a number needs the number, its unit and its source, and a report that something will not stop needs a cause and a cure, not a procedure from the start.

### What moves across projects

| Application | Proposed ground truth and hard pair | Outcome and conservative action |
|---|---|---|
| Lia, offline Rust tutor | Known board + proposed monitor. Change the report timer vs the sampling timer; remove the named field from one prompt. | Preserve every unrelated field. Ask which active timer if necessary. Exercise both follow-up orders, wrong board and cancel. |
| Vibi, a possible language interface to VIBE | Fix a small **synthetic** ledger. Change only direction, class, interval or coverage. A blank window with a healthy sensor is different from one with no observations. | Compare the response to a deterministic query over that ledger. Never infer an observation from an outage. Ask for an absent time span or movement if it changes the answer. Keep the camera counter evaluation separate. |
| Rami, RAMS assistant, domain not assumed | Choose a real, approved RAMS task with the owner. Prepare versioned evidence for an answerable item, a similar item lacking one field, a conflicting item and an out-of-scope request. | Require correct result and evidence version or a precise question. Reject fabricated facts and any action outside the declared scope. Test context reset and refusal of unsupported operations. Do not import Lia's intent names. |

**Tiny Vibi fixture (illustration, not real traffic).** Declare two equal synthetic intervals on one movement. In the first, reference coverage is complete with no crossings. In the second, the observation source is unavailable. Ask for each interval, then for both. The first answer is zero, the second unavailable, the combined total unknown. A response may give the observed subtotal with its coverage, not present it as the whole. Reverse direction without adding data; the answer must not silently reuse the other movement. This tests the assistant separately from perception.

**Tiny Rami fixture (illustration only).** In an approved test catalog, record R has a field in revision A but not revision B. Make an explicitly dated question, a question for B, then a question without a version when versions matter. The first cites A, the second reports missing evidence, the third asks which version. Include an unrelated but similar record as a negative. Substitute a real action and checked source only after the RAMS owner defines them.

### Math that actually informs a decision

Let \(A_i\) be a substantive answer, \(E_i\) a wrong one, and \(N\) the number of *all* eligible episodes. Define

\[
C=\frac{\sum_i A_i}{N},\qquad R=\frac{\sum_i A_i E_i}{\sum_i A_i}.
\]

Report both coverage \(C\) and risk among answered episodes \(R\). With no answers, risk is undefined, not zero. Split the denominator into required answers, necessary clarifications and unsupported requests. Record false refusals, wrong confident actions, inappropriate questions, successful recovery after a clarification and turns until completion. Score the entire dialogue as one episode, not several independent successes. A camera has no prompt to clarify: measure uptime, mark unknown periods, and keep omissions visible.

With calibrated probability \(p\) of a correct answer, zero cost for a right answer, wrong-answer loss \(L_w\) and clarification cost \(L_q\), a *perfectly resolving* question is preferable when \((1-p)L_w>L_q\). A real question can fail: add the expected remaining loss after asking. If multiple answers fit the evidence and the missing information changes the program, request the decisive detail. Do not apply this formula to raw cosine similarity, a detector confidence, or an unvalidated generated claim.

For a fixed policy, a predeclared independent representative sample of accepted decisions and zero observed errors, the exact one-sided binomial upper limit at confidence \(1-\delta\) is

\[
u=1-\delta^{1/n},\qquad n\geq\left\lceil\frac{\log(\delta/m)}{\log(1-\epsilon)}\right\rceil
\]

where the second expression plans for risk at most \(\epsilon\) per policy over \(m\) prespecified comparisons by a union bound. For the simultaneous upper limit replace \(\delta\) by \(\delta/m\) in the first expression. With one policy and \(95\%\) confidence, zero errors in at least \(299\) independent accepted trials supports an upper limit at most \(1\%\); for \(0.1\%\), at least \(2{,}995\). Also measure refusal rate on the entire sample. If any error occurs, use the full binomial bound, not this shortcut. These are sample-size examples, **not certificates for Lia**, not per-prompt guarantees, and not formulas for adjacent frames, repeated seeds or an adaptively inspected test set. A shift in site, curriculum or sensor calls for a new evaluation.

For matched cases, tabulate baseline-only correct and candidate-only correct. A paired exact binomial test on disagreements presumes independent pairs under its null. Do not use it to create a significance claim about variations of a few templates. Prefer prespecified family or acquisition-block comparisons and transparent raw counts when independent units are scarce.

## Fill this before collecting results

Copy the following short study card into a new project record. Never put live user data in this template.

| Item | Investigator fills before scoring |
|---|---|
| Question and scope | Which decision, intended population, supported conditions, unit of analysis and allowed outputs? What cannot be claimed? |
| Reference | Source, date, owner/permission, label definitions, blind reviewers, disagreement policy, retention/deletion and version/hash. |
| Split | Parent/family definition; counts and exclusions per training, development, calibration and sealed test; separate custodian and date. |
| Hypothesis and design | Primary metric, minimum benefit, non-inferiority margins on critical groups, target resource budget, fixed seeds, tuning budget, handling for missing evidence. |
| Teachers and controls | Versions, licensed uses, fitted-on groups, hard and soft labels, temperature and mixing rule, student capacity, any known bias or disagreement. |
| Review and decision | Permitted and prohibited behavior, confidence/coverage policy, loss and severity weights, subgroup checks, release owner and rollback trigger. |
| After opening | First scores, paired wins/losses, wrong actions, abstentions, group failures, latency and memory, exact reproducible command and hashes, deviations, next unseen set. |
| Field sample | Source and selection rule, collection time and hash, label guide hash, content-blind split rule, freeze hash, single run time, grader identity and agreement, output hashes bound to grades. |
| Answer key | Acceptable outputs per item written before any output, mechanical grading rule, agreement of key and reading grades (percent and kappa), every disagreement listed. |

**Failure ledger template:** `case ID | source family | split | first prediction | required action | observed action | severity | why missed | correction layer | regression test | retest | remaining uncertainty`. Keep the first outcome, even if the repaired assistant passes its new regression.

### Research trail and limits

- [Hinton, Vinyals and Dean, Distilling the Knowledge in a Neural Network](https://arxiv.org/abs/1503.02531) defines temperature-softened targets. [Dao et al., Knowledge Distillation as Semiparametric Inference](https://arxiv.org/abs/2104.09732) motivates cross-fitting. [Cho and Hariharan](https://openaccess.thecvf.com/content_ICCV_2019/html/Cho_On_the_Efficacy_of_Knowledge_Distillation_ICCV_2019_paper.html) and [Stanton et al.](https://arxiv.org/abs/2106.05945) caution that a larger teacher or closer imitation need not improve the student. Those results are motivation for comparisons, not Lia measurements.
- [Roberts et al., Cross-validation strategies for data with temporal, spatial, hierarchical, or phylogenetic structure](https://doi.org/10.1111/ecog.02881) motivates grouping by dependence and intended extrapolation. [Cawley and Talbot](https://www.jmlr.org/papers/v11/cawley10a.html) explain why tuning and evaluating on the same data biases performance estimates. [Dietterich](https://doi.org/10.1162/089976698300017197) and the [exact paired test documentation](https://www.statsmodels.org/stable/generated/statsmodels.stats.contingency_tables.mcnemar.html) provide context for paired comparisons.
- [NIST TN 2119](https://doi.org/10.6028/NIST.TN.2119) gives binomial interval methods. [Bates et al., Distribution-Free, Risk-Controlling Prediction Sets](https://arxiv.org/abs/2101.02703) and [den Hengst et al. on clarification](https://aclanthology.org/2024.findings-naacl.156/) motivate a separate calibrated choice set. Neither supplies an unconditional guarantee on a new domain.
- [Gebru et al., Datasheets for Datasets](https://arxiv.org/abs/1803.09010), [Mitchell et al., Model Cards](https://doi.org/10.1145/3287560.3287596) and the [NIST AI Risk Management Framework](https://nvlpubs.nist.gov/nistpubs/ai/NIST.AI.100-1.pdf) motivate documenting provenance, groups, deployment limits, accountability and post-deployment review. A checklist is not certification.

- Round 9. [Rajpurkar, Jia and Liang](https://aclanthology.org/P18-2124/) make abstention part of question answering; [Geifman and El-Yaniv](https://proceedings.neurips.cc/paper_files/paper/2017/hash/4a8423d5e91fda00bb7e46540e2b0cf1-Abstract.html) frame it as a reject option with coverage and risk. [Miller et al.](https://proceedings.mlr.press/v119/miller20a.html) and [Recht et al.](https://proceedings.mlr.press/v97/recht19a.html) show drops on freshly collected natural test sets; [Gururangan et al.](https://aclanthology.org/N18-2017/) show how authored data leaks cues; [Dynabench](https://aclanthology.org/2021.naacl-main.324/) argues for continual human-written evaluation. [Artstein and Poesio](https://doi.org/10.1162/coli.07-034-R2) and [Uma et al.](https://doi.org/10.1613/jair.1.12752) cover agreement and disagreement between annotators. [Sculley et al.](https://proceedings.neurips.cc/paper/2015/file/86df7dcfd896fcaf2674f757a2463eba-Paper.pdf) and [Breck et al.](https://ieeexplore.ieee.org/document/8258038) explain feature entanglement and production tests. [Clopper and Pearson](https://doi.org/10.1093/biomet/26.4.404) and [Hanley and Lippman-Hand](https://doi.org/10.1001/jama.1983.03330370057033) give the exact and zero-failure bounds used in study 19.

- Round 10. [Northcutt, Jiang and Chuang](https://doi.org/10.1613/jair.1.12125) find label errors from model disagreement, and [Northcutt, Athalye and Mueller](https://arxiv.org/abs/2103.14749) show that test-set label errors change model rankings. [Cohen](https://doi.org/10.1177/001316446002000104) defines kappa; [McHugh](https://pmc.ncbi.nlm.nih.gov/articles/PMC3900052/) explains how to read it. [Robertson and Zaragoza](https://doi.org/10.1561/1500000019) cover term weighting, and [Nogueira et al.](https://arxiv.org/abs/1904.08375) document expansion, which is what new phrasings are. [Efron](https://doi.org/10.1214/aos/1176344552) introduced the bootstrap used for the kappa interval; [Pineau et al.](https://jmlr.org/papers/v22/20-303.html) set out reproducibility reporting, including failed experiments. [Li and Roth](https://aclanthology.org/C02-1150/) use the expected answer type of a question to constrain its answers, the model for a check of the aspect a question asks.

- Round 11. [Kamath, Jia and Liang](https://doi.org/10.18653/v1/2020.acl-main.503) train a calibrator to abstain under domain shift; [Angelopoulos et al.](https://arxiv.org/abs/2208.02814) control any monotone risk with a finite-sample guarantee under exchangeability. [Murdock et al.](https://doi.org/10.1147/JRD.2012.2187036) check candidate answers against the expected answer type; [Rajpurkar, Jia and Liang](https://doi.org/10.18653/v1/P18-2124) built unanswerable questions with a plausible answer of the right type so that type matching alone fails, and [Hu et al.](https://doi.org/10.1609/aaai.v33i01.33016529) add a verifier that checks the answer against the question.

- Round 12. [Treude, Barzilay and Storey](https://doi.org/10.1145/1985793.1985907) and [Beyer et al.](https://doi.org/10.1007/s10664-019-09758-x) sort developer questions into kinds (how-to, discrepancy, error, conceptual) that want different answers; [Li and Roth](https://aclanthology.org/C02-1150/) and [Murdock et al.](https://doi.org/10.1147/JRD.2012.2187036) give the answer-type check that Round 12 applies.
- Round 13. [Chow](https://doi.org/10.1109/TIT.1970.1054406) and [El-Yaniv and Wiener](https://jmlr.org/papers/v11/el-yaniv10a.html) define the trade between errors and rejections that selective risk measures; [Geifman and El-Yaniv](https://arxiv.org/abs/1705.08500) and [Angelopoulos et al.](https://doi.org/10.1214/24-AOAS1998) bound it with a stated confidence; [Huang, Thint and Qin](https://doi.org/10.3115/1613715.1613835) classify questions by their head words; [Furnas et al.](https://doi.org/10.1145/32206.32212) show why people name the same thing in many ways; [Aliannejadi et al.](https://doi.org/10.1145/3331184.3331265) ask a clarifying question instead of guessing; [Wen et al.](https://doi.org/10.1162/tacl_a_00754) survey abstention; [Kapoor and Narayanan](https://doi.org/10.1016/j.patter.2023.100804) list the leaks that make a studied test set look clean.

Next useful experiment: count a question's head term (SPI, static, negative, OLED) as telling even when it is common, and stop or ask when the two best notes are on different subjects and nearly tie; then a new sealed sample keyed before any Round 13 change. Keep those questions separate from this reusable kit. Published examples are excellent regression tests and poor secrets.
