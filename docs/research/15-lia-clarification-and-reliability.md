# Lia round 6: when a timer is not enough information

16 December 2026 | Liyab IDE | Created by Jan Clyde T. Talosig

**Keep v0.1.0 on hold.** In this development build all 185 familiar labels now match.
On 93 additional wordings the old router matched 81 and the new router matched 88.
The five remaining errors include one regression. On the same 93 the distilled
candidate matched 87, the same total as its hard-label and smoothing controls. No
trial student was installed. None of these is an estimate of correctness for every
future programming question.

The useful change is visible in Ask. A learner with a monitor proposal writes
**Change it to 50 ms.** Before this change Lia could ask which setting, then treat
**Report** as a new topic and open an MQTT lesson. Now she shows the applicable
timers. Selecting Report supplies the missing field. It does not change sampling,
toggle timing, the debounce filter, thresholds, history length or the open editor.
The reverse order also works: **Change the reporting interval**, then **0.25 s**.
**Cancel** discards the pending choice, not the plan. **Start fresh** clears both.

![The tested Ask panel and the result of the separate routing experiment](../pictures/lia-clarification.png)

## What changed, and what did not

- The **runtime** is still three supervised nearest-centroid classifiers, Rust rules,
  reviewed reference material and bounded sketch builders. It is not an unrestricted
  code language model. No neural weights, online teacher, cloud requests, learner
  sketches, unanswered-question logs or user conversation histories fed this round.
- I authored 147 proposed contrast examples. One was excluded for repeating existing
  wording or normalized features. The admitted 146 are 59 task examples, 34 time-role
  phrases and 53 revisions. The app fits from **643** rows: 329, 141 and 173. These
  contain 639 distinct full-feature groups within tasks. They are synthetic examples,
  not 643 independent learners. A second reviewer has not certified them.
- **Nineteen** sparse interaction features supplement the existing words and word pairs.
  Examples distinguish bounded from continuous work while polling, output from acquisition,
  a contact settling time from a counter and a limit from a light clock. They contribute
  evidence to a class, not an executable instruction. Digits and units are checked by
  the planner; no learner text is spliced into generated Rust.
- **One missing slot** can be carried to the next turn of a monitor revision. Only a
  recognized active clock or a positive whole-millisecond duration is retained in that
  slot. There is no timer selection by cosine score alone on this path. An explicit
  complete revision can supersede it. An unrecognized, conflicting or conditional
  response cannot borrow the saved slot to complete an edit. That slot expires;
  an unrelated answer, changed board, lesson or reset cannot apply it to a new plan.
  Normal single-turn editing and starting a new plan remain separate paths.
- The short-answer grammar deliberately refuses implicit rounding, Hz as an isolated
  duration, two possible fields, relative or qualified times, inactive clocks, and
  unsigned-looking expressions whose signs might vanish during tokenization. It does
  not solve arbitrary conversation. For example, a request involving an inactive
  timer needs a full description, not just a field name. Other questions may still
  retrieve irrelevant material. Do not mistake a retrieval match for verified code.

## Test design and limits on interpretation

The [185 historical probes](../../crates/liyab-core/evaluation/routing.tsv) were used
for development. They are **not** a held-out estimate. Eight already had the same
normalized representation as a training row; the remaining 177 all matched. I froze
[93 new synthetic prompts](../../crates/liyab-core/evaluation/round6.tsv) before adding
the new training rows. There are three for every class within each task. SHA-256 over
UTF-8 with normalized LF is `72f5a26114df151843b6bf9c3d28c8700aed1d5ab512d5fff2c4750279e952bf`.
The verifier checks the identity, order, balance, global wording uniqueness and absence
of exact lexical-feature overlap with training, old prompts and earlier new prompts.
It checks the old training prefixes separately. These are not near-duplicate detectors.

A baseline checker exported its scores before training. I used the historical errors and
training-only mistakes to improve the features. I did not rank candidates using the 93
new scores before choosing the runtime router. The same author designed both sides;
this is a transfer exercise, **not** a blind audit or a random sample. After first scoring,
I inspected the five misses, changed downstream clarification behavior and added
regressions for those failures. The raw route export remained identical. Those follow-up
checks are development evidence, not an independent improvement in accuracy. The 93
are now regressions. Don't train on them or call them blind next round.

| Model or control | Familiar, 185 | New tasks, 51 | New time roles, 18 | New revisions, 24 | All new, 93 |
|---|---:|---:|---:|---:|---:|
| Previous rows, previous lexical features | 177 | 43 | 17 | 21 | 81 |
| More rows only | 179 | 44 | 17 | 21 | 82 |
| Additional cues only | 185 | 47 | 18 | 22 | 87 |
| **Development Rust, rows and cues** | **185** | **48** | **18** | **22** | **88** |
| Ensemble teacher | 184 | 48 | 17 | 21 | 86 |
| Student, hard labels | 184 | 47 | 18 | 22 | 87 |
| Student, label smoothing | 184 | 47 | 18 | 22 | 87 |
| Student, soft distillation | 184 | 47 | 18 | 22 | 87 |

The runtime fixed eight baseline errors on new prompts and lost one baseline success.
Adding examples alone made a smaller difference than modeling the relationships among
words. The four centroid variants use the same normalization except for turning the
extra tags on or off. In the [replay](../../tools/lia_reliability.py), the independent
implementation must recover the Rust label and score on every exported row. The other
models are not selectable from the IDE. An equal total need not mean equal predictions.

| New case | Intended class | Raw result | Current behavior tested through Ask |
|---|---|---|---|
| 17, poll a button during a periodic lamp toggle | timer | station | Asks for the toggle interval and what a press should do. |
| 19, print ADC results less often than acquisition | station | base | Asks for both the sample and report periods. |
| 45, phantom clicks from a chattering switch | debounce | tally | Asks about stability time and the action on a press. |
| 73, adjust the printout interval | report | ambiguous | Asks for a reporting time, not a different task. **Previously correct raw label.** |
| 83, change both activation voltages | band | ambiguous | Asks for both voltage limits, units and on/off direction. |

The last two used an existing proposal, including a threshold alarm for case 83.
The five tests require a targeted question and no draft, insertion offer or snippet.
They don't promote these five classifications to correct. Asking for details on an
already complete task is also a failure. For example, answering **Report** after a
valid time must produce the one-field revision, not another question.

## Mathematical model: separate decisions from probabilities

### 1. A verified choice within a small grammar

Let \(s\) describe the board, monitor and current context. Let \(A(s)\) be its active
clocks, a subset of sample, report, toggle and debounce. A clock hidden by the alarm or
absent from this plan is not selectable. Let \(D\) be positive durations exactly
representable as whole milliseconds by the existing checked microsecond conversion.
For the split request, restrict the feasible set using only *explicit* evidence \(e\):

\[
F(s,e)=\{(a,d)\in A(s)\times D:\ (a,d)\text{ agrees with both supplied slots}\}.
\]

This is a specification for the typed path, not an assumption that arbitrary English
can be parsed correctly. Missing evidence is a wildcard. A complete pair still must
pass the original board, unit, compatibility and no-op checks. The policy is:

1. If exactly the field is missing, ask which active clock. Never treat even a
   single active timer as implied authorization to change it.
2. If only the duration is missing, ask for it with units. A frequency could mean a
   whole cycle or a toggle. Don't reinterpret it as a saved duration.
3. With an explicit unique valid pair, propose the new plan. If the context is
   incompatible, the request is contradictory, or neither slot is clear, do not offer
   a revision. An unrelated topic can be answered independently without reusing the pair.

The preservation condition for an accepted field \(a\) is

\[
s'_a=d,\qquad s'_j=s_j\ (j\ne a),\qquad
\operatorname{board}(s')=\operatorname{board}(s),\qquad E'=E.
\]

Here \(E\) is the editor buffer. The last equality is for **Ask**, not for a separate
user request to start a new sketch. The policy is implemented with a typed state, not
by enumerating a huge set. If two actions remain compatible and a wrong edit costs one,
any deterministic guess has worst-case loss one. A question that disambiguates them
with a truthful answer and costs \(0<c<1\) has smaller worst-case loss under those
assumptions. If the learner does not know, no change is made. This cost model explains
the design; no human cost or response distribution has been measured.

### 2. Why high similarity is not sufficient

A route is chosen using a normalized feature vector and class centroids. For term \(j\)
with training document frequency \(n_j\) among \(N\) rows, define the weight and
runner-up gap

\[
w_j=1+\log(N/n_j),\qquad g=s_{(1)}-s_{(2)},\qquad
s_k=\frac{\langle x,c_k\rangle}{\lVert x\rVert\lVert c_k\rVert}.
\]

Here \(x\) is the weighted binary query and \(c_k\) sums weighted rows of class \(k\).
Unknown terms have no weight. A request without known terms gives zero scores, not
proof of a match. A gap is not a calibrated probability. For a hypothetical cutoff
\(t\) define the admitted set \(I_t=\{i:g_i\ge t\}\), coverage and empirical selective risk:

\[
C(t)=|I_t|/n,\qquad
R(t)=\frac{\sum_{i\in I_t}\mathbf{1}[\hat y_i\ne y_i]}{|I_t|}.
\]

Risk is undefined if nothing is accepted. The four exploratory cutoffs were fixed
before the first scoring. They are diagnostic; none is used to authorize an answer.

| Minimum gap | Kept out of 93 | Wrong among kept | Correct routes also withheld |
|---:|---:|---:|---:|
| 0 | 93 | 5 | 0 |
| 0.05 | 90 | 4 | 2 |
| 0.10 | 84 | 3 | 7 |
| 0.20 | 61 | 1 | 28 |

The strongest cutoff would still accept the wrong **printout interval** label. It
would also withhold 28 correct routes. This is a property of these labels, not measured
risk of the code a learner receives. The lesson is to verify slots and outputs, not
turn up a single confidence knob. A threshold tuned after seeing the table needs
new independent calibration and a new final review.

### 3. A reliability target is not a proof of perfection

If a fixed policy is tested on independently drawn representative tasks and the
conditional probability of error on admitted tasks is constant at \(p\), then for
\(m\) independently adjudicated admitted tasks the probability of observing no
failures is \((1-p)^m\). This is nonzero for every \(0<p<1\) and finite \(m\).
Inverting this event yields a one-sided exact binomial upper confidence bound for a
zero-failure sample. If testing \(K\) fixed claims at family error \(\delta\), a
conservative simultaneous design using the union bound is

\[
U_0(m,\delta,K)=1-(\delta/K)^{1/m},\qquad
m_{\min}=\left\lceil\frac{\log(\delta/K)}{\log(1-\epsilon)}\right\rceil .
\]

\(\epsilon\) is a proposed upper error target, not permission to ship with known
errors. No finite sample meets an exact zero target by this method. With failures,
use the one-sided binomial inversion for the observed count, not this shortcut.

| Planning example: zero failures, 95% family confidence | One fixed policy | Four prespecified comparisons, per comparison |
|---|---:|---:|
| Bound below 1% | 299 | 437 |
| Bound below 0.1% | 2,995 | 4,380 |

These are **hypothetical sample sizes**, not claims that Liyab has this performance.
An answer that is withheld does not earn a correct coding answer. If only a subset
is answered, the sample sizes refer to that subset. Report coverage and unnecessary
stops separately. One review unit should be an entire task or conversation, not one
turn, one code line, one program recompiled on ten boards, or many related rephrasings.
Don't repeatedly peek and stop when the bound looks favorable. If separate claims
are needed by board, severity, language and type of request, predeclare those strata
and the number of comparisons. Correctness on a new distribution is a new question.

An even stronger statement is possible **inside a finite specification**, but not from
a high score alone. Enumerate the states and transitions of a restricted policy, or
prove invariants for all valid typed values. This still requires a justified bridge
between English and the specification, between generated Rust and the chosen board,
and between the board and its physical environment. This round checks representative
transitions and program traces. It does not provide a machine-checked proof for the
parser, a general-purpose code assistant or the hardware.

## Distillation and the question of a better teacher

The [training comparison](../../tools/lia_study.py) keeps the previous protocol, now
on the expanded data. Within each task, keep identical feature groups together. Form
five inner folds, fit a teacher only on the others and obtain a complete score vector
for each left-out training group. Weight the class centroid at 60% and its closest
example at 40%, then scale the scores by ten. The student sees individual words and
atomic cues, not word pairs. It is a small linear classifier, not a pretrained LLM.
With one-hot label \(y\), student scores \(z_s\), teacher scores \(z_t\), and
\(p_T(z)=\operatorname{softmax}(z/T)\), train with

\[
\mathcal L=(1-\alpha)\operatorname{CE}(y,p_1(z_s))+
\alpha T^2\operatorname{KL}\!\left(p_T(z_t)\,\|\,p_T(z_s)\right),
\qquad \alpha=0.35,\quad T=2.
\]

The controls use the same optimizer, example order and 40 epochs, without soft
teacher loss. One uses hard labels; one mixes in 10% uniform supervision. The trial
student did not beat these controls on the new prompts. A learned teacher can be
wrong; repeated guesses from that teacher are not independent evidence. The IDE
uses neither these probabilities nor a self-assigned confidence to authorize code.

### Training-only experiment: can word fragments make a better teacher?

A second study used **only the 639 distinct training groups**. I did not apply this
new teacher to the now-revealed transfer set. A word such as *sampling* can share
spelling with *sample* even when context differs. I tested a teacher that mixes
70% of the existing teacher scores with 30% of the same model fitted to character
fragments. Use lengths three, four and five on normalized alphabetic words with
boundary markers. No fragment features were given to the student. This lets us
measure the effect of changing its supervision instead of expanding its vocabulary.

Within each task, collapse identical features and reject conflicting targets.
Require unique student views and unique untagged views after grouping. Use the same
five stratified outer folds for every arm within a seed, and five inner folds for
teacher supervision. Each held-out outer group is excluded from the student's data,
teacher fits and their term weights. Check that ordinary inner targets exactly match
the original implementation. Score each outer example once per seed. The five seeds
are 1927, 3919, 5711, 8117 and 9929. No temperature or mixture search was performed
on those predictions. Related wording from the same author can span groups, so these
are **development diagnostics**, not a test of an independent learner population.

Correct classifications per repetition. The middle column averages counts, not
percentages. Log loss is mean negative natural log probability of the labeled class
under the uncalibrated softmax at unit temperature. Smaller log loss is better.
It is a diagnostic of the scored distributions, not a proven probability of safe code.

| Method | Mean correct of 639 | Correct by seed | Mean log loss |
|---|---:|---|---:|
| Original teacher | 525.2 | 520, 519, 534, 526, 527 | 0.74768 |
| Fragment teacher | 526.0 | 525, 526, 527, 525, 527 | 0.77076 |
| Student, hard labels | 587.6 | 586, 593, 592, 582, 585 | 0.33158 |
| Student, label smoothing | 591.2 | 590, 594, 591, 589, 592 | 0.41991 |
| Student, original teacher | 588.0 | 585, 591, 590, 587, 587 | 0.48244 |
| Student, fragment teacher | 588.2 | 586, 592, 590, 587, 586 | 0.49113 |

**Decision: no promotion.** The fragment teacher helped task classification on
average but hurt time roles and revisions. Its student beat ordinary distillation
on two seeds, tied on two and lost on one. It lost to the smoothing control on all
five. Hard labels gave the best log loss. The mean change of a fifth of a correct
label per repetition does not support extra complexity. No significance or
independent sample-size gain is implied by repeating the same 639 groups. The
runtime classifier has a different architecture; don't compare this table with
results on the 93 new questions as though they shared a denominator.

Run `python -B docs/research/14-teacher-filter.py --round6` after a verification build.
The [training-only appendix](14-teacher-filter.py) prints the configurations, checker
and training hashes, per-seed counts and loss sums. Without the flag it uses only
the original 497-row prefix with the new cues removed. That replay reproduced the
five per-seed totals for every arm of [note 14](14-lia-distillation-and-correctness.md).
It neither installs a model nor modifies the verification run.

## What the behavioral tests demand

The established 60 answer checks require 31 complete programs, five explanations
and 24 appropriate stops. The [additional 76 checks](../../tools/lia_reliability.py)
require 22 programs, two explanations and 52 targeted stops. They include both input
orders, all four active timers, cancellation, replacing a duration, explicit overrides,
invalid units and ranges, a topic change and questions about an unspecified sensor.
The new button tests also verify the text each button sends. The same prompt can
appear at different points in a conversation. These are checks, not independent trials.

- An allowed change has to match the complete visible body **and** the separately
  proposed program with just the intended substitution. The original four-clock
  programs are pinned. Changing the expected program without review is not a fix.
- Stops are checked for missing actions and forbidden actions: no unrelated draft,
  no insertion, no snippet. A policy that refuses every request cannot pass. The
  general verifier regrades the records, recomputes the routing experiment from the
  saved exports, checks the original corpus control and verifies executable identities.
- Rust tests cover four clocks on two plans, thirteen durations across three units,
  both turn orders, inactive choices, board and topic changes, cancellation and stale
  or compound replies. Timers are checked against the typed prior, not just by title.
- The 53 complete program bodies in the two answer suites type-check against the
  host kit. A separate bounded Rust harness checks eleven schedules. Two new traces
  drive the generated loops with synthetic voltage and time: a reporting change must
  output the expected moving averages and a toggle change must not retime averaging.
  These are not 53 new independent functional proofs. The desktop test also clicks
  Report in the native IDE and checks the retained text in the open editor.
- No arbitrary learner code, network teacher, live uploads or hardware actions are
  part of these tests. They do not evaluate every free-text claim, error diagnostic,
  device, peripheral or interaction. A type check is not a behavior test.


## Release decision and the next useful experiment

The engineering verifier may pass with **only** the five documented transfer misses
still open. A new transfer miss fails engineering even if an old one was fixed. All
185 original routing checks, 60 answers and 76 dialogue cases are mandatory. The
strict release command rejects any remaining raw error in either routing set. It does
not have a success or publish path, even for a perfect finite result. See the
[verification protocol](../VERIFICATION.md) and [actual run log](../TESTS.md).

1. Have another reviewer reserve task families outside the development corpus **before**
   changing the classifier. Include new phrasings, unsupported components, non-native
   English, unit boundaries, context switches and contradictory requests. Keep whole
   conversations, boards with relevant constraints and paraphrase families together.
   Use authorized synthetic or explicitly consented and sanitized examples only.
2. Label the intended action and expected behavior separately. Include request,
   context, allowable outcomes, forbidden operations, correct answer or question,
   code oracle, sources, severity, reviewer and version. Have a second reviewer
   resolve disagreements. Do not let a teacher label its own exam.
3. Address the five confusions by testing shared concepts on new training families:
   finite versus continuous polling, acquiring versus reporting data, counting versus
   cleaning switch events, output intervals versus unnamed clocks and paired limits.
   Preserve the exact original 93 labels. Never substitute a clarification for a
   solution to a complete question to improve the score.
4. Extend the behavioral harness beyond monitors: verify diagnostics against real
   compiler outputs, ownership advice with positive and negative Rust examples, and
   generated arithmetic with independently computed boundary values. Report per-family
   wrong programs, wrong explanations, needless questions and unresolved tasks.
5. Freeze the candidate, policy and acceptance criteria before independent testing.
   Evaluate entire completed tasks, not isolated field labels. Report how many users
   could complete a task after one clarification, and what remained unanswered.
   Keep hardware validation and deliberate owner approval separate. Do not infer
   release permission from the absence of a detected error.

## How the research changed this design

These are research references, not endorsements or measured performance on Liyab.
No project prompts or sketches were sent to an external teacher.

**When to answer.**

- [Franc, Prusa and Voracek, Optimal Strategies for Reject Option Classifiers, JMLR 2023](https://jmlr.org/papers/volume24/21-0048/21-0048.pdf) distinguish the cost of a reject decision, limiting errors and limiting abstentions. Treat a wrong edit differently from the cost of asking one question. This round does not estimate a Bayes classifier.
- [Geifman and El-Yaniv, Selective Classification for Deep Neural Networks, NeurIPS 2017](https://proceedings.neurips.cc/paper_files/paper/2017/file/4a8423d5e91fda00bb7e46540e2b0cf1-Paper.pdf) motivate measuring risk jointly with coverage. Show the number of accepted wrong labels and correct ones withheld, not just accuracy among survivors.
- [Rao and Daumé, Learning to Ask Good Questions, ACL 2018](https://aclanthology.org/P18-1255/) rank clarifications by the usefulness of their answers. A known duration should lead to a question about the clock, not a request to repeat the duration. Our implementation uses explicit slots, not their neural ranker.
- [Mu et al., ClarifyGPT, 2024](https://doi.org/10.1145/3660810) use disagreement between candidate code behaviors to expose underspecified tasks. In a bounded monitor there is no need to synthesize arbitrary candidates: applying the same time to sampling and reporting has different observable effects. Ask before generating either.
- [Larson et al., An Evaluation Dataset for Intent Classification and Out-of-Scope Prediction, 2019](https://aclanthology.org/D19-1131/) separate class accuracy from detecting unsupported questions. Keep the unknown and unsupported-board tests, and do not reward refusal on solvable examples.

**What to teach.**

- [Wang and Manning, Baselines and Bigrams, ACL 2012](https://aclanthology.org/P12-2018/) motivate keeping simple lexical controls. Their text classification results do not establish that our sparse router understands embedded systems.
- [Bojanowski et al., Enriching Word Vectors with Subword Information, TACL 2017](https://aclanthology.org/Q17-1010/) motivate testing shared word fragments. Our trial uses explicit character features, not their pretrained vectors.
- [Hinton, Vinyals and Dean, Distilling the Knowledge in a Neural Network, 2015](https://arxiv.org/abs/1503.02531) motivate temperature-scaled supervision across the full class distribution. [Yuan et al., Revisiting Knowledge Distillation via Label Smoothing Regularization, CVPR 2020](https://openaccess.thecvf.com/content_CVPR_2020/html/Yuan_Revisiting_Knowledge_Distillation_via_Label_Smoothing_Regularization_CVPR_2020_paper.html) motivate a smoothing control. If a teacher cannot beat simpler supervision, do not adopt it just because it is bigger.
- [Dao et al., Knowledge Distillation as Semiparametric Inference, 2021](https://arxiv.org/abs/2104.09732) motivate cross-fitting the teacher. [Menon et al., A Statistical Perspective on Distillation, ICML 2021](https://proceedings.mlr.press/v139/menon21a.html) explain why the teacher's probability quality matters. Check the teacher on rows it did not train on and compare log loss as well as top predictions.

**What to test.**

- [Gardner et al., Evaluating Models' Local Decision Boundaries via Contrast Sets, 2020](https://aclanthology.org/2020.findings-emnlp.117/) and [Ribeiro et al., CheckList, ACL 2020](https://aclanthology.org/2020.acl-main.442/) motivate pairs that should give different results and paraphrases that must agree. Vary a clock name, reverse the order of evidence, change units or add a qualification. Verify the untouched fields, too.
- [Liu et al., EvalPlus, NeurIPS 2023](https://proceedings.neurips.cc/paper_files/paper/2023/file/43e9d647ccd3e4b7b5baab53f0368686-Paper-Conference.pdf) motivate stronger executable checks. A monitor whose two timers are swapped can compile. A time trace and an independent expected output expose the error.
- [Jain et al., LiveCodeBench](https://livecodebench.github.io/) motivate new, time-separated challenges. A future test round needs a separate author and unrevealed task families, not new numbers in the same sentence.
- [Cawley and Talbot, On Over-fitting in Model Selection, JMLR 2010](https://www.jmlr.org/papers/v11/cawley10a.html) motivate reporting development results separately from a blind audit. Changing features or policy after seeing a miss consumes the independence of that case.

**What the math can support.**

- [Guo et al., On Calibration of Modern Neural Networks, ICML 2017](https://proceedings.mlr.press/v70/guo17a.html) distinguish predictive accuracy from reliable probabilities. Lia's classifier is not a neural network and its cosine score is not a probability. No calibration was claimed or fit on the test data.
- [Lu, NIST Technical Note 2119, 2020](https://doi.org/10.6028/NIST.TN.2119) describes binomial confidence bounds. Only the sampling argument was borrowed here, not a device performance result or a certification.
- [Angelopoulos et al., Learn then Test](https://arxiv.org/abs/2110.01052) motivates separating model fitting, calibration and testing a prespecified collection of policies. The calculator uses the simple union-bound design, not a fitted risk controller.
- [Angelopoulos et al., Conformal Risk Control, ICLR 2024](https://arxiv.org/abs/2208.02814) controls expected risk for suitable monotone losses under its assumptions. Conditional error among accepted answers need not be monotone in a score cutoff. This is not a theorem about each answer, each board or a changed learner population. Decline to certify a policy if a valid calibration set does not exist.
