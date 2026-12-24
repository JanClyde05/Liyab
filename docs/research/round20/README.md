# Round 20: the files behind study 30

[Study 30](../30-what-goes-wrong-and-how-it-is-said.md) | [Round 19](../round19/README.md) | [Handbook](../README.md)

Round 20 began on 22 December 2026 with the owner's order to look for what is wrong with Lia, and to search the
published research for better ways. Its first part is about sketches that do not build: 1,372 wrong sketches, a module
that names the slip and writes the line, a frozen set by another author, a change of the libraries, and 534 broken
examples that were judged once. Study 30 tells it.

| File | What it is |
|---|---|
| `ledger.json` | Every step with its time: what was frozen, with its SHA-256, before a set was read; how a set was going to be judged; and what came out, also where it is not flattering. |
| `mutants.py` | Breaks the examples of the app, each in one place, in the way a beginner does: 93 habits in two families. It writes a development half and a sealed half. |

## Where the rest is

- **The wrong sketches with what is said to them** are a test, and live with the program:
  `crates/liyab-core/slips/tried.jsonl`. One row holds a sketch, the compiler's own answer, and Lia's: the words, the
  steps and the line. A change in any answer fails the build.
- **The rules** are in `crates/liyab-core/src/slips/`. Each file says at its head what it is about.
- **The compiler's own words** for every sketch, and the sketches after one press, are not in the repository. They
  are made again by building the rows of the test, one to two seconds each.

## Breaking the examples again

```text
python -B docs/research/round20/mutants.py crates/liyab-core/examples-for-boards/kit OUT_FOLDER 12 20261224 one
```

The numbers are how many places one habit may break, and the seed. `two` in place of `one` takes the second family.
The same seed on the same examples gives the same broken sketches. Whoever judges the rules again needs a new seed, and
writes it into a ledger before looking: the rows of the seeds in `ledger.json` have been read.

## What to be careful with

- One slip in a good sketch is not a student's sketch. Study 30 says so in section 8, with the source.
- The developer who wrote the rules read the answers. The compiler and the comparison with the example do not depend on
  that person, the judgment "the words fit" does.
