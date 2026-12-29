# Liyab IDE verification

A release check should answer three different questions. Did the app work? Did the firmware
build for the selected chip? Did it run on that physical board? A green result for one is not
a green result for another. The full local run covers the first two. It never uploads.

## Run it

On Windows, double-click `Verify Liyab.cmd` in the repository. Leave it running. It prints
the path to a local HTML report. The report refreshes every 20 seconds while the run is
active; the last update time is a saved observation, not a heartbeat. A full run may take
many hours. From the project directory, these commands also work in PowerShell:

```powershell
python tools/verify.py --profile quick
python tools/verify.py --profile desktop
python tools/verify.py --profile full
python tools/verify.py --status
python tools/verify.py --pause latest
python tools/verify.py --resume latest
python tools/verify.py --release-check latest
```

| Profile | Checks | When to use it |
|---|---|---|
| Quick | Verifier fixtures, kit tests, workspace release build and tests, generated sketches and timing checks, course and manifest inventory, bank and transcripts, Ask and Debug | After an edit. No windows. |
| Desktop | Quick, then all 31 scenarios at four sizes | After UI, lesson, animation or editor changes. Run on an otherwise idle Windows desktop. |
| Full | Desktop, then every supported board, library, recipe, example, lesson program and board-cache switch | Before handing out a release. Run overnight if necessary. |

**Requirements.** Python 3.11 or newer, Cargo, the toolchains and cached crates for the targets
being checked, Windows desktop support, the local voice bank and Lia's sentence encoder. The runner
uses Python's standard library, not an API key or a cloud testing service. It sets Cargo offline,
uses `--frozen` for the workspace and the standalone kit, and does not install missing tools. The
bank is deliberately not in Git. See the voice section in the README to prepare it. A checkout
without it can run the original `tools/check.ps1` developer checks but cannot pass a voiced release.
Her two networks (`assets/lia-sense.bin`, 45 MB, and since Round 21 `assets/lia-check.bin`, 23 MB) are
not in Git either: `python tools/make_sense.py` downloads their pinned sources, adds the steps of their
teaching, which are in Git, and writes them. Liyab builds without them, but Lia then answers without
her gate of meaning or without reading a note with the question, and no profile passes such a program
(see Round 16 below). The desktop may
enumerate available port names; no hardware-test permissions are inherited. Do not run another test
suite against the same scratch compiler cache at the same time.

**Lock files first.** Firmware is built from the versions in `crates/liyab-core/locks`, offline.
Before anything else, a desktop or full run checks them with `tools/check_locks.py`: every version
must be in the Cargo cache, and every dependency in them must be a version its own crate accepts
(read from the crate's downloaded `Cargo.toml`). Either fault stops the run in seconds, with the
crates named. After the lock files change, run `python tools/check_locks.py --fetch` once with the
internet, then the verifier. A refused dependency is fixed in the lock files, with `HELD` in
`crates/liyab-core/src/locks.rs` and `liyab-check seed-locks`, never by fetching. On 19 December
2026 both faults cost a run: 12 versions were not downloaded, and two dependencies (an OLED with a
BME280 on the ESP boards, the same with the RP2040) could not be resolved at all.

The project puts application data in `scratch/home`, separate from the student's sketchbook.
Each window scenario gets a new working directory. It receives `--aside`, `--size` and a
reviewed script, with no audio output and no permission to open a file picker or a device.
Tests are sequential. The launcher returns 0 for a complete pass, 1 for failure or changed
inputs, 2 for a requested pause. `--status` only reads a saved result, not a pass signal. To run the verifier's
failure fixtures alone without starting Liyab, use `python tools/test_verify.py -v`.

## Engineering pass versus v0.1.0 release

The report always shows the owner's **v0.1.0 hold**. `--profile` measures engineering
regressions. It requires the original 60 answers, 112 dialogues and all 210 new
numerical and context checks, all 404 prior routes (including the old case 31),
all 40 ADC boundary decisions and both halves of each pair. The 51 Round 8
questions may have no misses outside the three at first exposure (3, 24, 37)
and no losses against the prior fit. Since Round 9 all 51 match. Round 9 adds,
for engineering: all 72 ADC stress prompts and 96 paired controls from Round 8,
72 indirect wording traps, 17 answer guards, no new miss among the 20 topic
specifications beyond the known case 14, and a grade by reading for every one of
the 104 field answers, bound to that exact answer ([who graded](research/README.md#who-graded-by-hand)). Round 10 adds, for engineering:
all 12 Round 10 topic specifications, 17 more answer guards, and a reading grade for
every one of the 129 Round 10 field answers, bound to that exact answer, with its
key grade recomputed from the key written before any answer. Round 11 adds, for engineering:
17 more answer guards and a reading grade for every one of the 140 Round 11 field answers,
bound to that exact answer, that must follow from its five rubric flags. Round 12 adds, for
engineering: 21 more answer guards and a rubric reading grade for every one of the 127 Round 12
field answers, with changed Round 11 answers graded again in their own file. Round 13 adds, for
engineering: 20 more answer guards and a rubric reading grade for every one of the 128 Round 13
field answers. Round 16 adds, for engineering: Lia's gate of meaning at work with the pinned
encoder, and a grade for every earlier field answer that the gate changed. Round 21 adds the judge that
reads a note with the question. Round 22 adds the 600 commonest questions, of which none may be lost and
560 are answered at once (`tools/lia_common.py`), and some 170 sums with drawn values, worked out by a
second program that shares no line with hers (`tools/lia_formulas.py`). Round 24 adds her small programs
without parts, 153 of them: each is compiled for this computer and run, and what it prints has to be what
its file says (`tools/lia_pieces.py`). It also adds 300 questions about Liyab itself, and Round 25 adds 576
second questions, each behind the first one it goes on from: of these 1,476 none may be lost, and 240 and 546
of the two are answered at once. A best guess counts as a question back, unless the note it shows is right.
The strict check requires **all 495 routing decisions and 382 response contracts**,
all 20 Round 9 and 12 Round 10 topic specifications, **no field answer graded
off-target or misleading** in any of the five field sets, and agreement of the key and
reading grades of at least kappa 0.60 in Rounds 10 to 13, plus the separate user-facing and
arithmetic evidence described below.
A correct clarification does not erase an incorrect classification.
Neither an engineering pass nor the workspace version is release approval.

Run `python tools/verify.py --release-check latest` after a full run. Substitute the
run ID for `latest` to check a particular result. This rereads the source fingerprint,
run identity, checker identity, the state of Lia's gate and the hash of her encoder, graded
answers, routing decisions, saved desktop executable,
script and capture hashes, frame measurements, catalog, compiler logs and recorded ELF
sizes. It checks the receipts of the original run, not the hardware or fresh program
binaries. Reports are local evidence, not cryptographic attestations. Do not change them.

| Release check exit | Meaning |
|---|---|
| 1 | No complete current full run or inconsistent evidence. Do not release. |
| 3 | Engineering passed, but at least one finite criterion failed. Even a previously known routing error blocks release. |
| 4 | All finite criteria met. The owner's hold remains. Finite evidence cannot establish correctness for all future questions. |

There is no success exit for this release check, no override and no publishing action.
The check is an explicit decision aid, not a restriction on unrelated manual tools.

## Clearing build caches safely

An ignored folder is not necessarily disposable. `scratch` may hold another checkout,
recordings, test evidence or a backup. `target` may hold a runnable preview. Do not use
an unrestricted `git clean -xfd`, delete either directory wholesale or run a blanket
`cargo clean` here. Start with `git worktree list` and `git status --short --branch`.

When no build is using a profile, its Cargo-generated `incremental`, `.fingerprint`,
`build` and `deps` subdirectories can be regenerated. Check the Cargo cache tag, paths
and contents first. Skip links, unknown entries, active profiles and the verification
cache. Keep the top-level executables, kit sources, both lockfiles, voice bank, local
sketches and past reports. The next build of a cleared profile may take longer.
The kit has its own build directory when tested directly inside its workspace.

## What gets checked

| Area | Parameters and evidence | Decision |
|---|---|---|
| Build integrity | Toolchain, frozen lockfiles, eligible test counts, ignored tests, exit code, warnings, hashes of both release executables | A missing suite, compilation failure, unexpected warning or test failure blocks the run. |
| Lock files of the boards (desktop and full, before anything else) | Every version of `crates/liyab-core/locks` in the Cargo cache; every dependency in them accepted by its crate's own `Cargo.toml` (1,098 on 19 December 2026) | One missing version or one refused dependency stops the run at once, with the crates named. `tools/check_locks.py --fetch` fills the cache; a refusal is fixed in the lock files (`HELD`). |
| Test harness | Negative fixtures for empty runs, duplicates, damaged captures, invalid firmware, wrong diagnostic, stale evidence and unsafe commands | Test the tests before relying on them. No result can be inferred from silence. |
| Catalog | Actual board IDs, target triples, toolchain channels, declared compatibility, program IDs, kit dependency selection, TOML and Rust syntax | Use the compiled catalog. Planned profiles remain informational. Missing sample families or uncovered deliberate errors block the run. |
| Lessons | Lesson, step and quiz counts, correct choice index, distinct options, explanation, source binding, focus ranges, explicit marked words, action names and program coverage | Compare disk content and compiled content. Report focused and marked steps separately; a lit line is not proof a learner knows where to look. |
| Generated references | Library guide, course list and spoken answers | Regenerate in memory. Never silently repair a stale reference during its test. |
| Editor | Typing, comments, search and replace, indentation, undo, rename, multiselection, completion, mistyped API names, zoom, fit, resizing, peek, go to and back | Check exact editor text, actions and selected rows. Review small-window clipping separately. |
| File safety | New skeleton, open, save, save as, extension handling, recent files, invalid names, duplicate, archive/delete, canceled save, discard and keep | Use scratch files. A real Windows dialog, permissions and external-file conflict still require a separate pass. |
| Learning debugger | Breakpoints, step, over, out, run to line, variables, loops, supported expressions, rejected operations, microsecond timing and base displays | The calculator lesson must print `750 us` followed by `42 2A 101010 52` twice on every buildable profile. That is simulated time. |
| Lia answers | Topic and recipe tests, sources, fallback, selected code, context, spelling, library names, Ask insertion and undo | Run the Rust tutor tests, 24 topic probes, 185 familiar, 93 round 6, 64 paired, 62 earlier audit, 40 ADC boundary and 51 new routing probes, 60 answer, 112 dialogue and 210 numeric/context checks. Keep raw model scores separate from the final answers. |
| Lia's gate of meaning, and her judge | `liyab-check gate`: switched on, at work, the name of the encoder and of the judge against the pinned weights in `tools/verify.py` with the steps in `crates/liyab-core/training`, the judge's word weighed, and more than zero declared questions. A core test compares `answers/declared.bin` with the notes and `answers/asked.tsv`. | Checked before any answer is asked for. A program built without `assets/lia-sense.bin` answers as before Round 16, and one without `assets/lia-check.bin` as in Round 20, and each says so only in `liyab --version`: the verifier stops, and `packaging/make-msix.ps1` refuses to package it. |
| Generated Rust | Check the current checker and all three training hashes. Compile 82 examples, including ten revisions, and 81 starter bodies against the host kit. Run eleven bounded schedules and 62 workshop models. | Do not accept missing, duplicated or stale summaries. The socket adapter is the one deliberately incomplete example. A host check is not a chip link. |
| Follow-up conversations | Report, sampling, mean size, debounce, LED rate and direction of both thresholds. Compare unrequested settings and reject ambiguous edits. | No code on an invalid revision. Preserve the last valid settings for the next attempt. New sketch and Start fresh must leave unrelated source alone. |
| Voice | Caption keys and text, lengths, offset continuity, Ogg data and offline decode, cached speech review by recording hash, name clip, silence, cutoffs, pause and resampling | Each clip is over 0.35 s and under 45 s at 24 kHz. Stored recognizer agreement must meet the project's 0.86 rule or have a recording-specific exception. No fresh microphone test or playback. |
| Artwork, intro and outro | Pose transitions, full-frame decode, animation timing, scene audio envelopes, skip, closing, studio and window controls | Require valid render files. A multi-frame sequence cannot be entirely frozen. Still review motion and legibility by eye. |
| Windows | 1280x720, 1366x705, 1100x620 and 960x540 at the scripted scale | Exactly one fresh run per script and size. Exit must be 0. Every expected screenshot must exist, match the dimensions and pass PNG, checksum, decompression and non-flat-image checks. This is not a pixel-perfect screenshot comparison. |
| Performance | Short sample and a sketch at least ten times longer. Record lines, drawing time, whole frame mean and number of frames. | At least 60 frames per measured sample. Local 60 Hz target: whole-frame mean no higher than 16.67 ms. Recheck failures without competing workloads. Does not certify tail latency or monitor refresh. |
| Contrast | Solid text, dim text and ember on three common backgrounds, plus the action button in the Rust theme tests | Primary pairs must reach 4.5:1. Report subdued text pairs below 4.5:1 for review. Real alpha blending, syntax highlighting, focus and icon boundaries need human checking. |
| Serial and output | Simulated incoming data, plot, disconnect and port selection logic, build diagnostics and separation of successive builds | The test harness withholds device access. A USB connection or a successful transfer is not inferred from a simulated stream. |
| Firmware | Normal release path per board, every compatible example and lesson, library shelf, third-party samples where applicable, recipe collection and supported compiler diagnostics | Match actual IDs to the catalog. No unexpected warning, missing result, duplicate or unreviewed failure. Require the timer warning and its clean pair. Verify architecture and loadable bytes on each successful ELF. |
| Board isolation | RP2040-Zero vs Pico, ESP32-C3 Super Mini vs C3 DevKitM, alternating four times per pair | The same sketch must contain its own board name and not its sibling's name. This catches a shared-target-cache regression. |
| Transfer formats | Unit tests for UF2 pages and drive detection using test files, flat images, flash limits, target mismatches, placeholders and error explanations | Do not run the live uploader or open a programming port. Real boards need the separate checks below. |

### Lia: judge the answer and the route separately

Each profile runs the [offline study](../tools/lia_study.py) and the
[round 6 and 7 replay](../tools/lia_reliability.py) plus the [round 8 checks](../tools/lia_numeric.py).
The current `lia.json` is schema 10. It contains the checker's exported features and
decisions, eight routing suites, trial model decisions, 60 original answer checks,
112 dialogue checks, 210 numeric/context records, 51 post-exposure replies, the
Round 9 records (72 stress, 96 control, 72 trap and 17 guard replies and 104 field answers),
the Round 10 records (17 guard replies and 129 field answers), the Round 11 records
(17 guard replies and 140 field answers), the Round 12 records (21 guard replies and 127
field answers) and the Round 13 records (20 guard replies and 128 field answers), with the
hash of every pinned set, including the regrades of Rounds 9 to 13, and since Round 16 the
state of the gate of meaning (`gate`: switched on, at work, the hash of the encoder and the
number of declared questions). The verifier regrades the replies and refits the
comparison on the saved features for the final release check. Trial students are not
installed. The prompts are project fixtures, not the learner's conversations.

- Preserve the [185 familiar cases](../crates/liyab-core/evaluation/routing.tsv) and
  the [previous 93](../crates/liyab-core/evaluation/round6.tsv), the [development
  pairs](../crates/liyab-core/evaluation/round7.tsv) and the [post-freeze
  set](../crates/liyab-core/evaluation/round7-audit.tsv) separately. Pin the prompts,
  label balance, old training prefix and minimum expanded training counts. Require
  exact replay of the previous control's misses. A new **wrong** case blocks engineering
  even when the total improves. A remaining wrong case blocks release. See the
  [first-pass record and limitations](research/15-lia-clarification-and-reliability.md).
- Require the right 36 original answers and 24 stops, plus 36 answers and 76 stops
  in the dialogue suite. Reject missing evidence, missing context, a draft at a stop,
  wrong click text, unnecessary refusal, or silent changes to another timer. Count a
  new case only after specifying its required outcome, not by copying the current reply.
- Check all 167 complete proposed bodies against the host kit with warnings denied.
  These are 31 original, 34 dialogue and 102 new numeric/context proposals. The
  count is per contract, not deduplicated source or target-chip compilations.
  The separate program harness checks behavior with simulated inputs. In `30-coach`
  exercise an actual Report click and a time-only answer. Verify the saved proposal and
  editor remain distinct. A pass does not mean every line of free text was judged.
- Record errors and admitted counts for the four diagnostic score gaps. A gap is not
  a probability or a release criterion. The sample-size calculator is for planning a
  future independent audit, not for interpreting the regression cases as random draws.
- For [round 5](research/14-lia-distillation-and-correctness.md) run the original research
  appendix without options. For the training-only word-fragment experiment run
  `python -B docs/research/14-teacher-filter.py --round6` after verification. These
  standalone research reruns do not change the application or approve release.
- For [round 7](research/16-lia-training-and-transfer.md), track paired losses and
  newly correct routes against the earlier fit. The 735 training examples and the
  post-freeze set serve different purposes. Run the [four-way trial](research/distill_study.py)
  with training-only features; it is a separate research experiment, not part of the
  app fingerprint. The [research handbook](research/README.md) explains the handoff,
  statistical assumptions, and why synthetic tests cannot guarantee all future answers.

### Round 16: the gate of meaning

- Since Round 16 a note that Lia finds by the words of a question is said only when the question
  comes within 0.82 (`STANDS` in `tutor.rs`) of a question that note declares and is of the same
  kind. Otherwise she says that she has no note on that yet and offers the note first among the
  buttons ([study 26](research/26-lia-two-signals.md)). That works only in a program that carries
  her encoder. `liyab-check gate` prints four things as JSON: `switched_on` (`ANSWER_GATE`),
  `at_work` (the encoder is in the program), `encoder` (the SHA-256 of its weights) and `declared`
  (the number of declared questions, 4,491 in Round 16). The verifier requires the first
  two, the hash pinned as `SENSE_WEIGHTS` in `tools/verify.py` and at least one declared question
  before it asks for any answer. `--release-check` requires the same record in `lia.json`.
- Why the check exists: Liyab builds without `assets/lia-sense.bin`, and such a program answers as
  in Round 13. Each of its field answers still has its first grade in the grade files, so the
  older checks of the assistant stage cannot tell it from a program with the gate, and nothing on
  the screen would say so. `liyab --version` now says when the encoder is missing, and
  `packaging/make-msix.ps1` refuses to package that program.
- The declared questions are those written in the notes and the lines of
  [asked.tsv](../crates/liyab-core/answers/asked.tsv): a question a note has been found to answer,
  whose note it is and where the question is from (a test, a guard, a contract, or a field set
  with the link, author and licence of the person who posted it). `liyab-check declared` writes
  their numbers to `answers/declared.bin`, and a core test fails when that file is older than the
  notes or `asked.tsv`. Both files and the encoder are in the source fingerprint.
- The gate changed 96 of the 628 field answers of Rounds 9 to 13, 95 of them into stops. Each is
  graded again in the regrade file of its round;
  [round13-field-regrades.tsv](../crates/liyab-core/evaluation/round13-field-regrades.tsv) is new.
  As before, the scorer picks the grade whose fingerprint matches the answer, and an answer without
  a grade fails the run. Graded off-target or misleading now: 1, 1, 4, 1 and 0 (10, 13, 21, 18 and
  19 before), so the finite criteria are still unmet. These 628 questions are regression data: 49
  of the 81 that are still answered helpfully are declared by their notes.
- The fresh evidence of the round is a sealed run of 7,371 questions, made once. It is not part of
  a verification. Its record is [the ledger](research/round16/ledger.json), which holds the
  SHA-256 of the guide, its three addenda, every file of replies and both programs.
  For a study, `liyab-check ask-each FILE --fits` also writes what the router found by the words
  of each question, and `liyab-check sense QUESTION` how near it comes to what each note declares.

### Round 18: what she says of the open sketch, and questions an assistant wrote

- What Lia says of the open sketch and board (the pin of the light, the timing, a walk through the sketch,
  "Press Verify first") is given by the rule of the notes since Round 18: the question comes within 0.82 of a
  way of asking for it and tells of no fault that way does not tell of. A core test,
  `round18_what_she_says_of_the_open_sketch_must_be_meant_and_a_recipe_is_no_why`, holds both sides: "Explain my
  sketch" and "Why is the LED inverted?" are answered by looking, and "What destroys a LED in the reverse
  direction?" is not. The window scripts `08-studio`, `18-ask` and `27-ask-lines` ask the first two.
- `answers/asked.tsv` may now hold a question for a look at what is open (`open/led`, `open/speed`,
  `open/trace`) and a question another assistant wrote (`written round17`), which has no link and no author. The
  core test of that file knows both. 4,645 questions are declared on 20 December 2026.
- Neither round's measurement is part of a verification. Their records are the ledgers of
  [Round 17](research/round17/ledger.json) and [Round 18](research/round18/ledger.json). No earlier field
  answer changed with Round 18, so no regrade file did.

### Round 19: a way that only finds, and a note that answers in another's place

- Since Round 19 a note in `answers/*.toml` may have a field `find` beside `ask`. The router reads both the same
  way. Only the ways under `ask` are among the questions the note declares (`declared_texts` in `tutor.rs`), so
  a question that means a way under `find` is offered the note as a button and is not told it. 71 ways in 41
  notes are such: "sd card" finds the note on SPI, which says only that SD cards use that bus
  ([study 29](research/29-lia-notes-that-say.md)).
- When the note the words found first does not stand by the gate of meaning, another note the router found may
  answer in its place: one that passes the router's bars, speaks of what is asked and stands. Both signals still
  agree on every note she says. A core test,
  `round19_a_note_claims_what_it_says_and_other_replies_keep_to_what_is_asked`, holds this, the ways that only
  find, and what else the round changed: an error code is explained when the words round it are a student's or
  the compiler's, a crate's card gives way to a note that stands, and a word of the libraries answers only what
  is asked of the word.
- A word of a note's id is a thing she knows by name when few notes speak of it, and a note then answers a
  question that names the thing only if the note speaks of it. A second core test,
  `round19_the_name_of_a_new_note_makes_no_common_word_a_thing`, holds that 33 common words are no such things,
  among them "startup", "full", "target" and "memory". Sixteen new notes were renamed for it before the freeze.
- `answers/asked.tsv` may now hold a line that ends in `read round19` (a question of Round 17 or 18 that the
  developer read beside the note and found answered, on one reading that was not blind) or in
  `regraded round19`. 161 lines are of the first kind and one of the second. 5,351 questions are declared on 21
  December 2026.
- 17 of the 628 field answers of Rounds 9 to 13 changed with this round. Each is graded again in the regrade
  file of its round, under a comment that begins "Round 19". The numbers pinned for those files were brought up
  to date: `REGRADES_SHA` in `tools/lia_round9.py` to `tools/lia_round13.py`, and two counts in
  `tools/test_verify.py`. Graded off-target or misleading: 1, 1, 4, 1 and 0, as before.
- The measurement of the round, 2,528 questions an assistant wrote, is not part of a verification. Its record is
  [the ledger](research/round19/ledger.json).

### Round 27: lines that run, and the same question behind another one

- **The lines of the words of Rust run on this computer** (`tools/run_words.py`, `words.log`). The matrix of the boards shows
  that they build. This shows that a comment which promises a value says what is printed.
- **201 questions are asked twice** (`tools/behind_another.py`, `behind-another.log`): alone, and behind another one that has
  nothing to do with them. Each says all of it itself, so its two answers have to be the same, and nobody needs to know which
  answer is right to see that they are not. At most six may differ, and each that does is printed. Read both when one does:
  "is 5V enough", after a word on a display, is rightly asked of the display.

### Rounds 20 and 21: a third reply, a second reader, and one program for all questions

- **She has three replies since Round 20:** she says a note, asks which of up to three is meant, or stops. A guard of
  Rounds 9 to 13 that wants a note is kept when she says it, and also when it is among the three at most that she offers. The
  report counts those as `offered`. In the field sets a choice, a stop and a lesson that is named are graded `stop`, because nothing is
  claimed with them. A note that is said is read and graded, as before.
- **What decides** is `training/decide.json` (the net over 35 signs, with its bars) and since Round 21 `training/judge.json` (the line that
  weighs the word of the judge, with the bars that count then). `judge.json` names the judge it was fitted for. With another judge, or
  none, the net decides alone. The gate check above refuses such a program.
- **Files that are worked out from others**, each held by a core test that says which command is due:

  | When this changes | run |
  |---|---|
  | a note, `answers/asked.tsv`, `training/intents.tsv` | `liyab-check declared crates\liyab-core\answers\declared.bin` |
  | a title or what a note says, `training/taught.tsv` | `liyab-check taught crates\liyab-core\answers\taught.bin` |
  | what a lesson step says | `liyab-check steps crates\liyab-core\answers\in-lessons.bin` |
  | one of the two `.delta` files | `python tools/make_sense.py`, and all three commands above for the encoder |

- **One program answers all of it.** `liyab-check talk` answers a line of JSON with a line. The verifier asks some nine hundred questions
  that way. A program that starts anew for each reads both networks and the bank every time, and took more than an hour. Twelve
  of the answers are then asked once more of a fresh program each and have to be the same (`Talk.agrees` in `tools/verify.py`).
- **The sealed sets are not part of a verification.** They were asked once each, and are open now. How they were judged, and what came
  out, is in [study 31](research/31-lia-weighs-the-signs.md) and [study 32](research/32-what-people-ask.md).

### Rounds 14 and 15: the encoder, and a checker that was not adopted

- Round 14 added the sentence encoder in Rust (`crates/liyab-core/src/sense.rs`), the declared
  questions and `liyab-check sense`, `ask-each` and `declared`
  ([study 24](research/24-lia-declared-points.md)). A core test,
  `sense::tests::the_encoder_reads_as_the_reference_does`, compares it with reference numbers.
  The gate stayed off in Rounds 14 and 15, so a verification of those rounds required that Lia
  answer exactly as in Round 13.
- Round 15 trained a note checker and did not adopt it
  ([study 25](research/25-lia-note-checker.md)). None shipped until Round 21 brought a judge that was taught
  on many more pairs (above). `liyab-check check-each` runs any of them for a study.
- `tools/raise-tests.ps1` raises the priority of every program the verifier starts, and its own.
  Use it on a PC where other programs run above normal priority; it leaves those alone. Three
  quick runs of Rounds 14 and 15 failed on timing alone before it took its present form (see
  [the test record](TESTS.md)).

### Round 13: named things and notes for the aspect asked

- [Round 13 contracts](../tools/lia_round13.py) add 20 answer guards, each beside the case that
  must keep working: a note or a lesson step answers only when it speaks of at least one thing
  the question names; the eight notes written for aspects that earlier field questions asked,
  each asked in words of its own; the subject words of the notes on LED strips, negative voltages,
  motors and several SPI parts; and a comparison that the note on flash wear does not answer.
  They are developer specifications, written with the changes.
- The [field set](../crates/liyab-core/evaluation/round13-field.tsv) is the pre-registered labels
  file byte for byte: 128 titles in two strata (the phrases of Round 12 again, and phrases on
  parts no round had searched), 91 of them sealed until the candidate was frozen. Grades in
  [round13-field-grades.tsv](../crates/liyab-core/evaluation/round13-field-grades.tsv) follow from
  their rubric flags, as in Rounds 11 and 12. Kappa below 0.60 blocks release. See
  [study 23](research/23-lia-named-things.md).

### Round 12: answer types and figures with sources

- [Round 12 contracts](../tools/lia_round12.py) add 21 answer guards, one for each Round 12
  mechanism beside the case that must keep working: a number asked for and answered by a note or a
  figure of that kind, and refused by a note with none; the figure of the chip in front of the
  student, of a chip the question names, and none of another chip for a board Liyab does not build
  for; VS Code as a name; a comparison and two things at once; the subject words of the notes on
  scaling, restarts and random numbers; and a recipe kept from a question that tells of a fault. A
  guard may now require text in the figure shown (`also_has`) or forbid it (`also_lacks`).
- The [field set](../crates/liyab-core/evaluation/round12-field.tsv) is the pre-registered labels
  file byte for byte: 127 titles with a stricter answer key, a stratum (general or number) and the
  aspect asked. Grades in [round12-field-grades.tsv](../crates/liyab-core/evaluation/round12-field-grades.tsv)
  follow from their rubric flags, as in Round 11; the score reports each stratum and, for the sealed
  half, each aspect. Kappa below 0.60 blocks release.
- Round 11 field answers that changed are graded again in
  [round11-field-regrades.tsv](../crates/liyab-core/evaluation/round11-field-regrades.tsv), whose
  grades must also follow from their rubric flags; three more Round 9 and one more Round 10 answer
  are in their regrade files. See [study 22](research/22-lia-answer-types.md).

### Round 11: question frames and subject words

- [Round 11 contracts](../tools/lia_round11.py) add 17 answer guards, one for each Round 11
  mechanism beside the case that must keep working: a comparison answered by a note that speaks
  of both things and refused by a note on one side, two values compared that are not alarm
  limits, the subject words of six general notes (four in both directions), the stand-in rule, a confident
  topic deciding when every candidate was set aside, and a recommendation with no note. They are
  developer specifications, written after the changes. A guard may now list voices that must not
  answer (`not_voices`) or require an honest stop (`unknown`).
- The [field set](../crates/liyab-core/evaluation/round11-field.tsv) is the pre-registered labels
  file byte for byte: 140 titles with an answer key each. Every answer has a mechanical key grade,
  recomputed by the verifier, and a reading grade in
  [the grades](../crates/liyab-core/evaluation/round11-field-grades.tsv) with the SHA-256 of the
  exact answer and five rubric flags (stop, relevant question, same subject, the specific thing
  asked, correct). The verifier rejects a grade that its flags do not give, for the candidate and
  for the Round 10 baseline. Kappa below 0.60 blocks release.
- Round 10 field answers that changed are graded again in
  [round10-field-regrades.tsv](../crates/liyab-core/evaluation/round10-field-regrades.tsv), and
  four more Round 9 answers in the Round 9 regrades. Each regrade keeps the half and the baseline
  of the first grade and belongs to its own exact response; the scorer picks the grade whose
  fingerprint matches the answer. See [study 21](research/21-lia-question-frames.md).

### Round 10: answer keys written first

- [Round 10 contracts](../tools/lia_round10.py) add 17 answer guards, one for each Round 10
  mechanism beside the case that must keep working (a sketch line, a supply voltage, a joined
  hyphen, a generic word, a near tie, a request about the light), and the
  [12 topic specifications](../crates/liyab-core/evaluation/round10.tsv) in six one-factor pairs.
  Both are developer specifications, written after the changes.
- The [field set](../crates/liyab-core/evaluation/round10-field.tsv) is the pre-registered labels
  file byte for byte: 129 titles with an answer key each, written before Lia answered. Every
  answer gets a mechanical key grade (in the key, stop, outside), recomputed by the verifier,
  and a reading grade stored in [the grades](../crates/liyab-core/evaluation/round10-field-grades.tsv)
  with the SHA-256 of the exact answer, for the candidate and for the Round 9 baseline. The
  verifier reports percent agreement and Cohen's kappa; below 0.60 blocks release.
- Versioned features: a newer cue may supersede older ones (`SUPERSEDES` in `coach.rs` and in
  `tools/lia_study.py`, which must agree). The export keeps every term, so every historical
  replay is exact; the Python refit must give the Rust decision on every row.
- Reviewed label corrections live in
  [corrections.tsv](../crates/liyab-core/training/corrections.tsv), pinned by hash. The current
  fit and the export use them; historical replays use the original labels.
- Round 9 field answers that changed are graded again in
  [round9-field-regrades.tsv](../crates/liyab-core/evaluation/round9-field-regrades.tsv); each
  response keeps its own grade. See [study 20](research/20-lia-answer-keys.md).

### Round 9: questions written by other people

- [Round 9 contracts](../tools/lia_round9.py) hold four kinds of evidence apart. The 72
  Round 8 stress prompts and 96 paired controls are regenerated and pinned to the Round 8
  plan fingerprint; every answer and every stop is required. The 72 traps and 17 guards are
  developer specifications, written after inspecting failures: they test the specification,
  not generalization.
- The [20 topic specifications](../crates/liyab-core/evaluation/round9.tsv) are exported with
  the other routes. Case 14 is a known miss caused by two older cues; any other miss fails
  engineering, and case 14 still blocks release.
- New intent cues are prefixed `@9:` and exist only for the intent router. Every replay of
  rounds 6 to 8 removes them and must reproduce the earlier errors exactly. Never change an
  earlier feature in place.
- The [field set](../crates/liyab-core/evaluation/round9-field.tsv) holds 104 Stack Exchange
  titles (CC BY-SA, with author, link and licence per row), labelled under
  [the guide](research/round9-guide.md) before Lia answered. The
  [grades](../crates/liyab-core/evaluation/round9-field-grades.tsv) store a SHA-256 of the
  exact answer each grade belongs to. When an answer changes, verification fails until a
  person grades it again. The 65 sealed questions are now regression data, not fresh evidence.
- The release check recomputes the Round 9 summary from the saved replies and reports the
  remaining specification miss and the 24 field answers graded off-target or misleading.
  See [study 19](research/19-lia-field-evaluation.md) for the method and limits.

### Round 8: numerical decisions, not just an intent label

- Pin the [20 boundary pairs](../crates/liyab-core/evaluation/round8.tsv) and
  [51 later intents](../crates/liyab-core/evaluation/round8-audit.tsv). Reconstruct
  the earlier fit from the pinned 377-row intent prefix and remove only the five
  new intent cues. The timing and revision models must not see them. Reject
  duplicate lexical templates between the new probes and earlier material.
- In the 210 new cases require 102 programs, 34 explanations, 61 clarifications
  and 13 explicit unknowns. Rebuild each specification, regrade the saved reply,
  require exact conversion bodies, and count both unwarranted refusal and code at
  a stop. Check two board profiles, retries, role and dimension changes, endpoint
  overflow, signed scales, unsupported formats, keyboard input and mixed tasks.
  In `30-coach` require an ADC follow-up and a unit conversion without replacing
  the existing monitor sketch.
- Run a separate local Rust harness only for the **exact**, approved pure ADC
  functions. Compare with a wider quotient/remainder oracle in 5,407 cases.
  This is not an execution service for arbitrary generated code. Reconstruct
  the harness from saved evidence and recheck its source and log hashes on
  `--release-check`. No host exercise establishes a real transfer curve.
- Retain all three wrong topic decisions, even if the answer layer has a
  useful fallback. Check the post-exposure 51 replies separately for response
  kind, expected terms, the presence of key numbers and lack of invented drafts.
  These checks were written after inspection. Never count them as 51 more blind
  successes. A passing substring test is not a human judgment of teaching quality.
- The separate [study 18](research/18-lia-numeric-reliability.md) includes a
  [research-only audit](research/round8_probe.py) written after freezing the app.
  Rerun `python -B docs/research/round8_probe.py --collect` with its verified
  checker. Six complete indirect formulations were not answered. These failures
  are additional release debt, **outside** the 382 checks. The exploratory rewrite
  is not in the app. Move these examples to regression testing before the next fit;
  an independent, sealed evaluation remains necessary.

### Formatter synchronization

`24-edit` and `29-menu-lessons` use `wait-format` after requesting Auto format. The test
waits until the worker is done and the editor has applied pending edits. It still checks
both the actual text and the rustfmt status message. A missing tool, error or the existing
20 second application timeout does not become a pass. Do not replace this with a longer
fixed delay or accept a screenshot as evidence of an edit.

### Repeating the workbench checks

`tools/scripts/31-life.script` opens the bench, changes views, clicks the sparkle and the
sandbox lamp, then interrupts a story with sustained editing. It verifies the writing and
standing states, changes cameras, uses an Ask starter and checks the still frame in Reduce
motion. `point-lia` accepts only named targets from the last layout. A missing target is a
failure, never a click on the desktop. `view` and `story` set up repeatable pictures;
`expect scene` inspects the frame supplied to the renderer. The actual button checks use
pointer movement, press and release inside the app.

`tools/scripts/03-error.script` also checks that the first diagnostic in the broken sketch
gets the borrowing cue and the corrected sketch gets a celebration. This builds the code;
it does not upload it. The Rust tests check interruption, disabled controls, per-icon choices,
each frame of the twelve stories in all six views, the original standing actor pixels and
independent status lights. Inspect the desk, small quiz and Ask captures at the narrowest
size as well. Image integrity alone does not establish that a button can be reached or that
a transition looks good.

## How to read the results

Under `scratch/verification/<run-id>/`, open `index.html` or read `report.json`.
`models.log` records the structured coaching summary. The checker must be built first.
The quick profile does not exercise the window or link sketches for physical targets.
`inventory.json` lists actual inputs. `windows/matrix.json` lists each app scenario, its
script hash, expectations, screenshot hashes and frame samples. `firmware.json` records
compiler batches, coverage, loaded bytes, logs and checkpoints. The raw screenshots and
logs are private. A screenshot can include machine paths or device names. Do not commit
raw run folders. A report can say Running, Failed, Paused, Stale or Passed. A skipped
category is not a pass. A failed batch is counted as unaccepted, not as evidence that every
individual program in it was wrong.

The source fingerprint at the foot of the report ties a run to what it checked: the Cargo and
toolchain files, the sources and build script of every crate, the kit, the lessons, Lia's notes
and declared questions (`answers/*.toml`, `answers/*.tsv` and `answers/*.bin`), the training and
evaluation sets, the examples for boards, the verifier's own tools and scripts, the assets, the
voice bank and the encoder. A change to any of them makes an earlier run stale. Of the documents
only `docs/LIBRARIES.md` and `docs/CURRICULUM.md` are in it, because the program is compared
with them; editing another document does not call for a new run.

A review is required when a new intentionally broken lesson is added. Put the program ID,
expected diagnostic code and primary line in the reviewed `EXPECTED_ERRORS` table in the
Rust checker. The previous compiler log is evidence to inspect, not a source of automatic
approval. For example, a missing compiler or wrong toolchain cannot satisfy the expected
`E0599` on line 12. An unknown `--only` selector fails, even inside a mixed batch.

`what-a-future-is/forgot` is different: it **must build** and teach one warning. On
each supported ESP profile the checker requires exactly one `unused_must_use` for the
unpolled Embassy timer. Require the sketch's sole primary span on line 45, columns 9 to
45, the specific timer message, the future note and the matching Lia explanation. Do
not offer `let _ =` as a one-click fix. Its `main` companion must differ only by adding
`.await` and build cleanly. Both need loadable executables. A missing, additional, moved
or suppressed warning fails. These pairs run in their own early batches, not twice.
A toolchain wording or location change needs review, not a blanket exception.

If interrupted, check that the previous runner and any active compilation have stopped.
Use `--resume` with the same run ID. The runner checks the source fingerprint, repeats
host checks, revalidates a complete window matrix against the executable, script and capture
hashes, and can reuse successful firmware batches only for the same checker, inventory and
log hash. An incomplete window set is retained and rerun. Changed inputs need a new run.
A pause is cooperative: it takes effect at the next stage, window scenario or compiler batch.
The low-space guard pauses firmware verification at 4 GiB remaining. No device-job retry is involved.

**A resume reuses what was done since the build script was mended** (21 December 2026, the deep
check). Until then `crates/liyab-core/build.rs` told Cargo to watch `assets/lia-check.bin`, a file
that is not there, and Cargo takes a missing file as changed: every build linked both programs again,
each with another hash, the window matrix no longer fitted the executable, no firmware batch fitted
the checker, and both stages ran from the start. Now three builds of one source in a row compile 2,
0 and 0 crates and give the same two files. A release still runs a full verification in one piece,
and the package for the Store is made from the very file a run's window stage worked, which the run
keeps: `packaging\make-msix.ps1 -Run <run-id>` refuses any other.

## Checks never implied by an automated pass

1. **Real windows and accessibility.** At 100%, 125%, 150% and 200% system scale, start on
   different monitors, move between them, dock and undock, maximize and restore. Test keyboard
   only, Narrator, high contrast, reduced motion, focus visibility, shortcuts, clipped menus,
   labels, text selection and drag handles. Check that information is not conveyed by color alone.
   On 21 December 2026 the window was drawn at 125 %, 150 % and 175 % by a copy of the program that
   sets the scale itself (`scratch/review/dpi.ps1`), for the look: no screen set so was used.
   **This computer is set to dark, and a Windows comes set to light.** Until 22 December 2026 egui drew
   its own light menus and controls on a Windows set to light, and no run here could show it: the
   clean-PC test, in a Windows Sandbox as it comes, did. Liyab now keeps one look whatever Windows is
   set to, and a test in `theme.rs` holds it. The window on a Windows set to light is seen in the
   pictures of the clean-PC test, and was seen in the 31 scenes by a copy of the program that tells
   egui the system is light (`scratch/review/light-build.ps1`, `light-scenes.ps1`). Look at those
   pictures as closely as at a verification's.
2. **Teaching and audio.** Listen with speakers and headphones. Check the names, calculator
   digits versus electrical units, abrupt stop, replay, lesson exit and voice changes under
   load. Have a learner follow a highlighted step without assistance. Frame checks cannot
   establish that a character animation or an explanation feels right.
3. **Files and recovery.** With expendable files and explicit permission, test the native dialog,
   a read-only destination, a locked file, an externally changed file, cancellation, a fresh
   install, crash recovery, sleep/wake and a long editing session. Capture startup time, memory,
   handles and slow frames separately. Do not use a student's actual sketch as a failure fixture.
4. **Bench.** Only with permission and a designated expendable board. Confirm board identity,
   programmer, voltage, power, wiring and recovery procedure before any write. Separate
   compile, flash, boot, visible LED, serial response and calibrated sensor readings. Test
   disconnect/reconnect and recovery on that device only. Planned boards do not qualify.
5. **Networks.** Use a dedicated test network and dummy data. Check no network, normal join,
   invalid input, reconnection, loss of the peer and offline behavior in the examples that
   support them. Do not record real credentials in a script, log, screenshot or repository.

## Sources and why they matter

- [Cargo test](https://doc.rust-lang.org/cargo/commands/cargo-test.html), [Cargo build](https://doc.rust-lang.org/cargo/commands/cargo-build.html) and [Cargo check](https://doc.rust-lang.org/cargo/commands/cargo-check.html): locked, offline builds, workspace scope and why parsing or checking is not linking.
- [Cargo build cache](https://doc.rust-lang.org/cargo/reference/build-cache.html): target directory isolation and warm-cache behavior.
- [Rust compiler UI tests](https://rustc-dev-guide.rust-lang.org/tests/ui.html) and [rustc JSON output](https://doc.rust-lang.org/stable/rustc/json.html): compare a reviewed diagnostic and location, not simply a nonzero exit.
- [Microsoft accessibility testing](https://learn.microsoft.com/en-us/windows/apps/design/accessibility/accessibility-testing) and [high DPI desktop development](https://learn.microsoft.com/en-us/windows/win32/hidpi/high-dpi-desktop-application-development-on-windows): separate automation, keyboard, assistive technology and mixed-scale display checks.
- [WCAG 2.2](https://www.w3.org/TR/WCAG22/): use 1.4.3, 1.4.11, 2.4.7, 2.4.11 and 2.3.3 as design references. These are web criteria, not native-app certification. Review ordinary text at 4.5:1 and essential control boundaries at 3:1.
- [PNG specification](https://www.w3.org/TR/png-3/): signature, chunk integrity, dimensions and complete image data.
- [Rust on ESP: testing](https://docs.espressif.com/projects/rust/book/application-development/testing.html), [embedded-test](https://github.com/probe-rs/embedded-test/) and [Microsoft UF2](https://microsoft.github.io/uf2/): separate host, artifact and on-device checks.
- [ELF definitions](https://github.com/bminor/glibc/blob/master/elf/elf.h): target machine identifiers and loadable segment headers.
- [ITU-T P.85](https://www.itu.int/rec/T-REC-P.85/en): subjective speech assessment. Stored recognition comparisons are a regression check, not a listening score.

The local frame budget, sample counts, voice threshold, screenshot smoke checks and
coverage floors are project decisions, not universal requirements from these sources.
