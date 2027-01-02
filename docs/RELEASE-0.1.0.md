# Releasing Liyab IDE 0.1.0 in the Microsoft Store

**Status, 2 January 2027: not released. The program is frozen, and its release checks are next.** On 1 January the owner said: "lets release it to ms store then. then lets just keep improving Lia". So 0.1.0 does not wait for the 90 of 100
any more, and the listing says what Lia is. Rounds 20 to 30 came after the package of 22 December: a bank of 91,253 answers, a judge that was taught anew, words for an error, tips before an upload, programs for a wish and for a request
with details, a talk that goes on, chats that are kept, a serial monitor that holds still, seven lessons, a library for LED strips, drawings on an OLED.

| Gate | What it asks | Where it stands for this program |
|---|---|---|
| 1 | From install to a blinking board, with no terminal | passed on 22 December with the package of that day. Once more with the new package |
| 2 | The package, Microsoft's certification kit, a clean Windows | the same |
| 3 | The listing: texts, pictures, privacy policy | written anew on 1 January after Microsoft's pages were read again ([STORE-LISTING.md](STORE-LISTING.md)) |
| 4 | What is said of Lia is true | the listing says that she picks from what is written, and that she can be wrong |
| 5 | Five checks that only a person can do | the owner's, on the page he is given ([STORE-SUBMISSION.md](STORE-SUBMISSION.md)) |
| 6 | The full verification, and a clean checkout that builds | next |

**About Lia, in numbers that the listing has to bear:** what she says for sure is right 77 to 89 times of 100, and what she shows as her best guess 41 to 60 times ([study 43](research/43-what-is-stored-and-what-is-chosen.md)). Of 301 requests for a
program that strangers had written, 32 of 100 get one that fits, and one in six gets nothing that helps ([study 44](research/44-what-was-asked-for-and-what-she-gave.md)). All of it was graded by an AI and by no person. She picks from what is written and
puts programs together by rules, and no language model runs in Liyab.

## What was said on 22 December 2026

**Status, 22 December 2026, 10:51: not released. The deep check the owner asked for is done, its 28 mends
are verified in one piece, the package is made from that program, and it passed the certification kit and the tests on
a clean Windows.** At 03:15 on 21 December the owner said: "keep working on this. so we can upload it soon to MS
Store", taken as his word that v0.1.0 goes to the Store with Lia as Round 19 left her (Gate 4). At 15:03 he said: "run
verfications, deep check the codes for any bugs, and any visual bugs before we release anything." The deep check found
26 faults and mended them in the source, each with a test where a test can hold it ([TESTS.md](TESTS.md), its second
section). Among them: a sketch nested deep ended the program, the serial monitor hid the line a board wrote last in a
low window, what Liyab remembers was written only when its window closed, and a program too large for its chip was told
that "the last step failed". The tests on a clean Windows then found two more ([TESTS.md](TESTS.md), its first
section): on a Windows set to light, as Windows comes, every menu was pale grey with white words that cannot be read
(this computer is set to dark, so no verification here could show it), and with no network Get ready gave curl's
warning as its reason, where curl had said "Could not resolve host". Both are mended (`13c1ff5`, `2423e9b`), and what
rests on the program was done again with the mended one:

- the full verification `20261222-081852` passed every stage on the mended source, in 2 hours 3 minutes: 124 runs
  of the window at four sizes with 1,816 assertions, and 2,904 firmware builds for ten boards among them (Gate 6);
- a clean checkout of that commit builds (Gate 6), and the checker of the run gives the 2,528 questions of Round 19
  the replies that were graded, byte for byte (Gate 4);
- the Store package is made from the very program that run worked, as version 1.1.0.0, and on a clean Windows it
  passed the certification kit, was installed, started and used for two boards, and with no network said why Get ready
  stopped in curl's own words (Gates 1 and 2);
- the nine pictures of the listing were taken again by that program. Two were looked at at full size, and seven were
  held against the pictures before by their points (Gate 3). Before anything is sent, each of the nine is looked at.

![The File menu on a Windows set to light, before and after the mend](pictures/deep-check-light.png)

What is left is the owner's: the developer account and the name in Partner Center, three values copied back, the
word to push, the five checks of Gate 5, and Submit. What was not done at all, and is said in the listing or below:
Lia was graded by one grader, who also wrote her notes; the ESP32, S2 and S3 were not tried on a clean PC; no
computer in S mode and no screen reader was tried; and no person has used this build yet, the scripts worked its
window. In the listing: with a Windows user folder named with a letter beyond A to Z, such as ñ, the ESP32, S2 and S3
do not build, and Liyab says so and what to do.

Sources for the Store rules, read on 21 December 2026:
[Microsoft Store Policies 7.20](https://learn.microsoft.com/windows/apps/publish/store-policies), the
[package requirements for MSIX](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/app-package-requirements)
and the [readiness checklist](https://learn.microsoft.com/windows/apps/publish/store-readiness-checklist).

## Gate 1. From install to a blinking board, with no terminal (the largest gap)

**Status, 19 December 2026, 08:00: built and proven, on this computer with the owner's Rust and
Visual Studio hidden, and on a clean Windows in Windows Sandbox, from the Store package. Proven
there again on 21 December with the package of the release, with its first start and with no
network, and on 22 December with the package of the program the deep check mended. Left: the
ESP32, S2 and S3 on a clean PC (Microsoft's installer needs a person to press Install), a
person's upload to the two owned boards, probe-rs for STM32 upload.**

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
- **On a clean PC again (Windows Sandbox, 21 December, 12:31 to 12:53), from package 1.1.0.0 with
  the program the full verification worked.** No Rust, no Visual Studio, no Visual C++ runtime, no
  graphics driver; installed in 11 s. *First start, from the Start menu with no options, as a
  student starts it* (the scripts never went this way before): its window after 1.8 s, the intro,
  then the window filling the sandbox's screen of 1076 x 525 with Lia saying her greeting; it
  answered Windows at 3, 8, 14 and 24 s, and closed with 0 when asked. *RP2040-Zero:* Get ready,
  then Verify: "It builds, in 17 s", 45 kB of 2 MB; 693 s in all, on a computer short of memory (the
  card says about 8 minutes; it was 373 s on 19 December). *ESP32-C3 SuperMini:* "It builds, in 14
  s", 62 kB of 4 MB; 570 s in all. Liyab's home was inside the package (2.4 GB after both boards)
  and nothing in the user's own AppData. Log and pictures: `scratch/release/clean-pc-20261221`.

  ![The first start from the Start menu on a clean Windows: the intro](pictures/release-first-start-intro.png)

  ![From the package on a clean Windows: Get ready, then Verify, for the RP2040-Zero](pictures/release-clean-pc-built.png)

- **When nothing can be fetched (21 December).** *On a clean Windows with no network at all*
  (`packaging/sandbox-test.ps1 -Offline`, 12:57): the package installed, the first start went as
  with a network (its window after 3.9 s, answering throughout, closed with 0), and Get ready for
  the Raspberry Pi Pico stopped after six seconds and said so on its card: "Get ready stopped",
  "Could not fetch https://static.rust-lang.org/... Is the computer online?", then what curl said
  ("Could not resolve host"), and a button "Get ready again". Verify then said "Rust is not
  installed on this computer" and "Press Get ready in the Tools list on the left". The program ended
  as it was asked to, 20 s after its start. From a terminal the same: `liyab-check setup` ended with
  "Not ready" and the same reason. *On this computer* the same had been seen in the morning with
  every request sent to a closed port (`scratch/release/no-network-host.ps1`), and there Lia also
  answered a question afterwards. One blemish was seen there: before curl's own words the card
  showed the marks of its progress bar. The deep check of that evening mended it ([TESTS.md](TESTS.md)).
  Logs and pictures: `scratch/release/clean-pc-20261221-no-network`.

  ![With no network: Get ready says why it stopped](pictures/release-no-network.png)

- **Done since 19 December:** every example, lesson and recipe built with the lock files in place,
  in the full verifications `20261219-095704`, `20261221-052245`, `20261221-230006` and
  `20261222-050004` (2,904 compiler cases in each of the last three).
- **Left for Gate 1.**
  - The ESP32, S2 and S3 on a clean PC: Microsoft's installer opens its own window there, and
    someone has to press Install in it, so this test needs the owner beside the sandbox.
  - A Windows user folder named with a letter beyond A to Z, such as ñ: the ESP32, S2 and S3 do
    not link there, because the linker of those chips reads the list the compiler hands it in
    another alphabet. Liyab says so and what to do; the listing says so. A mend waits for a later
    version ([TESTS.md](TESTS.md)).
  - A person uploads to the RP2040-Zero and the ESP32-C3 SuperMini (never the thesis ESP32-S3).
  - STM32 upload needs probe-rs, not bundled yet.

## Gate 2. A Store package

**Status, 22 December 2026: made again from the program the verification of the mended source worked
(`5de9e0f0...`, from run `20261222-081852`). It passed the Windows App Certification Kit on a clean Windows and was
installed, started and used there, with a network and with none. Left: the identity from Partner Center.**

- **Choice: MSIX.** Microsoft signs MSIX packages and hosts them for free. An EXE or MSI installer would need a paid
  code-signing certificate from a trusted authority, a versioned download URL on our own server and a silent install
  (policy 10.2.9).
- **`packaging/make-msix.ps1`** makes it with the Windows SDK's own tools (MakePri, MakeAppx, SignTool): `liyab.exe`
  with Lia's voice and her encoder, `tools\espflash.exe` with its MIT and Apache licences, `LICENSE.txt`,
  `THIRD-PARTY-NOTICES.txt` (`packaging/notices.py`), 29 logos drawn by the code (`liyab --logos`, one
  `resources.pri` with every scale), and the manifest `packaging/AppxManifest.xml`: a full-trust desktop program for
  Windows 10 1809 and later, with the alias `liyab` for a terminal.
- **The version of the package is 1.1.0.0, not 0.1.0.0.** The Store takes no package whose first number is 0, and
  keeps the fourth number for itself (Microsoft Learn, App package requirements for MSIX app, read on 21 December
  2026). So the package of Liyab A.B.C is A+1.B.C.0, which keeps later versions in order: 0.2.0 will be 1.2.0.0.
  Liyab itself still says 0.1.0. The script refuses a version that begins with 0. Until 21 December the test package
  was 0.1.0.0, and Partner Center would have turned it down at the upload.
- **Which program goes in.** The package is not made from a fresh build. `-Run ID` names a full verification:
  the script takes the very file that run's window stage worked (`scratch\verification\ID\windows\liyab.exe`),
  refuses unless the run passed and the file still has the hash the run wrote down, and prints that hash. Until 21
  December every `cargo build` linked `liyab.exe` again with another hash, because `crates/liyab-core/build.rs`
  watched for a file that is not there (`assets/lia-check.bin`), which Cargo takes as changed every time. The deep
  check mended that: two builds of one source give the same file now. The rule stands all the same.
- **The notices.** `THIRD-PARTY-NOTICES.txt` names the 194 crates built into `liyab.exe` with their licence texts,
  the two fonts, the model the voice was recorded with, and since 21 December Lia's sentence encoder:
  all-MiniLM-L6-v2 (Apache License 2.0) with its source, its revision and what was changed, and the MIT licence of
  Microsoft's MiniLM that it was trained from. The encoder had been inside the program since Round 16 and in no
  notice. The script now refuses a notices file that does not name each of them.
- **Test signing.** `-TestSign` signs a copy with a certificate made in the current user's store, for test computers
  only; the Store signs the real one.
- **The Windows App Certification Kit** (10.0.26100.7705), in Windows Sandbox, a clean Windows 10 where the script
  is an administrator (`packaging/sandbox-wack.ps1`, 21 December). **On the package of the verified program**
  (`a5574f70...`, program `c26b555b...`), 12:16 to 12:25: **PASS**, 24 tests in 530 s. One optional test does not
  pass and is not counted: "Blocked executables", which says that the program starts other programs and so will not
  work on Windows in S mode. That limit is in the description. Two runs before it, on the night's first test package
  (the same source, the program of full run `20261221-033356`): 04:41, FAIL, for a reason that had nothing to do
  with Liyab, because six tests read the metadata of Windows Runtime, which the SDK brings and the kit alone does
  not ("The platform metadata directory does not exist"); and 05:01, with four small installers of the SDK beside
  the kit, PASS, 24 tests in 751 s. The kit runs once more on the package that carries the Store's names, before the
  upload. Reports: `scratch/release/wack-20261221-package3` and `scratch/release/wack-20261221`. **On the package of
  the night of 22 December** (`c531454b...`, program `22acc64a...`, from run `20261221-230006`): Windows Sandbox
  refused the logon command of the kit at 02:57 ("0x800705b4, the timeout period expired") while the owner's own
  jobs held every processor; the sandbox was closed, and at 03:27, with his jobs quiet, the kit ran: **PASS**, 24
  tests, 458 s (`scratch/release/wack-20261222-package4`). On the package of the light mend (`d27a5674...`, program
  `f6edc6f3...`, from run `20261222-050004`), 07:40 to 07:47: PASS, 24 tests, 297 s
  (`scratch/release/wack-20261222-package5`). **On the package of the release** (`5de9e0f0...`, program
  `a47821e2...`, from run `20261222-081852`), 10:27 to 10:33: **PASS**, 24 tests, 295 s, the same optional test not
  passed (`scratch/release/wack-20261222-package6`).
- **Proven on a clean Windows** (`packaging/sandbox-test.ps1`, 21 December, package 1.1.0.0): installed in Windows
  Sandbox in 11 to 16 s; started from the Start menu with no options, as a student and a tester of the Store start
  it, where the intro plays, the window fills the screen, the program answers Windows throughout and closes when
  asked; Get ready and Verify for two boards; and the same start and an honest stop of Get ready with no network
  (Gate 1 above has the numbers). What Get ready installs is in the package's own folder, so uninstalling removes
  it. First proven so on 19 December with the package of that day. Proven so again on 22 December on the package of
  the release (`5de9e0f0...`): installed in 7 s, Get ready and Verify for the RP2040-Zero and the ESP32-C3 SuperMini,
  and with no network a stop that says, in curl's own words, why (`scratch/release/clean-pc-20261222-release` and
  `clean-pc-20261222-release-no-network`). A Windows in the sandbox comes set to light: there the clean-PC tests of 21
  and 22 December showed the fault of Liyab's look that `13c1ff5` mends ([TESTS.md](TESTS.md)).

  ![Tools on a clean Windows set to light, before and after the mend](pictures/deep-check-light-sandbox.png)

  ![The window after the intro, on the first start from the Start menu on a clean Windows](pictures/release-first-start-window.png)

- **Left for Gate 2.** The identity: the three values of the Product identity page of Partner Center, once the name
  is reserved. The package is made again with them, not test-signed, a test-signed copy goes through the kit and the
  clean-PC test once more, and the package is uploaded ([STORE-SUBMISSION.md](STORE-SUBMISSION.md), steps 3 and 4).

## Gate 3. Store listing and policies

**Status, 21 December 2026: ready to paste.** [STORE-LISTING.md](STORE-LISTING.md) holds every text of the
submission in a block of its own: the description with the dependencies and their sizes first, the features, the
search terms, the licence terms, the notes for certification and the reason for `runFullTrust`, and nine pictures
of 1366 x 768 with their captions, taken by the program the full verification worked (`docs/pictures/store`, taken
again on 22 December by the program of run `20261222-081852`; two of the nine were looked at then, and seven compared).
[STORE-SUBMISSION.md](STORE-SUBMISSION.md) is the owner's list of what to click, in order, from opening the account
to pressing Submit. `docs/PRIVACY.md` says that Liyab collects nothing. The Report button under every answer of Lia
opens a GitHub issue with the question and answer filled in, and sends nothing by itself. Left for the owner: the
account, the name, the privacy policy at a public address (it is one once `docs/PRIVACY.md` is on GitHub), the age
rating questionnaire, and the last look.

Changed on 21 December, on reading Microsoft Store Policies 7.20 and Microsoft's readiness checklist
for MSIX packages against the draft:

- "Arduino" was one of the seven search terms. A search term may not be the title of another product (10.1.3). It
  was taken out, and the description, which says that Liyab works the way the Arduino IDE does, now also says that
  Liyab is independent and not affiliated with Arduino, Espressif, Raspberry Pi or STMicroelectronics.
- Two limits were not in the description and are now (10.1.1): Liyab is not for Windows in S mode, which does not
  run the compilers that Get ready downloads, and it does not work with a screen reader yet. The first is from
  Microsoft's pages and the certification kit's optional test, and was not tried on such a computer.
- The product declarations: accessibility stays unticked, and so does generative AI. Lia's answers are written notes
  and programs put together by rules, and her voice is recordings made beforehand (11.16 is about content a model
  makes while the program runs).

| Rule | What Liyab does about it |
|---|---|
| 10.5.1 privacy policy, always required for packaged desktop programs | `docs/PRIVACY.md`: Liyab sends nothing about the student; it downloads tools only when asked; serial data stays on the PC. Its address is given on the Properties page. |
| 10.2.4 dependencies first in the description | The first paragraph: the internet the first time, Rust, the crates, Espressif's Rust and Microsoft's C++ Build Tools, each with its size. |
| 10.2.2 no code fetched that changes what the product is said to do | What Get ready fetches is compilers and crates, named in the first paragraph of the description and in the notes for certification. They build the student's program. Nothing of Liyab itself is fetched or changed. |
| 10.2.3 no secondary software that does not serve the product | Get ready installs compilers only, into Liyab's own folder, and only when its button is pressed. |
| 10.2.7 a clean uninstall | What Get ready installs is inside the package's folder, so uninstalling removes it. Seen in Windows Sandbox. |
| 10.2.4 no driver, no service; 10.2.8 no Windows setting changed | Liyab installs no driver and no service, and its own code changes no setting of Windows. While its window is in front it answers `QueryCancelAutoPlay`, the question Windows asks a window before it opens a drive, so that the drive of an RP2040 does not pop up at every upload: the documented way, and no setting is touched. |
| 10.1.1 accurate description, with limits | What Lia can and cannot do, which boards build and which upload, S mode, screen readers. No claim beyond what was run. |
| 10.1.2 fully functional | Gate 1, and the full verification. |
| 10.1.3 search terms | Seven, none the title of another product. "Rust" is the first word of a game's title in the Store; the listing says what to write if certification objects. |
| 10.3 testable | The notes for certification: six steps a tester can do with no board and no account. |
| 10.4.1 tell the student when the PC cannot run it | The package installs only on Windows 10 1809 or later. With no graphics card that has Direct3D 12, the window is drawn by Windows' own software renderer, as it was in the sandbox. A message at start for a computer where even that fails is not written. |
| 10.4.2 start promptly, stay responsive, also with no network | The window stage of the full verification: 124 runs, none hung. On a clean Windows, started from the Start menu, the package shows its window in two to four seconds, answers Windows throughout and closes when asked, with a network and with none. With no network Get ready stops in six seconds, says why and offers to try again, and the program goes on working (21 December, Windows Sandbox). The certification kit passed. |
| 10.6 capabilities | `runFullTrust` only, with its reason in the submission. |
| 10.7 localization | English only, the program and the listing. |
| 10.14 account type | An individual account: one developer working on his own, under his own name, and nothing is sold. |
| 11.11 age rating | The IARC questionnaire in Partner Center: every answer is no. |
| 11.16 live generative AI | None. The listing says what Lia is, and the Report button is there anyway. |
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

**The owner's word, 21 December, 03:15:** "keep working on this. so we can upload it soon to MS Store". He had the
result above in front of him, with what it rests on. It is taken as his word that v0.1.0 goes to the Store with Lia
as Round 19 left her: nothing of her was changed after it, and the program the full verification built gives the
2,528 questions of Round 19 the same replies as the frozen program of that round, byte for byte (21 December, 06:49,
`scratch/release/equivalence-r19`). The second reading of forty answers and classmates' questions stay open as point
6 says, and hold nothing up. Pressing Submit is his own act in Partner Center, so the last word is still his.

## Gate 5. Checks only a person can do

None of them was done. They are step 7 of [STORE-SUBMISSION.md](STORE-SUBMISSION.md), to do before Submit:

- Watch the intro and the full-screen start on this PC, and on one other when there is one.
- Listen to a sample of Lia's voice through speakers.
- Use the menus, pickers and editor with a real keyboard and mouse.
- Upload to each owned board (RP2040-Zero, ESP32-C3 SuperMini; never the thesis ESP32-S3).
- Read the description of the listing once as a stranger would.

And, when there is someone to ask: an independent reviewer (a classmate or teacher) reads a sample of Lia's notes.
38 of the 329 were written in Round 19 and nobody else has read them (`docs/research/round19-note-sources.md` says
where their facts come from).

## Gate 6. Code and the version

**Status, 22 December 2026: the commit is verified and tagged on this computer, and not pushed.**

- **The commits.** Rounds 7 to 19 and Gates 1 to 3 are on the branch `curriculum-and-lia`. Round 19 is `80eae9a`.
  The release work of 21 December follows it. `d147409` holds the packaging (the version of the package, `-Run`, the
  notice of the encoder, the scripts for the certification kit, for the first start and for the test with no
  network, the scenes of the Store pictures) and the documents of the listing, and `c198d2c` what the three tests in
  the sandbox showed that afternoon: neither changes anything of the program. Then the deep check the owner asked for
  at 15:03 changed the program: `3c301bd` mends sixteen faults and `68118cd` ten more, each with its tests
  ([TESTS.md](TESTS.md)), and `7adce53` records their verification. The clean Windows of that package showed one
  more, and `13c1ff5` mends it: Liyab's look on a Windows set to light. The test with no network on the package of
  that showed another, and `2423e9b` mends it: what Get ready says curl said. The commit that holds this document adds
  the record of that source's verification and of its package. It changes nothing a build reads, so the source mark
  of the verifier is the same before and after it: `39f5d9c9...`.
- **A clean checkout builds.** The 1,002 tracked files of `2423e9b` and nothing else
  (`scratch/release/clean-checkout.ps1`, 22 December, 09:21 to 09:30, at below-normal priority beside the
  verification's firmware stage): the workspace in 6 min 50 s and the seven lock tests in 1 min 19 s. Before it the
  same for `13c1ff5` (06:08 to 06:17), for `68118cd` (997 files, 01:01 to 01:12) and on 21 December for `80eae9a`
  (968 files). Without Lia's voice and without her encoder, which are not in Git by design: the
  repository alone builds a Liyab that says so (`liyab --version`), and `packaging/make-msix.ps1` refuses to package
  it. The Store package is made on the developer's computer, from the program the full verification worked.
- **The full verification on this source:** run `20261222-081852`, 08:18:53 to 10:22:20 on 22 December, passed
  every stage. Host: 430 workspace, 29 kit and 65 verifier tests (5.5 min). Course: 401 lessons, 384 quizzes, 2,886
  programs parsed. Speech: 3,101 clips. Assistant: the gate at work, every contract and guard of Rounds 8 to 13, and
  their 628 field answers as graded (8.2 min). Windows: 124 runs, 31 scenarios at four sizes, 1,816 assertions, 900
  captures (42.5 min). Firmware: 2,904 compiler cases on ten boards, deliberate errors among them, none failed, six
  reviewed timer warnings (66.8 min). `liyab.exe` is `a47821e2...` and `liyab-check.exe` `8d04f424...`; with that
  checker Lia's replies to the 2,528 questions of Round 19 are byte for byte the graded ones. The verifier and the
  windows it opened ran at above-normal priority; the compilers did not. Four runs before it are not the one this
  release stands on: `20261221-052245` passed every stage in the morning of 21 December, on the program before the
  deep check; `20261221-191643`, on `3c301bd`, passed its first five stages and was paused in its firmware stage, at
  166 of 2,904 cases, when ten more faults had been found; `20261221-230006`, on `68118cd`, passed every stage that
  night, and its package showed on a clean Windows the fault `13c1ff5` mends; and `20261222-050004`, on `13c1ff5`,
  passed every stage that morning, and the test with no network on its package showed the fault `2423e9b` mends.
- **`main` and the tag.** The commit that holds this document is the release commit. `main` is moved forward to it
  (a fast-forward: nothing is merged by hand) and it is tagged `v0.1.0`, both on this computer only. The tag stood on
  `c198d2c` from 21 December, 13:09, and on `7adce53` from 22 December, 03:25, until this commit was made. Nothing is
  pushed: the owner says when.
- **What the verifier still prints.** Every run ends with "v0.1.0: HELD", also this one. That is by design. The
  checks it can count ask that none of the 628 field answers of Rounds 9 to 13 be off the point, and seven are (1,
  1, 4, 1 and 0). Its last reason is always the same: finite tests cannot guarantee every future answer. A technical
  pass is not an authorization, and the verifier never publishes. The release is the owner's word.
- **Left for Gate 6:** the push, on the owner's word. GitHub's `main` is still the commit of 15 December.

## Only the owner can do

In this order; [STORE-SUBMISSION.md](STORE-SUBMISSION.md) says what to click.

1. Open the developer account (free for an individual, with an identity document and a selfie) and reserve the
   name "Liyab IDE".
2. Copy the three values of the Product identity page into the chat. The developer then makes the package for the
   Store with them, from the same program, and tests a copy of it on a clean Windows as on 21 December: the
   certification kit and the clean-PC test. That takes about an hour and 4 GB of free memory, so no other heavy
   job should run on the computer meanwhile.
3. Say "push". GitHub then has the commit, the tag `v0.1.0` and the privacy policy at its public address.
4. The five checks of Gate 5.
5. Fill in the submission from [STORE-LISTING.md](STORE-LISTING.md), upload the package and press Submit for
   certification.
6. When he can, and holding nothing up: read forty of Lia's graded answers, or ask a classmate to
   (`scratch/round19/second-grader/sheet.md`, about fifteen minutes); get questions from classmates who do not know
   her notes (`scratch/round14/learner-questions-plan.md`; saved as a file, not pasted into the chat); try the
   ESP32, S2 or S3 on a clean PC, where Microsoft's installer needs a person to press Install.

Done by him: Windows Sandbox turned on, and the gate for Lia set (19 December); the word to go for the Store (21
December).

## Order of work

Done, in the order it was done: Gates 1 to 3 as far as this computer allows (19 December); Rounds 14 to 19 for
Gate 4 (19 to 21 December); the owner's word (21 December, 03:15); then, the same night and morning, the clean
checkout, the certification kit on a first package, the full verification, the package from its program, the
listing and its pictures, a commit and the tag; after noon, when the computer had its memory back, the
certification kit on that package, the clean-PC test with its first start, and the test with no network. Then the
owner's second word (15:03): the deep check, its 26 mends in two commits, a verification paused when more was found,
and through the night the full verification of the mended source, a clean checkout of it, the package from its
program and the pictures of the listing taken again. The sandbox was refused at 02:57 while the owner's own jobs ran,
and at 03:27, when they were quiet, the certification kit and the clean-PC test passed on that package. The clean-PC
test showed the 27th fault, a Windows set to light; its mend, the full verification of it, a clean checkout and
the package from its program followed, and on that package the certification kit and the clean-PC test passed and the
test with no network showed the 28th, what Get ready says curl said. Its mend, once more the full verification, a
clean checkout, the package, the pictures of the listing, and on that package the certification kit, the clean-PC
test and the test with no network followed through the morning of 22 December.

Next, with the owner: the account and the name; the three values; the package for the Store, and on a test-signed
copy of it the certification kit and the clean-PC test once more; the push; Gate 5; the submission. Microsoft says
certification can take up to three business days.

After the release, for 0.1.1 or 0.2.0: a second grader for Lia and questions from classmates; the nine misses of
study 29 and more notes for what she sets aside; a message at start for a computer whose graphics cannot draw the
window; probe-rs for STM32 upload; the ESP32, S2 and S3 on a clean PC, and in a user folder named with a letter
beyond A to Z (Liyab could hand cargo the short name of its home, or write the linker's list again in the ANSI code
page: neither was tried); a screen reader; poster and box art for the Store, drawn by the code; whether an upload
should try a port a second time (the test record of Round 19); and the smaller limits the deep check wrote down
([TESTS.md](TESTS.md)): the plotter draws four numbers of a line, letters of Chinese, Japanese, Korean, Hebrew and
Arabic are boxes, and a long line in Output moves sideways in a window 960 wide.
