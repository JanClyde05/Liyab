# 11-teaching-a-hardware-library

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

How do the best hardware abstraction libraries for beginners document and teach themselves: Arduino's language reference and built-in examples, CircuitPython's Learn guides and library bundles, MicroPython's quick reference pages, micro:bit's API docs, embedded-hal and Embassy books? What structure works (quick start, one page per part with wiring picture, minimal example, API table, common mistakes, 'what happens underneath'), and what do studies or maintainers say beginners need? Give sources.

## The answer

Hardware abstraction libraries teach beginners by combining conceptual tutorials with formal API documentation. Effective documentation typically separates high-level guides from low-level technical references.

Guides focus on hands-on learning, such as the CircuitPython Essentials series [1] or the BBC micro:bit tutorials [2]. These use a pattern of simple, functional code snippets, wiring diagrams for external components, and step-by-step project builds. For instance, the Embassy book uses the blinky example as an entry point to teach tooling and peripheral interaction [3].

Formal API documentation, often hosted on platforms like Read the Docs, provides the structural foundation. This includes:
- A clean list of functions and classes [4].
- Parameter descriptions that clarify specific arguments [4].
- Examples that demonstrate both basic and complex library features [4].
- Port-specific references (e.g., pinouts) that map code to physical hardware [5].

Maintainers emphasize that documentation should minimize ambiguity by linking the code interface to reality [6]. Beginners require clear, runnable examples that do not require modification to work [4]. Essential structure includes:
- A quick start section for initial setup [3][6].
- A logic-to-hardware mapping (pinouts, wiring diagrams) [1][2].
- An API reference that explains what each configuration parameter does [4].
- Troubleshooting or differences from standard environments (e.g., MicroPython vs. CPython) [5][4].

Sources:
- CircuitPython Essentials
  https://learn.adafruit.com/circuitpython-essentials.md?view=all
- BBC micro:bit MicroPython documentation 
  https://microbit-micropython.readthedocs.io/en/latest/
- Embassy Book
  2026-12-11
  https://embassy.dev/book/
- Welcome to CircuitPython!
  https://learn.adafruit.com/welcome-to-circuitpython/circuitpython-documentation.md
- Overview — MicroPython latest documentation
  https://docs.micropython.org/en/latest/
