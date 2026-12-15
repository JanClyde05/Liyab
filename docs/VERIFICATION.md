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
```

| Profile | Checks | When to use it |
|---|---|---|
| Quick | Verifier fixtures, kit tests, workspace release build and tests, generated sketches and timing checks, course and manifest inventory, bank and transcripts, Ask and Debug | After an edit. No windows. |
| Desktop | Quick, then all 31 scenarios at four sizes | After UI, lesson, animation or editor changes. Run on an otherwise idle Windows desktop. |
| Full | Desktop, then every supported board, library, recipe, example, lesson program and board-cache switch | Before handing out a release. Run overnight if necessary. |

**Requirements.** Python 3.11 or newer, Cargo, the toolchains and cached crates for the targets
being checked, Windows desktop support and the local voice bank. The runner uses Python's
standard library, not an API key or a cloud testing service. It sets Cargo offline, uses
`--frozen` for the workspace and the standalone kit, and does not install missing tools. The
bank is deliberately not in Git. See the voice section in the README to prepare it. A checkout
without it can run the original `tools/check.ps1` developer checks but cannot pass a voiced
release. The desktop may enumerate available port names; no hardware-test permissions are
inherited. Do not run another test suite against the same scratch compiler cache at the same time.

The project puts application data in `scratch/home`, separate from the student's sketchbook.
Each window scenario gets a new working directory. It receives `--aside`, `--size` and a
reviewed script, with no audio output and no permission to open a file picker or a device.
Tests are sequential. The launcher returns 0 for a complete pass, 1 for failure or changed
inputs, 2 for a requested pause. `--status` only reads a saved result, not a pass signal. To run the verifier's
failure fixtures alone without starting Liyab, use `python tools/test_verify.py -v`.

## What gets checked

| Area | Parameters and evidence | Decision |
|---|---|---|
| Build integrity | Toolchain, frozen lockfiles, eligible test counts, ignored tests, exit code, warnings, hashes of both release executables | A missing suite, compilation failure, unexpected warning or test failure blocks the run. |
| Test harness | Negative fixtures for empty runs, duplicates, damaged captures, invalid firmware, wrong diagnostic, stale evidence and unsafe commands | Test the tests before relying on them. No result can be inferred from silence. |
| Catalog | Actual board IDs, target triples, toolchain channels, declared compatibility, program IDs, kit dependency selection, TOML and Rust syntax | Use the compiled catalog. Planned profiles remain informational. Missing sample families or uncovered deliberate errors block the run. |
| Lessons | Lesson, step and quiz counts, correct choice index, distinct options, explanation, source binding, focus ranges, explicit marked words, action names and program coverage | Compare disk content and compiled content. Report focused and marked steps separately; a lit line is not proof a learner knows where to look. |
| Generated references | Library guide, course list and spoken answers | Regenerate in memory. Never silently repair a stale reference during its test. |
| Editor | Typing, comments, search and replace, indentation, undo, rename, multiselection, completion, mistyped API names, zoom, fit, resizing, peek, go to and back | Check exact editor text, actions and selected rows. Review small-window clipping separately. |
| File safety | New skeleton, open, save, save as, extension handling, recent files, invalid names, duplicate, archive/delete, canceled save, discard and keep | Use scratch files. A real Windows dialog, permissions and external-file conflict still require a separate pass. |
| Learning debugger | Breakpoints, step, over, out, run to line, variables, loops, supported expressions, rejected operations, microsecond timing and base displays | The calculator lesson must print `750 us` followed by `42 2A 101010 52` twice on every buildable profile. That is simulated time. |
| Lia answers | Topic and recipe tests, sources, fallback, selected code, context, spelling, library names, Ask insertion and undo | Run the Rust tutor tests and 24 end-to-end CLI questions. This does not establish general intelligence or correctness of every possible answer. |
| Generated Rust | Check the current checker and all three training hashes. Compile 80 parameterized examples, including eight revisions, and 79 starter bodies against the host kit. Run nine bounded schedules and 62 workshop models. | Do not accept missing, duplicated or stale summaries. The socket adapter is the one deliberately incomplete example. A host check is not a chip link. |
| Follow-up conversations | Report, sampling, mean size, debounce, LED rate and direction of both thresholds. Compare unrequested settings and reject ambiguous edits. | No code on an invalid revision. Preserve the last valid settings for the next attempt. New sketch and Start fresh must leave unrelated source alone. |
| Voice | Caption keys and text, lengths, offset continuity, Ogg data and offline decode, cached speech review by recording hash, name clip, silence, cutoffs, pause and resampling | Each clip is over 0.35 s and under 45 s at 24 kHz. Stored recognizer agreement must meet the project's 0.86 rule or have a recording-specific exception. No fresh microphone test or playback. |
| Artwork, intro and outro | Pose transitions, full-frame decode, animation timing, scene audio envelopes, skip, closing, studio and window controls | Require valid render files. A multi-frame sequence cannot be entirely frozen. Still review motion and legibility by eye. |
| Windows | 1280x720, 1366x705, 1100x620 and 960x540 at the scripted scale | Exactly one fresh run per script and size. Exit must be 0. Every expected screenshot must exist, match the dimensions and pass PNG, checksum, decompression and non-flat-image checks. This is not a pixel-perfect screenshot comparison. |
| Performance | Short sample and a sketch at least ten times longer. Record lines, drawing time, whole frame mean and number of frames. | At least 60 frames per measured sample. Local 60 Hz target: whole-frame mean no higher than 16.67 ms. Recheck failures without competing workloads. Does not certify tail latency or monitor refresh. |
| Contrast | Solid text, dim text and ember on three common backgrounds, plus the action button in the Rust theme tests | Primary pairs must reach 4.5:1. Report subdued text pairs below 4.5:1 for review. Real alpha blending, syntax highlighting, focus and icon boundaries need human checking. |
| Serial and output | Simulated incoming data, plot, disconnect and port selection logic, build diagnostics and separation of successive builds | The test harness withholds device access. A USB connection or a successful transfer is not inferred from a simulated stream. |
| Firmware | Normal release path per board, every compatible example and lesson, library shelf, third-party samples where applicable, recipe collection and supported compiler diagnostics | Match actual IDs to the catalog. No warning, missing result, duplicate or unreviewed failure. Verify architecture and loadable bytes on each successful ELF. |
| Board isolation | RP2040-Zero vs Pico, ESP32-C3 Super Mini vs C3 DevKitM, alternating four times per pair | The same sketch must contain its own board name and not its sibling's name. This catches a shared-target-cache regression. |
| Transfer formats | Unit tests for UF2 pages and drive detection using test files, flat images, flash limits, target mismatches, placeholders and error explanations | Do not run the live uploader or open a programming port. Real boards need the separate checks below. |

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

A review is required when a new intentionally broken lesson is added. Put the program ID,
expected diagnostic code and primary line in the reviewed `EXPECTED_ERRORS` table in the
Rust checker. The previous compiler log is evidence to inspect, not a source of automatic
approval. For example, a missing compiler or wrong toolchain cannot satisfy the expected
`E0599` on line 12. An unknown `--only` selector fails, even inside a mixed batch.

If interrupted, check that the previous runner and any active compilation have stopped.
Use `--resume` with the same run ID. The runner checks the source fingerprint, repeats
host checks, revalidates a complete window matrix against the executable, script and capture
hashes, and can reuse successful firmware batches only for the same checker, inventory and
log hash. An incomplete window set is retained and rerun. Changed inputs need a new run.
A pause is cooperative: it takes effect at the next stage, window scenario or compiler batch.
The low-space guard pauses firmware verification at 4 GiB remaining. No device-job retry is involved.

## Checks never implied by an automated pass

1. **Real windows and accessibility.** At 100%, 125%, 150% and 200% system scale, start on
   different monitors, move between them, dock and undock, maximize and restore. Test keyboard
   only, Narrator, high contrast, reduced motion, focus visibility, shortcuts, clipped menus,
   labels, text selection and drag handles. Check that information is not conveyed by color alone.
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
