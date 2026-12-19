# Teaching Lia without grading her on her own answers

16 December 2026 | Liyab IDE | Created by Jan Clyde T. Talosig

**Decision: hold v0.1.0. Do not ship the trial student.** On the 185 fixed routing
questions, the new soft-target student matched 174 labels. The existing Rust classifiers
matched 177. Eight routing misses remain. The separate 60 checks of what a student
actually receives passed after corrections. They test different things. Neither number
is an estimate of correctness on all future questions.

## What is actually in the app

Ask retrieves lessons, notes, board facts, library signatures and compiler help. The
coach has three small supervised models trained locally from 497 reviewed rows. One
chooses a coding task, one suggests the action belonging to a time, and one suggests
which setting a follow-up edits. Normalized words and neighboring word pairs are
weighted by inverse document frequency. The nearest class centroid proposes a label.
The similarity score is **not** the probability the finished answer is right.

Other Rust code parses quantities, checks the selected profile, rejects contradictions
and builds a limited set of snippets and starters. It can also answer from a direct
match without using a proposed label. A routing error is not necessarily a wrong
program. A correct label does not imply a correct program either.

The existing labeled rows alone do not implement soft-target knowledge distillation.
The [offline study](../../tools/lia_study.py) adds that experiment to verification,
not to desktop inference. Only the three existing training tables feed the experiment.
No learner messages, local unanswered-question history, editor text, device data,
Internet model, uploaded corpus or synthetic answers from the tested student were used.
The trial weights are not installed or saved as a replacement. The IDE remains offline.

## Study design

1. **Freeze the questions.** The [review table](../../crates/liyab-core/evaluation/routing.tsv)
   retains all 123 earlier questions and adds two new wordings per class for each model
   (62 in all). The checker exports the Rust predictions and features via `routes`.
   The Python reader compares every row and label with disk, checks counts and class
   coverage, rejects repeated wording and verifies a pinned review hash. The review
   table is outside the fitted training tables. These are developer probes, not an
   unseen population sample. The earlier questions in particular have informed design.
2. **Keep equivalent examples together.** Features fold in spelling variants and
   often remove numbers. Group training rows by the complete normalized feature set
   within task. Reject conflicting labels within a group. In deterministic label-wise
   order by hash, assign groups round robin to five folds. There are 270 intent,
   103 timing and 120 revision training groups. Refit the teacher, including feature
   weights, from the other four folds before predicting a group. Do not let the
   nearest-neighbor teacher see the row it labels. This is cross-fitting, not an
   estimate of future end-to-end correctness. Near-paraphrases can still cross groups.
3. **Try a richer teacher.** For each class combine weighted centroid similarity
   (60%) and the highest weighted cosine to any training utterance in the class (40%).
   Multiply by 10 before softmax. This local ensemble is a source of relative class
   scores, not an expert on electronics or a large generative model. The scale and
   weights are experimental settings, not calibrated probabilities. For the teacher
   comparison on review rows, refit on all training rows. For student training use
   only the out-of-fold scores, never the full-fit teacher's own training predictions.
4. **Control the comparison.** Train three copies of a linear unigram-only student
   with identical normalized sparse inputs, zero initialization, seed 1927, 40 shuffled
   passes and the same learning-rate schedule. Compare ordinary labels, uniform label
   smoothing (0.1) and a mixture of hard labels and soft teacher targets. No threshold
   tuning on the final questions. The student has no nearest-example memory or
   bigrams. Neither memory reduction over the live Rust implementation nor an IDE
   speedup has been measured.
5. **Score the same questions once per model.** First-ranked label, class confusion,
   macro F1 per task, individual misses and exact feature overlap are retained. A row
   matching the training representation is still counted in regressions but is also
   excluded from a second comparison. Eight timing probes match training features,
   including two ways to say the same thing. Distinct text is not necessarily new
   evidence. Non-overlap here does not rule out similarity in meaning.

### What was optimized

For teacher logits \(z_t\), student logits \(z_s\), target class \(y\), and
\(p_T(z)=\operatorname{softmax}(z/T)\), the trial uses

\[
L=(1-\alpha)\,\mathrm{CE}(y,p_1(z_s))+
  \alpha T^2\,\mathrm{KL}\bigl(p_T(z_t)\,\|\,p_T(z_s)\bigr),
\qquad T=2,\quad\alpha=0.35.
\]

The soft part contributes \(\alpha T(p_T(z_s)-p_T(z_t))\) to the logit gradient.
At inference use the ordinary ranking. The temperature here changes supervision, not the
confidence required for a student-facing action. The verifier tests the analytic gradient
against numerical differences, shift invariance, invalid temperatures, a zero mixture
weight, fold exclusion and contradictory normalized labels. The hard and smoothed students
do not read the soft targets.

## Results from the executable and the controlled experiment

Correct top-ranked labels, not completed student tasks. The timing and revision columns
are different classification problems from the first column. Do not pool class names
across tasks for macro F1. The last two columns are subsets, not additional labels.

| Method | Intent, 99 | Timing, 38 | Revision, 48 | Total, 185 | No training-feature match, 177 | New wordings, 62 |
|---|---:|---:|---:|---:|---:|---:|
| Current Rust classifiers | 96 | 37 | 44 | 177 | 169 | 60 |
| Ensemble teacher | 93 | 38 | 45 | 176 | 168 | 58 |
| Student, hard labels | 94 | 37 | 45 | 176 | 168 | 58 |
| Student, label smoothing | 94 | 38 | 46 | 178 | 170 | 59 |
| Student, soft distillation | 93 | 37 | 44 | 174 | 166 | 59 |

![Current Lia missed eight labels, the teacher nine, the hard-label student nine, the smoothed student seven and the distilled student eleven.](../pictures/lia-routing-review.png)

The current classifiers' macro F1 scores were 0.96774, 0.97607 and 0.91585, respectively.
The distilled student's were 0.93591, 0.97037 and 0.91571. Compared with the current
classifiers, the distilled student fixed two mistakes but introduced five. The one-label
aggregate edge of smoothing over Rust is not enough to justify a switch. In particular,
the smoothed model fixes four questions and misses three that Rust got right. Its
intent score falls from 96 to 94. These are small, correlated sets with one
training seed. No significance or deployment claim follows.

**Check overlap again after dropping unknown terms.** The verifier's non-overlap
column compares the complete normalized representations before fitting a vocabulary.
When a model cannot use a new word, other questions can become identical at inference.
As a second sensitivity check, fit a vocabulary from each task's training rows. Project
both sides onto those known features, repeat with just the known single words, and
exclude a probe if either projection equals a training row in its task. That excludes
14 timing probes, not eight. Among the remaining 171, the scores in table order are
163, 162, 162, 164 and 160. This stricter comparison still argues against replacing the
current router. It is a post hoc diagnostic, not a second independent test set.

An important warning came from the training data alone. The cross-fitted teacher matched
181 of 270 intent labels, 93 of 107 timing roles and 64 of 120 revisions. Those are
training-row comparisons with fewer examples available per fold, not independent test
scores. The revision teacher is an especially poor source of unattended supervision.
More teacher weight is not the obvious next step. First review ambiguous labels, collect
contrastive training examples and measure a better teacher on separately reserved data.

### Does skipping bad teacher advice help?

A second, **training-only** experiment tested this before recommending more soft labels.
Run `python -B docs/research/14-teacher-filter.py` after the standard verification build.
The [reproduction script](14-teacher-filter.py) uses the same checker to export features,
keeps only the training rows and prints per-seed counts. It is a research appendix,
not another release check. It neither reads an answer history nor updates the app.

Collapse equal inputs within each task, keeping one reviewer label. Confirm that no two
remaining inputs have the same single-word representation. There are 493 distinct groups:
270 intent, 103 timing and 120 revision. For each of five seeds, split them by class into
five outer folds. Each group is tested exactly once per seed. Within each outer training
partition, fit the teacher in five **inner** folds before training any student. This
separates scoring the student from making its teacher targets. Never select target rows
using the outer test labels. The seeds vary both the split and the optimization order.

The extra rule uses the soft loss only when the inner teacher has one unique best class
and it agrees with the reviewed training label. Otherwise use the hard loss alone. A
control applies the soft loss to a random subset of exactly the same size in each class.
Every method keeps all reviewed examples. Check that allowing every row in the filter
reproduces the original distilled logits in each task's first fold, for every seed.

Mean correct classifications per split repetition, **not percentages**. The columns are
on the same 493 development groups each time. They cannot be added to the 185 review
questions, or treated as independent trials.

| Student | Intent, 270 | Timing, 103 | Edits, 120 | Overall, 493 | Overall counts for seeds 1927, 3919, 5711, 8117, 9929 |
|---|---:|---:|---:|---:|---|
| Hard labels | 198.2 | 89.4 | 72.8 | 360.4 | 366, 356, 365, 363, 352 |
| Label smoothing | 198.0 | 90.2 | 74.8 | 363.0 | 369, 362, 368, 364, 352 |
| Soft distillation | 197.0 | 90.2 | 72.4 | 359.6 | 364, 353, 366, 367, 348 |
| Filtered distillation | 194.6 | 89.8 | 73.8 | 358.2 | 370, 359, 363, 356, 343 |
| Random subset | 197.8 | 89.6 | 71.6 | 359.0 | 364, 360, 363, 356, 352 |

Filtering helped on edits on average but lost more intent matches. Against ordinary
distillation, it fixed 9.4 and lost 10.8 classifications on average. It won on the
first two seeds and lost on the other three. The first seed alone would have given the
opposite recommendation. The control shows no consistent overall advantage to the
filter. Do not use it as a promotion rule. These results do not test other teachers,
other selection policies or a larger corpus. Training sets overlap across folds and
seeds. No significance test based on independent folds is justified here.

### What the eight routing misses mean

IDs below count data rows from one, not the header. The exact wording is in the review
table. The final column is a separate behavioral check. Timing phrases are tested as part
of a request and edits are tested after an existing sensor proposal. These are not eight
extra questions on top of the 60.

| ID | Raw result instead of expected | What the user should see and what the test checks |
|---:|---|---|
| 48 | Timer instead of debounce | A stable-input state machine with no blocking wait. A separate test checks a requested 37 ms settling time. |
| 54 | Ordinary blink instead of finite burst | Ask for on and off times, do not guess a blocking loop. |
| 73 | Sample instead of report | In a complete request, sample at 12 ms and log at 240 ms. The governing verb matters. |
| 93 | Window instead of sample | Ask for the missing interval and retain the prior plan. |
| 101 | Ambiguous instead of window | A hyphenated 13-sample edit changes the window, not the clocks. |
| 117 | Debounce instead of ambiguous | A bare new duration must not retime anything. A subsequent named report edit keeps the sample and window. |
| 156 | Ordinary blink instead of finite burst | Ask for the missing phase times before generating code. |
| 183 | Debounce instead of ambiguous | More than one period exists. Ask which setting the user means. |

The production routing models were not tuned to memorize these phrases. The deterministic
checks catch these examples in context, but the raw misses still block the finite gate.
Do not copy a missed question into training or make a special-case rule for that sentence.

## How answer correctness was tested

The original 24 topic checks are useful smoke tests, not an answer benchmark. The new
contracts use `ask --json` on the actual tutor, including `--then` for revisions. They
inspect the selected board, answer type, explanation, where code is offered, exact Rust
or required and forbidden statements, plan continuity and selected values. Test quantity
ownership, ordering, unit conversion and contradictory requests separately from intent.

- **Before and after:** 42 of the first 53 development contracts passed on the instrumented
  baseline. The failures included inverted phases, accepted duplicate phases, discarded
  counts, unsupported brightness or pin requests and a spelling correction turning
  “solar” into “sonar”. Seven more tests then exercised the other contexts of the routing
  misses. At that point 59 of 60 passed. Handling the request to stabilize a switch
  removed the last failure. These are development regressions, not a blind before-and-after
  estimate on 60 questions.
- **36 required answers:** 31 complete starters and five explanations or explicitly
  limited fragments. All matched the checked properties. All 31 starter bodies passed
  host type checks against the kit with warnings denied, after replacing the device entry
  point. This does not mean all 31 were linked or run on boards. The separate standard
  harness compiles 80 snippets and 79 starter bodies and runs nine synthetic schedules.
  Do not add those totals as independent unique questions.
- **24 required stops:** 19 clarification cases, two board mismatches and three unknown
  requests. All stopped without an insertable sketch or unsolicited code. A blanket
  refusal fails all 36 answer cases; simply calling everything unknown passes only three
  of the 60. These figures do not establish a rejection rate in the field.
- **The important counterexample:** five blinks with 12 ms on and 38 ms off have the
  same total wait as the inverted phases. The old duration-only test could pass the
  wrong signal. Now vary wording and units, reverse the order, compare each wait and
  inspect falling-edge timestamps in the simulator. Check that a nonblocking variant
  still polls the button. A desktop build, simulated edge or successful link is not a
  measurement of pin timing.

A second lesson came from the compiler. `Timer::after` constructs a timer with a deadline.
Discarding that value does not wait. Suppressing the warning with `let _ =` is not a
repair. Retain the compiler's raw advice but do not promote that suppression to a one-click
fix for a dropped future. The [verification guide](../VERIFICATION.md) describes how the
exercise must compile both ways with exactly the reviewed diagnostic and its clean pair.

## Why zero known failures is necessary but not sufficient

If \(n\) independent draws from the same distribution had no errors, a one-sided exact
95% binomial upper bound on the error probability would be
\(1-0.05^{1/n}\), not zero. Even a hypothetical independent sample of 1,000 flawless
answers would leave an upper bound of about 0.30%. **Do not apply that interval to this
suite.** The prompts are designed, variants are correlated, and some informed repairs.
They are not independent random learner questions. Conditions can also change with a
new kit, compiler, board profile or language mix.

Keep three decisions separate:

1. Engineering regression checks must finish on the same inputs. A new routing miss,
   lost fixture, wrong answer or unrequested code blocks that run. The baseline tracks
   identities, not just the number of mistakes.
2. The finite release criterion requires no routing misses, no missed answers, no
   incorrect stops, no unsolicited code, all required practice checks and a full current
   run. The eight existing routing misses are **not** waivers here.
3. A finite pass cannot establish “always correct”. The owner's v0.1.0 hold is separate
   and explicit. The verifier neither releases nor tags. Bench and human review remain
   separate. There is no automatic approval based on high similarity or one good run.

## Next training round, in order

1. **Reserve a new blind set first.** Have a second reviewer write unseen examples by
   task, board, prior state, ambiguity and severity. Keep a dated, access-controlled
   holdback apart from this repository. Split whole task templates and conversations,
   not individual paraphrases. Retire a revealed holdback to regressions before making
   changes. No collection of real conversations without consent and review.
2. **Label behavior, not style.** Record the allowed action, evidence source and version,
   required slots, units, polarity, prior settings that must remain untouched, forbidden
   actions and test oracle. For example, a rate in Hz without a named action must not
   choose between an LED cycle and a sensor period. Store a reviewer-authored fact or
   constraint, not an unverifiable explanation generated by another model.
3. **Choose a better teacher per task.** On development data only, compare a larger
   word/character model or a licensed, local text encoder against the current centroid
   and the smoothing control. Fit feature weights within folds. Track class-specific
   confusions and teacher errors before generating targets. If only a proposed label is
   available, call it pseudo-labeling, not a full logit distribution. Keep human labels
   authoritative and quarantine conflicting teacher outputs.
4. **Separate fitting, calibration, selection and final review.** Use nested grouped
   splits and repeated seeds. Tune temperature and soft weight only on development
   folds. Include zero teacher weight. Use a separate calibration sample if a probability
   threshold is proposed; log risk versus coverage, wrong answers, wrong actions, wrong
   refusals and per-class results. Prioritize no new unsafe code over average accuracy.
5. **Challenge the whole system.** Include unfamiliar boards, unsupported parts, near
   spellings, changed units, bounds, missing or contradictory settings, transitions
   between topics, edited code, compiler versions and new syntax. Demand independent
   numerical oracles, branch and edge tests, builds, human review of meaning and separate
   bench validation where needed. Never run arbitrary student code in the host harness.
6. **No automatic promotion.** Version the training data, teacher, settings, evidence
   and rollback point. Report paired gains and losses, not just totals. A candidate that
   improves one group but worsens another stays experimental. Check the new holdback
   without changing it. Preserve the release hold unless the owner makes a separate
   decision on a bounded, verifiable scope.

## Primary references and what was adopted

The sources informed the experiment and the tests. They did not validate Liyab.

- [Hinton, Vinyals and Dean, Distilling the Knowledge in a Neural Network (2015)](https://arxiv.org/abs/1503.02531): softened outputs, hard-label supervision and temperature scaling of the soft loss. Use all classes, not just the largest score.
- [Dao et al., Knowledge Distillation as Semiparametric Inference (2021)](https://arxiv.org/abs/2104.09732): use cross-fitting to avoid teaching a student the teacher's in-sample answers. The pilot uses the split idea, not every estimator in the paper.
- [Menon et al., A Statistical Perspective on Distillation (ICML 2021)](https://proceedings.mlr.press/v139/menon21a.html): the quality of the probability estimate matters, not only teacher accuracy. Our similarities are not calibrated posteriors.
- [Stanton et al., Does Knowledge Distillation Really Work? (NeurIPS 2021)](https://proceedings.neurips.cc/paper_files/paper/2021/hash/376c6b9ff3bedbbea56751a84fffc10c-Abstract.html): agreement with the teacher and generalization are different objectives. Grade against independently specified behavior.
- [Yuan et al., Revisiting Knowledge Distillation via Label Smoothing Regularization (CVPR 2020)](https://openaccess.thecvf.com/content_CVPR_2020/papers/Yuan_Revisiting_Knowledge_Distillation_via_Label_Smoothing_Regularization_CVPR_2020_paper.pdf) and [Sultan, Knowledge Distillation \(\approx\) Label Smoothing: Fact or Fallacy? (EMNLP 2023)](https://aclanthology.org/2023.emnlp-main.271/): include a smoothing control, but do not assume it is equivalent to learned, input-specific targets.
- [Lan et al., Improve Knowledge Distillation via Label Revision and Data Selection (2024)](https://arxiv.org/abs/2404.03693): unreliable teacher outputs deserve a controlled comparison. The training-only filter here is a simpler baseline, not their label revision algorithm.
- [Moss, Leslie and Rayson, Using J-K-fold Cross Validation To Reduce Variance When Tuning NLP Models (2018)](https://aclanthology.org/C18-1252/) and [Cawley and Talbot, On Over-fitting in Model Selection and Subsequent Selection Bias in Performance Evaluation (2010)](https://www.jmlr.org/papers/volume11/cawley10a/cawley10a.pdf): vary folds and report variability. Keep the final review separate from model choice.
- [Tang et al., Distilling Task-Specific Knowledge from BERT into Simple Neural Networks (2019)](https://arxiv.org/abs/1903.12136): task-specific transfer to a smaller text classifier is worth testing. No BERT model or reported benchmark improvement is assumed here.
- [Hsieh et al., Distilling Step-by-Step! (ACL Findings 2023)](https://aclanthology.org/2023.findings-acl.507/): auxiliary supervision can help small models. For this tutor the proposed analogue is an explicit, reviewable slot and constraint schema, not a hidden transcript.
- [Guo et al., On Calibration of Modern Neural Networks (ICML 2017)](https://proceedings.mlr.press/v70/guo17a.html), [Geifman and El-Yaniv, Selective Classification for Deep Neural Networks (2017)](https://proceedings.neurips.cc/paper/2017/hash/4a8423d5e91fda00bb7e46540e2b0cf1-Abstract.html) and [Larson et al., Intent Classification and Out-of-Scope Prediction (2019)](https://aclanthology.org/D19-1131/): distinguish confidence, abstention, coverage and out-of-scope failures. Do not transfer a statistical guarantee from a different task.
- [Ribeiro et al., CheckList (ACL 2020)](https://aclanthology.org/2020.acl-main.442/): minimum functionality, invariance under wording changes and directional changes when a value is swapped.
- [Liu et al., EvalPlus (NeurIPS 2023)](https://arxiv.org/abs/2305.01210) and [Jain et al., LiveCodeBench (ICLR 2025)](https://livecodebench.github.io/): use stronger executable oracles and fresh, time-separated tasks. Their coding benchmarks are not embedded-board tests.
- [NIST, Exact Binomial Confidence Limits](https://www.itl.nist.gov/div898/software/dataplot/refman2/auxillar/exacbici.htm) and [NIST Technical Note 2119](https://nvlpubs.nist.gov/nistpubs/TechnicalNotes/NIST.TN.2119.pdf): state the sampling assumptions and distinguish an upper confidence bound from a guarantee.
- [Cargo external tools](https://doc.rust-lang.org/stable/cargo/reference/external-tools.html), [rustc JSON](https://doc.rust-lang.org/stable/rustc/json.html), [Rust must_use](https://doc.rust-lang.org/stable/std/attribute.must_use.html) and [Embassy timer source](https://github.com/embassy-rs/embassy/blob/embassy-time-v0.5.1/embassy-time/src/timer.rs): inspect the primary span and child note, distinguish construction from polling, and reject silent diagnostic drift.
