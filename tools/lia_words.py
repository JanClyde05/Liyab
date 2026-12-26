"""What Lia says, as it is said, and how two texts are compared as words.

Three tools read this: `make_lia.py` records her voice, `check_voice.py` listens to the
recordings with a speech recogniser, and `check_lessons.py` reads the lessons before
either. It needs nothing but Python, so each of them can use it in its own environment.
"""
import json
import re
import struct
from difflib import SequenceMatcher
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BANK = ROOT / 'assets' / 'lia.bank'
# Her short lines, by key, without their recordings. The bank is too large for the
# repository, and this is what a Liyab built without the bank shows of her.
WORDS = ROOT / 'assets' / 'lia.words.json'
LESSONS = ROOT / 'crates' / 'liyab-core' / 'lessons'
# What she says in Ask that is no step of a lesson: her notes, the parts and the words of
# the libraries, the crates, the numbered errors, the boards. The program is the one that
# knows them, and writes them here: `liyab-check ask-lines assets\lia.ask.json`. A test
# of the program holds this file to what the program says now.
ASK = ROOT / 'assets' / 'lia.ask.json'

# Short lines for what happens in the program. A number at the end is one of several ways
# to say the same thing, so that she does not repeat herself.
CLIPS = {
    'hello': "Hi, I'm Lia! Ready to light up your first pin? Let's write some Rust!",
    'hello2': 'Welcome back! Lia here. What shall we build today?',
    'hello3': 'Hi again! Ready to write some Rust?',
    'check1': 'Let me check your code!',
    'check2': 'A quick trip through the compiler!',
    'check3': 'Checking those types!',
    'check4': 'Borrow checker, do your thing!',
    'check5': 'Cargo is on the case!',
    'ok1': 'It builds! Nice work!',
    'ok2': 'All clear! Ready for the board?',
    'ok3': 'High five! Rust says yes!',
    'ok4': 'Zero errors! Clean as a whistle!',
    'ok5': 'The compiler is happy, and so am I!',
    # It builds, and the compiler has something to say: none of these may say that all is clear.
    'tip1': 'It builds! Rust has a tip for you in Problems.',
    'tip2': 'It builds, with a small note from the compiler.',
    'tip3': 'It works! One line could be tidier.',
    'tip4': 'Good to go! Have a look at the yellow mark.',
    'up1': 'Rust up! Sending your sketch.',
    'up2': 'Off to the chip we go!',
    'up3': 'Here comes the firmware!',
    'up4': 'Flash time! Hold on tight!',
    'up5': 'Sending bytes down the wire!',
    'sent1': 'Rust landed! Upload complete.',
    'sent2': 'Your board has new code!',
    'sent3': 'Uploaded! Time to see it in action!',
    'sent4': 'Flashed and ready! Go look at your board!',
    'sent5': 'Touchdown! Your chip is running Rust!',
    'oops1': "Let's follow the first error together.",
    'oops2': 'We have a clue. Take a look at Problems.',
    'oops3': "Let's see where it stopped.",
    'oops4': 'No worries. Errors are how Rust teaches.',
    'oops5': 'Almost there! One fix at a time.',
    # An upload that did not get onto the board. The program built, so none of these
    # speaks of an error in it or of the Problems tab.
    'lost1': "It did not reach the board. Let's see why.",
    'lost2': "No landing this time. Let's check the board.",
    'lost3': "That did not go through. Let's find out why.",
    'lost4': 'Your code is fine. It just did not get there.',
    'lost5': 'Not on the board yet. One thing at a time.',
    'finish1': 'You did it! One more lesson in the bag!',
    'finish2': 'Lesson complete! You are getting good at this!',
    'finish3': 'Another one done! On to the next!',
    'bye1': 'Bye for now! See you soon!',
    'bye2': 'Good work today! Come back soon!',
    'bye3': 'See you next time! Keep the flame going!',
    'name': 'Lia. Liyab.',
}

# Her name and the name of the program are Tagalog. English spelling rules get both wrong,
# so they are given to the voice as sounds: Lia is LEE-ya, stress first; liyab (a blaze) is
# said quickly, li-YAB, stress last (Wiktionary: /liˈjab/, "mabilis").
NAME = re.compile(r'\b(Liyab|Lia)\b')
SOUND = {'Lia': 'lˈiːja', 'Liyab': 'lijˈab'}

# Names of parts and short forms a lesson writes, and how they are said. A short form that
# is not here and is all capitals is said letter by letter (GPIO, ADC, PWM).
SAID = [
    ('28BYJ-48', '28 B Y J 48'), ('74HC595', '74 H C 595'), ('WHO_AM_I', 'who am I'),
    ('ESP32-CAM', 'E S P 32 cam'), ('CMSIS-DAP', 'sim sis dap'), ('ATmega328P', 'A T mega 328 P'),
    ('STMicroelectronics', 'S T micro electronics'), ('DFPlayer', 'D F player'), ('MOSFETs', 'mosfets'),
    ('LiPo', 'lie po'), ('pH', 'P H'), ('KiB', ' kibibytes'), ('QoS', 'Q O S'), ('NeoPixel', 'neo pixel'),
    ('RefCellDevice', 'ref cell device'), ('RefCell', 'ref cell'), ('PhantomData', 'phantom data'), ('JavaScript', 'java script'), ('XSHUT', 'X shut'),
    ('FAT32', 'fat 32'), ('STBY', 'standby'), ('GRBL', 'gerbil'), ('0001.mp3', 'zero zero zero one dot M P 3'),
    ('0002.mp3', 'zero zero zero two dot M P 3'), ('mp3', 'M P 3'), ('memory.x', 'memory dot x'), ('L/R', 'L R'),
    ('dht11', 'D H T 11'), ('dht22', 'D H T 22'), ('0o', 'zero O'), ('assert_eq', 'assert E Q'), ('wait_ms', 'wait M S'),
    ('eq_ignore_ascii_case', 'E Q ignore askey case'),
    ('CONNACK', 'con ack'), ('ASCII', 'askey'), ('dBm', 'D B M'), ('LEDs', 'L E Ds'),
    ('Duty10Bit', 'duty ten bit'), ('FnMut', 'F N mute'), ('PartialOrd', 'partial ord'),
    ('PartialEq', 'partial E Q'), ('AtomicBool', 'atomic bool'), ('StaticCell', 'static cell'),
    ('embedded-hal', 'embedded hal'), ('serde-json-core', 'serde jason core'),
    ('H-bridge', 'H bridge'), ('1 0 1 0', 'one, zero, one, zero'),
    ('from_utf8', 'from U T F 8'), ('atan2', 'A tan two'), ('ssd1306', 'S S D 13 06'),
    ('to_le_bytes', 'to L E bytes'), ('from_le_bytes', 'from L E bytes'),
    ('from_be_bytes', 'from B E bytes'), ('recv_from', 'receive from'),
    ('dns_query', 'D N S query'), ('pool.ntp.org', 'pool dot N T P dot org'),
    ('example.com', 'example dot com'), (' A0', ' A zero'),
    ('09:05', 'zero nine, colon, zero five'), ('9:5', 'nine, colon, five'),
    ('00:00', 'zero zero, colon, zero zero'), (' 02x', ' zero two x'), (' 0x ', ' zero x '),
    ('ESP-NOW', 'E S P now'), ('ESP32', 'E S P 32'), ('ESP8266', 'E S P 82 66'),
    ('WiFi', 'Wi-Fi'), ('WIFI', 'Wi-Fi'),
    ('I2C', 'I two C'), ('I2S', 'I two S'), ('UART', 'you art'), ('USART', 'you sart'),
    ('1-Wire', 'one wire'), ('OLED', 'O led'), ('EEPROM', 'E E prom'), ('RTOS', 'R toss'),
    ('MOSI', 'mosey'), ('MISO', 'me so'), ('GND', 'ground'), ('LoRa', 'lora'),
    ('JSON', 'jason'), ('NMEA', 'N M E A'), ('IoT', 'I O T'), ('SoC', 'S O C'),
    ('MicroPython', 'micro python'), ('RISC-V', 'risk five'), ('RISC', 'risk'), ('JTAG', 'jay tag'), ('TOML', 'tommel'), ('CMOS', 'sea moss'),
    ('ASIC', 'ay sick'), ('PSRAM', 'P S ram'), ('SRAM', 'S ram'), ('mDNS', 'M D N S'), ('mAh', 'M A H'), ('Xtensa', 'ex tensa'),
    ('GHz', ' gigahertz'), ('MHz', ' megahertz'), ('kHz', ' kilohertz'),
    ('°C', ' degrees Celsius'), ('°', ' degrees'), ('%', ' percent'),
    ('kΩ', ' kilo ohms'), ('Ω', ' ohms'), ('µs', ' microseconds'), ('µA', ' microamps'),
    ('µF', ' microfarads'),
    ('esp_hal', 'E S P hal'), ('esp_println', 'E S P print line'),
    ('esp_backtrace', 'E S P back trace'), ('esp_radio', 'E S P radio'),
    ('esp_rtos', 'E S P R toss'), ('esp_alloc', 'E S P alloc'),
    ('println!', 'print line'), ('print!', 'print'), ('panic!', 'panic'), ('rustfmt', 'rust F M T'),
    ('delay_millis', 'delay millis'), ('delay_micros', 'delay micros'),
    ('no_std', 'no standard library'), ('no_main', 'no main'),
    ("Output<'_>", 'Output, with a lifetime'), ("'_", 'tick underscore'),
    ("'static", 'static'),
    ('&mut', 'ampersand mute'), ('&', 'ampersand '), ('+=', 'plus equals'),
    ('-=', 'minus equals'), ('==', ' equals equals '), ('!=', ' not equals '),
    ('<<', ' shift left '), ('>>', ' shift right '), ('->', ' arrow '), ('=>', ' arrow '),
    ('=', ' equals '), ('::', ' '), ('_', ' '), ('.await', ' dot await'),
    ('?', '?'),
]
# Said as the word they spell, or ordinary words that happen to be in capitals.
AS_WORDS = {'RAM', 'ROM', 'LED', 'NOT', 'AND', 'OR', 'ON', 'OFF', 'HIGH', 'LOW', 'OK', 'NO', 'YES', 'PIN',
            'GET', 'POST', 'PUT', 'NAND', 'NOR', 'FIFO', 'MAC', 'HAL', 'PAC', 'SIM', 'ACK', 'NACK', 'A', 'I',
            'COM', 'PING', 'PONG', 'DONE', 'BOOT', 'RESET', 'TODO', 'SET', 'CLEAR', 'READ', 'WRITE', 'OUT', 'IN',
            'MAX', 'BUSY', 'COMMAND', 'CONNECT', 'PUBLISH', 'SUBSCRIBE', 'ECHO', 'TRIG', 'DRY', 'WET', 'CAN',
            'ERROR', 'READY', 'START', 'STOP', 'DATA', 'TIME', 'ZONE', 'HOURS', 'OTHER', 'SENSOR', 'TOPIC',
            'BROKER', 'CLIENT', 'HOST', 'PORT', 'SERVER', 'LIGHT', 'NEWEST', 'EVENTS', 'ROUNDS', 'TABLE',
            'SAMPLES', 'LIMIT', 'GREETING', 'WAKES', 'TOP', 'BOTTOM', 'MOSFET', 'YOUR', 'NAME',
            'PASSWORD', 'ANALOG', 'ARM', 'ELF', 'FET', 'DIP', 'LAN', 'GATT', 'GAP', 'MEMS', 'BOOTSEL'}
UNITS = [
    ('ms', 'milliseconds'), ('mA', 'milliamps'), ('mV', 'millivolts'), ('mm', 'millimetres'),
    ('cm', 'centimetres'), ('Hz', 'hertz'), ('V', 'volts'), ('s', 'seconds'), ('m', 'metres'),
    ('A', 'amps'), ('W', 'watts'), ('bps', 'bits per second'), ('kB', 'kilobytes'), ('MB', 'megabytes'),
]


def letters(match):
    """A short form in capitals, with the figures of a part number said in pairs."""
    out = []
    for run in re.findall(r'[A-Z]+|\d+', match.group(0)):
        if run.isdigit():
            out.append(f'{run[:2]} {run[2:]}' if len(run) == 4 else run)
        elif run == 'LED':
            out.append('L E D')
        elif run == 'A' and any(ch.isdigit() for ch in match.group(0)):
            # The letter in the name of a part, and no article: A4988, PCF8574A.
            out.append('ay')
        elif run in AS_WORDS:
            out.append(run.lower())
        else:
            out.append(' '.join(run))
    return ' '.join(out)


def speak_as(text):
    """A caption as it is given to the voice. The two names stay as they are written."""
    for written, spoken in SAID:
        text = text.replace(written, spoken)
    # A calculator's 2A is two A, not two amps. Say each digit in a nondecimal
    # result before the unit pass, without changing real measurements like 2 A.
    if re.search(r'\b(?:hexadecimal|binary|octal), base ', text):
        digits = 'zero one two three four five six seven eight nine'.split()

        def read_digits(match):
            return ' '.join(digits[int(ch)] if ch.isdigit() else ch for ch in match[0])

        text = re.sub(r'(?<=prints as )[0-9A-F]+\b', read_digits, text)
    # An address and the name of a part keep their letters: 0x5A is no five amps, and neither is a PCF8574A.
    kept = []

    def keep(match):
        kept.append(match[0])
        return f'\x00{len(kept) - 1}\x00'

    text = re.sub(r'\b(?:0x[0-9A-Fa-f]+|[A-Z][A-Z-]*\d+[A-Z]+)\b', keep, text)
    for unit, name in UNITS:
        text = re.sub(rf'(?<=\d)\s?{unit}\b', f' {name}', text)
    text = re.sub('\x00(\\d+)\x00', lambda m: kept[int(m.group(1))], text)
    # 0x76 is said hex seven six: figure by figure, as an address is read out.
    text = re.sub(r'\b0x([0-9A-Fa-f]+)\b', lambda m: 'hex ' + ' '.join(m.group(1).upper()), text)
    text = re.sub(r'\b([ui])(8|16|32|64|128|size)\b', r'\1 \2', text)
    text = re.sub(r'\bf(32|64)\b', r'F \1', text)
    text = re.sub(r'\bfn\b', 'F N', text)
    text = re.sub(r'\bcfg\b', 'C F G', text)
    # Words of Rust that are written short and said long.
    for written, spoken in (('str', 'stir'), ('impl', 'imple'), ('enum', 'ee-num'), ('async', 'A sync'),
                            ('recv', 'receive'), ('utf8', 'U T F 8'), ('usize', 'you size')):
        text = re.sub(rf'\b{written}\b', spoken, text)
    text = re.sub(r'\bmut\b', 'mute', text)
    text = re.sub(r'\bled\b', 'L E D', text)
    text = re.sub(r'\b[A-Z][A-Z0-9]*[A-Z0-9]\b(?:-[A-Z0-9]+\b)*', letters, text)
    return re.sub(r'\s+', ' ', text).strip()


def lines():
    """Every line she has a recording for: its name in the bank and its caption."""
    yield from CLIPS.items()
    for path in sorted(LESSONS.glob('*/*.toml')):
        source = path.read_text(encoding='utf8')
        name = re.search(r'^id = "([\w-]+)"', source, re.M).group(1)
        steps = re.findall(r'^say = (".*")\s*$', source, re.M)
        if len(steps) != source.count('[[step]]'):
            raise ValueError(f'{path}: expected one single-line TOML string per step')
        for n, raw in enumerate(steps):
            yield f'{name}/{n}', json.loads(raw)
    workshops = json.loads((LESSONS / 'workshops.json').read_text(encoding='utf8'))
    for lesson in workshops:
        for index, step in enumerate(lesson['step']):
            yield f"{lesson['id']}/{index}", step['say']
    # Her answers in Ask, in the order the program lists them.
    yield from json.loads(ASK.read_text(encoding='utf8')).items()


def bank(path=BANK):
    """The recordings as they are in the program: name -> (Ogg bytes, samples, caption)."""
    pack = Path(path).read_bytes()
    size = struct.unpack('<I', pack[:4])[0]
    index = json.loads(pack[4:4 + size])
    body = pack[4 + size:]
    return {key: (body[at:at + n], samples, text) for key, (at, n, samples, text) in index.items()}


SMALL = {
    'zero': 0, 'oh': 0, 'nought': 0, 'one': 1, 'two': 2, 'three': 3, 'four': 4, 'five': 5, 'six': 6, 'seven': 7,
    'eight': 8, 'nine': 9, 'ten': 10, 'eleven': 11, 'twelve': 12, 'thirteen': 13, 'fourteen': 14,
    'fifteen': 15, 'sixteen': 16, 'seventeen': 17, 'eighteen': 18, 'nineteen': 19,
}
TENS = {'twenty': 20, 'thirty': 30, 'forty': 40, 'fifty': 50, 'sixty': 60, 'seventy': 70, 'eighty': 80,
        'ninety': 90}
# What a recogniser writes for a word that is right. Both texts are brought to the left one.
SAME = {
    'leah': 'lia', 'leia': 'lia', 'liya': 'lia', 'lea': 'lia', 'leeya': 'lia', 'leeyah': 'lia', 'liyah': 'lia',
    'lia': 'lia', 'lya': 'lia', 'leya': 'lia', 'lija': 'lia', 'liah': 'lia',
    'leeyab': 'liyab', 'liab': 'liyab', 'leab': 'liyab', 'liyap': 'liyab', 'leyab': 'liyab', 'liap': 'liyab',
    'leahb': 'liyab', 'lijab': 'liyab', 'liyabh': 'liyab', 'lyab': 'liyab',
    'okay': 'ok', 'metres': 'meters', 'metre': 'meter', 'millimetres': 'millimeters',
    'centimetres': 'centimeters', 'colour': 'color', 'colours': 'color', 'colors': 'color',
    'mute': 'mut', 'mutt': 'mut', 'jason': 'json', 'mosey': 'mosi', 'cheque': 'check',
}


def words(text):
    """A text as bare words, so that what was meant and what was heard can be compared.

    How a thing is written is not how it is said, and a recogniser writes what it hears in
    its own way: ESP32 for E S P thirty two, 25 for twenty five, it's for its. So both are
    brought to one way of writing: small letters, number words as figures, letters and
    figures taken apart, letters said one by one joined again, and figures side by side
    joined into one number.
    """
    text = text.lower().replace("'", '').replace('’', '').replace('-', ' ')
    text = re.sub(r'(?<=\d),(?=\d{3}\b)', '', text)
    text = re.sub(r'(?<=[a-z])(?=\d)|(?<=\d)(?=[a-z])', ' ', text)
    raw = re.findall(r'\d+(?:\.\d+)?|[a-z]+', text)
    out = []
    for word in raw:
        word = SAME.get(word, word)
        if word in SMALL:
            word = str(SMALL[word])
        elif word in TENS:
            word = str(TENS[word])
        out.append(word)
    joined = []
    for word in out:
        last = joined[-1] if joined else ''
        if word.isdigit() and last.isdigit():
            if len(last) == 2 and last[1] == '0' and last != '10' and len(word) == 1:
                # twenty and five are 25.
                joined[-1] = str(int(last) + int(word))
            else:
                # Figures read out one by one, or the pairs of a part number.
                joined[-1] = last + word
        else:
            joined.append(word)
    # Letters said one by one (g p i o) are one word (gpio).
    spelled = []
    run = []
    for word in joined + ['']:
        if len(word) == 1 and word.isalpha():
            run.append(word)
            continue
        if run:
            spelled.append(''.join(run))
            run = []
        if word:
            spelled.append(word)
    return spelled


def alike(meant, heard):
    """How alike two texts are as words, from nothing to one, and the words that differ."""
    a = words(speak_as(meant))
    b = words(heard)
    # A short form may be heard as one word or letter by letter; compare without spaces too.
    ratio = SequenceMatcher(None, a, b).ratio()
    tight = SequenceMatcher(None, ''.join(a), ''.join(b)).ratio()
    differ = []
    for tag, i1, i2, j1, j2 in SequenceMatcher(None, a, b).get_opcodes():
        if tag != 'equal':
            differ.append(f"{' '.join(a[i1:i2]) or '-'} > {' '.join(b[j1:j2]) or '-'}")
    return max(ratio, tight), differ
