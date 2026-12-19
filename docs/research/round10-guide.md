# Round 10 labelling guide, answer keys and plan

Written 17 December 2026, about 22:28 (UTC+8), after the Round 10 field sample was collected (22:25)
and labelled, and before Lia answered any of it or any Round 10 change was made. The topic definitions
of the [Round 9 guide](round9-guide.md) apply unchanged. Changes to this file after results are seen
must be reported with the old and the new result side by side.

## What is new: answer keys written first

Round 9 was graded by one developer reading each answer after it was given. Round 10 adds a key
written **before** any answer: for every title, the notes (by id), part cards (`kit-...`) or lesson
steps (`lesson/...`) that would genuinely help as a first answer, or `-` when no note she has would
help and only an honest stop is acceptable.

Mechanical grade from the key, applied without reading the answer:

- **key**: the answer's recording is one of the keyed answers.
- **stop**: she says that she has no note, asks a question, or says that the board does not match.
- **outside the key**: anything else. These are the candidates for off-target and misleading.

The reading grade of Round 9 (helpful, stop, off-target, misleading) is then given separately, by
reading each answer. Agreement between the two (helpful with key, stop with stop, off-target or
misleading with outside the key) is reported as percent agreement and Cohen's kappa. Agreement
below 0.60 kappa means the grading is not reliable enough to support a claim ([McHugh 2012](https://pmc.ncbi.nlm.nih.gov/articles/PMC3900052/)).
A disagreement is shown, not resolved silently: a key that turns out too narrow stays as written.

## Label corrections (the case 37 decision)

Model evidence and the written definitions point at three burst training rows without concurrent
work. Decision, by the developer acting for the owner ("do whats best"), following the practice of
flagging, reviewing and correcting label errors openly ([Northcutt et al. 2021](https://jair.org/index.php/jair/article/view/12125)):

| Row | Original | Decision | Reason |
|---|---|---|---|
| timed LED pattern with unequal high and low phases | burst | **blink** | One timed pattern, no concurrent work: the written definition of blink |
| output a bounded train of timed flashes | burst | **blink** | A finite sequence with no concurrent work |
| repeat a blink with microsecond phases | burst | **burst, kept** | Only the timer-based builder can time microsecond phases |

The training file is never edited: the rows sit inside the pinned prefixes that replay rounds 6 to 8.
Corrections live in `crates/liyab-core/training/corrections.tsv`; the current fit applies them, every
historical replay uses the original labels, and the export carries both.

## Sets and order

1. Field sample: 129 new titles (`round10_field.py`, no Round 9 title), 40 development and 89 sealed by
   a content-blind hash. Labels and keys: `scratch/round10/field/labels.tsv`, hashed below.
2. Development may use: every Round 9 result (now regression data), the development half, and the
   developer's own specifications. The sealed half is run **once**, after the candidate is frozen, on
   the frozen candidate and on the Round 9 candidate (the unchanged baseline for this round).
3. Planned changes: the three misleading mechanisms of Round 9 (sketch line pattern, supply voltage
   as a threshold, head-term coverage), versioned features so a corrected cue can supersede an older
   one, the label corrections above, and phrasings on existing notes for in-scope questions that got
   an honest stop. No new spoken line.

## Decision rules

- Keep a change only if every earlier routing case, contract, trap, guard and stop still holds, and
  every changed Round 9 field answer is graded again before verification.
- The sealed half is reported whatever it shows and is never fresh evidence again.
- v0.1.0 stays held by the owner, whatever the finite checks show.

Labels and keys: `scratch/round10/field/labels.tsv`, SHA-256
`e2a046654dc0cc450085ba64d8e6d26322b2054a9266c235b84bc245ac56d5b3`, 129 rows (40 development, 89 sealed;
86 with a key, 43 where only a stop is acceptable). Split: SHA-256 of `liyab-round10-field:SITE:ID`,
sealed when the first 8 bytes divided by 2^64 are below 0.7.
