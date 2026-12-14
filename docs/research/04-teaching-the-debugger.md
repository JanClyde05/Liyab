# 04-teaching-the-debugger

Asked on 13 December 2026, 23:30, of the search tool. An answer of this kind is a pointer to sources, not a source: see docs/LEARNED.md, entry 1.

## The question

How should a beginner course teach using a debugger, especially for embedded programs? Which concepts in which order (breakpoint, step over, step into, step out, run to cursor, call stack, watch and locals, registers, memory view, peripheral registers from SVD, logging with RTT or defmt, panics and hard faults, stack overflow), which misconceptions beginners have, and which exercises work. Use research on teaching debugging, university embedded courses, The Embedded Rust Book, probe-rs documentation and Ferrous Systems training. Give sources.

## The answer

To teach debugging effectively, prioritize a systematic approach where students learn tools to verify program flow and state [1][2]. Begin with foundational control—breakpoints, run-to-cursor, and basic stepping (into, over, out)—before introducing internal state inspection via call stacks and variables [1][3][4][5]. Progress to advanced embedded-specific views, including peripheral registers (SVD), memory, and CPU registers [1][6][4][2]. Conclude with observability tools like RTT, defmt logging, and interpreting hard faults [6][7].

Beginners often struggle with the distinction between source-level and instruction-level stepping, the behavior of low-power modes with debuggers, and assuming the debugger always reflects real-time state [6][4][2]. Use exercises that involve toggling hardware (like LEDs) based on input switches [5], inspecting memory values after specific calculations [5], and deliberately triggering and inspecting hard faults [4]. Emphasize that finding faults is a skill to be learned, not an indication of failure [1].

Sources:
- Debugging Embedded Programs
  Petra Bonfert-Taylor
  https://engs28book.thayer.dartmouth.edu/ch-debugging
- Chapter 3: Basic Debugging Features - Practical Debugging for Embedded ARM Systems [Book]
  Nino Vidović
  https://www.oreilly.com/library/view/practical-debugging-for/9781806673117/Chapter_3.xhtml
- Using GDB - Workbook for Embedded Workshops
  https://embedded-trainings.ferrous-systems.com/gdb
- NXP Powerpoint template PUBLIC 16:9 Widescreen
  Brendon Slade
  https://www.nxp.com/docs/en/training-reference-material/AMF-SOL-ADVANCED-DEBUG-MCUXPRESSO-IDE-PRESENTATION.pdf
- Installation of CCS and Debugging Lab
  Texas Instruments, Incorporated [SWRP132,*]
  https://www.ti.com/lit/ml/swrp132/swrp132.pdf
