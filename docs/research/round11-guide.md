# Round 11 labelling guide, answer keys and plan

Written 18 December 2026, about 10:25 (UTC+8), after the Round 11 field sample was collected (10:18)
and labelled with answer keys (10:22), and before Lia answered any of it or any Round 11 change was
made. The topic definitions of the [Round 9 guide](round9-guide.md) and the key and reading grades of
the [Round 10 guide](round10-guide.md) apply unchanged. Changes to this file after results are seen
must be reported with the old and the new result side by side.

## The sample

140 new titles (`round11_field.py`), no Round 9 or Round 10 question: 22 title phrases on the
parts, buses and techniques her lessons teach (pull-up, interrupt, PWM, servo, I2C, serial monitor,
deep sleep, watchdog, EEPROM, millis, debounce, potentiometer, voltage divider, MOSFET, relay,
WS2812, DHT22, average, blink, counter) and two comparison phrases (" vs ", "difference between"),
three titles on Arduino and two on Electrical Engineering per phrase, plus Stack Overflow questions
tagged Rust with embedded, ESP32 or STM32, and Arduino questions tagged ESP32. Split by SHA-256 of
`liyab-round11-field:SITE:ID`, sealed when the first 8 bytes divided by 2^64 are below 0.7:
43 development, 97 sealed. 69 titles have a key; for 71 only an honest stop is acceptable. 17 have a
primary topic inside her coaching topics.

## What Round 11 tries

Round 10 found that her remaining failures are mostly general notes that miss the specific thing a
question asks ("Latency in Websocket" gets what a WebSocket is) and words read in another sense. Word
rarity alone traded help for safety one for one. Round 11 tries two kinds of evidence that word
rarity cannot give:

1. **Question frames.** Question answering has long used the expected answer type to constrain an
   answer ([Li and Roth 2002](https://aclanthology.org/C02-1150/)). A question that compares two
   things, asks for a limit or a quantity, asks for a recommendation or the alternatives, or asks
   whether two things can be done together is answered by a note only when that note itself speaks of
   the same frame. Two values compared ("5V vs 12V") are a question, never two alarm limits.
2. **A learned abstention check.** Following selective question answering under domain shift
   ([Kamath, Jia and Liang 2020](https://aclanthology.org/2020.acl-main.503/)), a small calibrator
   (logistic regression on features of her own retrieval: best score, coverage, margin to the next
   candidate, telling words left out, frame, kind of answer, question length) is trained only on the
   graded field answers of Rounds 9 and 10, to predict whether an answer she is about to give would be
   graded off-target or misleading. Its threshold is chosen with conformal risk control
   ([Angelopoulos et al. 2024](https://arxiv.org/abs/2208.02814)) on those graded answers. It is kept
   only if, in cross-validation by field set (Round 9 development, Round 9 sealed, Round 10
   development, Round 10 sealed), it removes at least twice as many unsafe answers as helpful answers
   it withholds, and if it loses no earlier check. The exchangeability that the conformal guarantee
   assumes does not hold between searched titles and future students; the guarantee is reported as
   conditional on it.
3. **Phrasing review.** Each Round 10 phrasing is kept only if its note's own words answer it; the
   three found in Round 10 that do not (charging while running, two power sources at once, both cores)
   are removed or their notes are made to answer them.
4. **A second grading pass.** The owner asked the developer to grade. A random 60 of the 233 graded
   Round 9 and Round 10 answers (seed 11) are graded again from the question and the answer only, in
   shuffled order, without the earlier grades open. This measures the consistency of one grader over
   time (intra-rater agreement), not agreement between independent people.

## Sets, order and decision rules

- Development may use every Round 9 and Round 10 result (all regression data now), the Round 11
  development half, and the developer's own specifications.
- The sealed half (97) is run **once**, after the candidate is frozen, on the frozen candidate and on
  the Round 10 candidate (the unchanged baseline, `72eea5f80bd2...`), then graded by key and by reading.
- Primary outcome: answers graded off-target or misleading on the sealed half. Secondary: helpful
  answers, misleading answers, agreement of key and reading grades (kappa below 0.60 means the grading
  cannot support a claim). Paired changes are tested with the exact sign test; rates get exact
  Clopper-Pearson intervals.
- Keep a change only if every earlier routing case, contract, trap, guard and stop still holds, and
  every changed earlier field answer is graded again before verification.
- The sealed half is reported whatever it shows and is never fresh evidence again.
- v0.1.0 stays held by the owner, whatever the finite checks show.

Labels and keys: `scratch/round11/field/labels.tsv`, SHA-256
`bacc5648548e616c42685d781a04a4a8ad8ca70e3deb9d0e3ec0d20276c0118a`. Pool: `scratch/round11/field/pool.json`,
SHA-256 starting `80e078a5393c`.
