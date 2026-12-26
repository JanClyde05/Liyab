"""Writes THIRD-PARTY-NOTICES.txt for Liyab's package: the licence of everything built into
liyab.exe that Liyab did not write.

The crates come from `cargo metadata`: every package liyab.exe depends on for Windows, as a
normal dependency, directly or through another. For each, its name, version, licence and
repository, and the text of its licence files from Cargo's own copy of the crate (LICENSE*,
LICENCE*, COPYING*, NOTICE*, COPYRIGHT*). The fonts in assets/fonts carry the SIL Open Font
Licence, which asks that it go with them. The two networks Lia reads with are built into liyab.exe:
the sentence encoder all-MiniLM-L6-v2 since Round 16 (assets/lia-sense.bin) and the judge, from
ms-marco-MiniLM-L6-v2, since Round 21 (assets/lia-check.bin). Their notices say where they are from,
what was changed, and give their licence and the one of the network they were trained from. For the
numbers of the compiler that Lia has no words of her own for she shows those of the Rust Project
(MIT or Apache-2.0, since Round 22). Lia's voice was made with Kokoro (Apache-2.0), named here as a courtesy. espflash, which ships beside liyab.exe, has its own
two licences there.

Usage: python packaging/notices.py OUTPUT
"""
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LICENCE_NAMES = ("license", "licence", "copying", "notice", "copyright")


def metadata():
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--frozen",
         "--filter-platform", "x86_64-pc-windows-msvc"],
        cwd=ROOT, capture_output=True, text=True, check=True, encoding="utf-8",
    )
    return json.loads(out.stdout)


def shipped(meta):
    """The packages reachable from liyab-app through normal dependencies."""
    packages = {package["id"]: package for package in meta["packages"]}
    nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}
    start = next(pid for pid, package in packages.items() if package["name"] == "liyab-app")
    seen, stack = set(), [start]
    while stack:
        pid = stack.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    ours = {"liyab-app", "liyab-core", "liyab-mascot", "liyab-sense"}
    return sorted(
        (packages[pid] for pid in seen if packages[pid]["name"] not in ours),
        key=lambda package: (package["name"], package["version"]),
    )


def licence_texts(package):
    folder = Path(package["manifest_path"]).parent
    texts = []
    for path in sorted(folder.iterdir()):
        if path.is_file() and path.name.lower().startswith(LICENCE_NAMES):
            text = path.read_text(encoding="utf-8", errors="replace").strip()
            if text:
                texts.append((path.name, text))
    return texts


def read_licence(name):
    return (ROOT / "packaging" / "licences" / name).read_text(encoding="utf-8")


def without_a_file(expression):
    """What the notice says of a crate that carries no licence file: which full text at the
    end of the file it is under. Of two licences offered with OR, the Apache License is taken."""
    if "Ubuntu-font" in expression:
        return ("Its code is under the Apache License 2.0, and its fonts under their own licences: "
                "all are given in full at the end of this file.")
    if "Apache-2.0" in expression:
        return "Under the Apache License 2.0, given in full at the end of this file."
    if "BSL-1.0" in expression:
        return "Under the Boost Software License 1.0, given in full at the end of this file."
    if "CC0-1.0" in expression:
        return "Given to the public domain (CC0 1.0): nothing is asked."
    raise SystemExit(f"No full text is known for the licence {expression!r}: add it to packaging/licences.")


def main():
    output = Path(sys.argv[1])
    meta = metadata()
    crates = shipped(meta)
    lines = [
        "Third-party notices for Liyab IDE",
        "",
        "Liyab IDE is made by Jan Clyde T. Talosig and licensed under PolyForm Noncommercial",
        "1.0.0 (LICENSE.txt). It is built with the open-source work below, each under its own",
        "licence, which is given with it.",
        "",
        f"Rust crates built into liyab.exe: {len(crates)}.",
        "",
    ]
    missing = []
    for package in crates:
        lines.append("=" * 78)
        lines.append(f"{package['name']} {package['version']}")
        lines.append(f"Licence: {package.get('license') or package.get('license_file') or 'not stated'}")
        if package.get("repository"):
            lines.append(f"Source: {package['repository']}")
        if package.get("authors"):
            lines.append("Authors: " + ", ".join(package["authors"]))
        texts = licence_texts(package)
        if not texts:
            missing.append(package["name"])
            lines.append(without_a_file(package.get("license") or ""))
        for name, text in texts:
            lines.append("")
            lines.append(f"--- {name} ---")
            lines.append(text)
        lines.append("")
    for font in ("PlusJakartaSans", "JetBrainsMono"):
        lines.append("=" * 78)
        lines.append(f"{font} (font, built into liyab.exe)")
        lines.append("")
        lines.append((ROOT / "assets" / "fonts" / f"{font}-OFL.txt").read_text(encoding="utf-8").strip())
        lines.append("")
    # The full texts the crates without a licence file are under.
    apache = next(
        (text for package in crates for name, text in licence_texts(package)
         if name.upper().startswith("LICENSE-APACHE")),
        None,
    )
    if apache is None:
        raise SystemExit("No crate carries the Apache License 2.0 text: it cannot be given.")
    ends = [
        ("Apache License 2.0", apache),
        ("Boost Software License 1.0", read_licence("BSL-1.0.txt")),
        ("The fonts that come with egui (epaint_default_fonts): Hack", read_licence("egui-fonts-Hack.txt")),
        ("The fonts that come with egui: emoji-icon-font", read_licence("egui-fonts-emoji-icon-font-MIT.txt")),
        ("The fonts that come with egui: Noto Emoji", read_licence("egui-fonts-OFL-1.1.txt")),
        ("The fonts that come with egui: Ubuntu Light", read_licence("egui-fonts-UFL-1.0.txt")),
    ]
    for title, text in ends:
        lines.append("=" * 78)
        lines.append(title)
        lines.append("")
        lines.append(text.strip())
        lines.append("")
    # Lia's sentence encoder: the weights and the vocabulary of a published network, built into
    # liyab.exe. tools/make_sense.py names its revision and the SHA-256 of its weights.
    lines.append("=" * 78)
    lines.append("all-MiniLM-L6-v2 (the sentence encoder built into liyab.exe)")
    lines.append("")
    lines.extend([
        "With it Lia measures how near a question is to the questions her notes declare that they",
        "answer. Its 22.7 million weights and its vocabulary are inside liyab.exe.",
        "",
        "Source: https://huggingface.co/sentence-transformers/all-MiniLM-L6-v2",
        "Revision: 1110a243fdf4706b3f48f1d95db1a4f5529b4d41",
        "Licence: Apache License 2.0, given in full above.",
        "Changed for Liyab: it was trained further, on questions about Liyab, Rust and electronics and",
        "the notes that answer them (crates/liyab-core/training/encoder.delta holds what that changed),",
        "and the weights are stored as 16-bit numbers in a file format of Liyab's own, with the",
        "vocabulary after them (tools/make_sense.py).",
        "",
        "The network was trained by the sentence-transformers project from",
        "nreimers/MiniLM-L6-H384-uncased, a six-layer version of microsoft/MiniLM-L12-H384-uncased,",
        "which is under the licence of Microsoft given below.",
        "",
    ])
    lines.append("=" * 78)
    lines.append("ms-marco-MiniLM-L6-v2 (the judge built into liyab.exe)")
    lines.append("")
    lines.extend([
        "It reads a question and one of Lia's notes together and says how well the note answers. Its",
        "22.7 million weights and its vocabulary are inside liyab.exe.",
        "",
        "Source: https://huggingface.co/cross-encoder/ms-marco-MiniLM-L6-v2",
        "Revision: 233902d25c440f23af6f7d6e94d2946bac0bee0a",
        "Licence: Apache License 2.0, given in full above.",
        "Changed for Liyab: it was trained further, on the same questions and notes",
        "(crates/liyab-core/training/judge.delta holds what that changed), and the larger tables of its",
        "weights are stored as 8-bit numbers in a file format of Liyab's own (tools/make_sense.py).",
        "",
        "The network was trained by the sentence-transformers project, on the MS MARCO passages, from",
        "cross-encoder/ms-marco-MiniLM-L12-v2, a network of theirs that comes from",
        "microsoft/MiniLM-L12-H384-uncased, which is under this licence:",
        "",
    ])
    lines.append(read_licence("MiniLM-MIT.txt").strip())
    lines.append("")
    # The explanations of the compiler: crates/liyab-core/answers/codes.toml, one of the files inside liyab.exe.
    lines.append("=" * 78)
    lines.append("The error index of the Rust compiler (shown by Lia for numbers she has no words of her own for)")
    lines.append("")
    lines.extend([
        "What the Rust Project says of an error, as `rustc --explain` prints it, shortened to its first",
        "sentences and one example that builds.",
        "",
        "Source: https://github.com/rust-lang/rust/tree/1.95.0/compiler/rustc_error_codes/src/error_codes",
        "Copyright (c) The Rust Project Contributors",
        "Licence: MIT or Apache License 2.0, at your choice. The Apache License 2.0 is given in full above.",
        "",
    ])
    lines.append("=" * 78)
    lines.append("Kokoro (the speech model Lia's recordings were made with), Apache-2.0:")
    lines.append("https://huggingface.co/hexgrad/Kokoro-82M")
    lines.append("")
    output.write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\r\n")
    print(f"{output}: {len(crates)} crates, {output.stat().st_size // 1024} KB; "
          f"without a licence file: {len(missing)} {missing[:12]}")


if __name__ == "__main__":
    main()
