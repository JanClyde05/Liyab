"""Makes the page that says what to click and what to paste to send Liyab IDE to the Microsoft Store, in the order Partner Center asks for it.

    python packaging/store_page.py [--package FILE.msix] [--out FOLDER] [--online]

The texts come from docs/STORE-LISTING.md, where each stands in a block of its own. Nothing is typed twice: change a word there, and make the page again.
Before it writes anything it looks at all that Partner Center would object to: how long each text is, how large each picture, what the package says of
itself, and that the description has no web address and no code in it. --online also opens the page about privacy, as Microsoft's testers will.

The page, the pictures and the package stand together in the folder (scratch/store-upload), so that one folder is all that is needed.
"""

import argparse
import base64
import hashlib
import html
import json
import re
import shutil
import struct
import sys
import urllib.request
import xml.etree.ElementTree as ElementTree
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTING = ROOT / "docs" / "STORE-LISTING.md"
PICTURES = ROOT / "docs" / "pictures" / "store"

# What the product is in Partner Center. The publisher is that of the account, the same as for Kislap. The first line is what Partner Center makes of the
# name, and is compared with the page "Product identity" by whoever sends it in.
IDENTITY = {
    "Package/Identity/Name": "JanClydeJC.LiyabIDE",
    "Package/Identity/Publisher": "CN=F7C8CE3C-64FB-4130-8632-68FAB51710D9",
    "Package/Properties/PublisherDisplayName": 'Jan Clyde "JC"',
}
VERSION = "1.1.0.0"
DASHBOARD = "https://partner.microsoft.com/dashboard/apps-and-games/overview"


def stop(words):
    sys.exit(f"STOPPED: {words}")


def listing():
    """Every block of the listing by its heading. A heading may have several blocks."""
    blocks, heading = {}, None
    text = LISTING.read_text(encoding="utf-8").replace("\r\n", "\n")
    for piece in re.finditer(r"^## (.+?)$|^```text\n(.*?)\n```$", text, re.M | re.S):
        if piece.group(1):
            heading = piece.group(1).strip()
            blocks.setdefault(heading, [])
        elif heading:
            blocks[heading].append(piece.group(2))
    captions = re.findall(r"\*\*\d+\. `([^`]+\.png)`\*\*.*?```text\n(.*?)\n```", text, re.S)
    return blocks, captions


def one(blocks, heading):
    found = next((value for name, value in blocks.items() if name.startswith(heading)), None)
    if not found:
        stop(f"docs/STORE-LISTING.md has no block under \"{heading}\"")
    return found[0]


def size_of_png(path):
    head = path.read_bytes()[:26]
    if head[:8] != b"\x89PNG\r\n\x1a\n":
        stop(f"{path.name} is no PNG file")
    return struct.unpack(">II", head[16:24])


def within(name, text, most):
    if not text.strip():
        stop(f"{name} is empty")
    if len(text) > most:
        stop(f"{name} has {len(text)} letters, and {most} is the most")


def looked_at(blocks, captions):
    """Everything Partner Center or a tester would object to, before anybody has pasted a word."""
    description = one(blocks, "Description")
    within("The description", description, 10_000)
    addresses = re.findall(r"https?://\S+|www\.\S+|\b[\w-]+\.(?:com|org|io|net)\b", description)
    if addresses or re.search(r"[<>`{}]", description):
        stop(f"The description has a web address or code in it, and Microsoft asks for neither: {addresses}")
    if "internet" not in description.split("\n\n")[0]:
        stop("The description has to begin with what Liyab depends on (policy 10.2.4)")
    short = one(blocks, "Short description")
    within("The short description", short, 270)
    features = one(blocks, "Product features").splitlines()
    if len(features) > 20:
        stop(f"{len(features)} features, and 20 is the most")
    for feature in features:
        within(f"The feature \"{feature[:30]}\"", feature, 200)
    terms = one(blocks, "Search terms").splitlines()
    if len(terms) > 7 or sum(len(term.split()) for term in terms) > 21 or any(len(term) > 40 for term in terms):
        stop("Seven search terms at most, of 40 letters each and 21 words in all")
    for needed in one(blocks, "Additional system requirements").splitlines():
        within(f"The requirement \"{needed[:30]}\"", needed, 200)
    within("The notes for certification", one(blocks, "Notes for certification"), 2_000)
    within("The reason for runFullTrust", one(blocks, "Restricted capabilities"), 2_000)
    if not 4 <= len(captions) <= 10:
        stop(f"{len(captions)} screenshots: between 4 and 10 are wanted")
    for name, caption in captions:
        within(f"The caption of {name}", caption, 200)
        width, height = size_of_png(PICTURES / name)
        if width < 1366 or height < 768:
            stop(f"{name} is {width} x {height}, and 1366 x 768 is the least")
    for name, wanted in (("tile-300.png", (300, 300)), ("poster-1440x2160.png", (1440, 2160)), ("box-2160.png", (2160, 2160)), ("hero-1920x1080.png", (1920, 1080))):
        if size_of_png(PICTURES / name) != wanted:
            stop(f"{name} is not {wanted[0]} x {wanted[1]}")
    for text in (value for values in blocks.values() for value in values):
        if re.search(r"TODO|TBD|@@|\bxxx\b", text, re.I):
            stop(f"Something is not written yet: {text[:80]}")
    return description, short, features, terms


def package_says(path):
    """What the package says of itself, which Partner Center compares with the product."""
    with zipfile.ZipFile(path) as package:
        manifest = ElementTree.fromstring(package.read("AppxManifest.xml"))
        names = package.namelist()
    space = {"m": "http://schemas.microsoft.com/appx/manifest/foundation/windows10"}
    identity = manifest.find("m:Identity", space)
    said = {
        "Package/Identity/Name": identity.get("Name"),
        "Package/Identity/Publisher": identity.get("Publisher"),
        "Package/Properties/PublisherDisplayName": manifest.findtext("m:Properties/m:PublisherDisplayName", namespaces=space),
    }
    if said != IDENTITY:
        stop(f"The package says {said}, and the product has {IDENTITY}")
    if manifest.findtext("m:Properties/m:DisplayName", namespaces=space) != "Liyab IDE" or identity.get("Version") != VERSION:
        stop("The package has another name or version than the listing")
    if any(name.startswith("AppxSignature") for name in names):
        stop("This package is signed for a test. The Store wants the one that is not signed")
    return path.stat().st_size


STYLE = """
:root { color-scheme: dark; }
* { box-sizing: border-box; }
body { margin: 0; background: #0d0e12; color: #e4e4e7; font: 15px/1.58 "Segoe UI", system-ui, sans-serif; }
main { max-width: 900px; margin: 0 auto; padding: 26px 22px 120px; }
header { display: flex; gap: 20px; align-items: center; margin: 10px 0 24px; }
header img { width: 84px; height: 84px; border-radius: 18px; }
h1 { font-size: 27px; margin: 0 0 2px; color: #fff; letter-spacing: -.3px; }
h2 { font-size: 19px; margin: 0; color: #ff8a4c; }
h3 { font-size: 15px; margin: 24px 0 6px; color: #fff; }
p, li { color: #d4d4d8; } p { margin: 8px 0; } ul, ol { margin: 8px 0; padding-left: 22px; } li { margin: 5px 0; }
b { color: #fff; } a { color: #ff8a4c; } .soft { color: #a1a1aa; font-size: 13.5px; }
nav { position: sticky; top: 0; z-index: 5; background: rgba(13,14,18,.94); border-bottom: 1px solid #23252d; backdrop-filter: blur(8px); }
nav > div { max-width: 900px; margin: 0 auto; padding: 10px 22px; display: flex; align-items: center; gap: 14px; }
.track { flex: 1; height: 8px; border-radius: 99px; background: #23252d; overflow: hidden; }
.track i { display: block; height: 100%; width: 0; border-radius: 99px; background: linear-gradient(90deg, #ff6b2c, #ffb26b); transition: width .5s cubic-bezier(.2,.8,.2,1); }
section { margin: 18px 0; border: 1px solid #23252d; border-radius: 16px; background: #13151b; overflow: hidden; }
section > .top { display: flex; align-items: center; gap: 14px; padding: 15px 18px; cursor: pointer; user-select: none; }
section > .top:hover { background: #171a21; }
.number { width: 32px; height: 32px; border-radius: 50%; display: grid; place-items: center; font-weight: 700; background: #2a1a12; color: #ff8a4c; flex: none; transition: .3s; }
section.done .number { background: #10b981; color: #06281d; }
section.done h2 { color: #8b8d98; }
.top .time { margin-left: auto; color: #8b8d98; font-size: 13px; white-space: nowrap; }
.inside { padding: 2px 20px 20px; border-top: 1px solid #23252d; }
section.shut .inside { display: none; }
.field { margin: 10px 0 14px; border: 1px solid #2a2d36; border-radius: 11px; background: #0f1116; overflow: hidden; }
.head { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 10px 8px 13px; border-bottom: 1px solid #23252d; }
.name { font-weight: 600; color: #fff; } .count { color: #71717a; font-size: 12.5px; margin-left: 8px; font-weight: 400; }
pre { margin: 0; padding: 12px 13px; white-space: pre-wrap; word-break: break-word; font: 13px/1.52 Consolas, "Cascadia Mono", monospace; color: #e4e4e7; max-height: 250px; overflow: auto; }
button { border: 0; border-radius: 99px; padding: 7px 17px; background: #ff6b2c; color: #1a0d06; font: 600 13px "Segoe UI", sans-serif; cursor: pointer; white-space: nowrap; transition: .15s; }
button:hover { background: #ff8a4c; } button.done { background: #34d399; }
button.next { padding: 9px 22px; margin-top: 12px; font-size: 14px; } button.quiet { background: #23252d; color: #e4e4e7; }
table { border-collapse: collapse; width: 100%; margin: 10px 0; } td, th { text-align: left; padding: 8px 12px 8px 0; border-bottom: 1px solid #23252d; vertical-align: top; }
th { color: #8b8d98; font-weight: 600; font-size: 13px; } td:first-child { color: #a1a1aa; width: 38%; } td b { color: #fff; }
.care { border-left: 3px solid #fbbf24; padding: 4px 0 4px 14px; margin: 14px 0; } .stop { border-left-color: #f87171; }
.picture { display: grid; grid-template-columns: 190px 1fr; gap: 14px; align-items: start; margin: 12px 0; }
.picture img { width: 100%; border-radius: 9px; border: 1px solid #2a2d36; display: block; } .picture .field { margin: 0 0 8px; } .picture pre { max-height: 76px; }
label.tick { display: flex; gap: 11px; align-items: flex-start; padding: 7px 0; cursor: pointer; } label.tick input { width: 18px; height: 18px; margin-top: 3px; accent-color: #ff6b2c; flex: none; }
kbd { background: #23252d; border-radius: 5px; padding: 1px 7px; font: 12.5px Consolas, monospace; color: #fff; }
footer { color: #71717a; font-size: 13px; margin-top: 30px; }
@media (max-width: 640px) { .picture { grid-template-columns: 1fr; } .top .time { display: none; } }
"""

SCRIPT = """
var KEY = 'liyab-store-guide';
var kept = {};
try { kept = JSON.parse(localStorage.getItem(KEY)) || {}; } catch (problem) {}
function keep() { try { localStorage.setItem(KEY, JSON.stringify(kept)); } catch (problem) {} }
function copyFrom(button) {
  var text = button.closest('.field').querySelector('pre').textContent;
  var done = function () {
    var said = button.textContent; button.textContent = 'Copied'; button.classList.add('done');
    setTimeout(function () { button.textContent = said; button.classList.remove('done'); }, 1400);
  };
  var byHand = function () {
    var box = document.createElement('textarea'); box.value = text; document.body.appendChild(box); box.select();
    document.execCommand('copy'); document.body.removeChild(box); done();
  };
  if (navigator.clipboard && window.isSecureContext) { navigator.clipboard.writeText(text).then(done, byHand); } else { byHand(); }
}
function draw() {
  var all = document.querySelectorAll('section[id]'), ready = 0;
  all.forEach(function (part) { var is = !!kept[part.id]; part.classList.toggle('done', is); part.querySelector('.number').textContent = is ? '\\u2713' : part.dataset.number; ready += is; });
  document.querySelector('.track i').style.width = (100 * ready / all.length) + '%';
  document.getElementById('told').textContent = ready + ' of ' + all.length + ' done';
}
function finished(id) {
  kept[id] = true; keep(); draw();
  var part = document.getElementById(id); part.classList.add('shut');
  var next = part.nextElementSibling;
  if (next && next.tagName === 'SECTION') { next.classList.remove('shut'); next.scrollIntoView({ behavior: 'smooth', block: 'start' }); window.scrollBy(0, -60); }
}
function turn(id) { document.getElementById(id).classList.toggle('shut'); }
function again() { kept = {}; keep(); location.reload(); }
document.querySelectorAll('label.tick input').forEach(function (box) {
  box.checked = !!kept[box.id]; box.addEventListener('change', function () { kept[box.id] = box.checked; keep(); });
});
var open = false;
document.querySelectorAll('section[id]').forEach(function (part) { if (!kept[part.id] && !open) { open = true; } else { part.classList.add('shut'); } });
draw();
"""


class Page:
    def __init__(self):
        self.parts, self.number = [], 0

    def begin(self, title, time):
        self.number += 1
        self.parts.append(
            f'<section id="part-{self.number}" data-number="{self.number}"><div class="top" onclick="turn(\'part-{self.number}\')"><div class="number">{self.number}</div>'
            f'<h2>{title}</h2><span class="time">{time}</span></div><div class="inside">'
        )

    def end(self, words="Done, next step"):
        self.parts.append(f'<button class="next" onclick="finished(\'part-{self.number}\')">{words}</button></div></section>')

    def say(self, *lines):
        self.parts.extend(lines)

    def field(self, name, text, most=None):
        count = f'<span class="count">{len(text)} of {most} letters</span>' if most else ""
        self.parts.append(
            f'<div class="field"><div class="head"><span class="name">{html.escape(name)}{count}</span><button onclick="copyFrom(this)">Copy</button></div>'
            f"<pre>{html.escape(text)}</pre></div>"
        )

    def tick(self, name, words):
        self.parts.append(f'<label class="tick"><input type="checkbox" id="tick-{name}"><span>{words}</span></label>')

    def table(self, rows, head=None):
        top = f"<tr>{''.join(f'<th>{cell}</th>' for cell in head)}</tr>" if head else ""
        self.parts.append("<table>" + top + "".join("<tr>" + "".join(f"<td>{cell}</td>" for cell in row) + "</tr>" for row in rows) + "</table>")


def path_of(path):
    return str(path).replace("/", "\\")


def made(blocks, captions, package, size, out):
    description, short, features, terms = looked_at(blocks, captions)
    addresses = dict(line.split(": ", 1) for line in one(blocks, "Privacy policy, website and support").splitlines())
    pictures = out / "pictures"
    page = Page()

    page.begin("Before you begin", "5 minutes")
    page.say("<p>Everything is in one folder: this page, the package and the pictures. Your developer account is open already, the one Kislap is in.</p>")
    page.say("<p>Five things only a person can see. The first two are what a tester at Microsoft meets first.</p>")
    page.tick("look", f"Start Liyab once: <b>{html.escape(path_of(out / 'try' / 'liyab.exe'))}</b>. Watch the opening to its end.")
    page.tick("hear", "Open the first lesson and listen to two steps through the speakers.")
    page.tick("keys", "Ask Lia something, press History, and close Liyab with its own button.")
    page.tick("board", "Upload a blink to the RP2040-Zero or to the ESP32-C3 Super Mini. Never to the thesis ESP32-S3.")
    page.tick("read", "Read the description in step 7 once, as a stranger would.")
    page.say(f'<p>And this page has to open in your browser, for the testers open it too: <a href="{addresses["Privacy policy URL"]}" target="_blank">the privacy policy</a>.</p>')
    page.end()

    page.begin("Reserve the name", "2 minutes")
    page.say(
        f'<ol><li>Open <a href="{DASHBOARD}" target="_blank">Partner Center, Apps and games</a> and sign in with the account of Kislap.</li>'
        "<li>Press <b>New product</b>, then <b>MSIX or PWA app</b>.</li><li>Paste the name, press <b>Check availability</b>, then <b>Reserve product name</b>.</li></ol>"
    )
    page.field("Name", one(blocks, "Product name"))
    page.say('<div class="care stop"><b>The name is taken?</b> Stop here and say so in the chat. The package has this name inside, letter for letter, and has to be made again with another one.</div>')
    page.end()

    page.begin("Compare three lines", "1 minute")
    page.say("<p>On the page of Liyab IDE, at the left: <b>Product management</b>, then <b>Product identity</b>. These three have to stand there exactly so, with every capital and every mark:</p>")
    page.table([(f"{name}", f"<b>{html.escape(value)}</b>") for name, value in IDENTITY.items()])
    page.say(
        "<p>The last two are those of your account, the same as for Kislap. The first one is what Microsoft makes of the name.</p>",
        '<div class="care stop"><b>One of them is different?</b> Stop here and copy the three lines into the chat. The package is made again with them, which takes some minutes. '
        "With another value inside, Partner Center refuses the upload, and nothing else on this page would mend that.</div>",
    )
    page.end("All three are the same, next step")

    page.begin("Pricing and availability", "1 minute")
    page.say("<p>Press <b>Start submission</b> on the page of the app. A list of six parts appears. Each has a <b>Save</b> button at its foot.</p>")
    page.table([
        ("Markets", "<b>All of them</b>, as it stands"),
        ("Audience", "<b>Public audience</b>"),
        ("Discoverability", "<b>Make this product available and discoverable in the Microsoft Store</b>"),
        ("Schedule", "Release <b>as soon as possible</b>, stop acquisition <b>never</b>"),
        ("Base price", "<b>Free</b>"),
        ("Free trial, sale, organizational licensing", "Leave them as they come"),
    ])
    page.end("Saved, next step")

    page.begin("Properties", "3 minutes")
    page.table([
        ("Category", "<b>Developer tools</b>"),
        ("Subcategory", "<b>Development kits</b>"),
        ("Secondary category", "<b>Education</b>"),
        ("Does this product access, collect, or transmit personal information?", "<b>No</b>. Nothing leaves the computer. The policy below is given all the same: a desktop program must always have one."),
    ])
    for name, address in addresses.items():
        page.field(name, address)
    page.say("<h3>Product declarations</h3>")
    page.table([
        ("Customers can install this product to alternate drives", "Leave it <b>ticked</b>"),
        ("Windows can include this product's data in automatic backups to OneDrive", "<b>Take the tick away</b>: the tools Liyab downloads are some gigabytes, and nobody wants them in a backup"),
        ("Tested to meet accessibility guidelines", "<b>Not</b> ticked. Liyab was not tested with a screen reader"),
        ("Incorporates generative AI features", "<b>Not</b> ticked. No AI model writes anything while Liyab runs"),
        ("All the others", "<b>Not</b> ticked"),
    ])
    page.say("<h3>System requirements</h3>")
    page.table([("Keyboard", "Minimum: ticked", "Recommended: ticked"), ("Mouse", "Minimum: ticked", "Recommended: ticked"), ("Memory", "Minimum: <b>4 GB</b>", "Recommended: <b>8 GB</b>"), ("The rest", "Leave it", "Leave it")])
    page.end("Saved, next step")

    page.begin("Age ratings", "3 minutes")
    page.say(
        "<ol><li>As the kind of product choose the one for tools and learning: <b>Reference, News, or Educational</b>, or <b>All Other App Types</b> where that is not offered. Not a game, and not social.</li>"
        "<li>Answer <b>No</b> to every question: no violence, no fear, no sexual content, no bad language, no drugs, no gambling. People do not talk to each other in Liyab and share nothing, "
        "it does not say where somebody is, nothing is bought, and it is no web browser.</li><li>Press <b>Save and generate</b>. It comes out as suitable for everyone.</li></ol>"
    )
    page.end("Saved, next step")

    page.begin("Packages", f"about {max(3, round(size / 1e6 / 60))} minutes")
    page.say(f"<p>Press <b>browse your files</b>, paste this path into the box <b>File name</b> of the window that opens, and press Enter. It has {size / 1e6:.0f} MB.</p>")
    page.field("The package", path_of(package))
    page.say(
        "<p>Wait until it says <b>Validated</b>. Under Device family, <b>Windows 10/11 Desktop</b> stays ticked, and nothing else.</p>",
        "<p>It may say that <code>runFullTrust</code> is a restricted capability and needs approval. That is expected, and step 9 has the reason to paste.</p>",
        '<div class="care stop"><b>An error about the name, the publisher or the version?</b> Copy its words into the chat.</div>',
    )
    page.end("Validated and saved, next step")

    page.begin("Store listing: English (United States)", "15 minutes")
    page.say("<p>Open <b>English (United States)</b>. If no language is there, add that one first. The name is filled in from the package.</p>")
    page.field("Description", description, 10_000)
    page.say('<div class="care"><b>What\'s new in this version:</b> leave it <b>empty</b>. Microsoft asks for that on a first submission.</div>')
    page.say("<h3>Product features, one box for each</h3>")
    for number, feature in enumerate(features, 1):
        page.field(f"Feature {number}", feature, 200)
    page.say("<h3>Screenshots for Desktop, in this order</h3><p>For each: upload the picture by its path, then paste its caption.</p>")
    for name, caption in captions:
        page.say(f'<div class="picture"><img src="pictures/{name}" alt=""><div>')
        page.field(name, path_of(pictures / name))
        page.field("Its caption", caption, 200)
        page.say("</div></div>")
    page.say("<h3>Store logos, and the large picture at the top</h3>")
    for label, name in (("2:3 poster art", "poster-1440x2160.png"), ("1:1 box art", "box-2160.png"), ("1:1 app tile icon", "tile-300.png"), ("16:9 super hero art (under Trailers and additional assets)", "hero-1920x1080.png")):
        page.say(f'<div class="picture"><img src="pictures/{name}" alt=""><div>')
        page.field(label, path_of(pictures / name))
        page.say("</div></div>")
    page.say("<h3>Supplemental fields</h3>")
    page.field("Short description", short, 1_000)
    page.say("<p>Leave short title, sort title and voice title empty.</p><h3>Additional system requirements</h3><p>One box for each line.</p>")
    kinds = {"Minimum hardware": [], "Recommended hardware": []}
    for line in one(blocks, "Additional system requirements").splitlines():
        kind, needed = line.split(": ", 1)
        kinds["Minimum hardware" if kind == "Minimum" else "Recommended hardware"].append(needed)
    for kind, lines in kinds.items():
        for needed in lines:
            page.field(kind, needed, 200)
    page.say("<h3>Search terms, one box for each</h3>")
    for number, term in enumerate(terms, 1):
        page.field(f"Search term {number}", term, 40)
    for name in ("Copyright and trademark info", "Additional licence terms", "Developed by"):
        page.field(name, one(blocks, name))
    page.end("Saved, next step")

    page.begin("Submission options", "3 minutes")
    page.table([("Publishing hold options", "<b>Publish this submission as soon as it passes certification</b>")])
    page.field("Notes for certification", one(blocks, "Notes for certification"), 2_000)
    page.say("<p>Under <b>Restricted capabilities</b> it asks why the package needs <code>runFullTrust</code>. The box is there once the package is uploaded.</p>")
    page.field("Why runFullTrust is needed", one(blocks, "Restricted capabilities"), 2_000)
    page.end("Saved, next step")

    page.begin("Send it", "1 minute")
    page.say(
        "<p>Back on the page of the submission all six parts say <b>Complete</b>. Press <b>Submit for certification</b>.</p>",
        "<p>Microsoft looks at it for up to three working days, and writes an e-mail when it has passed or when something has to be changed. "
        "After it has passed, the page is in the Store within about 15 minutes.</p>",
    )
    page.end("It is sent")

    page.say('<h3 style="font-size:19px;color:#ff8a4c;margin-top:36px">If something comes back</h3><p>That is no disaster: it names the rule, it is mended, and it is sent again. Copy its words into the chat.</p>')
    page.table(
        [
            ("The name found in the package is not one of your reserved app names", "The name was reserved with other letters. Step 2"),
            ("Something about the identity or the publisher", "One of the three lines of step 3 is different"),
            ("The package has the same full name as another one", "It was uploaded before. The next one needs a higher version: say so in the chat"),
            ("10.1.1, accurate description", "Something in the listing is not as the tester saw it. Send me the sentence"),
            ("10.2.4, dependencies", "It has to be at the very beginning of the description, where it stands now"),
            ("10.5.1, privacy policy", "Look whether the address of step 5 opens"),
            ("10.6, capability not approved", "Send me what they say. The reason of step 9 can be told in more words"),
            ("It could not be tested without a board", "The notes of step 9 say what can be tested without one. Send me what they tried"),
        ],
        ("What it says", "What it means"),
    )
    mark = base64.b64encode((PICTURES / "tile-300.png").read_bytes()).decode()
    return (
        '<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">'
        f"<title>Liyab IDE: sending it to the Microsoft Store</title><style>{STYLE}</style></head><body>"
        '<nav><div><span id="told" class="soft"></span><div class="track"><i></i></div><button class="quiet" onclick="again()" title="Take all ticks away">Start again</button></div></nav>'
        f'<main><header><img src="data:image/png;base64,{mark}" alt=""><div><h1>Liyab IDE to the Microsoft Store</h1>'
        "<p class=\"soft\">About 35 minutes. Every text has a Copy button: press it, click the box in Partner Center, press <kbd>Ctrl</kbd> <kbd>V</kbd>. "
        "What you have done stays ticked when you close this page. Microsoft's buttons may have slightly other names.</p></div></header>"
        + "\n".join(page.parts)
        + f"<footer>Made by packaging/store_page.py from docs/STORE-LISTING.md, after every text, picture and value in it was checked against Partner Center's limits. Liyab IDE 0.1.0, package {VERSION}.</footer>"
        f"</main><script>{SCRIPT}</script></body></html>"
    )


def main():
    reads = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    reads.add_argument("--package", type=Path, default=ROOT / "scratch" / "msix" / "store" / f"Liyab_{VERSION}_x64.msix")
    reads.add_argument("--program", type=Path, help="the program of the package, for the look before it is sent")
    reads.add_argument("--out", type=Path, default=ROOT / "scratch" / "store-upload")
    reads.add_argument("--online", action="store_true", help="also open the privacy policy, as a tester does")
    given = reads.parse_args()
    blocks, captions = listing()
    looked_at(blocks, captions)
    if not given.package.exists():
        stop(f"There is no package {given.package}: packaging/make-msix.ps1 makes it")
    size = package_says(given.package)
    if given.online:
        address = next(line for line in one(blocks, "Privacy policy, website and support").splitlines() if line.startswith("Privacy")).split(": ", 1)[1]
        raw = address.replace("github.com", "raw.githubusercontent.com").replace("/blob/", "/")
        with urllib.request.urlopen(raw, timeout=30) as answer:
            online = answer.read().decode("utf-8").replace("\r\n", "\n")
        if online != (ROOT / "docs" / "PRIVACY.md").read_text(encoding="utf-8").replace("\r\n", "\n"):
            stop("The privacy policy on GitHub is another one than docs/PRIVACY.md: push it first")
        print("The privacy policy is online, and the same.")
    out = given.out.resolve()
    (out / "pictures").mkdir(parents=True, exist_ok=True)
    for name in [name for name, _ in captions] + ["tile-300.png", "poster-1440x2160.png", "box-2160.png", "hero-1920x1080.png"]:
        shutil.copyfile(PICTURES / name, out / "pictures" / name)
    package = out / given.package.name
    if package != given.package.resolve():
        shutil.copyfile(given.package, package)
    if given.program:
        (out / "try").mkdir(exist_ok=True)
        shutil.copyfile(given.program, out / "try" / "liyab.exe")
    (out / "upload-guide.html").write_text(made(blocks, captions, package, size, out), encoding="utf-8", newline="\n")
    total = hashlib.sha256(package.read_bytes()).hexdigest()
    print(json.dumps({"page": str(out / "upload-guide.html"), "package": str(package), "megabytes": round(size / 1e6, 1), "sha256": total}, indent=1))


if __name__ == "__main__":
    main()
