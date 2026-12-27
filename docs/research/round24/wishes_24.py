"""Round 24: the second sealed set of wishes, and with it the first of small programming tasks.

The people are others than those of Round 23, and so is what they are about. `DEVICES` asks for what a board shall do, `PIECES`
for a piece of a program: a function, a list, a check. The replies of the writer (a language model behind the web search tool)
are written into a file that nobody reads before the program is frozen. Three things are said of them before that: how many
there are, how many stand there twice, and how many are word for word in what Lia has seen.
"""

APP = (
    "There is a desktop app in which students program small microcontroller boards (an ESP32, a Raspberry Pi Pico, an STM32) in "
    "Rust, much as with the Arduino IDE. It has libraries that give common parts simple words, and a box where one can type to a "
    "small helper, which answers with a short program and the wires."
)

RULES = (
    "Each line says what the program shall do, or what the person wants to get done: a wish or an order, such as somebody types to "
    "a helper that writes code. No line asks for an explanation, and none tells of a fault. Write as this person would really "
    "type: many of three to seven words, some longer, without capital letters or full stops where one would leave them out, with a "
    "slip here and there. No two about the same thing. Each one has to make sense without the others. Do not search the web. One "
    "a line, no numbers before them, no marks around them, and nothing else."
)

PEOPLE = [
    "a nursing student who got a board as a present",
    "a car mechanic in the Philippines who wants to try electronics",
    "a student of architecture who builds a model of a house",
    "a boy of thirteen with a robot kit",
    "an engineer of sixty who knows factory controls and no small boards",
    "a student of information technology who knows Python and has never touched a wire",
    "a mother who keeps plants and fish and bought a kit",
    "a third-year student of electronics who mixes English with Tagalog or Bisaya",
    "a stage technician who wants effects for a small play",
    "a researcher in biology who builds a small instrument",
    "a student who takes a Rust course and now has a board for it",
    "a member of a costume club who builds lights and sounds into clothes",
]

DEVICES = [
    "takes the parts of a box of sensors one after the other and wants each of them to do something",
    "builds a small thing for an event next week and asks for it piece by piece",
    "has a small device that runs already and wants one more feature after the other",
]

PIECES = (
    "learns to write programs and asks for small pieces: a function, a loop, a list, a sum, a check of a value, a text put "
    "together, a conversion, a sorted or a counted thing, with nothing about parts or only little"
)

PROMPT = "{app}\n\nWho: {person}.\nWhat is going on: the person {about}.\n\nWrite {many} lines this person types into the box in that time. {rules}"


def jobs() -> list[tuple[int, int]]:
    """Every person with every situation; the last situation is the one with pieces of a program."""
    return [(person, about) for person in range(len(PEOPLE)) for about in range(len(DEVICES) + 1)]


def prompt(person: int, about: int) -> str:
    is_a_piece = about == len(DEVICES)
    return PROMPT.format(
        app=APP,
        person=PEOPLE[person],
        about=PIECES if is_a_piece else DEVICES[about],
        many=12 if is_a_piece else 8,
        rules=RULES,
    )
