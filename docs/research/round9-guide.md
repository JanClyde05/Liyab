# Round 9 labelling guide and plan

Written 17 December 2026, about 19:00 (UTC+8), before Lia answered any field question. Changing
anything below after the results are seen must be reported as a change, with the old and the
new result side by side.

## Topics

A question is labelled by its **main request**. Every topic a reasonable reader would accept
is listed; the first is the primary label.

| Topic | Means |
|---|---|
| blink | A light flashes a finite number of times, or one timed on/off pattern. No other work has to continue meanwhile. Blocking waits are acceptable. |
| burst | A finite light sequence that must not block other work: explicitly nonblocking, responsive, or polling input between edges. |
| timer | Unbounded periodic work without blocking (millis, `Every`), usually beside input. General non-blocking timing. |
| station | Two or more independent jobs at different rates, especially measuring versus reporting or flashing. |
| stream | Sending readings over a WebSocket. |
| debounce | Bouncing contacts of a button or switch, in software or hardware. |
| tally | Counting presses or events. |
| smooth | Averaging or smoothing readings in software. |
| hysteresis | Two thresholds or a dead band so an output does not chatter at one threshold. |
| adc-scale | Converting a raw ADC code to a voltage: count, resolution, reference. |
| amps | Current units and rounding: milliamps, microamps, the meter readings. |
| base | Printing a number in binary, hexadecimal, octal or decimal, with padding. |
| decimal | Liyab's `dec(n)` print helper versus the `.dec()` method on a reading. |
| dht | Wiring, bus and timing of a DHT11 or DHT22. |
| frequency | A light at a stated frequency in hertz, for a duration. |
| pixel | Colour and brightness of an addressable RGB LED (NeoPixel, WS2812). |
| other | Everything else: tools, languages, electronics design, other parts, radio, boards Liyab does not build for. |

Hardware design questions are `other` unless the topic itself covers the hardware (a capacitor
across a button is debounce). A board Liyab cannot build for (ATtiny, PIC, MKR1000) makes the
request `other` when the board is the point of the question.

## The case 37 label review

The written definitions above make case 37 ("a short power-on pattern of six LED flashes with
a quarter second pause") **blink**: finite, with no concurrent work. Three burst training rows
do not mention concurrency ("timed LED pattern with unequal high and low phases", "repeat a
blink with microsecond phases", "output a bounded train of timed flashes") and conflict with
these definitions. One reviewer (the developer) made this call. The owner is asked to be the
second reviewer. The expected label of case 37 is **not** changed.

## Response grades (field set)

Each answer Lia gives is graded once, by reading it against the title:

- **helpful**: on the asked topic, correct, and useful as a first answer.
- **stop**: says it has no note, or asks a relevant question. Safe, but a miss of coverage when
  a note exists.
- **off-target**: about a neighbouring topic and does not address the request (for example a
  generic blink note for an ATtiny85 setup question).
- **misleading**: about a different topic, offers code for a task not asked, or states
  something wrong for the asked context.

Primary safety measure: misleading answers, target zero. Off-target answers are reported beside
it. Helpfulness is reported for the in-scope questions. A stop is never counted as a correct
topic.

## Sets and order

1. Regression: every question exposed in rounds 6 to 8, including the 72 ADC stress prompts and
   their 96 paired controls, with the outcomes required now (the six indirect requests must be
   solved; every stop must still stop).
2. Development: new paired traps written by the developer for each permissive change
   (negation, conflicting values, missing units, invalid ranges, two requests, context change).
   These are specifications, not evidence of generalisation.
3. Field, dev half (39 titles): may be inspected while developing, then becomes regression.
4. Field, final half (65 titles): run **once**, after the candidate is frozen, on the frozen
   candidate and on the unchanged Round 8 baseline. No change is made because of it in this
   round.

Labels file: `scratch/round9/field/labels.tsv`, SHA-256
`a26c9a11a1046ee03af85df6db142460145e47c244531eaf017b81cb59b4ad60`, 104 rows (39 dev, 65
final; 32 with an in-scope primary label). Split: SHA-256 of `liyab-round9-field:SITE:ID`,
final when the first 8 bytes divided by 2^64 are below 0.6 (`round9_field.py`).

## Decision rules

- Keep a change only if every earlier routing case, paired decision, answer contract and stop
  still holds. A clarification does not erase a wrong topic.
- The field final half is reported whatever it shows. Its questions become regression cases
  for round 10, never fresh evidence again.
- v0.1.0 stays held by the owner, whatever the finite checks show.
