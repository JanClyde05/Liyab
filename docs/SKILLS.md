# Skills that were looked for, and what was done with each

The owner: "note that search also for useful skills that you might need." A skill here is a folder
with a `SKILL.md` that a coding agent reads before a kind of work. Looked for on 12 December 2026.

**None was installed.** The owner keeps a skill for exactly this
(`vetting-skills-before-install`, in the RAMS project): pin the exact version, read every word the
agent would read, compare what it asks for with what it does, read its code for anything that
sends files out or runs on install, and only then decide. That takes an hour a skill and is his
decision to make. What was done instead is in the last column.

## On this PC already

| Skill | Where | Used for Liyab |
|---|---|---|
| `frontend-design`, `baseline-ui`, `emil-design-eng`, `userinterface-wiki` | RAMS, `.agents\skills\` | through Kislap's `docs/DESIGN.md`, which was written from them and was read in full. Liyab's `docs/DESIGN.md` takes its rules from there |
| `vetting-skills-before-install` | the same | read; it is why nothing below was installed |
| `fixing-accessibility`, `fixing-motion-performance` | the same | not read yet. For the pass that checks keyboard use and motion |
| The sixteen of `D:\Antigravity\Projects\skills` | three.js presentations and games | not for this: Liyab is not a web page. `headless-webgl-visual-qa` has the idea that Liyab also follows: look at a picture of what was built before calling it done |

## Found on GitHub

Each README was fetched and read (`docs/research/raw/sources/`). The licence is the one the README
or the search names; check the repository before taking anything.

| Repository | What it has | Licence | Fit | What was done |
|---|---|---|---|---|
| `gregorycarnegie/egui-agent-skills` | six skills for egui and eframe: the rules of immediate mode, a review in four passes, tests with `egui_kittest`, project set-up, designing a screen and checking a picture of it, finding why an application is slow or busy when idle | MIT | **the closest fit there is.** But it targets egui 0.36 and lists the names that changed; Liyab is on 0.31.1 for now | its README is where section 8 of `RESEARCH.md` learned what moving up will cost. To vet first when Liyab moves to a newer egui |
| `po4yka/rust-skills` | 51 reference sheets for production Rust: ownership, unsafe review, async, FFI, releases, supply chain. Every code block in it is compiled by its CI, on Rust 1.100 | BSD 3-Clause | good for review passes and for the "mastery" shelf's facts | read the README only. Its rule that no code sample goes unchecked is the rule Liyab's lessons follow |
| `adxptived/Rust-Skills` | about twenty skills, among them `rust-embedded` (no_std, Embassy, RTIC, embedded-hal, defmt), `rust-ownership`, `rust-unsafe`, `rust-error-handling` | MIT | `rust-embedded` is the only embedded skill found | read the README only. To vet before the Embassy shelf is written |
| `anthropics/skills` | the general collection: `frontend-design` and others | Apache 2.0 | already used through RAMS | nothing more |
| `obra/superpowers` | working methods for an agent: plans, tests first, review | MIT | method, not subject | read the README only |
| `full-stack-skills/rust-skills`, `rewrite-rs/skills` | Rust workflows; porting C to Rust | Apache 2.0; BSD 3-Clause | the second could help when C examples from datasheets are turned into Rust lessons | named by the search; READMEs not fetched |

## Not found

- A skill for writing lessons or a curriculum for programming. What `docs/DESIGN.md` uses instead
  is the research itself (`RESEARCH.md`, section 9).
- A skill for `esp-hal`, `probe-rs` or `avr-hal` by name. The nearest is what `esp-generate`
  writes into a new project for coding agents (`CODING_AGENT_GUIDANCE.md`), which is in
  `docs/research/raw/sources/` and worth reading before the ESP32 shelves are written.

## A skill that Liyab could give back

Kislap's makers wrote sixteen skills from one project. What this project is learning would make
one: *a hidden Cargo project for a microcontroller, per family* (the files, the pinned versions,
the flags, how the compiler's JSON is read, what each upload tool says when it fails). Not written
yet; noted so that it is not forgotten.
