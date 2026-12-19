# Lia round 8: did she preserve the numbers?

17 December 2026 | Liyab IDE | Development study | **v0.1.0 held**

**Two more correct topic choices, not a solved assistant.** The new router matched 48 of 51 newly written questions versus 46 for the previous fit. All 404 older decisions and 40 new development decisions matched. The actual answers passed 382 fixed checks. Then another 72 synthetic requests exposed six unnecessary stops. All six failures used the same wording. A model can choose the right topic, refuse a complete request, or produce working code for the wrong task. These outcomes need different tests.

[Handbook](README.md) | [Round 7](16-lia-training-and-transfer.md) | [Camera experiment](17-camera-counting.md) | [Verification](../VERIFICATION.md) | [Run log](../TESTS.md) | [References](ai-references.bib)

![Which 51-question topic decisions changed, and which versions of the same six calculations failed](../pictures/lia-round8.png)

## The practical change

Ask: **What is the voltage represented by count 412 at 10 bit resolution?** In round 7 the topic was wrong even though a guard asked for a reference. Round 8 now selects ADC scaling, asks for the reference, and retains just the checked count, width and selected profile for this pending calculation. Answer **2.5 V**. The endpoint exercise returns **1007 mV**, a bounded Rust function and an optional separate practice sketch. It does not measure a pin or change the open sketch. The UI scenario checks the editor before and after the exchange. It also tests a plain current-unit conversion that needs no sketch.

This is an offline, small supervised classifier with deterministic interpretation and reviewed code builders, not a fine-tuned general-purpose language model. We changed the training cohort and features, and separately changed how Ask interprets evidence. The topic fit did not learn from the 51 questions. Further handling of those cases was **programmed and tested after seeing the first answers**. Do not credit the classifier for the answer-layer changes.

- Missing count, width and reference have different roles, regardless of their order. A short reply can fill a missing value. Bad combinations must not partially overwrite the pending calculation. Cancel drops it. A changed board, a lesson or a fresh unrelated question cannot use the old values as a new reference.
- Unit-only answers use exact decimal point shifts within voltage, current, frequency or time. They never infer a physical relation from two different dimensions. Decimal symbols are not generic words: `MA` is not `mA`. ASCII `u` and both common micro glyphs are supported. Explicit lowercase aliases are a local convenience, not a change to SI.
- Numeric formatting handles a width in words, preserves leading zeros, and distinguishes a bit count from a voltage. A request to poll a board key during a burst must not collapse into a blocking blink. Explicit computer keyboard ambiguity gets a question, not a pin choice. Topic-specific explanations can help when exact lesson lookup declines. These are bounded rules, not comprehensive English parsing.

## What was frozen and when

1. Preserve the old fit and the [round 7 audit](../../crates/liyab-core/evaluation/round7-audit.tsv) as regression data. The earlier 62 are no longer a test of generalization. The old 185 have 177 nonoverlapping feature cases; the eight overlaps stay visible.
2. Use [20 paired development questions](../../crates/liyab-core/evaluation/round8.tsv), one ADC conversion and one competing job per pair. These influenced development. Require both answers to get credit for a pair. Do not call the pair set blind.
3. Add 60 intent examples, not any evaluation row: 24 ADC, 20 other, six base formatting, four current and two each for hysteresis, monitoring and smoothing. The fit uses 437 intent, 158 time-role and 200 revision examples: 795 rows. The 377-row earlier intent prefix is fixed by its normalized byte digest. The other two tables did not change this round.
4. Compare examples alone, cues alone and both with the old fit on the same inputs. Five additive cues bind count and voltage, scale and voltage, signal and width, programming types, and radix context. A wider prototype changed revision contrast 57 from a fresh question to a debounce edit. Reject that version. Restrict the new cues to the intent router. Prior label controls remove the cues at **both** fitting and inference.
5. Freeze those predictions first. The [later topic set](../../crates/liyab-core/evaluation/round8-audit.tsv) is 51 synthetic requests, three per intent across 17 classes, shuffled with seed 8926. No exact normalized prompt or lexical feature vector from earlier material is allowed. The fit did not see these prompts. Preserve the original decisions and the first replies before fixing the response layer; verify that the final exported features, scores and labels still match. No human adjudicator or independently sealed natural-language sample was available. The round 7 request for a second author remains open.
6. Grade the actual final replies and run the additional wording probe against the same checker. Preserve the result, including all failures. A second pass on an exposed set is never a new sample. Group controls and further paper-driven ablations use only training features, never the new labels. All cohorts are project fixtures. No learner telemetry, camera or RAMS records were used.

## Matched topic decisions

Each entry is a count of correct labels. The teacher is a more expensive reference model, **not** the answer key. Hard, smooth and KD are matched linear students. The development version keeps the Rust classifier; no trial student or teacher replaces it.

| Question set | Cases | Rust | Teacher | Hard | Smooth | KD |
|---|---:|---:|---:|---:|---:|---:|
| Familiar | 185 | 185 | 183 | 183 | 183 | 183 |
| Round 6 | 93 | 93 | 92 | 89 | 90 | 91 |
| Round 7 pairs | 64 | 64 | 59 | 63 | 62 | 62 |
| Round 7 audit | 62 | 62 | 61 | 61 | 61 | 61 |
| Round 8 development | 40 | 40 | 40 | 39 | 39 | 39 |
| Round 8 later questions | 51 | 48 | 49 | 48 | 48 | 48 |

| Same Rust model, different inputs | Development of 40 | Complete pairs of 20 | Later questions of 51 |
|---|---:|---:|---:|
| Prior examples and features | 35 | 16 | 46 |
| New examples only | 37 | 17 | 48 |
| New features only | 38 | 18 | 47 |
| Both, scoped to intent | 40 | 20 | 48 |

The larger fit fixed cases 1 (print a code in binary) and 18 (count set bits) with no lost match versus round 7 on the 51. **No extra net win from cues on those 51** relative to adding examples alone. The pair improvement is developmental. The 492 matches across all 495 rows describe a checklist that mixes old and new tasks, not a deployment accuracy. Only two paired outcomes distinguish the two Rust fits on the 51. Even the idealized two-sided conditional sign calculation for independent fair discordances gives \(2(1/2)^2=0.5\). These synthetic questions are not independent field trials. See [Dietterich](https://doi.org/10.1162/089976698300017197) and [the exact paired test](https://www.statsmodels.org/stable/generated/statsmodels.stats.contingency_tables.mcnemar.html). Do not use that illustration as a release threshold.

### The three remaining misses

| ID | Request, abbreviated | Required versus predicted | Observed after the response changes |
|---|---|---|---|
| 03 | 50 measurements per second, two reports per second | Station versus stream | Gives separate sample and report timers of 20 and 500 ms. Asks latest value or buffer. No network implied. |
| 24 | Input chatters on each press | Debounce versus other | An existing note on bouncing contacts applies. No change to the label. |
| 37 | Six start-up flashes, quarter-second pause | Blink versus burst | Preserves the 250 ms pause. Asks whether it is an off time or a gap after the sequence. |

Case 37 deserves a separate label review: “pattern” and “pause” plausibly overlap the burst taxonomy. Keep the original failed label. Have two reviewers distinguish finite blocking blink, timed nonblocking burst, repetition gap and unspecified scheduling **before** assigning a revised taxonomy. Publish the old and new grades side by side if that definition changes. Do not erase the miss by relabelling it now.

### Agreement is not a correctness check

Only cases 3 and 9 generated disagreement across Rust, the teacher and all three linear students. Withholding just those two would flag one wrong route and one right one, leaving both 24 and 37 wrong among the 49 unanimous votes. The distilled model fixes 3 but loses 9 (method versus display). All three linear students miss the same three cases. The teacher wins one later case over Rust but gives up nine matches across the older 404. A voting system built from the same vocabulary has shared blind spots.

The alternative diagnostic is the difference \(g=s_{(1)}-s_{(2)}\) between the largest and second largest cosine scores, not a probability. These four cutoffs predate this experiment. We did not activate them in Ask. Let \(A_i(t)=1\) if the score gap is at least \(t\) and zero otherwise. For this diagnostic only, define

\[
C(t)=\frac{\sum_i A_i(t)}{n},\qquad R(t)=\frac{\sum_i A_i(t)\,1[\hat y_i\ne y_i]}{\sum_i A_i(t)}.
\]

The second ratio is undefined if nothing is answered. It measures topic risk, not the risk of incorrect code.

| Minimum gap | Kept | Wrong among kept | Deferred | Correct labels also deferred |
|---|---:|---:|---:|---:|
| 0 | 51 | 3 | 0 | 0 |
| 0.05 | 44 | 0 | 7 | 4 |
| 0.10 | 39 | 0 | 12 | 9 |
| 0.20 | 22 | 0 | 29 | 26 |

The apparently perfect subset is not a release strategy. It would suppress useful answers and was inspected on only 51 questions. Even **if** the 44 were independent, representative, preselected decisions with no errors, a one-sided 95 percent upper bound on error would be \(1-0.05^{1/44}\), about 6.6 percent. Those assumptions are not established here. For a preregistered independent audit, not this one, the zero-error planning count is \(n\ge\lceil\log(\delta)/\log(1-\epsilon)\rceil\) for positive error target \(\epsilon\) and tail mass \(\delta\). No finite \(n\) settles every future question. Use separate calibration and evaluation populations, record deferrals, and compare the usefulness of the questions asked.

## What the learner received

Of 51 first responses, 29 explicitly said there was no note. **27 of those 29 had the correct topic label.** Three responses offered a program. Case 1 printed `10001` instead of `00010001`. Case 43 offered nine blocking flashes with a default delay and ignored polling a key. These are action failures, not just label mistakes. Code that builds can do the wrong job.

After the response work: four program offers, 28 explanations, 17 clarification requests and two board-specific stops. No “no note” fallback on these prompts. The post-exposure minimum checks cover kind, selected terms, important numbers and whether program/context constraints were observed. Their pass is **not a score of 51 correct answers**. They do not establish that every explanation is sufficiently detailed. Thirteen separate out-of-scope controls must still return unknown. The application must not answer everything to maximize apparent coverage.

| Fixed contract suite | Required answers | Required stops | Total matched |
|---|---:|---:|---:|
| Earlier answer checks | 36 | 24 | 60 |
| Earlier dialogues | 36 | 76 | 112 |
| Numeric and context checks | 136 | 74 | 210 |
| Total | 208 | 174 | 382 |

The 210 contain 102 program offers, 34 explanations, 61 clarifications and 13 unknowns. On these cases, no code at required stops and no refusal of a required answer. The old checker matched only 29 of these 210 exact contracts; it offered code at 16 required stops. These cases target newly added behavior, including exact code and interface requirements. **This is a backward comparison against new specifications, not a fair estimate of a jump in intelligence**. Do not estimate generalization from the difference.

The host type-checked 167 starters across the three suites with warnings denied. It separately executed only the approved, exact pure functions for seven combinations of bit width and reference, not free-form user or model code. Use a quotient and remainder oracle independently of the rounded numerator. Exhaust raw codes from zero to one above maximum for 1, 3, 8, 10 and 12 bits. For 16 and 24 bits check eight boundary inputs each, including the largest possible `u32`. All 5,407 runtime checks matched. These are individual arithmetic assertions, **not** 5,407 language examples. The release check rebuilds the host test source from the contracts and compares its hash and the output log. It does not program hardware.

## What the arithmetic proves

Set \(M=2^b-1\). The unsigned exercise accepts \(1\le b\le 24\), a whole reference \(1\le V\le 65535\) in mV, and an integer count \(0\le r\le M\). For an overrange unsigned argument the generated helper returns `None`. The displayed value rounds to the nearest mV, with zero and full scale at the ends:

\[
f(r,b,V)=\left\lfloor\frac{rV+\lfloor M/2\rfloor}{M}\right\rfloor.
\]

With \(r=412\), \(b=10\) and \(V=2500\), the independent quotient is \(1006\) and the remainder is \(862\). Twice the remainder exceeds \(1023\), giving \(1007\,\mathrm{mV}\). The half case cannot occur for integer inputs because \(M\) is odd. The product and rounding offset fit in an unsigned 64-bit integer under these bounds. Zero, the last code, its successor, complement symmetry and equivalent reference spellings are useful checks. Correct arithmetic cannot repair a wrong input role.

The idealized endpoint expression appears in [Espressif's C3 ADC documentation](https://docs.espressif.com/projects/esp-idf/en/stable/esp32c3/api-reference/peripherals/adc/index.html). It is **not** the same quantity as the ideal bin width \(V/2^b\) discussed in [Microchip AN693](https://ww1.microchip.com/downloads/en/appnotes/00693a.pdf). The last code is not a guarantee that the pin is at the reference voltage. Real devices require the actual converter, applicable range, attenuation, offsets and [calibration](https://docs.espressif.com/projects/esp-idf/en/stable/esp32c3/api-reference/peripherals/adc/adc_calibration.html). A supply voltage is not evidence of the reference. A supported arithmetic width or reference is not a supported physical voltage. No physical accuracy is claimed. See also [NIST prefix symbols](https://www.nist.gov/pml/special-publication-330/sp-330-section-3), [Rust formatting and zero padding](https://doc.rust-lang.org/std/fmt/) and [integer set-bit counting](https://doc.rust-lang.org/std/primitive.u32.html#method.count_ones).

## A wording test outside the main suite

After the app fingerprint was fixed, generate six input triples and ask for each conversion in six ways on alternating board profiles. Six more cases per triple remove or conflict a required fact. Register all 72 prompts before scoring. No evaluated question was copied into training. The families and oracle were written by the same development process, so this is an extra stress test, **not an independently authored holdout**. Profile and triple are not crossed; do not infer a difference between boards. The [study script](round8_probe.py) defines the inputs, checks the result and keeps the follow-up analysis separate.

| Expected outcome | Result | Check |
|---|---:|---|
| Return the programmed numerical answer | 30 of 36 | Exact checked function, correct profile and explanation, leading result, no direct insertion |
| Ask, with no code or starter | 36 of 36 | Clarification type, nonempty text and no unwarranted offer. Not a judgment that the question was optimal. |
| All six ways to ask the same complete question | 0 of 6 triples | The same one of six phrasings failed at every setting. |

Direct, volts-first, reordered, equals notation and a short follow-up all solved the six triples. All six **indirect** requests had the required values but stopped. There were no wrong code offers on this grid. That is good restraint, not complete assistance. The 36 required stops include missing reference, supply alone, negated assumption, conflicting references, missing raw count and a reference with time units. No one result is counted twice in the release suite.

### A minimal failure and a shadow control

Original: “My 7-bit ADC gave me 53 counts. Vref is 1.536 V. How many mV is that?” Lia asked again, although the unsigned exercise has enough information. Replacing “gave me” with “reading is” **or** the final “is that” with “is it” alone failed on all six. Changing both gave all six correct answers, including \(641\,\mathrm{mV}\) in the example. The bounded parser admits only a narrow vocabulary, not arbitrary connecting prose. This failure happens before the trusted arithmetic runs.

After seeing the failure, test a narrow, research-only rewrite under an ADC and reference marker. Four other triples in the same wording pattern changed from zero to four solved. All 32 supplied invalid or ambiguous controls stopped, both before and after. These are paired and related: the contrast log has 96 records but only 88 distinct prompts and reuses some original cases. The extra triples are **not** new independent phrasing families. No rewrite was installed. A robust change would recognize harmless linking phrases and preserve negation, additional tasks, typed units and repeated quantities. Do not delete all unfamiliar words or allow a free-form rewrite to supply missing facts.

The first audit plan fingerprint is `3d8a998d499b3b0e303b181cc2a772855470849a5d7752d8004ae0932cc0d342` (SHA-256 of the sorted-key JSON list). Its raw replies and grades matched the repeated collection that added the contrast analysis. The 72 results are separate from the 382 regression contracts and the verifier's intent gate. The six misses must be tracked even though the automated release command currently names only the three wrong routes.

## How the training comparison worked

Rust fits normalized class centroids using weighted words, adjacent terms and job cues. The student is a smaller linear classifier without word pairs, not a code generator. An out-of-fold teacher ensembles centroid and nearest-example cosine scores with weights \(0.6\) and \(0.4\), scaled by \(10\). Only training rows and labels are used to learn weights and the feature vocabulary. No test label is a teacher target.

The fixed review fit and the nested training-only experiment answer different questions. The first compares models on the known question lists. The second estimates stability under alternative training partitions. It excludes all evaluation rows from teacher and student training and validation. For the training experiment, keep identical feature vectors together, reject contradictory labels, and connect similar within-task lexical sets at Jaccard similarity at least \(2/3\). No origin-family IDs were supplied; connected components are a proxy and can miss related templates. Deduplicate equal vectors. This yields 791 distinct vectors and 759 groups from 795 rows. Intent has 437 vectors and 435 groups; timing has 154 and 134; revision has 200 and 190. This is not a split by independent human author.

The [four-way study](distill_study.py) uses five group-stratified outer folds, four inner folds to obtain out-of-fold teacher targets on the outer training side, and seeds 1927, 3919, 5711, 8117 and 9929. Fixed 40 epochs, initial learning rate \(0.35\), ordinary smoothing weight \(0.1\), distillation mixture \(\alpha=0.35\), temperature \(T=2\). Same optimization schedule, student capacity and examples in every matched arm. A seed changes both partition and order. Five repeated splits do not multiply the sample size by five.

For gold class \(y\), define \(p_T\) and \(q_T\) as the student and teacher probabilities at temperature \(T\). Ordinary distillation uses

\[
L=(1-\alpha)(-\log p_1(y))+\alpha T^2 D_{\rm KL}(q_T\Vert p_T).
\]

For hard labels, omit the teacher term. For smoothing, replace the gold target with a mixture of the one-hot label and the uniform distribution. The decoupled arm uses the binary gold-versus-rest KL and the conditional KL on the other classes with equal weights, rather than multiplying the latter by the teacher's remaining mass. This is our controlled variant, not a claim to reproduce the entire vision training setup. The [round 7 methods](16-lia-training-and-transfer.md) give more detail.

### What if the teacher only supplied its gold probability?

The later 51 prompts showed that ordinary KD did not resolve the same errors as the teacher. In the **additional, training-only** experiment, change only the non-gold targets. Keep the same held-out groups, teacher logits, temperature, optimizer and seeds. The ordinary KD control reproduced the earlier five score counts, group counts, log loss and Brier score exactly. This is a post-hoc hypothesis check, not a pre-registered search for a winning teacher.

- **Flat:** retain \(q_T(y)\) for every training example. Give each of the \(K-1\) other classes \((1-q_T(y))/(K-1)\). Implement via temperature-adjusted log-mean-exp on other logits, then verify the gold mass to \(10^{-12}\). This resembles per-example smoothing, not fixed label smoothing. The gold class is the reviewed label, not necessarily the teacher's top prediction.
- **Permuted:** shuffle the other logits once per training example within each fit. Preserve their multiset, entropy and the gold probability, but disturb which non-gold class gets which mass. One permutation may leave some entries unchanged. The randomization seed is derived from the split, not from test scores. Use gold labels here only inside the training partition.
- **Readout:** correct count per seed over 791 vectors, complete groups over 759, mean negative log probability of the gold class, and multiclass Brier score (sum of squared probability errors over classes, averaged over predictions). Lower is better for both losses. These losses measure overall probability quality, not calibration alone.

| Student | Correct counts across five seeds | Mean correct | Complete groups, mean | Log loss | Brier |
|---|---|---:|---:|---:|---:|
| Hard labels | 738, 739, 746, 737, 739 | 739.8 | 707.8 | 0.276682 | 0.112069 |
| Label smoothing | 738, 745, 747, 738, 743 | 742.2 | 710.2 | 0.376964 | 0.139252 |
| Ordinary KD | 739, 743, 745, 746, 738 | 742.2 | 710.2 | 0.440776 | 0.166458 |
| Decoupled | 738, 743, 745, 746, 737 | 741.8 | 709.8 | 0.442074 | 0.167049 |
| Flat other classes | 741, 743, 744, 744, 746 | 743.6 | 711.6 | 0.451828 | 0.167866 |
| Permuted others | 740, 744, 746, 741, 742 | 742.6 | 710.6 | 0.453119 | 0.168603 |

Flat gained 18 and lost 11 decisions versus ordinary KD across repeated evaluations. Its per-seed net changes were \(+2,0,-1,-2,+8\). Without the last seed the net is negative. Permuting produced 17 gains and 15 losses. These are repeated decisions, not different users. Hard labels had the best log and Brier scores. There is no stable reason to promote a new student. In particular, **this trial does not show a necessary top-label benefit from preserving the identities of the other classes**. It also does not say the other probabilities are useless: ordinary KD beats both new controls on both probability scores. Compare against a simpler student before paying for a more complex teacher. No trial is installed, and no user conversation is mined for training.

## What the research changes

The studies below motivate tests. Their published numbers are **not** Lia, Vibi or Rami benchmarks. This is a focused literature review, not an exhaustive systematic review. It prioritizes primary papers, proceedings and documentation, and distinguishes papers on vision or generative models from this small classifier.

### Distillation and error correlation

1. [Born Again Neural Networks](https://proceedings.mlr.press/v80/furlanello18a.html) used a permutation control around the teacher's maximum. Our experiment fixes the reviewed gold class, which can differ. [Decoupled Knowledge Distillation](https://openaccess.thecvf.com/content/CVPR2022/html/Zhao_Decoupled_Knowledge_Distillation_CVPR_2022_paper.html) motivates splitting binary target mass from conditional alternatives; changing their weights is different from replacing or shuffling them. [Menon et al.](https://proceedings.mlr.press/v139/menon21a.html) discuss the teacher's approximation to true label probabilities. Teacher agreement alone is not the outcome.
2. [Müller et al.](https://proceedings.neurips.cc/paper_files/paper/2019/hash/f1748d6b0fd9d439f71450117eba2725-Abstract.html), [Chandrasegaran et al.](https://proceedings.mlr.press/v162/chandrasegaran22a.html) and [Hebbalaguppe et al.](https://openaccess.thecvf.com/content/ACCV2024/papers/Hebbalaguppe_Calibration_Transfer_via_Knowledge_Distillation_ACCV_2024_paper.pdf) explain why a claim that smoothing always helps or always hurts is too broad. Teacher training, temperature, transfer of relative scores and calibration interact. Our smoothed student is **not** a smoothed teacher. The next experiment should vary one of these factors at a time, and retain the ordinary control and proper scores. [Gneiting and Raftery](https://doi.org/10.1198/016214506000001437) give the scoring-rule rationale.
3. [Kim et al.](https://proceedings.mlr.press/v267/kim25e.html) measure correlated LLM mistakes. [Baek et al.](https://arxiv.org/abs/2206.13089) study relationships between aggregate agreement and accuracy in specific neural network settings. Neither makes consensus a per-question certificate. Five classifiers here share training material, representations and in some cases the teacher. Two common misses matter more than a reassuring vote. [Teacher's pet](https://arxiv.org/abs/2106.10494) motivates keeping a loss ledger per family rather than trusting an overall improvement.

### Clarification and honest evaluation

1. [Larson et al.](https://aclanthology.org/D19-1131/) distinguish recognizing an intent from rejecting out-of-scope input. [Kamath, Jia and Liang](https://aclanthology.org/2020.acl-main.503/) study selective QA under domain shift. [Conformal Intent Classification and Clarification](https://aclanthology.org/2024.findings-naacl.156/) motivates offering a short set of alternatives. Never treat a local cosine score as a calibrated probability. Test whether a learner can actually resolve the ambiguity, how many turns it takes, and whether an unnecessary question costs a correct answer.
2. [Li et al. on Python code generation](https://aclanthology.org/2023.acl-long.799/), [ClarifyGPT](https://doi.org/10.1145/3660810), [HumanEvalComm](https://doi.org/10.1145/3715109) and [Zhang and Choi](https://aclanthology.org/2025.findings-naacl.306/) motivate distinguishing an ambiguous task from a request that is merely expressed differently. Our failed indirect wording is already answerable. Rewarding every clarification would actively conceal that bug. Compare first-turn, resolved-task and redundant-turn rates, not only final code validity.
3. [Dwork et al.](https://doi.org/10.1126/science.aaa9375) explain adaptive holdout reuse. We did not implement their reusable-holdout mechanism. Retire an exposed question to regression status. Do not tune thresholds on this report and reuse it to claim independent evidence. [CheckList](https://aclanthology.org/2020.acl-main.442/) and [contrast sets](https://aclanthology.org/2020.findings-emnlp.117/) motivate specified invariances, directional changes and paired failure accounting.

### Numbers and programs

1. [GSM-Plus](https://aclanthology.org/2024.acl-long.163/) and [GSM-Symbolic](https://proceedings.iclr.cc/paper_files/paper/2025/file/ec2e7a896f8250986b3907f57621ce94-Paper-Conference.pdf) test numerical robustness through controlled variation. Here that means changing values with syntax fixed, changing syntax while holding quantities fixed, and removing a necessary quantity. One failing template can generate many related failures. Always report both case counts and groups.
2. [PAL](https://proceedings.mlr.press/v202/gao23f.html) and [Program of Thoughts](https://arxiv.org/abs/2211.12588) separate computation from natural language. Lia instead uses a closed, deterministic expression with typed inputs; an interpreter is not permission to execute arbitrary code. A wrong reference, count or unit remains wrong after exact computation. [EvalPlus](https://arxiv.org/abs/2305.01210) motivates supplementing a compile test with independent functional cases. Add semantic tests for timing, state, and requested side effects, not just syntax.

## Reproduce and decide

The full run is `20261217-041610`; [test history](../TESTS.md) records the environment and outcome. The release audit deliberately retains the wrong topic decisions. For the complete checkout use the [verification steps](../VERIFICATION.md). To inspect the extra prompts before collection, run the following from the course root. `--collect` requires the matching offline verification binary. Output goes to standard output; preserve past evidence rather than overwriting it.

```text
python -B docs/research/round8_probe.py --plan
python -B docs/research/round8_probe.py --collect
python -B docs/research/distill_study.py --self-test
```

In the portable research archive, run the following from its extracted root. The optional refit reruns the four-way trial and the gold-mass controls. The supplemental replay regrades the stored replies. Neither command accesses the camera or a board, recompiles the IDE, reproduces human learning, or grants release approval.

```text
python -I -B replay.py
python -I -B replay.py --refit
python -I -B docs/research/round8_probe.py --replay evidence/supplemental.json
python -I -B docs/research/round8_probe.py --dark evidence/training-only.json
```

The stored evidence separates the old control, frozen topic export, early response failures, later answer contracts and supplementary cases. Raw synthetic responses and families can be regraded. The [numerical scorer](../../tools/lia_numeric.py) holds the formula and bounds and a separately constructed Rust harness. A match to a saved result is reproducibility of this experiment, not a claim of universal correctness. The archive is a research subset, not a buildable IDE tree. It contains the [ADC logic](../../crates/liyab-core/src/tutor/coach/planner/adc.rs), [unit conversion](../../crates/liyab-core/src/tutor/coach/units.rs) and [class comparison](../../tools/lia_study.py) for inspection.

## Round 9 protocol and thesis transfer

**Lia.** Move every exposed case to regression, including the indirect paraphrases. Freeze the three disputed topics and record independent annotation disagreements. Design a typed, role-preserving phrase layer, not a bag of numbers or a global word deletion rule. Pair every permissive change with negation, two conflicting values, scope change, unit conflict, invalid range and an unrelated request. Score the candidate against the unchanged system and the simple deterministic alternative. Use one independent group for calibration if needed. Let another reviewer retain the final group. No model selection, threshold sweep or prompt drafting from its results. Require all mandatory cases, no dangerous extra action, and human review of the full explanations; keep the owner's hold regardless. Do not publish the sealed questions before the decision.

**Vibi, VIBE.** Use the [vehicle study](17-camera-counting.md) for camera governance, anonymized event scoring and the existing cancellation example. The analogous observation is not a frame. It is a crossing with direction, class and a time tolerance defined before inspection. Freeze camera geometry, block by camera session or day, keep neighboring frames together, and report missed or double crossings as well as count error. Compare a supervised detector, its distilled counterpart and a simple baseline with the **same tracker and event rule**. Change the tracker separately. Do not assume a good detector yields good counts, train on the audit clips, or treat every correlated frame as an independent trial. Abstention is an explicit unobserved interval, not zero traffic. The shared error analysis can compare event misses even if model architectures differ. No camera accessed and no detector trained here.

**Rami, RAMS.** Choose one supported workflow with its owner. Define required fields, units and when to request confirmation; do not infer permissions from confidence. Pair the same request with one missing field, a conflicting correction and a changed task. Check the final proposed state against an independent reference, including which fields must not change. Keep complete sessions together and measure false actions, unnecessary questions and successful recovery separately. No RAMS task details, records, risk limits or model performance are assumed.

**Decision:** keep the improved development fit and the checked answer changes in source. Do not deploy a distilled replacement, the trial rewrite, a vote threshold or a confidence threshold. No commit or release on an unmet gate. The next evidence needed is a different author's task families, not another round of scoring the same sentences.
