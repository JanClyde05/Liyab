# Lia round 7: which changes actually helped?

17 December 2026 | Liyab IDE | Created by Jan Clyde T. Talosig | Development research, not a release

**The router got 61 of 62 questions right after the model was frozen, up from 58 on the same questions. One decision is still wrong. Keep v0.1.0 on hold.** All 172 answer and dialogue contracts passed, including the separate clarification test introduced after discovering that mistake. Those contracts are regression evidence, not an independent measure of assistant reliability. No trial student replaced the runtime.

[Research handbook and transfer templates](README.md) | [Vehicle-counting proposal](17-camera-counting.md) | [Previous round](15-lia-clarification-and-reliability.md) | [Verification policy](../VERIFICATION.md)

![Previous and revised routing decisions on the same 62 questions. One ADC question still goes to Other.](../pictures/lia-boundaries.png)

## Decision and scope

The product asks three narrow questions: which job is being requested, which time belongs to which action, and which field of a previous plan should change. The three **local supervised classifiers** still fit normalized word, word-pair and interaction centroids with inverse-document-frequency weights. A separately checked Rust planner and reviewed notes produce answers. This is not a general-purpose language model, a pretrained foundation model, or continuous training on learners. Nothing was sent to an online teacher. This round used authored synthetic prompts, offline teacher fits and bounded behavior checks. The Internet was used for literature research, not for submitting project data.

Two conclusions are easy to miss:

1. Extra examples improved one group but made another worse. We needed a second, independent signal about **which objects an action refers to**, not simply a bigger vocabulary.
2. The trial distilled student did not beat the simpler student on the last questions. A training-only extension also found a trade-off between getting the top class right and assigning good probabilities. It would be misleading to attribute the runtime improvement to soft-target distillation.

## What we trained and how we avoided moving the target

The previous run used 643 examples. Appended 48 intent, 17 time-role and 27 revision examples, for **735 rows** across 17, 6 and 8 labels respectively. The current task sizes are 377, 158 and 200. The first 497 and 643 are recoverable as versioned prefixes per task rather than selections made after seeing the results. The app fits from these text tables, not from responses in the saved report.

Fourteen additional interaction cues, marked `@7:` for replay, represent signals such as a bounded action plus switch input, a read clock vs an output schedule, noise vs counted events, paired limits, a bright vs dark phase and IDE vocabulary. These are sparse features, not exact-question overrides. Numeric values are still parsed separately. Their presence is not permission to emit a program. The round 6 comparison uses its original prefixes and removes all round 7 cues from both training and prediction. The independent calculation checks the Rust class and similarity, not just totals.

| Material | Use this round | What it cannot show |
|---|---|---|
| [185 earlier routes](../../crates/liyab-core/evaluation/routing.tsv) | Regression; all 185 match. Eight have the same normalized pattern as training, leaving 177 without that exact overlap. | A clean generalization rate. |
| [93 round 6 routes](../../crates/liyab-core/evaluation/round6.tsv) | Development; previously 88 correct, now 93. Includes the five previously recorded misses. | First-exposure performance in round 7. |
| [64 contrasts](../../crates/liyab-core/evaluation/round7.tsv) | Authored and hashed before training. Two related utterances per pair, different desired labels. Used to revise candidates. | An independent holdout, even though the rows were not used to fit centroids. |
| [62 audit cases](../../crates/liyab-core/evaluation/round7-audit.tsv) | Authored after freezing the routing model. Two questions per label. Reviewed once to make the routing comparison. | A blinded or representative sample. Same author, synthetic phrasing, small groups, no user study. Now public regression cases. |
| 60 answer and 112 dialogue checks | Exercise actual Ask, including missing information, topic changes, valid edits and recovery. Some were written after observing failures. | A measurement on 172 independent people, or validation of unrestricted Rust. |

The verifier pins test content with normalized-line-ending hashes, checks full ordering, identities, labels, duplicates and per-task coverage, and rejects exact normalized lexical overlap for the round 6 and 7 suites even if their interaction features differ. It compares independent computations to the executable. These checks do **not** establish semantic independence. Template siblings with different words may still be close. Neither the teacher nor the student uses evaluation rows as fitting examples. All review prompts are visible in the project, so none can serve as a future blind test.

### Candidate history, including failures

| Version | Training rows | Familiar correct of 185 | Round 6 correct of 93 | Contrast questions correct of 64 | Complete pairs of 32 |
|---|---:|---:|---:|---:|---:|
| Original round 6 | 643 | 185 | 88 | 60 | 28 |
| First proposal | 723 | 185 | 93 | 58 | 27 |
| Second proposal | 735 | 185 | 93 | 63 | 31 |
| Frozen router | 735 | 185 | 93 | 64 | 32 |

The first attempt made the print/output cue too strong for a dark output phase or a toggling pin. It also misread a sample timer. The second still treated a finite blink while checking a switch as an ordinary blocking blink. The final bounded-switch interaction resolved that contrast. Do not compare the first attempt with the final one as a controlled one-variable experiment: both data and features changed. The following ablation isolates the final changes by replaying the same cases with one change at a time.

### Paired comparison on fixed inputs

| Fitted or replayed system | Contrast correct of 64 | Both correct of 32 pairs | Post-freeze correct of 62 |
|---|---:|---:|---:|
| Round 6 centroids | 60 | 28 | 58 |
| Updated rows only, previous cues | 57 | 26 | 60 |
| Previous rows, updated cues | 63 | 31 | 60 |
| **Updated rows and cues, Rust** | **64** | **32** | **61** |
| Ensemble teacher | 59 | 27 | 59 |
| Hard-label linear student | 63 | 31 | 61 |
| Smoothed linear student | 62 | 30 | 61 |
| Distilled linear student | 62 | 30 | 61 |

The old and new Rust decisions differ in correctness on only three post-freeze questions: cases 25 (two-level alarm), 29 (spurious taps) and 55 (revising two voltages). All three improved and no previous success was lost. Tasks went from 31 to 33 of 34, timing stayed at 12 of 12, and revisions went from 15 to 16 of 16. Do **not** claim a significant effect: even under an idealized independent, symmetric paired null, three wins and no losses yield a two-sided exact probability of \(2(1/2)^3=0.25\). These are authored cases, not a random sample.

Identical totals hide different behavior. On the last 62, the smoothed student missed the alarm wording in case 25; the Rust router, hard and distilled students missed case 31. The teacher missed 25, 31 and 36. Majority vote is no cure for a shared mistake. On the familiar 185 the teacher, hard, smooth and distilled students matched 183, 184, 183 and 183 labels. On the previous 93 they matched 92, 90, 91 and 92. Do not pool these with the last 62 as one accuracy estimate.

## Case 31: why the answer and the route disagree

> What is the voltage represented by count 412 at 10 bit resolution

Expected `adc-scale`; selected `other`. Before the downstream correction, Ask showed a generic ADC note using a 12-bit illustration. It did not ask for the missing reference. The corrected planner recognizes count, voltage and resolution information independently of the learned label and asks for the ADC's full-scale reference in volts or millivolts. It provides no code on this incomplete request. It does not silently assume the supply voltage, nor promise to remember an incomplete ADC conversation: the learner should restate the complete request.

For the stated **unsigned endpoint model**, \(M=2^b-1\). With a valid raw count \(r\) and an explicitly specified full-scale reference \(V_{\rm ref}\) in mV, the illustrative conversion is

\[
V_{\rm mV}=\left\lfloor \frac{r V_{\rm ref}+\lfloor M/2\rfloor}{M}\right\rfloor,\qquad 0\le r\le M.
\]

Width alone gives the largest code, not the reference. For example, a **different** complete fixture with \(r=301\), \(b=10\) and \(V_{\rm ref}=2500\,\mathrm{mV}\) gives \(736\,\mathrm{mV}\). The out-of-range case \(r=4096\) at \(12\) bits returns `None`. This is an arithmetic model, not the transfer function of a particular real chip. Pin limits, attenuation, offsets, calibration and actual reference remain hardware matters.

Both board profiles in the new behavioral fixtures, ESP32-C3 Super Mini and Waveshare RP2040-Zero, gave the required clarification. The original post-freeze error remains counted. An export taken after the downstream change was identical to the pre-change routing export, including every prediction and feature. No new teaching row or rule was put into the classifier after this audit. **The response policy was changed after seeing the miss**, so do not call the repaired response an independent audit pass.

## Answer contracts and unchanged context

- **Two observed silent errors:** a proposed average accepted a magnitude labeled in kg as a sample count; an alarm revision could drop a restriction such as “during startup”. Both are now stops on the tested revision paths, not guessed programs.
- **What changed:** require a fixed sample count with recognized vocabulary. Each of the two alarm clauses must consume a state, comparison and voltage. Reject unaccounted qualifiers, duplicate comparisons, an unrelated operation, malformed expressions and incompatible jobs. Clear the pending choice on rejection and keep the previous plan. This is deliberately limited grammar, not a general semantic parser. Legitimate unrecognized wording can still need a rephrase.
- **What was exercised:** the original 60 plus 76 existing dialogue cases and 36 new cases. There are 72 required answers, including 65 complete program bodies and seven explanations, and 100 required stops. All matched, with no false refusals or code on required stops in these fixtures. The verifier checks the visible and complete guarded edits against reviewed fixtures, regrades saved replies and type-checks the 65 programs against the host kit with warnings denied. It does not run arbitrary learner code.
- **Additional Rust coverage:** for a starting window of four, the isolated-edit test visits every other allowed size from 1 to 128, with three wordings. It checks both alarm polarities, two clause orders and three boundary pairs. A separate test rejects malformed or conditional edits and confirms the next valid edit works on the prior plan. These repetitions are implementation tests, not extra independent users.
- **Remaining gaps:** other text can still retrieve irrelevant lessons. A complete answer can compile and still implement the wrong task. These checks do not verify every board electrically, all wording, all future questions or any comparison with a general LLM. No user feedback, long-term dialogue study or independent adjudication was collected.

## Why not just impose a confidence cutoff?

For a route with largest and second largest cosine scores \(s_1,s_2\), define the margin \(g=s_1-s_2\). The wrong route had \(g\approx0.0141\). Here is a diagnostic replay, **not an installed rule**:

| Keep if margin at least | Kept of 62 | Wrong among kept | Correct routes also deferred |
|---:|---:|---:|---:|
| 0 | 62 | 1 | 0 |
| 0.05 | 58 | 0 | 3 |
| 0.10 | 52 | 0 | 9 |
| 0.20 | 38 | 0 | 23 |

Rejecting low margins can hide the only known error by refusing other useful answers. The margin is not a correctness probability. Choosing a cutoff on this table and then claiming zero future risk would reuse the test. Require an independently collected calibration set, report both coverage and wrong-action risk, and evaluate whether the clarification actually helps. [The shared protocol](README.md#math-that-actually-informs-a-decision) gives the cost and sample-size models.

## Four-way training-only experiment

**Question.** Does giving extra independent weight to how the teacher ranks *wrong alternatives* improve the small student? This is an adaptation of decoupled knowledge distillation, not a reproduction of a computer-vision paper. Compare with hard labels, uniform smoothing, and the current ordinary KD research candidate. No evaluation prompt or prediction is needed for this experiment. It uses only an exported **training-only** cohort of features and gold labels. Its architecture and evaluation protocol are distinct from the runtime and the preceding route comparison.

### Model, objectives and split

For class \(k\) the teacher uses the normalized query vector \(x\), class center \(c_k\) and nearest same-class training example \(u\). In a fold the weight for each term is \(1+\log(N/df)\) from that fold only. Feature vectors include word pairs and atomic interaction features. The teacher outputs scores

\[
z^T_k=10\left(0.6\,x^\top c_k+0.4\max_{u\in k} x^\top u\right).
\]

The student is a linear classifier on normalized active unigrams and atomic cues; it does not get word pairs. For temperature \(T\), write \(q=\operatorname{softmax}(z^T/T)\) and \(p=\operatorname{softmax}(z^S/T)\). Ordinary soft-target training uses

\[
L=(1-\alpha)\operatorname{CE}(y,\operatorname{softmax}(z^S))+\alpha T^2 D_{\rm KL}(q\Vert p).
\]

With \(b(p)=(p_y,1-p_y)\) for the gold class \(y\), and \(p_{-y}\) the renormalized distribution over other classes, ordinary KL splits exactly as

\[
D_{\rm KL}(q\Vert p)=D_{\rm KL}(b(q)\Vert b(p))+(1-q_y)D_{\rm KL}(q_{-y}\Vert p_{-y}).
\]

The decoupled arm replaces \(1-q_y\) with \(1\). This is one fixed setting, not an optimized search or a universal recommendation. Hard labels use no teacher. Smoothing uses \(0.9\) gold plus \(0.1\) uniform supervision. Both teacher arms use \(T=2\), \(\alpha=0.35\). All four use the same zero initialization, training order per split, 40 epochs and epoch learning rate \(0.35/\sqrt{1+e/8}\) starting at \(e=0\). The loss implementation passed finite differences, recovery of the ordinary KL gradient, parity with the other three student implementations on a fixture and negative input checks.

**Do not confuse the two splits.** The app verifier uses five equal-feature-group teacher folds inside each task and a single fixed student seed, then scores explicit review sets. The new research trial collapses repeated feature vectors, additionally joins lexical neighbors and uses **nested resampling on training only**. Within each task, connect two normalized unigram sets with Jaccard similarity of at least \(2/3\) after removing cues and word pairs. Also connect any declared family siblings. Keep transitive connected components together. No family metadata was supplied for this historical corpus; a similarity heuristic does not catch all paraphrases. True source-family metadata would be stronger.

| Task | Training rows | Distinct vectors | Components | Largest component |
|---|---:|---:|---:|---:|
| Intent | 377 | 377 | 375 | 2 |
| Time role | 158 | 154 | 134 | 4 |
| Revision | 200 | 200 | 190 | 5 |
| Total | 735 | 731 | 699 | 5 |

For each of the five seeds, hold each component out once in five outer folds. Within each outer training side, make four inner folds for teacher predictions. Compute teacher weights and nearest neighbors without those target groups. Refit the student on the outer training side and score only its excluded groups. No student sees a sibling through the teacher's inner model for that target. This is training-set resampling; it cannot remove human feature-design bias. The seeds repeat the same 731 distinct vectors. They do not supply five independent populations.

### Results of the independent training-only trial

The columns average over split and optimizer seeds 1927, 3919, 5711, 8117 and 9929 in that order. A component is complete when every distinct member is correct. Scores use probabilities from the uncalibrated student at unit temperature; smaller log loss and Brier are better.

| Method | Correct by seed, of 731 | Mean correct | Mean complete of 699 | Log loss | Brier |
|---|---|---:|---:|---:|---:|
| Hard labels | 681, 678, 681, 676, 682 | 679.6 | 647.6 | 0.29814 | 0.12243 |
| Label smoothing | 684, 682, 684, 675, 686 | 682.2 | 650.2 | 0.38833 | 0.14541 |
| Ordinary KD | 683, 679, 686, 680, 685 | 682.6 | 650.6 | 0.44490 | 0.16999 |
| Decoupled KD | 680, 680, 685, 679, 684 | 681.6 | 649.6 | 0.44619 | 0.17058 |

The multiclass Brier score used here sums, rather than averages, the class errors within each example. For \(n\) out-of-fold predictions, with \(p_{ij}\) the predicted probability of class \(j\) and \(y_i\) the reference label,

\[
\operatorname{NLL}=-\frac{1}{n}\sum_i\log p_{i,y_i},\qquad
B=\frac{1}{n}\sum_i\sum_j(p_{ij}-\mathbf{1}\{y_i=j\})^2.
\]

- **Top label:** ordinary KD averaged three more correct vectors than hard supervision, but only 0.4 more than smoothing. Its gains were concentrated in intent, averaging 347.2 correct vs 343.4 for hard labels. For time roles KD averaged 151.8 vs 152.8. On revisions it averaged 183.6 vs 183.4. Do not assume a gain on one subtask transfers to all three.
- **Probability quality:** the hard-label student had the lowest mean log loss and Brier score. These are proper scores, not a separate calibration experiment or a guarantee that a given answer can be trusted. Check probability reliability on a new calibration set before using it to make decisions.
- **Extra complexity:** equal weighting of non-target relationships did not beat ordinary KD on the mean number correct or either probability score. With the same teacher, more emphasis on how it orders alternatives may amplify its mistakes. This is a plausible explanation, not an identified mechanism. No experimental teacher or student is selected for the app.
- **Negative control:** the recalculated training-only results, settings, seeds and input hashes in the earlier [filter](14-lia-distillation-and-correctness.md) and [subword](15-lia-clarification-and-reliability.md) experiments matched the archived studies. The verifier executable hash is expected to differ because this is a new build. Keeping the frozen data prefixes and versioned features made this possible.

## Reproduce the work

The [shared handbook](README.md) explains what can be run without the IDE. The **portable research snapshot** has an input with training features only, saved decisions and synthetic answers, the student's split-by-seed outputs, the original text tables, independent replay code and a hash inventory. It is not an installer. Extract the archive intact before running from its root. The live application study and the additional Python experiment use different inputs and gates.

```text
python -B docs/research/distill_study.py --self-test
python -B docs/research/distill_study.py --train evidence/training-only.json
```

For a new small classification study, supply a JSON list. Each object contains `task`, `group` (must be `train`), `expected` and `features` (a sorted list of unique strings). Add `family` for a known document, shared problem or originating template. Features must come from **fixed** preprocessing, not a classifier or index fitted on test material. Keep many groups per label. The helper joins families within a task; if source groups span tasks, enforce their common split externally before pooling any results. It is a research reference for small sparse tasks, not a general-purpose trainer for images, large corpora or free-form code. Do not pass private tokens or unreviewed response text. A `train` flag alone cannot prove data provenance.

In the complete app checkout the [offline verifier](../VERIFICATION.md) builds the real checker, tests the answers, and saves replay evidence. This round used local Python 3.13.11. Use a separate calibration split and owners for the next blind audit. `--release-check` never authorizes publication. The held decision and final engineering coverage belong in the [test log](../TESTS.md).

```text
python -B tools/verify.py --profile full
python -B tools/verify.py --release-check 20261217-003236
python -B docs/research/14-teacher-filter.py
python -B docs/research/14-teacher-filter.py --round6
```

The second command checks this **historical local run** only when its complete records and matching source are present. For a new run, use that run's ID. The experimental [trainer](distill_study.py) outputs JSON to standard output. To recreate its training input from the app evidence, keep only the `train` rows in exported order, projecting `task`, `group`, `expected` and `features`. Serialize the array as UTF-8 with Python JSON default separators, sorted keys, non-ASCII characters preserved and one trailing LF. The digest below refers to that exact serialization. The main verifier source fingerprint does not cover narrative notes or auxiliary research scripts; these have separate archive hashes.

| Round 7 evidence | SHA-256 |
|---|---|
| App verifier source fingerprint | `ca83dcf03aea7d9b994219803bbf9d0b26d0e075e5f9e726c7e01a5cea61494f` |
| App study, original local JSON | `22070d8bccedadab6cb77a0eb4c25325e29911a1918c24079eecc8882a48afc1` |
| Contrast set, normalized line endings | `9cb4196098a4f0d6f5455ea4fd143f6bbb4d3ccf1ecee518c17a5a342cb44218` |
| Post-freeze set, normalized line endings | `afa74921793bda6c38c5ac35a7a211ad7b59e3192737b81d6d922ee2abf483be` |
| Training-only features | `297cbda66fe05ece1e7885cf17b809b856d441090bbabfea07f28552b9b81ddf` |
| Four-way trial output | `f6eab2f7d139156db082e87ff577b6db53dae2b85b15357a9ba90af75af3edcb` |

## Literature to decision log

The following primary papers motivated design choices; they do not certify this application. The original [distillation review](14-lia-distillation-and-correctness.md) and [clarification study](15-lia-clarification-and-reliability.md) contain additional background. Sources were selected for a specific problem, not to claim exhaustive coverage of AI.

1. **Probe the decision boundary.** [Gardner et al., Contrast Sets](https://aclanthology.org/2020.findings-emnlp.117/), [Ribeiro et al., CheckList](https://aclanthology.org/2020.acl-main.442/) and [Li, Larson and Leach on hard out-of-scope negatives](https://aclanthology.org/2024.lrec-main.674/) motivate keeping an easily confused alternative in each test. Our pairs change the intended label. They are not a general out-of-scope benchmark. Generalization to arbitrary unfamiliar questions remains open.
2. **Do not guess, but do not refuse everything.** [den Hengst et al., Conformal Intent Classification and Clarification](https://aclanthology.org/2024.findings-naacl.156/), [Zhang and Choi, Clarify When Necessary](https://aclanthology.org/2025.findings-naacl.306/) and [Nandi et al., Scaling Intent Understanding](https://aclanthology.org/2026.eacl-industry.14/) motivate measuring the cost and benefit of interaction. Lia uses typed questions and checked values, not a conformal guarantee or a second language model. [HumanEvalComm](https://doi.org/10.1145/3715109) focuses on communication in incomplete coding tasks. Our evaluator uses explicit program and answer contracts, not a model judging its own output.
3. **Test the proposed code, not the teacher's fluency.** [EvalPlus](https://arxiv.org/abs/2305.01210) motivates tests that distinguish plausible programs. [LiveCodeBench](https://livecodebench.github.io/) motivates fresh, time-separated data. [Chen et al., Personalized Distillation](https://doi.org/10.18653/v1/2023.emnlp-main.417) motivates studying a student's actual errors. [Verification Limits Code LLM Training](https://arxiv.org/abs/2509.20837) studies a different model family and cautions against treating an imperfect verifier as a perfect labeler. We retain failed examples and review why they failed; no release criterion was relaxed.
4. **Isolate the teacher's contribution.** [Hinton et al.](https://arxiv.org/abs/1503.02531), [Dao et al.](https://arxiv.org/abs/2104.09732), [Menon et al.](https://proceedings.mlr.press/v139/menon21a.html) and [Zhao et al., Decoupled Knowledge Distillation](https://openaccess.thecvf.com/content/CVPR2022/html/Zhao_Decoupled_Knowledge_Distillation_CVPR_2022_paper.html) motivate the nested training-only comparison. The last work is from computer vision. The separate non-target loss is tested here, not assumed superior. [Teacher's pet](https://arxiv.org/abs/2106.10494) motivates tracking subgroup losses instead of only a headline gain.
5. **Separate accuracy and uncertainty.** [Gneiting and Raftery, Strictly Proper Scoring Rules](https://doi.org/10.1198/016214506000001437) motivates reporting log and quadratic scores together. [Ovadia et al. on dataset shift](https://proceedings.neurips.cc/paper_files/paper/2019/file/8558cb408c1d76621371888657d2eb1d-Paper.pdf) cautions against transferring confidence under changed conditions. See [shared statistical assumptions and sources](README.md#math-that-actually-informs-a-decision).

## Next decision

The release hold stands. For round 8, move the exposed 62 to regression status. Have a different reviewer prepare questions on raw ADC codes, full-scale references, resolution vs time, saturation, incompatible units and scope-changing qualifiers. Include misleading but unrelated uses of “count”, and require counterexamples in both directions. Before seeing those new questions, train on separately authored **families** and validate both correct calculations and useful stops. The promising experiment is better evidence about the task and the missing input, not confidence-threshold tuning on case 31. For Vibi and Rami, reuse the protocol and reference implementation, not Lia's vocabulary or performance claims.
