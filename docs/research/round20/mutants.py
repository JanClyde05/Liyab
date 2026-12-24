"""Breaks right sketches in one place each, the way beginners do, and writes the list for the compiler.

The bases are the examples of the app that use the Liyab libraries. Every operator is one slip. A
mutant is known by its operator, its example and its line, so the right answer is known too: the
example as it was. Whether a line of Lia's restores it is for the compiler and a comparison to say,
and not for the one who wrote her rules.

    python mutants.py EXAMPLES_FOLDER OUT_FOLDER [EACH] [SEED] [one|two]
"""

import hashlib
import json
import random
import re
import sys
from pathlib import Path

NAME = r"[A-Za-z_][A-Za-z0-9_]*"
FRAME = {
    "Some", "None", "Ok", "Err", "let", "mut", "loop", "match", "else", "if", "for", "while", "in", "as", "fn", "use",
    "const", "main", "entry", "true", "false", "core", "fmt", "Write", "liyab", "prelude", "continue", "break", "return",
    "u8", "u16", "u32", "u64", "i32", "f32", "usize", "bool", "str",
}


def without_texts(line):
    """The line with its texts and its remark blanked out, as long as it was."""
    bare = []
    inside = False
    at = 0
    while at < len(line):
        letter = line[at]
        if inside:
            if letter == "\\":
                bare.append("~~")
                at += 2
                continue
            if letter == '"':
                inside = False
                bare.append('"')
            else:
                bare.append("~")
        elif line.startswith("//", at):
            bare.append(" " * (len(line) - at))
            break
        else:
            inside = letter == '"'
            bare.append(letter)
        at += 1
    return "".join(bare)


def at_places(pattern, put, only=None):
    """One mutant for each place in a line where the pattern stands. `put` makes the new letters."""

    def breaks(line, bare, _rng):
        if only is not None and not only(bare):
            return
        for found in re.finditer(pattern, bare):
            new = put(found, line)
            if new is not None:
                yield line[: found.start()] + new + line[found.end():]

    return breaks


def drop_statement_end(line, bare, _rng):
    if bare.rstrip().endswith(";") and not bare.strip().startswith("use "):
        end = len(bare.rstrip())
        yield line[: end - 1] + line[end:]


def drop_last(bracket):
    def breaks(line, bare, _rng):
        at = bare.rfind(bracket)
        if at >= 0 and bare.strip() not in ("}", "{"):
            yield line[:at] + line[at + 1:]

    return breaks


def names_worth_a_slip(bare):
    """Names that are asked, called or used: not those a `let` or a `const` makes."""
    for found in re.finditer(NAME, bare):
        before = bare[: found.start()].rstrip()
        if found.group() in FRAME or len(found.group()) < 4:
            continue
        if before.endswith(("let", "mut", "const", "fn", "for")) or bare.strip().startswith(("use ", "#")):
            continue
        yield found


def swap_letters(line, bare, rng):
    for found in names_worth_a_slip(bare):
        name = found.group()
        places = [at for at in range(1, len(name) - 1) if name[at] != name[at + 1] and "_" not in name[at: at + 2]]
        if places:
            at = rng.choice(places)
            slip = name[:at] + name[at + 1] + name[at] + name[at + 2:]
            yield line[: found.start()] + slip + line[found.end():]


def lose_a_letter(line, bare, rng):
    for found in names_worth_a_slip(bare):
        name = found.group()
        at = rng.randrange(1, len(name))
        yield line[: found.start()] + name[:at] + name[at + 1:] + line[found.end():]


def like_a_camel(line, bare, _rng):
    for found in names_worth_a_slip(bare):
        name = found.group()
        if "_" in name and name.islower():
            first, *others = name.split("_")
            yield line[: found.start()] + first + "".join(part.capitalize() for part in others) + line[found.end():]


def arguments_of(bare, open_at):
    """Where the values between the brackets begin and end, and where the brackets close."""
    depth = 0
    start = open_at + 1
    values = []
    for at in range(open_at, len(bare)):
        letter = bare[at]
        if letter in "([{":
            depth += 1
        elif letter in ")]}":
            depth -= 1
            if depth == 0:
                if bare[start:at].strip():
                    values.append((start, at))
                return values, at
        elif letter == "," and depth == 1:
            values.append((start, at))
            start = at + 1
    return None, None


def calls_in(bare):
    for found in re.finditer(NAME + r"!?\(", bare):
        values, close = arguments_of(bare, found.end() - 1)
        if values is not None and found.group()[:-1] not in ("Some", "Ok", "Err", "main"):
            yield found, values, close


def one_value_less(line, bare, _rng):
    for found, values, close in calls_in(bare):
        if not values or found.group().endswith("!("):
            continue
        first = values[-1][0] - (1 if len(values) > 1 else 0)
        yield line[:first] + line[close:]


def one_value_more(line, bare, _rng):
    for found, values, close in calls_in(bare):
        if found.group().endswith("!("):
            continue
        yield line[:close] + (", 1" if values else "1") + line[close:]


def values_turned(line, bare, _rng):
    for found, values, _close in calls_in(bare):
        if len(values) == 2 and not found.group().endswith("!("):
            (a, b), (c, d) = values
            one, other = line[a:b].strip(), line[c:d].strip()
            if one != other:
                yield line[:a] + other + ", " + one + line[d:]


def no_comma(line, bare, _rng):
    for _found, values, _close in calls_in(bare):
        if len(values) > 1:
            at = values[0][1]
            yield line[:at] + line[at + 1:]


def number_in_a_call(put):
    def breaks(line, bare, _rng):
        for found, values, _close in calls_in(bare):
            for first, last in values:
                value = bare[first:last].strip()
                if re.fullmatch(r"\d[\d_]*", value) and not found.group().endswith("!("):
                    at = bare.index(value, first)
                    yield line[:at] + put(value) + line[at + len(value):]

    return breaks


def whole_line(pattern, put):
    def breaks(line, bare, _rng):
        found = re.fullmatch(pattern, bare)
        if found:
            new = put(found, line)
            if new is not None:
                yield new

    return breaks


def span(found, line, group):
    return line[found.start(group): found.end(group)]


def gone(_line, _bare, _rng):
    yield None


def only_lines(pattern, breaks):
    def chosen(line, bare, rng):
        if re.search(pattern, bare):
            yield from breaks(line, bare, rng)

    return chosen


OPERATORS = {
    "no-semicolon": drop_statement_end,
    "no-closing-bracket": drop_last(")"),
    "no-opening-brace": drop_last("{"),
    "no-closing-brace": only_lines(r"^\s*\}\s*$", gone),
    "no-loan": at_places(r"&(?:mut )?(?=[a-z])", lambda found, line: ""),
    "no-mut": at_places(r"\blet mut ", lambda found, line: "let "),
    "no-let": at_places(r"^(\s*)let (?:mut )?(?=" + NAME + r" = )", lambda found, line: found.group(1)),
    "no-exclamation": at_places(r"\bprintln!", lambda found, line: "println"),
    "no-board": at_places(r"\bboard\.(?=led|button)", lambda found, line: ""),
    "letters-swapped": swap_letters,
    "letter-lost": lose_a_letter,
    "camel-case": like_a_camel,
    "small-type": at_places(r"\b[A-Z][A-Za-z0-9]*(?=::)", lambda found, line: found.group().lower()),
    "no-brackets": at_places(r"(?<=[a-z_])\(\)", lambda found, line: ""),
    "one-value-less": one_value_less,
    "one-value-more": one_value_more,
    "values-turned": values_turned,
    "no-comma": no_comma,
    "number-in-quotes": number_in_a_call(lambda value: f'"{value}"'),
    "number-with-point": number_in_a_call(lambda value: f"{value}.0"),
    "one-equals": at_places(r" == ", lambda found, line: " = "),
    "and-or-not": at_places(
        r" && | \|\| |(?<=if )!",
        lambda found, line: {"&&": " and ", "||": " or "}.get(found.group().strip(), "not "),
    ),
    "if-some": at_places(r"\bif let (?=Some)", lambda found, line: "if "),
    "reading-as-it-is": at_places(
        r"\bif let Some\((?:mut )?(" + NAME + r")\) = (.+?) \{\s*$",
        lambda found, line: f"let {span(found, line, 1)} = {span(found, line, 2)};\n{' ' * found.start()}{{",
    ),
    "dot-for-colons": at_places(r"(?<=[A-Za-z0-9])::(?=[a-z])", lambda found, line: ".", only=lambda bare: "use " not in bare),
    "colons-for-dot": at_places(r"(?<=[a-z0-9_])\.(?=[a-z])", lambda found, line: "::"),
    "line-forgotten": only_lines(r"^\s*(?:let|const) .*;\s*$", gone),
    "for-of-c": at_places(
        r"\bfor (" + NAME + r") in (\S+?)\.\.(\S+) \{",
        lambda found, line: f"for (int {found[1]} = {found[2]}; {found[1]} < {found[3]}; {found[1]}++) {{",
    ),
    "for-of-python": at_places(
        r"\bfor (" + NAME + r") in (\S+?)\.\.(\S+) \{",
        lambda found, line: f"for {found[1]} in range({found[2]}, {found[3]}):",
    ),
    "while-of-c": at_places(r"^(\s*)loop \{", lambda found, line: found.group(1) + "while (1) {"),
    "loop-of-arduino": at_places(r"^(\s*)loop \{", lambda found, line: found.group(1) + "void loop() {"),
    "colon-of-python": at_places(r" \{\s*$", lambda found, line: ":"),
    "kind-of-c": at_places(r"(?<=: )(?:u8|u16|u32|i32)\b", lambda found, line: "int"),
    "elif": at_places(r"\} else if ", lambda found, line: "} elif "),
    "no-prelude": only_lines(r"use liyab::prelude", gone),
    "no-entry": only_lines(r"^#\[entry\]", gone),
    "no-frame": only_lines(r"^#!\[no_std\]", gone),
    "main-may-end": at_places(r" -> !", lambda found, line: ""),
    "text-in-single-quotes": at_places(r'"(~*)"', lambda found, line: "'" + span(found, line, 1) + "'"),
    "percent-d": at_places(
        r'"~*"',
        lambda found, line: found_text(line, found).replace("{}", "%d", 1) if "{}" in found_text(line, found) else None,
    ),
    "text-plus-value": whole_line(
        r'(\s*)println!\(("~*"), (.+)\);\s*',
        lambda found, line: f"{found[1]}println!({span(found, line, 2)} + {span(found, line, 3)});",
    ),
    "constant-without-kind": at_places(r"(?<=[A-Z0-9_]): (?:u8|u16|u32|i32|usize)(?= = )", lambda found, line: ""),
    "not-turned": at_places(r" as (?:u8|u16|u32|i32|usize|f32)\b", lambda found, line: ""),
    "arduino-wait": at_places(r"\bwait_ms\(", lambda found, line: "delay("),
    "arduino-print": at_places(r"\bprintln!\(", lambda found, line: "Serial.println("),
    "arduino-light": at_places(
        r"\bboard\.led\.(on|off)\(\)",
        lambda found, line: f"digitalWrite(LED_BUILTIN, {'HIGH' if found[1] == 'on' else 'LOW'})",
    ),
    "python-print": at_places(r"\bprintln!\(", lambda found, line: "print("),
    "asked-of-the-kind": at_places(
        r"\b(servo|buzzer|sonar|screen|sensor|stepper|remote|clock|scale|encoder|matrix|digits)\.(?=[a-z_]+\()",
        lambda found, line: found[1].capitalize() + ".",
    ),
}


# ------------------------------------------------------------------------------ the second family

PARTS_ON_ONE_PIN = ["Servo", "Buzzer", "Ds18b20", "IrRemote"]


def in_code(pattern, put, only=None):
    return at_places(pattern, put, only)


def things_of(source):
    return re.findall(r"let mut ([a-z_][a-z0-9_]*) = (?:[A-Z]\w*::|board\.)", source)


def another_thing(line, bare, rng):
    names = things_of(CURRENT["source"])
    for found in re.finditer(r"\b([a-z_][a-z0-9_]*)\.(?=[a-z_]+\()", bare):
        others = [name for name in names if name != found[1]]
        if found[1] in names and others:
            yield line[: found.start(1)] + rng.choice(others) + line[found.end(1):]


def another_part(line, bare, rng):
    for found in re.finditer(r"\b(Servo|Buzzer|Ds18b20|IrRemote)(?=::new\()", bare):
        yield line[: found.start()] + rng.choice([part for part in PARTS_ON_ONE_PIN if part != found[1]]) + line[found.end():]


def texts_in(line):
    for found in re.finditer(r'"((?:[^"\\]|\\.)*)"', line):
        yield found


def in_a_text(change):
    def breaks(line, bare, _rng):
        if "print" not in bare and "write!" not in bare:
            return
        for found in texts_in(line):
            new = change(found[0])
            if new and new != found[0]:
                yield line[: found.start()] + new + line[found.end():]

    return breaks


def value_lost(line, bare, _rng):
    found = re.search(r"\bprintln!\(", bare)
    if not found:
        return
    values, close = arguments_of(bare, found.end() - 1)
    if values and len(values) > 1:
        yield line[: values[-1][0] - 1] + line[close:]


def remarks(change):
    def breaks(line, bare, _rng):
        found = re.search(r"//(?![/!])", line)
        if found and not bare[found.start():].strip() and "~" not in bare[: found.start()][-1:]:
            yield change(line[: found.start()], line[found.end():])

    return breaks


def with_the_next(change):
    """Two lines at once: the operator gets the next line as well, through CURRENT."""
    def breaks(line, bare, _rng):
        lines = CURRENT["source"].split("\n")
        number = CURRENT["number"]
        if number + 1 < len(lines):
            new = change(line, lines[number + 1])
            if new:
                yield new

    return breaks


def into_a_block(line, bare, _rng):
    if re.match(r"^\s{4}let (?:mut )?[a-z_]+ = .*;\s*$", bare) and "Board::start" not in bare:
        margin = " " * (len(line) - len(line.lstrip()))
        yield f"{margin}{{\n{margin}    {line.strip()}\n{margin}}}"


def turned_to_a_function(line, bare, _rng):
    for found in re.finditer(r"\b((?:board\.)?[a-z_]+)\.([a-z_]+)\(([^()]*)\)", bare):
        if found[1] in ("board", "liyab"):
            continue
        inside = line[found.start(3): found.end(3)]
        yield line[: found.start()] + f"{found[2]}({found[1]}{', ' if inside.strip() else ''}{inside})" + line[found.end():]


OTHER_WORDS = {
    "on": "turnOn", "off": "turnOff", "toggle": "switch", "read": "readTemperature", "distance_cm": "getDistance",
    "distance_mm": "getDistance", "turn_to": "setAngle", "tone": "playTone", "is_pressed": "getState", "print": "write",
    "clear": "clearDisplay", "kilo": "getValue", "was_pressed": "wasClicked", "is_due": "ready", "turn": "rotate",
}


def another_word(line, bare, _rng):
    for found in re.finditer(r"(?<=\.)([a-z_]+)(?=\()", bare):
        if found[1] in OTHER_WORDS:
            yield line[: found.start()] + OTHER_WORDS[found[1]] + line[found.end():]


OPERATORS_TWO = {
    "another-thing": another_thing,
    "another-part": another_part,
    "place-lost": in_a_text(lambda said: said.replace("{} ", "", 1) if "{} " in said else None),
    "place-too-many": in_a_text(lambda said: said[:-1] + ' {}"' if "{}" in said else None),
    "value-lost": value_lost,
    "no-closing-mark": at_places(r'"~+"', lambda found, line: line[found.start(): found.end() - 1]),
    "no-opening-mark": at_places(r'"~+"', lambda found, line: line[found.start() + 1: found.end()]),
    "brace-too-many": only_lines(r";\s*$", lambda line, bare, rng: iter([line + " }"])),
    "bracket-too-many": at_places(r"\);\s*$", lambda found, line: "));"),
    "wrong-bracket": at_places(r"\)(?=;\s*$)", lambda found, line: "]"),
    "remark-with-hash": remarks(lambda before, behind: before + "#" + behind),
    "remark-with-one-slash": remarks(lambda before, behind: before + "/" + behind),
    "remark-without-marks": remarks(lambda before, behind: before + behind.strip()),
    "true-of-python": at_places(r"\b(true|false)\b", lambda found, line: found[1].capitalize()),
    "word-with-capital": at_places(r"\b(let|if|loop|for|match|else|while)\b(?= )", lambda found, line: found[1].capitalize()),
    "two-equals-in-let": at_places(r"(?<=[a-z_] )=(?= )", lambda found, line: "==", only=lambda bare: bare.strip().startswith("let ")),
    "walrus": at_places(r"(?<=[a-z_] )=(?= )", lambda found, line: ":=", only=lambda bare: bare.strip().startswith("let ")),
    "no-equals": at_places(r"(?<=[a-z_] )= (?=\S)", lambda found, line: "", only=lambda bare: bare.strip().startswith("let ")),
    "var-for-let": at_places(r"\blet (?:mut )?(?=[a-z_]+ = )", lambda found, line: "var "),
    "int-for-let": at_places(r"\blet (?:mut )?(?=[a-z_]+ = \d)", lambda found, line: "int "),
    "auto-for-let": at_places(r"\blet (?:mut )?(?=[a-z_]+ = [A-Z])", lambda found, line: "auto "),
    "mut-alone": at_places(r"\blet mut ", lambda found, line: "mut "),
    "mut-first": at_places(r"\blet mut ", lambda found, line: "mut let "),
    "out-of-reach": into_a_block,
    "line-too-late": with_the_next(
        lambda line, after: after + "\n" + line + "\n/*gone*/" if re.match(r"\s*let ", line) and re.search(r"\b" + (re.match(r"\s*let (?:mut )?(\w+)", line) or [0, "@"])[1] + r"\b", after) else None
    ),
    "below-zero": number_in_a_call(lambda value: f"-{value}"),
    "too-big": at_places(r"(?<=color\()\d+", lambda found, line: "300"),
    "letter-for-digit": number_in_a_call(lambda value: value.replace("0", "O") if "0" in value else value + "l"),
    "number-with-comma": at_places(r"\b\d{4,}\b|\b\d+_\d{3}\b", lambda found, line: f"{int(found[0].replace('_', '')):,}"),
    "three-equals": at_places(r" == ", lambda found, line: " === "),
    "unequal-of-basic": at_places(r" != ", lambda found, line: " <> "),
    "one-and": at_places(r" && ", lambda found, line: " & "),
    "mod-word": at_places(r"(?<=\w) % (?=\w)", lambda found, line: " mod "),
    "plus-plus": at_places(r"\b([a-z_]+) \+= 1;", lambda found, line: f"{found[1]}++;"),
    "question-mark": at_places(r"\.(?:read|distance_cm|distance_mm)\(\)", lambda found, line: found[0] + "?"),
    "text-of-python": whole_line(
        r'(\s*)println!\("~*", ([a-z_]+)\);\s*',
        lambda found, line: found[1] + 'print(f"' + "".join(texts_in(line).__next__()[1].split("{}", 1)[:1]) + "{" + found[2] + '}")',
    ),
    "function-of-the-thing": turned_to_a_function,
    "value-called": at_places(r"\b(climate|weather|motion|code)\.(\w+)(?![\w(])", lambda found, line: found[0] + "()"),
    "word-of-another": another_word,
    "forever": at_places(r"^(\s*)loop \{", lambda found, line: found[1] + "forever {"),
    "null-for-none": at_places(r"\bNone\b", lambda found, line: "null"),
    "switch-for-match": at_places(r"\bmatch (.+?) \{\s*$", lambda found, line: f"switch ({line[found.start(1): found.end(1)]}) {{"),
    "arrow-too-thin": at_places(r" => ", lambda found, line: " -> "),
    "colon-for-arrow": at_places(r" => ", lambda found, line: ": "),
    "else-with-question": at_places(r"\} else if (.+?) \{", lambda found, line: f"}} else ({line[found.start(1): found.end(1)]}) {{"),
}
CURRENT = {"source": "", "number": 0}


def found_text(line, found):
    return line[found.start(): found.end()]


def mutants_of(name, source, rng, operators):
    lines = source.split("\n")
    seen = {source}
    CURRENT["source"] = source
    for operator, breaks in operators.items():
        for number, line in enumerate(lines):
            CURRENT["number"] = number
            for new in breaks(line, without_texts(line), rng):
                takes_two = new is not None and new.endswith("\n/*gone*/")
                put = [] if new is None else [new.removesuffix("\n/*gone*/")]
                anew = lines[:number] + put + lines[number + (2 if takes_two else 1):]
                code = "\n".join(anew)
                if code in seen:
                    continue
                seen.add(code)
                yield {
                    "operator": operator,
                    "example": name,
                    "line": number + 1,
                    "was": line.strip(),
                    "is": "(gone)" if new is None else new.strip(),
                    "code": code,
                }


def chosen(every, each, rng):
    """At most `each` of an operator, from as many examples and as many different lines as there are."""
    picked = []
    by_operator = {}
    for mutant in every:
        by_operator.setdefault(mutant["operator"], []).append(mutant)
    for operator in sorted(by_operator):
        pool = by_operator[operator]
        rng.shuffle(pool)
        of_example, of_line = {}, {}
        ranked = []
        for mutant in pool:
            first = of_example.setdefault(mutant["example"], 0)
            second = of_line.setdefault(mutant["was"], 0)
            of_example[mutant["example"]] += 1
            of_line[mutant["was"]] += 1
            ranked.append((second, first, len(ranked), mutant))
        ranked.sort(key=lambda entry: entry[:3])
        picked.extend(entry[3] for entry in ranked[:each])
    return picked


def main():
    folder, out_folder = Path(sys.argv[1]), Path(sys.argv[2])
    each = int(sys.argv[3]) if len(sys.argv) > 3 else 14
    seed = int(sys.argv[4]) if len(sys.argv) > 4 else 20261224
    family = sys.argv[5] if len(sys.argv) > 5 else "one"
    operators = OPERATORS_TWO if family == "two" else OPERATORS
    rng = random.Random(seed)
    every = []
    for path in sorted(folder.glob("*.rs")):
        every.extend(mutants_of(path.stem, path.read_text(encoding="utf-8"), rng, operators))
    picked = chosen(every, each, rng)
    halves = {"development": [], "sealed": []}
    count = {}
    for mutant in picked:
        number = count.get(mutant["operator"], 0)
        count[mutant["operator"]] = number + 1
        mutant["id"] = f"m-{mutant['operator']}-{number + 1}"
        key = hashlib.sha256(f"{seed}|{mutant['id']}|{mutant['code']}".encode()).digest()[0]
        halves["development" if key % 2 else "sealed"].append(mutant)
    for half, mutants in halves.items():
        path = out_folder / f"mutants-{half}.json"
        body = json.dumps(mutants, ensure_ascii=False, indent=1) + "\n"
        path.write_text(body, encoding="utf-8", newline="\n")
        print(half, len(mutants), hashlib.sha256(body.encode()).hexdigest()[:16])
    print(len(every), "mutants could be made,", len(picked), "were picked, of", len(count), "operators")


if __name__ == "__main__":
    main()
