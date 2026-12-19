"""Build a self-contained offline research notebook from Markdown chapters.

Python 3.11+ with matplotlib (for equations only). The page has no scripts and
loads nothing: images and equations are embedded, and a Content-Security-Policy
forbids every network request. Reusable for Lia, Vibi and Rami write-ups.

    python docs/research/build_notebook.py OUT.html --title "..." CHAPTER.md [CHAPTER.md ...]

Relative links between included chapters become in-page links. Links to files
that are not included are shown as text with their path. Use a new output file
for each round; earlier notebooks are records and are never overwritten.
"""
from __future__ import annotations

import argparse
import base64
import html
import io
from pathlib import Path
import re

PAGE = """<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta name="referrer" content="no-referrer">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<title>{title}</title>
<style>
:root{{--ink:#182039;--text:#29334c;--mute:#566481;--line:#dce2eb;--paper:#fff;--rust:#a53b14;--link:#1b518d;--slab:#101830;--base:#f4f6fa}}
*{{box-sizing:border-box}}
body{{margin:0;background:var(--base);color:var(--text);font:17px/1.68 'Segoe UI',system-ui,sans-serif;overflow-wrap:anywhere}}
a{{color:var(--link);text-underline-offset:.17em}}
a:hover,a:focus-visible{{color:var(--rust)}}
.grid{{display:grid;grid-template-columns:250px minmax(0,1fr);max-width:1340px;margin:auto;padding:18px;gap:22px}}
nav{{height:calc(100vh - 36px);position:sticky;top:18px;overflow:auto;padding:24px 18px;border-radius:18px;background:var(--slab);color:#fff}}
nav strong{{display:block;font-size:1.2rem;margin-bottom:14px}}
nav a{{color:#e8edfb;display:block;text-decoration:none;line-height:1.3;font-size:15px;padding:8px 10px;border-radius:9px}}
nav a:hover{{background:#26304d;color:#fff}}
main{{min-width:0}}
section.chapter{{background:var(--paper);border-radius:18px;padding:34px 44px;margin-bottom:22px;box-shadow:0 1px 3px #0001}}
h1{{color:var(--ink);font-size:2rem;line-height:1.2;margin:.2em 0 .6em}}
h2{{color:var(--ink);font-size:1.45rem;margin-top:1.8em;border-top:1px solid var(--line);padding-top:1em}}
h3{{color:var(--ink);font-size:1.15rem;margin-top:1.5em}}
table{{border-collapse:collapse;width:100%;margin:1em 0;font-size:15px;display:block;overflow-x:auto}}
th,td{{border:1px solid var(--line);padding:7px 10px;text-align:left;vertical-align:top}}
th{{background:#eef2f8;color:var(--ink)}}
code{{font-family:Consolas,'JetBrains Mono',monospace;font-size:.9em;background:#eef1f6;padding:.1em .35em;border-radius:5px}}
pre{{background:#101830;color:#e9edf7;padding:14px 18px;border-radius:12px;overflow-x:auto;font-size:14px}}
pre code{{background:none;color:inherit;padding:0}}
img{{max-width:100%;height:auto}}
img.figure{{display:block;margin:1.2em auto;border-radius:12px}}
img.math{{vertical-align:middle}}
div.math{{text-align:center;margin:1em 0;overflow-x:auto}}
.missing{{color:var(--mute);font-style:italic}}
footer{{color:var(--mute);font-size:14px;padding:10px 6px 40px}}
@media (max-width:900px){{.grid{{grid-template-columns:1fr}}nav{{position:static;height:auto}}section.chapter{{padding:22px}}}}
</style></head><body><div class="grid"><nav><strong>{title}</strong>{nav}</nav><main>{body}<footer>{footer}</footer></main></div></body></html>
"""


def math_image(tex: str, display: bool) -> str:
    """Render TeX with matplotlib mathtext. Unsupported input falls back to code."""
    import matplotlib
    matplotlib.use('Agg')
    import matplotlib.pyplot as plt
    clean = (tex.replace(r'\tfrac', r'\frac').replace(r'\text{', r'\mathrm{')
             .replace(r'\Vert', r'\|').replace(r'\ ', r'\,').strip())
    clean = re.sub(r'\\le(?![a-z])', r'\\leq', clean)
    clean = re.sub(r'\\ge(?![a-z])', r'\\geq', clean)
    # Commands mathtext lacks, mapped to ones it has.
    clean = re.sub(r'\\operatorname\{([^}]*)\}', r'\\mathrm{\1}', clean)
    clean = re.sub(r'\{\\rm\s+([^}]*)\}', r'{\\mathrm{\1}}', clean)
    clean = re.sub(r'\\frac(\w)(\w)', r'\\frac{\1}{\2}', clean)
    clean = re.sub(r'\\mathcal\s+(\w)', r'\\mathcal{\1}', clean)
    for old, new in ((r'\lVert', r'\|'), (r'\rVert', r'\|'), (r'\!', ''), (r'\bigl', ''), (r'\bigr', '')):
        clean = clean.replace(old, new)
    try:
        figure = plt.figure(figsize=(0.01, 0.01))
        figure.text(0, 0, f'${clean}$', fontsize=15 if display else 12.5, color='#182039')
        buffer = io.BytesIO()
        figure.savefig(buffer, format='png', dpi=180, transparent=True, bbox_inches='tight', pad_inches=0.03)
        plt.close(figure)
    except Exception:  # noqa: BLE001 - an equation that cannot render stays readable as code
        plt.close('all')
        return f'<code>{html.escape(tex)}</code>'
    data = base64.b64encode(buffer.getvalue()).decode()
    alt = html.escape(tex, quote=True)
    css = 'math' if not display else 'math display'
    return f'<img class="{css}" alt="{alt}" src="data:image/png;base64,{data}">'


class Book:
    def __init__(self, chapters: list[Path]):
        self.chapters = [p.resolve() for p in chapters]
        self.anchor = {p: f'ch{i + 1}' for i, p in enumerate(self.chapters)}

    def link(self, source: Path, target: str, label: str) -> str:
        if re.match(r'^[a-z]+:', target):
            return f'<a href="{html.escape(target, quote=True)}" rel="noreferrer">{label}</a>'
        path, _, fragment = target.partition('#')
        if not path:
            return f'<a href="#{html.escape(fragment)}">{label}</a>'
        resolved = (source.parent / path).resolve()
        if resolved in self.anchor:
            return f'<a href="#{self.anchor[resolved]}">{label}</a>'
        return f'{label} <span class="missing">({html.escape(path)})</span>'

    def inline(self, source: Path, line: str) -> str:
        tokens = []

        def keep(fragment: str) -> str:
            tokens.append(fragment)
            return f'\x00{len(tokens) - 1}\x00'

        line = re.sub(r'`([^`]+)`', lambda m: keep(f'<code>{html.escape(m[1])}</code>'), line)
        line = re.sub(r'\\\((.+?)\\\)', lambda m: keep(math_image(m[1], False)), line)
        line = re.sub(r'!\[([^\]]*)\]\(([^)]+)\)', lambda m: keep(self.image(source, m[2], m[1])), line)
        line = html.escape(line, quote=False)
        line = re.sub(r'\[([^\]]+)\]\(([^)\s]+)\)', lambda m: keep(self.link(source, html.unescape(m[2]), m[1])), line)
        line = re.sub(r'\*\*(.+?)\*\*', r'<strong>\1</strong>', line)
        line = re.sub(r'(?<![\w*])\*(?!\s)(.+?)(?<!\s)\*(?![\w*])', r'<em>\1</em>', line)
        return re.sub('\x00(\\d+)\x00', lambda m: tokens[int(m[1])], line)

    def image(self, source: Path, target: str, alt: str) -> str:
        path = (source.parent / target).resolve()
        if not path.is_file():
            return f'<span class="missing">[{html.escape(alt)}]</span>'
        data = base64.b64encode(path.read_bytes()).decode()
        kind = 'gif' if path.suffix.lower() == '.gif' else 'png'
        return f'<img class="figure" alt="{html.escape(alt, quote=True)}" src="data:image/{kind};base64,{data}">'

    def chapter(self, source: Path) -> tuple[str, str]:
        lines = source.read_text(encoding='utf-8').splitlines()
        out, title, i = [], source.stem, 0
        while i < len(lines):
            line = lines[i]
            if line.startswith('```'):
                block = []
                i += 1
                while i < len(lines) and not lines[i].startswith('```'):
                    block.append(lines[i])
                    i += 1
                out.append('<pre><code>' + html.escape('\n'.join(block)) + '</code></pre>')
            elif line.strip().startswith(r'\['):
                block = [line.strip()[2:]]
                while r'\]' not in block[-1] and i + 1 < len(lines):
                    i += 1
                    block.append(lines[i].strip())
                tex = ' '.join(block).replace(r'\]', '').strip()
                out.append('<div class="math">' + math_image(tex, True) + '</div>')
            elif re.match(r'^#{1,4} ', line):
                level = len(line) - len(line.lstrip('#'))
                content = self.inline(source, line[level + 1:])
                if level == 1 and title == source.stem:
                    title = re.sub('<[^>]+>', '', content)
                out.append(f'<h{level}>{content}</h{level}>')
            elif line.startswith('|') and i + 1 < len(lines) and re.match(r'^\|[\s:|-]+\|$', lines[i + 1].strip()):
                header = [c.strip() for c in line.strip().strip('|').split('|')]
                rows = []
                i += 2
                while i < len(lines) and lines[i].startswith('|'):
                    rows.append([c.strip() for c in lines[i].strip().strip('|').split('|')])
                    i += 1
                i -= 1
                table = ['<table><thead><tr>' + ''.join(f'<th>{self.inline(source, c)}</th>' for c in header)
                         + '</tr></thead><tbody>']
                for row in rows:
                    table.append('<tr>' + ''.join(f'<td>{self.inline(source, c)}</td>' for c in row) + '</tr>')
                out.append(''.join(table) + '</tbody></table>')
            elif re.match(r'^\s*(?:[-*]|\d+\.) ', line):
                ordered = bool(re.match(r'^\s*\d+\. ', line))
                items = []
                while i < len(lines) and lines[i].strip():
                    item = lines[i]
                    if re.match(r'^\s*(?:[-*]|\d+\.) ', item):
                        items.append(re.sub(r'^\s*(?:[-*]|\d+\.) ', '', item))
                    else:
                        items[-1] += ' ' + item.strip()
                    i += 1
                i -= 1
                tag = 'ol' if ordered else 'ul'
                out.append(f'<{tag}>' + ''.join(f'<li>{self.inline(source, t)}</li>' for t in items) + f'</{tag}>')
            elif line.strip():
                block = [line.strip()]
                while (i + 1 < len(lines) and lines[i + 1].strip() and not re.match(r'^(#|```|\||\s*[-*] |\s*\d+\. |\\\[)', lines[i + 1].strip())):
                    i += 1
                    block.append(lines[i].strip())
                out.append('<p>' + self.inline(source, ' '.join(block)) + '</p>')
            i += 1
        anchor = self.anchor[source]
        return title, f'<section class="chapter" id="{anchor}">' + '\n'.join(out) + '</section>'

    def build(self, title: str, footer: str) -> str:
        parts = [self.chapter(p) for p in self.chapters]
        nav = ''.join(f'<a href="#{self.anchor[p]}">{html.escape(t)}</a>' for p, (t, _) in zip(self.chapters, parts))
        return PAGE.format(title=html.escape(title), nav=nav, body='\n'.join(b for _, b in parts),
                           footer=html.escape(footer))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('chapters', type=Path, nargs='+')
    parser.add_argument('--title', required=True)
    parser.add_argument('--footer', default='Offline research notebook. Consult and cite the original sources.')
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit('refusing to overwrite an existing notebook')
    args.output.write_text(Book(args.chapters).build(args.title, args.footer), encoding='utf-8')
    print(args.output)


if __name__ == '__main__':
    main()
