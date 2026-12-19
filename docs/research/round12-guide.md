# Round 12 labelling guide, answer keys and plan

Written 18 December 2026, about 12:40 (UTC+8), after the Round 12 field sample was collected (12:32)
and labelled with answer keys and aspects (12:37), and before Lia answered any of it or any Round 12
change was made. The topic definitions of the [Round 9 guide](round9-guide.md), the key and reading
grades of the [Round 10 guide](round10-guide.md) and the rubric of the [Round 11 guide](round11-guide.md)
apply, with the stricter key below. Changes to this file after results are seen must be reported with
the old and the new result side by side.

## The sample

127 new titles (`round12_field.py`), no Round 9, 10 or 11 question, in two strata reported separately:

- **general**, 91 titles: three titles on Arduino and two on Electrical Engineering for each of 16 phrases
  on parts and techniques her lessons teach that earlier rounds did not search (analogRead, ADC, UART,
  SPI, timer interrupt, LED, button, temperature sensor, ultrasonic, stepper, OLED, MQTT, battery, RGB
  LED, buzzer, moving average), plus Stack Overflow questions tagged Rust with embedded and Arduino
  questions tagged ESP32;
- **number**, 36 titles: the same for eight phrases that ask for a number (how many, how much current,
  what value, which resistor, maximum current, how fast, how long, frequency).

Split by SHA-256 of `liyab-round12-field:SITE:ID`, sealed when the first 8 bytes divided by 2^64 are
below 0.7: 35 development (27 general, 8 number), 92 sealed (64 general, 28 number). 31 titles have a
key; for 96 only an honest stop is acceptable.

## The stricter key

Round 11 found that a key naming the topic note overstated help in 7 of 12 sealed cases. From this round
a key names a note **only if its own words answer the specific thing asked**: a value or a count needs a
note that gives one, a comparison a note that compares, a failure a note that explains that failure, a
how-to a note that says how. A note on the right subject that does not answer that is not a key. Every
title also records the aspect asked (how-to, value, count, why-fails, why, what-is, can-i, compare,
choice, recommend), so results can be read by aspect.

## What Round 12 tries

1. **Answer types.** A question that asks for a number (a count, a value, a frequency, a speed, a
   duration, a limit) is answered by a note only when that note states a number for it; otherwise
   she stops. This is the limit-or-quantity frame that the Round 11 guide named and the Round 11 build
   left out. It is kept only if, on all graded Round 9, 10 and 11 field answers, it loses no helpful
   answer, and if it loses no earlier check.
2. **The comparison rule repaired.** "VS Code" is a name, not a comparison. The coverage alternative
   counts only the things compared (the words beside the comparison marker), not names of boards or
   platforms.
3. **Two things at once** is answered only by a note that speaks of both things, not only of the frame.
4. **Notes for asked aspects**, only where the fact holds for every board Liyab supports or for no
   board in particular, each with a source written beside it: typical pull-up values, the endurance of
   flash and EEPROM, choosing a flyback diode, which pins can interrupt, and similar. Each new note
   must answer the questions it is written for in its own words.
5. **Routing.** Find out why the trained students route fresh titles better than the Rust fit (62
   against 51 of 97 in Round 11); change the router only if every earlier routing case still holds.

## Sets, order and decision rules

- Development may use every Round 9, 10 and 11 result (all regression data now), the Round 12
  development half, and the developer's own specifications.
- The sealed half (92) is run **once**, after the candidate is frozen, on the frozen candidate and on
  the Round 11 candidate (the unchanged baseline, `db95185fa358...`), then graded with the Round 11
  rubric, blind to the executable, in a seeded shuffled order.
- Primary outcome: answers graded off-target or misleading on the sealed half. Secondary: the same in
  the number stratum alone, helpful answers, misleading answers, and agreement of key and reading grades
  (kappa below 0.60 means the grading cannot support a claim). Paired changes are tested with the exact
  sign test; rates get exact Clopper-Pearson intervals.
- Keep a change only if every earlier routing case, contract, trap, guard and stop still holds, and
  every changed earlier field answer is graded again before verification.
- The sealed half is reported whatever it shows and is never fresh evidence again.
- v0.1.0 stays held by the owner, whatever the finite checks show.

Labels, keys and aspects: `scratch/round12/field/labels.tsv`, SHA-256
`a5007ed59da4e0882bb77dcc4178ac75e41a83b7d372dca0c0fd2a0d64dfabd3`. Pool:
`scratch/round12/field/pool.json`, SHA-256 starting `b6eb0de37d87`.
