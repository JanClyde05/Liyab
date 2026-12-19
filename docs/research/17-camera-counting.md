# VIBE study design: did we count the right vehicles?

17 December 2026 | Liyab IDE | Created by Jan Clyde T. Talosig | Transfer proposal for Vibi

**Status: study design and tested scoring software, not a field result.** No camera was opened, no video was downloaded and no vehicle model was trained. Vibi's architecture, site, labels and target device have not been inspected. This plan uses a hypothetical fixed camera and anonymous vehicle crossings only. Keep perception, the counter and Vibi's explanation of the count independently testable.

[Start with the shared experimental protocol](README.md) | [Runnable scorer](vehicle_events.py) | [What happened with Lia](16-lia-training-and-transfer.md)

## A counterexample to a perfect total

In a synthetic ten-second window, a reference annotator and a hypothetical counter both say **three**. A second fully observed window is empty. The matching tolerance is \(250\,\mathrm{ms}\), chosen for this demo only.

| Reference, clip 1 | Candidate output | Evaluation |
|---|---|---|
| Car entering A at \(1{,}200\,\mathrm{ms}\) | Car entering A at \(1{,}130\) and \(1{,}220\,\mathrm{ms}\) | Match once at the closer time; the extra detection is false. |
| Bus leaving A at \(5{,}100\,\mathrm{ms}\) | Bus entering A at \(5{,}090\,\mathrm{ms}\) | Wrong movement: one miss and one false event. |
| Car entering A at \(8{,}200\,\mathrm{ms}\) | No event | One miss. |

Observed window count MAE is zero. Event totals are \(TP=1,\ FP=2,\ FN=2\), so precision, recall and \(F_1\) are all \(1/3\). Timing MAE for the lone matched event is \(20\,\mathrm{ms}\). A simulated perfect comparison has identical count MAE but an event score of \(1\). **This is a test of the metric, not of VIBE.** Even correctly matched times cannot prove physical identity for two near-simultaneous vehicles of the same class. Audit crowded cases manually; this matcher scores observable events, not track identity.

## A defensible thesis question

**Hypothesis to register before looking at real test data:** With a fixed camera geometry, class set, track association, crossing rule, input size and inference device, does a small detector trained with teacher information improve directional event recognition over the same student trained only with verified labels, while staying inside the deployment budget?

- Choose one primary outcome, for example **micro event F1**. Also publish per-class and per-movement recall, window MAE, signed bias, false positives on empty periods, observed time coverage and latency. Report day/night, rain/glare, queues and occlusion as defined slices, not only a pool. Show counts in each denominator. Rare slices can be inconclusive even if aggregate results look good.
- Predeclare the minimum useful improvement, maximum error allowed on critical movements, latency and dropped-frame budgets, input resolution, event tolerance and analysis-window duration. Decide when to request manual review instead of emitting a number. The demo values are not default study requirements. Do not tune thresholds on the final set.
- Run a small permitted pilot to estimate between-session variability and expected rare classes. Choose a block count based on the desired precision or power for the **paired difference**, not frames per second. The code's minimum for a bootstrap is a guardrail, not a sample-size calculation.
- A single installation with later sessions supports a same-site, later-time claim only. For transfer to new cameras, reserve complete unseen cameras or sites. For Vibi, ask a separate question: can she report the true movement, interval, uncertainty and coverage correctly using known synthetic ledgers?

### Before any recording

Obtain written site permission, adviser and ethics review and a data protection review appropriate to the venue. If deployed in the Philippines, review the [National Privacy Commission circular on CCTV systems](https://privacy.gov.ph/wp-content/uploads/2024/08/NPC-Circular-No.-2024-02-CCTV-Systems.pdf) and its [official announcement](https://privacy.gov.ph/npc-issues-circular-on-cctv-systems/) with the institution's data protection officer. Confirm applicable scope, lawful basis, notice, proportionality, access, retention, disposal and research exceptions **before** capture. Do not assume a project is exempt because it is academic. This note is not a legal determination.

Prefer already authorized, suitably licensed clips or anonymous manual event logs. Minimize field of view, mask unnecessary areas and disable audio. Avoid faces, plates, persistent identity, cross-camera linking and public raw uploads. Keep any approved raw annotations and clips in restricted local storage under a deletion schedule. Remove wall-clock times and locations from shareable data. Even anonymous-looking rare event sequences can be linkable. A scorer that consumes only event times does not render the original processing anonymous. Never feed private material to an external teacher by default.

## Collection, reference and split

1. Define the counted zone and an oriented finite gate in image coordinates. Draw a movement map for each approved view before labeling. For turning paths define entry and exit zones; an event belongs to one declared movement. Distinguish cars, motorcycles, buses and trucks only if consistently identifiable. Write down edge cases for tricycles, occlusion, vehicles straddling the boundary, reversals, wrong-way traffic, stopped queues and class uncertainty. The example's two classes are not a proposed taxonomy.
2. Use presentation timestamps, not a constant frame rate inferred from frame indices. For a line, choose a stable anchor such as the bottom midpoint of a detection box. Define a crossing as movement from one stable side to the other through the finite gate; require a small spatial dead zone so jitter is not a second crossing. Define rearming, continuity, re-entry and how much missing video invalidates a window. Use transient track state only. A vehicle starting on the line is not evidence that a crossing happened. Do not use an infinite line or a single-frame occupancy count.
3. Two independent human reviewers mark timestamps, class and movement on a stratified overlap without model outputs. First score reviewer agreement with the same one-to-one rule. Adjudicate conflicts, document uncertain periods and freeze the reference. Choose the time tolerance using pilot timestamp accuracy, alignment and reviewer spread. Publish a predeclared sensitivity analysis separately. Never treat the teacher's proposed boxes as independent ground truth. Class labels and boxes for training serve a different purpose than event labels for evaluation.
4. Assign an anonymous acquisition block to a site/session **before** creating windows or augmentations. Keep neighboring clips, frames, synthetic changes, track fragments and teacher pseudo-labels in the same partition. Leave a guard interval between adjoining temporal splits; never cut one crossing into both. Assign distinct training, development, calibration and final blocks. Train and tune on the first two only. If collecting multiple clips of the same continuous session, preserve their shared origin and avoid overlap. Freeze a time-ordered, independently labeled test block. Do not cherry-pick successful windows.
5. Mark missing reference or system coverage explicitly. Use continuous held-out clips containing multiple analysis windows to reduce clip-edge artifacts. Carry tracker context from a permitted warm-up period excluded from scoring; do not duplicate warm-up frames in scored windows. Do not break a sequence at an event. Predefine how to mark a partially unobserved period as unscorable before evaluating. Include complete empty windows as true negatives for count error. Log unexpected resets, coverage and resource usage.

## Controlled comparisons

| Arm | Change | Keep fixed |
|---|---|---|
| Baseline | Existing counter if present; also a simple light detector trained on verified boxes only | Same test blocks, class mapping, hardware and output contract |
| Teacher | Stronger permitted detector for box/class supervision; report its own counting errors | Identical tracker and gate for attribution; training footage only for student targets |
| Student control | Same small architecture and data, no teacher; include a regularization or smoothing control if applicable | Seeds, training steps, resolution, optimizer and augmentations |
| Distilled student | Add class or aligned region loss on training data; record the exact weights and temperature | Same annotation and compute budget where possible; report extra teacher cost |
| Optional second experiment | Change tracker or gate rule **alone**, not jointly with the detector | Freeze the detector and reuse identical per-frame detections |

For aligned classes and detections, a *candidate* objective is

\[
\mathcal L=\mathcal L_{\rm supervised}+\lambda_c T^2 D_{\rm KL}(q_T\Vert p_T)+\lambda_f\mathcal L_{\rm foreground}+\lambda_b\mathcal L_{\rm box}.
\]

This is an experimental design, not an implemented training loss for VIBE. A detector has localization, background and assignment structure absent in Lia's three text tasks. Define object matching, foreground weighting, normalization and handling of unmatched regions in advance. Do not apply KL to boxes or unaligned outputs. If the teacher only returns boxes and class IDs, use reviewed pseudo-labels and describe them as such. Keep trusted human labels primary. Check the teacher's missed motorcycles, occluded vehicles and night conditions. If the detector is already good but tracks fragment, a tracking experiment may improve counting more than distillation.

Measure the full pipeline on the target device: median and 95th percentile end-to-end latency, achieved frame rate at the input cadence, dropped frames, memory and, if measured with an identified instrument, power. Specify warm-up, run duration, hardware, runtime, quantization and thermal conditions. A model that works offline on every recorded frame may fail in real time. Compare deployment builds, not just training checkpoints.

## Scoring and what the program actually computes

For each **clip, movement and class**, sort times and allow a match only for \(|t_p-t_r|\leq\tau\). Match each event at most once. Maximize the number of matches, then minimize their summed absolute timing error. With an absolute distance and common symmetric tolerance on a line, two crossing assignments can be uncrossed without harming feasibility or increasing cost. The dynamic program chooses among skipping either next event or pairing both. It uses quadratic pair comparisons in the worst case and linear working memory in the shorter sequence. No cross-clip matching. A class or direction error produces both a false event and a missed reference.

\[
P=\frac{TP}{TP+FP},\quad R=\frac{TP}{TP+FN},\quad F_1=\frac{2TP}{2TP+FP+FN}.
\]

For the same \(K\) served, labeled windows with signed differences \(d_k=\hat c_k-c_k\),

\[
\operatorname{MAE}=\frac1K\sum_k|d_k|,\qquad \operatorname{bias}=\frac1K\sum_k d_k.
\]

Undefined denominators return JSON `null`, never an automatic perfect score. Count bins use the actual timestamps and equal half-open windows; a valid event match can fall across a bin boundary. The overall count metric pools classes and movements within each window; the movement table reveals cancellation. Positive bias means overcounting. The condition and block tables report pooled metrics within each group. This is **not** detector AP, tracker HOTA, AI City's cumulative weighted metric, or a claim of equivalence to any of them.

### Offline commands and input contract

Run with Python 3.11 or later. These commands read only local JSON supplied by the investigator. The portable snapshot contains the synthetic example inputs used below. Programs print to standard output. In another project specify the full paths to approved files instead. No camera libraries or network service are used.

```text
python -B docs/research/vehicle_events.py --self-test
python -B docs/research/vehicle_events.py --demo
python -B docs/research/vehicle_events.py --example reference
python -B docs/research/vehicle_events.py --example predictions
python -B docs/research/vehicle_events.py --score evidence/reference.json evidence/predictions.json --baseline evidence/clean.json
```

- The reference manifest fixes `schema` (`crossings-v1`), `window_ms`, `tolerance_ms`, `classes`, `movements`, `development_blocks` and `clips`. Independent of the predictions, predeclare every clip and the blocks already used for training, tuning or calibration. Hash and lock this manifest before scoring. One block represents one continuous acquisition or independent grouping unit. Each clip has `id`, `block`, `start_ms` relative to that block, positive `duration_ms` divisible by the window, `condition` and `events`. Use anonymous tags only. The program detects overlap **within the supplied block names**, not duplicated footage under other names.
- Predictions must have `schema` (`predictions-v1`) and exactly one object with `id` and `events` per scheduled clip. No free-text notes, images, absolute timestamps or persistent track identifiers. An event is an array `[milliseconds, movement, class]`; integer time is **relative to clip start**, from zero inclusive to duration exclusive. For example `[1200, "A.in", "car"]`. Provide distinct clip IDs, keep legitimate simultaneous events, and retain duplicate outputs for fair scoring. Unknown movements or classes and missing or extra clips cause an error. No extension of the class set during scoring.
- `[]` is observed with no crossings. `null` on the reference means no independent label for that clip. Its time and any predictions are accounted for separately, not scored. `null` on the prediction means outage: when a reference exists every crossing is counted as missed, but that clip is not treated as a measured zero in window MAE. Expose gaps in coverage. Split partial outages into prespecified whole windows or mark affected clips unavailable; do not replace them with empty arrays. If there is no labeled time, the tool refuses to score. A large event-pair matrix over four million cells per movement/class/clip is rejected for bounded processing.
- Exit `0` means input processing complete, **not** that a model passed. A single incomplete run prints diagnostics and exits `2`; malformed input and inadmissible pairs fail. Never compare models on different subsets. Paired mode uses a common reference and requires complete inputs. It reports candidate minus baseline: larger F1 and smaller MAE are desirable. File hashes are included. Use the command-line interface, which binds both sides to the same manifest.
- Optional `--bootstrap` with `--baseline` resamples the **same acquisition blocks** with replacement for both models, recomputing pooled F1 and window-weighted MAE each time. Seed 1927, 5,000 draws, percentile endpoints at sorted ranks 125 and 4,875. At least 20 blocks are required by this exploratory implementation, not guaranteed sufficient. Any undefined draw suppresses that interval. It assumes independent representative blocks and does not make repeated adjacent clips independent. It covers test-block variation, not all training, labeling or site uncertainty. Report sensitivity across seeds separately.

### Checks actually performed

The standalone self-test compared 500 small deterministic cases to exhaustive one-to-one assignment, including ties and repeated times. It also checked a counterexample to nearest-first matching, bin edges, unknown reference, outage, duplicates, invalid labels, missing/extra/overlapping clips, leaked development blocks, malformed times, paired deltas and identical-system resampling. The example CLI, paired comparison, incomplete input and refusal to compare an outage were exercised separately. No score here is evidence about an actual camera.

### Read before choosing a detector or a metric

1. [AI City Challenge 2020](https://www.aicitychallenge.org/2020-data-and-evaluation/) and [2021 data and evaluation](https://www.aicitychallenge.org/2021-data-and-evaluation/) define movement-specific vehicle counting with a different cumulative count metric. [Lu et al., Robust and Online Vehicle Counting at Crowded Intersections](https://openaccess.thecvf.com/content/CVPR2021W/AICity/papers/Lu_Robust_and_Online_Vehicle_Counting_at_Crowded_Intersections_CVPRW_2021_paper.pdf) is a concrete comparator for difficult traffic. Adopt the distinction between movements; the one-to-one scorer here is a project proposal.
2. [Bharadhwaj et al., Detecting Vehicles on the Edge](https://openaccess.thecvf.com/content/CVPR2022W/AICity/papers/Bharadhwaj_Detecting_Vehicles_on_the_Edge_Knowledge_Distillation_To_Improve_Performance_CVPRW_2022_paper.pdf) motivates a heterogeneous-traffic detector comparison. [Yang et al., Focal and Global Knowledge Distillation for Detectors](https://openaccess.thecvf.com/content/CVPR2022/html/Yang_Focal_and_Global_Knowledge_Distillation_for_Detectors_CVPR_2022_paper.html) distinguishes foreground and background supervision. [Wang et al., KD-DETR](https://openaccess.thecvf.com/content/CVPR2024/html/Wang_KD-DETR_Knowledge_Distillation_for_Detection_Transformer_with_Consistent_Distillation_Points_CVPR_2024_paper.html) matters specifically for consistent matching in detection transformers. These architectures are options, not assumed project dependencies.
3. [Zhang et al., ByteTrack](https://arxiv.org/abs/2110.06864) motivates a separate association control for lower-scoring detections. [Luiten et al., HOTA](https://doi.org/10.1007/s11263-020-01375-2) measures detection and association if appropriate annotated tracks exist. Neither verifies the final crossing ledger. A [recent combined ground/aerial KD system](https://doi.org/10.3390/rs18050842) is a related-work lead, not a source of local accuracy estimates.
4. [Roberts et al., structured cross-validation](https://doi.org/10.1111/ecog.02881), [MacKinnon, Nielsen and Webb on cluster-robust inference](https://arxiv.org/abs/2205.03285) and [Saravanan et al. on hierarchical resampling](https://pmc.ncbi.nlm.nih.gov/articles/PMC7906290/) motivate respecting dependence. Their fields, algorithms and assumptions differ. The paired percentile method above is a local exploratory choice, not an official traffic benchmark.

**First pilot deliverable:** a signed protocol, movement diagram, blank annotation template, split manifest, approved processing plan and independent sample of anonymous timestamps. Validate both human agreement and the scorer before claiming that training helped.
