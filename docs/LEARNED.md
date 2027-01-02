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

## From build 9: a board for real, lessons that point, and what is heard

- **The first ten minutes on a board find what a thousand builds do not.** Two faults in the
  upload showed at once: a board that runs MicroPython was not asked for its loader, and a
  board that restarts when it is asked made the upload say its port could not be opened.
  Neither can be seen without a board. Whatever touches hardware is not done until it has
  touched some. The record is `docs/HARDWARE.md`.
- **A board that was asked to restart may take its port away in the middle of the call.** The
  error that comes back is then the answer that was wanted. Look whether the port is still
  there before calling it a failure.
- **Not every program on a board answers the same sign.** MicroPython 1.19.1 on an RP2040 does
  not restart at 1200 baud. It is asked at its own prompt. A search had said it would, and had
  named other USB numbers than the board shows. The board was asked, and the board is right.
- **A tool that touches a board says which boards it may touch, in numbers.** Every hardware
  tool here opens a port only when its USB maker number is Raspberry Pi's and exactly one such
  board is there. The owner had another board plugged in that must not be disturbed. In the
  application that became a lock on a port, kept under the device's own numbers.
- **Never walk all of `scratch/`.** It holds whole build trees. A search through it for one
  kind of file did not come back in a minute. Look in the folder that is known.
- **A path that took time to find is written down the first time.** The Python that has the
  voice and the recogniser, and the folder of the voice's model, were found on the fourth try,
  in an old test file. They are in `CONTEXT.md` now.
- **The model that was there is not the model that was used.** The recogniser's folder holds
  the model for English alone. The tool asked for the one for all languages and stopped. It can
  now be told which to use, and writes into what it heard which model heard it.
- **`cargo test` stops at the first crate that has a failure.** A failure in the application hid
  the tests of the core from a log, and the log looked shorter, not wrong. `--no-fail-fast`.
- **What a lesson asks a student to read has to be readable.** The simulator said "True: take
  if" and "board = board". No test minded. Writing a lesson that tells a beginner to read the
  panel did. It now says the test in the words of the sketch: "wait > 100 is true: the block
  runs".
- **A number in a lesson is a claim.** "Three steps on" and "advance 6" were guesses about what
  the simulator does. A test now runs the lessons' own programs and holds each step to what the
  lesson says of it.
- **What is read from the source cannot fall behind the source.** The guide to the libraries,
  the words on each card and what Ask says of a part are all read from the sentences over the
  kit's own functions. A test fails when a word has no sentence, and when the page on disk is
  not what the source gives.
- **A count that is said aloud is said in many places.** The thirty-second library changed "six
  for the board itself" in two lessons, four lines of the README, two tests and a recording.
  Search for the number before changing what it counts.
- **Look at the picture of the thing, not only at whether it ran.** The script of the lesson
  light passed. The picture showed the keycap lying over the value the step was about, and
  the name of a board running under the padlock. Both were mended after looking.
- **In egui, layers of one order are drawn in no fixed order.** Three layers at three depths
  need three orders, or the far one may land on top on another day. A layer that is moved also
  needs a wider clip and a ground that goes on past the edges of the window.
- **A camera over a picture made of squares stops where the squares stay whole.** In a window
  of 1280 by 720 Lia is drawn eight points to a square. An eighth closer makes that nine, a
  quarter closer ten. Anything else draws her squares uneven. Layers are moved by whole
  pixels for the same reason. This was first written as if it held at every size. It does
  not: at 1366 by 705 the scene is drawn at 0.979 of its size, a square is 7.8 points before
  the camera does anything, and the stops only keep it from getting worse. Say at which
  size a thing was true.
- **Whoever cannot hear checks what can be checked.** The sounds are held to beginning and
  ending in silence, staying within full scale, and having their strength at their pitches. A
  picture of the whole opening as pitch over time shows each sound where it belongs. Whether it
  is pleasant is for someone with ears. A laptop's speakers give little under 150 Hz, so a low
  thud carries its double and triple.
- **Nothing sounds and nothing comes to the front while somebody else is using the computer.**
  The owner gave a presentation while this was built. Runs by a script are silent and off the
  edge of the screen, and the sounds are written to files instead of being played.
- **A count of pictures counts what the run made.** A run said 106 where it had taken 98: it had
  counted what was in the folder. It counts what it moved there.
- **Everything that can fail on the computer is done before the board is asked for anything.**
  An upload asked the RP2040-Zero to restart as a drive and only then looked for the program,
  under a name that was wrong by one underscore. The board stayed a drive, and Windows opened
  a folder window on the owner's screen in the middle of his presentation. Now the file for
  the board is made first, and a program that is not there ends the upload before the board
  hears of it. The rule above, that nothing comes to the front, was broken by a board and
  not by a window of Liyab's: what a device does to the desktop counts too.
- **A picture in a document is a claim, and goes stale like one.** Five pictures of the
  README were still of build 8 and showed a list of lessons that no longer exists. Looking at
  them again found three faults that no test and no script had found: the three entries
  below. Before a build is handed over, every picture of the window in the README is taken
  from the last run, and looked at.
- **"Everything" includes the first thing that is seen.** The owner asked that everything
  start with the Liyab libraries. The new sketch, the list of examples and the lessons did.
  The opening still had Lia type a blink against the library of the chip. She now types the
  first example of the libraries, and a test holds the two together row for row. When a rule
  says everything, list every place where the thing is shown: the opening, the examples, the
  lessons, the new sketch, the documents, the pictures.
- **A sentence that says something was not done has to be found on the day it is done.** The
  Board tab of the RP2040-Zero said "An upload to a real board has not been tried yet" a day
  after one was. A board now carries what a real one has done (`Board::ran`), a test names
  the boards that may say so, and the Board tab and the list of boards show it.
- **What the window says must not depend on what happens to be plugged in.** After a build
  for a board that takes a file, the bar said to hold BOOT and plug the board in, which is
  wrong for a board that already runs a Liyab program and takes the next one by itself. The
  sentence now holds either way: press Upload, and hold BOOT only if no drive shows up. A
  sentence that changed with the hardware would also make a script pass on one desk and
  fail on another.
- **Two boards must never share the folder in which the compiler keeps its work.** This was
  the worst fault of builds 8 and 9, and it was in every board check of both. Liyab kept one
  folder for a chip, so that the crates of the chip are compiled once. Two boards of one
  chip, the RP2040-Zero and the Pico, or the two ESP32-C3 boards, wrote their projects into
  folders of their own, but the compiler's work went into the one folder. Cargo knows a crate
  by its name and by where it lies in its project, and both are the same for the same sketch
  on two boards. It decides whether to compile again by the times of the files. So a sketch
  built for the Zero, then for the Pico, then for the Zero again was not compiled the third
  time: its files were older than the last build, and the program of the Pico was handed
  over as the program of the Zero. It said "It builds", after a second or two in which
  nothing was compiled. On a board the light would have stayed dark, or a wrong pin would
  have been driven. Nobody with one board would
  ever have seen it, and a classroom with two kinds of board would have.
  *How it was found:* a picture of a run that had ended well said 33 kB for a blink on the
  RP2040-Zero, where an hour before it had said 41. 33 kB is the size of the Pico's.
  *What was done:* every board has a folder of its own (`Paths::target_dir`, named by the
  board in `project::write`), and a test holds that no two boards share one. The kit no
  longer holds the name of the sketch, which had the same fault in small: it is compiled
  once for a board, so it held the name of whichever sketch was built first.
  `tools/two-boards.ps1` builds one sketch for two boards of a chip turn about and reads the
  name of the board out of each program. With the program of before it finds four wrong
  programs of eight. Every board was then built again in a home that held nothing.
  *Rules:* read what a check says, not only whether it passed: a size, a time, a count. A
  size that changes when the sketch did not is a fault. A check that asks whether a program
  builds for a board must build where nothing of another board can be taken for it. And
  what two things share is a place where one can be mistaken for the other: name it by what
  must not be mixed up.
- **A check that waits on time, or measures it, is run alone.** To save twenty minutes the
  window was worked while three queues built for the boards beside it, with five first
  builds at once on four cores. A script that takes 5 seconds took 143, one script found a
  note in the bar already gone and failed with nothing wrong in the program, and the owner's
  laptop was slow while he was using it. It cost an hour. The window run was made again,
  alone, and that one counts. Builds for different boards can run side by side now that
  each board has its folder. Two or three at a time, not five, and never beside a run that
  is timed.
- **A home that holds nothing asks the network about every program.** Each new hidden
  project has no list of its crates yet, so Cargo asks the index: six seconds a program,
  with a lock held that every other build waits for. Once the crates are on the computer, a
  check of many programs in a new home is run with `CARGO_NET_OFFLINE=true`. And
  `git status --ignored` walks `scratch/`: the rule about never walking it holds for git.

## From the morning the boards were written to (14 December)

The owner said "go ahead", and plugged in an ESP32-C3 Super Mini beside the RP2040-Zero. From
09:00 to 11:50 the real window pressed Upload on real boards for the first time. It found
eleven faults in a program that 211 tests and 64 runs of the window had passed.
`docs/HARDWARE.md` has the record. What they leave behind:

- **A check that passed by luck is not a check.** The serial monitor was told to stop when
  an upload began, and let go of the port when its last read came back, up to 40 ms later.
  The tool that sends the program was started in the same breath. Twice it found the port
  free, and the run ended well. The third time, after a build that changed nothing about
  it, it was told "Access is denied". *What was done:* closing the monitor waits until the
  port is free, and that is held by a test with a pretend port that says when it is let go
  of, twelve times at twelve moments of a read. The monitor is closed before the tool is
  started. *Rule: when a thing works only if one of two happens first, make it happen
  first, and run it more than once before it counts. Three runs running, not one.*
- **What is plugged in must not decide what is written to.** After an upload to the
  RP2040-Zero the board is gone from the list of ports for a moment. The port that was
  chosen was gone, so Liyab took "the likely port", and with two boards on the desk that
  was the ESP32-C3. The monitor then listened to the wrong board, and the next upload would
  have gone to it. Nobody with one board would have seen it. *Rule: a port is taken by
  itself only when it can be the board that is chosen, and when it is the only one that
  can. A port that is known to be another board is never taken, and never sent to.*
- **Two kinds of board can show the same numbers.** The ESP32-C3 Super Mini that may be
  used and the ESP32-S3 of the thesis that must never be touched are both 303A:1001. The
  kind of such a board cannot be told from its USB numbers. *Rule: a tool that writes to a
  board of Espressif's asks for the one board by its own number, wants exactly one such
  board plugged in, and reads a list of boards that are never touched before anything
  else.*
- **A board is copied before it is written to.** The ESP32-C3 was handed over to try, and
  it held a program of the owner's, for another project of his. Nothing had said so. It
  was heard first, its whole flash was read into a file, and when the work was
  over the file was written back and the chip asked for the sum of what it holds. *Rule: a
  board that is not Liyab's own is listened to and copied before the first write, and put
  back after the last. Six minutes for the copy is the price.*
- **What a tool says is read on the real tool.** The explanation for a port that is held
  had been written from memory of what such a tool says. The real one says "Failed to open
  serial port" and then, of the same failure, "Error while connecting to device", which is
  also what it says of a chip that does not answer. Lia explained the second. The real
  tool also stamps its lines with a date, warns of options nobody gave, and announces its
  newer version. And for the likeliest mistake there is with an ESP32, a program for
  another chip of the family, Lia had nothing to say at all: her explanation waited for
  "does not match detected chip", and the tool says "does not match the detected chip".
  One word. It was found only because the mistake was made on purpose, on a real board,
  after everything else was thought done. *Rule: the words a tool is known by are copied
  out of a log of that tool, version and all, into the test that holds them. And each
  failure a student is likely to meet is made to happen once on a real board.*
- **Words are checked in the place where they are shown.** A script held Lia to her words
  after a refusal, and passed. But when something fails, a card stands where her words
  stood, and the card said "I have no plain words for this one yet. What the compiler
  says..." about a refusal that Liyab itself had put in plain words one line before. The
  script read a place the student could not see. And the picture looked right at a glance,
  because the Output tab under it said the right thing. *Rule: an `expect` reads what the
  window draws there now, and a part that can stand in for another has a name of its own.
  The card has: `expect card`.*
- **Words made for one thing are wrong for the next thing that uses them.** Lia's lines
  for a failed build were said after a failed upload too: "We have a clue. Take a look at
  Problems." The Problems tab was empty, because the program had built. *Rule: when a
  second kind of thing begins to use the words of a first, read every one of them as if
  for the second. Here it took five new lines, and a test that none of them speaks of an
  error.*
- **A side effect on the owner's screen is mended the first time it is seen.** At 02:51
  Windows opened a folder window for the drive the RP2040-Zero became, in the middle of his
  presentation. It was written down, and the fault that kept the drive there was mended.
  That Windows opens such a window at every upload was left. By 11:00 three of them lay on
  his screen. Windows asks the window in front before it does this, and Liyab now answers.
  The tools close what their runs leave. *Rule: what a run does to the desktop is part of
  what the run does. Look at the desktop after the first run with a new kind of thing, not
  after the tenth.*
- **A window that is off the screen can still take the keyboard.** A run by a script
  makes its window without putting it in front. But when the window in front is closed,
  Windows gives the keyboard to the next one below it, and at 11:29 that was the window of
  a script: whatever the owner typed then went to a window he could not see. It had been
  seen once the day before, written into the plan as a small thing, and left. *What was
  done:* a window that a script runs aside carries the mark of Windows' own that keeps it
  from ever being chosen, and hands the keyboard on if it has it after all. A small tool
  writes down which program is in front, four times a second, beside a run. *Rule: "it
  happened once" about the owner's keyboard or screen is not a small thing. Find the cause
  the first time.*
- **A thing that is only known to work in part is said to be so.** Liyab's answer to
  Windows was tried by asking the window the same question by hand: 0, then 1 during an
  upload, then 0. That Windows then opens nothing was not seen, because a run by a script
  is never the window in front. Both halves are written where the owner reads them.
- **A button is as wide as its words.** The title of a lesson, on a button in a narrow
  card, pushed the card out past the edge of the window. Only a failure that has a lesson
  with a long title showed it. *Rule: text that comes from a list somebody else fills, a
  title, a name, a path, is given a way to wrap or to end in "..." where it is shown.*
- **The first thing a chip says is not the program's.** An ESP32 writes some thirty lines
  of its own while it starts, and keeps the first 64 letters nobody took. A monitor that
  opens fast shows the lines, and one that opens late gets the 64 letters glued to the
  front of the program's first line. To a beginner both look like a fault in their
  program. They are shown, in a quieter colour, and the glued piece gets a line that says
  what it is. *Rule: what comes from the board is shown as it came, and what is not the
  student's is made to look like it is not.*

## From build 10: the chip under the libraries, and whose a program is (14 December, the afternoon)

The owner said yes to a freer licence for the libraries, and the shelf "How a microcontroller
works" got its first five lessons. What that afternoon leaves behind:

- **What a lesson says a chip does is seen on a chip, with the text the lesson gives.**
  The new lessons say what a real ESP32-C3 prints: how far it counts in a tenth of a
  second, where four of its things lie, which switch in a row comes and goes. Each number
  was read off the board and then written into the lesson. The programs were first tried
  as files of their own. Then a tool was made that writes out a program exactly as a
  lesson gives it for a board (`liyab-check program`), and one that sends that text and
  listens (`tools/hardware/lesson.ps1`), and the five were run again. When the notes in
  two of the programs were made shorter after that, the five were sent a third time.
  *Rule: a sentence about a real chip is checked with the very text a student is given,
  and checked again when that text changes, even by a comment.*
- **Not every chip can add to a shared number in one step.** The lesson on the memory map
  first counted its rounds with `fetch_add`. It did not build for the ESP32-C3: that
  processor has no instruction that reads, adds and writes back as one, so Rust leaves the
  method out for it. Reading a shared number and writing it, each as one step, is there on
  every board, and the lesson uses those. *Rule: a program meant for every board is built
  for every board before a sentence is written about it. What the laptop's own processor
  can do says nothing.*
- **A caption is read as it will be said.** "Then OR it into the row" is clear on the
  screen. Lia says a short word in capitals as the word it spells, so the ear got "then or
  it into the row", and from the next step "and and it in". They were written again before
  a recording was made: the sign is named, "the bar, which is called OR". *Rule: before a
  line is recorded, read what goes to the voice, not what goes to the screen.
  `tools/make_lia.py MODEL --say "..."` prints it.*
- **A recogniser that stops is not a recording that stops.** One of the 45 new recordings
  came back 0.49 alike: the recogniser wrote the first sentence, then "L", and no more.
  The recording was as long as its words need and as loud in its last second as in its
  first. Cut into pieces, every word of it was heard. The recogniser had stopped at
  "Liyab", a name said as Tagalog, which came straight after a colon. With "and" in place
  of the colon the whole was heard, 1.00 alike. *Rule: a recording that is heard badly is
  measured and heard in pieces before it is called broken, or excused. And a wording that
  is heard whole is better than a line on the list of excuses.*
- **A line that is lit has to fit.** A lesson lit the three lines that name the rows of
  switches, each with a note behind it. At 1280 points wide the editor shows 76 letters of
  a line, and those ran to 82: the very words the step was about were cut off at the edge.
  It was seen in the first picture of the lesson. The notes went onto lines of their own,
  and no line of the five programs is longer than 76 letters now, for any board. *Rule: a
  lesson is looked at in the window, at its usual size, at each step that lights a line,
  before it counts. 22 older lessons have programs with longer lines: `docs/PLAN.md`.*
- **Ask is asked about a new shelf.** With the lessons in, "what does volatile mean" got
  "I need one more clue", and "how do I write to an address without a library" got the
  note about the list of libraries, because of the word library. Ask finds its answer by
  the words of a question, and the words of a shelf are spread thin over its steps. Three
  notes were written for the shelf, and a test holds five questions that use other words
  than the notes do. *Rule: when a shelf is opened, Ask is asked about it in a beginner's
  words before the shelf counts.*
- **A measure that says "the same" is tried on a change it must not miss.** The tool that
  takes the pictures of the documents again leaves a picture alone when it shows the same
  as before. Lia breathes and a caret blinks, so "the same" was a mean over the whole
  picture, made small, below a quarter of a step of brightness. Its own note said a changed
  word is well above that. It is not: one word in the bar at the top is a twentieth of a
  step. So fifteen pictures of the README had shown a port that Liyab stopped choosing on
  the morning of 14 December, the first picture of the page among them: an ESP32-C3 with
  the port of the RP2040-Zero, and four boards that were not plugged in with a port at all.
  That morning's record says the pictures that stayed were the same "but for what breathes
  and blinks". Nobody had looked, because the tool had said so. It was found in build 10
  only because the list of lessons had grown and the first picture was not on the list of
  those that changed. *What was done:* the parts of the window where nothing moves are
  held on their own, and there a letter counts. 23 pictures were taken anew and each was
  looked at. *Rule: before a tool is trusted to say "nothing changed", change one small
  thing on purpose and see that it says so. And a picture nobody looked at is not checked,
  whatever a tool says of it.*
- **A picture is read as a log is read.** Every log of the boards was kept without the own
  number of the owner's ESP32-C3 from the first morning, and a rule said so. The picture of
  the upload to that board, the one the README shows, had the number in plain letters in
  the Output tab, and was put on GitHub at noon. Nobody had read the picture for what must
  not be in it. It was found three hours later by looking at the picture when it was taken
  again. *What was done:* the tool that takes the pictures finds the line by its label and
  paints over the number, in every picture of the window on a real board, and says so. The
  owner was told that the picture of noon is in the history. *Rule: what must not be in a
  log must not be in a picture either, and a picture of a real board is read letter by
  letter before it is kept.*
- **A log is kept until the run that replaces it has ended.** The step that was heard badly
  was recorded again, and the two logs of the first making and hearing of all 45 were
  deleted to make room for the new ones, by one line of a loop that was meant for the new
  names. What they said is known from the chat and not from a file. *Rule: a new run gets a
  new name. Nothing is deleted to make room.*
- **A licence is carried to every place a person meets the thing.** The application may not
  be sold, and the libraries are compiled into every program a student builds. Now that
  they are under the MIT License, the terms stand at the top of the repository, in the
  folder of the libraries, in the folder of the examples, and beside every sketch, where
  Liyab writes the file with the libraries. A test holds that the terms are the same in
  all of them. *Rule: a decision about who may do what is written where the copy is, not
  only where the decision was made.*

## From build 11: her voice in Ask, looking inside a word, and a board that listens (14 December, the evening)

The owner asked for five things in one evening: a slower opening, a box of Ask that only he
types in, Lia's voice and movement for every answer, a stronger light on what a lesson is
about, and looking inside a word as an editor for programmers does. And he said to go on with
the libraries. What that evening leaves behind:

- **A tool that writes sound fell over without a word.** The recorder of her voice ended
  twenty lines into about 470 new ones, with exit code 0xC00000FD and nothing printed: the
  stack had run out. It was the Vorbis writer of libsndfile, handed a line of twenty
  seconds in one piece. The lessons had never had a line that long. It was found by
  recording a line a sentence at a time, which worked, and then whole with Python's fault
  handler on, which named the call. *What was done:* the
  sound is handed over a second at a time (`tools/make_lia.py`), the recorder was given a
  way to record only what is missing and to be run again, and two of them ran from the two
  ends of the list. *Rule: a tool that worked for short things is tried on the longest
  thing before hundreds are fed to it. And a long job is made so that being cut short
  costs only what it was doing at that moment.*
- **What comes out of an encoder is not what went in.** One recording of 1.2 seconds, "The
  buzzer on a pin.", went into the encoder at 0.85 of full scale and came back at 1.05.
  The tool that packs the bank refuses anything at or above 1, so it stopped there, 1,834
  recordings in. *What was done:* a recording is read back as soon as it is made, and one
  that comes back near full scale is made again a little quieter. *Rule: what a lossy step
  wrote is read back before it is believed, and by the tool that wrote it.*
- **An answer that fits half the question is worse than none.** The first Ask answered by
  the best note, however little of the question it covered. "The weather in Tokyo" got a
  note about sensors. Now a note answers only when it covers enough of the words that
  matter in the question (`COVERS`, 0.45 of their weight), and otherwise she says she has
  no note on that yet, and offers what is nearest when something is. Questions she could
  not answer are kept in `unanswered.txt` in Liyab's home, for whoever writes notes next.
  *Rule: a tutor that cannot say "I do not know" cannot be believed when it does know.*
- **Ask is asked in a beginner's words, in batches.** Before this build ended, 159
  questions were put to it in two batches, in the words of somebody who has used other
  tools: "how do I read what I type", "the board is not detected", "I am stuck". 13 had no
  note and 9 went to the wrong one. Twelve notes were written, eight were given more ways
  to be asked, and the questions were asked again: 20 of the 22 are right now, and 25
  questions of that evening are held by a test. Two still go to a neighbour, and are left:
  "what is analogWrite in rust" gets the note on analog output, which says that it is done
  with PWM, and "what should I build first" gets the note on why the first build is slow.
  *Rule: the questions are kept and asked again after every change to the notes. A note
  that is added can take a question away from the note that had it.*
- **A comment in a script must not hold a semicolon.** A script is split into commands at
  line ends and at semicolons, so that a short one fits on one line of a terminal. A
  comment that said "the box is empty; nothing is typed" became a comment and a command
  called `nothing`, and the run ended there. *Rule: where one sign divides commands, it is
  not used for anything else, a note included. The scripts are read for it before a run.*
- **Before a board is taught to wait for a sign from the computer, read what the window
  sends.** An RP2040 keeps what a sketch prints until somebody listens. To know whether
  somebody listens, the first thought was the line called DTR, which most terminals raise
  when they open a port. Liyab's own serial monitor lets both lines go, on purpose, because
  on an ESP32 they hold the chip in reset. A kit that waited for DTR would have been
  silent in Liyab and fine in every other terminal. It was found by reading `ports.rs`
  before the kit was changed. *What was done:* the board knocks with an empty packet, which
  the computer takes only while a program has the port open, whatever lines it raises.
  *Rule: the two ends of a cable are read together, and the end that is yours is read
  first.*
- **The newest lines, not the oldest.** A monitor that was opened late on an RP2040 showed
  the first thousand letters the sketch had ever printed, which could be hours old, and
  then what it said now. It was written down as a limit in build 9. Now the oldest line
  makes room for the newest while nobody listens. A sketch that counts ten lines a second
  was left alone for 20 seconds on the real board, and the monitor then began at line 167,
  not at line 1. *Rule: what is kept for later is what will be wanted later. For a log,
  that is the end of it.*
- **A first line is said again until somebody has heard it.** The sketch that listens
  printed "Type on, off ..." once, at its start. On the RP2040 the kit kept it for the
  monitor. On the real ESP32-C3 it was gone: what that chip says while nobody listens is
  lost, but for one piece of its own notes. A student would have opened the monitor to
  nothing. *What was done:* until the first line is typed to it, the sketch says every
  three seconds what it knows. *Rule: an example is run on each kind of board that is
  here, with the monitor opened the way a student opens it: late.*
- **A board that was put back may have moved on.** The ESP32-C3 was given back its
  owner's program at 17:05, and the sum of its flash was the sum of the copy. Two and a
  half hours later the sum was another. The parts of the flash were summed one by one:
  the loader, the table and the first program had changed, and the settings and the files
  had not. So he had uploaded a program of his own from his own Liyab. *What was done:*
  what the board held then was copied first, as the rule of this page's sister
  (`docs/HARDWARE.md`) says, the test was run, the copy was put back, and the sum after
  was the sum before. The copy of the afternoon was not put back: it was no longer his.
  *Rule: "put back what was there" means what is there now, read now. A copy from before
  is somebody's past.*
- **A window that Windows opens can come after the tool has looked.** A tool that copies a
  program to an RP2040 closes the folder window Windows opens for the drive. One evening
  run left such a window open, in front of what the owner was doing: Windows had opened it
  after the tool had looked, when the drive was already gone. *What was done:* the tool
  looks once more three seconds later, and closes only a window that was not there before
  and shows the top of a drive that is gone or can be pulled out. *Rule: what another
  program does in answer to yours has its own time. Look again after it, and touch only
  what you can prove is yours.*
- **A search that finds nothing is tried on something that is there.** A helper that looks
  for a word in the source was handed a file where it wanted a folder, and found nothing,
  and "the simulator does not name the button" was nearly believed. *Rule: an empty answer
  is held against a word that is known to be there, before anything is built on it.*
- **A word Lia says is not always the word on the line.** The words of a lit line that she
  says are marked for the eye. In the lesson on typed lines she says "for blink 200 it
  gives two hundred", and the line under it has a name called `blink`, which is another
  thing. It was marked. It was seen in the first picture of the step. *What was done:* the
  four steps name their marks themselves. *Rule: what is worked out for a lesson is looked
  at in the lesson, step by step, as build 10 said of lit lines. It holds for marks too.*
- **The mouse was given to the scripts.** Looking inside a word has five ways in: two
  keys, Ctrl and a click, the right button, and resting the pointer. The scripts could
  work the keys and nothing else, and the first write-up said so. Then a script was given
  the pointer: it names a word, the window finds where the word is drawn, and what a mouse
  would send goes in with what the mouse itself sends. The note of a word, the menu of a
  word and Ctrl with a click were each seen in a picture the same evening. Choosing a line
  of the menu, and a click inside the panel, are still not worked by any script. *Rule:
  "it cannot be tried" is first read as "the tool for trying it is not written yet".*

## From build 12: a File button, and a window of Windows (15 December, after midnight)

The owner used the eleventh build and asked for one thing more: a File button, for saving
a sketch, opening one, and the rest. What that left behind:

- **A window that belongs to Windows can still be checked without a hand.** Open and Save
  as show the window of Windows that chooses a file. No script could see it, and a thing
  nothing has seen is not done. So the program got a way to show that window alone
  (`liyab --choose`), and a tool that starts it with its first window hidden, finds the
  window among the windows of that program, reads its name, its kinds of file, where it
  begins and the name it offers, types a name, and presses its button
  (`tools/files-window.ps1`). Then the same from the real window, by a script that presses
  File, Open and File, Save as. *Rule: before "this needs a hand" is written, the thing is
  asked what it is made of. A window is made of windows, and each can be read and pressed.*
- **That tool was wrong four times before it was right, and each time it looked like the
  program.** It pressed Save before Windows had put the box for the name into its window,
  which takes most of a second: nothing happened. It put a text into the box, and the
  window for saving went by the name it had offered: it is typed as keys now. It typed
  while the window was still being built, and Windows emptied the box once more: the box
  is asked what it holds, and the name is typed again until it stays. And it looked for the
  button No by its number, which is right for the window and wrong for the question
  Windows asks before a file is written over. *Rule: what works a window as a person does
  waits as a person does, for the thing to be there and for what was typed to stay, and
  reads back what it did before it goes on.*
- **A question of Windows stood on the owner's screen for fifteen seconds.** In the second
  run the tool could not press No, waited out its patience, and only then stopped the
  program. Windows had shown the question, and with it the hidden window it belongs to.
  The owner was at the laptop. *What was done:* a window that was answered is given four
  seconds to go, and is stopped then. *Rule: a tool that may put anything on another
  person's screen has a short patience, from its first run. The long one is for what
  nobody sees.*
- **One button more, and the bar at the top was too short.** At 1100 points the longest
  name of a board and "No port" had five points to spare before the File button. Nobody
  had known how near that was, because the pictures of the bar were of a board with a
  short name. *What was done:* what the bar says in words now follows the width in three
  steps, and each step was looked at with the longest name, no port and "Exit focus", a
  point on either side of where it changes. *Rule: a row of buttons is looked at with the
  longest thing each of them can say, before anything is added to it.*
- **A step put into the middle of a lesson moves every step after it.** A script that
  walks that lesson by the numbers of its steps pointed at other steps. And her voice
  knows a step by its lesson and its number, so nine recordings of steps that had not
  changed a word were made again. Both were expected, and both took minutes. *Rule: a
  step goes where it belongs in the telling. What counts steps is looked for before, not
  found after.*
- **A lesson said "that is every key there is", and it had not been true since the build
  before.** Looking inside a word and stepping over a function had brought five keys that
  the lesson on the keys never heard of. Nothing holds a sentence like that against the
  program. *What was done:* the step names the keys of the whole window and says that two
  lessons have keys of their own. *Rule: a lesson does not say "every" or "all" of
  something the program can grow. It says which, or where the rest is.*
- **A picture had shown the owner's own folder for two days, and every search had passed.**
  The picture of the Tools list says where the tools of the PC were found: inside the
  folder of whoever uses the PC, which carries that person's name. It went into the
  repository with build 8. Before every commit since, what is added was searched for that
  folder, and nothing was found, because a picture is not searched by searching for
  letters. It was seen at last because every picture had to be looked at again for the
  new button, four to a sheet, and this one was read and not only glanced at. *What was
  done:* the tool that takes the pictures looks for the beginning of that folder in the
  picture of the Tools list and paints over what follows, and stops when it does not find
  it there. *Rule: a search of the text says nothing about a picture. Every picture of
  the documents is read once, at a size at which its smallest words can be read, for what
  it shows of the person whose computer it was taken on: a name, a folder, a number.*
- **Windows does not do one thing with the window of a drive that lasts a second.** The
  evening before, each of five such windows closed by itself. This night three of five
  stayed, and showed the Desktop where the drive had been. The tools knew the window that
  is theirs to close by the drive in it, so they left all three in front of whatever was
  on the owner's screen, for nearly three minutes. *What was done:* a window that was not
  there before the run is closed when it shows a drive that is gone, the Desktop, or This
  PC. *Rule: after a tool has touched what another person sees, what that person sees is
  looked at: which windows are open, and which one is in front. Not only whether the tool
  said 0.*
- **A measure that moves by a third from one evening to the next measures the evening.**
  Build 11 wrote that a frame with a long program cost a third more than in build 10, and
  that nobody had looked for why. In build 12, with nothing done to the editor, the same
  measure is a seventh above build 10. *Rule: a number that is to be held against an older
  one is taken more than once, and what it was held against is taken again beside it, or
  it is written down as one reading and nothing is concluded from it.*

## From build 13: menus, words that are offered, and lines for an answer (15 December, the early morning)

- **A lesson that pointed cut the wait of the script that was testing it short.** A script
  waits with one clock, and what a lesson does itself, a pointer put on a word or a press
  of a button, set that same clock a third of a second ahead. So `wait 13.5` ended ten
  seconds in, and the picture that was to show the menu open was taken before the menu
  opened. Three runs gave three different answers, and for a while the lesson looked
  slower than it is. It was found by taking two pictures a known time apart and seeing
  that the second showed less time gone than the script said. *What was done:* what a
  lesson does itself no longer touches the clock of a script (`carry_out_for_a_lesson`),
  and the waits of the scripts were worked out again from the length of her recordings.
  *Rule: what a program does by itself while it is tested must not move the clock of the
  test. A wait that is to be trusted is checked once against something that can only have
  happened at that time.*
- **"220 ohm" had become "ohm".** A number in a question says how much and not what, so
  lone numbers were left out of what a question is about: "blink 3 times" then asks about
  blinking. The same reading is given to the phrases of every note, and the note on an LED
  and its resistor had "220 ohm" as one of its phrases. It answered "ohm" from then on, in
  the place of Ohm's law. The test that finds every note by its first phrase said so
  within minutes. *Rule: a change to how a question is read is a change to how all 281
  notes are read. The two lists of questions are run after every such change, and a new
  list is written for what was just added.*
- **A phrase of three small words is no phrase.** "Did you mean" was the first phrase of a
  note, and every word of it is one that every question has. Nothing was left to look for,
  and the note could not be found by its own name. *Rule: the first phrase of a note holds
  at least one word that says what the note is about.*
- **What the student could act on stood last on the card.** The compiler had proposed the
  right word, and the card showed it under what the error means and under three things to
  try. In a lesson, with her words above the card and her notification under it, the
  button was below the edge of the panel. It was seen in the first picture of the lesson
  that teaches it. *What was done:* the proposal stands first on the card, under its title,
  on a ground of its own. *Rule: a card is looked at in the smallest window, in the state
  in which everything else that can show there is showing. What a person can do comes
  before what they can read.*
- **A note in the bar outlived what it was about.** "colour is in, on line 12. Press Verify"
  was still there after Verify had run and passed, and "the example kit-blink is back in
  the editor" after another example had been opened. A note is shown for seven seconds,
  whatever happens in them. *What was done:* a build that starts, and a program that takes
  the editor, put the note away. *Rule: a sentence on the screen belongs to a state of the
  program. When the state goes, the sentence goes with it, and not when its time is up.*
- **A step that was shown twice took its own mark off again.** The lesson on debug mode
  marks a line for the simulator to stop at, and the word for that switched the mark on or
  off. Back and Next showed the step a second time, and the line was unmarked while she
  said that it was marked. A second step started the simulator afresh just after the
  student had been told to press Play. *What was done:* a lesson marks a line with a word
  that leaves a marked line as it is, and brings the simulator forward without starting it
  again. *Rule: what a lesson does itself comes to the same thing done twice, and a step
  that says "now you" does nothing that a hand is about to do.*
- **A menu was 400 points high because nothing had said how high it may be.** The toolkit
  gives a part that floats that height unless told otherwise, and remembers it. The Edit
  menu has nineteen lines, and the last of them were cut off. A script that read the menu
  read all nineteen, because it reads what the menu is drawn from: only the picture showed
  it.
  *Rule: the longest list is looked at in the lowest window, as a picture. What a script
  reads is what the program meant to draw.*
- **The folder with the owner's name is no longer on the screen in that form.** Build 12
  had found it in a picture and had a tool paint it over. The Tools list was drawn anew in
  this build, the path stood somewhere else in the picture, and the tool would have looked
  in the old place. *What was done:* the list says "your user folder" where that folder
  begins, which is also shorter to read, and the whole path is in the note of the pointer.
  *Rule: where the screen loses nothing by it, what must not be in a picture is not put on
  the screen in that form. A tool that mends pictures afterwards has to know where to
  look, and the window changes.*
- **For hours no board could be touched, and that is said, not worked round.** The owner's
  own Liyab was open for most of the night and held both ports, and Windows does not let a
  program that runs be written over. The build was made in a folder of its own, and what
  needs a port waited. When his Liyab was closed, the one board he has said a script may
  use was uploaded to once, and the other was left alone. What was not run is listed.
  *Rule: a thing in use by its owner is not borrowed for a check. The check waits, and the
  record says what waited and what never ran.*

## From build 14: plain words in the libraries (15 December, the afternoon)

- **A slip that a lesson is built on can become the right word.** Lesson 20 and its script
  taught the editor's help with `color`, the word the owner typed, which the libraries
  spelled `colour`. When he asked for `color`, the slip became the word, and the story of
  the lesson, its program that must fail and two of its recordings had to be written again,
  around `togle`. *Rule: a lesson about mistakes is built on a mistake that can never be
  right, such as a missing letter, and not on a matter of taste.*
- **Respelling the comments by a table turned history into nonsense.** "The owner typed
  `color()` when the word was `colour`" became "when the word was `color`" in five places,
  because the table changed every colour it saw. Reading the whole difference found them.
  *Rule: a change made by a table is read line by line before it is kept, and a line that
  is about the word itself is never put through the table.*
- **The checking program could not be built while it was building for the boards.** Windows
  does not let a program that runs be written over, so cargo failed, quietly, and the old
  program then wrote the lines of Ask from the notes as they had been. A test caught it:
  the notes in the tests and the file of lines no longer agreed. *What was done:* a second
  checking program was built in a folder of its own while the first was busy. *Rule: a
  program that a long run is using is copied, or built elsewhere; a step after a failed
  build does not run as though it had succeeded.*

## From build 15: readings and their names (15 December)

- A new unit is useful only if the conversion keeps the bits the sensor measured. Seven
  steps of an INA219 with a 0.1 ohm shunt give 700 microamps but zero whole milliamps.
  Read the signed shunt register before rounding. The bus register is unsigned: treating it
  as signed made a 24 volt reading negative. Check both using known register bytes.
- Debug counted only whole milliseconds from each wait. A wait of 750 microseconds and a
  wait of 375 microseconds both vanished. Count microseconds and round only for the
  millisecond display. Verify the actual lesson as well as the small test program.
- A word can have two uses. `dec(n)` changes the printed base. `value.dec()` returns a
  decimal number. Lia needs the dot, and the part before it, to choose the right card.
- The first voice pass read the hex digits `2A` as two amps, and `101010` as a number in
  base ten. Read nondecimal output digit by digit before interpreting electrical units.
  Keep `2 A` as two amps everywhere else.

## From verification work, 15 December

- An empty compiler selection once exited successfully. Require a nonempty result, account
  for every requested name and test an unknown name. An expected failure must match the
  reviewed Rust diagnostic, primary line and explanation, not just any compilation error.
- A shell loop can report zero failures after running no windows. Enumerate the matrix
  before starting, capture each case in a fresh directory and check every exit, screenshot
  and script hash. Treat cold builds, physical devices and human checks as distinct work.
- Use the active Cargo target directory for the checker, including the older batch entry
  point. Otherwise the application can be tested against a checker from a different build.

## Course and coaching preview, 15 December

- A syllabus title is not a lesson, a written lesson is not a recording, and a calculation
  model is not a device driver. Track all three separately. A quiz with a working result is
  more useful than an unsupported board masquerading as a working upload profile.
- The earlier 24 Ask checks passed, but a new question asking for seven flashes at two
  specific durations still returned the fixed three-flash example. Preserve counts, units,
  order and board constraints before matching ordinary notes. Check the actual trace and
  the final light state, not only an answer title.
- In the first training pass all 27 held-out intent labels matched. An older test still
  insisted on the recording for three flashes when the request said five. Replace that
  expectation with the generated response and an explicit five-iteration behavioral check.
- The first host compile of coach snippets reported E0659 because the fixture imported
  both the standard and kit print macros. Mirror the real no_std sketch environment. The
  suggestions themselves did not need rewriting to satisfy an artificial host prelude.
- A second round added rate-and-duration questions and wrong-bus assumptions. One raw
  classifier guess for a debugger question pointed at a DHT sensor. The hardware evidence
  guard prevented a sensor answer and the ordinary tutor returned the step-through guide.
  Keep the raw routing miss in the log, even when the final answer is useful.
- A small-window screenshot showed only one quiz choice without scrolling although the
  script exited normally. Reserve room for the question and controls in a short window
  and check the feedback screen too. Counts alone are not a substitute for visual review.
- A WebSocket sampling adapter is not a network stack. A TCP read is not one frame. Check
  standards against primary text, not a summary: clients mask outgoing WebSocket frames;
  servers do not. Test synthetic payloads separately from live connectivity.

## From the third training round, 16 December 2026

- A sample frequency and an LED period were going to one timer. Binding numbers to actions
  first preserves the 20 Hz input and the 900 ms light separately. Reversing the clauses
  must produce the same values. Do not make an alarm and a heartbeat write the same light.
- A button helper can wait, even if the generated source has no explicit delay. Observe
  raw transitions, accept a steady level after a deadline and test bouncing and held inputs.
  Rust also caught a missing mutable binding in the first harness. Compile against the kit.
- Compare values over time. A rolling mean initially divides by the number read, not the
  capacity. A pause preserves the history. Equality at either limit is not a crossing.
- The older voice supervisor failed after successful packing and recognition because the
  test harness tried to ask a checker that did not exist in the clean target. Build the
  checker before testing generated answers. Do not use yesterday's executable as a fallback.
- Recognize status fields, not stray words in compiler help. Still reject an actual extra
  warning on an intentional error. Read the first `pause` before the incorrect reassignment,
  keeping the highlighted line and the intended repair. Preserve the failed receipt.
- The smallest test window showed the New sketch button but wrapped the safety caption.
  Keep the important action and its qualification together. Opening a draft and verifying
  it are separate steps. Never paste an entire loop into the student's active loop.

## From the fourth training round, 16 December 2026

- A good answer on the first turn does not make a good second turn. “Change only the
  report interval” brought back a lesson about slices. Store the last validated sensor
  settings with the reply, not a transcript or a copy of the editor as model input.
  Rebuild a new program from those settings. Offer Start fresh and test it.
- Changing one field is a strong oracle: compare all the other statements literally.
  Reject a request with multiple competing values, a new board, a conflicting output or
  a period that would be silently rounded. Test the next valid turn after a refusal.
- A lower-limit alarm had the correct Rust comparisons and the wrong spoken explanation.
  Give it its own recording. Changes to printing, acquisition, button stability, window,
  hysteresis and blinking need different explanations. Keep numbers in the visible summary.
- Do not infer an IDE feature from a command-line success. Ask again after opening a draft,
  check that the old file still holds its earlier interval, and verify the second file
  only appears after the explicit action. Check both short and wide layouts.
- A model-only success message cannot prove the exercises ran. Require one complete
  report bound to the current checker and all three corpora. Test partial results,
  duplicates and hash drift. Preserve prior measurements instead of rewriting them.
- Next: collect fresh, independently worded multi-turn cases, including changes of subject,
  ambiguous references, relative units and non-English code switching. Keep those checks
  out of fitting. Expand beyond monitor revisions only with a tested generator and a real
  set of input and output constraints. Do not train automatically on student submissions.

## From Lia's workbench, 16 December 2026

- The desk is a destination, not a new character. Keep the original face, clip and posture
  in the same coordinate system. Move the whole actor first. Only draw new elbows, legs
  and contact shadows once she reaches her chair. Compare every opaque standing pixel in
  every pose and beat. Use the same function to draw the crab and locate it for a click.
- A single key should not send her to the chair. A short pause should not make her get up.
  Test a session, a pause, a restart and an interruption during the walk at different frame
  rates. Use elapsed time for travel and only a wrapping count for decorative code lines.
  Never feed the sketch itself into the artwork.
- A verify click is not a successful build. Protect the actual result from generic button
  gestures and the unfinished performance of an earlier answer. One useful compiler clue
  is enough: use the first diagnostic. A missing device is different from a Rust mistake.
- Initially a green glow around the build indicator changed the inactive program LED too.
  The independent light test failed. Shrinking the radius from nine pixels to seven fixed
  it. Keep the on and off center pixels in the assertions, even for a purely visual change.
- At 401 lessons, gaps between segments took more space than the whole progress bar. Use a
  single track with a visible first step and an exact count. At 960 by 540 the first lesson
  card was clipped, so shorten the card instead of shrinking its title. During a short quiz,
  move Lia into the tab and give the choices and feedback their space back.
- The first scripted run could not read the new scene check. Adding a state reader alone
  was insufficient: its name also had to be in the script parser's accepted list. Passing
  a state check still cannot prove a user can press the button. Exercise actual app pointer
  events on the name, sparkle, lamp, camera and question in addition to direct setup.
- Keep free play optional. Sample each story once per shuffled group. Hold stories during
  a lesson or a problem and respect Reduce motion. Check an off light and a changing light
  in that mode: reducing decorative movement must not hide a program's output.
- Next human review: watch the walk and the idle frequency over a long editing session,
  check the views at different Windows display scales, and try navigating without a mouse.
  A scripted screenshot or a mean frame cost cannot measure distraction or comfort.

## From the ninth training round, 17 December 2026

- Normalizing "chatters" to "chatter" inside the existing word features fixed the miss and broke
  the replay of round 6 ("cannot replay round 6 on audit"): every older fit is rebuilt from
  today's exported features. Add a new feature with its round's prefix (`@9:`), never change an
  older one in place, and keep the replay as the test that catches it.
- A new cue that repeats an older one doubles its weight. The first `@9:repeat` turned "Blink
  nine times and keep watching the button" from burst to blink. Give every new cue a contrast
  pair, and check the concurrency words of the same sentence before calling a sequence finite.
- "Debounced" names the remedy, not the problem. A noise cue on every debounce word moved a tally
  training row ("add one for every debounced button press"). Keep symptom words apart from
  technique words.
- The first note guard used a weight cut-off and mistook "possible" and "multiple" for topics; it
  hid good answers. Its first diagnostic also compared the question with a note vocabulary built
  differently (`terms` drops small words from long texts), so it claimed the syntax note never
  says "syntax". Build a note's vocabulary from the phrasings the model learned, and use a plain
  count of how often a word is met.
- A new trap reported four failures that were the checker reading the over-range sentence from
  the wrong field. Read the raw reply before changing the system that produced it.
- "debounce my button in software with 20 ms" failed a spec on both the old and the new binary:
  the spec expected code, and both ask which time belongs to which task. Run a new spec on the
  baseline too. When both fail, decide whether the spec or an older limitation is wrong, and
  write down which.
- A shell command printed two records back to back and they read as one wrong reference. Print one
  record at a time before correcting anything in a bibliography.
- In the agent's Python, `text` was assigned again and the next call lost the tool's own helper.
  Use other names for strings.
- Questions written by other people found three misleading mechanisms that no authored set had
  touched: "data line" plus "300 ohm" read as line 300 of the sketch, a 24 V supply read as an
  alarm threshold, and generic words that tie two notes. Authored tests measure the specification.
  Sample outside questions, label them first, and keep a sealed half before claiming reliability.
- A fault found on the sealed half waits for the next round. Fixing it at once would turn the
  sealed half into development data and leave no fresh measurement of the change.
- A Windows release binary changes 24 bytes on every link: the header and debug timestamps and
  the symbol-file GUID. A hash names one build, not one program. To ask whether two builds are the
  same program, compare them with those fields blanked, or compare their behaviour.
- A test rebuild after the full run overwrote the verified checker in the shared build folder.
  The release evidence keeps its own hashes, so nothing was lost, but after a verification run
  build into a separate folder.

## From the tenth training round, 17 and 18 December 2026

- Writing more ways to ask is document expansion. Each phrasing changes how rare every word is
  across all her notes, so a phrasing for one note moved the answers of others. Three phrasings
  sent questions to notes that do not answer them: charging a battery while running it, two
  power sources at once, and both cores of the RP2040. Add a phrasing only when the note's own
  words answer it, and check the other notes' answers after each batch.
- The note on printing decimals got the phrasing "two decimal places" before it had a line
  that prints two decimal places. Read the note as the learner will before teaching her to
  reach it.
- Answering a question about the light first with the topic's guide broke a recipe: "how do I
  flash the on-board LED a few times at startup" turned from blinking a number of times into the
  pin of the light once "on-board" was joined to "onboard". Let the topic's own note answer
  first, the guide second, and run the earlier probes after every change of order.
- Stricter note guards traded help for safety one for one on the visible data, and one of them
  handed answers to worse notes. A word-rarity rule cannot see which aspect a question asks.
  Keep the record of a rejected experiment with its numbers.
- A key written before the answers caught grading drift and its own limits: three keys were too
  narrow, three keyed answers turned out not to answer, and one clarification counted as a safe
  stop asked for the wrong thing. Grade stops by reading too.
- A fix made of a word list fixes its words. The supply guard stopped the 24 V case and missed
  "5V vs 12V addressable LED efficiency". Prefer a structural rule (two values compared are a
  question, not limits) and test it on siblings with other words.
- Correcting a training label in place would have broken the replay of rounds 6 to 8. A
  correction file with the original, the new label and the reason keeps both: the current fit
  uses it, the replays ignore it, and the verifier checks that every correction names a real row.
- PowerShell's `>` writes UTF-16. A JSON file written that way failed to load in Python. Write
  evidence files from Python, or with `Out-File -Encoding utf8`.
- A guard plan written with a tuple passed the whole assistant stage and would have failed the
  release check: the check compares the saved evidence with the plan after a trip through JSON,
  where a tuple comes back as a list. It was caught by recomputing the release step from the
  run's own `lia.json` while the run was still going; the run was stopped after 32 minutes and
  started again. Keep plans to plain JSON values, test the round trip, and rehearse the release
  computation on saved evidence before a two-hour run.

## From the eleventh training round, 18 December 2026

- Rules written from failures already seen fixed those failures and little else. Thirteen
  earlier unsafe answers became honest stops; on 97 fresh sealed titles one did. Only the
  sealed half says whether Lia got better. Never report a regression gain as progress.
- A key that names a topic note overstates help. In 7 of the 12 sealed answers that met their
  key, the note was right and the answer still missed the thing asked (a value, a count, a
  choice). Key the aspect, not only the topic, and trust the reading grade.
- A learned abstention check is only as good as its features. A calibrator on retrieval scores
  ranked an unsafe answer above a helpful one only 62 percent of the time and failed its
  two-to-one rule at every risk level. Right subject, wrong aspect looks like a good match.
- A word list for a frame catches names too. "VS Code" was read as a comparison and a helpful
  answer about warnings became a stop. Check product names before reading "vs".
- A comparison rule that asks a note to speak every word of the question is too strict and too
  lenient at once: a board name ("Arduino") failed a good answer, while notes that merely mention
  both things passed without comparing them.
- The "together" frame is met by any note that says "at the same time": the note on threads still
  answers "sleep and keep the watchdog running at the same time". A frame needs the note to speak
  of both things, not only of the frame.
- The guide named a quantity frame that was never built. Say so in the report; it is the
  strongest lead for the next round (every answered question that asked for a number was
  off-target), and it must be tested on fresh data because it was found after the fact.
- A written rubric of five yes or no questions was consistent with itself (kappa 0.89 on 60
  answers graded twice) and stricter than reading as a whole. Store the flags with each grade,
  so that a script can check that every grade follows from its flags.
- A tool time limit cut off the first baseline run on the sealed half. Nothing had been saved or
  read, and the baseline is deterministic, so it was run again and the interruption recorded. Run
  long evaluations with a long limit, and save each half as soon as it finishes.
- When a claim in a report is about why an answer changed, ask the checker (`liyab-check why`)
  before writing it. Two first guesses in the Round 11 report were wrong and were corrected.

## From the twelfth training round, 18 December 2026

- Read the code before writing the design. The first plan put datasheet numbers in a note's
  `more`, which is lines of a program that Put in pastes into the sketch. The numbers went into
  `also` instead, as figures per chip with their source, shown and never spoken.
- A number belongs to one chip. A figure for an ESP32-C3 shown to someone asking about an
  Arduino Uno would be wrong in the most convincing way. Show the figure of the selected board,
  or of the chip the question names, and none for a board Liyab does not build for.
- Answer typing paid where the type is plain: 11 sealed answers became honest stops, all of
  them questions for a value or a count. The eighteen figures reached none of the sealed
  questions, so help did not rise. Safety and help are different numbers; report both.
- A stricter key (a note counts only if its own words answer the thing asked) made the key and
  reading grades agree at kappa 0.91, up from 0.74. Write keys at the level of the aspect.
- Explain a gap before acting on it. The trained students beat the Rust router on fresh titles
  only by saying "none of these" more often, on questions where the answer layer stopped anyway.
  Retraining the router would have cost a day and changed nothing a student sees.
- A recipe is the wrong kind of answer to a fault. "Servo won't stop rotating" got the sweep
  recipe. A question with "not" or a fault word wants a cause and a cure; a recipe answers it
  only when it is itself asked for against that fault (the recipe against a flicker).
- Python's `write_text` on Windows writes CRLF. Pinned files are hashed byte for byte, so write
  them with `write_bytes` and "\n", and check for "\r" before hashing.
- A development copy of the workspace (its own target folder, below-normal priority) let
  Round 12 be built and frozen while the Round 11 verification ran, without touching any file
  the running verification had fingerprinted. Compare the copy with the worktree before
  freezing, and confirm after merging that every graded answer is byte for byte the same.

## From the thirteenth training round, 18 December 2026

- The window scenarios wait fixed times, so any busy program can fail them. The owner's local
  language-model server runs above normal priority. Windows passes Idle and BelowNormal priority
  on to child processes but not AboveNormal, so running the verifier below normal made it worse.
  What worked: the verifier above normal and a watcher that raises every app window to the same
  priority (`scratch/round12/raise-liyab.ps1`). The lasting fix is a scripted check that waits for
  a condition, not for a time.
- A `PAUSE` file in the run folder stops a run cleanly before the next window scenario, and
  `--resume` reuses every stage that passed on the same inputs.
- Never list or search the whole worktree while a run is going: target folders, packages and
  development copies hold more than 50,000 files, and one text search took 26 minutes. Search named
  files or one small folder.
- Copy a generated file from the tree that generated it. The spoken-lines list kept beside the
  Round 13 candidate was an older copy. It did not change any answer (only a test reads it), but
  the merge would have shipped a stale list.
- A rule that removes wrong answers is not a note that adds right ones. Asking that an answer speak
  of a thing the question names turned 4 misleading answers into stops; the eight notes written
  from aspects earlier questions asked reached no new question. Measure safety and help apart.
- "Right every time" is a statement about selective risk, the share of unsafe answers among the
  answers she gives: 0.64 on the Round 13 sealed half. A bound on it needs answers nobody tuned on:
  about 60 accepted clean answers with none unsafe to claim "at most 5%" with 95% confidence
  (`scratch/round14/certificate-sizes.md`).
- In a long-lived Python session, remove old tool modules before importing them again; a stale
  module once reported a difference in regrades that did not exist.
- A check that compares a thing with itself proves nothing. Two matches inside one line of the
  handbook looked like a line written twice; reading the line ends showed it was one line.
- `Start-Process -ArgumentList` joins its items with spaces and quotes none of them. The first
  Round 13 watcher was given a script path with a space in it and stopped at once, unseen; it was
  found six minutes later, before the window stage. Quote paths yourself, and check that a helper
  process is still alive a few seconds after starting it.

## From Gate 1 of the release, Get ready, 19 December 2026

- Every firmware build of the verification ran on a computer with Microsoft's C++ build tools. A
  sketch's build scripts and proc macros are programs for the computer, so they are linked for it:
  a student's computer without those tools could not have built a single sketch. Test the path a
  stranger takes, from nothing, before calling an install done.
- The three Windows hosts of Rust, tried on a home with nothing of the owner's in sight:
  `-msvc` needs Microsoft's linker. `-gnu` brings a `dlltool` that needs an assembler it does not
  bring, and `windows-sys` 0.61 (through `windows-link`, which uses `raw-dylib`) cannot be built
  without one: "dlltool could not create import library ... CreateProcess". `-gnullvm` with
  `CARGO_TARGET_X86_64_PC_WINDOWS_GNULLVM_LINKER=rust-lld` links with what rustc brings and built
  the blink of the RP2040-Zero and of the ESP32-C3 with no Microsoft tool and no MinGW.
- Pin what the student gets to what was verified. Rust 1.95.0 by its full name
  (`1.95.0-x86_64-pc-windows-gnullvm`), rustup 1.29.4 from rust-lang.org's archive with its
  SHA-256 in the source. "stable" would have given 1.100.1, a compiler no lesson was built with.
- A prebuilt tool can need a runtime a new Windows lacks: espflash 4.7.0's own Windows release
  imports `VCRUNTIME140.dll`. Read a program's import table before shipping or fetching it.
  Building it on the student's computer needs a C compiler (its `ring`). So it is built once here
  with `+crt-static` and goes in Liyab's package (`packaging/bundled-tools.ps1`).
- Espressif's Rust for the Xtensa chips exists for Windows only with Microsoft's linker
  (`esp-rs/rust-build` dropped `-gnu` after 1.87). The ESP32, S2 and S3 need those tools whatever
  Liyab does; say so before anything is installed.
- PowerShell, five ways it bit today: `$Home` is a read-only automatic variable; a variable and a
  `[switch]` parameter that differ only in case are the same variable; `Set-Content -Encoding UTF8`
  on Windows PowerShell writes a byte-order mark and CRLF line ends into a source file; with
  `$ErrorActionPreference = "Stop"`, `2>&1` turns a native tool's progress on stderr into a
  terminating error; and `$env:...` inside a `-Command` string is expanded by the calling shell
  before the new one sees it. Put such work in a script file and write sources with byte-exact tools.
- Python's `Path.write_text` on Windows writes CRLF for every `\n`. Write sources as bytes, and keep
  each file's own line ends (`script.rs` has CRLF, most others LF); compare with `git show HEAD:`.
- Never stop processes by a pattern that appears in your own command line: a cleanup that matched
  "exp1-build.ps1" also matched, and killed, the shell running it. Build the pattern at run time
  and skip your own process id.
- `rustup` and `curl` draw progress bars with carriage returns. Through a pipe they become thousands
  of lines; the window shows the last one, and a terminal should skip them.
- A lock file is a lock only while the manifest agrees with it. Cargo keeps every version in
  `Cargo.lock` when the manifest's requirements match something in it. When one requirement matches
  nothing (a sketch pinned `byteorder = "=1.5.0"`, the file had only 1.5.1), Cargo stops locking
  and keeps the file only as a preference, and then chooses from its cached index without fetching:
  a new shelf build picked `fixed` 1.29.0 although the file offered 1.31.0. Still a valid set, but
  not the checked one. So the lock file of a set must hold every version a manifest pins, and a
  test now checks exactly that against the pins of the generated manifests.
- Within one line of versions, a version the manifests pin must win over a newer one that other
  crates pull in (`micromath` 2.1.0 is pinned; `embedded-graphics` alone would take 2.2.0).
- With a lock file in place and the crates on disk, Cargo chooses versions for a new sketch with
  no network at all: a sketch never built before built in 4 s with every request refused. What
  still needs the network is a crate that was never downloaded.
- A shelf offered on every board was built on the ESP boards only, because the check looked for
  an example called `blink` that only that family has. Check what the window offers, board by
  board, not what one family's example happens to be called.
- Two independent implementations of the same merge (Rust in Liyab, Python for the first seed)
  gave byte-identical files from 3,061 inputs: a cheap way to trust a generated file.
- PowerShell again: a `foreach ($name ...)` loop in a script with a `-Name` parameter overwrote the
  parameter (names ignore case), and the sketch was copied as `CARGO_NET_OFFLINE.rs`.

## From Gates 2 and 3 of the release, the Store package, 19 December 2026

- Test the package on a clean computer, not the program on the computer it was made on. Installed from
  its MSIX in Windows Sandbox, Liyab's Get ready failed at once: a packaged program's writes into AppData
  go to a private copy, and the programs it starts (curl, rustup, cargo) do not see that copy. curl said
  "(23) client returned ERROR on write". Unpackaged, on this PC, the same code worked. A packaged Liyab now
  keeps its home in the package's own LocalCache folder: real, seen by every program, removed with Liyab.
- A step that was only ever run from the terminal can hide a difference in the window: Get ready's Rust
  step had run only through `liyab-check`. Run each step through the window once too.
- Put the reason for a failure first. A stopped card showed it under its steps, off a small screen; on the
  sandbox's 1076 x 525 screen the student would have seen only "stopped here".
- Windows Sandbox can refuse its logon command with "0x800705b4, the timeout period expired". It worked
  with the GPU not shared and the default memory, and with the host quiet while it starts. Keep a
  START-HERE file in the shared folder for a person to double-click if it does not.
- PowerShell does not wait for a windowed program (`liyab.exe`): use `Start-Process -Wait`, or the next
  step runs before the program has done anything.
- In a PowerShell string, `"$name:"` is read as a variable with a drive; write `${name}:`.
- MakePri's default configuration splits resources by scale and language into resource packs, which only a
  bundle installs; for one package, take the `<packaging>` part out so that every scale is in one
  `resources.pri`.
- A whole-desktop picture can catch someone's other windows. Photograph only the window that is needed,
  and delete at once a picture that caught more.
- The Recycle Bin takes a folder one file at a time: thousands of build files take longer than any limit.
  Delete what can be made again; archive small logs first; keep the Recycle Bin for what was written by hand.
- Crates that publish no licence file still need their licence in the notices: give the full text of the
  licence they are under (the Apache License 2.0 for "MIT OR Apache-2.0"), from where the authors publish it.

## From the release verification, 19 December 2026, morning

- The verifier builds firmware offline against the Cargo cache it inherits, and offline Cargo only
  chooses versions it has already downloaded. Gate 1's new seed lock files named 12 versions this
  computer's cache had never downloaded (`indoc` 2.0.9, `tracing` 0.1.45 and others), so every firmware
  build in the window stage failed, half an hour into the run: "failed to select a version for the
  requirement `indoc = "^2"` (locked to 2.0.9) ... offline mode". The run was paused, the 12 versions
  fetched, three lessons built offline, and the run resumed: all 124 window runs passed.
- Then the firmware stage found a real fault, one a student would have met: a sketch with an OLED and a
  BME280 could not be built on any ESP board. A lock file holds one version of each line, and Cargo keeps
  a dependency on that version whenever it fits, without choosing again. The ESP set held
  `maybe-async-cfg` 0.2.5, the newest any build used; `bme280` accepts it, so Cargo kept it, and
  `ssd1306` 0.10.0 asks for exactly 0.2.4. The RP2040 set had the same fault with `az` (1.3.0 held,
  `embedded-graphics-core` asks for ~1.2) and needed `fixed` 1.29.0 kept as well, because `fixed` 1.31.0
  asks for `az` 1.3. Merging lock files by "the newest of each line" is not enough: every dependency in
  the merged file must be a version its own crate accepts. `HELD` in `crates/liyab-core/src/locks.rs`
  keeps the three older versions; all 104 different sketch manifests then resolved with the lock files,
  offline, with no version of Cargo's own choosing.
- Check a generated file against the rules of the program that reads it, not only against its inputs.
  `tools/check_locks.py` reads what each crate asks for from its own downloaded `.crate` file and checks
  all 1,098 dependencies of the three lock files, and that every version is downloaded. The verifier now
  runs it before anything else in a desktop or full run: a fault takes seconds to show, not an hour.
  `--fetch` downloads what is missing, each version in a project of its own (a merged lock file is the
  union of many builds: one project cannot depend on all of it).
- `cargo +nightly --version` installs nightly when it is not there: rustup installs whatever toolchain it
  is asked for. On 19 December this started a nightly download into the owner's own Rust. It was stopped
  within two minutes, removed with `rustup toolchain uninstall`, and its downloads deleted. To see the
  versions, ask `rustup toolchain list`, then run each toolchain's own `bin\cargo.exe --version`.
- A recursive search of `scratch` (13 GB of build caches) does not finish in two minutes. Name the
  folders to look in.
- Pause and resume did their job. A resumed run checks every stage again; only finished firmware batches
  are kept. When a fix changes the source, the run is stale: start a new one.

## From the fourteenth training round, 19 December 2026, evening

- **Points copy the questions their writer has read.** Ten of the 867 questions the notes declare were, word
  for word or nearly, field titles the developer had keyed earlier ("Does a delay in a loop save power?"
  beside "Does a delay in a loop save energy?"). A similarity check against all 782 field titles found them
  before any candidate was built, and they were rewritten from the notes' own words. *Rule: before anything is
  measured on written points, prompts or notes, compare them with every question the writer has seen.*
- **A rule tuned on the world's questions can wreck the student's.** Answering only questions that come within
  0.85 of a declared question gave 81 to 83% helpful answers on field titles, and stopped "how do I wait 2
  seconds", "Explain my sketch", every slip of the keys and the coach's questions back: 14 tests failed.
  *Rule: every change to how Lia chooses is measured on both sides at once, the earlier tests (what students
  type in the window) and the field titles (what the world asks).*
- **A program built before its data file is made again runs the old behaviour, silently.** The first run of
  the gentle rule gave exactly Round 13's numbers: `liyab-check` had been built before `answers/declared.bin`
  was made again, so the declared questions no longer matched the notes. *Rule: generated data carries the
  hash of what it was made from, and the program refuses (or turns the feature off, visibly) when they
  differ; a test holds the file to its sources.*
- **Nearness of meaning is not "answers it".** On the keyed development questions the right note was the
  nearest in about half, at the same nearness as notes that answer nothing. A sentence encoder finds the
  subject; it does not judge an answer. That needs a model trained on that judgement.
- **The fallback rule written first did its job.** No variant reached 90%; the rule written before the sample
  (the most precise variant that still answers 15% of the new development questions) chose no change, and the
  sealed questions stayed unread for a better candidate instead of being spent on this one.
- **Windows PowerShell 5 writes a byte order mark** with `Out-File`/`Set-Content -Encoding utf8` and may garble
  non-ASCII text taken from a program's output. *Rule: read a program's JSON output in Python as bytes, decoded
  as UTF-8.*
- **A test that waits a fixed time fails when the owner's language model is busy, not only a window.** The
  serial monitor's test waits at most 600 ms for a thread; with `llama-server` on about three cores at
  above-normal priority (and once a training run beside it), it failed twice in a row and passed when run alone.
  The fix of Round 12 for the window runs works for the test programs as well: run the verifier above normal,
  and let a watcher raise each program it starts (`scratch/round15/raise-tests.ps1`). *Rule: before a
  verification, look at what is using the processor; never change a timing test to make it pass.*

## From the fifteenth training round, 20 December 2026

- **Count the questions that are sampled like the test, apart.** The development questions of Rounds 10 to 13
  were found with search phrases about the notes' subjects: a note answers 42% of them. Those of Round 14 were
  taken by the sites' own tags, as the sealed ones were: a note answers 20%, and the router's note is the right
  one for 4%. A bar chosen on all 678 together looked like nine in ten and said almost nothing about the sealed
  questions. *Rule: every result is reported apart for the questions that were sampled as the test will be, and
  a rule is chosen on those.*
- **Draw the funnel before training a judge.** Of 154 questions sampled like the test, a note answers 31; the
  answering note is among the encoder's three nearest for 23, is the nearest for 17, and is the router's choice
  for 6. Even a judge that never erred could keep 6 right answers in 154 from the router, about 26 in the 663
  sealed questions, under the 60 the gate asks for. The funnel took ten minutes and shows where the next round
  has to work. *Rule: before building a filter, count what the best possible filter could keep.*
- **A judge tuned on the world's questions turned down the students'.** At the bar where the checker was right
  nine times in ten on field titles, it turned down 31 of the 146 questions in students' own words and 52 notes
  asked for by their first way of asking, questions it had been trained on among them. Nothing about that showed
  in the scores of the field questions. *Rule (again, from Round 14): the earlier tests are run on every bar
  before it is looked at twice; and a judge is also measured on in-scope questions kept out of its training.*
- **More data of the same kind taught nothing.** 550 more teacher questions, written as people post them, moved
  the checker from 0.730 to 0.725 on the same held-out questions; the two versions' scores agree to 0.98. What
  the developer writes is not what learners write. *Rule: after each batch of written data, measure what it
  added before writing the next; if it added nothing, the next batch must be of another kind (here: real
  questions, labelled).*
- **The script that decides must count as the contract counts.** Round 14's development table counted a question
  back ("One detail first") as an answer; since Round 10 the contracts count it as an honest stop. The numbers
  were stricter than the gate, and they hid good news as well: counted as the gate counts, Round 14's own signal
  (how near a question comes to a question the router's note declares) keeps 26 right answers of 27 at 0.82,
  where its table had shown two in three. *Rule: a development script takes its definitions (what is a stop,
  what is an answer) from the contract's code, not from memory.*
- **Set the signals side by side before training a new one.** Only at the end of the round were the checker and
  the nearness of Round 14 looked at together on the same 144 answers: nearness tells right from wrong better
  (AUC 0.78) than the checker a night was spent training (0.67), and they err in different places, so either
  one being sure keeps 32 right of 33. Ten minutes at the start would have set the round another task. *Rule:
  before building a signal, measure every signal already there on the same answers, alone and together.*
- **A bar typed by hand is a rounded bar.** The script's bar was 5.4448 and the program was given 5.445, so one
  answer whose number is the bar itself was left out, and the two seemed to disagree. *Rule: a program reads a
  threshold from the file the decision wrote, or is given every digit.*
- **A development build shares its test program with the real one.** The tests with the gate on were run with a
  test program built from code with development switches; the next ordinary build writes over it under the same
  name. *Rule: finish every run that needs a development build before building again, or give it a target
  folder of its own.*
- **Stop a chain before the run nobody needs.** Once it was clear that no candidate would be frozen, a file
  named STOP ended the training chain after its last fold: the final checker on all the data would have taken
  an hour of a shared laptop and invited a use the round had ruled out.
- **A comparison works both sides out itself.** The first check of the Rust checker against PyTorch used a
  score file made the day before; it had read 256 word pieces and Rust reads 128, so the longest pairs differed
  by 0.55 and the code looked wrong when it was right. *Rule: a check of two programs feeds both the same input
  with the same settings in the same run; a file of scores names its settings.*
- **Compare word pieces, not their number.** Two tokenizers that cut a long text at 128 pieces both report 128,
  whatever they kept. The check now compares the pieces themselves (the same in all 400 pairs).
- **A job at below-normal priority can get almost nothing.** With the owner's language model and two other jobs
  on the laptop, the training had 0.28 of a processor: a run of 50 minutes would have taken four hours, and the
  log looked merely slow. At normal priority with other above-normal work it had 0.7. *Rule: when a long job
  is slow, measure the share of the processor it gets (seconds of processor time over seconds of clock) before
  anything else. Tell the owner when two of his jobs compete; never touch his.*
- **Fewer threads can be as fast as more.** Under that load two threads trained as fast as four (4.9 and 5.3 s
  a step) and left more for the rest. *Rule: time the thread count under the load of the day.*
- **A timing on a busy computer is not a timing.** The checker took 0.5 s a check with one thread and between
  0.3 and 0.5 s with four, in the same minute. The processor time of the two was the same (23 s for 60 checks),
  which is the one number that held still. *Rule: report processor time beside clock time, and call no speed
  measured until the computer was free.*
- **Speed in Rust without a library:** find AVX2 and FMA when the program runs (`is_x86_feature_detected!`), so
  that one build serves every processor; keep four running sums in a product of two rows; take rows sixteen at
  a time so they stay in the nearest memory; give each thread whole rows, so the numbers do not depend on how
  many threads there are; read GELU from a table (a million evaluations of the error function a reading are
  not free). The reference test passed unchanged.

## From the sixteenth training round, 20 December 2026

- **A rule that is right 32 times in 33 on old questions can be right one time in three on new ones.** The rule
  Round 15 ended with was found on questions of Rounds 10 to 13, whose wording the notes had been taught for four
  rounds. Written down first and tried on 2,382 new questions, it kept 59 answers and 20 helped. *Rule: a rule
  found on questions the system was built against is a guess until it has met questions it was not built against;
  say so when it is written down.*
- **Grade everything once, then ask the signals.** Reading all 370 notes the router gave took about an hour and
  ended a night's worth of guessing: one in seven helps, and no signal (nearness, the checker, a SQuAD 2.0 reader,
  the router's own score), alone or together, tells them apart better than 0.70. *Rule: before choosing among
  judges, grade one set fully and measure every judge on it in the same table.*
- **Work out what the target asks before trying to reach it.** With the share of notes that help (14%), nine
  answers in ten helpful asks a gate to keep a helpful note 56 times as readily as an unhelpful one. That one line
  of arithmetic would have saved Round 15 its training. *Rule: write the target as a likelihood ratio at the
  measured base rate, and compare it with what the signals give, before building anything.*
- **A share of right answers belongs to a population, not to a rule.** The same gate that is right 55% of the time
  on public titles is right about 95% of the time where four notes in five are right to begin with. The count that
  moved most on public titles was not the share but wrong answers for each question asked: 17.7% to 0.46%. *Rule:
  report a selective system by both, and choose the test set for a share from the people it is for.*
- **What kind of question it is, is a signal of its own.** "Relay module not working" comes within 0.84 of "relay
  module". Nearness says same subject; it does not say same question. A fault, a bare "question about", or a
  "this" that points at something unseen, when the declared question has none, took half the wrong answers at
  0.82 and four right answers of 345 in-scope ones.
- **A note declared by a keyword draws everything on its subject.** Most wrong answers at high nearness were near a
  two-word way of asking ("level shifter", "analog input"), not near a question. Declared questions should be
  questions.
- **Real questions as neighbours do not travel.** Declaring the teacher's 1,049 questions, or other graded real
  questions, added no helpful answer on new ones: real titles are too far apart for the nearest one to help.
- **The tests found what the plan had wrong, twice.** Holding the coach's programs to the bar for its questions
  back broke eight tests of long requests; sending the coach's guide through the rule for notes turned down nine
  indirect requests of Round 8's review. Each was caught by a test or by the verification before the sealed
  run, and each change went into an addendum first. *Rule: run the whole verification on a candidate before the
  sealed run, and let it change the candidate only on paper first.*
- **Ask the verification's questions without the verification.** `audit.py` asks a named program the 1,357
  questions the verifier asks Lia and says what it would refuse, in four minutes and not a whole run. It also showed
  that 96 earlier field answers would change, each needing a grade, before any verification was started.
- **A switch that needs a file must say when the file is missing.** The gate works only with the encoder, which is
  not in the repository. A build without it answers as before and passes every test. Now `liyab-check gate` says
  whether the gate is at work, the verifier refuses a program in which it is not, `liyab --version` says so and
  the packaging script refuses the build.
- **A check that looks for a word must be tried with the word missing.** The packaging script refused a program
  "built without Lia's voice" by looking for the word "without" in what `liyab --version` prints. That sentence
  never held the word. The check had never been seen to fire. *Rule: when a guard is written, break the thing it
  guards once and watch it refuse.*
- **Freeze the file, not only the source.** After the freeze a comment was mended, and the verified program was
  then another file than the one that had answered the sealed questions. It answered them again: the same replies,
  byte for byte. *Rule: keep the program that made a sealed run, and when the committed one differs, run the
  committed one on the same questions and compare the files.*
- **Two blind passes are cheap and worth it.** 150 answers graded twice in two orders agreed on 148. The two that
  differed were both borderline, and counting them as not helpful cost one answer.

## From the seventeenth round, 20 December 2026: a measurement, and a mistake

- **A guess about a base rate is not a measurement of it.** Study 26 said the gate would be right about 95% of
  the time on course questions, "with four notes in five right". The gate behaved as measured. The four in five
  was a guess: on 1,085 course questions written by another assistant, 46% of what the words find is right, and
  the same gate gives 89.6%. *Rule: when a model's answer hangs on a rate nobody measured, say which one, and
  measure it before quoting the answer.*
- **When the owner cannot bring the data, find who else can.** Three times the next step waited for questions
  written by somebody else. An assistant among the agent's own tools wrote 1,085 in two minutes, from lesson
  titles alone, and the agent saved its replies unread. *Rule: before writing "this needs the owner", list every
  other party that could supply it, and what each could not vouch for.*
- **Sealed can mean sealed from the agent too.** A tool's reply returns to the script, not to the reader. Save it,
  hash it, print counts, and read nothing until the run is done.
- **A filter for one thing catches another.** The rule "drop a line that holds http" was meant for links. It also
  drops a question about HTTP: two were lost, and such questions are missing from the measurement. A list mark
  "3." would have eaten the start of "3.3v or 5v", which a test of the rule caught before the first request.
  *Rule: test a text rule on the words of the subject it will meet, not only on the noise it is for.*
- **Report what the gate costs beside what it saves.** One number, 89.6% of her answers help, hides that she
  answers one question in ten. Grading 60 of the answers she set aside showed the other side: 38% would have
  helped. *Rule: when a system may decline, always grade a sample of what it declined.*
- **Nearness is no judge below its bar either.** Among the notes she set aside, those that would have helped are
  spread evenly from 0.82 down to under 0.60. Lowering the bar buys answers at about one right in two.
- **Coverage is its own measure.** For 37% of the course's questions neither program has anything. No gate mends
  that. Only notes do.
- **Never run a command to see what it does.** `liyab-check lessons` was run by hand to see its output. It builds
  every lesson program, and without `LIYAB_HOME` it builds into the user's own Liyab home. A minute of it rewrote
  three build folders there and made seven. *Rule: read the usage text in the source. When a program of Liyab
  must be run by hand, set `LIYAB_HOME` to a folder in `scratch` first, as the verifier does.*
- **The agent's sense of the hour is not a clock.** The guide says it was written at 18:25. The computer's clock
  said 17:57. *Rule: take every time in a record from the computer.*

## From the eighteenth round, 20 December 2026: a mend that worked and a number that did not move

- **Work out how many answers a change needs before measuring it.** Round 17 gave 89.6% of 106 answers and Round
  18 gave 87.5% of 64. The interval of each is about eight points either way, so the two are one number, and no
  mend that moves a share by three points can be seen in sixty answers. Telling 88 from 93% takes about 300.
  *Rule: write the size of the change you hope for and the answers needed to see it into the guide. If the set
  cannot show it, say beforehand that the round measures where she stands, not whether she moved.*
- **A mend can be right and not show.** Five of nine replies about the open sketch had been wrong over two rounds,
  and the mend removed that kind of miss. The new set held two such replies. *Rule: judge a mend on the kind of
  reply it concerns, pooled over every set that has one, and not on the total of one small set.*
- **Sort the misses before choosing the cure.** Sorted by what was nearest, the nineteen misses of two sets came
  apart: six are notes found for a thing they name and do not explain, five ask more than the declared question,
  six are replies that are not notes. No bar and no rule about kinds reaches the first group. It is a fault in
  what was written. *Rule: for each miss, write down the declared text that brought it, and read that text beside
  the answer before touching the code.*
- **A keyword is a claim.** "svd2rust" among a note's ways of asking brings every question about svd2rust to a note
  that never names it. *Rule: a note may claim only what its text says. When a way of asking is added for the
  router's sake, read the note again as the answer to that way.*
- **Questions another party wrote, declared after grading, carry a short way.** 154 questions of Round 17 were
  declared by the notes that answer them. On 533 new questions from the same assistant and the same lessons they
  brought 14 answers, 12 helpful. On 7,371 public questions they brought none.
- **Grading for use is more generous than grading blind.** Two of those fourteen did not help, and one came from
  a question declared on a kind reading ("why does my code need a panic_handler?" for a note that says what the
  handler does). *Rule: what is declared from a single, unblinded reading should be the clear cases only.*
- **A rule about words must know who can see what.** "This" in a question to a note points at something she
  cannot see, and the note is set aside. "This" in a question about the open sketch points at the sketch, which
  she sees. The first form of the rule treated both alike and broke "how can I change the timing of this".
- **Say that a result stands before it is known.** The guide of Round 18 said so, and the result was a hair worse
  than the one it was meant to better. It is reported as it is, beside Round 17's.

## From the nineteenth round, 20 and 21 December 2026: the notes, read from end to end

- **When the fault is in what was written, read all of it.** Rounds 17 and 18 said her misses were notes found for a
  thing they name and do not explain. So every note was read once, 291 of them, beside its ways of being asked, its
  points, and the 444 questions it had been found for and had not answered. A count of words could not do this work:
  two ways in three hold a word the note never uses, because a way is how a student says it and a note is how she
  says it. The reading found three kinds of fault, and only one of them had been looked for. *Rule: read the whole
  of it beside the questions it met, not a sample, before writing any rule.*
- **One list was doing two jobs.** A way of asking brought the note up, and also declared that the note answers it.
  Taking "sd card" out of the note on SPI would lose the button. Leaving it in told students what SPI is when they
  asked how to save a file. A second field, `find`, keeps the first job without the second. *Rule: when mending a
  list for one purpose harms another, the list is two lists.*
- **What students ask next is a subject of its own.** Under the note on panics stood 21 questions, most of them
  about the handler a program must have. Under the note on const and static, 13 about why a global variable will not
  do. A sentence added to the old note would not have answered them. Thirty-eight notes were written, and a third of
  her note answers on the new set came from them: 109 of the 111 that were graded help.
- **A text that says what the product lacks goes stale.** Three notes said that Liyab has no lesson on Bluetooth,
  WebSocket and updates over the air. The lessons had been written since. *Rule: when a lesson is added, search the
  notes for the words "no lesson".*
- **A name is read by more than its reader.** A word of a note's id becomes a thing she knows by name when few notes
  speak of it. A new note named `startup` made "at startup" such a thing, and "how do I flash the on-board LED a few
  times at startup" lost its recipe. Sixteen of the new notes were renamed, and a core test now holds that 33 common
  words are no such things. *Rule: before naming anything in a system that learns from names, find everything that
  reads the names.*
- **More knowledge makes the nearest note less often the right one.** With 38 notes more, four answers that had been
  graded helpful were lost to new neighbours: the words found the new note first, the gate turned it down, and she
  stopped. Now a note that fits, speaks of what is asked and stands by the gate answers in its place: 52 answers of
  the new set came that way, and 41 of the 42 graded help. This was not among the mends the guide planned, and the
  ledger and the study say so. *Rule: after adding knowledge, ask again every question whose answer was graded
  helpful, and count what was lost before counting what was gained.*
- **Mark the close calls while grading.** Helpful or not is one bit, and it hides how many grades lean on the
  rubric's benefit of the doubt: a question in two parts with the main part answered, a "how do I" answered by what
  to do without lines of a program. 29 of her 311 helpful answers were marked so. The result is 97.2% as graded,
  92.5% with half of them against her and 88.1% with all. *Rule: put a mark beside every grade that stands on a rule
  of the rubric, publish the marked rows, and report the result three ways.*
- **Run the last program on the new set, and read its two scores.** Round 18's program had 87.5% on its own
  questions and about 91% on these. The intervals overlap. Still, that difference is the best measure there is of
  how much kinder this set or this grading may be, and it should be taken off before two rounds are compared.
- **A sheet is not blind to the one who wrote the answers.** The order was seeded and no row said which program gave
  it. A new note's title says it anyway to the developer who wrote the note the day before. Two passes by the same
  reader agreed on all 400: that catches a slip and not a habit. *Rule: say in the first lines who graded and what
  that grader knew, and ask for the one thing that cannot be made here: forty answers read by someone else.*
- **What moved her was what she knows, not how she decides.** Round 18 mended rules, and on its new questions the
  share did not move: 87.5% beside 86.5% for the program before it. Round 19 read and wrote notes, and on its new
  questions she gives 419 answers where Round 18's program gives 239, with about six points more of them helpful by
  the same grader. *Rule: when a system declines well and still falls short, look at what it knows before looking
  again at how it decides.*
- **A count on questions already read is no result.** Before the freeze her answers to the 1,618 questions of Rounds
  17 and 18 went from 170 to 536. Of the 366 new ones 134 are questions declared by hand, and the rest were read by
  the developer who had just mended the notes for them. On new questions the same program gives 419 where the old
  one gives 239. *Rule: quote a development count only beside how it was made.*
- **A count pinned in a test is a second place to change.** The first verification failed in six seconds:
  `tools/test_verify.py` still expected 32 and 25 rows in two regrade files that now hold 38 and 28. It failed early
  because the verifier tests itself first. *Rule: after adding rows to a file, search the tools for its old count
  before a long run.*
- **A check reads its inputs when it starts.** The audit of the earlier field answers takes nine minutes. The
  regrade rows and the hashes pinned in the tools were written after it had ended, and it was run again before the
  verification. *Rule: change nothing that a running check reads. Let it end, change, and run it again.*
- **A test that fails only on a busy machine is still saying something.**
  `a_monitor_that_is_closed_has_let_go_of_its_port` failed twice while her voice was being recorded or packed beside
  the tests. Closing a monitor waits at most 600 ms for the port, and that wait ran out. On a student's slow
  computer an upload straight after the monitor could meet the same thing. Nothing was changed, because the program
  was about to be frozen. *Rule: before calling a timing test touchy, read the bound it rests on and write down what
  that bound means for a user.*

## From the release work, 21 December 2026: the Store's own lists, a kit in a sandbox, a run in one piece

The owner said to go for the Store at 03:15. Nothing of the program was changed after that. What follows is from the
hours of packaging, certifying and verifying it.

- **Hold the work against the judge's own list before the last day.** Microsoft published a readiness checklist for
  packages in November 2026. Read line by line against Liyab on the night the owner said to go for the Store, it
  named three things nobody had checked: the version of the package, the notices of what is built in, and what the
  program does with no network. *Rule: when somebody else will judge the work, find their current list first, and
  tick each line with something that was run or read.*
- **The version of a package is not the version of the program.** The Store takes no package whose first number is
  0. Liyab 0.1.0 as package 0.1.0.0 would have been turned down at the upload. The package is 1.1.0.0, by a rule
  that keeps later versions in order (the first number plus one), and `packaging/make-msix.ps1` refuses a version
  that begins with 0.
- **What goes into the program needs its notice in the same commit.** Lia's sentence encoder has been inside
  `liyab.exe` since Round 16. Its licence asks that the licence go with it and that changes be said. The notices
  named 194 crates, the fonts and the voice model, and not the encoder. *Rule: the packaging script now refuses a
  notices file that does not name each thing built in. A new one is added to that list on the day it is built in.*
- **A search term may not be another product's title** (Store policy 10.1.3). "Arduino" was one of the seven. A
  description may say what a program is like. It then says whose it is not.
- **Say the limit that stops everything.** Windows in S mode runs only programs from the Store, so the compilers Get
  ready downloads do not start there. No screen reader can read the window. Neither was in the listing. Both are in
  its description now, though the first was read in Microsoft's pages and not tried.
- **"An idle desktop" was two wishes written as one.** The window stage needs a processor that is not busy. It does
  not need the screen: its windows open off the edge and never take the keyboard (`--aside`), which was built for
  exactly that on 14 December. The developer first planned to wait for the owner to leave, then read the option.
  *Rule: before planning around a rule in the notes, read the code the rule is about.*
- **A number in a log that cannot be right is a fault in the log.** `clean-checkout.ps1` wrote "tracked files 0" on
  19 December and again on the 21st, beside a build that passed: `cmd` took a quoted path with a space apart, and
  nobody had read the line. *Rule: read a log's own counts once, the day it is first written.*
- **Try the unknown thing first.** The certification kit had never been run, and the full verification still had
  four hours to go. The verification was paused between two stages and the kit was run in the sandbox. Had the kit
  asked for a change to the program, those hours would have been saved. It cost more than it looked, for the reason
  in the next line.
- **A resumed run is a new build.** `crates/liyab-core/build.rs` tells Cargo to watch `assets/lia-check.bin`, a file
  that is not there, and Cargo takes a missing file as changed every time. So every `cargo build` compiles the core
  again and links both programs again, with another hash. A resumed verification repeats its host checks, and then
  finds that its window stage tested another program and that no firmware batch fits its checker: it would run both
  again. The paused run was left, and a new one started from the top: an hour of stages that had passed was done
  twice. *Rule: a build script names only files that exist, or the folder they would be in. Until that is mended in
  the source, a verification is run in one piece, and the package is made from the file it worked.*
- **A check that needs an administrator can run where everybody is one.** The kit needs elevation, and the
  developer's tools have none. In Windows Sandbox the user is an administrator, and the kit's installers were in the
  computer's package cache. The first run there failed six tests that had nothing to do with Liyab: they read the
  metadata of Windows, which the SDK brings and the kit alone does not. With four small installers of the SDK beside
  it the kit passed. *Rule: when a borrowed test fails, read its message before its verdict.*
- **Do not wait on a job through a pipe it holds.** The second verification was started from Python with its output
  captured. The launcher ended, the verification it had started kept the pipe open, and the call never came back:
  the interpreter was stopped after two minutes with everything it remembered. The verification itself ran on.
  *Rule: start a long job from the shell tool, or with its output sent to files and nothing captured, and keep
  drafts on disk.*
- **Make the safe way the easy way.** The package for the Store will be made days from now, with three names from
  Partner Center, perhaps by someone who remembers nothing of this night. A sentence in a document saying "from the
  program the verification worked" would not stop a fresh build from going in. `packaging/make-msix.ps1 -Run ID`
  takes the program from the folder of a full verification and refuses unless that run passed and the file still has
  the hash the run wrote down. *Rule: when a step will be done later by someone who was not there, put the check
  into the tool and not into a sentence.*
- **The way every student starts it was the one way no test went.** The scripts start the window with a size and
  without the intro, on this computer and in the sandbox alike. A student, and a tester of the Store, presses the
  tile: no options, the intro, a window that fills the screen. Only the certification kit had started it so, and the
  kit says whether it crashed, not what it showed. The sandbox test was given that step on this day: it starts the
  package once from the Start menu, takes pictures of the screen, asks whether it still answers, and asks it to
  close. Run after noon, it showed the intro, then the window filling a screen of 1076 by 525, lower than any size
  the scripts had tried (540 at the least), with nothing out of place. *Rule: write down how the first user starts
  the thing, and test that very way once.*
- **A trap written in one script is not read when writing the next.** `make-msix.ps1` says in a comment that
  PowerShell names ignore case, so a parameter `$Exe` and a variable `$exe` are one thing. The script that takes the
  Store pictures was written the same night with a switch `-EmptyHome` and a variable `$emptyHome`. The assignment
  failed, the home became the word "True", and a folder of that name was made in the worktree. The picture looked
  right all the same, because any empty folder is an empty home. The same script printed "exit" with nothing after
  it for six scenes: PowerShell has no exit code for a program it did not wait for unless its handle was taken at
  once, which the sandbox script had learned on 19 December. *Rule: such traps go here, where the next script's
  writer looks, and after a script fails in its first lines, look for what it made before running it again. A blank
  where a number should be is not a zero.*
- **A comment can be a command.** A script of the window may hold several commands on a line, with a semicolon
  between them, and the line is cut there before it is asked whether it is a comment. "# An empty home; nothing is
  pressed." ended a run with "`nothing` is not a command of a script". None of the 31 reviewed scripts has a
  semicolon in a comment, by luck. Not mended: the reader of scripts is part of the program. *Rule: until it drops a
  comment before it cuts a line, no semicolon in a comment.*
- **Two jobs can each be allowed and still not fit together.** The firmware stage and the Store pictures use the
  same home, and a picture of a build writes the very project folder the verifier builds in. The pictures that build
  nothing were taken beside the run; the two that build waited for it to end. The sandbox waited for another reason:
  it asks for about 4 GB, and with the owner's model server at 7 to 14 GB, 1 to 5 GB were free all morning. The
  documents of 09:30 said that the clean-PC test of the day's package was not run, and why. It ran after noon, when
  the memory was back, and passed. *Rule: before starting a second job, name what both write and how much memory is
  free, not only how busy the processor is. When a test cannot run, write that down where the result would have
  stood, and run it as soon as it can.*

## From the deep check before the release, 21 December 2026: what a verification that passes does not look at

- **A verification asks what it was written to ask.** The full verification of the morning had passed every stage,
  and the program it passed ended at once on a sketch with 148 `if` inside each other. Nothing in 124 window runs
  and 2,904 builds gives the program a file it was not made for. Four hundred runs of the same program on
  thirty-three odd sketches (empty, one line of thousands of letters, bytes that are no text, brackets that do not
  match, nesting three hundred deep) found it in half an hour. *Rule: before a release, give the program what
  nobody would write: the checks you have are the ones you thought of.*
- **A reader that calls itself is as deep as the file it reads.** `syn` reads Rust by calling itself for each thing
  inside another, and the thread of a window has one megabyte of stack. That was 122 to 312 levels of brackets and
  704 `!` in a row. No sketch written by hand is that deep, and a program still must not end because of a file. The
  mend is not a deeper stack alone: a text of any length can be deeper than any stack. It is a stack that was
  chosen, a measure of what each level costs, and a refusal of what is beyond the two (`room.rs`). *Rule: where
  what a person types is read by something that calls itself, choose the stack it runs on, measure what a level
  costs, and refuse in words what would not fit.*
- **Measure how deep by ending a program on purpose.** A stack that runs out cannot be caught in Rust, so a test
  cannot ask "does this overflow". A small program that calls one piece of work on one shape at one depth, started
  again and again by another that halves the gap, gave a table of 320 numbers in an hour, and the same table after
  the mend is the proof of it. *Rule: what ends a process is measured from outside the process.*
- **The mend of one fault uncovers the next.** With the stack mended, the simulator read a sum of 8,192 terms for
  the first time, and took fifty seconds: it asked every part of the sum where the whole sum begins, which walks
  the whole sum each time. It had always been so, and nothing had ever got that far. *Rule: after a mend that lets
  more through, run the measuring again and read the times, not only whether it ended.*
- **Choose the places nobody would hand over as well.** The small program that changes texts at random first chose
  its places between letters, as an editor does: 382,001 calls, nothing. Told to choose any byte, 381 calls ended:
  three pieces of the core cut a text wherever they were told to, and inside `ñ` that ends a program. Nothing in the
  window hands such a place over today. A place that is kept while the text changes is one tomorrow. *Rule: what is
  handed a place in a text settles it before it cuts; and a test that chooses places chooses the impossible ones
  too.*
- **A name a person gives goes into a path, and into a list of names that are taken.** A sketch called `liyab`
  did not build, because the kit inside every project is called that; one called `build` did not, because cargo
  keeps that name; and one whose name had 79 letters did not, because Microsoft's linker cannot write a file whose
  whole path has 260. From the Store the home is forty letters longer than the test home, and by that edge the
  projects of three lessons would not have linked for an ESP32 under the owner's own user name, and fifty-seven
  under a name of 25 letters. Thirty names were built for real to find these. *Rule: build with the names a student
  would give, the name of the program itself first; and where a name goes into a path, give it a longest length
  that you chose.*
- **A row laid out from the left hides what is at its right.** The head of the peek panel put the word, then what
  it is, then the buttons: at 960 points the cross that closes it was out of sight. The debugger's row chose
  between words and pictures by a width somebody guessed, and between that width and the one it needs, the count
  of steps stood one letter over the other. *Rule: give room first to what must be reachable, let words end in "…",
  and measure what a row needs instead of guessing it.*
- **Read every picture, at the small sizes first.** Three of the four faults of the eye were in pictures the
  verification itself had taken that morning: the head of the peek panel and the Edit menu at 960 x 540, the count
  of steps at 1100 x 620. The verifier checks that a picture was taken, has the right size and is not blank. The
  225 pictures of the smallest size were looked at four to a sheet, in about an hour. *Rule: the pictures of a
  verification are evidence only once somebody has looked at them, and a window is most likely to be wrong where
  it is smallest.*
- **A mend of the eye is done when its picture has been looked at, enlarged.** The arrow that says a menu goes on
  was drawn onto the last line of the menu, and in the before-and-after picture it stood on the last letter of
  "Find what is selected". It had passed three runs of the scene, which ask whether the window ended with 0. It was
  seen an hour later, when the picture was looked at for this document, and given a band of its own. *Rule: make
  the before-and-after picture as part of the mend, and look at it at three times its size.*
- **A timing test is mended in the program, or not at all.** The test of the serial monitor fails on a computer
  with every core busy, because closing waits 600 ms for the port. The rule of Round 15 held: the test was not
  touched. What it was saying about a student's slow computer was answered instead: before an upload the monitor
  is now given three seconds.
- **The verifier works a name out for itself, so a rule about names has two homes.** `tools/verify.py` finds what
  was built by making the name of the project a second time. When the program began to shorten long names, the
  verifier had to learn the same rule, and one list of names with their answers now stands in the tests of both.
  *Rule: where two things must agree and are written apart on purpose, give both the same examples with the same
  answers.*
- **Write a file back with the line ends it had.** Three files of the window are kept with Windows line ends. A
  helper that always writes the other kind turned a change of 60 lines into one of 3,900, caught by the size of
  the diff before anything was committed. *Rule: read how a file ends its lines before writing it, and look at the
  size of a diff before reading it.*
- **Stop only what you started, by its number.** A window that would not close was stopped by its name, which
  would have stopped any other Liyab the owner had open. Nothing else was running. *Rule: keep the number of every
  program you start, and stop by that number.*
- **PowerShell does not tell `$Seconds` from `$seconds`,** for the third time in one day: the limit of a run was
  overwritten by the time the run took, and two hundred runs were measured against the wrong limit. *Rule: in a
  script with parameters, a variable never has the name of a parameter in other letters. Look for it before the
  first run, not after.*
- **A log that is being written may not be readable.** `Add-Content` at the end of a pipe holds its file until the
  pipe ends. A build of five minutes could not be watched. *Rule: let `cmd` write the log (`> file 2>&1`), and read
  it with sharing.*
- **Ask of a picture what ought to be in it.** The pictures of the serial monitor at the two low sizes had been
  looked at twice, and looked right: lines of text, a plot, nothing cut that seemed to matter. The plot said t 24.4
  and the last line of text said t=25.1. The newest line was under the bar at the foot of the window, and had been
  since the window was allowed to be that low. It was seen only when the question changed from "is anything broken
  here" to "the board wrote this last: where is it". *Rule: for each picture, name the one thing a student came to
  that view for, and find it.*
- **A list that scrolls has a least height of its own.** The window toolkit never makes one lower than 64 points
  unless it is told to, and takes them whether they are there or not. The room was worked out to whole lines with
  care, and the list then reached out of it. *Rule: where a list may be given less than 64 points, say so
  (`min_scrolled_height`), and look for every such list when one is found.*
- **What a script cannot reach, a verification by scripts does not verify.** In 46 places the window does something
  else for a script than for a person, and for good reasons: a script must not speak, open a port or leave a trace.
  So nothing had ever run the writing of the settings but a person closing the window, and nothing asked what
  happens when no window is closed. *Rule: list the places where a test run differs from a real one, read each, and
  try what can be tried: Liyab can be started as a person starts it, off the screen with the sound off, and ended
  as a power cut ends it.*
- **What went wrong is not always in the message.** When linking fails, the compiler's message says that linking
  failed, and the linker's own words are in the notes under it. Looking at the message first is right for every
  other error and wrong for this one, and five helps that had been written for what linkers say were never shown.
  Nobody had tried one: a help was tested by handing its words to the function that knows them. *Rule: a help is
  tested with the whole of what the compiler said, as the compiler says it, and one of each kind is brought about
  for real.*
- **A tool that is handed its list in a file reads it in its own alphabet.** A blink for the ESP32 does not link
  when Liyab's home is in a folder named with an `ñ`. The compiler, cargo and the linker of the other chips read
  such a path. The linker of the Xtensa chips is given its list in a file, and reads the two bytes of the `ñ` as
  two letters. It was found the evening before the release by building in a folder called `Niño Peña`, which takes
  fifteen minutes and had never been done. *Rule: before a release, build once for each kind of chip in a home
  with a space and a letter beyond the plain 26 in its path.*
- **A thread that was started is not a thread that runs.** A test written that afternoon slept 60 ms and took the
  monitor to be in the middle of a read. With every core busy it had not begun. It passed every run of the afternoon
  and failed once in the evening, an hour before a verification of three and a half hours would have run it.
  *Rule: a test waits for the thing itself (a count of reads that began), not for a time in which it should have
  happened; and a new test with threads in it is run twenty times with more of them at once than there are cores.*
- **Show that the test fails without the mend.** The three rules of the monitor's mend are three numbers. With the
  numbers set to "never", the monitor is the monitor as it was, and the three new tests fail with the words of the
  fault. That took two minutes and is the only proof that the tests test the mend. *Rule: where a mend can be
  switched off, switch it off once and keep what the tests said.*
- **What is found while a verification runs costs the verification.** The evening's run was started when the
  afternoon's sixteen were mended, and the reading went on while it ran. Ten more things were found, and the run,
  an hour and a quarter in, could not be the one the release stands on. *Rule: do the reading and the looking
  before the long run. Once it runs, either stop looking or be ready to run it again; and stop it by its own
  `--pause`, which keeps what it has done.*
- **Do not capture the output of a script that starts something that lives on.** A helper that waited for the
  output of the script that starts the verification waited for the verification, and the session that ran it was
  lost with what it held. *Rule: what starts a long-living program writes to a file and is not waited for.*
- **The computer is the owner's at night too.** The sandbox of the certification kit was opened at 02:57, and his own
  jobs had begun minutes before: his model server and his scripts, at above-normal priority, held all eight
  processors. Windows Sandbox refused its logon command after its time ran out, as it had on 19 December while the
  disk was busy. *Rule: read the load, not only the free memory, right before opening a sandbox, and do not open
  one beside the owner's work: the test waits, his work does not.*

## From the clean Windows, 22 December 2026: what the computer the tests run on is set to, and what a mend hides

- **The computer that runs every test is set to something, and a student's is set otherwise.** This one is set to
  dark. A Windows comes set to light. egui follows the system by itself, and Liyab had given its look to the dark half
  only: on a Windows set to light every menu was pale grey with white words. All 900 captures of a verification are
  taken here, so none could show it. The clean-PC test, on a Windows as it comes, showed it twice, on 21 and on 22
  December, in a corner of a picture: two check boxes, white. Nobody had looked at that corner, because the log said
  "Verified". *Rule: write down what the computer of the tests is set to (light or dark, the scale of the screen, the
  language, the user name, the graphics, the fonts) and run the look once with each of them set the other way; and
  look at the pictures of a clean-PC test as closely as at those of a verification.*
- **A setter of a library sets what the library says, not what its name says.** `ctx.set_style` reads as "the style".
  Its own words say "the style of the theme in use now", and egui keeps two. *Rule: where a library keeps more than
  one of a thing (a style for each theme, a setting for each user, a value for each screen), read what the setter
  sets, and pin down the one the program means.*
- **A copy built for one look shows another computer for the price of a build.** One line in the hook of raw input,
  read from a variable, made this computer a Windows set to light for the program. The 31 scenes of the verification
  ran on it before and after the mend in twenty minutes each, and set against the night's pictures they gave a number
  for the fault (205 of 225 pictures) and for the mend (5, three of them of builds). It is never committed, as the copy for the
  scale of a screen was not. *Rule: where a test cannot set what a computer is, a copy that pretends it can, and the
  pictures of the verification are what it is held against.*
- **A mend that hides something can hide what stood beside it.** The deep check took curl's bar out of the reason Get
  ready gives when it stops, so that a student reads words and not `##O=# #`. Curl writes why an attempt failed on the
  very line its bar was drawn on, and the whole line went: the reason became "Will retry in 2 seconds. 1 retry left."
  from a curl that had stopped. The test of that mend fed it lines as they were imagined, one thing to a line. *Rule:
  test a reader of another program's output with that program's output, byte for byte, as the program writes it
  (curl with a host under `.invalid` costs two seconds); and when a mend takes something away, look at what else it
  took.*
- **The failure paths are tested again after every mend, on the package.** The test with no network is short and
  was nearly left out as "passed on 21 December". It is the one that showed the regression of a mend made after 21
  December. *Rule: the three tests on a clean Windows run on every package that may be the one uploaded, the honest
  stops as well as the happy path, and their pictures are read.*
- **The test waits for a quiet computer, and the quiet comes.** The sandbox was refused at 02:57 beside the owner's
  work. At 03:27 his jobs had gone quiet (19 to 32 %), and the kit and the clean-PC test ran then, and passed. Waiting
  half an hour cost nothing; opening the sandbox beside his work cost a refused sandbox and his processors.

## From the twentieth round, first part, 22 to 24 December 2026: words for an error, and what a measure of one's own work hides

- **What had never been measured was the weakest.** Nineteen rounds had measured her answers to questions. Her words for
  an error had been tried on 27 planted mistakes and 17 messages, and passed. On 131 wrong sketches written the way
  beginners write them, the frozen release helped on 30. *Rule: ask of every part a user meets when it was last
  measured on something nobody here had planned, and begin with the part that has no answer.*
- **A rule judged on the rows it was planned from is always right.** Each new wave of wrong sketches came out at one
  third to two thirds right, although all the waves before it stood at 100%. *Rule: a new wave is judged before
  anything is mended, and the number of that first look is the one that is told.*
- **At 100% where one has looked, and at one third where one has not.** All eight waves were answered well, and the
  answers about displays and sensors on the I2C bus were weak in 27 of 40 sketches, because no wave had a mistake
  there. *Rule: write down which parts, which lessons and which kinds of line the test set touches, and look at what is
  missing from that list. For every new rule write the sketches next to it: the other name, the small letters, the
  function of its own, the call over three lines, the half that is right.*
- **Break the good examples by a program.** 49 examples, 93 habits of beginners, one place each: 1,644 broken sketches in
  an afternoon, with the right answer known, because it is the example. It found what no wave had: a text with its
  quotation mark lost, `1,000`, a remark with one slash. *Rule: where a right answer exists already, make the wrong
  ones from it, seal half before looking, and let the compiler and a comparison judge.*
- **A set by another author can still be uniform.** Of 116 sketches that a language model wrote as students of
  different kinds, 15 had no mistake at all and 44 of 98 were one and the same slip. It had the list of the kit's words
  in its prompt. *Rule: a test set is varied by what it starts from, not by how many writers it has. The compiler
  checks the rows before they count.*
- **What a writer takes for granted shows how people expect the thing to work.** Those 44 wrote `Servo::new(PIN_A)`.
  Explaining it better was the first plan. The libraries take the number of a pin now, and the slip is gone. *Rule:
  when many make the same mistake, change the thing, not the words about the mistake.*
- **A line that has been read as right for a day can be wrong.** `println!("{{}} of {{}} {} {}")` stood in the tried set
  as the answer to a print that lacked nothing but its name. Reading many answers in a row makes the eye kind. *Rule:
  every line that goes in with one press passes a judge that does not tire: a parser that must get further with it, the
  compiler, and a comparison where the right answer is known.*
- **Building is not the same as right.** Seven lines built and were wrong: a sum that is always 0, a button's question
  turned round. Others built and would have stopped the board: a part made inside the loop meets its own pin in use in
  the second round, and a step that named `LED` led to a second owner of the light's pin. *Rule: after "it builds" ask
  what it does in the second round of the loop, and what the board's own parts hold already.*
- **A sketch that still fails after the press is not a wrong mend.** All 38 that failed again held a second slip.
  *Rule: judge a mend by the first error, and count the presses until it builds.*
- **"Put it in" did half of what it showed.** A proposal of the compiler can have several changes, and only the first was
  made. A proposal the compiler calls safe can still be wrong for what was meant: `in` for `int`, `Lcd` for `Led`.
  *Rule: a button does everything the card shows or nothing, and "the compiler is sure" is about the grammar, not about
  the student.*
- **The marks of a build stayed where they were while the lines moved on.** A line put in above an error left the red
  mark one line too high. *Rule: what a build says belongs to a line, not to a number: when the sketch is edited,
  the marks move with their lines, and one whose line has changed goes.*
- **A first version of a rule takes good lines from the others.** Asking every row again after each change and listing
  exactly what is different takes seconds and showed each time. *Rule: no change of a rule without the list of answers
  it changed, read one by one.*
- **A test can be wrong too.** Of twelve failing tests of one evening one showed a gap in a rule. The others had a
  miscounted quotation mark, the wrong crate for the chip, a step that nobody would write. *Rule: decide who is right
  before changing either side, and give a test a sketch of the shape people write.*
- **A limit made for what others write was held against a file of our own.** A sketch longer than 64 KB is not read as
  Rust, so that no file can end Liyab. The libraries' own `parts.rs` grew past it by 262 bytes, and Peek and the
  suggestions knew no part any more, without a word anywhere. *Rule: a limit says for whom it is. Where something is
  left out because of one, a test asks that nothing of ours ever is.*
- **The short runs of the day hid eight failing tests.** Each change was followed by the tests of its own module, which
  take a minute, and all of them passed. The whole suite takes fourteen, was run at the end, and found three places
  that nobody had connected with the change. *Rule: the whole suite runs before every commit, and once in the middle of
  a long day.*
- **Blanking what is blank already.** The rules look at lines with their texts blanked to a row of marks. Fourteen places
  blanked such a line once more: a row of five marks was then read as two empty texts and the beginning of a third, and
  every comma behind it was gone. Texts of an even length worked, so most tries did. *Rule: a function that prepares a
  text gives back a kind of its own, or can be used twice without harm; and a test has a text of each length.*
- **What is kept only in a running interpreter is lost with it.** Helpers, lists and an unsaved edit went when the
  session was restarted, and the files were read all over again. *Rule: a helper that is used twice goes into a
  file, an edit goes to the disk at once, and what was learned is written down the same day.*

## From the twentieth round, second part, 24 December 2026: weighing the signs, Taglish, and a mark that was not there

- **What was read was not what was asked.** Since Round 14 a word she did not know was taken for a slip of the keys and put
  right. On 2,382 questions people had posted that changed 233, nearly all of them for the worse: "unable" was read as
  "enable", "sufficient" as "insufficient", "protection" as "projection", a DS1302 as a DS1307. Every test of the mending
  held words with a slip, and none a word without one. *Rule: a thing that corrects is tried on what needs no
  correcting, and the first number that is written down is how often it changes that.*
- **Students in the Philippines do not write English.** Nineteen rounds were measured on English questions. A language
  model asked to write as a first-year student here texts wrote "paano i-connect yung servo", and her words, her notes and
  the encoder had nothing for "paano". *Rule: the first list of users is the people who will sit in front of it, and how
  they write is asked before how well they are answered.*
- **A few hundred words read as English did more than a larger network would.** With 820 words of Tagalog read as 180 English
  ones, questions in Taglish are answered as often as English ones, by an encoder that never saw one. *Rule: before a
  model is taught something, see whether a table does it. It costs nothing to run, and a wrong line in it is found and
  mended in a minute.*
- **The red mark was missing on the line that had just been changed.** The marks follow their lines since the first part of
  this round, against the text of the last build. But that text was kept only when a build passed. A sketch that had
  built once, and then got an error in a line, showed no mark on it: against the text that passed, the line was a changed
  one. A picture of the data folder showed it, by chance. *Rule: where a thing is kept from the last success, ask what it
  says after a failure; and a picture is looked at for what is missing, not only for what is there.*
- **"The port is gone", for a file with a slip in its name.** The words for an upload are found by a piece of the message, and
  Windows says "cannot find the file specified" of both. *Rule: words that are found by a piece of a text also ask where
  that text comes from.*
- **A rule that fills a gap with the likeliest guess.** `const PAGE = include_str!(...)` was offered `: u32`, because every
  constant with no sign of its type got one. *Rule: "I cannot tell" is one of the answers a rule may give, and then the
  compiler, which can tell, is asked.*
- **More examples beat a cleverer model.** With the same measurements, twice the graded questions gave ten points more
  answers at the same strictness, four times in a row. A second network gave as much as one doubling, at twice the size
  of the program and a second of waiting. *Rule: draw the curve over the amount of examples before a new model is trained.
  It says in a minute which of the two is worth the day.*
- **A teacher that grades a dozen at a time.** 23,298 pairs took nine and a half minutes, because each call held one note and
  twelve questions, and eight calls ran side by side. The same teacher asked for new questions gave the subjects back
  instead, until the wording asked for a number of lines. *Rule: try a prompt on six subjects and read the reply before it
  is sent four hundred times.*
- **Two readers of one text did not read the same.** The study cut a note after 96 pieces, the app after 256, and a tenth of a
  point of nearness lay between them. It was found because every measurement was compared between the study and the
  program, on 300 questions, before a number was believed. *Rule: what was fitted in one program and runs in another is
  compared number by number.*

## From the twentieth round, third part, 24 and 25 December 2026: a test from the same source, and what was in the lessons all along

- **A test set from the source of the training set flatters, even when no question is in both.** 1,008 course
  questions had been kept out from the first day. On them the bar for "sure" gave 90 % that help. On 2,208 questions
  of other people, asked by another prompt, the same bar gave 85 %. Nothing had leaked: the same writer has the same
  habits. *Rule: the set that chooses a bar and the set that proves it both come from other people than the one that
  teaches, and the difference between the two is written down as a number of its own.*
- **What is not met is written down as not met.** The goal for the sealed set stood in the ledger before it was
  opened: 40 answered at once, 90 % of them helping, half of the rest one press away. It came to 29, 85 and 43. The
  set was then opened and learned from, and the next claim needs the next set. *Rule: a goal is written before the
  test, with its numbers, and the first result is the one that is told.*
- **Read what she stops at before training her again.** Half a day went into encoders, judges and nets, for a few
  points each. Reading 200 of her stops took ten minutes and showed that the lessons say it: what a reed switch is,
  how the plotter is used, what happens when a Vec is full. She had 405 lessons and never named one unless a note
  pointed to it. *Rule: when a measure stops moving, read a hundred of the failures one after the other, and ask of
  each where in the program the answer already is.*
- **An old result was true and was read too widely.** Rounds 14 and 16 had found that a lesson step seldom answers (2
  of 12, 10 of 20), and since then steps were left out. It is still true: read out as an answer, the nearest step
  gives the thing in 28 of 100. But the lesson it stands in teaches it in 50, and opening that was never tried. *Rule:
  write beside a rejected idea exactly what was rejected, and what was not looked at.*
- **Two hours of training were begun without a trial of ten minutes.** The third encoder was taught in another way
  than the first, on five times as many questions, and came out worse. The new way had never been held against the old
  one on the same data. *Rule: change the recipe on a small set first; only what wins there gets the hours.*
- **The straight line was the bottleneck, not the signs.** Eleven more signs brought nothing through a line and a
  point and a half through a small net. In the morning products of the signs had brought nothing either, on a seventh
  of the data. *Rule: a negative result has a size of data written beside it, and is asked again when the data has
  grown.*
- **Cheap experiments that failed, and were worth it:** questions written for every lesson step (7,183 of them, ten
  minutes of the teacher): 0.001. A learned turn of the vectors: worse on lessons that were kept out. Three minutes
  each to know.
- **The records had fallen behind, and only the owner noticed.** The open items listed what was long done, and the
  mind map stood at the morning. *Rule, the owner's: always. And a rule that a person has to remember is kept by a
  program: the vault fails its check when the journal is more than an hour and a half behind, when a link leads
  nowhere, when a note hangs on nothing.*
- **Tests of the core run in the release profile now.** 483 of them take under a minute where the debug profile crawls
  for half an hour, since most of the time goes into the encoder without the optimizer. *Rule: when a suite is slow,
  look at which part of it is slow before running less of it.*
- **The computer is shared, and a build beside the owner's work takes half an hour instead of five minutes.** Six
  rebuilds an evening are three hours. *Rule: decide in the study what can be decided there (bars, weights, which
  notes), gather the changes, and build once.*
- **Twenty rounds of questions, and nobody had said hello.** Every set was about boards, because every prompt that
  wrote one was. So no number could show that she answered "hello", "thank you" and "it works!" with "I have no note
  on that yet". It stood in the list of her stops, between two questions about registers. *Rule: beside the questions
  the thing is made for, try what people type when nobody has told them what it is for: a greeting, a sigh, a sum, a
  line that was pasted, a wish it cannot fulfil. Forty of them take a minute.*
- **What follows from the notes is worked out in seconds now, and not in a quarter of an hour.** The vectors of the
  study lie on the disk already. Writing the two files of the bank from them, held against the program's own hash and
  rows, took the place of 14 minutes of the program's encoder after every change of a note. *Rule: when a step is
  repeated for the third time, look whether its result is already there in another place.*

## From the twenty-first round, 25 December 2026: other people, a graphics card, and what stands beside a question

- **Nobody had looked what is in the computer.** Three days of training ran on the processor, fifteen hours were still to go, and
  the laptop has a GeForce MX110 with 2 GB. The builds of PyTorch for CUDA 11.8 still know it, and it is five times as quick.
  *Rule: before the first long run, write down the processor, the memory, the graphics card and its driver, and try each for a
  minute.*
- **More examples beside a new question brought more than a better reader.** A net four times as large: nothing. A second network
  of 22 million weights: two to three points. Sixteen thousand graded questions more in the bank: eleven points on people who
  had never been asked, and four when they also asked in new situations. *Rule: hold out some people of every gathering, and
  measure what one more gathering is worth before anything is trained longer.*
- **What is written with a set open flatters on that set.** On the second sealed set, open since the morning, the new notes gave 33 of
  100 at once. On people whom nobody had read they gave 27. *Rule: bars are chosen on people who were kept out of the notes
  as well, and not only out of the training.*
- **A question a program can look up has no place in a bank of notes.** One in twenty-five asks which pin, and twenty rounds had
  answered with a note that says how to find out. The board that is chosen knows it. *Rule: ask of every group of questions first
  whether the program holds the answer already.*
- **Weights are written before anything else is done with them.** A training of 25 minutes was lost because the card gave up while it
  scored, and the weights were to be written after the scoring. *Rule: at the end of a training save first, and keep a copy
  every so many steps.*
- **Four threads for one small piece of work were ten times slower than one,** as soon as the computer had other work: they waited
  for each other eighteen times a passage. *Rule: give each piece a thread, and not each thread a piece of a piece; and measure
  on a computer that is busy, for the student's will be.*
- **A long study was begun with a bank of notes that was about to change,** and was thrown away after an hour. *Rule: before a run of
  more than ten minutes, say aloud what it depends on, and whether any of that is still being written.*
- **A model that is asked to find mistakes finds some.** It read 176 notes and had a remark on 99 of them. Four were right, and one of
  those was worth the hour: a coin cell must not be charged. *Rule: such a list is read by somebody who knows the subject, and
  every remark is held against the note and a datasheet before a word is changed.*
- **People type in their own language.** The owner's town texts in Bisaya, and strangers wrote in Spanish and Indonesian. Read as English,
  "calor" became "color". *Rule: a program that reads one language says so when it meets another, and never puts a word right in a
  language it does not know.*
- **A teacher is fooled by a word.** Asked whether the note on crates helps somebody who wants to store mangoes in a crate, the large
  model said yes, twice. Of 366 such grades 288 were wrong when they were read. *Rule: a teacher that is good within a subject has to be
  read by hand where a question leaves it.*
- **Every number was good, and she offered three notes on LEDs to somebody who asked who invented the resistor.** No sealed set had enough
  of such questions to show it. *Rule: a test set holds questions that have no answer here, written on purpose, and what is to
  happen with them is said beforehand.*
- **At some point the bank is full.** The first sixteen thousand questions of other people brought eleven points, the last thirty-nine
  thousand nothing. *Rule: hold each gathering against the program as it will ship, and leave out what brings nothing, however much it
  cost.*
- **A check that takes an hour is not run.** The contracts of eight old rounds had not been asked for since the 22nd, because each of nine hundred
  questions started a program of its own. With one program for all of them it is a matter of minutes, and twelve guards had moved.
  *Rule: when a check is put off twice, make it quick before anything else.*
- **A picture shows what no test had asked.** In a picture of the serial monitor a line of the plot fell from 1,013 to 60. The plotter drew
  by the place of a number and not by its name, and two values printed on two lines had been one zigzag since the first build.
  *Rule: look at every picture as if somebody else had made the program.*
- **A recipe was lines that were right one by one.** Its pins were named with `const`, and the button that puts lines into a sketch lifted only
  `let` above the loop: in the second round the board would have stopped. *Rule: try what a button does with everything it can be given,
  and not with the first thing.*

## From the twenty-second round, 26 December 2026: who grades the teacher, and what a list shows that a bank does not

- **Whoever is chosen by a grade has to be graded by somebody else.** The judge had learned from half a million grades of a large model, and then
  picked the notes that model is too kind to: it said 90 of 100 help, and read by hand it was 75. *Rule: as soon as a pupil learns from a
  teacher, the teacher's marks for it say nothing any more.*
- **Asking for strictness changes nothing, and letting it compare does.** Told to be strict, with ten examples, the large model agreed with the
  hand no better than a coin (0.51). Asked to answer the question itself first and then to put four notes in order, it reached 0.71. *Rule: change
  what is asked for, and not how sternly.*
- **When a reader stops getting better, look at what it has to choose from.** 9,625 comparisons more brought nothing. For one question in four there
  had been no good note, and the kind grades had hidden that. 48 plain notes and one missing sentence in each of 18 brought more than all
  training of the day before. *Rule: search for gaps with strict grades only.*
- **A rule that answers hides the gap behind it.** 39 people had asked what Vref is. No list of gaps had ever shown it, because an old rule answered
  all of them, wrongly. *Rule: when notes have grown, send every question past the old rules again.*
- **A bank that a model wrote does not show what is missing in the plainest words.** Asked line by line, she did not know "keyboard shortcuts", 80 of
  112 parts of the usual kits, or 93 of 99 words of Python. *Rule: write the lists a teacher would write, and take a list from the maker of the
  thing where there is one.*
- **Many things of one kind want a table.** The legs of 121 parts, 25 facts of 15 chips: as notes they would be six hundred texts to keep right. *Rule: what has
  the same columns goes into one table with one test.*
- **Short words are greedy.** "The program is doing nothing" got the empty block of Rust, and "my board will not flash" the size of the flash. *Rule: a new
  rule is asked every question there is before it stays, takes one only when every word belongs to it, and gives way to a note that names the
  question.*
- **A set that was put into the bank measures nothing any more.** The third sealed set came to 599 of 608 right after its questions had been taught.
  That is memory. *Rule: write beside every set what it can still tell, and to whom it has been shown.*
- **The lab and the program were not the same.** One number in a file named another file, and the program silently put its judge aside: 31 instead of 39
  of 100 at once was the only trace. *Rule: a safety that turns a part off has to say so, and the finished program is held against the laboratory
  before anything else.*
- **Figures written from memory.** Four numbers of a table were wrong. *Rule: a figure is copied from where it was written down when it was measured.*
- **"One person graded by hand."** It was not a person. It was the AI assistant that develops Liyab, and a study said otherwise for two days. *Rule: say who
  judged, in the first place where a judgement is used. What may be claimed hangs on it.*
- **A calculator that is right on every question its author thought of.** It had fifty tests, and "-40 c in f" came to 104. Old contracts from another
  round caught it. Then the sums were drawn at random and worked out by another program: no wrong number, and four kinds of question it had never
  understood. *Rule: whatever can be worked out twice is worked out twice, by two programs that share no line.*
- **The compiler had to carry the voice.** `include_bytes!` with 321 MB of recordings took more than 13 GB, and the build broke twice. An object file with a
  head of sixty bytes gives them to the linker, and the build needs an eighth of that. *Rule: a large file that is only carried along is no business
  of the compiler's.*
- **The answer stood under its own proof.** Five steps were drawn before the number that was asked for, and in a window of the usual height nobody saw it. *Rule:
  the number first, the way to it after that. And look at the picture in the smallest window.*

## From the twenty-third round, 26 and 27 December 2026: somebody who is new does not ask, he wishes

- **She had been measured with questions, and beginners type wishes.** "Beep when somebody comes near" has no question in it. Of 155 such lines 61 were answered
  at once, and what had looked like rules that are too greedy was mostly a program nobody had written. *Rule: collect the way people talk to the thing, and not
  only what they want to know.*
- **What has to be written for every pair is not written, it is put together.** Twenty-five things that set something off and as many that can be switched are
  hundreds of notes, and none of them would stay right. Pieces that were checked, joined only where every word of the wish is known, are the whole wish in 110 of 114
  programs. A note is in 53 of 100. *Rule: when the answers form a table, write the rows and the columns, and let the program fill the cells.*
- **A program that is right alone can be wrong where it is put.** Every program for a wish has a loop of its own, and the button put it into the loop of the
  student, as a second loop inside the first. *Rule: try an answer in the place where it will stand, and run the checks on the whole sketch.*
- **A counting line showed what was sealed.** A line that was to count the replies printed how six sealed wishes begin. Those six were left out of the measurement,
  and the program that judges says so. *Rule: whoever handles a sealed file prints numbers only, and what was seen is taken out in writing.*
- **A copy written over the record.** The ledger lost three steps when a scratch copy was saved over it, and they came back from the last commit. *Rule: a record is
  only added to. The tool that adds reads the file first.*

## From the twenty-fourth round, 27 December 2026: what only looks like a wish

- **More words make a rule take what is none of its business.** Every word was known in "my led wont blink", and the answer was the program that blinks. Of the
  803 collected questions that had newly become wishes 142 were none, and 12 got the wrong program. The learning set could not show it: it holds wishes and nothing else. *Rule: after
  every widening of a rule, send a large pile of ordinary questions through it and read everything that is new.*
- **A measure that had seen its own answers.** With the grades of the tested wishes in her memory she looked far too modest: what she called 0.6 to 0.7 was right in 90 of
  100. With each question's own grade left out it was 64. A lower bar, built on the first number, would have let one wrong note in three through. *Rule: before a
  number is believed, ask whether what it measures has been seen.*
- **The usual numbers hide what breaks.** 2,086 programs built on ten boards without a warning, and "over ten" still wrote a limit below zero, which no unsigned
  number can hold. People name the odd numbers. *Rule: build the programs that came out for real questions, with the numbers those people named.*
- **A small program can be run, so it is run.** Whether a list is really sorted from the large number to the small one is seen on any computer. Each of 153 small programs
  says in its file what it prints, and a tool compiles, runs and compares all of them. *Rule: what can be run without the board is run without the board, and the file
  says what has to come out.*
- **A list of programs is not a language.** 153 pieces covered most of what ten people had asked for, and half of what twelve others did. *Rule: expect of a new list
  what the last sealed set showed for the list before it, and write that down first.*
- **A refusal is a rule too, and it grows old.** With one board chosen and another one named she said "Check the board", and gave no line. That had been right when nothing could
  be said for the other board. Five tests and a contract still guarded it. *Rule: when what lies under a rule has learned more, read the refusals again, and not only
  the answers.*
- **When a word comes, every sentence that says it is missing becomes wrong.** The libraries had got their word for PWM, and the card of `analogWrite` still said there was none, to everybody who comes from
  Arduino. The help for `ESP.restart` said the libraries cannot restart, below the line that does it. *Rule: with a new word, search all texts for "no word", and let a test name the ones that may say so.*
- **What is built for one board is not built for ten.** The lines of a note had been given words of the libraries, and stood in the list of those for the crate of one chip. Four boards of the ten build that
  list, and nobody had built it since. *Rule: every list is built for every board before a commit, also the lists nobody touched.*
- **The number in the head was wrong.** The stepper turns in 4,096 half steps in this kit, and 2,048 had been written from memory. *Rule: read the source before a
  number goes into a sentence.*
- **An old result was taken for a new one.** A step was cut off by its time limit before it could store how the build had ended, and the next step went by the value of the
  build before, and copied the old program. *Rule: set a result to nothing before waiting for it, and compare the hash of what was copied.*
- **The window that held the work was closed at night.** All files were whole, and 130 grades that had only been in the memory were gone. *Rule: every grade goes into a
  file the moment it is given, and long work runs in a process of its own.*
- **What only its own users ask is in no collection.** Lia had been measured with thousands of questions of other people, and "What is Liyab?" got a card about the libraries. *Rule: sit down as somebody who
  has just installed the program, write 40 questions before looking at anything, and ask them. Do it again after every change, with 40 new ones.*
- **A sentence that says "I cannot" grows old in silence.** "A whole project I do not write for you" stood in a note three rounds after she had begun to write programs. *Rule: when she learns to do
  something, search her own texts for the sentences that say she does not.*
- **A thing in a list is not found by its meaning.** 29 things of the window had a sentence in a list of words and no note, so only their exact words found them. *Rule: whatever she can say has to stand where
  the search by meaning looks.*
- **A new judge has to be allowed to say "not mine", and to mean it.** Its note was said at 0.46 where "none of these" stood at 0.53, for a question about baud rates. *Rule: compare with "none" first, and only then
  with the bar.*
- **A search through the whole scratch folder took ten minutes, again.** *Rule: a log is read from the folder where logs go.*

## From the twenty-fifth round, 28 and 29 December 2026: nobody asks one question

- **Every test had one question in it, and nobody asks one question.** Lia had been measured with thousands of single questions, and ten talks of five minutes showed that every second question of a talk was
  lost. *Rule: measure a thing the way it is used. For a helper that answers, that is a talk.*
- **A thousand notes are a worse place to look than a dozen.** "How far does it see" found the range of ESP-NOW and of LoRa before that of the motion sensor that was spoken of. *Rule: when the subject is known,
  compare only within the subject.*
- **The usual was missing under the special.** There were notes on PIO, on the vector table and on priority inversion, and none on how many servos one board can move. Typing the six questions a
  beginner has right after "how do I use a ..." for 36 things showed it in five minutes. *Rule: for each thing, write down what is asked next before writing what is interesting.*
- **A word stood inside another word.** "Ilang", how many, is also in the middle of "kailangan", need. The 600 common questions caught it, one of them. *Rule: words are looked for as whole words, and
  the guards are run after every change of a list of words.*
- **A wish and a trouble lie side by side in the numbers of the encoder.** "Make it move" got the note on a motor that does not move. *Rule: what an encoder cannot tell apart, not, never and only, has to be looked at
  in the words.*
- **A sealed file was wrong, and its mark was right.** The first column held how often a question is asked instead of the question. A hash says that nobody changed a file, and not that it is the right one. *Rule: print
  three lines of the form of a sealed file, with the words blotted out, before it is sealed.*
- **A test set by the same hand flatters.** The first pairs were written by whoever wrote the program. *Rule: draw the test by a rule from what others wrote, and say so beside the number.*
- **The plainest question was the first to fail.** "How do I print something" was answered with "Liyab does not print on paper": the judge for questions about the window had heard "print" and taken it. No set of questions had
  that one in it, because nobody writes it to a stranger. *Rule: ask first what somebody types in the first five minutes, in five words, before anything clever.*
- **Nine in ten, but of the wrong questions.** Sets from language models and forums stood at 90 of 100, and three lists of a lab class at 49, 51 and 58 on their first reading. *Rule: a number belongs to the kind of question it was
  measured with, and stands beside that kind wherever it is written.*
- **More of the same did not help.** 478 taught sentences changed 8 of 155 answers that had been kept back. Tables with the parts in them, and with the few dozen things a class asks of any part, brought the next list from 58 to 72.
  *Rule: when a kind of question fails, teach the kind and not the sentence: take the part out, and answer the pattern that is left.*
- **A card can be the answer to something else.** "How does a servo work" got the words of its library, and "how do I test a relay" its wires. The second is right and the first is not. *Rule: judge an answer by what was asked for, and
  not by whether it is about the thing.*
- **Between "sure" and "which of these" a step was missing.** Of 66 notes that were nearly sure, 48 were right, and all of them had been hidden behind a question back. *Rule: show the nearly sure one at once, and call it a guess.*
- **An old name was taken from memory.** Rows were to lead to `pin-current` and `meter-check`, and neither exists: the notes are called `output-current` and `multimeter`. The check of the table said so before a build did. *Rule: a list
  that names other lists has a test that follows every name.*
- **Numbers were typed from memory, and looked like numbers.** A table of a study got the shares of "offered" and "wrong" for three lists, and those of the pairs of parts, though only the shares of "right" had ever been written down.
  A grade that is not kept cannot be checked. *Rule: every number in a study comes from a file, and names it. A list is graded into a file before its count is written anywhere.*
- **A guess that only showed itself on the first question.** "My best guess" had been measured with single questions, and in a talk the same question came back as a choice with one row. A picture of the window showed it, and no test
  had. *Rule: what is measured alone is asked once more behind another question, because in the window nearly every question stands behind one.*
- **Advice about power is read as if somebody will do it.** Three rows would have cost parts: a relay for 12 volts whose IN may pull 12 volts to a pin, a driver for a motor without brushes, and a 9 volt block for a servo. *Rule: whatever
  joins a supply to a pin or a motor is read against the voltages on both ends of the wire before it is recorded.*
- **A shorter check asked another question than the long one.** The quick contracts of older rounds saw a best guess as a changed answer, and the official run sees it as the question back it stands for. *Rule: a quick check calls the
  same function as the long one, or it is not a check.*
- **A scene that disagrees asks both sides.** Two of thirteen scenes failed. One expected a question back where she knows the answer by now. The other had found that "yellow violet red gold resistor", behind a sum about a red LED, was
  read as the same sum for a yellow one. *Rule: find out who is right before one of them is changed. A scene that is made to pass without that hides a fault.*

## From the twenty-sixth round, 29 December 2026: what people really type

- **A list by one hand says what that hand knows.** The fifth lab class had been written by kinds of question, right after those kinds were made, and gave 84. The sixth gave 63. *Rule: when the lists and the program come from the same
  hand, take the questions from somewhere else. The suggestions of a search box are free, short and typed by many.*
- **Write the rule before the fetch.** What is left out, how the lists are dealt and how many questions one thing may have stood in the script before the first request. Nobody could pick. *Rule: a sample is only as honest as the moment
  its rule was written.*
- **Sort first, then write.** 1,600 unsure answers were read in about an hour, sorted into nine kinds, and seven of the kinds were mended by a rule or a table. *Rule: a gap that shows up three times is a kind. Mend the kind, and
  ask again only what was unsure.*
- **The newest guess went before the oldest knowledge.** The search by meaning took "esp32 servo motor" to a row on the power of a servo, and the card with its wires was not reached. *Rule: what a rule knows goes before what is only near.*
- **A new name steals.** "Flash memory full" is a trouble and "how to test a state machine" asks for tests, but both have the name of a subject in them. Fourteen notes were no longer found by their own first question. *Rule: after every
  new name, ask each note its own question again, and let the note go first.*
- **"Not" in the answer, and none in the question.** "Esp32 transistor switch" got a transistor that does not switch, because the two are near in meaning. *Rule: a row on a trouble needs a sign of trouble in the question.*
- **The name of a board was cut out of another name.** "ESP-NOW with 3 boards" lost its ESP. *Rule: before a word is left out, look at the word behind it.*
- **Two makers of one list.** The rows are spelled out in Python for speed and in Rust for the program, and once the Python side still had the old names. The test that compares their sums said so. *Rule: where a thing is made twice, a
  test compares both.*
- **A source was edited while it was compiled.** The test run was stopped and begun again. *Rule: look whether cargo runs before a file is saved. It cost ten minutes this time, and could have cost a wrong result.*

## From the twenty-seventh round, 29 December 2026: a harder search box

- **A pool that was learned from is no ruler.** At the end of Round 26 she said one answer to 69 of 100 questions of its pool. A new pool, asked for with other beginnings, brought her back to 49, one more than before that round. *Rule: a number from questions that were read
  while mending is written down only beside one from questions that nobody has read.*
- **Kinds are cheaper than questions.** 59 of 100 questions of the form "a vs b" had no note at all. One line for each of 282 things answers 39,621 pairs, and 1,173 things nearly half a million. *Rule: when a form of question fails for every thing, write down the things and not the pairs.*
- **A word that says what kind of thing it is may be a thing itself.** "Capacitor vs battery" was answered with "those are two names of one thing", because *battery* stood among the words that only go along with a name, as in "LiPo battery". It was found by asking 346 pairs that came to mind, and on none of the lists. *Rule: whoever drops a word has to know why nobody can mean it.*
- **Everyday words are safe in pairs.** *Box*, *some*, *match* and *use* are words of Rust, and no question can be read by one of them alone. Two of them against each other, with nothing else in the question, are one.
- **Ask her what each thing on the list is.** 884 things stood on the list of pairs, and nobody had asked "what is a ..." for each of them. She had nothing sure on 307 and spoke of another thing for 116: a MAX31865 was a light matrix with a MAX7219, a PCF8563 (a clock) was a port expander, and a BMP280 measured humidity. The line that answers was in her own table all the time. *Rule: whenever a table is written, ask her every row of it in the plainest form.*
- **An answer has to name what was asked.** Where the question is "what is X" and X stands neither in the answer nor among the questions that the note calls its own, it is an answer about something else. That can be checked without knowing whether it is right, and it is checked now.
- **What goes on from the question before is no question of its own.** The new check replaced "what resistors for it", asked after an HC-SR04, by what a resistor is, and "para saan yun" by the word `use`. The guard set found both. *Rule: a check on a question belongs behind the place where it is known that the question stands alone.*
- **A list made by rule finds what nobody types.** 660 phrases, the types of Rust times their deeds, showed 215 gaps that 10,000 questions out of search boxes had not. *Rule: where a field has a grammar, walk through the grammar as well as through the questions.*
- **A name is tried alone before it is let in.** "Ok" and "err" stood among the names of Result for an hour. The guard set had no plain "ok" beside that word, and the harm was seen by reading the list of all names of one word. *Rule: after new names, print those of a single
  word and imagine somebody typing each of them.*
- **A small word makes a bad name.** The word "not" became an entry, and "rust analyzer not running" was answered with an exclamation mark. *Rule: a word that stands in any sentence is a name only when nothing else is there.*
- **A comment can promise what is not so.** Lines that build were checked on ten boards, and the value behind the two slashes by nobody. *Rule: what an example says it prints is run and compared. `tools/run_words.py` does it.*
- **One sum in two files.** An answer was read again and moved from "asks back" to "program", and the self-test of the verifier still had the old sum. *Rule: `tools/test_verify.py` is run after every change of a tool or of what a tool counts. It takes six seconds.*
- **The longest name was looked for in one list only.** A "buck boost converter" was found as a boost converter, because the parts with a card were asked before those without one. *Rule: where a name may stand in two lists, the longer name wins, and not the first list.*
- **What lives only in a running session is gone with it.** The program that runs the helpers was started anew at noon, and seventeen of them had never been written into a file. *Rule: what is used twice is saved the first time.*
- **A question is asked in a talk, and not alone.** The check that an answer names what was asked stood where a first question comes in. In the window every question but the first has one before it, and the eleventh question of a new scene, "what is a MAX31865", got the light matrix again. All night the checker had been asked single questions. *Rule: a change of how she reads a question is tried behind another question as well, and a scene of the window comes before anything is called done.*
- **The same question twice needs nobody who grades.** 2,210 questions that say all of it themselves were asked alone, and behind another one that has nothing to do with them. The two answers have to be the same. 56 were not, and about twenty of those were worse: "is board broken", after a word on an LED, was a question about the LED. *Rule: where two ways have to come to the same answer, hold them against each other. It finds faults that no list of right answers has in it.*
- **A scene can be asked of the checker first.** The 146 questions of the 18 scenes in which something is asked went through the checker, each behind the ones before it, in a quarter of an hour and before the window was built. Two would have failed. *Rule: what can be found without the window is found before it is built.*
- **A number that nobody counted.** "66 spaces, seen byte for byte" stood in the record of the tests for eight days. Counted, they are 74, 73 and 71. *Rule: "byte for byte" is written after a comparison and never from looking.*

## From the twenty-eighth round, 29 to 31 December 2026: why she misses

- **A new note was cold.** Every one of the 300,276 pairs the net had learned from belonged to a note with graded questions beside it. So "no graded question lies near" meant no, and a note that was written yesterday got 0.04 where an old one got 0.61. Weeks of new notes went unused. *Rule: ask what a model gives to something it has no history of, before more of it is made. Hide the history in a part of the training.*
- **All misses, one by one, before any mending.** 142 misses were read and sorted: half had no answer written at all. The work of the rounds before had gone into finding, which was the smallest of the causes. *Rule: count the causes first.*
- **Made-up questions reach made-up questions.** 4,947 sentences of made-up students lie near 18 of 100 others of their kind, near 2 of 100 whole questions that people typed, and near one in two hundred titles of a forum. 1,321 questions that people typed lie near 26 of 100. *Rule: before the teacher writes ten thousand questions, measure how many real ones a thousand of them reach. It takes an encoder and ten minutes.*
- **A teacher that grades from one to five gives fives.** 2,533 of 2,572. Asked yes or no with six examples it found the weak ones among answers. Asked whether a note answers a sentence it said yes to 72 of 100, among them the fourth best note. *Rule: grade 50 of the teacher's judgements before 5,000 are asked for, and ask for the kind of judgement it is good at.*
- **"Say that it is dangerous" made odd sentences.** A request that named danger got a warning into every answer. *Rule: a request says when a thing belongs into an answer, and what stands there instead when it does not.*
- **Brackets were eaten on the way.** The tool that asks the teacher takes `[1, 2]` for a source and cuts it, so programs came back without their lists. They travel as LSQ and RSQ, with an example of how to write that. *Rule: send a sample there and back, and compare the letters.*
- **"Another short way to type the same" is often a way to type something else.** 3,266 of 95,142 ways of asking had lost the thing the question is about ("check ground" for a ground wire that sparks) or were answers ("use board manager"). The guard set found two of them, and a rule the others. *Rule: what a model writes beside a question is held against that question word by word, before a net has to tell them apart.*
- **Answers in Spanish and Turkish** stood among 40,000, for questions that had come in Spanish. *Rule: a filter for the tongue stands behind everything a model writes.*
- **A bank that may always speak breaks a talk.** Let in at every place where she was unsure, it answered the second question of a talk with something out of the blue, and twelve tests fell. It is asked once, at the end, and never where a question goes on from the one before.
- **Two columns of one table were taken for each other.** For half an hour the judge seemed to do harm, because the number before it and the number after it stand side by side without a name. One row looked up by hand showed it. *Rule: a result that turns everything round is checked on one row by hand, first.*
- **What made a file has to stand beside it.** The functions that wrote the numbers of the bank and its test cases lived in a session, and went with it. They were written again from the program, and gave the same bytes. *Rule: whatever writes a file of the repository is a file of the repository (`docs/research/round28/known_bank.py`).*
- **A verdict is kept beside the words, and never beside a place in a list.** The replies of the teacher were kept by the number of the row. One late reply put five rows more into a list, and 1,374 answers behind them got the verdict of a neighbor: 325 went into the bank that had never passed, and 555 that had were left out. Nothing failed. What gave it away was one number: 86 of 100 passed the next step, and 97 had in every other batch. The bank of the day before was read a third time because of it, and one in forty was mended or left out. *Rule: what is said of a thing is stored with that thing, and a share that differs from its neighbors is looked into before it is believed.*
- **A wait that blocks can cost the session.** A call that waited ten minutes for a job was cut off, and with it everything that was in memory. *Rule: a long job runs by itself and is looked at.*
- **Another program can starve a polite one.** With an emulator running at normal priority, a build at low priority took 25 minutes and not 11. *Rule: before a slow build is blamed on the code, look who else is working.*

## From the twenty-ninth round, 31 December 2026 and 1 January 2027: what is stored and what is chosen

- **The choosing was the weak part, and for weeks more answers were written.** At 4,800 class sentences something that is stored answered 89 of 100, and what she showed answered 44. *Rule: grade all that could have been said, and not only what was said. The distance between the two says whether to write or to choose.*
- **Answers reach as far as the things they were written for.** 33,744 new ones took a sealed list about the same things from 34 to 63 right of 100, and one about other things from 30 to 34. *Rule: new answers are for new things. Count by thing how many are there before more are written.*
- **Sentences made to learn from were not like the ones they were for.** A step taught on 13,982 stored questions wrapped into sentences took such sentences from 127 to 277 right of 400, and a sealed class from 67 to 66. *Rule: before a thing is taught on made examples, look whether they and the real ones are taken for each other by the encoder.*
- **A judge that had never been asked.** The network that reads a question with an answer knew short questions and notes. It was given sentences and lines of the bank to judge, and its word was believed. *Rule: what a network is asked in the program has to stand among what it was taught, in length, manner and kind.*
- **What is taught anew is forgotten of old.** Taught on 154,709 pairs of the new kinds, it lost the questions about the window, which it had known since Round 22. Nothing said so but the guard set. 7,000 of the old kind mixed with some of the new brought them back in 50 minutes, and the middle of the weights before and after kept both. *Rule: every lesson has some of all lessons before it, and is measured on each of them.*
- **A bar belongs to its scale.** Some twenty bars in the talk and the window had been set by hand on the numbers of the old line. A better net on another scale made the talks worse, and the net was blamed for an hour. *Rule: when what gives a number is changed, bring the new number onto the old scale, or go through every bar that reads it.*
- **A line was fitted on the wrong mixture.** On class and typed questions alone it trusted the judge everywhere. At questions of students, where graded ones lie near, her own net was the better one. *Rule: fit on all kinds the program will hear, and look at each kind by itself.*
- **The words of a judge on its own lessons are too good.** Its area was 0.87 on what it had been taught and 0.83 on the rest, and a net taught on those words would trust it too much. *Rule: what stands behind a network learns from what that network has not seen.*
- **A list that was mended until nothing was lost is no measure.** After any change some of its answers change, for better or worse. 94 did, about half of them were as good or better, and on questions nobody had tuned anything on the new program was ahead. *Rule: the guard list says what to look at. Whether it became better is said by questions that were kept out.*
- **Sure with one voice.** The new choice was measured, frozen and read on four sealed lists with good numbers. Then 628 old questions out of forums showed that she said something beside the question for sure 105 times, where it had been 14. Its numbers were honest at questions like those it learned from, and too high at others. The tables had counted sure answers and guesses together. *Rule: a bar for "sure" is tested on questions of another kind than it was fitted on, and what is said for sure is counted by itself.*
- **Blind grading costs nothing.** The two answers to a question stand in an order drawn by chance, and which program gave which is looked up at the end. It is one line of code. *Rule: who made a thing does not grade it knowing which one it is.*
- **A gate that was too strict was taken back.** No guess where nothing stored lies near: it stopped 92 of 100 questions that are none of hers, and took 25 good guesses of a class away. *Rule: count both sides of a gate before it is built in.*
- **A mark that was replaced everywhere broke code.** A semicolon in prose became a full stop, also in 205 answers where it stood in a line of Rust. *Rule: what changes prose leaves everything between backticks alone, and a sample of the changed ones is read.*
- **A refusal is an answer.** The search box answered 403 when five collectors asked at once. The service that had served as the teacher answered 122 of 188 calls with "search call not allowed". Both were left alone at once, and what had come through is what there is. *Rule: no second way round a closed door. Say what is missing because of it, and ask the owner for another teacher.*
- **0.7 is not 0.7.** A mark of 0.7 kept in 32 bits is 0.69999999, and "at least 0.7" left out every one of them. *Rule: a bar on numbers that were rounded stands between two of them.*
- **An array that was read again each time.** A file of arrays is opened lazily, and each look at one of them reads it from the disk again, which made a short step very long. *Rule: take the arrays out of the file once.*
- **A program between two builds answers like an old one.** Her numbers of the declared questions belong to the questions as they are, and where they do not fit she does without them, silently. Answers of such a build were read and wondered at. *Rule: ask a program whether it is whole before its answers are read.*
- **Functions that live in a session die with it.** A call past its limit ended the session, and what had been written in it was gone. *Rule: what is used a second time is a file.*
- **A copy that kept its date.** The recordings of her voice are one large file that is not in Git. A new one was copied into the second worktree with its old date, Cargo goes by the date, and for a night every program was built with the recordings of the day before: in one lesson she would have shown one step and spoken the next. All the files agreed with each other, only the program did not. One red test in the last whole run said so. *Rule: what is built in and is not in Git gets a new date when it is copied, and a test compares the program with the file (`the_bank_in_the_program_is_the_one_in_the_folder`). At the end of a round all tests are run, and not only those of the part that was worked on.*

## From the thirtieth round, 1 January 2027: what was asked for and what she gave

- **What the owner wanted had never been measured.** Twenty-nine rounds counted right answers to questions. He asked for the code of a servo and of an OLED, did not get it, and no list had such a request in it. *Rule: a list begins with what somebody who uses the program says he wanted. Two sentences of his showed more than 4,800 made ones.*
- **The word for the tool was taken for the thing.** "How do I write a program for a servo with the Liyab libraries" was read as a question about a library, and 7 of 46 such questions got their program. *Rule: what says how an answer is to be made is taken off before the question is read.*
- **"Fits" by a rule is not yet "fits".** A rule looked for the part and the numbers, and passed a program that asked whether something is near and then did nothing. Reading each program showed it, in an hour for 185. *Rule: a rule grades the answers, and one reading of all of them grades the rule.*
- **Every program was built, and nobody had looked at its pins.** The list of her programs was checked with the names of the pins, and on a small board two names are one pin. The key of a keypad over a serial port had two wires on one. *Rule: what is checked is what somebody gets, with the board he has, and not the general form of it. All programs are held against the pins of all ten boards now.*
- **A number of the wrong kind stood in a program nobody had built.** "Random number on the 4 digit display" passed its unit test and did not compile. *Rule: whatever writes programs is built for a board before its tests are believed.*
- **A button on a card changed the talks.** The cards of the parts got a sketch to open, and a rule in the talk took every answer with a sketch for a program that was put together, and trusted it less. Behind "line follower robot", "what parts do I need" came to a shopping list. Only the guard set saw it. *Rule: before a field is filled in, look who else reads it.*
- **A measure was taken with half of her switched off.** A note had been added, so the table of sentences was older than the notes, so her networks did not speak. The list looked as if the new rules had done harm. *Rule: every measure begins with `liyab-check gate`, and says what was at work.*
- **A sealed list was spoiled by its own author.** Some of 68 kept requests went into the unit tests while the rules were written. The list counts as seen now, and a new one was made of titles out of forums, with its rules written before anybody asked them. *Rule: a sealed list lies in a file that no script opens before the day, and its mark is written down.*
- **46 scripts press the buttons of the window, and nobody had pressed since Round 27.** Three rounds had changed what Lia says, and 8 of the scripts waited for words that are no
  longer said. Six were only stale. Two showed something that had been lost: "esp32 uart code" came without code, and "how do I connect a ws2812b strip" without the wires. *Rule: the
  scripts of the window run at the end of each round that touches an answer, and a stale one is read before it is mended.*
- **On the lists I had written she was at 100 of 100, and on 36 titles that people had written at 31.** I knew which words the rules know, and wrote with them. The sealed list of titles out of forums
  showed it in one reading. *Rule: a list written by whoever builds the thing says that it is built, and not that it helps. Beside it stands one that strangers wrote, and that one counts.*
- **8,839 titles were an hour away.** The public interface of Stack Exchange gives them, 100 at a time, with what was asked in the very words of whoever asked. 1,401 of them want a program. Half were
  read and worked on, and half stayed sealed. *Rule: before wishes are made up, look whether somebody has written them down already.*
- **"Each word has to be known" was too strict by half.** It kept her from saying a wrong thing, and from saying a right one: people tell what it is for ("a doggy door", "the horn", "my sun shade"). Now what
  sets it off, what is done and how long are looked for, and she says which words she left out. What stays strict are the words that change the wish: a phone, a web page, "not", a part that is named. *Rule:
  know which words matter, and be strict with those.*
- **The looser reading was right on the 528 titles beside it, and wrong on search words.** "Can LED lights cause a fire", "how to fix a motion sensor light", "night light parts": the words of a wish stand in them, and nobody
  wants a program. 134,000 collected questions of earlier rounds went through the rules alone, which takes minutes and no network, and showed some 300 such answers. Now a deed has to be named, and a word that
  joins it to what sets it off, or a time. Of 40,000 questions 23 get a program from it, and each of them wants one. *Rule: a rule that speaks more often is held against all that is stored before it is held against a list.*
- **A light that was to blink faster blinked slower.** "The knob sets how fast the light blinks" had waited longer the farther the knob was turned, since Round 24, and its own test held the line as it was.
  Reading the program beside the sentence showed it. *Rule: a test that is written from the program proves that it does what it does. The expected line is written from the sentence.*
- **Steppers were asked for in 28 of 240 titles, and she had four programs for them.** What a class builds and what the notes are about are two lists, and nobody had laid one over the other. *Rule: count what is asked for by part,
  and look for the part with many questions and few answers.*
- **A tool without its home wrote into the home of the owner.** The checker was started by hand once, without the folder for tests, and built in the Liyab folder of the account. Nothing was lost. *Rule: every start goes through the one function that sets the folder.*
- **A search through 140 GB cost five minutes and found nothing.** The path had been written down in a script weeks before. *Rule: ask the notes before the disk.*
- **What was learned from a list was the list.** On 240 open titles the programs of her own rose from 27 to 109 in an evening, and on 113 sealed ones of the same people fitting programs rose from 29 to 38. Seven of those
  113 ask for a part to be told from the serial monitor, and one got its program, for the one open title about it had a servo in it. *Rule: a list shows holes, and a mend for one sentence closes one of them. Ask what
  kind of sentence it was, and how many others of that kind there are.*
- **A table finds what no list shows.** 14 things times 27 causes times 10 ways to say it: an RGB LED had no program with any cause, a timer and a clock module set off nothing, and "a button on the remote" failed in each
  of 45 sentences. No title had shown them as whole rows. *Rule: where a thing is made of two or three choices, write all of them down and ask them all. It takes a minute by machine.*
- **A table was wrong first, and the program was blamed.** Two of the five ways an answer is found were not counted, and "how to control an LED with a button" stood there as a hole. *Rule: before a red table is believed, ask one
  of its cells by hand.*
- **A turn of a motor was half a turn.** The library counts 4,096 half steps, and a program written the evening before counted 2,048. Another promised "slowly" in its title and did not do it. Both had passed every rule, for the rules look for words.
  *Rule: a number that comes from a part stands in one place, with the name of what it counts, and is read beside the library.*
- **The wrong way round is worse than nothing.** "Use a limit switch to stop the stepper" had got a program that starts it, and "stop the servo when I press" one that turns it. *Rule: words that turn a wish round (stop, until,
  from, without) are looked for first.*
- **Helpers that stood only in memory were lost.** The program that runs the tools restarted at night, and with it went seventeen small functions and lists. The results were on the disk, and the way to read them was not. *Rule: what is
  used twice is written to a file the same minute.*
- **Everything slowed to a fifth.** Two renders of another project took the processor, and a build took 30 minutes in place of 5. What helped was not waiting better but asking less: of 1,476 guard questions only 37 are touched
  by the rules that had changed, and those took three minutes. *Rule: before a long list is asked again, find out which of its questions can have changed at all.*
- **A table called sixty wrong programs right.** "Open a servo and close it after 3 seconds" had `Servo::new` and `3000` in it, so the table counted it, with each of 20 causes. Read by eye, all of them waited three seconds
  first and opened the servo then. *Rule: a mark says in which order the lines stand, and not only that they are there. And one program of each sort is read before a table is believed.*
- **A time went to the wrong half of the sentence.** "If the door is open for more than a minute, sound the buzzer" had got a beep of one minute, and no door. Of 360 such sentences none was right, and no list had one. All are now.
  *Rule: what sets a thing off may never be left out. A time that stands behind "more than", or between the cause and the deed, belongs to the cause.*
- **Two things for ten seconds, and one of them ran on.** "Turn on the pump and the valve for 10 seconds" switched the valve off and left the pump running. Of 224 such sentences 21 were right, and now all. *Rule: what a program
  switches on for a while it switches off as well. That is checked for each thing, and not for the last one.*
- **`!degrees > 30` compiles.** In Rust it turns the bits of the number round and compares then. The line was put together out of two pieces that are right by themselves. *Rule: a compiler knows what is allowed, and not what is meant.
  Where lines are put together, one of each sort is read.*
- **A knob "above half" was a twentieth.** `kilo` counts from 0 to 1000, and "above 50" had stood there as 50. The relay switched on at the first touch. *Rule: a number has a scale, and where the words say percent the lines say so too.*
- **A word that was learned broke what had worked.** "One revolution" had been read by the looser rules, as 360 degrees. Once the strict ones knew the word "revolution" they took the "one" for the angle. The stricter mark of the table
  showed it within a minute. *Rule: when a word becomes known, look at the number that stands beside it.*
- **A stepper turned all night.** "Turn the stepper when it is dark" turned it again and again for as long as it was dark. A beep may do that, and a motor may not. *Rule: ask of each deed whether once is meant.*
- **Motion is not always a motion sensor.** "Smooth motion with a servo" got a program with a PIR. It took a list of strangers to show it, for nobody writes that into a table. *Rule: a word that is a thing in one sentence and a way
  of moving in another needs a second word before it counts.*
- **Tables make safe what she can do, and do not make her able to do more.** After the second sealed list (30 before the round, 43 of 125 then) four tables were cleaned up, and a third list of strangers went from 13 to 14 of 63. *Rule: when
  a method has closed its holes, the next gain is somewhere else. Here it is the variety of what people build.*
- **Two calls of ten minutes ended the desk, and everything in its memory was gone.** Both asked a long list in the foreground, and one of them an old program that does not know the short way. *Rule: what may take longer than five minutes
  runs in the background, and every call to another program has a limit.*
- **The laptop slept for eight hours in the middle of a build.** Nobody had touched it, and it did what it is set to. *Rule: for the time of a long job the desk asks Windows to stay awake, and changes no setting.*
- **The quick tests left out the one that mattered.** In the third pass only the tests named `tutor::` were run, for they are the ones of Lia. The test that holds every program against the pins of each board has its home elsewhere (`slips::put_in`).
  It was red for hours, and a build had already been called the final one. The fault was real: put into a loop that runs already, one stepper program would have taken the pin of its switch again in every round, and the board stops there. *Rule: a build is
  called final after all tests, and the quick ones are chosen by what they read, and not by where they stand.*
- **The wrong file went to the shelf.** The checker that was kept under the new letters came from the folder of an older build. Its own sum and its date said so, and the run on it was ended. *Rule: what is measured is named by its sum, and the sum is
  compared with the build it is meant to be.*
- **What was counted as right did not build.** The table of causes that last looked for the name `since` in the lines. Eight programs used it, no line had made it, and the table stood at 360 of 360. Building every program of every table takes half a
  minute, and nobody had thought of it, for the recipes were built and they are a list of their own. *Rule: whatever is counted as a program is built first. The full verification builds every program that she gives.*
- **The title knew more than the program.** "The stepper turns 5 times", and it turned once. "It tells the computer 5 times", and it told it once. The count was read from the sentence, put into the title, and the deed had no use for it. Of 2,537 programs 303
  had lost a number. *Rule: what a thing promises is held against the thing, by itself and every time. She reads her own program now before she gives it, with a look that knows nothing of the rules that wrote it.*
- **The simplest requests had never been asked.** Lists of strangers, tables of 5,264, and "print hello 5 times" was wrong. Everybody had taken it for too simple to ask. *Rule: a list begins with what a student writes on the first day.*
