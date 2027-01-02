"""How the titles of Round 30 were chosen: a fixed rule, written before any of them was read. Python 3.11+, standard library only.

`search` asks the public interface of Stack Exchange for the titles with a word in them, 100 at a time. `asks_for_program` keeps those that name a
thing that acts and say what it shall do, and have no word of trouble. A digit of the hash of each title put it into the open half or the sealed one.
Which of the kept titles want a program that the library can do was read afterwards, by title alone.
"""
import gzip
import hashlib
import json
import re
import urllib.parse
import urllib.request

ACTS = 'servo|relay|led|leds|light|lights|lamp|lcd|oled|display|screen|motor|motors|buzzer|stepper|fan|pump|speaker|neopixel|neopixels|strip|7[- ]segment|seven[- ]segment|matrix|solenoid|valve|lock|siren|ssd1306|1602|16x2|tm1637|max7219'
DOES = 'turn|turns|turning|control|controlling|controls|display|displaying|show|showing|print|printing|move|moving|moves|rotate|rotating|sweep|sweeping|blink|blinking|blinks|count|counter|counting|press|pressed|pressing|when|every|if|until|after|play|playing|toggle|toggling|switch|switching|run|running|start|starting|stop|stopping|activate|activating|trigger|triggering|triggered|hold|holding|held|scroll|scrolling|fade|fading|dim|dimming|beep|make|making|open|close|drive|driving|set|change|changing|with|using'
TROUBLE = "not|cannot|no|never|n't|error|errors|problem|problems|issue|issues|why|wrong|fail|fails|failing|failed|failure|trouble|troubles|stuck|strange|weird|unexpected|unexpectedly|randomly|noise|burn|burnt|burning|heat|hot|heating|smoke|difference|which|what|whats|is|are|does|do|possible|best|should|vs|versus|compile|compiling|damage|supply|voltage|current|resistor|resistors|capacitor|transistor|transistors|mosfet|mosfets|freeze|freezes|freezing|hang|hangs|crash|crashes|crashing|reset|resets|resetting|restart|restarts|jitter|jittering|jitters|shaking|flicker|flickering|flickers|garbage|garbled|gibberish|blank|dead|broken|help|understand|explain|explanation|library|libraries|attiny|uno|mega|nano|leonardo|interference|interferes|conflict|conflicting|delayed|slow|slows|lag|lagging|unable|incorrect|instead|only|without|but|class|array|pointer|function|object|struct|ghost|debounce|debouncing|unstable|inconsistent|incompatible|schematic|circuit|wiring|wire|wires|connect|connecting|connection|battery|batteries|watts|amp|amps|ma|mah|volt|volts|5v|12v|220v|230v|ac"


def search(site, word, page, tagged=''):
    wanted = dict(site=site, title=word, page=page, pagesize=100, order='desc', sort='votes')
    if tagged:
        wanted['tagged'] = tagged
    address = 'https://api.stackexchange.com/2.3/search/advanced?' + urllib.parse.urlencode(wanted)
    request = urllib.request.Request(address, headers={'Accept-Encoding': 'gzip', 'User-Agent': 'liyab-study/0.1 (titles only)'})
    with urllib.request.urlopen(request, timeout=30) as reply:
        raw = reply.read()
        if reply.headers.get('Content-Encoding') == 'gzip':
            raw = gzip.decompress(raw)
    return json.loads(raw.decode('utf-8'))


def asks_for_program(title):
    words = re.findall(r"[a-z0-9']+", title.lower())
    if not 3 <= len(words) <= 24:
        return False
    plain = ' '.join(words)
    if re.search(rf"\b({TROUBLE})\b|n't\b", plain):
        return False
    return bool(re.search(rf'\b({ACTS})\b', plain)) and bool(re.search(rf'\b({DOES})\b', plain))


def half_of(title):
    return 'open' if int(hashlib.sha256(title.encode('utf-8')).hexdigest()[0], 16) < 9 else 'sealed'
