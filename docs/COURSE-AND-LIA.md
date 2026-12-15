# Liyab IDE: course and coaching preview

Created by Jan Clyde T. Talosig

## What a student gets

All 401 titles in the original plan now have teaching content. The original 167 lessons
are joined by 234 short workshops. They are not 234 new hardware drivers. Each workshop
has an explanation, a worked example, a prediction with three choices and feedback, and
a transfer exercise. 62 include a runnable calculation or state model, explicitly labeled
as such. These measure no physical signals. The remaining workshops use diagrams, reading,
reasoning, design or bench-planning exercises. In total: 2,402 steps and 384 quizzes.

| Shelf | Original | Workshops | New Rust models | Quizzes in all |
|---|---:|---:|---:|---:|
| Start here | 5 | 5 | 1 | 10 |
| The window, part by part | 20 | 1 | 0 | 9 |
| The Liyab libraries | 15 | 3 | 3 | 13 |
| Rust from nothing, on a chip | 27 | 8 | 5 | 35 |
| How a microcontroller works | 5 | 25 | 10 | 30 |
| Pins, buses and parts, one by one | 59 | 12 | 4 | 71 |
| The ESP32 and the internet of things | 21 | 64 | 22 | 85 |
| Async and Embassy | 9 | 16 | 0 | 25 |
| Board by board | 6 | 37 | 9 | 43 |
| Tools, and finding what is wrong | 0 | 22 | 1 | 22 |
| Writing drivers and libraries | 0 | 15 | 4 | 15 |
| Mastery | 0 | 26 | 3 | 26 |

### A route from zero to an independent project

1. **Start and navigate.** Use a known board profile. Trace Verify versus Upload, read a
   pin map, identify ground and a suitable resistor. Demonstrate saving a copy and stopping
   in the learning debugger. A physical board is not needed for the desktop exercises.
2. **Use the kit.** Read a knob, distinguish a missing measurement from zero and model a
   light without blocking a button. Compare whole and smaller units. Explain two or more
   independent schedules before adding a network service.
3. **Read Rust and the chip.** Explain ownership, error paths, integer ranges, startup,
   peripherals and interrupt handling. Annotate one generated manifest and one memory map.
4. **Choose hardware.** Use the selected board's pin map and actual chip manual. Study
   unsupported boards on paper. A lesson about a particular chip does not change its
   toolchain, wiring, target support or upload status.
5. **Build an IoT pipeline.** Separate link, address, transport, message, data validation
   and presentation. First run the sample-rate calculation in the WebSocket graph workshop.
   Then draw connection, disconnect, backpressure and recovery states. The end-to-end
   application needs a transport implementation and authorized network testing.
6. **Design and verify.** Write a portable conversion, exercise a mock bus and a timing
   model, identify the failure modes, and justify the selected memory and recovery policy.
   A capstone should include a test matrix with evidence, not only a successful compile.

### What is voiced

The course has 2,402 narrated steps, including 936 workshop steps. The 3,055 clips in the
local bank also include 613 Ask lines and 40 short reactions. The UI still says Read if
an installation lacks a recording. A rendering check includes decoding, matching the
captions and checking the measured recognition records. That is not a human listening test.
Generated numbers and code appear on screen. The corresponding recorded explanation
teaches the method; Lia does not invent audio for numbers she has not recorded.

## What Lia learns

There are two cooperating systems. The original tutor retrieves notes, compiler explanations,
lesson steps and library signatures. The Rust coach fits three offline classifiers from
reviewed labeled questions, using weighted words and neighboring word pairs. It computes
class centroids once per process. It has no network API, GPU dependency or background upload.
The models propose an intent, timer role or edit. Checked values and Rust builders control the
code. Some unambiguous forms are parsed directly. This is not a general language model and
a classifier result is not a correctness guarantee.

Try these on a compatible board profile:

- Blink exactly 7 times with 125 ms on and 375 ms off.
- Set my onboard NeoPixel to dim blue on the RP2040-Zero.
- Make the LED green at 1 Hz for 8 seconds.
- Print 42 as uppercase hexadecimal.
- Compare meter.milAmps() and meter.microAmps().
- Explain dec(42) versus temperature.dec().
- Sample analog every 100 ms and toggle the LED every 650 ms while checking a button.
- Send a sensor reading every 250 ms over a WebSocket from an ESP32-C3.

The WebSocket answer is the sampling and binary payload stage for an existing connection.
The transport callback must be supplied by the application. It is not a Wi-Fi setup, browser
handshake, complete WebSocket implementation or a tested network deployment. Lia asks for
missing details. A whole-loop answer is not silently inserted inside an existing loop.
Use the editor's Verify action before deploying any code. Timing in these examples is
nominal. Real I/O, pin selection, USB logging, clock drift and scheduling can affect it.

## Round 3: building a complete sketch

Choose the **ESP32-C3 Super Mini** profile and ask:

> Average 4 analog samples every 20 ms. Switch the LED on above 2.4 V and off below
> 1.7 V. Report the average every 500 ms. Use the button to pause and resume.

The answer has a **New sketch** button above the code. It uses an exclusive new file
in the sketchbook. It respects unsaved changes and the selected board. A lesson has to
be closed first. Opening the proposal neither builds it nor writes to a device. Inspect
it, check the wiring and press Verify. A fragment such as the WebSocket callback does
not qualify for that button. It needs a real transport and a connection policy.

What to look for in this example:

1. The sampler and reporter use different clocks. A 20 Hz sensor is sampled every 50 ms,
   not used as the LED frequency. Times that cannot be represented without rounding
   are rejected or require a different timing layer.
2. A bounded ring holds the most recent readings. The sum uses a wider integer. While the
   ring fills, division is by the number of actual readings, not by a zero-padded window.
3. The LED changes state only when it crosses the specified high or low limit. Equality
   and the space between the limits keep the current state. A heartbeat and an alarm
   cannot independently control the same light.
4. Raw button readings and the time of the last transition produce one stable press.
   The ordinary kit method `was_pressed()` waits while contacts settle. The concurrent
   code uses `is_pressed()` instead so the timing loop does not sleep on an edge.
5. A pause freezes sampling and reporting without clearing the history or the LED state.
   A held button does not toggle repeatedly. Serial output, ADC conversion, GPIO writes
   and a physical switch still need bench timing checks.

Other probes: ask for a six-flash burst with 80 ms on, 220 ms off and the button still
responsive; `0x2A` printed as eight binary digits; or a 10-bit raw ADC code converted
against a 3300 mV reference. The latter is an endpoint model, not a claim about a real
pin's calibration. The stamped board name is a reminder to check the profile again.

### How training is separated from evaluation

The 270 labeled prompts in `crates/liyab-core/training/intents.tsv` cover 17 intent
families. A second set of 107 labeled phrases in `crates/liyab-core/training/timing.tsv`
teaches six roles: sampling, reporting, lamp, debounce, on and off. Rust fits separate
weighted centroids once per process. A trained time role proposes which action owns a
quantity. Units, the governing verb, board support, required input slots, contradictory
outputs and arithmetic limits are checked before code is emitted. The operation builders
are bounded Rust logic, not free-form token generation. The program wrapper takes only
reviewed generator outputs. No student source is spliced into a new file.

The held-out intent checks compared the same phrasing on the previous and new routers.
The original 33 queries moved from 32 to 33 matching labels. On 32 additional queries the
previous router matched 6 and the new router matched 30. Several new labels did not exist
before, so the latter comparison measures coverage as well as selection. The timing
classifier matched 25 of 26 independent phrases. Do not turn these small results into a
claim about general programming accuracy. The three misses are retained in the test set,
not copied into training.

The separate development challenge of 17 requests was used to find and correct defects.
Only one met all its checks before the changes. All 17 met the revised checks afterward.
Some require a clarification or board warning rather than runnable code. This is a
regression set, not an unbiased benchmark. The release harness also tests the actual
code by compiling the emitted functions and running closed, synthetic I/O scenarios.

## Round 4: revising a sensor plan

Use the high-voltage example above. You can open it using **New sketch** or keep the
proposal in Ask. When **Sensor plan** appears, try these as separate messages:

1. **Now change only the report interval to 1 second.** Compare the highlighted change
   with the old program. The editor still has its 500 ms timer. The proposed file uses
   1000 ms. Sampling at 20 ms and the two alarm levels are unchanged.
2. **Now change it to 50 ms.** Both the sample and the report have a timer. Lia should
   ask which setting you mean, not silently retime both. No sketch is offered here.
3. **Change the sampling rate to 40 Hz.** Check the new 25 ms sample period and the
   unchanged 1000 ms report. The rejected turn did not erase the proposal.
4. **Use an 8-sample window instead.** The sketch now has eight buffer slots. The
   pause button, both limits, the sample period and the reporting interval stay intact.

![The proposed timer change alongside the unchanged editor](pictures/lia-practice.png)

**New sketch** creates a separate file. A proposal is not the student's current source:
manual edits to the open file are not merged. Keep those edits before switching files.
**Start fresh** clears the proposal, not the editor. A new question on an unrelated topic,
a switch to another file or a change of board also ends the plan. There is no saved chat
history used to train this feature. The earlier local list of unanswered questions is
separate and is never included automatically in the training data.

The follow-up feature supports one setting per turn: sample period, report period,
window size, debounce, heartbeat timing or a pair of alarm limits. For a heartbeat,
2 Hz means a light transition every 250 ms. A 2 Hz *toggle* means one change every
500 ms. Try an alarm **on below 800 mV and off above 1.4 V** to reverse the polarity.
Use absolute settings. This is not an editor for arbitrary programs. It does not
substitute an Internet connection or new sensor driver for an unsupported request.

The third offline classifier fits 120 additional reviewed utterances in eight classes
from `crates/liyab-core/training/revisions.tsv`. Six are settings, two are ambiguous
requests and fresh topics. It matched 29 of 32 held-out labels. The classifier proposes a
field; the code checks explicit names, units, device, range and conflicting jobs. Only
validated numeric values and choices for the previous proposal are carried into this
calculation. No generated chat text is compiled as a new instruction. See the [test
record](TESTS.md) for misses and the actual traces.

To repeat a conversation from the terminal after a default local release build:

```powershell
.\target\release\liyab-check.exe ask "Sample analog every 20 ms and report every 500 ms" --board esp32-c3-supermini --then "Change only the report interval to 1 second."
```

Repeat `--then` to chain revisions. Add `--practice` to print a complete starter. This
option reports an error for clarifications and incomplete fragments. It never uploads.

## Improvement loop

1. Reproduce an issue with a synthetic question, selected board and no private data. Keep
   student sketches, SSIDs, passwords, addresses and device identifiers out of the corpus.
2. Decide whether the failure is in intent selection, slot extraction, board compatibility,
   generated code, response delivery or course facts. A new synonym cannot implement an API.
3. Add reviewed examples to the tab-separated training corpus. Add distinct paraphrases and
   a behavioral counterexample to the coach tests. Keep the evaluation questions out of
   training, and never learn silently from unreviewed student input.
4. Rebuild. The classifiers fit the revised corpora at first use. Run the tests and
   inspect the misses and any old-question regressions. Expand a generator only with
   explicit preconditions, bounds and a refusal or clarification case.
5. Check the output, not just the title. Compile against the real kit, run controlled
   simulation inputs and compare actual timestamps and values. Check a target build and
   complete a separate bench test before claiming a new hardware capability.

Reproducible local commands from this feature checkout:

```powershell
cargo build --release --workspace --frozen -j 2
cargo test --release --frozen -p liyab-core tutor::coach -- --nocapture
python tools/check_models.py
cargo test --release --workspace --frozen -j 2 --no-fail-fast
```

The generated practice cases are controlled teaching fixtures only. Do not use the host
harness to run arbitrary student submissions. The runner compiles all 62 model bodies and
checks their exact output. It also compiles parameterized examples against the host kit and
runs selected bounded scheduler tests with mock time, sensors and a mock binary-message sink.
Only the fixture clock, loop bound and isolated I/O are substituted for those schedule runs.
No physical board is flashed. The local practice receipt identifies the checker and all three training sets by hash.

## Sources and research decisions

The compiled course index lists the primary reference for each lesson. The new workshops
use 104 distinct references, including the local kit and IDE manuals. The references inform
original examples; the book chapters and data sheets are not redistributed. Recheck vendor
revisions and Rust crate features before treating example names as stable APIs.

- **Teaching:** [Raspberry Pi Foundation on worked examples](https://static.raspberrypi.org/files/curriculum/quickreads/2-Pedagogy_Summary_Worked_Examples_V6_2023.pdf)
  and [review of worked examples in programming](https://dl.acm.org/doi/fullHtml/10.1145/3560266).
  Each new topic goes from a worked case to a question, corrective feedback and a different application.
- **Rust:** [Rust Book](https://doc.rust-lang.org/book/), [Embedded Rust Book](https://docs.rust-embedded.org/book/),
  [Discovery](https://docs.rust-embedded.org/discovery/), [Embedonomicon](https://docs.rust-embedded.org/embedonomicon/),
  [Nomicon](https://doc.rust-lang.org/nomicon/) and [embedded-hal](https://github.com/rust-embedded/embedded-hal).
  Volatile access is not a lock; a pinned DMA buffer is not by itself a lifetime or cancellation proof.
- **Boards:** [Pico family](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html),
  [Arduino Uno R3](https://docs.arduino.cc/hardware/uno-rev3/), [micro:bit board details](https://tech.microbit.org/hardware/)
  and the STM32 AN2606 tables. Distinguish the ordinary Pico light from the Zero pixel,
  target support from a programmer, and silicon capabilities from board routing.
- **Concurrency:** [Embassy](https://embassy.dev/book/), [RTIC](https://rtic.rs/dev/book/en/),
  [Rust on ESP](https://docs.espressif.com/projects/rust/book/) and [esp-hal support](https://docs.espressif.com/projects/rust/esp-hal/main/index.html).
  Do not assume all chips have a second core or the same radio and peripheral set.
- **Web:** [RFC 6455 section 5.1](https://www.rfc-editor.org/rfc/rfc6455#section-5.1),
  [MDN WebSockets](https://developer.mozilla.org/en-US/docs/Web/API/WebSockets_API),
  [MQTT](https://docs.oasis-open.org/mqtt/mqtt/v5.0/mqtt-v5.0.html), [ESP-NOW](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/network/esp_now.html).
  One search summary reversed masking. The standard governs: client frames are masked;
  server frames are not. A TCP read is not a message. Radio delivery is not application acknowledgment.
- **Assessment:** [functional evaluation of generated code](https://arxiv.org/abs/2107.03374)
  and [avoiding training leakage](https://scikit-learn.org/stable/common_pitfalls.html#data-leakage).
  Separate intent scores from actual code behavior. Passing a finite test set does not mean
  that open-ended code is correct. Keep unmet capabilities visible.

## Measured progress in this preview

- First training pass: 130 reviewed examples and nine classes. All 27 separate routing
  probes matched. The second added frequency and sensor-interface requests. It used 150
  examples in eleven classes and matched 32 of 33 probes. One debugger question was routed
  poorly by the classifier, but did not satisfy the hardware guard and was correctly handled
  by the main tutor. This is a small diagnostic set, not a general accuracy percentage.
- Compiled examples grew from 43 in round 2 to 72 in round 3 and 80 in round 4.
  The final set includes eight revised programs. The host kit compiled all 79 complete
  starter bodies. The remaining example is the deliberately partial socket adapter.
  Nine bounded schedules passed. The harness retains hashes and a local history under
  `scratch/host-models`. Generated answers do not retrain the models by themselves.
- [Test record and screenshot](TESTS.md). [Every topic and its sources](CURRICULUM.md).
- New voice material is cached locally. If recording was interrupted, run the project's
  existing recording procedure in this checkout. Reuse the cache. The complete pack must
  pass one-to-one caption checks, actual decoding and recognition review before release.
  The preview is a separate binary and is not silently overwritten.
