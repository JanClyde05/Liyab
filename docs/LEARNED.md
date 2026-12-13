# What went wrong, and what was learned from it

Kept for whoever works on Liyab next, a person or an agent. Each entry is something that
happened on 12 or 13 December 2026, what caused it, what was done, and the rule it leaves
behind. Entries 1 to 20 are of the first day. Entries 21 to 37 are of the night after, when
Lia, her voice, the opening and the mark were made.

## About what to believe

**1. A search that answers in a paragraph was wrong twice in thirty-two, and once it could
not be settled.**
It gave a blink program in the API of 2024. It called a C compiler written in Rust a Rust
compiler for PICs. Asked to confirm the order of the pins of a board, it gave an order that
differs in two places from the one it was asked about. Nothing here says which of the two is
right, so that board has no pin map. It was also right about versions that mattered.
`docs/RESEARCH.md`, section 13.
*Rule: a version, a file name, a line of code or a pin is taken from the source itself, or not at
all. A paragraph is for finding the source.*

**2. The newest crate is not the one that builds.**
`esp-hal` 1.3.0 came out four days before and wants Rust 1.100. This PC has 1.95. A project that
asks for "the latest" would not have built at all.
*Rule: every crate of a chip is pinned to an exact version that was built here, and the set is
changed as one piece, with a run of `liyab-check` after.*

**3. A board was called "Builds" before it was built.**
The ESP32-C3-DevKitM-1 was marked as building because it has the same chip as the board that was
built. It did build when it was run. It could have been wrong: its light is on another pin.
*Rule: "Builds" is written after `liyab-check examples --board <id>` has passed for that board,
not before.*

## About the build

**4. Cargo thought the hidden project belonged to somebody else.**
A project written into a folder under another Cargo workspace fails with "current package
believes it's in a workspace when it's not". Liyab's test folder was inside its own source tree.
*What was done: every project Liyab writes ends in an empty `[workspace]`, which says "I am my
own". Rule: a generated project must build wherever its folder happens to be.*

**5. A faster build setting broke one family of chips.**
For a quicker first build Liyab asked for 16 code generation units. With that and size
optimisation together, `xtensa-lx-rt` 0.23.0 does not compile on the `esp` toolchain 1.95.0.0
("invalid operand for instruction: rsr a3, LBEG"). The RISC-V chips were fine, so it showed only
when the ESP32, the S2 and the S3 were tried. `docs/TESTS.md`, section 4.
*How it was found: the failing compiler command was run by hand and its options taken away one at
a time. What was done: one unit for the crates under a sketch, on Xtensa only. Rule: a setting
that changes how code is generated is tried on every family before it is kept.*

**6. A sketch pays for a crate the first time it names it.**
Liyab gives a sketch only the crates it names, which is why a blink builds in about a minute
and takes 58 kB. The price: the first sketch that names the radio builds the radio then, 40 to
90 s once. After that it is seconds.
*Rule: the window says so before the wait, not after ("the first build for this chip takes
minutes"). The same should be said for the first use of the radio. It is not yet.*

**7. Verify was held up by a tool that only Upload needs.**
The check for what is missing counted `espflash`, so on a PC without it a program could not even
be checked. It did not show here, because this PC has `espflash`. It was found by reading.
*What was done: `toolchain::first_missing` leaves the upload tool out unless an upload is wanted,
with a test. Rule: what passes on the PC it was written on says nothing about an empty PC. Test
with nothing installed.*

## About the window

**8. Eleven faults were found by looking, none by reading the code.**
Text cut in the middle of a word, a port name too long for its box, an empty editor called
"empty.rs", "Light: none" for an Arduino Uno, a reason written in red on one line that ran off
the screen, the pin map under the fold, a plot that did not say which line was which. The list
is in `docs/TESTS.md`, section 5.
*Rule: a screen is not done until a picture of it was looked at. A script that works the
application and saves pictures costs an hour to build and found all of these.*

**9. The plot drew a sentence.**
"I have said this 0 times" has a number in it, so the plot began with a point at 0 and the scale
was wrong for everything after.
*What was done: a line is plotted only when the whole line is readings (`ports::readings`).
Rule: decide what is data by the whole line, not by finding a figure in it.*

**10. A text promised a button that does not exist.**
An explanation said the Tools list "has a button for each thing that is missing". It has the
command to run, not a button.
*Rule: a sentence that names a control is checked against the screen. Found late, by reading all
the explanations again.*

**11. Unknown was shown as "none".**
A record with no light in it was shown as "Light: none". For a planned board that only meant
nobody had filled it in.
*Rule: what is not known is left out. "None" is a fact and has to be true.*

## About the documents

**12. A table used one word for two things.**
`docs/RESEARCH.md` said "listed" of boards that are in the application and of boards that are
only in that table, and "recipe written" where the application has no recipe.
*What was done: three words, each defined under the table. Rule: after the code changes, the
tables that describe it are read again against it.*

**13. A list of what the tests check was first written from memory, and one line was wrong.**
*Rule: what a test holds to is copied from the test.*

**14. The pictures in the documents were of an earlier build.**
The window was changed after the pictures were taken. The scripts were run again with the last
build, each picture was looked at again, and the nine that are kept were copied again.
*Rule: a picture in a document is of the program that is handed over. After the last build, the
scripts are run once more.*

**15. The size of the application was written as 11.8 MB and as 12.4 MB.**
Both were the same 12,384,768 bytes of that build: 12.4 counted in millions, 11.8 counted in
1,048,576s.
*Rule: a size is written once, with the bytes beside it.*

## Found on the last evening, by trying other sizes of window

**16. A check for one thing found another.**
The window was tried at 1100 by 620 to see whether it fits. It fits. But the script for it
opened an example after a lesson's build had failed, and the bar said "The build failed before
it reached your program" about a program nobody had built. How the last build went was kept
when the program in the editor changed.
*What was done: what a build said is forgotten in the one place where the editor is given
another program (`set_buffer`), not in each thing that calls it. Rule: what is known about a
thing is let go where the thing is replaced. A new order of the same steps is a new test.*

**17. One sentence decided the width of a panel.**
In a narrow window the sentence beside "Open the monitor" was wider than the room it had. The
row grew, the toolkit let it, and the plot under the row was placed from the grown width: half
of it lay under the next panel.
*Rule: in a row, text takes the room that is left and ends in "…". It never sets the width.*

**18. The smallest window was larger than a small screen.**
1100 by 620 was the least. A 1366 by 768 screen set to 125 % leaves 1093 by 558.
*What was done: the least is 960 by 540, and the window was pictured there. Rule: the smallest
size is taken from the smallest screen a student has, and then looked at.*

**19. A picture cannot say that a sentence is false.**
The scripts saved pictures and somebody had to look at each. The false sentence of entry 16 was
in a corner of a picture that had been taken for another reason.
*What was done: a script can now say what must be read where (`expect bar ...`), and the run
ends with exit code 3 when it is not. It was tried with an expectation that is false. Rule: a
check is tried once on something it should refuse.*

**20. A check that would have passed with the fault in.**
The first check for "going back a step keeps what the student changed" went back one step, to
a step that names no program. The fault was only in the steps that name one. It was seen on
reading the script again, and the script now goes back to those steps. It could not be run
against the faulty program, which had been built over by then.
*Rule: before a fault is mended, the check for it is run and seen to fail.*

## About Lia, the mark and the opening

**21. Lia was drawn again and again, one drawing at a time.**
Each time a drawing was made, put into the program and shown, and the owner said what was wrong
with it: the jacket, the skirt, the neck, the crab's eyes, the fringe, the jaw. The next one was
wrong somewhere else. Twice he refused a drawing outright: "it does not look like Lia at all",
and of the turn from every side, "trash AI slop". It went well when the choices were drawn side
by side, large, next to his own reference, and he could point: "lets go for D" for the mark,
"lets go with this" for her head.
*Rule: a look is chosen by the owner from candidates shown side by side, before the code is
changed. One drawing at a time is one guess at a time.*

**22. A generated film was put into the application as it came.**
The larger Lia was cut out of films a picture model had made. She had white around her, and she
was not the same girl from one film to the next. He said: "please do not use straight from
Gemini Omni. it has white in the background. just trace and recreate it for more consistent."
Traced, she was still not steady, and he set her aside: "until we cant get the animation of
this high pixel variant of Lia into a consistent character."
*Rule: a generated picture or film is something to draw from. What goes into the application is
drawn here, where every frame can be held to the same proportions. The Lia in the application is
drawn in the code, and a test holds her proportions.*

**23. The mark of another application was taken.**
He had written "lean towards how RAMS was made". The mark that came of it was RAMS's own. He
asked: "why did you took RAMS' logo straight to Liyab".
*Rule: to lean towards something is to take its manner, not its mark. A mark is drawn new and
shown as candidates.*

**24. The credit named somebody he had not named.**
The opening credited an organisation. It had been assumed in the first session and never asked.
He said: "Jan Clyde T. Talosig should be the one there."
*Rule: a credit is asked for, not worked out. A test now holds that the creator is named in
full.*

**25. The opening was a mark that faded in.**
He said it "looks week on the animation side", and then what he wanted: "I am expecting a
programming based intro here." It now types a blink, builds it and sends it.
*Rule: the opening of a tool shows what the tool is for.*

## About the scripts and the pictures

**26. A check passed against words that were not on the screen.**
The first script expected Lia's greeting, and passed. The picture of the same run showed other
words. The check read the sentence kept inside the program, and the window shows her greeting in
the words she speaks it in. The script was corrected first, and then failed with exit code 3
against a screen that was right, which showed where the fault was: in the check.
*What was done: `expect lia` reads what is shown. Rule: a check reads what the person sees.
Where what is kept and what is shown can differ, the check goes to what is shown, and one
picture of every run that passes is looked at all the same.*

**27. A picture was not of the moment it was asked for.**
A picture is of the frame after the one that asks for it. The script went on by the clock, so
whenever a frame took longer than the wait after `shot`, the next command was already in the
picture. Nothing failed. It was found because two runs of the same script gave pictures that
differed where nothing moves.
*What was done: it was made to happen on purpose, with a program 4,000 times as long and a
drawer opened right after the picture. Then a script was made to do nothing until its picture
has come, and a test holds that. 27 of the 50 pictures had been open to it. Rule: two runs of
the same script are compared. And a fault found by chance is made to happen on purpose before
it is mended, and the script that does it is kept.*

**28. A stall of the laptop moved the pictures of the opening.**
The opening goes by its own clock, and a script waits by the clock on the wall. When the laptop
stalled for a moment, the pictures of the opening were of other moments than their names say.
The run was made again and was right.
*Rule, not yet kept: what is pictured by time is pictured by the time of the thing itself. The
command for it is in `docs/PLAN.md`. Until it exists, the pictures of the opening are looked at
after every run.*

**29. A script lost its first command to a mark at the start of the file.**
PowerShell writes three bytes before the text when it saves a file as UTF-8. The reader took
them for part of the first word.
*What was done: the reader leaves the mark out, and a test holds that. Rule: whatever reads a
text file expects that mark. Whatever writes one here writes it without.*

**30. A run that takes seven minutes outlived the chat that started it.**
The chat was cut while every script was running at four sizes. What came back afterwards had to
find out what had run and what had not.
*Rule: a long run writes a log whose last line says how it ended. The next thing done is to read
that log and to look for the processes that may still be running, before anything is started.*

## About what is true of the program that is handed over

**31. A comment said when Lia speaks. It was wrong, and it was believed.**
To see a start as a person makes it, the program was started once with no script, its window off
the edge of the screen. A comment at the top of `voice.rs` said when she speaks, and had it
wrong. She says hello when the opening ends. So at about 05:54 on 13 December her greeting was
played through the speakers of the owner's laptop, and the run had already been written down
as a silent one.
*What was done: the comment was corrected, the note of the run was corrected, and the start was
made again with the speaker switched off in the settings. Rule: before a program is started on
somebody's computer in a way it was not started before, the code that makes sound, opens ports
or writes outside its folder is read. A comment is not the code.*

**32. A build that changed nothing gave another file.**
Only that comment had changed, and the new file had another sha256. The two files were compared
byte for byte: 24 bytes differ, all of them the time and the number the linker gives a link. So
what had been run was still what was there.
*Rule: "nothing changed" is shown by comparing the two files, section by section.*

**33. A build that changed two sentences gave another program.**
A sentence of another length moves what comes after it. 61,212 bytes of the code and 4.3 million
of the data differed from the build before. Nothing that had been seen of the build before could
be said of this one.
*Rule: when it cannot be shown that nothing changed, every script is run again with the file
that is handed over, and nothing is built after that.*

**34. Two sentences were left over from the Lia that could turn.**
They show when the pointer rests on her, and they said that dragging turns her. The drawn Lia
does not turn. No script can make such a sentence show, so no picture had it. It was found by
reading every text in the code once the pictures were done.
*Rule: when something is set aside, the words about it are searched for. What a script cannot
reach is read.*

**35. A test that listed its cases by hand was one short.**
The test that every pose has its colours named 22 of the 23 poses. The newest pose was not in
it.
*What was done: the pose was added. The list is still written by hand. Rule: a test of "all"
takes the list from the code.*

**36. Numbers were written from memory.**
"84 tests", "12.4 MB" and "330 packages" stood in documents long after they were 131, 24.5 and
375. The number of script commands was noted as 35 and is 36.
*Rule: a number in a document is counted by a command when the document is written, and the
documents are searched for the old numbers before they are handed over.*

**37. A build was started, and nothing ran, and nothing said so.**
`Start-Process` with a list of arguments splits a path at its spaces, and this folder has one in
its name. The process started, found no script, and ended without a word.
*Rule: a run is started with paths from Liyab's folder and with that folder as the working
directory. After it is started, the process is looked for and the log is seen to grow.*

**38. One face of hers left the family, and it was the one that looked weird to him.**
Kisla and Rami are glad in the same way: each eye shut into a caret of three pixels, and a dark
mouth. Lia's glad face had arcs for eyes and a tongue. He could not say what was wrong with it.
Set beside her sisters, it showed.
*Rule: a face of Lia's is drawn the way her sisters draw that face. When one looks wrong, it is
set beside theirs before anything is drawn again.*

**39. Three sheets settled what many drawings had not.**
Designs for the one face, then the three girls side by side, then three Lias at their pixel
size. Each time he was shown candidates on one sheet, and nothing in the application was
changed. Of one on the third sheet he said "this one sits right for me". The day before, one
drawing after another had been changed in the application and shown to him alone.
*Rule: showing candidates side by side holds for the size of her pixels as much as for her
fringe. Nothing of her is changed in the application until he has pointed at one.*

**40. At half the pixels her arm is one pixel wide, and her hand came off it.**
Her hand used to move a pixel to the side as she waved. With an arm one pixel wide, that put it
alone in the air on two beats of eight. The test said only that the hand moves, so it passed. It
was seen on a sheet of all her poses, made before the application was built.
*Rule: after she is drawn again, every pose is looked at as her crate draws it, on a beat on
which she breathes in and on one on which she does not, and a part that moves is looked at in
each place it goes. Then the application is built.*

**41. She is coarser than her room now, and that was not his question.**
He asked for her at the pixel size of Kisla and Rami. Each pixel of hers is handed to the
window as four, so that nothing else had to move, and the room behind her is still drawn at the
finer size. That is a choice he did not make.
*Rule: when what he asked for brings a second choice with it, the first is done, the second is
left as it was, and he is asked, with a picture that shows it.*

**42. "It keeps the window from being in front" was written of a thing that only asks.**
`--aside` asks Windows not to make a window the one in front. The documents said that it keeps
it from being so. On 13 December the laptop named a scripted window as the program with the
keyboard, once, for a moment.
*Rule: what a setting asks for and what was seen to happen are written as two things.*

## About working on this laptop

Small things that each cost a quarter of an hour.

- A command run through the agent's shell is stopped after 60 seconds. A build is started with
  `tools/run.ps1`, which lowers its priority, writes a log and adds a last line with the exit
  code and the seconds. The log is read afterwards.
- `cmd /c "<command> > <log>"` breaks on a path with a space in it, and this project's folder
  has one. The command is given as a path from the project folder.
- PowerShell's `-File` hands a list like `a,b` to a script as one string. The script splits it.
- Writing a `.cmd` file from Python with `\r\n` in text mode gives `\r\r\n`. `cmd` ran it all
  the same, but it should be written with `newline=""`.
- In the agent's Python, `tools` is already the name of the thing that calls its tools. A
  folder kept in a variable of that name broke every call after it. The folder is `tools_dir`.
- Other work was building on the same laptop. Everything here builds with `-j 3` at low
  priority, and every time in `docs/TESTS.md` is longer than it would be alone.
- `Start-Process` with `-ArgumentList` splits a path at the space in this folder's name.
  Entry 37.
- Windows PowerShell writes a log made with `>` as UTF-16, and one made with
  `Out-File -Encoding utf8` with three bytes before the text. A log is read by something that
  knows both, and is written into `docs/runs/` as plain UTF-8.
- A window started with `--aside` is off the edge of the screen. Only its pictures can be
  seen, and without a script it takes none.
- A run that needs more than a minute is started in the background and its log is read
  later. Each look at the log costs the chat a good deal, so looks are few.

## From build 8: more chips, and the kit

- **A set of versions is one thing.** `embassy-rp` 0.10 builds with `embassy-usb` 0.6.0,
  `embassy-time` 0.5 and `embassy-executor` 0.10, and with no other `embassy-usb`. The manifest
  names each exactly. A looser one worked on the day and would have broken on another.
- **What must go on beside a sketch needs its own executor.** A sketch written with the kit never
  awaits, so the USB of the RP2040 would starve. It runs in an executor of its own, started from
  an interrupt. What the sketch prints goes into a pipe, and is dropped when nobody listens: a
  print must never stop a program.
- **A name is not proof of use.** The first test for "this sketch uses the kit" looked for the
  word `liyab`, and an example that sends to the topic `liyab/kitchen` got the kit it did not
  need. The test now looks for a path, `liyab::`, outside a comment.
- **A drive that takes a program leaves while it is being written.** The board restarts on the
  last block, so closing the file fails. When every byte was written, that failure is success.
- **Asking Windows about a drive with no disk opens a box.** `SetErrorMode` first, and only
  removable drives are asked.
- **The name of a pin is not a number on every chip.** `pin_number("PB5")` gave 5, the same as
  `PA5`. On an STM32 the number is sixteen for the letter, and the pin's own.
- **On the STM32F103 one bit has two meanings.** The bit that sets an output also chooses the
  pull of an input. A pin that is let go with a pull-up and then driven would drive high for a
  moment. The kit writes the bit low before it drives.
- **A library may not have the blocking way.** `embassy-stm32` 0.6 reads the converter of the
  F103 only with `await`. The kit reads it through the registers, which is a dozen lines and the
  same on both chips.
- **Start a chip from the oscillator inside it.** A Blue Pill with a wrong crystal, or a copy of
  the chip, then still runs. The price is a clock that is a little less exact.
- **A test holds an old truth.** "A board that builds lacks nothing" was right for the ESP32. It
  is now "what a board that builds lacks is the upload, and nothing else". Change such a test on
  purpose, and say in it why.
- **A long job belongs to something that lives as long.** The recording of the voice was started
  from a shell that went away, and stopped at clip 214 without a word. Started again as a child
  of the session, with its log, it went on from what it had kept.
- **Numbers in a document go stale in a day.** The README said 13 lessons when there were 130.
  The page of the sensors is written by a script from the files, and checks every name in it.
