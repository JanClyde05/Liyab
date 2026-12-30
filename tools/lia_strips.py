"""Runs every effect that Lia can write for a strip of colored lights, on this computer, and looks at what goes down the wire.

    python -B tools/lia_strips.py --checker PATH_TO_LIYAB_CHECK [--keep FOLDER] [--picture FILE.png] [--write FILE.bin]

`liyab-check recipes` builds the effects of `crates/liyab-core/answers/strips.toml` for every board, which shows that they are
Rust. It cannot show that a running light runs. So the `Strip` of the Liyab kit is taken as it stands in `kit/src/parts.rs`, with a
wire that writes down each picture and a clock that jumps instead of waiting, and every effect is held against what its name says:
one light at a time, one place farther each time, red at one end and blue at the other. No strip is lit by this. What the pulses of
a real pin look like is another question, and only a board and a strip can answer it.

What was seen goes into `answers/strips.bin`, and the window shows it beside the program: so a student sees what a strip will do
before one is bought. An effect that takes a color is run once more in pure red and pure blue, and stands there as the share that
each light has of its colors.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
KIT = ROOT / 'crates' / 'liyab-core' / 'kit' / 'src' / 'parts.rs'
SHOWN = ROOT / 'crates' / 'liyab-core' / 'answers' / 'strips.bin'
# How many there were when this was written. A file that lost some would otherwise pass with what is left of it.
FEWEST = 27
# So many pictures are looked at. An effect that goes on for good is ended there. The longest round has 360 of them.
PICTURES = 800
# The window gets no more than so many of each effect.
MOST_SHOWN = 90

HEAD = """#![allow(unused, dead_code)]
use std::cell::{Cell, RefCell};

const PIN_A: u8 = 5;
const SDA: u8 = 8;
const SCL: u8 = 9;

thread_local! {
    static CLOCK: Cell<u64> = const { Cell::new(0) };
    static SEED: Cell<u32> = const { Cell::new(2_463_534_242) };
    static WIRE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

struct Enough;

fn wait_ms(milliseconds: u32) {
    CLOCK.with(|clock| clock.set(clock.get() + u64::from(milliseconds)));
}

fn milsec() -> u64 {
    CLOCK.with(Cell::get)
}

fn random(below: u32) -> u32 {
    SEED.with(|seed| {
        let mut value = seed.get();
        value ^= value << 13;
        value ^= value >> 17;
        value ^= value << 5;
        seed.set(value);
        if below == 0 { 0 } else { value % below }
    })
}

struct Pin(u8);

impl Pin {
    fn low(&mut self) {}
    fn as_output(&mut self) {}
    fn number(&self) -> u8 {
        self.0
    }
}

trait PinOrNumber {
    fn taken(self) -> Pin;
}

impl PinOrNumber for u8 {
    fn taken(self) -> Pin {
        Pin(self)
    }
}

mod sys {
    pub struct RawStrip;

    impl RawStrip {
        pub fn take(_number: u8) -> Result<RawStrip, &'static str> {
            Ok(RawStrip)
        }

        /// Green goes first on the wire, and here red is written first again.
        pub fn send(&mut self, lights: impl Iterator<Item = [u8; 3]>) {
            let picture: Vec<String> = lights.map(|[green, red, blue]| format!("{red:02x}{green:02x}{blue:02x}")).collect();
            let line = format!("{} {}", crate::milsec(), picture.join(" "));
            let many = crate::WIRE.with(|wire| {
                wire.borrow_mut().push(line);
                wire.borrow().len()
            });
            if many >= crate::PICTURES {
                std::panic::panic_any(crate::Enough);
            }
        }
    }
}

struct Button(u32);

impl Button {
    /// Pressed again and again, with a while between.
    fn was_pressed(&mut self) -> bool {
        self.0 += 1;
        self.0 % 60 == 0
    }
}

struct Board {
    button: Button,
}

impl Board {
    fn i2c(&mut self, _data: u8, _clock: u8) -> u8 {
        0
    }
}

struct Time {
    hour: u8,
    minute: u8,
    second: u8,
}

struct Ds3231;

impl Ds3231 {
    fn new(_bus: &u8) -> Ds3231 {
        Ds3231
    }

    /// It begins at half past three in the afternoon, and each half second here is seven minutes there.
    fn time(&mut self) -> Option<Time> {
        let minutes = 15 * 60 + 30 + milsec() / 500 * 7;
        Some(Time { hour: (minutes / 60 % 24) as u8, minute: (minutes % 60) as u8, second: 0 })
    }
}

"""
MARK = '---- effect '


def strip_of_the_kit(source: str) -> str:
    """The `Strip` and the `rainbow` of the kit, as they stand there."""
    begin = source.index('/// How many lights a `Strip` can have')
    end = source.index('// ----', begin)
    return source[begin:end]


def all_that_run(effects: list[dict]) -> list[dict]:
    """Every effect, and behind them those that take colors once more, in pure red and pure blue."""
    return effects + [dict(name=effect['name'] + ' in pure colors', lines=effect['in_pure']) for effect in effects if effect.get('in_pure')]


def program(effects: list[dict], source: str) -> str:
    """All of them in one file, each in a function of its own."""
    effects = all_that_run(effects)
    bodies = []
    for at, effect in enumerate(effects):
        lines = '\n'.join('    ' + line if line else '' for line in effect['lines'].splitlines())
        bodies.append(f'fn effect_{at}() {{\n    let mut board = Board {{ button: Button(0) }};\n{lines}\n}}\n')
    calls = '\n'.join(f'    run({at}, effect_{at});' for at in range(len(effects)))
    return (HEAD + f'pub const PICTURES: usize = {PICTURES};\n\n' + strip_of_the_kit(source) + '\n'.join(bodies)
            + '\nfn run(at: usize, effect: fn()) {\n    CLOCK.with(|clock| clock.set(0));\n    SEED.with(|seed| seed.set(2_463_534_242));\n'
            '    WIRE.with(|wire| wire.borrow_mut().clear());\n'
            '    println!("' + MARK + '{at}");\n    let ended = std::panic::catch_unwind(effect);\n'
            '    if ended.is_err_and(|why| !why.is::<Enough>()) {\n        println!("it stopped with an error");\n    }\n'
            '    WIRE.with(|wire| wire.borrow().iter().for_each(|line| println!("{line}")));\n}\n'
            '\nfn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n' + calls + '\n}\n')


# ---- what is looked at. A picture is a time and the lights, each as red, green and blue.

def lit(picture):
    return [at for at, light in enumerate(picture[1]) if any(light)]


def is_even(picture):
    return len(set(picture[1])) == 1


def one_light(pictures):
    return all(len(lit(picture)) == 1 for picture in pictures)


def places(pictures):
    return [lit(picture)[0] for picture in pictures]


def runs_on(pictures):
    """One light, one place farther in each picture, and from the last to the first."""
    lights = len(pictures[0][1])
    where = places(pictures) if one_light(pictures) else []
    return len(where) > lights and all((before + 1) % lights == after for before, after in zip(where, where[1:]))


def goes_back_and_forth(pictures):
    lights = len(pictures[0][1])
    where = places(pictures) if one_light(pictures) else []
    return set(where) == set(range(lights)) and all(abs(before - after) == 1 for before, after in zip(where, where[1:]))


def every_third(pictures):
    return all(lit(picture) == list(range(at % 3, len(picture[1]), 3)) for at, picture in enumerate(pictures))


def has_a_tail(pictures):
    """The brightest light goes one place farther each time, and each one behind it is darker."""
    first = pictures[:len(pictures[0][1])]
    heads = [max(range(len(picture[1])), key=lambda at: sum(picture[1][at])) for picture in first]
    falls = all(sum(picture[1][head]) > sum(picture[1][head - 1]) > sum(picture[1][head - 2]) for picture, head in zip(first, heads) if head >= 2)
    return heads == list(range(len(first))) and falls


def burns(pictures):
    lights = [light for picture in pictures for light in picture[1]]
    return all(red > green >= 0 and blue == 0 and red > 0 for red, green, blue in lights) and len({picture[1] for picture in pictures}) > 50


def swaps_halves(pictures):
    half = len(pictures[0][1]) // 2
    is_red = [picture[1][0][0] > 0 for picture in pictures]
    split = all(is_even((0, picture[1][:half])) and is_even((0, picture[1][half:])) and picture[1][0] != picture[1][-1] for picture in pictures)
    return split and all(before != after for before, after in zip(is_red, is_red[1:]))


def takes_turns(pictures):
    alternates = all(all(one != other for one, other in zip(picture[1], picture[1][1:])) and len(set(picture[1])) == 2 for picture in pictures)
    return alternates and all(before[1][0] == after[1][1] for before, after in zip(pictures, pictures[1:]))


def is_by_chance(pictures):
    return all(len(lit(picture)) == len(picture[1]) for picture in pictures) and len({picture[1] for picture in pictures}) == len(pictures)


def sparkles(pictures):
    return all(1 <= len(lit(picture)) <= 2 for picture in pictures) and {at for picture in pictures for at in lit(picture)} == set(range(len(pictures[0][1])))


def breathes(pictures):
    shares = [sum(picture[1][0]) for picture in pictures]
    top = shares.index(max(shares))
    rises = all(before <= after for before, after in zip(shares[:top], shares[1:top + 1]))
    falls = shares[top:shares.index(min(shares), top) + 1]
    return all(is_even(picture) for picture in pictures) and shares[0] == 0 and rises and all(before >= after for before, after in zip(falls, falls[1:])) and min(falls) == 0


def goes_there_and_back(pictures):
    colors = [picture[1][0] for picture in pictures]
    ends = [at for at, color in enumerate(colors) if color[0] == 0 and color[2] > 0]
    return all(is_even(picture) for picture in pictures) and colors[0][0] > 0 and colors[0][2] == 0 and bool(ends) and colors[0] in colors[ends[0]:]


def goes_from_red_to_blue(pictures):
    row = pictures[-1][1]
    reds, blues = [light[0] for light in row], [light[2] for light in row]
    return row[0][2] == 0 and row[-1][0] == 0 and reds == sorted(reds, reverse=True) and blues == sorted(blues) and row[0][0] > 0 and row[-1][2] > 0


def is_a_rainbow(picture):
    return len(set(picture[1])) == len(picture[1]) == len(lit(picture))


def rainbow_runs(pictures):
    return is_a_rainbow(pictures[0]) and all(before[1][-1:] + before[1][:-1] == after[1] for before, after in zip(pictures, pictures[1:]))


def goes_through_all(pictures):
    colors = [picture[1][0] for picture in pictures]
    near = all(sum(abs(one - other) for one, other in zip(before, after)) <= 6 for before, after in zip(colors, colors[1:]))
    return all(is_even(picture) for picture in pictures) and near and all(max(color[part] for color in colors) > 40 for part in range(3))


def runs_empty(pictures):
    many = [len(lit(picture)) for picture in pictures if picture[0] > 0 or lit(picture)]
    return many == list(range(len(pictures[0][1]), -1, -1)) and abs(pictures[-1][0] - 60_000) < 1000


def fills_up(pictures):
    lights = len(pictures[0][1])
    many = [len(lit(picture)) for picture in pictures]
    return many[:lights + 2] == list(range(1, lights + 1)) + [0, 1]


def blinks(pictures):
    many = [len(lit(picture)) for picture in pictures]
    return set(many) == {0, len(pictures[0][1])} and all(before != after for before, after in zip(many, many[1:]))


def tells_the_time(pictures):
    """Half past three: the hour at 3, and the minutes at 6."""
    row = pictures[0][1]
    return lit(pictures[0]) == [3, 6] and row[3][0] > 0 and row[3][2] == 0 and row[6][2] > 0 and row[6][0] == 0 and all(1 <= len(lit(picture)) <= 2 for picture in pictures)


def has_two_halves(pictures):
    row = pictures[-1][1]
    half = len(row) // 2
    return is_even((0, row[:half])) and is_even((0, row[half:])) and row[0][0] > 0 and row[0][2] == 0 and row[-1][2] > 0 and row[-1][0] == 0


def is_one_of_them(place):
    return lambda pictures: lit(pictures[-1]) == [place % len(pictures[-1][1])]


def is_dark(pictures):
    return all(not lit(picture) for picture in pictures)


def is_all_blue(pictures):
    return is_even(pictures[-1]) and pictures[-1][1][0][2] > 0 and pictures[-1][1][0][:2] == (0, 0)


def is_a_fifth(pictures):
    """Warm white is 255, 150 and 60, and of that a fifth."""
    return is_even(pictures[-1]) and pictures[-1][1][0] == (51, 30, 12)


def goes_on_to_the_next(pictures):
    kinds = {'rainbow' if is_a_rainbow(picture) else 'one' if len(lit(picture)) == 1 else 'all' if is_even(picture) and lit(picture) else 'none' for picture in pictures}
    return kinds == {'rainbow', 'one', 'all'}


# What each effect has to do, by its name in the file. Behind the first word of a name with more to it stands how it was asked for.
LOOKS = {
    'the next pattern': goes_on_to_the_next, 'back and forth': goes_back_and_forth, 'theater chase': every_third, 'comet': has_a_tail,
    'fire': burns, 'police': swaps_halves, 'two in turn': takes_turns, 'random colors': is_by_chance, 'sparkle': sparkles, 'breathe': breathes,
    'fade between two': goes_there_and_back, 'gradient': goes_from_red_to_blue, 'rainbow': rainbow_runs, 'through the colors': goes_through_all,
    'many colors': lambda pictures: is_a_rainbow(pictures[-1]), 'a countdown': runs_empty, 'one by one': fills_up, 'running light': runs_on,
    'blink': blinks, 'a clock': tells_the_time, 'two halves': has_two_halves, 'one light': is_one_of_them(0), 'dark': is_dark,
    'how bright': is_a_fifth, 'in a color': is_all_blue, 'one light with all of it': is_one_of_them(-1), 'back and forth with all of it': goes_back_and_forth,
}


def read(printed: str) -> list[list]:
    """The pictures of each effect. The dark one that every strip begins with is left out, where another one follows it."""
    found = []
    for part in re.split(rf'^{MARK}\d+\n', printed.replace('\r\n', '\n'), flags=re.M)[1:]:
        pictures = []
        for line in part.splitlines():
            if not re.fullmatch(r'\d+( [0-9a-f]{6})*', line):
                continue
            time, *lights = line.split()
            pictures.append((int(time), tuple(tuple(bytes.fromhex(light)) for light in lights)))
        found.append(pictures[1:] if len(pictures) > 1 and not lit(pictures[0]) else pictures)
    return found


def is_mixed_of_them(pictures, shares) -> bool:
    """Whether each light has as much of the colors as in pure red and pure blue: then any other color goes with the same pictures."""
    if [picture[0] for picture in pictures] != [picture[0] for picture in shares]:
        return False
    pairs = [(light, share) for picture, pure in zip(pictures, shares) for light, share in zip(picture[1], pure[1])]
    if any(share[1] for _, share in pairs):
        return False

    def whole(channel):
        """The color itself, from the light that has the most of it and nothing of the other."""
        alone = [(light, share) for light, share in pairs if share[channel] and not share[2 - channel]]
        light, share = max(alone, key=lambda pair: pair[1][channel], default=((0, 0, 0), (1, 1, 1)))
        return [part / share[channel] for part in light]
    one, two = whole(0), whole(2)
    return all(abs(part - share[0] * one[at] - share[2] * two[at]) <= 2.5 for light, share in pairs for at, part in enumerate(light))


def one_round(pictures: list, enough: int = 40) -> list:
    """The pictures until it begins again, each with how long it is seen. Where chance makes every one new, some forty of them."""
    lights = [picture[1] for picture in pictures]
    waits = [after[0] - before[0] for before, after in zip(pictures, pictures[1:])]
    if len(pictures) < PICTURES - 1:
        # It has an end, and what stands then stays for a while. Nobody looks on for a whole minute until a strip is empty.
        return list(zip([min(wait, 500) for wait in waits] + [1500], lights))
    rounds = (many for many in range(1, len(lights) // 2 + 1) if lights[:-many] == lights[many:] and waits[:-many] == waits[many:])
    many = next(rounds, enough)
    step = -(-many // MOST_SHOWN)
    return [(sum(waits[at:min(at + step, many)]), lights[at]) for at in range(0, many, step)]


def mark(effects: list[dict]) -> int:
    """FNV-1a over all that is run. A test of the program holds the file to it, so that no picture is older than its effect."""
    value = 0xcbf29ce484222325
    for effect in effects:
        for part in (effect['name'], effect['lines'], effect.get('in_pure') or ''):
            for byte in part.encode('utf-8') + b'\0':
                value = (value ^ byte) * 0x100000001b3 % 2 ** 64
    return value


def shown(effects: list[dict], printed: str) -> bytes:
    """The file with the pictures: the mark, how many effects there are, and of each its name, whether it is made of the shares of its
    colors, how many lights there are, and every picture with how long it is seen. They are as bright as they can be."""
    seen = dict(zip((effect['name'] for effect in all_that_run(effects)), read(printed)))
    named = [effect for effect in effects if not effect['name'].endswith(' with all of it')]
    out = mark(effects).to_bytes(8, 'little') + bytes([len(named)])
    for effect in named:
        is_of_colors = bool(effect.get('in_pure'))
        # The button is pressed at every sixtieth look, and there are three patterns.
        enough = 180 if effect['name'] == 'the next pattern' else 40
        pictures = one_round(seen[effect['name'] + ' in pure colors' if is_of_colors else effect['name']], enough)
        most = max((part for _, lights in pictures for light in lights for part in light), default=0) or 255
        name = effect['name'].encode('utf-8')
        out += bytes([len(name)]) + name + bytes([is_of_colors, len(pictures[0][1])]) + len(pictures).to_bytes(2, 'little')
        for wait, lights in pictures:
            out += min(wait, 65_535).to_bytes(2, 'little') + bytes(part * 255 // most for light in lights for part in light)
    return out


def score(effects: list[dict], printed: str) -> dict:
    """Which of them do what their name says. `printed` is all that the one program wrote."""
    seen, wrong = read(printed), []
    for at, effect in enumerate(effects):
        look = LOOKS.get(effect['name'])
        pictures = seen[at] if at < len(seen) else []
        if look is None:
            wrong.append(f"{effect['name']}: nobody says here what it has to look like")
        elif not pictures or not look(pictures):
            wrong.append(f"{effect['name']}: {len(pictures)} pictures, and they are not what its name says")
    names = [effect['name'] for effect in all_that_run(effects)]
    for effect in effects:
        if effect.get('in_pure'):
            pair = [seen[at] if at < len(seen) else [] for at in (names.index(effect['name']), names.index(effect['name'] + ' in pure colors'))]
            if not pair[0] or not is_mixed_of_them(*pair):
                wrong.append(f"{effect['name']}: in another color it is another effect")
    if 'it stopped with an error' in printed:
        wrong.append('one of them stopped with an error')
    return dict(total=len(effects), right=max(0, len(effects) - len(wrong)), wrong=wrong)


def engineering(summary: dict) -> list[str]:
    failed = []
    if summary.get('total', 0) < FEWEST:
        failed.append(f"{summary.get('total', 0)} effects for a strip, and there were {FEWEST}")
    if summary.get('wrong') != []:
        failed.append('wrong: ' + '; '.join(summary.get('wrong', ['?'])[:5]))
    if summary.get('right') != summary.get('total'):
        failed.append('not all of them do what their name says')
    return failed


def release_reasons(summary: dict) -> list[str]:
    return ['An effect for a strip is not right: ' + reason for reason in engineering(summary)]


def line(summary: dict | None) -> str:
    return f"Effects for a strip, run: {summary['right']} of {summary['total']} right. " if summary else ''


def draw(effects: list[dict], printed: str, path: Path) -> None:
    """Each effect as a block: the lights from left to right, and the time from above to below."""
    from PIL import Image, ImageDraw
    seen, wide, high, rows = read(printed), 150, 236, 44
    across = 7
    image = Image.new('RGB', (across * wide, -(-len(effects) // across) * high), (24, 24, 30))
    pen = ImageDraw.Draw(image)
    for at, effect in enumerate(effects):
        left, top = at % across * wide + 8, at // across * high + 6
        pen.text((left, top), effect['name'][:22], fill=(235, 235, 235))
        for down, (_, lights) in enumerate(seen[at][:rows]):
            size = min(16, 132 // max(len(lights), 1))
            for place, light in enumerate(lights):
                # They are told to be dim, and a picture of that would be dark.
                shown = tuple(min(255, part * 5) for part in light)
                pen.rectangle((left + place * size, top + 16 + down * 5, left + place * size + size - 2, top + 19 + down * 5), fill=shown)
    image.save(path)


def main() -> int:
    asked = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    asked.add_argument('--checker', required=True)
    asked.add_argument('--keep', default='')
    asked.add_argument('--picture', default='')
    asked.add_argument('--write', default='')
    options = asked.parse_args()
    listed = subprocess.run([options.checker, 'strips'], capture_output=True, check=True).stdout
    effects = json.loads(listed.decode('utf-8'))
    with tempfile.TemporaryDirectory() as folder_name:
        folder = Path(options.keep or folder_name)
        folder.mkdir(parents=True, exist_ok=True)
        source, built = folder / 'strips.rs', folder / 'strips.exe'
        source.write_text(program(effects, KIT.read_text(encoding='utf-8')), encoding='utf-8', newline='\n')
        made = subprocess.run(['rustc', '--edition', '2021', '-o', str(built), str(source)], capture_output=True)
        if made.returncode != 0:
            print(made.stderr.decode('utf-8', 'replace')[-6000:])
            return 1
        printed = subprocess.run([str(built)], capture_output=True, timeout=120).stdout.decode('utf-8')
    if options.write:
        Path(options.write).write_bytes(shown(effects, printed))
        print(options.write, Path(options.write).stat().st_size, 'bytes')
    elif SHOWN.read_bytes() != shown(effects, printed):
        print('answers/strips.bin has other pictures. Write it again with --write')
        return 1
    if options.picture:
        draw(effects, printed, Path(options.picture))
    summary = score(effects, printed)
    for row in summary['wrong']:
        print('WRONG', row)
    print(f"{summary['right']} of {summary['total']} effects do what their name says")
    return 1 if engineering(summary) else 0


if __name__ == '__main__':
    sys.exit(main())
