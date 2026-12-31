"""The requests to the teacher in Round 29, word for word: the ground under a first project."""

SORT = """Sort questions that people typed into a search box. The program they are for helps people who learn electronics, microcontrollers (Arduino, ESP32, Pico, STM32) and programming, from the first lesson on.
ours: somebody who learns this could ask it. Electricity and magnetism as a school teaches them, parts, circuits, tools, motors, batteries, radio and networks, how computers and programs work, C, C++ and the programming language Rust, embedded systems, Git, Linux, HTML, CSS, JavaScript and SQL as far as somebody needs them for a program or for a page on a board, projects to build.
other: bills and prices of energy, the wiring of a house, phones and laptops as products, accounts and apps, cars, household appliances, the game Rust and other games, rust on metal, medicine, shopping, schools and their exams, companies and jobs, laws, sports, films, another programming language by name (Java, Python, R, C#, PHP, Swift), or a word that only looks like one of ours.
Examples: "how does a circuit breaker work": ours. "why does my circuit breaker trip when ac is on": other. "what is an electric current": ours. "how much electricity does a fridge use": other. "why is my wifi password not working on iphone": other. "what is an ip address": ours. "how to find ip address on iphone": other. "what is a pointer in c": ours. "c programming course fees": other. "is rust faster than c++": ours. "how to bubble sort an array in java": other. "how does bubble sort work": ours. "rust server wipe": other. "how to fix rust on car": other. "git commit without message": ours. "how to make a drone": ours. "can i fly a drone in manila": other. "is lightning static electricity": ours. "who discovered electricity": ours.
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, and one word: ours or other.

"""

WRITE_CODE = """You write the answers of an offline assistant inside a program in which beginners learn programming, mostly for microcontrollers: C, C++, the language of the Arduino, and above all Rust.
Below are questions that people typed into a search box. For each one write exactly one line and nothing else (no introduction, no sources, no markdown):
number|the whole answer
Give exactly what was typed for: the way to do it if they ask how, a cause and its mend if something fails, a meaning, a difference with both sides of it, yes or no first if something is possible.
The answer: 60 to 280 characters, one to three short plain sentences, the fact first. Put the expression that does it into the sentence. Use no bar and no semicolon inside the answer. Curly braces stay as they are. Only for square brackets write LSQ and RSQ, because the real ones get lost on the way.
Two examples of good lines:
1|Use printf("%.2f", x) for two digits after the point. In Rust it is println!("{:.2}", x).
2|A vector grows and an array does not. let v = vec!LSQ1, 2, 3RSQ makes a vector, v.push(4) adds to it, and v.len() tells how many are in it.
Answer in the language that is named. Where none is named, answer for C and C++ if the word is one of theirs (printf, malloc, #include, void loop), and for Rust otherwise, or in words that hold for both.
If a question has nothing to do with programming or electronics, write: number|-
Only if no true sentence helps the person, write: number|?

"""

WRITE_GROUND = """You write the answers of an offline assistant inside a program in which beginners learn electronics and embedded programming (electricity from the first lesson on, circuits, parts, boards such as ESP32, Arduino, Raspberry Pi Pico and STM32, computers and networks, C++, Rust).
Below are questions that people typed into a search box. For each one write exactly one line and nothing else (no introduction, no sources, no markdown):
number|the whole answer
Give exactly what was typed for: a meaning, a cause, a number with its unit, a formula in words, a difference with both sides of it, the steps of a project, each pin of a wiring, yes or no first if something is possible.
The answer: 60 to 280 characters, one to three short plain sentences, the fact first, with the numbers and units that matter. Say that it differs by model or by country where it does. No bar and no semicolon inside the answer, no links, no advertising. Warn only of a real danger, and say what would happen.
Two examples of good lines:
1|Batteries give direct current: it always flows the same way, from plus to minus outside the battery. The mains give alternating current, which turns around 50 or 60 times a second.
2|Power is voltage times current: 5 volts and 2 amperes make 10 watts. Over an hour that is 10 watt hours of energy.
If a question has nothing to do with electricity, electronics, computers or programming, write: number|-
Only if no true sentence helps the person, write: number|?

"""

WRAPPED = """People ask an assistant inside a program for learning electronics and programming in whole sentences, and not in the few words they type into a search box.
Below are questions as they are typed into a search box. For each one write how somebody would ask exactly that in one whole sentence of 9 to 28 words: {manner}
The sentence must ask for the same thing, and for nothing else. Keep every name of a part, a board, a language and every number. Where another everyday word fits as well, take another one than the search box has. Do not answer the question.
Examples:
"how to debounce a button": My counter goes up by two or three every time I press the button once, how do I get rid of that in my code?
"dht11 vs dht22": We are building a small weather station for class, so should we get the DHT11 or is the DHT22 worth the extra money?
Reply with exactly one line per item and nothing else, no introduction, no sources, no markdown: the number, a bar, the sentence.

"""

MANNERS = [
    "a student in a school project, who says what is being built and then asks.",
    "somebody who is stuck and says in a few words what happened or what was tried before asking.",
    "a friendly beginner who speaks to the assistant, whose name is Lia, and is not sure of the right words.",
    "somebody in a hurry, in small letters and without a question mark, who puts the reason behind the question."
]

MARK_CODE = """Below are short answers of a help program about programming and electronics. Copy each answer letter by letter, and put a pair of backticks around every piece of code in it: function names and calls, expressions, statements, types such as Vec<u8>, keywords that are meant as code, commands such as cargo build, file names such as Cargo.toml. Change nothing else: no word, no sign, no order. Do not mark plain words, units, part names (ESP32, DHT22) or pin names.
Example of a line: 3|Use `digitalWrite(13, HIGH)` to switch it on, and `delay(1000)` to wait.
Write real square brackets as LSQ and RSQ, because they get lost on the way.
Reply with exactly one line per item and nothing else, no introduction, no sources: the number, a bar, the answer with its backticks.

"""


# In which language a stored answer holds. 10,108 answers were asked about, 1,221 say it now.
LANGUAGE_OF = """Below are {count} questions that people typed into a search box, each with a short answer. A student who writes Rust for a microcontroller will read them.
Say for each one in which programming language the answer holds as it stands:
none = the answer is about a part, a wire, a device, a network or an idea, and names nothing that is written in a program
any = it is about programs and holds in nearly every language, Rust included
Arduino = it names a function or a library of the Arduino world (digitalWrite, millis, delay, Serial, analogRead, ledcWrite, setup and loop, PubSubClient, an Adafruit library, UniversalTelegramBot, the Servo library, "use the X library" for a sensor)
C = it tells of something that only C or C++ have or writes it their way (static for the scope of a file, malloc, printf, header files, if (x) {{ }} with parentheses, x++, pointers with *, std::, new and delete, constexpr, esp_ functions of ESP-IDF, xQueueSend and other calls of FreeRTOS)
Rust = it tells of Rust (borrowing, traits, match, unwrap, crates)
Python, Java, JavaScript, C#, other = it holds only in that language
Do not look anything up. Reply with exactly {count} lines and nothing else, each one: the number, a bar, the word. For example: 3 | C

{items}"""

# Whether the words that say so are right.
PREFIX_CHECK = """Below are {count} questions with short answers. The words before the first colon of an answer were put there to say in which programming language or world it holds ("In C", "In C++", "With Arduino", "In MicroPython"), so that a student who writes Rust is not misled.
Say for each one whether these words are right:
right = the answer names or describes something that is written that way there, and not (or not that way) in Rust
wrong = the answer is about something else (a hardware language, a general idea, a tool, a part), or it holds just as well in Rust, or it is another language
Do not look anything up. Reply with exactly {count} lines and nothing else, each one: the number, a bar, right or wrong.

{items}"""

# 12,115 stored answers with a yes, a no or a number in them, checked once more. 470 were called bad.
FACTS = """Do not search the web for this, it is a checking task. Below are {count} questions that people type about electronics, computers and programming, each with a stored short answer. Check them as a careful engineer does. Work out every number yourself. Where a question can be answered with yes or no, look whether the yes or the no is the right one for the question as it is asked, and whether it fits the words behind it.
ok = it is true, and its yes or no is right
bad = something in it is false, or its yes or no is wrong or does not fit what follows. Then write the right answer behind it: one or two short plain sentences, at most 45 words.
When you are not sure that something is false, say ok.
Reply with exactly {count} lines and nothing else, each one: the number, a bar, and ok; or the number, a bar, bad, a bar, and the right answer.

{items}"""

# The old and the new one side by side, asked in both orders. 173 of the 470 lost both ways, and 18 of those were put right by hand: most of the others said the same in other words.
ARBITER = """Do not search the web for this, it is a checking task. Below are {count} questions that people type about electronics, computers and programming, each with two answers, A and B. One of them may be false or answer something else. Say for each question which of the two a careful engineer would let stand:
A = A is true and answers it, and B is false, or beside the question, or says less
B = B is true and answers it, and A is false, or beside the question, or says less
same = both are true and answer it
Reply with exactly {count} lines and nothing else, each one: the number, a bar, and A, B or same.

{items}"""

# Projects for the sentences of a class, for one place of daily life at a time. The sentences themselves are asked for with CLASS_REQUEST of Round 28.
PROJECTS = """Do not search the web for this, it is a writing task. Name 40 small projects that students of an electronics class could build with a microcontroller board for {place}. Some are very easy, some are for the last year of the course. No two alike.
Reply with exactly 40 lines and nothing else, one project a line in 4 to 9 words, in small letters, no numbers, no headings, no sources, no markdown."""

# How well stored answers answer a sentence of a class: 4,800 sentences with six to nine answers each, twice, and 14,953 more once.
GRADE_CLASS = """Do not search the web for this, it is a reading task. Students of an electronics class build things with an ESP32, a Raspberry Pi Pico or an STM32. They write Rust in a simple program called Liyab and type their questions to its helper Lia. For each question below there are some stored answers that Lia could show, with letters.
A strict teacher looks over the student's shoulder and says for each answer how well it gives what this student wants. Think first what exactly is wanted: how to do a thing, why it fails, whether it is possible, how much, which one, what a thing is.
2 = the wanted thing is in this answer, for the part, board or tool that is named or for all of them. The student can go on with it.
1 = it is about the right thing and helps a little, but the wanted thing is not in it.
0 = it is about something else, or about another board, part or language, or so general that the student knows no more than before.
Be strict: most answers are 0 or 1, and often none of them is a 2. An answer that only shares words with the question is a 0.
Reply with exactly {count} lines and nothing else, one for each question: its number, a bar, and each letter with its grade. For example: 3 | A0 B2 C0 D1

{items}"""

# The same for questions of a search box: 3,731 with nine answers each.
GRADE_TYPED = """Do not search the web for this, it is a reading task. People type questions, often only a few words, into the box of a small program about electronics, computers, programming and Embedded Rust. For each question below there are some stored answers that the program could show, with letters.
A strict teacher looks over the shoulder and says for each answer how well it gives what was wanted. Think first what exactly is wanted: how to do a thing, why it fails, whether it is possible, how much, which one, what a thing is.
2 = the wanted thing is in this answer, for the thing that is named. Whoever asked can go on with it.
1 = it is about the right thing and helps a little, but the wanted thing is not in it.
0 = it is about something else, or about another board, part, program or language, or so general that nobody knows more than before.
Be strict: many answers are 0 or 1, and often none of them is a 2. An answer that only shares words with the question is a 0. For a question that has nothing to do with electronics or computers all are 0.
Reply with exactly {count} lines and nothing else, one for each question: its number, a bar, and each letter with its grade. For example: 3 | A0 B2 C0 D1

{items}"""

# The questions of students that her own net was taught on, half of them about the program itself. The judge network and the net of the choice
# had read none of those since Round 22, and "how do I turn on dark mode" went to a lamp that switches at dusk.
GRADE_OWN = """Do not search the web for this, it is a reading task. Liyab is a program for the computer in which students write Rust for small boards (ESP32, Raspberry Pi Pico, STM32), much like the Arduino IDE. Its window has an editor for the sketch, buttons Verify and Upload, a list of ports and boards, tabs Output, Serial and Plotter, a debugger and simulator called Debug, a list of lessons that are read aloud, menus, and a helper called Lia with a voice and a box to ask in. Students type their questions into that box, often only a few words. A question can be about the program itself ("how do I turn on dark mode" means the window of Liyab, "how do I make it quiet" means the voice of Lia unless a part is named), about Rust, about parts and wires, or about their board. For each question below there are some stored answers that Lia could show, with letters.
A strict teacher looks over the student's shoulder and says for each answer how well it gives what this student wants. Think first what exactly is wanted: how to do a thing, why it fails, whether it is possible, how much, which one, what a thing is.
2 = the wanted thing is in this answer. The student can go on with it.
1 = it is about the right thing and helps a little, but the wanted thing is not in it.
0 = it is about something else, or about another program, board, part or language than the student has, or so general that the student knows no more than before.
Be strict: most answers are 0 or 1, and often none of them is a 2. An answer that only shares words with the question is a 0.
Reply with exactly {count} lines and nothing else, one for each question: its number, a bar, and each letter with its grade. For example: 3 | A0 B2 C0 D1

{items}"""
