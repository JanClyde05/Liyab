# How Liyab is designed, and why

Every rule here has a source and a place in the code where it is kept. The sources are the
studies and the editors named in `docs/RESEARCH.md`, section 9, what the owner said he wants,
and what pictures of the window showed. Rules 21 to 24 came from looking at pictures. Rules 25
to 32 came from the owner on 12 and 13 December 2026. A rule that is not kept in full says so.

## What the owner asked for

In his words, from his messages of 12 and 13 December 2026.

About the whole:

- "lets develop a way similar or better than Arduino IDE made it. with the same layout, but
  better UI."
- "manual cargo building something for microcontrollers are super difficult"
- "our own character AI inside just like Rami and Kisla"
- "we aim for all levels of programming capabilities here. from 0 to mastery."
- "dont reference Thonny for python, that one was really hard for beginners."

About the look and the teacher, after he saw the first window:

- "we need a cute character that will be loved by many."
- "we need more icons, graphics, animations, idle animations, AI interactions and more."
- "can we give the verification and upload buttons some animation?"
- "these animations are dynamic and a lot of them should exist. so we dont get a loop if the
  same animation over and over again."
- "we need those AI voiced lessons there too."
- "dont forget that cool Intro Animation there. also I noticed that there was no debugger tool,
  where we can see the operation of our code, where it jumps, what does it do, etc."
- "as there are a lot of text, we need more AI explanation in voice, Icons, graphics,
  animations."
- "if we need those long explanations, we can just cut them into sections so it wont over
  populate the whole screen and distract the users."
- "you got the great color scheme here, we just need to improve it."

About the opening, the mark and Lia, when he saw them:

- "I am expecting a programming based intro here. and why did you took RAMS' logo straight to
  Liyab."
- "specially JIECEP CSU was credited, Jan Clyde T. Talosig should be the one there."
- "please do not use straight from Gemini Omni. it has white in the background. just trace and
  recreate it for more consistent."
- "I think we should go back for this for now. until we cant get the animation of this high
  pixel variant of Lia into a consistent character."

## The window

```
┌──────────────────────────────────────────────────────────────────────────────────────────┐
│ [mark] Liyab  [Verify] [Upload] [Debug]  Board: …  Port: …               [Focus] [sound] │
├───────────┬────────────┬─────────────────────────────────────┬───────────────────────────┤
│ Lessons   │ the list   │ blink.rs  example       Save copy   │  Lia   |   Ask   |  Board │
│ Examples  │ that the   │  1  //! Blink: a light that …       │ ┌───────────────────────┐ │
│ Libraries │ rail names │  2                                  │ │ Lia at her workbench  │ │
│ Sketches  │            │  …  the editor                      │ └───────────────────────┘ │
│ Boards    │            │                                     │ what she says, in pieces  │
│           │            │                                     │ the step, its question    │
│           │            ├─────────────────────────────────────┤ her notification          │
│ Tools     │            │ Output | Problems | Serial | Debug  │ Back, Skip, Next          │
├───────────┴────────────┴─────────────────────────────────────┴───────────────────────────┤
│ ● one sentence: what to do next                                       Local  Rust 1.95.0 │
└──────────────────────────────────────────────────────────────────────────────────────────┘
```

The middle is the Arduino IDE as people know it: Verify and Upload at the top left, the board
and the port beside them, the editor, and under it what the compiler says. Ctrl+R verifies and
Ctrl+U uploads, as there. What Liyab adds is on the edges, and each edge can be put away:
pressing the name of the open list on the rail closes the list, Ctrl+J closes the drawer under
the editor, and Focus (F11) leaves only the editor until Esc brings the rest back.

| Where | What is there |
|---|---|
| The top | The mark, which plays the opening again when it is pressed. Verify, Upload, Debug. The board and the port. Focus. The speaker, which turns Lia's voice off and on. |
| The rail at the left | Lessons, Examples, Libraries, Sketches, Boards, and Tools at the foot. One list is open at a time. |
| The right | Lia, Ask, and the Board with its pins. Lia's workbench stays at the top of the Lia tab while what is under it scrolls, in a panel 470 points high or more. |
| Under the editor | Output (what the compiler said), Problems (the same as a list), Serial monitor, Debug (the steps of the simulator). |
| The foot | One sentence that says what to do next. "Working" while something builds and "Local" otherwise. Which Rust is used. |

The least the window can be is 960 by 540 points (`main.rs`). It opens filling the screen.

## The rules

| # | Rule | Where it comes from | How it is kept |
|---|---|---|---|
| 1 | One sentence at the bottom always says what to do next. | Mu: "one obvious way to do a thing". Becker 2019: say what to do next. | `App::hint` in `crates/liyab-app/src/app.rs`. It is never empty: every state of the application has a sentence. |
| 2 | A button has a word on it. The rail has a word under each picture. | Mu: teachers asked for buttons with words. | `widgets::button`, `ui_frame::rail_buttons`. Kept for what a student has to find: Verify, Upload, Debug, Focus, the rail, Back, Skip, Next. Not kept for the small controls, which have a picture only and a hint on hover: the speaker, the arrows of the simulator, the arrow that sends a question, the cross that closes a card, the corner that enlarges Lia. Whether a beginner finds those was not tried. In a window narrower than about 1,030 points, Debug and Focus lose their word too and keep their hint (`compact` in `ui_frame::top_bar`). |
| 3 | An error is explained in a full, plain sentence before the compiler's own words, and says what to try. | Becker and others 2019; Denny, Prather and Becker 2020. | `liyab-core/src/explain.rs`: 40 error numbers, and the messages of the linker, cargo and the upload tool. `liyab-check lessons` marks a lesson wrong when Lia cannot explain the error it fails with on purpose. |
| 4 | The compiler's own words are still shown, unchanged. | Mastery: a student has to learn to read them. | The Output tab prints the compiler's rendered message; the card on the right quotes it under Lia's words. |
| 5 | An error is shown where it is: its line tinted, a wavy line under the very word. | Mayer: words next to what they describe (0.82). micro:bit editor 2022. | `ui_editor.rs`: the bands and `squiggle`. The first error's line is brought into view. |
| 6 | A lesson is steps of one idea each, at the student's pace. | Mayer: segmenting (0.67). | A lesson file is a list of `[[step]]`. Tests in `lessons.rs` keep a step between 40 and 460 letters and a lesson between 4 and 16 steps. Next is the student's to press. |
| 7 | The lines a step is about stay bright and the others dim. | Mayer: signaling (0.70). | `highlight::job` with `lit`; a test checks that a line out of the light is dimmed and the text is unchanged. |
| 8 | Read a working program before writing one; then change one thing. | PRIMM (Sentance); worked examples (Sweller). | The first lessons open a program that builds, walk through it, then ask for one change, which counts once it was built (`check = "built:…"`). |
| 9 | A group of lines is named for what it is for. | Subgoal labels (Margulieux, Morrison). | A step lights a group of lines and Lia says what the group is for. The longer examples (Wi-Fi, ESP-NOW) say it in comments as well; the short ones do not yet. |
| 10 | What a step asks for is seen to be done, not claimed. | MakeCode: the tutorial knows what the learner did. | `Check` in `lessons.rs`: a build that passed, a build that failed on purpose, a text now in the sketch, a text that was built, an upload. The tick sets itself. A test refuses a step that asks for a build and looks only at the text. |
| 11 | Nobody is trapped: a step can be skipped. | Mu: "less is more"; a tool must not punish. | `Skip` beside `Next` in `ui_lia.rs`. |
| 12 | Lia points at what she speaks of, or she is not on the screen for it. | Schroeder 2013, Castro-Alonso 2021: a character helps when it signals (0.39), not by being there. | A step can name a part of the window (`show = "verify"`), and a ring of light breathes around it (`widgets::ring`). While she speaks of the code she holds a hand out to the editor (`Studio::present`). While a build runs or the student types she watches the editor. When a build fails she shows where and is not glad. Tests in `studio.rs` hold each of these. |
| 13 | She talks to "you", in short sentences, in simple words. | Mayer: personalization (1.00). Denny 2021: simple words for those whose first language is not English. | Tests in `lessons.rs`: every step ends as a sentence, has no long dash, and none of the words on a list of jargon. A test in `explain.rs` holds the same for the explanations of errors. |
| 14 | Nothing is called ready that was not built. | The owner's rule for his projects. | Each board has a `Standing`, and the word on the screen is that word: Builds, Planned, Rust cannot. "Builds" is given only after every example was built for that board (`docs/TESTS.md`). A board whose project is written and was not built yet would say "Not tried yet"; none stands there now. A lesson that is not written is shown in gray, by title. |
| 15 | A pin map is drawn only where two sources agree on every pin. | A wrong pin on the screen is worse than none. | `boards.rs`: three boards have a map. The other three that build say that none is drawn, and why. For one of them two sources were looked up and did not agree. |
| 16 | The board is never written to without being asked. | It replaces what the board runs. | Only the Upload button and Ctrl+U upload. A script can press Upload, or open the serial monitor, only in a run whose starter named the port for it (`LIYAB_SCRIPT_MAY_USE`): without that the run ends at once with exit code 3. No script of `tools/scripts` uses either word. Two tests hold that: `a_script_touches_a_board_only_when_its_port_was_named_for_it` and `no_script_that_comes_with_liyab_touches_a_board`. |
| 17 | Liyab does not change the Rust a person has installed. | It is theirs. | Liyab builds with what it finds and writes only in its own home folder and the sketchbook. Installing a compiler for it is planned for a folder of its own (`docs/PLAN.md`). |
| 18 | The project around a sketch is hidden, not secret. | Arduino hides it for good; mastery needs the step out. | Tools has "Show the project Liyab wrote": a normal Cargo project that builds without Liyab. Each file in it says in a comment what it is for. |
| 19 | Text can be read: at least 4.5 to 1 against its ground. | WCAG 2.1, 1.4.3. | A test in `theme.rs` computes the contrast of the text colors and the ember on every surface. |
| 20 | The ember is for what matters now. | Mayer: leave out what does not belong (0.86). | One filled ember button in the top bar and one in Lia's panel at a time; the lit lines; the caret in the mark. |
| 21 | Text that does not fit says so: it ends in "…". | A word cut in half looks like a fault in the program. Seen in the first pictures of the window, in six places. | `widgets::one_line`, used by the two pickers at the top, the bar at the bottom, the lists and the Problems tab. Liyab's own lines under the editor are broken at their spaces instead (`App::tell`). |
| 22 | A fact that is not known is left out, not filled in. | The Board tab once said "Light: none" of an Arduino Uno, which has one. | `ui_lia::board_view` shows a row only when the board's record holds it. |
| 23 | Red is for a mistake to mend. What is not the student's doing is amber. | A beginner reads red as "I broke it". | A board Liyab cannot build for, and a tool that is missing, are said in amber (`App::verify`, `App::blocked`). |
| 24 | "Yet" is said only of what will come. | A chip Rust cannot program will not come. | The middle of the window says "No program for the Arduino Uno yet" and "Rust cannot program the PIC16F877A" (`ui_editor::nothing_to_edit`). |
| 25 | Lia is the same in every picture of her. | The owner, 13 December: "go back for this for now. until we cant get the animation of this high pixel variant of Lia into a consistent character", and of generated film: "just trace and recreate it for more consistent". | `motion::DRAWN` is true: she is the sprite of `liyab-mascot`, drawn a pixel at a time in the code, so one frame cannot differ from the next. The films of the larger Lia stay in the code and out of the program file. |
| 26 | She does not do the same thing twice running. | The owner: "so we dont get a loop if the same animation over and over again". | `studio::Bag` hands out her poses and her lines without putting one back until all were used, and never starts a round with the one just used. A test asks 36 times in a row, for each of five kinds of news. |
| 27 | She is glad only about what happened. | Rule 14, for her. | `App::upload_is_over` asks for "Upload complete" only when the upload tool itself ended well, and `studio.rs` says in its first lines that the time an animation takes never decides a result. A script can show that reaction without an upload: it is then labeled "Animation preview", and only a script can ask for it. |
| 28 | Long text comes in pieces. | The owner: "we can just cut them into sections so it wont over populate the whole screen and distract the users". | What Lia says is shown a page of at most 148 letters at a time (`ui_lia::caption_pages`, with a test that no word is lost). In a lesson the card that explains an error opens short, with "More". Rule 6 holds the steps. |
| 29 | What she says aloud can also be read, and her voice can be turned off. | Mayer: a voice beside a picture (1.00). The owner asked for voiced lessons. | Every recording has its words (`voice::words`), and a test holds that the words of a step are the text of that step. The speaker at the top right mutes her (`settings.muted`). A run by script never makes a sound. |
| 30 | Motion can be turned down. | Some people are made unwell by motion; a slow laptop is spared. | Tools has "Reduce motion": the opening is left out (`App::new`), Lia stands still and nothing in her room moves (`quiet` in `studio.rs`, `Shot::crisp`). "Skip intro" leaves out the opening alone. |
| 31 | Who made it is named in full. | The owner: "Jan Clyde T. Talosig should be the one there". | `authors` in `Cargo.toml` is the name the opening shows (`intro::CREATOR`). A test holds it letter for letter. The hint on the mark says it too. |
| 32 | The mark is Liyab's own. | The owner: "why did you took RAMS' logo straight to Liyab". | `icons.rs` draws it, and four tests hold its shape. See "The mark" below. |
| 33 | A program goes only to a port that can be its board. | With two boards on the desk the port once went to the other board by itself: seen on real boards, 14 December. | `ports::likely_for` takes a port by itself only when it is the one free port that can be the board that is chosen. `App::upload_now` refuses a port that is known to be another board, and says which board it is. See "The port follows the board" below. |
| 34 | A failure is explained by what failed. | Lia's card answered a refusal of Liyab's own with "what the compiler says", and her voice sent the student to an empty Problems tab after an upload. | `Trouble::words`: the plain explanation when there is one, Liyab's own sentence when it was Liyab that refused, and otherwise whose words the Output tab holds. An upload that fails has lines and poses of its own (`Cue::Lost`). |
| 35 | What is not the student's is made to look like it is not. | An ESP32 writes thirty lines of its own before the first line of the program. | `ports::is_start_up_note`: such lines are shown in a quieter color in the serial monitor, and their numbers are not plotted. |

## The kit: short words, the same on every chip

He asked for libraries that make Rust as short as an Arduino sketch. The kit is the answer, and
these are the choices in it.

| Choice | Why |
|---|---|
| A pin is taken by its number: `board.pin(4)` | It is what is printed on the board, and what the Arduino taught. The types of pins that the libraries of the chips use are right, and they are a lesson of their own, later |
| A pin can be taken once. A second taking stops the program and names the line | Two parts on one pin is the commonest mistake of a first circuit |
| A reading is an `Option`: there is one, or there is none | A sensor that is not there must not give a number. The kit never makes one up |
| Tenths, not fractions: 23.4 degrees is the whole number 234 | A small chip counts whole numbers quickly and fractions slowly, and `Tenths` prints as 23.4 |
| The I2C bus is made by the kit itself, on any two pins | It then works the same on every chip, and several parts share one bus |
| Parts on the bus are written against `embedded-hal` | They work with the library of any chip, with or without the kit |
| One file for each family of chip, and one that is written for the board: `board.rs` | A new family is one file. The sketch never changes |
| The kit lies beside the sketch as a crate that can be read | It is not magic, and a student can open it |
| A sketch gets the kit only when it names it | A sketch that does not use it builds as before |
| `print!` never stops a program | Text is dropped when nobody listens |
| A word is plain English, made short only where the short form can still be read: `milsec`, `microsec`, `kilo`, `color` | The owner, 15 December 2026: "just use plain english an just have some readable and understandable shortcut for the name? like python did on else if, the elif". `millis` was a word he could not remember how to write |
| Unit names use `milAmps`, `microAmps`, `milVolts` and `microVolts` | Keep the capital that separates the unit. Only those methods opt out of Rust's snake case lint. The compiler still checks every student sketch as usual. |
| `dec`, `hex`, `bin` and `oct` change how a value prints | Wrap the formatters already in Rust's `core` without allocating strings. `temperature.dec()` instead returns an `f32` for arithmetic. |
| A word that is renamed keeps its old name, hidden | A sketch written before still builds. The old word is on no card and in no list; typed, it is offered the new one, and Lia says what it is called now |

Where the kit ends: it has no radio, no tasks and no interrupts. For those a sketch uses the
library of the chip, and the lessons teach it. The kit and that library can be used in one sketch.

## What the research asks for and Liyab does not do yet

- **Predict before running** (PRIMM). The lessons ask a question after a step, not a prediction
  before a run. It is not a rule yet.
- **Parsons problems** (lines to put in order). Not built.
- **Asking again later** (spaced retrieval). Not built. The settings file already keeps which
  lessons are done, which is what it would start from.
- **A board on the screen** (MakeCode, the micro:bit editor). Step through is a teaching
  simulator: it reads the text of a small program and shows the line, the names and the pin of
  the light. It does not run the compiled program and it does not show a board. That is
  `docs/PLAN.md`, phase 6.
- **Help while typing** (completion, the type of a thing on hover). Not built. Phase 8.

Two things on this list on 12 December are done since: Lia has a voice, and a lesson's program
can be walked through with no board.

## The look

Dark charcoal surfaces and one warm color, ember `#FF6B2C`, with the two typefaces of RAMS and
Kislap, Plus Jakarta Sans and JetBrains Mono, so that the three are seen to be one family. Each
has a color of its own: RAMS emerald, Kislap amber, Liyab ember. The owner kept the colors
("you got the great color scheme here") and asked for more to look at.

### The mark

The letter L in Morse code: dot, dash, dot, dot. The dash is stood up and it is the ember, so
it reads as the caret of an editor standing among three dots. It sits on a dark tile with round
corners. A unit is an eighth of the tile: every part is a unit wide, a dot is a unit high and
the caret three, with a unit between parts, so the mark is seven units by three in the middle
of the tile. On a tile of 64 pixels every edge falls on a pixel.

A chip is programmed in ones and noughts, and Morse is the oldest code of that kind a student
already knows exists. The caret says that this is where you write.

The owner chose it from four drawings (`docs/pictures/logo-options.png`): "lets go for D". The
mark before it had been taken from RAMS. `assets/liyab.ico` holds it in six sizes, and a test
compares that file with what the code draws, so the icon of the program file cannot drift from
the mark in the window.

### Lia

She is drawn in `crates/liyab-mascot/src/lib.rs`, where one character in a row of text is one
pixel of hers. She stands 26 rows tall and 12 wide. That is the frame of Rami in RAMS, and one
row short of Kisla in Kislap. Her head and hair take the first 11 rows, her blouse 7, and her
skirt, legs, socks and shoes 8. Her eyes are two pixels by two with a light in the upper left
one, as theirs are. Her hands, her eyes and her mouth are layers that move on their own: she can
wave while she blinks and talks. She has 23 poses.

Until 13 December she was drawn at half that pixel size, 51 rows tall. The owner found her glad
face weird, asked to see her beside Kisla and Rami, then at their pixel size, and of the third
of three drawings he said "this one sits right for me". The three sheets he was shown are
`docs/pictures/lia-glad-face-options.png`, `docs/pictures/kisla-rami-lia.png` and
`docs/pictures/lia-at-their-pixel-size.png`. Before and now, as the program drew her, is
`docs/pictures/lia-before-and-now.png`, and her poses are `docs/pictures/lia-poses.png`. The
change before that one, to her fringe, her jaw and her neck, is `docs/pictures/lia-head.png`.

What the owner asked of her look, and where it is kept:

| He asked | In the drawing |
|---|---|
| "cute", "loved by many" | Large eyes for her size, a small mouth, a blush. This is his to judge. |
| "a hint of Rust Crab Hairclip" | A red crab on her fringe, five pixels wide, with two claws up and two eyes. A test holds that it is there, has its eyes, and does not touch hers. |
| "slightly more lighter skin than Kisla, and just slightly darker than Rami" | Her skin is `#FBD0B2`. Kisla's is `#E2AC80` and Rami's `#FFD8BD`. A test holds the color. |
| "the same age features as Rami", with a younger voice | She stands on Rami's frame, as tall and as wide. A test holds both numbers. |
| "short hair style on shoulder level" | Her hair ends at her shoulders, with a darker shade behind her neck. |
| "japan's sailor uniform", "the black one" | A black sailor top with an ivory collar and an ember bow, a pleated skirt with an ivory stripe. |
| longer bangs | The fringe comes down to her eyes, with two gaps where her face shows. A test holds it. |
| a glad face that does not look weird | Glad, each eye is a caret of three pixels and her mouth is dark, with no tongue. That is how Kisla and Rami are glad, and a test holds it. |
| "a version of the same pixel density" | One pixel of hers is one pixel of theirs. |

Where she stands in her picture is three numbers in that file. `GRAIN` is 2: a pixel of hers is
two pixels of the picture each way. So the picture the window gets is 40 pixels wide and 64
high, as it was before, and nothing in the window had to move for her. `LEFT` is 3 and `TOP` is
3: her drawing begins three of her pixels in and three down. That leaves three rows over her
head for a jump and keeps her feet on the row they stood on. Breathing in, her head, her
shoulders and her arms come down one pixel, and her skirt and legs stay where they are.

The close view and her portrait in Ask show her head and shoulders, 14 of her pixels each way.
That cut is `BUST` in `crates/liyab-app/src/motion.rs`. Its numbers are even, so that it falls
between pixels of hers and never through one.

Her room is still drawn at the finer size: a pixel of the room is half a pixel of hers, and the
crab on the floor is finer than the crab in her hair. `docs/pictures/window.png` shows both.
Whether the room is drawn again at her size is asked of the owner.

Her room is 156 pixels by 80: a window onto a city at dusk, a desk with a monitor at the left,
a breadboard with a light at the right, and a crab on the floor. It is the "sanbox environment"
he asked for, and it answers to the mouse:

| A click or a drag | What it does |
|---|---|
| on the left of the room, where her monitor is | starts Step through |
| on the right, where the breadboard is | switches the light of the workbench, which no board is connected to. While Step through is open it goes one step on instead, and the light shows what the simulator says. |
| on the crab | the crab runs |
| on the corner | a close view of her, and back |
| anywhere else | a gesture, one of nine, never the same twice running |
| a drag sideways | she looks that way and holds an arm out. She does not turn round: the drawn Lia has no back. |

None of these was tried with a mouse. What a script can reach of them was run and looked at:
the gesture, the simulator, the close view and the drag.

What she does of her own accord, each held by a test in `studio.rs`:

- She breathes and blinks, and now and then does something small.
- She watches the editor while the student types more than a key or two, and looks up when
  they stop.
- She watches a build, and turns to the student with the news.
- When a build fails she holds a hand out to the editor, where the line is tinted. She is not
  glad.
- During a step of a lesson she holds a hand out to the code she speaks of, and ends on a nod.

### What she says when something happens

Seven things happen: a check starts, it passes, it fails, an upload starts, it ends well, it
does not get onto the board, a lesson is finished. For each she has seven or eight poses and
five things to say, three for the last. A card comes up at the foot of her panel for a little
over three seconds with the name of what happened and her line, and she says the line aloud.

| What happened | The card | Three of her lines |
|---|---|---|
| A check starts | Verifying | "Let me check your code!" "A quick trip through the compiler!" "Checking those types!" |
| It passes | Verified | "It builds! Nice work!" "All clear! Ready for the board?" "High five! Rust says yes!" |
| It fails | Let's fix this | "Let's follow the first error together." "We have a clue. Take a look at Problems." "Let's see where it stopped." |
| An upload starts | Uploading | "Rust up! Sending your sketch." "Off to the chip we go!" "Here comes the firmware!" |
| It ends well | Upload complete | "Rust landed! Upload complete." "Your board has new code!" "Uploaded! Time to see it in action!" |
| It does not get onto the board | Not uploaded yet | "It did not reach the board. Let's see why." "No landing this time. Let's check the board." "Your code is fine. It just did not get there." |
| A lesson is finished | Lesson complete | "You did it! One more lesson in the bag!" |

An upload that fails had no lines of its own until the morning of 14 December. It used the
ones of a build that fails, and a real upload that could not open its port had her say "Take
a look at Problems" over an empty Problems tab. Its five lines speak of the board and never
of an error in the program, which has built by then, and a test holds that. She does not turn
to the editor for it either: there is no line to show.

Verify and Upload move as well. While one works a ring turns in it, and it reads Stop or
Sending. When it ended well it has a green edge and its mark bounces for a little over a
second, and Upload reads Sent.

### Her voice

Every step of every lesson is recorded, and so are her greeting, the lines above and all she says in Ask: 5,798
recordings, nearly 19 hours, in `assets/lia.bank`. They were made on this PC with Kokoro, the voice
`af_heart` raised in pitch to sound younger, by `tools/make_lia.py`. Nothing is sent anywhere
and the internet is not needed.

In a run a person starts, and unless the speaker is off, she says her greeting when the opening
ends, reads each step of a lesson as it comes, and says her line when something happens. The
play button in her panel reads the step again or stops her.

Whether she sounds right has to be judged by a person. The agent that built this cannot hear.

**They go into the pack as lighter copies** (since 29 December). Each recording is kept as it was made, and pressed harder for the pack (`tools/make_lia.py --lighter`): 301 MB in the place of 483. Every copy is measured against its
recording: the two waves are at least 0.955 alike, and the loudness of 24 bands differs by no more than 2.5 decibels on average. What the recognizer heard in a recording holds for its copy, and 90 copies were heard once more.

**The recordings do not go through the compiler** (since 26 December). They are one file of some 300 MB inside the program, so that
Liyab is one file to start. With `include_bytes!` rustc held several copies of it, and a build ended with "out of memory" on a
computer that had 13 GB to give. Now `build.rs` writes an object file: a head of sixty bytes, the bank as it is, and one name for its
first byte. The linker puts it into the program, and the most any rustc takes is 1.6 GB. Where there is no such linker,
`include_bytes!` is still there.

### The opening

Lia writes a program in front of the student, which is what Liyab is for. It takes 5.45
seconds, and a click, Esc or Space ends it sooner.

| From | What is seen |
|---|---|
| 0.15 s | Lia comes in and waves. |
| 0.5 s | Her laptop is out, and the editor comes out of it, with a light from the laptop to its edge. |
| 0.62 to 1.12 s | She types the first three lines of the blink of the Liyab libraries: `use liyab::prelude::*;`, which brings them in, `#[entry]` and `fn main`. They are in the colors the editor gives the same words. What she types goes across from the laptop to the caret, as squares on a bow. |
| 1.12 to 1.5 s | She stops, and has the idea for the rest. The caret blinks. |
| 1.5 to 1.95 s | She types the other six lines, faster: the board is started, and the loop toggles its light and waits. It is the first example on the list, row for row, and a test holds it to that. |
| 2.02 to 2.3 s | Verify is pressed and the compiler answers. Her laptop answers in green. |
| 2.42 to 2.9 s | Upload is pressed. She sends the program with a bolt from her hand to the caret, and what was typed goes into the caret. |
| 2.85 to 3.3 s | The editor closes down to a tile, and the caret is left standing in it among three dots: the mark. |
| 3.3 to 3.88 s | The program runs. The dash of the mark is its light: on, off, on, off, and on to stay, with `board.led.toggle();` under it each time. Lia cheers. |
| 3.36 s | The name comes up a letter at a time: Liyab, and IDE after it, lighter. |
| 3.75 s | "Created by" and the name, and the line EMBEDDED RUST, MADE SIMPLE. Lia shows the name and nods. |
| 5.0 s | The mark goes to its place at the top of the window, which is already there underneath. |

The marketing line, "Rust-Based IDE", is not in the opening: the owner asked for the opening to
say the name alone. A script can hold the opening still at a moment with `opening SECONDS`.

All of it is drawn from the time since it started and nothing else, so it can be skipped or
pictured at any moment and leaves nothing behind. Pressing the mark plays it again.

## A lesson points (build 9)

The owner asked for "highlighting pointers like Kislap have, or improve the graphics of it and
make it better". The manner is Kislap's, with three things added. `guide.rs` has all of it.

| | Kislap | Liyab |
|---|---|---|
| The light goes from one part to the next in | 0.3 s | 0.3 s |
| The rest of the window steps back by | a third | a third, and comes forward again after 2.2 s so that it can be worked in. Lia's panel stays bright |
| The pointer gets anywhere in | 0.9 s | 0.9 s, on a bowed path, from her picture, with a tail |
| A press shows as | a ring, 0.5 s | a ring, 0.5 s, and the pointer dips |
| The hands of a lesson wait | a third into her words, never before 1.3 s | the same |
| Added | | two small lights run round the box; the key that does the same thing is shown as a key; the box is an ember one, unlike anything else in the window |

A lesson file says it in three words. `show` names the part the light goes to: one of 50 names
(`PARTS`), which the window registers as it draws them, the buttons of the simulator among
them. `act` is what the step does itself, in the words of a script: `rail libraries; library
Servo`. A step may open lists and tabs, step the simulator, ask a question and let a board be
heard. It never builds, uploads or types. `key` is shown beside the part.

A lesson that has brought the Ask or the Board tab forward still says its step and has its
Back and Next at the foot of that tab. Nobody is left without a way on.

With the setting that reduces motion, the light and the pointer are where they belong at once
and nothing runs.

## The opening and the closing: a camera, and sound (build 9)

He asked for "amazing animations with immersive camera movements, and great sound effects".

**The camera** is a view of the scene: how close, what it looks at, and a jolt. It goes a way
of stops, and between two stops it sets out and arrives gently.

| When | The camera |
|---|---|
| 0.0 s, Lia comes and waves | close on her, an eighth closer |
| 0.4 to 0.9 s, the editor opens | draws back to the whole scene |
| 0.9 to 1.5 s, she types, stops and thinks | drifts to the code, and a little back to her |
| 1.5 to 1.95 s, she types the rest | goes in on the code |
| 2.3 s, the compiler says yes | a small nudge closer |
| 2.3 to 2.55 s, she sends it | draws back; the bolt jolts it |
| 2.85 to 3.3 s, the editor closes to the mark | goes in on the mark, a quarter closer; the mark jolts it |
| 3.55 to 4.6 s, the name | draws back to the mark and the name, and is still |
| from 5.0 s, the window comes up | still: the mark has to fly to its true place |

The scene is on layers at three depths. The ground and the board of pads are far behind and
move 0.4 as much as the scene. A few sparks are in front and move 1.6 as much. The words that
say who made it, and "Click to skip", do not move. Where the camera stays it is an eighth or
a quarter closer and nothing else. In a window of 1280 by 720 a square of Lia's picture is
eight points wide, so it is then nine or ten and stays whole. In a window of another size
the scene is already drawn larger or smaller by a part of a point, and the stops only keep
the camera from adding to that. Layers are moved by whole pixels at every size.

The closing has the same camera the other way: still while the mark comes from its place in
the window, slowly towards Lia as she waves, and at the end in on the mark, where the last
light is.

**The sounds** are 18, and none is a recording (`sound.rs`): a key (four of them), her wave,
the editor opening and closing, the idea, the compiler's yes, the bolt, the thud of the mark,
its light going on and off, the five notes of the name, her nod, the mark flying to its
place, three notes for goodbye, and the last light going out. Each is arithmetic: noise
through a filter whose pitch moves, a sine that falls, notes with a bell's tones beside them.
They have a player of their own, so that her voice and its player are as they were. The
speaker button turns them off. A run worked by a script is silent.

## The lock on a port (build 9)

He had a board plugged in that must not be disturbed, and said so. Beside each port in the list
at the top is a padlock. A locked port is never opened by Upload or by the serial monitor,
never sent to, and never chosen by Liyab itself. The lock is kept in the settings under the
device's maker numbers and its own number, not under the name of the port, which the computer
may give to another device tomorrow.

## The port follows the board (build 9, from real boards)

Two boards were on the desk on 14 December, and the port went from one to the other by
itself. So:

- A port says what it can be: the USB numbers of the device name the boards it may be
  (`Port::boards`). A port nobody knows the kind of, such as an adapter chip, may be any
  board.
- Liyab takes a port by itself only when it is the one free port that can be the board that
  is chosen (`ports::likely_for`). When two could be it, none is taken, and the student
  chooses. A locked port is never taken.
- Choosing another board lets go of a port that is known to be a different one, and takes
  the port of the new board if there is exactly one (`App::take_the_port_of_the_board`).
- A port the student chose is kept, even one of another board. Upload then refuses, and says
  what the port is and what was not done: "COM8 is a Raspberry Pi Pico running a program, and
  that is not the ESP32-C3 Super Mini. Nothing was sent."
- When what is plugged in is another board than the one at the top and no port is chosen,
  the bar says so, and names the two ways out: choose its board, or choose its port.

## The monitor and an upload share one port (build 9, from real boards)

A port can be open in one program at a time, and Upload and the serial monitor both want it.

- Upload closes the monitor before the tool that sends the program is started, and closing
  waits until the port is free (`Drop for Monitor`). Started first, the tool found the port
  taken on a real board.
- A monitor that was open is opened again when the upload is over, however it went. The
  board restarts, and one that takes a file is gone from the list of ports for a moment, so
  the port is tried twice a second for eight seconds. The bar says "The serial monitor opens
  again by itself" while that goes on, and "is listening to it again" when it is true.
- An ESP32 says some thirty lines of its own while it starts. They are shown in a quieter
  color. The first 64 letters it could not send while nobody listened come glued to the
  first line of the program: that piece gets a line of its own, marked "(the chip, while
  starting)". Nothing the board sent is left out.

## The card about a failure (build 9, from real boards)

When a build or an upload fails, a card stands in Lia's panel where her words stood
(`Trouble::words`). It has up to three parts:

1. A title, when the failure is one that has been put in plain words (`explain.rs`): "The
   board is not the one chosen at the top".
2. Under it, a sentence about this one failure, with its names in it, when there is one:
   the port that is locked or is another board's, when it was Liyab that refused, or the
   chip the tool found where another was expected ("The chip on this port is an ESP32-C3.
   ... Boards with an ESP32-C3: the ESP32-C3 Super Mini and the ESP32-C3-DevKitM-1"). When
   there is none, what such a failure means in general. When nothing is known of it at all,
   that there are no plain words for it yet and whose words the Output tab holds: the
   compiler's after a build, those of the tool that sends the program after an upload.
3. What to try, and a lesson, when the failure is one that has been put in plain words.

The words a tool is known by are copied out of what the real tool wrote on a real board, and
each is in a test: a port that is held, a chip that does not answer, a chip of another kind,
a port that is gone. A script reads the card with `expect card`. `expect lia` reads her
words, which the card covers.

## Windows and the drive a board becomes (build 9, from real boards)

A board of the Pico family takes a program as a file, on a drive that is there for a second.
Windows treats it as a memory stick: with AutoPlay it asks what to do with it or opens a
window of File Explorer, at every upload. Before it does, Windows asks the window in front,
with a message named `QueryCancelAutoPlay`. Liyab's window answers yes while a program is
copied onto such a board and for five seconds after, and at no other time (`autoplay.rs`).
The setting of the computer is not touched.

This was tried by asking the window the same question by hand. That Windows then opens
nothing has not been seen: only the window in front is asked, and a run by a script is never
in front (`docs/HARDWARE.md`).

## A run on a real board (build 9)

`tools/hardware/window.ps1` works the real window on a real board with a script. It finds the
one board, by the maker number of the Pico family or by the own number of a board of
Espressif's, writes its port into the script where `{PORT}` stands, and allows the run that
one port. The window is off the screen and silent as in every run by a script. Six scripts
are kept in `tools/hardware/`: an upload with the monitor open for each of the two boards
that are here, a port that is another board's, a port another program holds, for each, and
a program for another chip of the family. The last four write nothing to a board.

## A window that a script runs never has the keyboard (build 9)

A run by a script makes its window off the edge of the screen and does not put it in front.
Windows can still give it the keyboard: when the window in front is closed, the next one
below it is chosen. So such a window carries the mark of Windows' own that keeps it from
being chosen (`WS_EX_NOACTIVATE`), looks at that mark on every frame, because the window
toolkit writes the marks anew when the window changes its kind, and hands the keyboard to the
next window of another program if it has it after all (`aside.rs`). A window a person opened
is left as it is. `tools/who-is-in-front.ps1` writes down which program has the window in
front, beside a run.

## The Liyab libraries, explained from their source (build 9)

Every function a sketch can call in the libraries has a sentence over it in their source. A
reader (`kit_guide.rs`) takes those sentences and shows a word as a sketch writes it:
`servo.turn_to(degrees: u32, hold_ms: u32)`. Three places show them: the card of a library,
what Ask answers for a part or a word, and `docs/LIBRARIES.md`. A test fails when a word has
no sentence, and when the page is not what the source gives.

## What the compiler keeps: a folder for a board (build 9)

A build leaves behind what it compiled, so that the next build takes seconds. Liyab keeps
that in a folder of its own for every board, in its home under `target`, named by the board:
`esp-2026-11-esp32-c3-supermini`, `rp-2026-12-rp2040-zero`. Every sketch for a board shares
the folder of that board, and the first build for a board takes minutes.

Until 14 December 2026 the folder was for a chip, and two boards of one chip shared it. That
saved the minutes of a second first build, and it was wrong: Cargo could not tell the work
for one board from the work for the other, and handed the program of one over as the
program of the other (`docs/LEARNED.md` has how). So the rule is:

- Nothing that differs from board to board is compiled into a folder two boards share.
- Nothing that differs from sketch to sketch is compiled into the kit, which every sketch of
  a board shares. The kit does not know the name of the sketch it is in.
- `tools/two-boards.ps1` builds one sketch for two boards of a chip turn about and reads the
  name of the board out of each program. It is run when anything about the hidden project
  changes.

## What a student builds is theirs (build 10)

The application is under a licence that does not let it be sold. The Liyab libraries are
compiled into every program that uses them, so under that licence a student could have used
and shared such a program and not sold it. The owner decided on 14 December 2026 that the
libraries get a freer licence. They are under the MIT License now, and so are the two other
parts of Liyab that end up in what a person builds: the examples, and the programs that the
lessons show. What Lia says in a lesson is part of the application.

| Where the words are | For whom |
|---|---|
| `LICENSE`, in its first lines | Whoever reads what may be done with Liyab: the application may not be sold, and what is built with it is the builder's own |
| `LICENSE-MIT` | The three parts, by their folders, and the terms |
| `crates/liyab-core/kit/LICENSE`, and `license = "MIT"` in the kit's own description | Whoever takes the libraries from the repository |
| `liyab/LICENSE` beside every sketch | The student. Liyab writes it with the libraries, each time it writes them |
| `crates/liyab-core/examples-for-boards/LICENSE` | Whoever copies an example |
| The first part of the guide to the libraries, in the window and in `docs/LIBRARIES.md` | Whoever reads about the libraries before using them |

A test holds that the terms are the same in the three files, that the libraries beside a
sketch come with theirs for every board, and that the licence of the application points to
the other. Extending the owner's yes from the libraries to the examples and the lessons'
programs was a reading of what he meant. It is one sentence in two files to take back.

## A lesson that shows the chip itself (build 10)

The shelf "How a microcontroller works" is about what is under the libraries, and its first
lessons still start the chip with them: `Board::start()`, `println!`, `wait_ms`. So a lesson
can show one new thing, a register read or written by its address, with nothing else new
around it, and it builds for every board the libraries build for.

- **The address is the one of the chip that is chosen.** A program of a lesson says
  `{{PINS_OUT}}`, `{{PINS_SET}}` and `{{PINS_CLEAR}}`, and Liyab writes in the three addresses
  for the chip of the board at the top (`Board::pin_rows`). They come from the crates that
  name the registers of each chip (`docs/RESEARCH.md`, section 15), and a test holds every
  one of them.
- **The pin is one the libraries have already made an output.** Before a pin can be driven
  by a write to those rows, other registers have to say that it is an output. That is a
  later lesson. Here the libraries do it: where the board has a plain light, starting the
  board makes the pin of the light an output, and the lesson writes to that one, so the
  light really blinks. Where the light is a colored one that wants data, the sketch asks
  for pin A as an output and writes to that (`Board::raw_pin`).
- **The same lines on every board.** The lines that start the board are three on every
  board, whichever of the two it is (`{{RAW_SETUP}}`), so a step lights the same lines
  whatever board is chosen.
- **No line longer than 76 letters.** That is what the editor shows at 1280 points wide
  with both panels open, and a line that is lit must not be cut off.
- **What a real chip printed is said as that.** "A real ESP32-C3 got to fifty-nine
  thousand." The number is from the board, the lesson names the board, and a student with
  another board is told to look at their own.
- **An STM32 is left out where it differs.** It keeps its pins in ports of sixteen. The
  three lessons that do not need the rows are for every board, and the two that do are for
  the ESP32 family and the RP2040.

Ask has a note for each of the three ideas of the shelf, a register, writing to an address,
and one bit at a time, and each names its lesson.

## Ask speaks, and says when it does not know (build 11)

The owner sent a picture of the Ask panel: "give Lia her voice here, so her responses feels
alive. with custom animations. and Lia should also answer all programming questions." And of
its box, which came with "Explain this sketch" typed into it: "we should be the one who types
inside here, dont give a pretyped one. it is a pain to remove."

- **The box is the student's.** It is empty. What it says while empty is a hint, "Type your
  question here", which is not text and needs no removing. It is cleared when a question is
  asked, and the question stands over the answer: "You asked: ...".
- **An answer is said, not only shown.** She thinks for two thirds of a second, with three
  dots. Then she speaks, the picture of her draws back from her face to show her hands, and
  her mouth follows how loud her voice is at that moment. What she says is the answer
  itself. What only a screen can carry, lines of a program, is shown under it.
- **She holds herself by what the answer is about.** Each note has a manner: code, a wire,
  a chip, a count, a clock, a warning, a tool, a fix, a crate, the radio, an idea. A manner
  is a run of poses, five of them drawn for this: thinking, explaining, counting on her
  fingers, a clock, a warning.
- **221 notes, in files a person can read.** `crates/liyab-core/answers/*.toml`: the ways
  a question is put, what she says, what is shown, the lesson that goes further, and the
  notes beside it, which are offered as what to ask next. Beside the notes she answers for
  every Liyab library and every word of one, every crate on the list, every board and its
  light, every error of the compiler by its number, and the sketch that is open.
- **A note answers only when it covers the question.** A question is cut to the words that
  matter, with their endings off and slips of the keys mended. The best note has to cover
  45 parts in 100 of their weight. Under that she says "I have no note on that yet", and
  offers what is nearest when something is. A wrong answer said with confidence is worse
  than none, and a beginner cannot tell them apart.
- **What she could not answer is kept.** `unanswered.txt` in Liyab's home, the last two
  hundred questions. It is on the student's own computer and goes nowhere.
- **Her voice is recorded.** Every line she speaks in Ask is written out by the program
  (`liyab-check ask-lines`), recorded by the tool that records the lessons, and heard by a
  recognizer. So she can only say what was written before. A number that is read off the
  open sketch, a pin, a wait of so many milliseconds, is shown under what she says and
  not spoken.

It is not a chat and does not pretend to be one. It runs with no network, as he asked from
the start.

## What a lesson is about, marked (build 11)

"The highlight of the topic of the lessons are still not enough, as users might get confused
on what they should look at."

A step that is about lines of the program lights those lines. Before, that was a faint band.
Now the lines stand on an ember ground, with a bar at their left and their numbers in ember,
and the rest of the program is dimmed to six tenths. Within the lines, the very words the
step is about are marked with a ground and a line under them, and the same words are in
ember in what Lia says beside the editor: the eye goes from her sentence to the word.

- **The words are found, or named.** With nothing said, the words of the lit lines that
  she says are marked, and words that are English as much as Rust are left out. A step can
  name its words itself (`mark = ["number_after", "pause"]`), and does where a word she
  says is also a name in the program for another thing.
- **Something is lit at every step.** A step that names a part of the window lights that.
  One about lines lights the lines. One that brings a program lights the editor.
- **The key for a step stands clear of what is lit**: past the end of the lit lines, and
  above the row of buttons of the simulator.

## Looking inside a word (build 11)

"We should have here the ability to peek a function, just like Visual Studio does it. like
the step into, go to, like those."

- **A panel under the line.** Alt+F12 on a word opens where it is written, under the line
  that names it: its sentence, its lines, and where they are. For a word of the sketch, and
  for a word of the Liyab libraries, which are read from the copy beside the sketch. A word
  inside the panel can be looked into in turn, and Back returns. Esc puts it away.
- **F12 goes there**, when there is in the sketch, and Alt with the left arrow comes back.
  For a word of the libraries F12 opens the panel: the libraries are not opened as a file
  to be changed.
- **The mouse does the same**: Ctrl and a click goes there, the right button has a menu of
  the three things, and a pointer that rests on a word for half a second is told what the
  word is.
- **Whose word it is, is worked out.** `board.led.toggle()` is the `toggle` of a `Light`,
  because `board` was made by `Board::start()` and its `led` is a `Light`. The sketch and
  the libraries are read as Rust, not searched as text (`peek.rs`).
- **A word with no source is said to have none.** `loop` is a word of the language.
- **In the simulator**: Over (F8) takes a function that is called as one step, Out
  (Shift+F8) runs to the end of the one the program is in, F10 goes in as before, and
  Look inside opens the panel for the line the program is on.
- **Ask Lia** in the panel asks her about the word, in the way she knows it by.

## A sketch that still holds a placeholder is not sent (build 11)

A sketch that joins a network needs its name and its password. The owner: "just put place
holder here, and tell the user that it needs to put their real SSID and PASSWORD there."
The eight sketches say `"YOUR_WIFI_NAME"` and `"YOUR_WIFI_PASSWORD"`, each with a note on
its line. Verify builds them as they are. Upload does not send one that still holds a
placeholder, because it could never join: a card says which lines to fill in, with a button
that goes to the first, and nothing is built and no port is opened. The card goes when the
lines are filled in. `liyab-check upload` says the same as a note and goes on, for whoever
is testing a board.

## A board that listens, and what it keeps (build 11)

The serial monitor has had a Send box since the first build, and the libraries had nothing
to hear it with.

- **`heard()` stands alone, as `println!` does.** It gives a whole line once it was sent,
  once, and nothing the rest of the time, so a loop asks it every time round and is never
  held. A `Line` is compared with a word without regard to capitals (`line.is("on")`), read
  as a number, or as a word with a number after it. No text is taken apart in a sketch.
- **Each chip hears where it prints.** An RP2040 over its own USB, in the small task that
  already answers the USB. An ESP32-C3, C6 or S3 over its own USB, where the chip keeps
  what was typed until it is read. An ESP32 over its first serial port, which is made to
  listen only when a sketch first asks, so that a sketch that never asks is left as it
  was. An STM32 on pin A10. What reached the chip before the sketch started is thrown
  away: the tool that uploads talks over the same cable.
- **An RP2040 keeps its newest lines.** While nobody listens, the oldest line of what a
  sketch printed makes room for the newest, up to 1,024 letters. To know that somebody
  listens it knocks with an empty packet, which a computer takes only while a program has
  the port open. It does not wait for the line a terminal raises when it opens a port:
  Liyab's own monitor lets that line go, because on an ESP32 it would hold the chip in
  reset.
- **A sketch that listens says so until it is spoken to.** An ESP32 loses what it prints
  while nobody listens. The example repeats its first line every three seconds until a
  line has come.

## The opening, slower (build 11)

"The intro was too fast. slow it down." Nothing was taken out and nothing was added. Each
moment of the opening has a pace (`PACE` in `intro.rs`). It is slowest where there is
something to read: her typing and the name take a little over twice as long as they did.
It is nearest its old pace where something has to hit: the bolt and the thud of the mark
take one and a half times as long. In all it takes 10.6 seconds in place of 5.5. The sounds
begin where their moments now are. A click, Esc or Space ends it, as before.

## The File button (build 12)

"create also a file button for saving a code, opening, etc". Liyab could already save: a
Save button at the right of the editor, Ctrl+S, and a list of Sketches at the left with a
button for a new one. But a person who comes from the Arduino IDE, or from any program,
looks for the word File at the top left, and the owner did. And two things could not be
done at all: open a sketch that lies outside the sketchbook, and save one where the person
says.

- **Where it is.** Beside the name, before Verify: the first button of the bar, as the
  first menu of a program is File. It opens a list under it, as Board and Port do.
- **What is in it.** New sketch, Open, Save, Save as, the five sketches that were opened or
  saved last, and the folder of the sketch in File Explorer. Each line has its keys
  beside it. There is no Close and no Quit: the window has its own buttons, and what is in
  the editor is kept without being asked.
- **Open and Save as show the window of Windows.** It knows the drives, the network and the
  places that person uses, and nobody has to learn another one. Liyab asks for it with one
  call that Windows has had since its early days (`files.rs`), which on Windows 10 shows
  the window of today. No crate was added for it. Liyab waits while it is open, as every
  program does: the window is asked for between two frames, so nothing is half drawn.
- **A sketch from elsewhere stays where it is.** It is not copied into the sketchbook. Its
  name at the top of the editor says where it lies when the pointer rests on it, the
  Sketches list says so too, and Liyab opens it again at the next start.
- **Only Rust is opened.** A file that does not end in `.rs`, one that is gone, one of more
  than a million letters, one that is not text: each is refused with a sentence that says
  which it was. A name typed without `.rs` is saved with it.
- **Nothing asks "save changes?".** That was so before and stayed so in this build: a
  sketch that was changed is saved when another is opened, and a changed example becomes a
  sketch. Build 13 asks, because the owner wanted it asked: see below.
- **How much the bar says in words follows the width of the window.** With one button
  more, the longest name of a board and "No port" no longer fitted at 1100 points. Under
  1240 File is its picture alone, under 1180 Focus is too, and under 1070 Debug and the
  name are short. Each width was looked at with the longest name, no port and "Exit
  focus".
- **A script names its files itself.** `open-file`, `save-as`, `save`, `new-sketch` and
  `file`, which presses the button. The window of Windows would stand in front of whoever
  uses the computer with nothing to answer it, so a script may show it only in a run that
  was started for that (`choose`, `LIYAB_SCRIPT_MAY_SHOW=files`).
  `tools/files-window.ps1` starts such a run and answers the window itself: it reads its
  name, its kinds of file, where it begins and the name it offers, types a name as keys,
  and presses its button.
- **The lessons say it.** The lesson on the bar at the top has a step for File, which
  opens the menu itself while Lia names its lines. The lessons on sketches and on the keys
  have one each, and Ask answers "where is the file menu".

## The menus (build 13)

The owner had used the twelfth build, and sent three pictures of the Arduino IDE: its Tools
menu, its Edit menu, and the menu of the right mouse button in its editor. "We need
something like this tools section. But we need a proper tutorial for these." And of Edit:
"so programmers still had the feeling of an arduino ide."

- **Two rows at the top.** The first has the mark, the five words File, Edit, Sketch, Tools
  and Help, and the three buttons of the window. The second has what is pressed all day:
  Verify, Upload, Debug, the board, the port, Focus and the voice. File is a menu among
  menus now, and no longer a button of its own.
- **A line is a picture, a name and its keys.** The menus are drawn by Liyab itself
  (`menus.rs`), so that a line can carry all three, be dim when it cannot be done, and say
  what it does when the pointer rests on it. One table holds every line: its name for a
  script, its place for a lesson, its picture, its words, its keys and its sentence.
- **Every way to a line is one way.** A click, its keys, a script (`do format`) and the
  menu of the right button all call `act` with the name of the line. So a lesson can ask
  for a line to be chosen (`did:chose format`) and see that it was, whichever way the
  student took. Keys pressed for a line that cannot be done say why in the bar at the
  bottom: "Nothing is selected", "There is nothing to take back".
- **Tools has what the Arduino IDE has there, in its order:** Auto format, Archive the
  sketch, Manage libraries, Serial monitor, Serial plotter, Board, Port, Get board info.
  Under them, what is Liyab's own: what is installed, and the three settings. A programmer
  and a bootloader are not there, because Liyab has neither yet.
- **Board and Port open a list beside the menu,** drawn with the same entries as the lists
  at the left, so a board looks the same wherever it is chosen.
- **Get board info opens no port.** It says what Windows read from the board when it was
  plugged in: the numbers of its maker, its own number, and which board Liyab takes it for.
  A port that is locked, or held by a monitor, can be asked about all the same.
- **Archive the sketch writes a ZIP file with no crate for it.** The files are stored and
  not pressed smaller (`edit::zip`): a sketch and its project are a few thousand bytes. The
  file has the date in its name, and a second one of the same day gets a number.
- **A menu is put away by the step after it.** A lesson opens a menu to show it. The next
  step closes it unless it opens the same one, and then it stays and does not blink.

## The text of a sketch (build 13)

- **What a menu does to the text is done before the editor is drawn,** in one place
  (`apply_edits`), and each thing is one step for Undo: a replace of forty places is taken
  back by one Ctrl+Z.
- **The bar that finds stands over the top right corner of the editor.** Every place is
  marked behind the text, and the bar says which of how many is shown. Replace adds a line
  to the same bar. Nothing is found while typing elsewhere: the bar is its own thing.
- **Auto format is rustfmt, and only rustfmt.** The sketch is handed to it on a thread, and
  what comes back is put in if the sketch was not changed meanwhile. A sketch rustfmt cannot
  read is left as it was, with the first thing rustfmt said. Format the selection tidies the
  whole sketch aside and takes over only the lines that were selected.
- **Rename follows the name, and Change all occurrences the letters.** A name made in a
  function is renamed inside that function only. A word of the libraries, or of Rust, is not
  renamed, and the window says why. Change all occurrences changes the word wherever it
  stands, in comments and between quotes too, and says so.
- **Copy for a forum** puts the sketch, or what is selected, between two fences that say it
  is Rust. It is what a student pastes when asking for help.

## The right button, and stopping at a line (build 13)

"And then this is what I want. When you right click it, it will show these things,
specially when you are in debug mode."

- **One menu for one word.** Where it is written, another name for it, the lines of Edit
  that a hand on the mouse wants, and a question to Lia. The word stands at its top.
- **While the simulator shows, its two lines come first:** Run to line N and Break at line
  N, named by the number of the line that was pressed. Beside the name at the top stands
  what the name holds at that step.
- **A line can be marked at any time,** with a click beside its number or with F9, and not
  only while the simulator shows: a student marks the line and then starts. A mark follows
  its line when lines are typed above it, and stays when the text changes.
- **With a line marked, Play hurries.** It takes a step every 0.09 seconds instead of every
  0.48: Play is then on its way somewhere. Without a mark it is there to be watched.
- **Run to this line leaves no mark.** It is for the stop that is wanted once.
- **A low window leaves Undo and Redo to Edit.** At 540 points of height the menu would be
  cut off at the bottom of the screen with them.

## Words that are offered (build 13)

The owner had typed `board.led.color(...)`, and the word is `colour`. "We should have
options there too for code suggestions for syntax, as not all will know the syntax at the
start."

- **What is offered comes from where the cards and Ask have it:** the source of the Liyab
  libraries, read once for a board (`suggest.rs`, `kit_guide.rs`). After a dot the list
  holds what the part before the dot can do, and the part is worked out from the sketch:
  `board.led` is a Light. Alone on a line it holds the names made above the cursor, the
  functions and fixed values of the sketch, the words of the libraries that stand alone,
  the parts, and a few shapes with their brackets.
- **Every word has its sentence.** The list is a place to learn what a part can do, not
  only a way to type less.
- **A text, a list and a number have words too** (Round 28, `plain.rs`). After `name.` the list holds
  `trim`, `contains` and `split`, after a list `sort_unstable`, `iter` and `first`, after an `Option`
  `unwrap_or` and `is_some`: 137 words for eleven kinds of value. What stands before the dot is worked
  out without a compiler: from the type that is written, from what the name was made from, from what a
  function of the libraries says it gives, through `if let`, `for`, `match` and the bars of a closure.
  Where that comes to nothing, nothing is offered. `length`, `append` and `substring` lead to the words
  Rust has for them. Every word stands in the table as a sketch writes it, and `liyab-check recipes`
  builds each of them for every board.
- **What may be there is asked first.** `let line = heard();` gives an `Option`, and after `line.` the
  words of the `Option` are offered now. Until Round 28 they were those of the line inside, and a sketch
  written with them did not build.
- **A word that is near is offered as the word that was meant:** what the same thing is
  called elsewhere, `color` for `colour` or `milsec` for the Arduino's `millis`, or one a
  slip of a key away. It is marked "did you mean this?", and putting it in says so in the
  bar. (Until build 14 the libraries said `colour`, and it was `color` that was put right.)
- **Tab or Enter take the chosen word, and only while the list is open.** Otherwise Tab
  moves the selected lines in, as before. Esc puts the list away, and it goes by itself
  when the cursor is somewhere else.
- **It is not a compiler.** It knows the libraries and the names of the sketch, not the
  types of everything. What it cannot work out it does not offer.
- **What the compiler proposes is put in with one press.** When rustc gives a replacement it
  holds for likely, the card about the error shows it above what the error means, with the
  button. The change is exactly the one the compiler named. Since 23 December the card shows
  the whole line, as it stands and as it will, and says who proposes it: the compiler, or Lia,
  who has a line of her own where the compiler has none or one that leads astray.

## How a thing is done (build 13)

"Lia's response on my code queries are sometimes not related, and does not help me on my
task."

- **A question about how is answered with lines.** 42 notes are recipes
  (`answers/recipes.toml`): the lines that do the thing, written with the Liyab libraries,
  and a few sentences she says. `liyab-check recipes` builds all of them in one sketch for a
  board, so a recipe that does not build cannot be offered. They build for all ten.
- **The lines are put where the student says.** "Put it in the sketch" puts them under the
  line of the cursor, as far in as that line stands, and one step further in under a line
  that opens a block. With no cursor placed it asks for a click first. It never guesses.
- **A recipe comes before the card of a part only when the question is nearly its words.**
  "How do I sweep a servo" gets the sweep, and "servo" still gets the servo.
- **A number in a question says how much, and not what.** "Blink 3 times" asks about
  blinking a number of times.
- **A word that is nearly a word of the libraries is answered with that word,** in a line
  she says: "That word is written another way in the Liyab libraries."
- **An answer is laid out by what it is:** lines of a program in the colors of the editor
  with their buttons, the words of a part in groups by what they are for, the steps of the
  simulator as rows with their line numbers.

## A new sketch, and changes that are asked about (build 13)

"We should also have popups if we want to save our code. And also we need a basic
placeholder at the start of the sketch like how Arduino IDE does it. No real code yet."

- **A new sketch is the bare frame.** Until the twelfth build it was the blink: the research
  had found that a beginner should see something work at once. The owner wants what the
  Arduino IDE gives, and a person who starts a new sketch has most often come to write their
  own. So the frame has the lines every program needs, the board started, and two comments:
  what is written here runs once, what is written here runs again and again. The blink is
  one press away, as the first example and as a kind of new sketch.
- **Liyab asks before changes are lost.** Until the twelfth build it never asked: a changed
  sketch was saved by itself, and a changed example became a sketch. Now a small window asks
  when another program is about to take the editor or the window is closed: Save, Do not
  save, Cancel. The program of a lesson is the lesson's, and is let go as before.
- **A sketch can be renamed, copied and deleted from the list.** What is deleted goes to
  the Recycle Bin of Windows, with no window of Windows in between: Liyab has asked already,
  in its own words.
- **The lists at the left are drawn alike:** an entry with a picture, a group with its
  count, small marks for what a thing needs. The Tools list says "your user folder" where
  the folder of the person begins: it is shorter, and no picture of it shows a name.
- **A lesson can be left at any step,** by the door beside Back and Next. What was in the
  editor before the lesson is put back.

## Files beside a sketch (24 December)

"Usually with the data folder, so if this is the same here with Rust, lets make an easy option to
generate a data folder for that specific project, so users can make also other file types
everywhere."

- **A sketch stays one file of Rust, and other files can lie beside it.** `light.rs` has
  `light-data`. A page, a style, a script, a table, a text or a picture is no Rust, and reads
  badly inside it.
- **They are built into the program.** Liyab copies the folder into the hidden project of the
  sketch as `data`, and plain Rust takes a file in: `include_str!("../data/index.html")`. In the
  Arduino IDE the folder is a second upload, with a tool of its own, into a small file system on
  the chip, and a program that finds it empty shows nothing. Here nothing can be forgotten: a
  file that is missing is said by the compiler, before the board is touched. What this gives up
  is a file that changes while the board runs, and Ask says so.
- **Nobody has to know the line.** The small plus beside the name of the sketch asks what the
  file is, gives it a name that is free and a beginning that works. The file opens in a tab, and
  "Put it into the sketch" writes the line below the last `use`.
- **A tab is a file, and the sketch is the first of them.** A sketch with no other files shows
  only the plus: most never need more.
- **What is typed into such a file is saved by itself,** a second after the last key and before
  anything reads it. The sketch is saved when a person says so. A file beside it has no window
  that asks, so it must not be able to lose anything.
- **A file that gets another name keeps its line.** The name in the sketch is changed along with
  it, and the bar says on which line. The constant keeps its name, because the rest of the sketch
  says it.
- **Everything that moves a sketch moves its files:** save as, rename, duplicate, delete, pack
  for sending, and an example or a lesson that becomes a sketch of one's own.
- **The compiler's words about a file are put into a student's.** "couldn't read
  `src\../data/home.html`" is a path in a project nobody has seen. Lia says that no such file is
  beside the sketch, or names the one that is nearly called so, or puts `../data/` before a path
  as the Explorer shows it. Before this she said that the port was gone: the words of Windows for
  a cable that was pulled and for a file that is missing are the same.

## She says it, asks which one, or says that she does not know (24 December)

"Lia must also learn when to ask for clarification rather than confidently guess."

- **Three replies in the place of two.** Until now a note was said when two marks were met, and
  everything else got "I have no note on that yet", also where the right note was the next best
  one. Now every sign is weighed into one number, how probable it is that a note helps
  (`tutor/decide.rs`, study 31). Sure, she says it. Fairly sure, she asks "Which of these do you
  mean?" with up to three notes, each a row with a picture of what it is about. Else she says
  that she has none, with what is nearest.
- **"None of these" is one of the answers.** It says that she has no note, and the question is
  written down on this computer like any other she could not answer.
- **A question may lean on the one before.** "How do I use it?", "I don't get it", "show me an
  example": alone, none of them says what it is about (`tutor/goes_on.rs`).
- **Taglish is read as English.** A question like "bakit ayaw gumana yung servo ko" is how the
  students this was made for write. Its Tagalog words are read as English ones before anything
  looks at it (`tutor/taglish.rs`). She answers in English: her voice and her notes are.
- **A word is not put right unless it is wrong.** A word of English, the name of a part and a name
  out of a program are what they say.
- **What no note says may be in a lesson.** She has 405 lessons, and until now she only named one when a note pointed to it. Now
  the lesson that speaks of the thing stands beside the notes she offers, as a row with the picture of the lessons, and opens at
  the step that does. When no note is near, she says so and names the lesson: "I have no note of my own on that, but one of the
  lessons speaks of it." The step is not read out as an answer: it is a piece of a demonstration, and by itself it gives what was
  asked in 28 of 100 (`tutor/in_lessons.rs`, study 31).
- **Who asks to be taught is offered lessons,** up to three of them: "teach me interrupts", "a lesson on MQTT".
- **What is said to her and asks nothing is answered in kind.** "Hello", "thank you po", "it works!", "pagod na ako", "tell me a joke":
  she said that she had no note on it. Now there are 41 occasions with 60 things she says, each recorded, never the same one
  twice running, and four manners for them: greeting, glad, caring, playful (`tutor/small_talk.rs`). It is matched whole, so that
  no question is taken for small talk; of 28,770 gathered questions ten were, and rightly.
- **A question keeps its answer, however politely it is put.** "Hi Lia, how do I blink a light? thank you po" is read without the
  manners round it.
- **A sum is worked out.** "3.3 V / 10 mA", "0x1F in decimal", "how many ms in 2 minutes", and "7 / 2" with the word that in a program
  it is 3 (`tutor/sums.rs`). Only what is a sum and nothing else.
- **The compiler's own line is known without its number,** for whoever copies an error and leaves the number out
  (`explain::code_of`, held against what the compiler wrote for 1,738 wrong sketches).

## She reads a note with the question, and looks at the board (25 December)

- **Two readings before she speaks.** The signs say that a note is about the same thing. They do not see that it leaves out what was
  asked. So a second network, the judge, reads the question together with each of the first four notes, and a line weighs its word
  beside theirs (`tutor/decide.rs`, `hear_the_judge`; [study 32](research/32-what-people-ask.md)). Without its file, or with
  another judge than the line was fitted with, the net decides alone, and `liyab --version` says so.
- **She thinks beside the window.** An answer takes a fifth of a second and up to one on a busy laptop. It is worked out in a
  thread of its own, and the window goes on moving (`Pondering` in `app.rs`). A lesson that is opened meanwhile lets it go.
- **What is offered shows how it begins.** A row under "Which of these do you mean?" has the first sentence of its note under the
  title. The whole of it is told at the left of the panel when the pointer rests on the row, and not under the pointer, where it lay over
  the rows below. In a low window the titles alone stand there.
- **An order belongs to the coach, a question to the notes.** "Toggle the lamp now and then and poll a button" wants to be asked for the time, and
  so does "how do I read a sensor" for its name. "How do I change the baud rate" wants a note (`gives_way` in `tutor.rs`).
- **A question about a pin is answered by the board that is chosen,** and not by a note: "what is pin 5", "where is ground", "which pins
  can I use", "which pin for the button" (`tutor/pins.rs`). Its map stands in the answer with that pin lit. A question is taken only
  when every word of it belongs to a question about a pin: "my sensor on pin 5 does not work" goes to the notes.
- **An error on a line is asked of the error.** "Error on line 12" got the words of the debugger. It gets the error that is open now, or
  the advice to press Verify first.
- **A question about Liyab itself has a small judge of its own.** "The animations are annoying", "our teacher wants to use this for 40 students":
  nobody outside asks such things, so the questions she learned from hold next to none, and the signs and the judge were sure in one of
  five. For each of 99 notes of the window there is one line through the numbers of the encoder and one line for "none of these", 43 KB in
  all (`liyab_sense::Subjects`, `tutor/in_window.rs`, [study 36](research/36-what-nobody-outside-asks.md)). Where the others are not sure, its
  note is said from 0.45 on. A note they were very sure of does not give way to it. Below it stand word patterns for the same things (`when`
  in `answers/window.toml`).
- **Bisaya is read as English,** as Tagalog is (`tutor/taglish.rs`). A sentence decides which of the two it is, for they share many
  words and give some another meaning.
- **A language she does not read is said to be one.** Spanish went through as if it were English, and "calor" was read as "color". She
  names the language, says what she reads, and offers what the names in the question lead to (`tutor/languages.rs`).

## The panel of Lia on a laptop with 768 rows (28 December)

Most students of this course sit before one, and so does its author. The panel has room for some forty letters and twenty rows there.

- **Lines of a program are broken where a person would break them** (`fit_code.rs`). A remark that does not fit behind its line goes above it, as far
  in as the line stands. A long line goes on four letters further in, behind a comma, a bracket or the names of a closure. Broken at the edge,
  the rest had stood at the very left and looked like a line of its own. What is copied or put into the sketch stays as it was written.
- **What she says is shown whole when that takes no more height** than a page with its arrows, and else it stops at the end of a sentence or at a
  comma, and not in the middle of a thought.
- **The three quick questions give way to an answer** in a low window, so that "Put it in the sketch" is in sight. An error that is open and
  the hint of a step stay.
- **One way to say "it goes on below"** for the menus, the lists and her panel (`widgets::more_below`): the last line fades, and an arrow stands
  in a band of its own under it. The handle of a scroll bar runs in the margin, and not over the last letters.
- **`main` is not offered while somebody types.** The chip calls it, and nobody else.
- **The title of a lesson is never cut off.** In the list its row grows by a line, and in the panel it takes two rows of smaller letters in the
  same height. "Debug mode: stop …" and "Step through: watch a …" said too little to choose by.
- **What is spelled for the voice is written for the eye** (`for_the_eye.rs`). She reads "press Alt with F twelve", and the caption shows Alt+F12, as
  the menus do. The table has a row for each name and each word of a program; keys and single letters go by a rule. The recordings are made of
  the words as they stand in the lesson, so those stay.
- **The remarks at the top of an example fit a window of 1366 columns:** 87 letters with both panels open.

## Where an answer comes from (26 December)

She is asked many things that no note can answer, because there are a hundred of a kind: the wires of a part, a word of Python, the memory of a
chip. Those stand in tables, and a rule finds the row. The rules are asked in this order, and the first that answers is heard:

| What is asked | For example | Read by | Written in |
|---|---|---|---|
| help with the error that is open | "fix my code" | `bare.rs` | `explain.rs`, `explain/more.rs` |
| nothing: a greeting, a sigh | "pagod na ako" | `small_talk.rs` | itself |
| a sum | "3.3 V / 10 mA" | `sums.rs` | |
| what letters stand for | "what does SPI stand for" | `letters.rs` | itself |
| a word that has no note of its own | "stack vs heap" | `terms.rs` | itself |
| something to work out | "what resistor for a red LED at 5 V" | `formulas.rs` | |
| an error by its number or its line | "E0382", "Brownout detector was triggered" | `explain.rs` | `answers/codes.toml` for the makers' words |
| a note by its own title | the buttons under an answer | `tutor.rs` | `answers/*.toml` |
| what a chip or a board has | "how much RAM does the ESP32-C3 have" | `facts.rs` | `answers/chips.toml` |
| a part, its wires and its code | "how do I connect an HC-SR04" | `wires.rs` | `answers/wires.toml` |
| a thing to make | "how do I make a line follower" | `projects.rs` | `answers/projects.toml` |
| something in this window | "how do I zoom in" | `window.rs`, and in other words `in_window.rs` | `answers/window.toml`, `answers/in-window.bin` |
| a word of another language, a form of Rust | "digitalWrite in Rust" | `syntax.rs` | `answers/syntax.toml` |
| a pin of the board that is chosen | "what is pin 5" | `pins.rs` | `boards.rs` |
| a small program with the values out of the question | "blink every 200 ms, five times" | `coach.rs`, `requests.rs` | itself |
| a wish: when this happens, do that | "beep when somebody comes near" | `wishes.rs`, `follows.rs`, `counts.rs` | `answers/wishes.toml` |
| everything else | "why does my sensor jump" | `decide.rs`: the signs and the judge | `answers/*.toml` |

- **A rule takes a question only when every word of it belongs to that rule.** "My board will not flash" has a word for the memory in it and asks for
  something else. Each rule has its list of words that say nothing by themselves, and one word outside the list sends the question on.
- **A rule gives way to a note that names this very question as its own** (`belongs_to_another` in `syntax.rs`). The note was written for it.
- **A new rule is asked all the questions of the bank first,** 85,798 in some thirty seconds (`liyab-check ask-each FILE --by-rule`), and what it takes is read.
- **A board that is named is the one that is meant,** whatever is chosen at the top. "ESP32" alone may be the chosen one or the plain one, so she tells both.
- **Figures and names of pins are shown and not said.** The recording is an opening ("That stands in the datasheet of the chip"), and what
  belongs to this board stands below it: wires in the colors people take for them (`wiring.rs` in the app), a small table with ticks and crosses, the steps of a
  calculation with the number to take in a frame, and a resistor with its bands (`table.rs`).
- **What was asked for stands first.** The number to take, then the resistor as it looks, then the steps to it: in a window of the usual height the steps
  alone would fill the panel. What can be worked out twice is worked out twice: `tools/lia_formulas.py` draws values, works them out from the formula and
  holds her against it.
- **Everything that can be built is built:** 358 programs in notes, cards and projects, for an ESP32-C3 without a warning when this was written
  (`docs/TESTS.md` says for which other boards).

## She puts a small program together (27 December)

"Turn on the pump for 10 seconds when the soil is dry." There are 36 things that set something off, 25 that can be read and shown, and as many
to be switched, sounded and moved: nobody can write a note for every pair. So each piece stands once in `answers/wishes.toml`, with its words, its
lines and its wires, and `tutor/wishes.rs` takes a wish apart and puts its program together ([study 34](research/34-when-this-happens-do-that.md)).

- **Every word has to be known.** One word more, and it is another wish: then the notes that come near are shown as before. A word with two
  meanings sends it on as well ("flash the memory", "a ring of lights", "a current sensor").
- **A moment, a state and a level want different loops.** What is done at a press is done once. What goes with an open door ends when it is
  shut. "Dark" and "hot" need two limits, a little apart, or a light at dusk flickers.
- **What follows something, and what is counted,** have files of their own: a knob sets how bright a light is (`wishes/follows.rs`), "count the
  people that walk past and show it on the OLED" (`wishes/counts.rs`).
- **A pin that is named is kept,** beside the part it was named with (`wishes/pinned.rs`). Where the board cannot do it she says so and takes the
  pin of the examples. A board that is named is the one that is meant.
- **What was not said and has to be something stands under the program:** which number is "dark", how long a flash is, that the relay switches at
  a high pin. Each is a value in the program with a name, so that it can be changed.
- **The program comes before a note that is only near.** A note that names this very wish as its own question says the same in better words, and
  is heard. Any other note stands first below the program.
- **It goes into the sketch that is open.** A program with a loop of its own is taken apart: what makes the parts goes before the loop, and what
  is done goes into the loop that is there (`slips/put_in.rs`). At first it stood there as a second loop, and Liyab warned of its own answer.
- **A light that blinks is not asked about** (`coach/lights.rs`). "Blink every second" says all that matters, and what was taken for granted
  stands beside the program.
- **They are built, and have not been run with the parts.** `liyab-check recipes` builds 688 of them for each of ten boards without a warning.
  Every wish cannot be built: there it is each cause with one deed of every kind, each reading at each place, and each input with each output.
- **What she leaves:** two causes at once ("dark and somebody is near"), a number that is kept over a restart, a picture on the OLED, a strip of
  lights. These go to the notes.

## She goes on from what was asked (28 December)

A student who has asked about a servo asks "can I use two" and "it shakes", and says the name no more. Until Round 25 she saw the answer before,
and not the question. ([Study 37](research/37-a-question-goes-on.md); `tutor/conversation.rs`, `tutor/next.rs`.)

- **Every answer knows what was asked,** what it goes on from, and which notes were said. A thank you between two questions hands that on. Over the
  answer the window says "goes on from ...", so that a wrong guess can be seen.
- **Something is wanted of the last answer:** more, shorter, simpler, an example, the whole code, each line, the wires, the parts, another pin,
  faster, slower, another board. A small judge knows 27 such wishes (`answers/goes-on.bin`, 12 KB, one line through the numbers of the encoder for each),
  and a few more are known by a word or two. The answer is worked out: longer waits in the same lines, the pins of the other board, the projects that have
  the part in them.
- **Something new is asked of the same thing.** The question is read by itself and behind the one before it, and the surer reading is taken. What names
  nothing counts little by itself. A question that stands by itself is never dragged along.
- **A question that names its own thing stands, whatever was spoken of** (Round 27). "Is the board broken", after a word on an LED, comes near to
  "is it broken" in the table of the LED. Where a note is surer than 0.95 of the question alone, and the row says nothing of a thing that is named, the
  note is said. "This software", "this step" and "this wire" point at the window and at the table. What is held to that is a check with no list of right
  answers: 201 questions are asked alone and behind another one, and the two answers have to be the same (`tools/behind_another.py`).
- **What a thing is asked next is nearly always the same,** so the usual questions stand in `answers/next.toml` under their thing, with "it" in the
  place of the name, and are compared only with each other. The nearest of a dozen is right from 0.72 on. A question that names the thing is read the same
  way, from 0.8 on, where no note is surer. The cards of the parts offer the first two as rows.
- **A row that is pressed stands by itself,** a build that failed comes before "it does not work", and a wish ("make it move") never gets the answer to a
  trouble ("it does not move").

## The kinds of question a class asks (28 December)

Somebody with a part on the table types five words. The notes are written for whole questions, and on the first reading of three lists of a lab class she was right at once in 49, 51 and 58 of 100. So the usual kinds have ways of
their own now: the part is taken out of the question, and what is left is one of a few dozen patterns. ([Study 38](research/38-the-first-hour.md).)

- **What a part is** (`tutor/about_parts.rs`, `answers/about-parts.toml`): for 111 parts how it works in a few sentences, and a small table of its kind, supply, current, use, what it looks like, and what can stand in its place.
- **What measures a thing** (`tutor/measures.rs`, `answers/measures.toml`): 47 things, from smoke to the turning of a wheel, and the parts that notice them.
- **Two parts in one breath** (`tutor/pairs.rs`): "servo and button code". What one tells and what the other does are two short phrases, and `tutor/wishes.rs` makes the program of the wish they form. Where a note tells what two parts are
  mostly joined for, that is said. Else both cards are shown, and how two programs become one. A part and Wi-Fi are read the same way.
- **My best guess.** A note that is nearly sure, from 0.65 on, is shown at once with an amber mark, and the others stand below it. Under that bar she asks which one is meant.
- **The library and the pins of a part** by its name: "which library for a stepper", "which pins for the RFID" (`tutor/wires.rs`).

## What people type (29 December)

Most of what is typed into a search box is no sentence: "esp32 uart code", "raspberry pi pico interrupt pins", "dht11 not working with esp32". A search by meaning is weak there, so a rule reads it first.
([Study 39](research/39-what-people-type.md).)

- **A subject** (`tutor/subjects.rs`, `answers/subjects.toml`): 153 of them with some 800 names. Each has a note that says what it is, one that shows how it is used, and others for a word beside it: pins, not working, range, speed,
  current, resolution, library. It answers only where every other word is one of asking, a board, or one of those. A note that declares the very question goes first.
- **The board beside a question** says where and not what, so it is left out before a fault is compared (`without_the_board` in `tutor/next.rs`). "Without Arduino" keeps it.
- **The rows of what is asked next, spelled out** (`answers/next-spelled.bin`, 11 MB): each with the names of its things, 14,700 short sentences, searched by what they mean. From 0.84 on such a row is her best guess, from 0.9 on she says it,
  and from 0.76 on it stands among the choices. The card of a part, its letters and what measures a thing go before a guess.
- **Who asks calmly gets no row on a trouble.** "Esp32 transistor switch" is not answered with a transistor that does not switch.
- **A word of Rust and one more** ("rust closure move"): what she knows of the word is her best guess, where the word is not too wide.

## Kinds that got a table (29 December)

A second pool of such questions showed kinds that no note can hold, because each of them has thousands of pairs. ([Study 40](research/40-a-harder-search-box.md).)

- **A list of things** (`tutor/beside.rs`, `answers/beside.toml`): 1,173 entries, each with one line on what it is and mostly one on when to take it. 966 are parts, boards, tools, buses, languages and terms of the trade (torque, aliasing, a Schmitt trigger), and 207 are words of a program, with `code = true`. Four kinds of question are answered from it.
  - *Two things against each other:* "BME280 vs DHT22", "should I take a relay or a MOSFET for a pump". Both sides have to be names of the list, or one of them a name she has never heard, which she says. A side may lend a word to the other one ("analog vs digital servo"), and what it is for may stand behind it.
  - *Two words of a program:* "Rc vs Arc", "u8 vs i8". Many of them are everyday words ("box", "some", "match"), so they are read only among themselves, and only where no note speaks of both.
  - *One thing alone:* "what is an IGBT", "varistor". This is asked where no note is sure and there is no card of the part. And when she has an answer that names another thing than the one that was asked for, the line from the list takes its place and the answer stands below it: "what is a MAX31865" had come to a light matrix with a MAX7219.
  - *Below a refusal:* "how do I use a TB6600" has no answer, and what a TB6600 is and when to take it is shown under "I have no note on that yet".
  A language or a board beside the name is left out: "Arduino Rust vs C++". A note that was written for the very pair goes first.
- **Does it work at all** (`test` in `answers/about-parts.toml`): how to find out whether a part is broken, for 136 parts, mostly with a multimeter. "Relay not working" and nothing more gets it as her best guess.
- **What a board can bear** (`tutor/boards_asked.rs`): 19 facts more for each chip in `answers/chips.toml`, such as what it may be fed with, how long it lasts on a battery and whether Linux runs on it, and 23 forms of question that lead to a note and show the facts of the board below it.
  Boards that Liyab does not list have a table as well.
- **A question about Rust in its plainest form** (`plain_form` in `tutor/syntax.rs`): words that mean the same become one word, and what says nothing falls away, so "how to append to a vector in rust" and "rust add item to vector" are both "add vec". Names that are only meant beside the word Rust begin with it in the list.
- **A word she does not know makes it a guess** (`near_by` in `tutor/wires.rs`, `about_parts.rs`, `subjects.rs` and `syntax.rs`): one or two unknown words beside a part, a subject or a word of Rust. It comes last, after every note that is sure or nearly sure.
- **Another Rust** (`tutor/another_rust.rs`): the game and what iron gets in the rain. She says which one she knows.

## A strip of lights (30 December)

- **`Strip` is the 39th library.** `Strip::new(PIN_A, 8)`, then `color`, `fill`, `clear`, `turn`, `brightness` and `show`, and
  `rainbow(degrees)` beside it. Everything before `show` only changes what is kept on the board, so all lights change at once. A
  sketch that tells a strip its colors and never shows them is told so before it goes to the board.
- **The pulses are made by what each chip has for them.** RMT on an ESP32, a small machine of the second PIO block on an RP2040, and
  on an STM32 the counter of its clock with interrupts held for the length of one light. The words are the same on all of them.
- **An effect is a row of a table.** `answers/strips.toml` has each of 25 effects once, with the words that ask for it and its lines.
  How many lights there are, their colors, the pin and the pace are read out of the wish and put in. As with every wish, a program is
  given only where every word is known.
- **What an effect does is looked at, not believed.** `tools/lia_strips.py` runs each of them on this computer with the `Strip` of the
  kit and a wire that writes down every picture: a running light has one light in each picture, one place farther than before. The
  verifier does so in every run. No strip has been lit by it, and no pulse measured.
- **What will be seen stands above what is said.** The pictures of that run are in `answers/strips.bin`, and the window draws the strip
  with them over the program, in the colors and at the pace of the wish. So a student sees what sixteen lines do before a strip is
  bought. With calm chosen in the settings it stands still at the picture with the most light.

## Kinds, pins and years (30 December)

- **"Types of capacitors" gets a table.** `answers/kinds.toml` has 92 groups with their kinds: what each is like, and what people take
  it for. She says one line over all of them, so a new group needs no recording.
- **"Arduino Uno pinout" as well.** The boards that Liyab builds for have their map, and a part has its wires. For the Uno, the Nano,
  the NodeMCU, the 555 or a 2N2222 there is `answers/pinouts.toml`.
- **The book of the parts has three rows more:** how many pins a part has and which, how long it lasts, and how exact it is.
- **"Ohm's law practice problems" gets one to solve.** `answers/exercises.toml` has 27 subjects. The problem stands there without its
  answer, "The way to it" shows each step, and "Another one" goes on. The way is worked out by the same formulas that answer a question
  with numbers in it, so no result was typed by hand.
- **A first course in electronics is calculated** (`tutor/formulas/electronics.rs`): the beat of a 555, the gain of an op amp, what a coil
  and a capacitor swing at, decibels, the turns of a transformer, the wire for a current, how fast a robot rolls. Each step stands there.
- **A finger's width of room is used for what helps.** In the lowest window her words fill the panel. When she has no note, the lessons
  and notes that come near stand before her words there, and behind them where there is room.

## A bank of answers, and who speaks (30 December)

142 questions out of search boxes that she had missed were read one by one. For 72 of them nothing was written that answers them, and no
way of finding helps there. A note takes a quarter of an hour, so the hole could not be filled by hand
([study 41](research/41-why-she-misses.md)).

- **`answers/known.tsv` holds some 91,000 short answers, asked in 128,000 ways.** The teacher wrote them: to 900 subjects, and to questions as
  people typed them, 10,832 of these to whole questions ("how do I know if my relay is bad"). Then it read each of them twice more with a strict eye, and only what passed both readings is here. A third reading of all of them found one in forty
  to mend or to leave out. 1,893 have a small
  Rust program that was compiled and run, and what it printed stands with it.
- **A question finds the stored question that asks for the same** (the pattern is PAQ, Lewis and others, 2021). The numbers of the encoder
  give the six nearest. Near is not the same: "esp32 monitor speed" lies beside "esp32 clock speed". So a small net with 35 signs, which are how
  near they lie, the words, the names and figures, what is asked for, and whether it is a subject of hers at all, says how probable it is
  that both want the same (`training/known.json`, `tutor/known.rs`). It learned from 29,106 pairs which the teacher had read twice.
- **One arbiter at the end, `weigh_in`.** How often each kind of answer was right was counted on 456 questions
  ([the table](research/round28/how-far-to-trust.tsv)): her cards with wires 98 of 100, sure notes 89, guesses 60, the short sheets half the
  time. The bank may speak where she asks back, stops, guesses, or answers with one of the weak kinds. It never takes the place of a card, a
  sure note, a program or a sum. A card that was only a guess stays, and gets the words of the bank below its own.
- **It has its say once, after the talk.** Whether a question goes on from the one before is told by her own answers alone.
- **She says one of six lines aloud,** and the answer stands below it. 91,000 answers have no recording.
- **Who reads of `digitalWrite` is one press away from Rust.** Where an answer names a word of the Arduino language, a row leads to the line of
  Liyab. For questions that do not ask about Arduino such answers were written again in plain words, or left out.
- It costs 32 MB in the program and some 15 milliseconds for a question.

**A second net weighs the new notes** (`training/decide-new.json`). The first one had only learned from notes that were graded many times. That
no graded question lies near speaks against such a note, and says nothing about one that was written yesterday: where a new note helped, it
said 0.04. The second one was taught with the grades of a part of the notes hidden, after DropoutNet (Volkovs, Yu and Poutanen, 2017), and
says 0.62 there. Notes with a history keep the first one, so nothing that was right before has changed.

**A whole sentence is not a search word** (`tutor/heart.rs`). "How do I connect an LED to my ESP32 without frying it?" lies near no question
she remembers, and she asked "which of these do you mean", with the right note first. Three things happen at a sentence now, at the very end
and never inside a talk:

- **It is read once more by its heart,** "how to connect led to esp32". Words that lead up to a question go, and clauses that only say why, when
  or for whom. What that finds is shown only when she is sure of it, and as a guess, for something was left out.
- **The first of her choices is shown as her best guess,** with the others below it. Who writes a sentence has said what he means. Two or
  three words still get the choice.
- **She guesses at nothing that is not of her world.** A line over the numbers of the encoder (`training/hers.json`) tells a question of a student
  from one about a shirt button, and it has to be surer where a word stands in the sentence that is in none of the stored questions.

An alarm of the house that goes off is no matter of electronics. She says to go outside first (`small_talk.rs`).

## One choice over all that is stored (1 January)

Her notes and the bank each had a door of their own, with bars that were set one by one, and what came to the first door was said. For 4,800
sentences of a class everything that could have been said was graded: something that is stored answered 89 of 100, and what she showed answered
44 ([study 43](research/43-what-is-stored-and-what-is-chosen.md)).

- **All candidates stand side by side** (`tutor/known/sentences.rs`): the six stored questions that lie nearest, be they of the bank or of a
  note, her own first three notes, and what she would say. The numbers of a whole sentence take one step towards the short question in it first
  (`answers/sentence-step.bin`).
- **The judge reads each of them with the question.** It is the network that Round 21 brought in, taught anew on sentences, on typed questions
  and on lines of the bank, with some of every older lesson mixed in, for without them it forgot what it had known of the window.
- **One small net says how probable it is that a candidate answers** (`training/sentences.json`, 40 signs, 8 units). From 0.4 on it is shown, and
  from 0.25 on it stands on a row.
- **Said for sure is only what two voices agree on:** this net from 0.6 on, and the older voice, which is her own net with its graded questions for
  a note and the judge of short questions for a line of the bank. Everything else that is shown has the words "my best guess" over it. With this net
  alone she was sure of 105 wrong answers at 628 questions out of forums. With both it is 22.
- **Where two are nearly as probable, a note goes first.** It has her voice, a lesson and rows, and a line of the bank has not. And a note that was
  sure stays, unless something is clearly better.
- **What is more than words stays out of it:** programs, wirings, tables, the look at the open sketch, small talk, and a plan that somebody
  wished for.
- **An answer that holds in C or with Arduino says so** in its first words, counts for less where nobody asked for that, and has rows to the same
  in Rust (`tutor/known/in_rust.rs`).
- **A sure note that leaves out a telling word of the question** gets the line of the bank that has it below, in a frame of its own (`noted`).

Between her own net, which knows the graded questions near by, and the judge, which knows language, a second small net gives each its weight
(`training/judge.json`, `Second` in `tutor/decide.rs`): it sees how near a graded question lies. Its numbers are kept on the scale of the line
that stood there before, for the talk has some twenty bars on that scale.

All of these nets have one form, `decide::Net`: signs brought to their middle and spread, one layer of units, one number.

## A request with details (1 January)

"Turn the servo to 45, wait 2 seconds and go back to 0" names a part, and the note on that part leaves out all that was wanted. Such a request has a
small grammar: something that sets it off, something that is done, numbers with their units, an order, and a place where it is shown. It is read by rules, before any
note is looked at (`wishes::in_detail`), and every word of the sentence has to be known to one of them. Where one is not, there is no program, and the old way goes on: a
program that leaves out half of the request looks like an answer and is none.

Each kind has a file under `tutor/wishes/`: `turns.rs` for a servo, `in_order.rs` for steps, `screens.rs` for a display, `shown_too.rs` for a display beside everything
else and for several parts in one sentence, `colors.rs` and `matrix.rs`. What was understood stands in the title ("When it is hotter than 30 degrees, the fan runs, with
the number on the LCD"), so that a misreading is seen at once.

The words "using the Liyab library" say what a program is to be written with. They are taken off before the question is read (`tutor/with_the_library.rs`), unless the
library is what is asked about.

A program that was asked for stands above its wires. On a screen of 768 rows it had been out of sight, below the picture of the wires.

"ESP32 uart code" names a subject and no part. Whoever writes "code" gets an answer with lines or with an example to open: a card with only words on it counts for less
there, and a note can name its example (`example = "..."` in the notes).

The pins are those of the board that is chosen. Behind the four spare ones come those that other parts use, and then any that nothing hangs on, so a keypad with its eight
wires and a motor fit on an ESP32-C3 Super Mini. Where none is left there is no program. A test holds every program against the pins of each of the ten boards.

People write such a request in everyday words, and with some that no list has: "press the button and the relay turns on for 2 seconds and then shuts off", "a PIR doggy door with a
servo". Where the strict reading gives nothing, a looser one looks for three things wherever they stand: what sets it off, what is done, and how long. It puts them into one plain
sentence, "turn on the relay for 2 seconds when the button is pressed", and that goes the strict way (`tutor/wishes/heard.rs`). So there is one place that writes programs, and the title
says what she understood. Up to three words may be strange to her, and she says which ones she left out. A phone, a web page, a "not", or a part that the program would not have: then she
does not guess. What nobody has said she puts in and says so ("For how long you did not say: 5 seconds stand here").

Steppers (`steppers.rs`), the two directions of a motor (`motors.rs`) and several buttons, knobs or typed words (`by_hand.rs`) have files of their own. So have what is told from the computer (`typed.rs`), two keys for one thing (`two_keys.rs`),
and lights, moves and displays that are more than one part switched on and off (`more_ways.rs`). An RGB LED that is named gets three pins of its own in every one of these programs, and the light of the board keeps its own way.
Before any of them reads a request, three ways to say it are put right that each of them would read wrong (`reworded.rs`, `as_it_is_meant`): a servo that presses a button is not set off by one, "turn both off after 5 seconds" is how long
they are on, and the name of an Arduino library stands for its part. What sets a thing off is never left out, a time behind "more than" belongs to the cause, and what is switched on for a while is switched off again, each thing of it.
Who names one part and what it shall do gets the wires and the lines of that part below an answer that is words alone (`known.rs`, `with_its_lines`).
Which of them has a program for a request is asked without the network (`liyab-check ask-each FILE --by-request`), so a table of thousands of requests takes a minute. What they know was taken from titles that
people wrote, and a stepper is either the small one on four pins or one behind a driver, where somebody names an A4988 or a NEMA.

Before a program is given, the numbers of the request are looked for in its lines: "10 seconds", "5 times", "45 degrees", "60 percent" (`tutor/wishes/read_again.rs`). A number may be shared out, as 30 minutes into 5 and 25, and may come
out of a loop that waits. Where one is missing, "Not in these lines yet: 3 times" stands above what she says of the program. This look knows nothing of the rules that wrote the program, so it also holds for rules that are written later.

What no board can tell is not guessed at: when the rain stops, what the voltage of an outlet is, a photo on paper (`tutor/elsewhere.rs`). Each is known by its form, and
"tell me when the rain stops" is still a rain sensor.

## The chats (1 January)

Every question is kept with its answer, so that it is found again after a restart. **History**, at the top of Ask, opens the page: by the day, with a search, a bin beside each
chat, and Undo for twelve seconds. Two small arrows over an answer go to the one before it and the next one. Under an answer stand **It helped** and **Not this**.

They are lines of JSON in `chats.jsonl` in Liyab's home, one for each question, the newest last, 3,000 at the most. A new one is only added, so that a computer that loses
power loses one at most. What is written down is the answer itself, and not the question alone: a newer Lia may say something else, and what somebody looks for is what he
read. Nothing is sent. **Save a copy** writes text to read, or the lines themselves where the name ends in `.jsonl`, for whoever wants to hand them over:
`tools/from_chats.py` makes a list of them that she can learn from, with addresses and long numbers taken out.

Whoever does not want it takes the tick from **Keep my chats**, and **Delete all** deletes the list of unanswered questions as well.

## The serial monitor holds still (25 December)

Some 140 of 20,161 gathered questions ask for four things it did not have. They are four small buttons beside the one that opens it
(`ui_serial.rs`), there as soon as a line has come:

- **Hold** keeps the lines and the graph as they are, to read them. What comes meanwhile is counted and kept.
- **The time** of day before each line, at which it came.
- **A file:** the lines as they came, or, when its name ends in `.csv`, the numbers as a table with the time in front.
- **Clear.**

The graph goes by the names of the numbers, up to six of them, and not by their place in the line: two values that a sketch prints on two lines
are two lines in it, and one that is no longer written leaves it (`Plotted`). Each name can have a scale of its own, or a temperature beside an
air pressure is a flat line. The Output tab has a button that copies all of it, for whoever asks somebody else about a build.

## What builds and still goes wrong (24 December)

The compiler is content with a sketch that gives one pin to two parts, makes a servo anew in every
round, or measures on a pin that cannot. The board is not: the program stops at that line, and
says why in the serial monitor, where a beginner does not look.

- **It is said before the upload.** A sketch that has built is read once more (`slips/tips.rs`),
  and the card says it in amber, with "it builds" beside the line, and the change that mends it.
- **Only what is sure.** Nine kinds of fault, and no program of the lessons, the examples or the
  recipes may get a word: a test reads them all, for every board. A tip that is wrong once is not
  read a second time.
- **The upload is not held back.** It is advice. Who wants to see the board stop can.
- **What a recipe makes goes above the loop.** The button that puts the lines of an answer into the
  sketch put a new light into the loop, where the board stopped in the second round. Now what is
  made once goes above the loop and what is done stays at the cursor (`slips/put_in.rs`).
- **"Clean as a whistle" is only said of a sketch that is.** With a tip or a warning she is glad in
  other words.

## Keys

| Key | What it does |
|---|---|
| Ctrl+R | Verify |
| Ctrl+U | Upload |
| Ctrl+S | Save |
| Ctrl+N | A new sketch |
| Ctrl+O | Open a sketch from anywhere on the computer |
| Ctrl+Shift+S | Save as: under another name, or in another folder |
| Ctrl+J | The drawer under the editor, open and closed |
| Ctrl with + and -, Ctrl+0, Ctrl+9 | The text of the editor larger and smaller, as it was, and as wide as the editor |
| F11 | The whole screen |
| Shift+F11, and Esc | Only the editor, and the rest back |
| F12 | To where the word under the cursor is written |
| Alt+F12 | Look inside the word under the cursor. Esc puts the panel away |
| Alt and the left arrow | Back to where the cursor was |
| Ctrl and a click | To where the word is written |
| F10 | Start Step through, then one step on, into what is called |
| F8 | One step over what is called |
| Shift+F8 | To the end of the function the program is in |
| Shift+F10 | One step back |
| F5 | Play and pause the steps |
| F9 | Mark the line of the cursor for the simulator to stop at, or take the mark off |
| Ctrl+F10 | Run the simulator to the line of the cursor |
| Ctrl+Z, Ctrl+Y | Undo and redo |
| Ctrl+/ | Make a comment of the selected lines, or take it off |
| Tab, Shift+Tab | Move the selected lines in and out. With the list of words open, Tab takes the chosen word |
| Ctrl+L | Go to a line by its number |
| Ctrl+F, F3, Shift+F3 | Find, the next place, the place before |
| Ctrl+E | Find what is selected |
| Ctrl+H | Replace |
| Ctrl+T | Auto format: rustfmt tidies the sketch |
| Ctrl+Shift+C | Copy for a forum |
| F2, Ctrl+F2 | Rename the name under the cursor, and change a word in every place |
| Ctrl+Space | The words that can be written at the cursor |
| Ctrl+Shift+O | Go to a part of the sketch |
| Ctrl+Shift+I | The libraries |
| Ctrl+Shift+M | The serial monitor |
| Esc, Space or a click | End the opening |

## Words

Sentence case. No long dashes. A thing is said by what it does for the person ("Builds the
program and puts it on the board") and not by what it is called inside. Numbers have units. The
same thing has the same name everywhere: a sketch, a board, a port, Verify, Upload. Spelling
is American, as the owner writes and as English is taught in the Philippines: color, meter,
center. A number is zero, not nought (build 14).
