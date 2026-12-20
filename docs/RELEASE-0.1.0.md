# Releasing Liyab IDE 0.1.0 in the Microsoft Store

**Status, 21 December 2026, 01:50: not released, and waiting for the owner's word.** What is done and proven: Get
ready (Gate 1) and the Store package (Gate 2) on a clean Windows in Windows Sandbox, the listing, privacy policy and
notices drafted (Gate 3), the owner's gate for Lia set (Gate 4: at least 90 to 95% of her answers right), and the
full verification of the code of 19 December: run `20261219-095704` passed every stage. Rounds 7 to 19 and Gates 1
to 3 are committed on `curriculum-and-lia`. Round 16 turned Lia's gate of meaning on: on 7,371 sealed questions of
other people her answers that do not help fell from about 1,300 to 34. Rounds 17 and 18 measured her on questions
from the course, written by another assistant: 95 of 106 answers help (89.6%), then 56 of 64 (87.5%). Round 19
mended the notes and measured on 2,528 new questions: she gives 419 answers, and 311 of 320 graded ones help (97.2%,
interval 94.7 to 98.7%). **Gate 4 is met on that set, by one grader who also wrote the notes;** with half of that
grader's close calls against her it is 92.5%. On public questions nothing has moved: 55% of the few answers she
gives. Still missing: a second grader or the owner's word on that result, the full verification on this source, a
new package with this Lia, the App Certification Kit, and the owner's steps in Partner Center.

Sources for the Store rules: [Microsoft Store Policies 7.20](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies)
and [MSI/EXE package requirements](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/app-package-requirements),
both read on 19 December 2026.

## Gate 1. From install to a blinking board, with no terminal (the largest gap)

**Status, 19 December 2026, 08:00: built and proven, on this computer with the owner's Rust and
Visual Studio hidden, and on a clean Windows in Windows Sandbox, from the Store package. Left: the
ESP32, S2 and S3 on a clean PC (Microsoft's installer needs a person to press Install), a person's
upload to the two owned boards, probe-rs for STM32 upload.**

- **What a student sees.** Tools shows a card, "Get this computer ready for the <board>", whenever
  something the board needs to build is missing (`crates/liyab-app/src/ui_ready.rs`). It lists each
  step with what it is, where it comes from and about how much it fetches, then the total ("About
  180 MB from the internet and 2.0 GB on this computer, in about 8 minutes"), and does nothing until
  Get ready is pressed. While it works, each step shows its state and the last line its tool said;
  Stop stops it, and Get ready again goes on from where it was. Verify, when something is missing,
  says "Press Get ready in the Tools list on the left". `liyab-check setup --board ID [--yes]` does
  the same work from a terminal (`crates/liyab-core/src/setup.rs`).
- **What it installs, all inside Liyab's home, never the student's own Rust:**
  - rustup 1.29.4 from rust-lang.org's archive, its SHA-256 in the source, and with it Rust 1.95.0,
    the version every example was verified with, for the `x86_64-pc-windows-gnullvm` host.
  - That host links build scripts and proc macros with the `rust-lld` rustc brings
    (`CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=rust-lld`): no Visual Studio, no MinGW, no C
    compiler, no administrator. Tried first and dropped: `-msvc` (needs Microsoft's linker) and
    `-gnu` (its `dlltool` needs an assembler it does not bring; `windows-sys` 0.61 fails).
  - The board's target, and its crates built once with a blink, so that the first Verify is quick
    and later ones work offline.
  - For the ESP32, S2 and S3 (Xtensa): Microsoft's C++ Build Tools through Microsoft's own installer
    when they are missing (its window, its licence; checked by Microsoft's signature), then
    Espressif's Rust 1.95.0.0, its library sources and the Xtensa GCC 15.2.0, unpacked by Liyab
    from three pinned files with their SHA-256 (about 485 MB). espup is not used: on Windows it
    writes the user's PATH and LIBCLANG_PATH.
- **The same crates as the checked build.** A sketch's manifest pins the main crates, but the ones
  under them were chosen by Cargo on the day of the first build: the runs of 16 and 19 December
  chose different versions of twelve of them (`micromath` 2.1.0 and 2.2.0, `tracing` 0.1.44 and
  0.1.45, and others).
  Each set of crates now has a lock file, `crates/liyab-core/locks/<set>.lock` (ESP 243 crates,
  RP2040 178, STM32 95), merged by `liyab-check seed-locks` from the 3,061 lock files of the runs
  in which every example, lesson and recipe built. Liyab writes it into a project before its first
  build (`crates/liyab-core/src/locks.rs`), and again when a new Liyab brings other versions. A
  version a manifest pins wins over a newer one (`micromath` stays 2.1.0). The Rust merge and a
  separate Python merge gave byte-identical files; six tests tie the files to the pinned versions.
  The full verification of 19 December then found that the newest version of each line is not
  always one every crate accepts: an OLED (`ssd1306`) and a BME280 in one sketch could not be
  resolved on the ESP boards, nor on the RP2040 boards. `HELD` in `locks.rs` keeps
  `maybe-async-cfg` 0.2.4, `az` 1.2.1 and `fixed` 1.29.0; all 104 different manifests of the
  run's 2,907 sketches then resolved with the lock files, offline, with no version of Cargo's
  own choosing. `tools/check_locks.py` checks every dependency in the lock files against what
  its crate asks for (1,098) and that every version is downloaded; the verifier runs it first.
- **Tools that come with Liyab.** espflash 4.7.0, built here with the C runtime linked in
  (`packaging/bundled-tools.ps1`, 17.7 MB, SHA-256 `f083dbba...`): its own Windows release needs
  `VCRUNTIME140.dll`, and building it on a student's computer needs a C compiler. Liyab looks for
  tools in `tools` beside its program first.
- **Proof (`scratch/gate1`).** Empty Liyab home, the owner's Rust hidden (RUSTUP_HOME and
  CARGO_HOME pointed at an empty folder), `~/.cargo/bin` and every Visual Studio folder off PATH:
  - Get ready: RP2040-Zero in 202 s (Rust 35 s, target 8 s, crates and blink 158 s); ESP32-C3
    SuperMini in 824 s (its crates were fetched while another build ran); ESP32 DevKit V1 (Xtensa)
    in 257 s, with Espressif's three files copied in beforehand (so without their download).
  - Then every kit example with that Rust: RP2040-Zero 51 of 51, ESP32-C3 49 of 49, ESP32 DevKit V1
    49 of 49 with Liyab's own Espressif Rust (964 s, the first 214 s while it compiles the chip's
    core library), 0 warnings.
  - In the window: Get ready for the ESP32-C6, then Verify: "It builds, in 23 s", 65 kB of 8 MB
    (pictures `scratch/gate1/ui/shots/c6-offer.png`, `c6-working.png`, `c6-done.png`,
    `c6-verified.png`). And for the STM32 Blue Pill, the third family: the card offered its target
    and crates (about 60 MB), Get ready took about 3 minutes, and Verify said "It builds, in 8 s",
    14 kB of 64 kB (`bluepill-offer.png`, `bluepill-working.png`, `bluepill-done.png`,
    `bluepill-verified.png`). The finished card now wraps its last line inside the Tools list.
  - Offline: with every request Cargo made sent to a closed port, a sketch never built before
    chose its 163 crate versions from the lock file and built in 4 s, 0 warnings
    (`scratch/gate1/offline-check.ps1`). A sketch that needs a crate not yet on the computer stops
    with "The crates could not be fetched from the internet", which now says why.
  - The crate shelf (heapless, micromath, bme280, ssd1306 and the rest) is offered on every board,
    but was built only on the ESP boards. Now also on the Pico, RP2040-Zero, Blue Pill and Black
    Pill: 9 crates each, 0 warnings.
  - Tests: 239 unit tests of the core and 6 more pass, among them the plan, the choice of Rust, the
    linker variable, the hash, the lock files and the explanations.
- **On a clean PC (Windows Sandbox, 19 December).** No Rust, no Visual Studio, no Visual C++
  runtime, no graphics driver (`packaging/sandbox-test.ps1`, results in `scratch/sandbox`):
  - From a terminal: `liyab-check setup --board rp2040-zero --yes` ready in 373 s (Rust 32 s,
    target 12 s, crates 328 s in the sandbox's smaller memory).
  - The Store package, installed as a student gets it: the window, drawn by Windows' own software
    renderer, offered Get ready, installed Rust, the target and the crates, and Verify said "It
    builds, in 17 s", 45 kB of 2 MB for the RP2040-Zero, then "It builds, in 11 s", 62 kB of 4 MB
    for the ESP32-C3 SuperMini.
  - Found there and fixed: a packaged program's writes into AppData go to a private copy that the
    programs it starts do not see, so curl could not write the first download ("curl: (23) client
    returned ERROR on write"). A packaged Liyab now keeps its home in the package's own LocalCache
    folder (`crates/liyab-core/src/paths.rs`). Also found: a stopped Get ready showed its reason
    below the steps, off a small screen; it now shows it first, and every line of Get ready goes to
    Output.
- **Left for Gate 1.**
  - The ESP32, S2 and S3 on a clean PC: Microsoft's installer opens its own window there, and
    someone has to press Install in it, so this test needs the owner beside the sandbox.
  - A person uploads to the RP2040-Zero and the ESP32-C3 SuperMini (never the thesis ESP32-S3).
  - STM32 upload needs probe-rs, not bundled yet.
  - The full verification run, to build every example, lesson and recipe with the lock files in
    place (run `20261219-073751`, started 07:37).

## Gate 2. A Store package

**Status, 19 December 2026: made and proven in Windows Sandbox. Left: the App Certification Kit and
the identity from Partner Center.**

- **Choice: MSIX.** Microsoft signs MSIX packages and hosts them for free. An EXE or MSI installer would need a
  paid code-signing certificate from a trusted authority, a versioned download URL on our own server and a
  silent install (policy 10.2.9).
- **`packaging/make-msix.ps1`** makes it with the Windows SDK's own tools (MakePri, MakeAppx, SignTool):
  `liyab.exe` with Lia's voice, `tools\espflash.exe` with its MIT and Apache licences, `LICENSE.txt`,
  `THIRD-PARTY-NOTICES.txt` (194 crates and the fonts, `packaging/notices.py`), 29 logos drawn by the code
  (`liyab --logos`, one `resources.pri` with every scale), and the manifest `packaging/AppxManifest.xml`:
  a full-trust desktop program for Windows 10 1809 and later, with the alias `liyab` for a terminal. 223.5 MB.
- **Test signing.** `-TestSign` signs a copy with a certificate made in the current user's store, for test
  computers only; the Store signs the real one.
- **Proven:** installed in Windows Sandbox in 12 to 43 s, started by its alias, Get ready and Verify for two
  boards (Gate 1 above). What Get ready installs is in the package's own folder, so uninstalling removes it.
- **Left for Gate 2.**
  - The Windows App Certification Kit on the package. It runs as administrator: the owner runs
    `appcert.exe test -appxpackagepath <package> -reportoutputpath <report.xml>` once, or lets it be run.
  - The identity: `-IdentityName` and `-Publisher` from Partner Center once the name is reserved; then
    the package is made again, not test-signed, and uploaded.

## Gate 3. Store listing and policies

**Status, 19 December 2026: drafted.** `docs/STORE-LISTING.md` (description with the dependencies and their
sizes first, features, requirements, what Lia is), `docs/PRIVACY.md` (Liyab collects nothing), the Report
button under every answer of Lia (it opens a GitHub issue with the question and answer filled in, and sends
nothing by itself), and the notices. Left for the owner: the privacy policy at a public address (it is one
once `docs/PRIVACY.md` is on GitHub), the age rating questionnaire, choosing the pictures.


| Rule | What Liyab needs |
|---|---|
| 10.5.1 privacy policy, always required for Win32 apps | A short policy: Liyab sends nothing about the student; it downloads tools only when asked; serial data stays on the PC. Drafted in the repository; the owner hosts it at a public URL. |
| 10.2.4 dependencies first in the description | "Needs an internet connection and about N GB the first time, to set up the free Rust and Microsoft C++ build tools. Some boards need a USB driver." |
| 10.1.1 accurate description, with limits | What Lia can and cannot do, which boards build and which upload. No claim beyond what was run. |
| 10.1.2 fully functional | Gate 1. |
| 10.4.1 tell the student when the PC cannot run it | A clear message at start on unsupported Windows or graphics. |
| 11.11 age rating | The IARC questionnaire in Partner Center. |
| 11.16 generative AI | Lia does not generate text: her answers are written notes and checked code builders. Say so in the listing, and add a "Report this answer" button anyway. |
| Licence terms | PolyForm Noncommercial 1.0.0 (free, never sold), linked from the listing. |

## Gate 4. Lia

**The owner's gate, 19 December 2026: "at least 90%-95% is ok".** No finite test can show 100%
(`docs/research/23-lia-named-things.md`), so it was set as a share of her answers. How it is measured, so
that it cannot drift:

1. A new set of learners' questions, written and sealed before Lia is changed for it, graded blind with the
   rubric of Rounds 11 to 13 (helpful, misleading, unsafe, or an honest stop).
2. **Correct share:** of the answers she gives (not counting honest stops, which say she does not know and
   point to a lesson), at least 90% are helpful; 95% is the aim.
3. At least 60 answers given in that set, so that the share means something; how many questions she
   stopped on is reported beside it.

Where she stands: in Round 13's sealed set, 8 of her 22 answers were helpful (36%). Round 14 (option A in
`scratch/round14/groundwork.md`: notes that declare the questions they answer, and she answers only those)
is the work toward the gate.

**Round 14, first look (19 December, `scratch/round14/first-look.md`).** The guide was written and hashed
before the sample, and 428 new public titles were collected (72 for development, 356 sealed and unread).
On the 628 earlier titles a strict filter reaches 88 to 100% helpful, but only by answering 1 to 5% of
them: only about 15% of public titles ask something one of her notes says at all, so even a perfect
filter would give about 55 answers on 356 sealed titles, under the 60 the gate needs. The set the gate
asks for, learners' questions, decides it. The owner chooses (`scratch/round14/learner-questions-plan.md`):
classmates write about 300 questions from the course list (best), another AI writes them from the course
list only (quick), or about 1,200 public titles are keyed by hand (slow).

**Round 14, result (19 December, 20:00, [study 24](research/24-lia-declared-points.md)).** The owner said
"go do what ever we need here", so a third set was added by a fixed rule before it was read: 389 concept
questions in learners' own words (Addendum 1). Every note now declares the questions it answers, and a small
sentence encoder in Rust measures how near a question comes to them. On the 678 development questions no rule
reached 90%: answering only very near questions gives 81 to 83% of about 25 answers and stops questions students
type in the window (14 earlier tests fail); keeping her usual answer only when it comes near enough keeps every
test and gives 58 to 66%. No candidate was frozen; the 663 sealed questions stay unread for the next one.
**Next, Round 15:** a note checker trained by distillation ("does this note answer this question?"), more notes
for the questions learners ask most, then the sealed run. If the encoder ships, the program grows by 45 MB.

**Round 15, result (20 December, 06:20, [study 25](research/25-lia-note-checker.md)).** A small network was
taught to judge whether a note answers a question, from 2,296 questions written out of the notes' own words
and from the graded development answers; it runs in Rust with PyTorch's numbers. On the 678 development
questions, each scored by a checker that never saw it, its surest judgements are right (16 notes of 16), but at
the bar its rule gives it keeps 11 answers in 678, one of them among the 154 questions sampled the way the
sealed ones were, and 32 of the 59 earlier tests fail: it turns down what students ask in the window. No
candidate was frozen and the 663 sealed questions stay unread. Nothing of it ships; she answers as in Round 13.

**Round 16, result (20 December, 16:20, [study 26](research/26-lia-two-signals.md)).** The owner said "continue
improving Lia until we can publish it ... make mathematical models or what, just to make this work", so the gate
stayed as written and the round went on. The rule Round 15 ended with was written down first, 8,936 new public
questions were collected by the old rules (2,228 to read, 6,708 sealed), and on the questions to read the rule
failed: 20 helpful answers of 59, graded blind. All 370 notes she gave there were then graded: 51 help. A model with
those numbers says what nine in ten would take, a judge of AUC 0.93, and the judges of this round (nearness, the
checker, a reader trained on SQuAD 2.0, the router's own score) reach 0.62 to 0.70. So a narrower gate was written
down before the sealed questions were read, and turned on:

- A note is said only when the question comes within 0.82 of a question the note declares and is of the same
  kind. What does not pass is offered as a button under "I have no note on that yet". No checker: the package
  does not grow.
- **On 7,371 sealed questions, graded blind twice:** answers that do not help, 34 (0.46% of the questions) against
  about 1,301 from Round 13 (17.7%). **Helpful: 41 of the 75 answers she gives, 54.7% (interval 43 to 66%).**
- Where notes are right the gate costs directness: of 829 plain questions a note answers (the teacher's of Round
  15), she says the note for 344 where she said it for 480, and offers it under 312 more.

**Round 17, result (20 December, 18:30, [study 27](research/27-lia-course-questions.md)).** The owner had been
asked three times for questions from the course and said to go on without him, so another assistant wrote them: the
web search assistant among the developer's tools, given only lesson titles, one piece of the course and one kind of
student at a time. The agent saved its replies unread, and the committed program answered the 1,085 questions once.
Nothing of Lia was changed for it.

- **She gives 106 answers and 95 of them help: 89.6% (interval 82 to 95%).** The gate asks for 90% of at least 60
  answers: one answer short.
- Answers that do not help: 11 in 1,085 questions, one in a hundred. Round 13 would give about 368.
- She answers one question in ten. About 38% of what she sets aside would have helped, and the notes among it are
  the first button under her stop. For 37% of the questions she has no note at all.

**Round 18, result (20 December, 19:50, [study 28](research/28-lia-mends-and-a-second-set.md)).** The misses of
Rounds 16 and 17 named mends, and they were made on questions already read: what she says of the open sketch and
board passes the bar of the notes; a recipe is no answer to a why; a point the SPI note did not back was taken
out; and the 419 notes she set aside in Round 17 were read, 151 questions being declared by their notes. The
program was frozen after quick verification `20261220-192256` passed, and only then were 533 new questions
written by the same assistant.

- **She gives 64 answers and 56 help: 87.5% (interval 77 to 94%). Not met.** The guide said the result stands
  whatever it is.
- Round 16's program on the same questions: 52 answers, 45 helpful, 86.5%. The mends brought twelve more helpful
  answers and one more that does not help.
- Sixty answers know a share to within eight points. 89.6% and 87.5% are one number: about seven in eight.

**Round 19, result (21 December, 01:10, [study 29](research/29-lia-notes-that-say.md)).** The owner said "go ahead.
continue it", so the notes were mended as study 28 said. Every note was read once beside its ways of being asked and
the 444 questions of Rounds 17 and 18 that it had been found for and had not answered. 31 notes gained what they
claimed, 38 are new, 71 ways now only find their note and are no claim of what it answers (a new field, `find`), and
161 questions she had set aside are declared. When the note the words found first is not meant, another note that
fits and is meant may answer. The program was frozen after quick verification `20261221-002852` passed, and only
then did the same assistant write 2,528 new questions, two passes in five for a second list of students.

- **She gives 419 answers, and of 320 graded blind twice 311 help: 97.2% (interval 94.7 to 98.7%). Met on this
  set.**
- Round 18's program on the same questions: 239 answers, about 91% of them helpful. On the same footing the mends
  brought three quarters more answers and about six points.
- Answers that do not help: about 12 in 2,528 questions, one in two hundred. She answers one question in six and
  stops on the rest, nearly always with something to press.
- **What it rests on.** One developer wrote the notes and graded the answers. By that grader's own marks 29 of the
  311 are close calls: with half of them against her 92.5%, with all of them 88.1%. Round 18's program did about
  three points better on this set than on its own. Nobody else has graded an answer or read a new note.

**Where the gate stands.**

1. *On public questions* (7,371 sealed, Round 16): **not met.** 75 answers, 55% helpful. With the notes of Round 19
   she gives 83; the 15 new ones were read and not graded. No bar will reach nine in ten there.
2. *On questions from the course written by another assistant:* **met on the newest set, by one grader.** Rounds 17
   and 18 (1,618 questions): 89.6% of 106 answers, then 87.5% of 64. Round 19 (2,528 new questions, after the notes
   were mended): 97.2% of 320 graded answers, interval 94.7 to 98.7%. With half of that grader's close calls counted
   against her 92.5%, with all of them 88.1%. These are not students' questions.
3. *What the same runs show beside it:* of all her replies, 99.5% (public) and 98.5 to 99.5% (course) are a helpful
   answer or an honest stop; in Round 13 it was 82% and about 67%. That is what "she must learn when to ask rather
   than confidently guess" asked for. It is not the gate the owner set.
4. *Why the notes were the place to mend:* her misses in Rounds 17 and 18 were mostly notes found for a thing they
   name and do not explain ("read a register", "svd2rust", what PAC stands for, "memory mapped"). Round 19 made each
   note say what it claims or stop claiming it, and wrote the notes students asked for next. A third of her note
   answers in Round 19 came from notes one day old, and 109 of the 111 that were graded help.
5. *What comes next without the owner:* the nine misses of Round 19 name small mends (study 29, section 7), and the
   questions she sets aside name more notes: she stops on five questions in six. Neither is needed for the gate as
   it was measured.
6. *What stays with the owner:* a second reading of forty graded answers, by him or a classmate, which is the one
   check the developer cannot make. A sheet with the forty questions and her full replies is ready
   (`scratch/round19/second-grader/sheet.md`, drawn with a seed from the 320; the grades are in
   `docs/research/round19/graded.tsv` and the 29 close calls in `close-calls.tsv` beside it). Then questions that
   classmates write (`scratch/round14/learner-questions-plan.md`), as the confirmation an assistant's questions
   cannot give; and the word on the release.

The owner decides whether v0.1.0 goes out on this measurement, waits for a second grader, or waits for classmates'
questions. Until he says so it is held.

## Gate 5. Checks only a person can do

- Watch the intro and the full-screen start on this PC and on one other.
- Listen to a sample of Lia's voice through speakers.
- Use the menus, pickers and editor with a real keyboard and mouse.
- Upload to each owned board (RP2040-Zero, ESP32-C3 SuperMini).
- An independent reviewer (a classmate or teacher) reads a sample of Lia's notes. 38 of the 329 were written in
  Round 19 and nobody else has read them (`docs/research/round19-note-sources.md` says where their facts come
  from).

## Gate 6. Code and the version

Rounds 7 to 13 and Gates 1 to 3 are committed on `curriculum-and-lia` as `c090a69` (19 December, after run
`20261219-095704` passed), and a clean checkout of that commit builds (14 min, the lock tests pass; without
the voice bank, which is not in Git by design). Not pushed. Round 14's record, the encoder and the declared
questions followed on 20 December with the gate off (quick run `20261220-003129`; she answers as in Round 13).
Round 15's record, the checker's code and the faster forward pass followed the same morning, again with the
gate off (quick run `20261220-063438`). Round 16 followed in the afternoon with the gate on (quick run
`20261220-160528`, commit `ac1c2c3`): the package in `scratch\msix` is older than this Lia and has to be made
again, from a build that carries the encoder (`liyab --version` says when it does not, and
`packaging\make-msix.ps1` refuses it). Round 17 followed in the evening: a measurement, with no change to the
program (`1a75fcd`). Round 18 followed it with the mends of study 28 (quick run `20261220-192256`, commit
`3c12877`). Round 19 followed in the night with the notes mended and 38 written (quick run `20261221-002852`).
None of these is pushed, and the window and firmware stages have not run on any source since 19 December.
Before the release: merge to `main`, run the full verification on that commit, build from a clean checkout of
it (proof that the repository alone builds: the lock files of the crate sets are guarded in `.gitignore`),
tag `v0.1.0`, make the package from the tag.

## Only the owner can do

- Partner Center account (free for individual developers) and reserving the name "Liyab IDE".
- Putting the repository on GitHub (push), so that the privacy policy has its public address.
- Running the App Certification Kit as administrator (Gate 2), or letting it be run.
- The age rating questionnaire, and submitting the package.
- Gate 4, after Round 19: reading forty of the graded answers, or asking a classmate to
  (`scratch/round19/second-grader/sheet.md`, about fifteen minutes), and saying whether v0.1.0 goes out on what is
  measured: 97% of the answers she gives to course questions written by an assistant, by one grader, 92.5% with half
  of the close calls against her, and 55% on public questions, where she answers about one in ninety. And, when he
  can, getting questions from classmates who do not know Lia's notes (`scratch/round14/learner-questions-plan.md`;
  saved as a file, not pasted into the chat).
- Done on 19 December: Windows Sandbox turned on; the Lia gate set (at least 90 to 95%).

## Order of work

Gates 1 to 3 are done as far as this computer allows, verified and committed. Rounds 14 and 15 measured, no
candidate; Round 16 turned the gate on and measured it on sealed public questions; Rounds 17 and 18 measured her on
questions from the course written by another assistant: about seven answers in eight help. Round 19 mended the notes
and measured again on 2,528 new questions: 97% by one grader, and over nine in ten also when half of the close calls
are taken off. Next, with the owner: a second reading of forty graded answers, and his word on Gate 4. Then, in this
order: the full verification on an idle desktop; a new package from a build that carries the encoder; the App
Certification Kit and the Partner Center steps; the ESP32 and Microsoft's installer in the sandbox; Gate 5; Gate 6
last. Beside it, when there is time: the nine misses of study 29, more notes for what she sets aside, and whether an
upload should try a port a second time (the test record of Round 19).
