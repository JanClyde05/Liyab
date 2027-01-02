//! Liyab without its window: the same work, from a terminal.
//!
//! This is how nothing is taken on trust. Every example and every program of every lesson
//! is built here, for a named board, before it is shown to a student; and a program that
//! is wrong on purpose has to fail with an error that Lia can explain.
//!
//! ```text
//! liyab-check doctor [--board ID]        what is installed, and what the board still needs
//! liyab-check setup --board ID [--yes]   what Get ready would install for the board, in
//!                                        Liyab's own folder; with --yes it installs it, as
//!                                        the Get ready button does
//! liyab-check boards                     every board, and how far Liyab has come with it
//! liyab-check ports                      what is plugged in
//! liyab-check examples --board ID        builds every example for the board
//! liyab-check lessons --board ID         builds every program of every lesson for the board
//! liyab-check libraries --board ID       builds the lines of every Liyab library, and the
//!                                        imports and snippets of the crates, each together
//! liyab-check notes --board ID [--only NAME] [--to FOLDER]
//!                                        the lines every other note of Lia's shows, built
//!                                        for a board
//! liyab-check recipes --board ID [--to FILE]
//!                                        builds every recipe of Lia's notes for the board:
//!                                        the lines she offers to put into a sketch
//! liyab-check lines REPLIES --board ID [--to FILE]
//!                                        builds every program in the replies of ask-each
//! liyab-check pieces                      the small programs of answers/pieces.toml and what each
//!                                        prints, for tools/lia_pieces.py, which runs them
//! liyab-check build FILE --board ID      builds one file, and explains what goes wrong
//! liyab-check upload FILE --board ID --port PORT
//!                                        builds one file and puts it on the board on PORT,
//!                                        with the command the Upload button runs
//! liyab-check listen --port PORT [--seconds N] [--baud N] [--say LINE]...
//!                                        opens PORT as the serial monitor does, and prints
//!                                        what the board says. Each --say is a line typed
//!                                        and sent as the Send box sends it: the first
//!                                        after --after seconds (1.5), the rest --apart
//!                                        seconds (1.5) from one another
//! liyab-check curriculum FILE            writes the course as a document
//! liyab-check ask QUESTION [--board ID] [--sketch FILE]
//!                                        what Lia answers in Ask, as the window would show
//!                                        it: the sketch is the board's first example unless
//!                                        one is named
//! liyab-check ask-each FILE [--board ID] [--by-request]
//!                                        what Lia answers to each line of FILE, a line of
//!                                        JSON each (Round 14). With --by-request only the
//!                                        programs that are put together for a request,
//!                                        without the network: thousands in a minute
//! liyab-check sense QUESTION [--top N]   how near the question comes to what each note
//!                                        declares it answers, the nearest first
//! liyab-check declared FILE              works out the numbers of every declared question
//!                                        into FILE: crates/liyab-core/answers/declared.bin;
//!                                        with --texts, prints the declared questions
//! liyab-check check-each FILE [--checker FILE] [--pieces]
//!                                        what the note checker makes of each pair in FILE, a
//!                                        line of JSON each: a question, and the id of a note
//!                                        or a passage (Round 15). --checker names a checker
//!                                        other than the one this Liyab was built with;
//!                                        --pieces also prints the word pieces it read
//! liyab-check ask-lines [FILE]           every line she speaks in Ask that is no step of a
//!                                        lesson, for the tool that records her voice
//! liyab-check marks [--board ID]         the words each step of each lesson marks in the
//!                                        lines it lights, a line a step
//! liyab-check seed-locks --from HOME [--from HOME]... [--to DIR]
//!                                        merges the lock files of the sketches built in
//!                                        HOME into the lock file of each set of crates,
//!                                        `crates/liyab-core/locks/<set>.lock` unless DIR
//! ```
//!
//! `inventory` checks the Rust syntax, manifests and targets and lists the complete test matrix as JSON.
//! `--only NAME` keeps to one example or one lesson, or a comma-separated batch of IDs.
//! `LIYAB_HOME` says where it builds.
//!
//! `upload` and `listen` are the only two that touch a board. Each wants its port named: a
//! port is never chosen for them. Neither opens a port that is locked in Liyab.

use liyab_core::boards::{self, Board};
use liyab_core::data::{self, Files};
use liyab_core::paths::Paths;
use liyab_core::runner::{self, Event, Level, Outcome};
use liyab_core::toolchain::{self, Found};
use liyab_core::{examples, explain, lessons, ports, project};
use std::process::ExitCode;

struct Built {
    outcome: Outcome,
    errors: Vec<runner::Diagnostic>,
    warnings: usize,
    /// What the warnings were, for `build FILE`, which shows them.
    warned: Vec<runner::Diagnostic>,
    lines: Vec<String>,
}

fn build(
    paths: &Paths,
    board: &Board,
    found: &Found,
    name: &str,
    source: &str,
    loud: bool,
) -> Result<Built, String> {
    build_with(paths, board, found, name, source, &Files::None, loud)
}

/// The same for a program that has other files beside it.
fn build_with(
    paths: &Paths,
    board: &Board,
    found: &Found,
    name: &str,
    source: &str,
    files: &Files,
    loud: bool,
) -> Result<Built, String> {
    let project = project::write_with(paths, board, name, source, files, found)?;
    let job = runner::build(&project, found)?;
    let mut built = Built {
        outcome: Outcome {
            ok: false,
            seconds: 0.0,
            program: None,
            flash_bytes: None,
        },
        errors: Vec::new(),
        warnings: 0,
        warned: Vec::new(),
        lines: Vec::new(),
    };
    for event in job.wait() {
        match event {
            Event::Line(line) => {
                if loud {
                    println!("    {line}");
                }
                built.lines.push(line);
            }
            Event::Diagnostic(diagnostic) => match diagnostic.level {
                Level::Error => built.errors.push(diagnostic),
                Level::Warning => {
                    built.warnings += 1;
                    built.warned.push(diagnostic);
                }
                Level::Note => {}
            },
            Event::Finished(outcome) => built.outcome = outcome,
        }
    }
    Ok(built)
}

fn size(bytes: Option<u64>) -> String {
    match bytes {
        Some(bytes) => format!("{:.0} kB", bytes as f64 / 1024.0),
        None => "no size".to_string(),
    }
}

fn say_error(error: &runner::Diagnostic) {
    let code = error.code.as_deref().unwrap_or("no number");
    println!("      line {}: [{code}] {}", error.line, error.message);
    match explain::of(error) {
        Some(help) => println!("      Lia: {}. {}", help.title, help.means),
        None => println!("      Lia has nothing to say about this one."),
    }
    for change in error.fix.iter().flat_map(|fix| &fix.changes) {
        println!("      proposed on line {}: {}", change.line, change.put.trim());
    }
}

fn argument(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|word| word == name)
        .and_then(|at| args.get(at + 1))
        .cloned()
}

fn board_named(args: &[String]) -> Result<&'static Board, String> {
    let id = argument(args, "--board").unwrap_or_else(|| "esp32-c3-supermini".to_string());
    boards::find(&id)
        .ok_or_else(|| format!("There is no board called '{id}'. `liyab-check boards` lists them."))
}

fn doctor(args: &[String], paths: &Paths) -> Result<bool, String> {
    let found = toolchain::look(paths);
    println!("Liyab's home: {}", paths.home.display());
    println!(
        "rustup: {}",
        found
            .rustup
            .as_ref()
            .map(|path| path.display().to_string())
            .unwrap_or_else(|| "not found".to_string())
    );
    if let Some(cargo) = &found.own_cargo {
        println!("Liyab's own Rust (Get ready): {}", cargo.display());
    }
    println!(
        "Microsoft's C++ linker: {}",
        if found.microsoft_linker { "installed" } else { "not found" }
    );
    for toolchain in &found.toolchains {
        println!(
            "  {} [{}]{}{}",
            toolchain.name,
            toolchain.version,
            if toolchain.has_src {
                ", with sources"
            } else {
                ""
            },
            if toolchain.ours { ", Liyab's own" } else { "" }
        );
        let bare: Vec<&str> = toolchain
            .targets
            .iter()
            .map(String::as_str)
            .filter(|target| target.contains("none"))
            .collect();
        if !bare.is_empty() {
            println!("      for chips: {}", bare.join(", "));
        }
    }
    for tool in &found.tools {
        println!("  {} ({}): {}", tool.name, tool.from, tool.path.display());
    }
    if let Some(bin) = &found.xtensa_bin {
        println!("  the Xtensa linker: {}", bin.display());
    }
    let board = board_named(args)?;
    println!(
        "\n{} ({}): {}",
        board.name,
        board.chip,
        board.standing_sentence()
    );
    if !board.lacks.is_empty() {
        println!("  {}", board.lacks);
    }
    let needs = toolchain::needs(board, &found);
    for need in &needs {
        println!(
            "  [{}] {}: {}",
            if need.met { "ok" } else { "MISSING" },
            need.what,
            need.detail
        );
        if let Some(mend) = &need.mend {
            println!("        to mend: {mend}");
        }
    }
    Ok(needs.iter().all(|need| need.met))
}

// Errors that a lesson deliberately asks the student to make. This is a reviewed
// expectation, never updated from the compiler output of the run being graded.
const EXPECTED_ERRORS: &[(&str, &str, usize)] = &[
    ("when-it-goes-red/broken", "E0596", 12),
    ("what-a-build-says/broken", "E0596", 12),
    ("words-that-are-offered/slip", "E0599", 12),
    ("names-for-values/twice", "E0384", 25),
    ("numbers-have-sizes/mixed", "E0308", 21),
    ("functions/two", "E0061", 25),
    ("who-owns-the-pin/twice", "E0382", 22),
    ("lending-the-light/moved", "E0382", 32),
    ("choosing-and-repeating/number", "E0308", 23),
    ("tuples-and-arrays/five", "E0308", 26),
    ("text-on-a-chip/string", "E0425", 18),
    ("structs/half", "E0308", 30),
    ("methods/fixed", "E0596", 50),
    ("match/missing", "E0004", 30),
    ("option/plus", "E0369", 39),
    ("result/ignored", "E0277", 54),
    ("traits/half", "E0046", 47),
    ("generics/anything", "E0369", 16),
    ("closures/fixed", "E0596", 31),
    ("iterators/sum", "E0277", 20),
    ("const-and-static/changed", "E0070", 43),
    ("bits/nine", "arithmetic_overflow", 25),
    ("integer-overflow/big", "overflowing_literals", 18),
    ("converting/into", "E0277", 22),
    ("shadowing-and-scope/outside", "E0425", 28),
    ("panic/known", "unconditional_panic", 29),
    ("fractions/mixed", "E0308", 21),
];

// Unlike a broken example, this exercise must build twice. The only edit is
// .await. Do not hide the lint or accept arbitrary warnings in this lesson.
const FUTURE_LESSON: &str = "what-a-future-is";
const FUTURE_SLIP: &str = "what-a-future-is/forgot";
const FUTURE_FIXED: &str = "what-a-future-is/main";
const FUTURE_LINT: &str = "unused_must_use";
const FUTURE_LINE: usize = 45;
const FUTURE_NOTE: &str = "futures do nothing unless you `.await` or poll them";
const TIMER: &str = "        Timer::after(Duration::from_secs(2));";

fn timer_pair(forgot: &str, main: &str) -> bool {
    forgot.lines().nth(FUTURE_LINE - 1) == Some(TIMER)
        && forgot.matches(TIMER).count() == 1
        && forgot.replace(TIMER, &TIMER.replace(';', ".await;")) == main
}

fn check_timer_pair(lesson: &lessons::Lesson, board: &Board) -> Result<(), String> {
    if lesson.id == FUTURE_LESSON {
        let pair = lesson.code_for("forgot", board).zip(lesson.code_for("main", board));
        if !pair.is_some_and(|(slip, fixed)| timer_pair(&slip, &fixed)) {
            return Err(format!("{}: the timer exercise and its fix no longer match", board.id));
        }
    }
    Ok(())
}

fn timer_warning(warnings: &[runner::Diagnostic]) -> bool {
    let [d] = warnings else { return false };
    d.level == Level::Warning
        && d.code.as_deref() == Some(FUTURE_LINT)
        && d.message == "unused `embassy_time::Timer` that must be used"
        && d.in_sketch
        && d.one_primary
        && (d.line, d.column, d.end_line, d.end_column) == (FUTURE_LINE, 9, FUTURE_LINE, 45)
        && d.help.iter().any(|note| note == FUTURE_NOTE)
        && d.fix.iter().flat_map(|fix| &fix.changes).all(|change| change.put.trim() != "let _ =")
        && explain::of(d).is_some_and(|h| h.lesson == Some(FUTURE_LESSON))
}

fn matches_lesson_error(program: &str, code: Option<&str>, line: usize) -> bool {
    EXPECTED_ERRORS.iter().any(|&(name, wanted, at)| {
        name == program && Some(wanted) == code && at == line
    })
}

/// The actual programs and IDs the desktop offers, rather than a hand-maintained
/// board list. Syntax and manifest checks here are not substitutes for a target build.
fn inventory() -> Result<serde_json::Value, String> {
    use serde_json::json;
    use std::collections::{BTreeMap, BTreeSet};

    fn audit(board: &Board, name: &str, source: &str) -> Result<(), String> {
        let at = || format!("{}: {name}", board.id);
        let parsed = syn::parse_file(source).map_err(|e| format!("{}: {e}", at()))?;
        if parsed.items.is_empty() {
            return Err(format!("{}: empty program", at()));
        }
        let manifest = match board.family {
            boards::Family::EspRiscv | boards::Family::EspXtensa => {
                project::esp_manifest("verification", board.chip_name, source)
            }
            boards::Family::Rp => project::rp_manifest("verification", source),
            boards::Family::Stm32 => project::stm_manifest("verification", board.chip_name, source),
            _ => return Err(format!("{}: missing target audit", at())),
        };
        let cargo: toml::Value = toml::from_str(&manifest).map_err(|e| format!("{}: {e}", at()))?;
        let has_kit = cargo.get("dependencies").and_then(|deps| deps.get("liyab")).is_some();
        if has_kit != project::uses_kit(source) {
            return Err(format!("{}: the kit import and dependency disagree", at()));
        }
        Ok(())
    }

    let mut profiles = BTreeMap::new();
    let mut examples = BTreeSet::new();
    let (recipes, recipe_count) = liyab_core::answers::recipes_sketch();
    let samples = project::kit_samples_sketch();
    for board in boards::all().iter().filter(|board| board.can_build()) {
        let mut offered = BTreeSet::new();
        let mut programs = BTreeMap::new();
        let mut covered = BTreeSet::new();
        let mut lit = 0;
        let mut marked = 0;
        for example in examples::for_family(board.family) {
            if !offered.insert(example.id) {
                return Err(format!("{}: duplicate example {}", board.id, example.id));
            }
            examples.insert(example.id);
            audit(board, example.id, &example.for_board(board))?;
        }
        for lesson in lessons::all().iter().filter(|item| item.fits(board.family)) {
            check_timer_pair(lesson, board)?;
            let negative = lesson.meant_to_fail();
            covered.insert(&lesson.id);
            for name in lesson.code.keys() {
                let Some(source) = lesson.code_for(name, board) else { continue };
                let key = format!("{}/{name}", lesson.id);
                audit(board, &key, &source)?;
                programs.insert(key, negative.contains(&name.as_str()));
            }
            for (index, step) in lesson.steps.iter().enumerate() {
                if step.focus.is_none() {
                    continue;
                }
                let Some(code) = lesson.program_at(index).and_then(|n| lesson.code_for(n, board)) else {
                    return Err(format!("{}: {} step {} has no code", board.id, lesson.id, index + 1));
                };
                lit += 1;
                if !step.marks(&code).is_empty() {
                    marked += 1;
                }
            }
        }
        audit(board, "recipe collection", &recipes)?;
        audit(board, "library samples", &samples)?;
        let pack = project::pack_of(board).ok_or_else(|| format!("{}: missing target pack", board.id))?;
        let config = match board.family {
            boards::Family::EspRiscv | boards::Family::EspXtensa => project::esp_config(board),
            boards::Family::Rp => project::rp_config(board),
            boards::Family::Stm32 => project::stm_config(board),
            _ => return Err(format!("{}: missing target configuration", board.id)),
        };
        let settings: toml::Value = toml::from_str(&config).map_err(|e| e.to_string())?;
        if settings.get("build").and_then(|v| v.get("target")).and_then(|v| v.as_str())
            != Some(board.target)
        {
            return Err(format!("{}: target differs from board", board.id));
        }
        let mut note_lines = BTreeMap::new();
        for sketch in liyab_core::note_lines::sketches(board) {
            audit(board, &sketch.name, &sketch.source)?;
            if sketch.wrong.is_none() {
                note_lines.insert(sketch.name, sketch.notes.len());
            }
        }
        let profile = json!({
            "note_lines": note_lines,
            "name": board.name, "family": board.family.key(), "target": board.target,
            "channel": board.channel, "pack": pack, "examples": offered, "programs": programs,
            "lessons": covered, "focused": lit, "marked": marked,
            "extra_libraries": if shelf_blink(board).is_some() { project::LIBRARIES.len() } else { 0 },
        });
        profiles.insert(board.id, profile);
    }
    Ok(json!({
        "schema": 1, "profiles": profiles, "listed_boards": boards::all().len(),
        "expected_errors": EXPECTED_ERRORS,
        "expected_warnings": [[FUTURE_SLIP, FUTURE_LINT, FUTURE_LINE, FUTURE_FIXED]],
        "examples": examples.len(), "lessons": lessons::all().len(),
        "steps": lessons::all().iter().map(|item| item.steps.len()).sum::<usize>(),
        "libraries": project::KIT_LIBRARIES.len(), "recipes": recipe_count,
        "notes": liyab_core::answers::all().len(),
    }))
}

fn list_boards() {
    for board in boards::all() {
        println!(
            "{:<22} {:<14} {:<30} {}",
            board.id,
            board.standing.word(),
            board.target,
            board.name
        );
    }
    let builds = boards::all()
        .iter()
        .filter(|board| board.can_build())
        .count();
    println!(
        "\n{} boards, {} that Liyab writes a project for.",
        boards::all().len(),
        builds
    );
}

fn list_ports() {
    let found = ports::list();
    if found.is_empty() {
        println!("No serial ports. Nothing is plugged in, or it has no driver.");
    }
    for port in &found {
        println!("{}", port.label());
        if !port.boards.is_empty() {
            println!("    may be: {}", port.boards.join(", "));
        }
    }
}

/// Small batches keep a long offline run resumable. Reject missing names, including
/// one misspelling in a batch that otherwise produced valid programs.
fn wanted_names(args: &[String]) -> Result<std::collections::BTreeSet<String>, String> {
    let mut wanted = std::collections::BTreeSet::new();
    if args.iter().any(|arg| arg == "--only") {
        let value = argument(args, "--only").ok_or("--only needs one or more names")?;
        for id in value.split(',') {
            if id.is_empty() || id.starts_with('-') || !wanted.insert(id.to_string()) {
                return Err(format!("Missing or repeated test name: {id}"));
            }
        }
    }
    Ok(wanted)
}

fn require_selection(
    wanted: &std::collections::BTreeSet<String>,
    selected: &std::collections::BTreeSet<String>,
) -> Result<(), String> {
    if let Some(name) = wanted.difference(selected).next() {
        return Err(format!("Nothing was built for {name}."));
    }
    if selected.is_empty() {
        return Err("There were no matching programs.".to_string());
    }
    Ok(())
}

fn check_examples(args: &[String], paths: &Paths) -> Result<bool, String> {
    let board = board_named(args)?;
    let found = toolchain::look(paths);
    let wanted = wanted_names(args)?;
    let loud = args.iter().any(|word| word == "--loud");
    let mut all_well = true;
    let mut selected = std::collections::BTreeSet::new();
    println!("Examples for the {} ({}):", board.name, board.chip);
    // `--kit` builds only what came with the kit and the boards beside the ESP32: the
    // examples that are the same program for every board.
    let kit_only = args.iter().any(|word| word == "--kit");
    for example in examples::for_family(board.family) {
        if !wanted.is_empty() && !wanted.contains(example.id) {
            continue;
        }
        if kit_only && !(example.id.starts_with("kit-") || example.id.starts_with("rp-")) {
            continue;
        }
        selected.insert(example.id.to_string());
        let built = build_with(
            paths,
            board,
            &found,
            &format!("example-{}", example.id),
            &example.for_board(board),
            &examples::files_of(board.family, example.id),
            loud,
        )?;
        all_well &= built.warnings == 0;
        if built.outcome.ok {
            println!(
                "  ok    {:<12} {:>6.0} s  {:>8}  {} warnings",
                example.id,
                built.outcome.seconds,
                size(built.outcome.flash_bytes),
                built.warnings
            );
        } else {
            all_well = false;
            println!(
                "  FAILS {:<12} {:>6.0} s",
                example.id, built.outcome.seconds
            );
            for error in &built.errors {
                say_error(error);
            }
            if built.errors.is_empty() {
                for line in built.lines.iter().rev().take(12).rev() {
                    println!("      {line}");
                }
            }
        }
    }
    require_selection(&wanted, &selected)?;
    Ok(all_well)
}

fn check_libraries(args: &[String], paths: &Paths) -> Result<bool, String> {
    let board = board_named(args)?;
    let only = argument(args, "--only");
    let loud = args.iter().any(|s| s == "--loud");
    let found = toolchain::look(paths);
    let mut all_well = true;
    let mut checked = false;

    // The Liyab libraries: the lines the Libraries list shows for each of them, in one
    // sketch. `--only liyab` keeps to these.
    let kit_wanted = only.as_deref().map_or(true, |name| name == "liyab");
    if kit_wanted && project::has_kit(board) {
        checked = true;
        let source = project::kit_samples_sketch();
        let built = build(paths, board, &found, "liyab-shelf-check", &source, loud)?;
        println!(
            "{}: {} Liyab library samples, {} warnings, ok={}",
            board.name,
            project::KIT_LIBRARIES.len(),
            built.warnings,
            built.outcome.ok
        );
        say_what_went_wrong(&built);
        for warning in &built.warned {
            say_error(warning);
        }
        all_well &= built.outcome.ok && built.warnings == 0;
    }

    // The crates of the shelf: every import and every snippet, in the blink of the board
    // written with the crates of the chip itself. The shelf is offered on every board that
    // builds, so it is tried on each.
    if let Some((mut source, anchor)) = shelf_blink(board) {
        let mut samples = String::new();
        let mut count = 0;
        for lib in project::LIBRARIES {
            if only.as_deref().is_some_and(|s| s != lib.name) {
                continue;
            }
            source = lib.toggle(&source);
            samples.push_str(&format!("    {{ {} }}\n", lib.sample));
            count += 1;
        }
        // The crates a sketch gets by naming them have no card and no lines. A note of Lia's
        // may show any of them on any board, so each has to be there and to build.
        let mut named = Vec::new();
        if only.is_none() {
            for symbol in project::pack_of(board).into_iter().flat_map(project::named_crates) {
                if !project::names(&source, symbol) {
                    source = source.replacen("use ", &format!("use {symbol} as _;\nuse "), 1);
                    named.push(symbol);
                }
            }
        }
        if count > 0 {
            checked = true;
            if !source.contains(anchor) {
                return Err("Blink no longer has the expected insertion point.".into());
            }
            source = source.replacen(anchor, &format!("{samples}{anchor}"), 1);
            let built = build(paths, board, &found, "shelf-check", &source, loud)?;
            println!(
                "{}: {count} library samples, {} warnings, ok={}",
                board.name, built.warnings, built.outcome.ok
            );
            if !named.is_empty() {
                println!("  with the crates a sketch gets by naming them: {}", named.join(", "));
            }
            say_what_went_wrong(&built);
            all_well &= built.outcome.ok && built.warnings == 0;
        }
    }
    if !checked {
        return Err("No matching library.".into());
    }
    Ok(all_well)
}

/// The blink the crates of the shelf are tried in, written with the crates of the chip
/// itself, and the line their snippets go before.
fn shelf_blink(board: &Board) -> Option<(String, &'static str)> {
    let (id, anchor) = match board.family {
        boards::Family::EspRiscv | boards::Family::EspXtensa => ("blink", "    let peripherals"),
        boards::Family::Rp => ("rp-blink", "    let p = embassy_rp::init"),
        boards::Family::Stm32 => ("stm-blink", "    let chip = embassy_stm32::init"),
        _ => return None,
    };
    examples::find(board.family, id).map(|example| (example.for_board(board), anchor))
}

/// The end of what the compiler said, and each error in plain words, when a build failed.
fn say_what_went_wrong(built: &Built) {
    if built.outcome.ok {
        return;
    }
    for line in built.lines.iter().rev().take(18).rev() {
        println!("  {line}");
    }
    for error in &built.errors {
        say_error(error);
    }
}

fn check_lessons(args: &[String], paths: &Paths) -> Result<bool, String> {
    let board = board_named(args)?;
    let found = toolchain::look(paths);
    let wanted = wanted_names(args)?;
    let loud = args.iter().any(|word| word == "--loud");
    let mut all_well = true;
    let mut selected = std::collections::BTreeSet::new();
    println!(
        "Programs of the lessons, for the {} ({}):",
        board.name, board.chip
    );
    for lesson in lessons::all()
        .iter()
        .filter(|lesson| lesson.fits(board.family))
    {
        if !wanted.is_empty() && !wanted.contains(lesson.id.as_str()) {
            continue;
        }
        check_timer_pair(lesson, board)?;
        let meant_to_fail = lesson.meant_to_fail();
        for name in lesson.code.keys() {
            let Some(source) = lesson.code_for(name, board) else {
                continue;
            };
            let wrong_on_purpose = meant_to_fail.contains(&name.as_str());
            selected.insert(lesson.id.to_string());
            let built = build_with(
                paths,
                board,
                &found,
                &format!("lesson-{}-{name}", lesson.id),
                &source,
                &lesson.files_of(name, board),
                loud,
            )?;
            let label = format!("{} / {name}", lesson.id);
            if format!("{}/{name}", lesson.id) == FUTURE_SLIP {
                if !wrong_on_purpose
                    && built.outcome.ok
                    && built.outcome.flash_bytes.is_some_and(|bytes| bytes > 0)
                    && built.errors.is_empty()
                    && timer_warning(&built.warned)
                {
                    println!(
                        "  ok    {label:<34} {:>5.0} s  {:>7}  expected warning [{FUTURE_LINT}] line {FUTURE_LINE}: Timer without .await",
                        built.outcome.seconds,
                        size(built.outcome.flash_bytes)
                    );
                } else {
                    all_well = false;
                    println!("  WRONG {label}: expected one explained [{FUTURE_LINT}] on line {FUTURE_LINE} and a successful build");
                    for item in built.errors.iter().chain(&built.warned) {
                        say_error(item);
                    }
                }
                continue;
            }
            all_well &= built.warnings == 0;
            match (built.outcome.ok, wrong_on_purpose) {
                (true, false) => println!(
                    "  ok    {label:<34} {:>5.0} s  {:>7}  {} warnings",
                    built.outcome.seconds,
                    size(built.outcome.flash_bytes),
                    built.warnings
                ),
                (false, true) => {
                    let explained = built.errors.first().and_then(explain::of);
                    match (&built.errors.first(), explained) {
                        (Some(error), Some(help))
                            if built.errors.len() == 1 && matches_lesson_error(
                                &format!("{}/{name}", lesson.id), error.code.as_deref(), error.line,
                            ) =>
                        {
                            println!(
                                "  ok    {label:<34} fails as it should: [{}] line {}: {}",
                                error.code.as_deref().unwrap_or("-"),
                                error.line,
                                help.title
                            );
                        }
                        _ => {
                            all_well = false;
                            println!(
                                "  WRONG {label:<34} does not give the one expected, explainable error and line:"
                            );
                            for error in &built.errors {
                                say_error(error);
                            }
                        }
                    }
                    if built.errors.len() != 1 {
                        all_well = false;
                        println!(
                            "        (it gives {} errors; a lesson should give one)",
                            built.errors.len()
                        );
                    }
                }
                (true, true) => {
                    all_well = false;
                    println!("  WRONG {label:<34} is meant to fail, and builds");
                }
                (false, false) => {
                    all_well = false;
                    println!("  FAILS {label}");
                    for error in &built.errors {
                        say_error(error);
                    }
                    if built.errors.is_empty() {
                        for line in built.lines.iter().rev().take(12).rev() {
                            println!("      {line}");
                        }
                    }
                }
            }
        }
    }
    require_selection(&wanted, &selected)?;
    Ok(all_well)
}

/// A program that a lesson shows, as Liyab writes it for a board: printed, or written to
/// a file. With it, what is put on a real board is the very text a student is given.
///
/// `liyab-check program LESSON [NAME] [--to FILE] [--board ID]`. Without a name it is the
/// first program the lesson names.
fn lesson_program(args: &[String]) -> Result<bool, String> {
    let word = |at: usize| args.get(at).filter(|word| !word.starts_with("--"));
    let id = word(1).ok_or("Which lesson? liyab-check program LESSON [NAME] [--to FILE] [--board ID]")?;
    let lesson = lessons::find(id).ok_or_else(|| format!("There is no lesson called '{id}'."))?;
    let board = board_named(args)?;
    if !lesson.fits(board.family) {
        return Err(format!("The lesson '{id}' is not for the {}.", board.name));
    }
    let name = match word(2) {
        Some(name) => name.clone(),
        None => lesson
            .steps
            .iter()
            .find_map(|step| step.code.clone())
            .ok_or_else(|| format!("The lesson '{id}' shows no program."))?,
    };
    let source = lesson.code_for(&name, board).ok_or_else(|| {
        let names: Vec<&str> = lesson.code.keys().map(String::as_str).collect();
        format!(
            "The lesson '{id}' has no program '{name}' for the {}. It has: {}.",
            board.name,
            names.join(", ")
        )
    })?;
    match argument(args, "--to") {
        Some(file) => std::fs::write(&file, &source)
            .map(|_| true)
            .map_err(|error| format!("{file}: {error}")),
        None => {
            print!("{source}");
            Ok(true)
        }
    }
}

fn build_file(args: &[String], paths: &Paths) -> Result<bool, String> {
    let file = args
        .get(1)
        .ok_or("Which file? liyab-check build FILE --board ID")?;
    let source = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let board = board_named(args)?;
    let found = toolchain::look(paths);
    let name = std::path::Path::new(file)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "sketch".to_string());
    // The files beside the sketch, as the window takes them along.
    let files = Files::In(data::folder_of(std::path::Path::new(file)));
    let built = build_with(paths, board, &found, &name, &board.fill(&source), &files, true)?;
    for error in &built.errors {
        say_error(error);
    }
    for warning in &built.warned {
        println!("      line {}: warning: {}", warning.line, warning.message);
    }
    println!(
        "{} in {:.0} s, {}, {} warnings.",
        if built.outcome.ok {
            "Built"
        } else {
            "Did not build"
        },
        built.outcome.seconds,
        size(built.outcome.flash_bytes),
        built.warnings
    );
    // Where the program is, for whoever sends it on: a tool that copies it to a board
    // that takes a file.
    if let Some(program) = built.outcome.program.as_ref().filter(|_| built.outcome.ok) {
        println!("The program: {}", program.display());
    }
    Ok(built.outcome.ok)
}

/// The ports that are locked in the settings of this home, each by what it is kept under.
fn locked_ports(paths: &Paths) -> Vec<String> {
    std::fs::read_to_string(paths.settings())
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|settings| settings.get("locked_ports").cloned())
        .and_then(|locked| serde_json::from_value(locked).ok())
        .unwrap_or_default()
}

/// The port that was named, if it is there now and Liyab may use it.
fn port_named(args: &[String], paths: &Paths) -> Result<ports::Port, String> {
    let name = argument(args, "--port")
        .ok_or("Which port? Name it, as in --port COM9. A port is never chosen here.")?;
    let port = ports::list()
        .into_iter()
        .find(|port| port.name.eq_ignore_ascii_case(&name))
        .ok_or_else(|| format!("{name} is not there. `liyab-check ports` lists what is plugged in."))?;
    if port.locked_by(&locked_ports(paths)) {
        return Err(format!(
            "{} is locked in Liyab, so it is not opened and nothing is sent to it.",
            port.name
        ));
    }
    Ok(port)
}

/// Builds one file and puts it on the board on the port that is named, with the command
/// the Upload button of the window runs.
fn upload_file(args: &[String], paths: &Paths) -> Result<bool, String> {
    let file = args
        .get(1)
        .ok_or("Which file? liyab-check upload FILE --board ID --port PORT")?;
    let source = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let board = board_named(args)?;
    if board.upload != boards::Upload::Espflash {
        return Err(format!(
            "This is for a board that is sent to over its port. The {} takes its program another way: for an RP2040 it is `liyab --uf2`.",
            board.name
        ));
    }
    let port = port_named(args, paths)?;
    // A port that is known to be something else is not sent to.
    if !port.boards.is_empty() && !port.boards.contains(&board.id) {
        return Err(format!(
            "{} is {}, and that is not the {}. Nothing was sent.",
            port.name, port.what, board.name
        ));
    }
    // The Upload button of the window does not send a sketch that still holds a
    // placeholder where the name of a network goes. This tool is for testing boards, and
    // what a board says to a placeholder is a thing to test: so it says so, and goes on.
    let yours = liyab_core::placeholders::find(&source);
    if !yours.is_empty() {
        println!(
            "This sketch still holds a placeholder on {}. The window would not send it: {}",
            liyab_core::placeholders::lines(&yours),
            liyab_core::placeholders::refusal(&yours)
        );
    }
    let found = toolchain::look(paths);
    let name = std::path::Path::new(file)
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "sketch".to_string());
    let files = Files::In(data::folder_of(std::path::Path::new(file)));
    let built = build_with(paths, board, &found, &name, &board.fill(&source), &files, false)?;
    for error in &built.errors {
        say_error(error);
    }
    let Some(program) = built.outcome.program.clone().filter(|_| built.outcome.ok) else {
        println!("It did not build, so nothing was sent.");
        return Ok(false);
    };
    println!(
        "Built in {:.0} s, {}, {} warnings.",
        built.outcome.seconds,
        size(built.outcome.flash_bytes),
        built.warnings
    );
    let (command, written) = liyab_core::upload::command(board, &program, &port.name, &found)?;
    println!("Putting it on the board: {written}");
    let job = runner::run(command, runner::Kind::Upload)?;
    // What the tool says is shown as it comes, as the window shows it.
    let mut said: Vec<String> = Vec::new();
    loop {
        for event in job.poll() {
            match event {
                Event::Line(line) => {
                    if let Some(line) = liyab_core::upload::tidy(&line) {
                        println!("    {line}");
                        said.push(line);
                    }
                }
                Event::Diagnostic(_) => {}
                Event::Finished(outcome) => {
                    if outcome.ok {
                        println!("It is on the board, after {:.1} s.", outcome.seconds);
                    } else {
                        println!("It did not get onto the board.");
                        // What Lia would say of it in the window.
                        let all = said.join("\n");
                        // The sentence with the names in it, where there is one, in the
                        // place of what such a failure means in general: as on her card.
                        let about_this = liyab_core::upload::the_chip_is_another(&all, board);
                        match explain::of_text(&all) {
                            Some(help) => {
                                println!(
                                    "Lia: {}. {}",
                                    help.title,
                                    about_this.as_deref().unwrap_or(help.means)
                                );
                                for step in help.try_this {
                                    println!("     try: {step}");
                                }
                            }
                            None => println!("Lia has nothing to say about this one."),
                        }
                    }
                    return Ok(outcome.ok);
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}

/// Opens the port that is named as the serial monitor of the window does, and prints what
/// the board says, each line with the moment it came.
fn listen(args: &[String], paths: &Paths) -> Result<bool, String> {
    let port = port_named(args, paths)?;
    let seconds: f32 = argument(args, "--seconds")
        .and_then(|text| text.parse().ok())
        .unwrap_or(8.0);
    let baud: u32 = argument(args, "--baud")
        .and_then(|text| text.parse().ok())
        .unwrap_or(115_200);
    // What is typed and sent meanwhile, each line at its moment.
    let seconds_of = |name: &str, otherwise: f32| {
        argument(args, name).and_then(|text| text.parse().ok()).unwrap_or(otherwise)
    };
    let (after, apart) = (seconds_of("--after", 1.5), seconds_of("--apart", 1.5));
    let mut to_say: std::collections::VecDeque<(f32, String)> = args
        .iter()
        .enumerate()
        .filter(|(_, word)| *word == "--say")
        .filter_map(|(at, _)| args.get(at + 1))
        .enumerate()
        .map(|(index, line)| (after + apart * index as f32, line.clone()))
        .collect();
    println!("Listening on {} for {seconds:.0} s, as the serial monitor does.", port.label());
    let monitor = ports::Monitor::open(&port.name, baud)?;
    let started = std::time::Instant::now();
    let mut count = 0;
    while started.elapsed().as_secs_f32() < seconds {
        if to_say.front().is_some_and(|(at, _)| started.elapsed().as_secs_f32() >= *at) {
            if let Some((_, line)) = to_say.pop_front() {
                // As the Send box of the window sends it: the line, and a line end.
                monitor.send(&format!("{line}\n"));
                println!("{:7.2} s  > {line}", started.elapsed().as_secs_f32());
            }
        }
        for line in monitor.poll() {
            count += 1;
            println!("{:7.2} s  {line}", started.elapsed().as_secs_f32());
        }
        if monitor.has_ended() {
            println!("The port closed: the board was unplugged, or restarted.");
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    println!("{count} lines in {:.0} s.", started.elapsed().as_secs_f32());
    Ok(count > 0)
}

/// The words each step of each lesson marks in its lit lines, for a board: what a
/// student's eye is drawn to. One line a step, and how many steps light lines in all.
fn list_marks(args: &[String]) -> Result<bool, String> {
    let board = match argument(args, "--board") {
        Some(_) => board_named(args)?,
        None => boards::find("esp32-c3-supermini").ok_or("the first board is gone from the list")?,
    };
    let only = argument(args, "--only");
    let (mut lit, mut marked, mut named) = (0, 0, 0);
    for lesson in lessons::all() {
        if !lesson.fits(board.family) || only.as_deref().is_some_and(|name| name != lesson.id) {
            continue;
        }
        for (index, step) in lesson.steps.iter().enumerate() {
            if step.focus.is_none() {
                continue;
            }
            let Some(text) = lesson.program_at(index).and_then(|name| lesson.code_for(name, board)) else {
                continue;
            };
            lit += 1;
            let words: Vec<&str> = step.marks(&text).into_iter().map(|(from, to)| &text[from..to]).collect();
            if !words.is_empty() {
                marked += 1;
            }
            if step.mark.is_some() {
                named += 1;
            }
            println!(
                "{}/{} {}{}",
                lesson.id,
                index + 1,
                if step.mark.is_some() { "(named) " } else { "" },
                if words.is_empty() { "-".to_string() } else { words.join("  ") }
            );
        }
    }
    println!("{lit} steps light lines for the {}; {marked} of them mark words, {named} by name", board.name);
    Ok(true)
}

/// The run of a sketch in the simulator, an operation a line: its number counted from
/// nought, its line, how many functions deep it is, and what happened.
fn show_trace(args: &[String]) -> Result<bool, String> {
    let file = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("trace wants a file: liyab-check trace sketch.rs --board ID [--values]")?;
    let board = board_named(args)?;
    let source = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let trace = liyab_core::debug::trace(&source, board, &[])?;
    // With `--values`, what every name holds after the operation is said beside it.
    let values = args.iter().any(|word| word == "--values");
    for (index, frame) in trace.frames.iter().enumerate() {
        let held: Vec<String> = frame.locals.iter().map(|(name, value)| format!("{name}={value}")).collect();
        println!(
            "{index:3}  line {:3}  depth {}  {}{}",
            frame.line,
            frame.depth(),
            frame.effect,
            if values { format!("   [{}] in {}", held.join(", "), frame.stack) } else { String::new() }
        );
    }
    println!("{}", trace.end);
    Ok(true)
}

/// Builds every recipe of Lia's notes for a board, in one sketch: the lines she offers
/// to put into a sketch have to be lines that build.
fn check_recipes(args: &[String], paths: &Paths) -> Result<bool, String> {
    let board = board_named(args)?;
    let loud = args.iter().any(|s| s == "--loud");
    let found = toolchain::look(paths);
    let (source, count) = liyab_core::answers::recipes_sketch();
    if let Some(file) = argument(args, "--to") {
        std::fs::write(&file, &source).map_err(|error| format!("{file}: {error}"))?;
    }
    let built = build(paths, board, &found, "recipes-check", &source, loud)?;
    println!(
        "{}: {count} recipes, {} warnings, ok={}",
        board.name, built.warnings, built.outcome.ok
    );
    say_what_went_wrong(&built);
    for warning in &built.warned {
        say_error(warning);
    }
    Ok(built.outcome.ok && built.warnings == 0)
}

/// Round 24: builds the programs of a file for a board, all of them in one sketch. The file is what `ask-each` writes, a reply a
/// line with its program in `code`. The recipes have the usual numbers in them, and people name odd ones: "over ten" gave a
/// second limit below zero, and no board had ever seen it.
fn check_lines(args: &[String], paths: &Paths) -> Result<bool, String> {
    let file = args.get(1).filter(|word| !word.starts_with("--")).ok_or("lines wants a file: liyab-check lines REPLIES.jsonl --board ID")?;
    let board = board_named(args)?;
    let found = toolchain::look(paths);
    let text = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let mut programs = std::collections::BTreeMap::new();
    for row in text.lines().filter(|row| !row.trim().is_empty()) {
        let reply: serde_json::Value = serde_json::from_str(row).map_err(|error| error.to_string())?;
        let (question, code) = (reply["question"].as_str().unwrap_or_default(), reply["code"].as_str().unwrap_or_default());
        if reply["put"].as_bool() == Some(true) && !code.is_empty() {
            programs.entry(code.to_string()).or_insert_with(|| question.replace(['\r', '\n'], " "));
        }
    }
    let (source, count) = liyab_core::answers::sketch_of(programs.iter().map(|(code, question)| ("asked", question.as_str(), code.as_str())));
    if let Some(file) = argument(args, "--to") {
        std::fs::write(&file, &source).map_err(|error| format!("{file}: {error}"))?;
    }
    let built = build(paths, board, &found, "recipes-check", &source, false)?;
    println!("{}: {count} different programs, {} warnings, ok={}", board.name, built.warnings, built.outcome.ok);
    say_what_went_wrong(&built);
    for warning in &built.warned {
        say_error(warning);
    }
    Ok(built.outcome.ok && built.warnings == 0)
}

/// Builds the lines every other note of Lia's shows, for a board. A student copies them, so
/// they are held to what the recipes are held to. A note that shows a mistake has to fail, and
/// with the error it is about.
fn check_notes(args: &[String], paths: &Paths) -> Result<bool, String> {
    use liyab_core::note_lines;
    let board = board_named(args)?;
    let loud = args.iter().any(|s| s == "--loud");
    let only = argument(args, "--only");
    let found = toolchain::look(paths);
    let mut all_well = true;
    let mut checked = false;
    for sketch in note_lines::sketches(board) {
        if only.as_deref().is_some_and(|name| name != sketch.name) {
            continue;
        }
        checked = true;
        if let Some(folder) = argument(args, "--to") {
            let file = std::path::Path::new(&folder).join(format!("{}.rs", sketch.name));
            std::fs::write(&file, &sketch.source).map_err(|error| format!("{}: {error}", file.display()))?;
        }
        let built = build_with(paths, board, &found, &sketch.name, &sketch.source, &sketch.files(), loud)?;
        if let Some(wanted) = sketch.wrong {
            let codes: Vec<&str> = built.errors.iter().filter_map(|error| error.code.as_deref()).collect();
            let is_right = !built.outcome.ok && codes == [wanted];
            if is_right {
                println!("  {} fails as it should, with {wanted}", sketch.name);
            } else {
                println!("  WRONG {} shows {wanted}, and the compiler says: {}", sketch.name, codes.join(", "));
                say_what_went_wrong(&built);
            }
            all_well &= is_right;
            continue;
        }
        println!(
            "{}: {} {} samples, {} warnings, ok={}",
            board.name,
            sketch.notes.len(),
            sketch.name,
            built.warnings,
            built.outcome.ok
        );
        say_what_went_wrong(&built);
        for warning in &built.warned {
            say_error(warning);
        }
        all_well &= built.outcome.ok && built.warnings == 0;
    }
    if !checked {
        return Err("No lines of a note are for this board.".to_string());
    }
    Ok(all_well)
}

/// Only built-in, reviewed examples. This command cannot read a sketch, user
/// history or an externally supplied data set. Test labels never enter fit().
fn routes() -> Result<bool, String> {
    use liyab_core::tutor::inspect_route;
    use serde_json::json;
    let mut rows = Vec::new();
    let sets = [
        ("intent", include_str!("../../training/intents.tsv")),
        ("timing", include_str!("../../training/timing.tsv")),
        ("revision", include_str!("../../training/revisions.tsv")),
        ("review", include_str!("../../evaluation/routing.tsv")),
        ("review", include_str!("../../evaluation/round6.tsv")),
        ("review", include_str!("../../evaluation/round7.tsv")),
        ("review", include_str!("../../evaluation/round7-audit.tsv")),
        ("review", include_str!("../../evaluation/round8.tsv")),
        ("review", include_str!("../../evaluation/round8-audit.tsv")),
        ("review", include_str!("../../evaluation/round9.tsv")),
        ("review", include_str!("../../evaluation/round10.tsv")),
    ];
    for (source, table) in sets {
        for row in table.lines().filter(|s| !s.starts_with('#') && !s.is_empty()) {
            let fields: Vec<_> = row.split('\t').collect();
            let (group, task, expected, query) = match fields.as_slice() {
                [label, question] if source != "review" => ("train", source, *label, *question),
                [set, kind, label, question] if source == "review" && *set != "train" => {
                    (*set, *kind, *label, *question)
                }
                _ => return Err("Invalid routing data".into()),
            };
            let (prediction, similarity, features) = inspect_route(task, query)
                .ok_or_else(|| format!("Unknown classifier: {task}"))?;
            let mut row = json!({
                "group": group, "task": task, "expected": expected, "query": query,
                "prediction": prediction, "similarity": similarity, "features": features,
            });
            // Round 10: the label the current fit uses, when a reviewed correction applies.
            if group == "train" {
                if let Some(label) = liyab_core::tutor::corrected_label(task, expected, query) {
                    row["corrected"] = json!(label);
                }
            }
            rows.push(row);
        }
    }
    println!("{}", json!({"schema": 1, "rows": rows}));
    Ok(true)
}

/// The topic decision for one question typed on the command line, for offline
/// research. Like `ask`, it reads no file, sketch or data set, and fits nothing.
/// The similarity is a cosine score, not a probability.
fn route(args: &[String]) -> Result<bool, String> {
    use liyab_core::tutor::inspect_route;
    let question = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("route wants a question: liyab-check route \"debounce my button\"")?;
    let task = argument(args, "--task").unwrap_or_else(|| "intent".to_string());
    let (prediction, similarity, features) = inspect_route(&task, question)
        .ok_or_else(|| format!("Unknown classifier: {task}"))?;
    println!(
        "{}",
        serde_json::json!({
            "task": task, "query": question, "prediction": prediction,
            "similarity": similarity, "features": features,
        })
    );
    Ok(true)
}

/// What one answer is, as JSON: what `ask --json` prints, and each line of `ask-each`.
fn answer_json(board: &boards::Board, answer: &liyab_core::tutor::Answer) -> serde_json::Value {
    serde_json::json!({
        "board": board.id, "title": answer.title, "text": answer.text,
        "also": answer.also, "noted": answer.noted, "code": answer.more, "voice": answer.voice,
        "change": answer.change, "can_revise": answer.can_revise(),
        "practice": answer.practice.as_ref().map(|draft| &draft.code),
        "target": answer.practice.as_ref().map(|draft| draft.board_id),
        "lessons": answer.lessons.iter().map(|one| (&one.lesson.id, &one.lesson.title, one.step, one.teaches)).collect::<Vec<_>>(),
        "related": answer.related, "guess": answer.guess, "put": answer.put, "unknown": answer.manner == liyab_core::answers::Manner::Unknown,
        "wires": answer.wires.iter().map(|wire| (&wire.leg, &wire.to, &wire.beside, wire.carries.word())).collect::<Vec<_>>(),
        "rows": answer.rows.iter().map(|row| (&row.name, &row.value)).collect::<Vec<_>>(),
        "bands": answer.bands,
    })
}

/// Round 14: what Lia answers to each line of a file, one line of JSON each, with the
/// question beside it. One program reads the encoder once for all of them.
fn ask_each(args: &[String]) -> Result<bool, String> {
    use liyab_core::tutor::{self, Context};
    let file = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("ask-each wants a file of questions, one a line")?;
    let questions = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let board = match argument(args, "--board") {
        Some(_) => board_named(args)?,
        None => boards::find("esp32-c3-supermini").ok_or("the first board is gone from the list")?,
    };
    let source = examples::first(board).unwrap_or_default();
    // With --sense N, the N owners of declared questions that come nearest, for study.
    let near: Option<usize> = argument(args, "--sense").and_then(|n| n.parse().ok());
    let fits = args.iter().any(|word| word == "--fits");
    // Round 22, with --by-rule: only what the rules answer before a note is weighed, for study.
    let by_rule = args.iter().any(|word| word == "--by-rule");
    // Round 25, with --sure: how probable it is that each of the best notes helps, for study.
    let sure = args.iter().any(|word| word == "--sure");
    // Round 24, with --by-half: only the wishes of which one half is known, whatever the notes say.
    let by_half = args.iter().any(|word| word == "--by-half");
    // Round 30, with --by-request: the programs that are put together for a request, and by which way, for study.
    let by_request = args.iter().any(|word| word == "--by-request");
    for question in questions.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let context = Context { board, source: &source, help: None, problem: None, lesson: None };
        let mut way = "";
        let answer = if by_half {
            let Some(answer) = tutor::by_half(question, &context) else { continue };
            answer
        } else if by_request {
            let Some((found_by, answer)) = tutor::by_request(question, &context) else { continue };
            way = found_by;
            answer
        } else if by_rule {
            let Some(answer) = tutor::by_rule(question, &context) else { continue };
            answer
        } else {
            tutor::ask(question, context)
        };
        let mut report = answer_json(board, &answer);
        report["question"] = serde_json::Value::from(question);
        if by_request {
            report["way"] = serde_json::Value::from(way);
        }
        if let (Some(most), Some((encoder, declared))) = (near, liyab_core::sense::ready()) {
            let mut nearness: Vec<(&str, (f32, usize))> = declared.nearness(&encoder.embed(question)).into_iter().collect();
            nearness.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0).then_with(|| a.0.cmp(b.0)));
            report["sense"] = nearness
                .iter()
                .take(most)
                .map(|(owner, (score, _))| serde_json::json!([owner, score]))
                .collect();
        }
        // Round 16, with --fits: what the router found by the words, the best first, each with
        // how well it fits and how much of the question it covers, for study.
        if fits {
            report["fits"] = serde_json::json!(tutor::why(question).1);
        }
        if sure {
            report["sure"] = serde_json::json!(tutor::how_sure(question, board));
            report["bank"] = serde_json::json!(tutor::of_the_bank(question, board));
        }
        println!("{report}");
    }
    Ok(true)
}

/// Round 21: answers each line of its input with a line, until the input ends. A line is a board and what is
/// said to her on it, one turn after another, and the answer to the last is given as `ask --json` gives it:
///
/// ```text
/// {"board": "pico", "turns": ["what is a servo", "show me an example"]}
/// ```
///
/// With `"study": true` it says as well how sure the notes are for the last turn, and what of the bank comes near it.
///
/// The verification asks some nine hundred questions. A program that reads both networks and the bank anew for
/// each of them spends nearly all of its time on that.
fn talk() -> Result<bool, String> {
    use liyab_core::tutor::{self, Answer, Context};
    use std::io::{BufRead, Write};
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|error| error.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let said: serde_json::Value = serde_json::from_str(&line).map_err(|error| format!("{line}: {error}"))?;
        let board = said["board"].as_str().and_then(boards::find).ok_or_else(|| format!("{line}: which board?"))?;
        let source = examples::first(board).unwrap_or_default();
        let mut answer: Option<Answer> = None;
        for turn in said["turns"].as_array().into_iter().flatten().filter_map(serde_json::Value::as_str) {
            let context = Context { board, source: &source, help: None, problem: None, lesson: None };
            answer = Some(tutor::ask_next(turn, context, answer.as_ref()));
        }
        let answer = answer.ok_or_else(|| format!("{line}: nothing was asked"))?;
        let mut report = answer_json(board, &answer);
        if let Some(last) = said["turns"].as_array().and_then(|turns| turns.last()?.as_str()).filter(|_| said["study"] == true) {
            report["sure"] = serde_json::json!(tutor::how_sure(last, board));
            report["bank"] = serde_json::json!(tutor::of_the_bank(last, board));
            report["meant"] = serde_json::json!(tutor::what_may_be_said(last, board));
        }
        writeln!(out, "{report}")
            .and_then(|()| out.flush())
            .map_err(|error| error.to_string())?;
    }
    Ok(true)
}

/// Round 25: how the second of two questions reads, a line of JSON for each. The file has the two with a tab between them,
/// and what stands behind a second tab is handed on as it is.
fn go_on(args: &[String]) -> Result<bool, String> {
    use liyab_core::tutor::{self, Context};
    let file = args.get(1).filter(|word| !word.starts_with("--")).ok_or("go-on wants a file: a question, a tab, the next one")?;
    let rows = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let board = match argument(args, "--board") {
        Some(_) => board_named(args)?,
        None => boards::find("esp32-c3-supermini").ok_or("the first board is gone from the list")?,
    };
    let source = examples::first(board).unwrap_or_default();
    for row in rows.lines().filter(|row| !row.trim().is_empty() && !row.starts_with('#')) {
        let mut fields = row.split('\t');
        let (Some(first), Some(then)) = (fields.next(), fields.next()) else {
            return Err(format!("{row}: where is the second question?"));
        };
        let context = Context { board, source: &source, help: None, problem: None, lesson: None };
        let mut report = tutor::how_it_goes_on(first, then, &context);
        report["beside"] = fields.collect::<Vec<_>>().into();
        println!("{report}");
    }
    Ok(true)
}

/// Round 25: the numbers the encoder gives for each line of a file: 384 of four bytes, one line after another, for the
/// scripts that train a small judge on them.
fn numbers(args: &[String]) -> Result<bool, String> {
    use std::io::Write;
    let (Some(file), Some(out)) = (args.get(1), args.get(2)) else {
        return Err("numbers wants a file of texts, one a line, and a file to write".to_string());
    };
    let encoder = liyab_core::sense::encoder().ok_or("this liyab-check was built without assets/lia-sense.bin")?;
    let texts = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let mut written = std::io::BufWriter::new(std::fs::File::create(out).map_err(|error| format!("{out}: {error}"))?);
    let mut count = 0;
    for text in texts.lines() {
        for number in encoder.embed(text) {
            written.write_all(&number.to_le_bytes()).map_err(|error| error.to_string())?;
        }
        count += 1;
    }
    written.flush().map_err(|error| error.to_string())?;
    println!("{count} lines, model {}", encoder.weights_sha256);
    Ok(true)
}

/// Round 20: what the words of a question say of some notes, for the study in which the
/// decision rule is fitted. The file has one JSON object a line: `question`, and `notes` by id.
/// With `--words` it leaves out what the rule makes of the question, which takes most of the time.
/// With `--vectors FILE` the numbers of each question, as it is read, go into a file: 384 of four
/// bytes for each, one question after another. With `--itself-left-out` a question that stands among the graded ones is
/// measured as if it did not. With `--without-the-judge` her net is measured alone, which takes a tenth of the time.
fn study(args: &[String]) -> Result<bool, String> {
    use std::io::Write;
    let file = args.get(1).ok_or("study wants a file")?;
    let only_words = args.iter().any(|word| word == "--words");
    if args.iter().any(|word| word == "--itself-left-out") {
        liyab_core::tutor::leave_itself_out();
    }
    if args.iter().any(|word| word == "--without-the-judge") {
        liyab_core::tutor::leave_the_judge_out();
    }
    let mut vectors = match argument(args, "--vectors") {
        Some(path) => Some(std::io::BufWriter::new(std::fs::File::create(&path).map_err(|error| format!("{path}: {error}"))?)),
        None => None,
    };
    let board = boards::find("esp32-c3-supermini").ok_or("the first board is gone from the list")?;
    let rows = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    for row in rows.lines().filter(|row| !row.trim().is_empty()) {
        let row: serde_json::Value = serde_json::from_str(row).map_err(|error| error.to_string())?;
        let question = row["question"].as_str().ok_or("a row without a question")?;
        let notes: Vec<String> = row["notes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_string))
            .collect();
        let (studied, numbers) = liyab_core::tutor::study(question, &notes, board, only_words);
        println!("{studied}");
        if let Some(out) = &mut vectors {
            for number in numbers {
                out.write_all(&number.to_le_bytes()).map_err(|error| error.to_string())?;
            }
        }
    }
    if let Some(out) = &mut vectors {
        out.flush().map_err(|error| error.to_string())?;
    }
    Ok(true)
}

/// Round 14: how near a question comes to what each thing she answers with declares it
/// answers, the nearest first, with the declared question that comes nearest.
fn sense(args: &[String]) -> Result<bool, String> {
    use liyab_core::sense;
    let question = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("sense wants a question: liyab-check sense \"what is a slice\"")?;
    let top: usize = argument(args, "--top").and_then(|n| n.parse().ok()).unwrap_or(8);
    let (encoder, declared) = sense::ready().ok_or("this Liyab has no encoder, or declared questions made by another")?;
    let texts = liyab_core::tutor::declared_texts();
    if sense::texts_sha256(&texts) != declared.texts {
        return Err("answers/declared.bin is not made from the notes as they are: run liyab-check declared".into());
    }
    let started = std::time::Instant::now();
    let numbers = encoder.embed(question);
    let took = started.elapsed();
    let mut near: Vec<(&str, (f32, usize))> = declared.nearness(&numbers).into_iter().collect();
    near.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0).then_with(|| a.0.cmp(b.0)));
    let rows: Vec<serde_json::Value> = near
        .iter()
        .take(top)
        .map(|(owner, (score, index))| serde_json::json!({"owner": owner, "score": score, "nearest": texts[*index].1}))
        .collect();
    println!(
        "{}",
        serde_json::json!({"question": question, "pieces": encoder.pieces(question).len(), "ms": took.as_secs_f64() * 1000.0, "near": rows})
    );
    Ok(true)
}

/// Round 14: works out the numbers of every declared question with the encoder and writes
/// them to a file: `answers/declared.bin`, which the program is built with.
fn declared(args: &[String]) -> Result<bool, String> {
    use liyab_core::sense;
    // The declared questions themselves, for a check from outside: [[owner, question], ...].
    if args.get(1).map(String::as_str) == Some("--texts") {
        println!("{}", serde_json::json!(liyab_core::tutor::declared_texts()));
        return Ok(true);
    }
    let file = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("declared wants the file to write: liyab-check declared crates\\liyab-core\\answers\\declared.bin")?;
    let encoder = sense::encoder().ok_or("this Liyab has no encoder: make assets/lia-sense.bin with tools/make_sense.py")?;
    let texts = liyab_core::tutor::declared_texts();
    let started = std::time::Instant::now();
    let bytes = sense::Declared::write(encoder, &texts);
    std::fs::write(file, &bytes).map_err(|error| format!("{file}: {error}"))?;
    println!(
        "{file}: {} declared questions, {} bytes, in {:.1} s, texts {}",
        texts.len(),
        bytes.len(),
        started.elapsed().as_secs_f64(),
        sense::texts_sha256(&texts)
    );
    Ok(true)
}

/// Rounds 25 and 26: works out the numbers of the usual next questions (`answers/next.toml`) and writes them to a file which the
/// program is built with: `usual` as they stand to `answers/next.bin`, `spelled` with the name of their thing to
/// `answers/next-spelled.bin`.
fn usual(args: &[String]) -> Result<bool, String> {
    use liyab_core::sense;
    let is_spelled = args.first().is_some_and(|word| word == "spelled");
    let file = args.get(1).ok_or("the file to write is missing: liyab-check usual answers\\next.bin, or liyab-check spelled answers\\next-spelled.bin")?;
    let encoder = sense::encoder().ok_or("this Liyab has no encoder: make assets/lia-sense.bin with tools/make_sense.py")?;
    let texts = if is_spelled { liyab_core::tutor::spelled_questions() } else { liyab_core::tutor::usual_questions() };
    let bytes = sense::Declared::write(encoder, &texts);
    std::fs::write(file, &bytes).map_err(|error| format!("{file}: {error}"))?;
    println!("{file}: {} usual questions, {} bytes, texts {}", texts.len(), bytes.len(), sense::texts_sha256(&texts));
    Ok(true)
}

/// Round 28: works out the numbers of every way the bank of answers is asked (`answers/known.tsv`) and writes them to a file
/// which the program is built with, `answers/known.bin`.
fn known(args: &[String]) -> Result<bool, String> {
    use liyab_core::sense;
    let file = args.get(1).ok_or("the file to write is missing: liyab-check known answers\\known.bin")?;
    let encoder = sense::encoder().ok_or("this Liyab has no encoder: make assets/lia-sense.bin with tools/make_sense.py")?;
    let started = std::time::Instant::now();
    let texts = liyab_core::tutor::bank_questions();
    let bytes = sense::Lines::write(encoder, texts);
    std::fs::write(file, &bytes).map_err(|error| format!("{file}: {error}"))?;
    println!("{file}: {} questions of the bank, {} bytes, in {:.1} s", texts.len(), bytes.len(), started.elapsed().as_secs_f64());
    Ok(true)
}

/// Round 20: works out the numbers of the notes and of the graded questions with the encoder and
/// writes them to a file: `answers/taught.bin`, which the program is built with.
fn taught(args: &[String]) -> Result<bool, String> {
    use liyab_core::sense;
    let file = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("taught wants the file to write: liyab-check taught crates\\liyab-core\\answers\\taught.bin")?;
    let encoder = sense::encoder().ok_or("this Liyab has no encoder: make assets/lia-sense.bin with tools/make_sense.py")?;
    let (notes, graded) = liyab_core::tutor::taught_texts();
    let started = std::time::Instant::now();
    let bytes = sense::Taught::write(encoder, &notes, &graded);
    std::fs::write(file, &bytes).map_err(|error| format!("{file}: {error}"))?;
    println!(
        "{file}: {} notes and {} graded questions, {} bytes, in {:.1} s",
        notes.len(),
        graded.len(),
        bytes.len(),
        started.elapsed().as_secs_f64()
    );
    Ok(true)
}

/// Round 20: works out the numbers of what every step of the lessons says and writes them to a
/// file: `answers/in-lessons.bin`, which the program is built with.
fn steps(args: &[String]) -> Result<bool, String> {
    use liyab_core::sense;
    let file = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("steps wants the file to write: liyab-check steps crates\\liyab-core\\answers\\in-lessons.bin")?;
    let encoder = sense::encoder().ok_or("this Liyab has no encoder: make assets/lia-sense.bin with tools/make_sense.py")?;
    let texts = liyab_core::tutor::step_texts();
    let started = std::time::Instant::now();
    let bytes = sense::Spoken::write(encoder, &texts);
    std::fs::write(file, &bytes).map_err(|error| format!("{file}: {error}"))?;
    println!("{file}: {} steps, {} bytes, in {:.1} s", texts.len(), bytes.len(), started.elapsed().as_secs_f64());
    Ok(true)
}

/// Round 16: whether this program gives what she finds by words only when the question means
/// it: the gate is switched on, and it is at work, which wants the encoder built in or beside
/// the program and declared questions made by it. As JSON, for the verification.
fn gate() -> Result<bool, String> {
    use liyab_core::{sense, tutor};
    println!(
        "{}",
        serde_json::json!({
            "switched_on": tutor::ANSWER_GATE,
            "at_work": tutor::gate_at_work(),
            "encoder": sense::encoder().map(|encoder| encoder.weights_sha256.clone()),
            "declared": sense::declared().map_or(0, sense::Declared::len),
            // Round 21: the second network, and whether its word is weighed.
            "judge": sense::judge().map(|judge| judge.weights_sha256.clone()),
            "judge_at_work": tutor::judge_at_work(),
        })
    );
    Ok(true)
}

/// Round 15: what the judge makes of each pair in a file, a line of JSON each: a
/// `question`, and either the `note` it is checked against, by its id, or a `passage`. For
/// each it prints the number (above zero: the note answers), how many word pieces were read
/// and how long it took. One program reads the judge once for all of them.
fn check_each(args: &[String]) -> Result<bool, String> {
    use liyab_core::{answers, sense};
    let file = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("check-each wants a file of pairs, a line of JSON each")?;
    let pairs = std::fs::read_to_string(file).map_err(|error| format!("{file}: {error}"))?;
    let named;
    let checker: &sense::Encoder = match argument(args, "--checker") {
        Some(path) => {
            named = sense::open(std::path::Path::new(&path))?;
            &named
        }
        None => sense::judge().ok_or("this Liyab has no judge: name one with --checker FILE")?,
    };
    let with_pieces = args.iter().any(|word| word == "--pieces");
    for line in pairs.lines().map(str::trim).filter(|line| !line.is_empty()) {
        let pair: serde_json::Value = serde_json::from_str(line).map_err(|error| format!("{line}: {error}"))?;
        let question = pair["question"].as_str().ok_or("a pair without a question")?;
        let passage = match (pair["note"].as_str(), pair["passage"].as_str()) {
            (Some(id), _) => answers::find(id).ok_or_else(|| format!("{id} is not a note"))?.checked_text(),
            (None, Some(passage)) => passage.to_string(),
            (None, None) => return Err("a pair wants a note or a passage".into()),
        };
        let started = std::time::Instant::now();
        let score = checker.check(question, &passage).ok_or("the network named is not a checker")?;
        let took = started.elapsed();
        let (ids, _) = checker.pair(question, &passage, sense::CHECKED_PIECES);
        let mut report = serde_json::json!({"question": question, "note": pair["note"], "score": score, "pieces": ids.len(), "ms": took.as_secs_f64() * 1000.0});
        if with_pieces {
            report["ids"] = serde_json::json!(ids);
        }
        println!("{report}");
    }
    Ok(true)
}

/// What Lia answers to a question, printed as the window lays it out.
fn ask(args: &[String]) -> Result<bool, String> {
    use liyab_core::tutor::{self, Context};
    let question = args
        .get(1)
        .filter(|word| !word.starts_with("--"))
        .ok_or("ask wants a question: liyab-check ask \"what is a slice\"")?;
    let board = match argument(args, "--board") {
        Some(_) => board_named(args)?,
        None => boards::find("esp32-c3-supermini").ok_or("the first board is gone from the list")?,
    };
    let source = match argument(args, "--sketch") {
        Some(file) => std::fs::read_to_string(&file).map_err(|error| format!("{file}: {error}"))?,
        None => examples::first(board).unwrap_or_default(),
    };
    let context = || Context {
        board,
        source: &source,
        help: None,
        problem: None,
        lesson: None,
    };
    let mut answer = tutor::ask(question, context());
    for (index, arg) in args.iter().enumerate().skip(2) {
        if arg == "--then" {
            let next = args.get(index + 1)
                .filter(|q| !q.starts_with("--") && !q.trim().is_empty())
                .ok_or("--then needs a follow-up question")?;
            answer = tutor::ask_next(next, context(), Some(&answer));
        }
    }
    if args.iter().skip(2).any(|word| word == "--json") {
        println!("{}", answer_json(board, &answer));
        return Ok(true);
    }
    if args.iter().skip(2).any(|word| word == "--practice") {
        let draft = answer.practice.ok_or("This answer is not a complete practice sketch.")?;
        print!("{}", draft.code);
        return Ok(true);
    }
    println!("{}", answer.title);
    if let Some(change) = &answer.change {
        println!("  kept:  Other monitor settings. {change}");
    }
    println!("  says:  {}", answer.text);
    if !answer.also.is_empty() {
        println!("  also:  {}", answer.also);
    }
    if let Some((title, words)) = &answer.noted {
        println!("  noted: {title}: {words}");
    }
    let widest = answer.wires.iter().map(|wire| wire.leg.chars().count()).max().unwrap_or(0);
    for wire in &answer.wires {
        println!("  wire:  {:widest$}  {}  {}", wire.leg, wire.to, wire.beside);
    }
    let widest = answer.rows.iter().map(|row| row.name.chars().count()).max().unwrap_or(0);
    for row in &answer.rows {
        println!("  row:   {:widest$}  {}", row.name, row.value.replace('\n', " "));
    }
    if !answer.bands.is_empty() {
        println!("  bands: {}", answer.bands.join(", "));
    }
    for line in answer.more.lines() {
        println!("  |  {line}");
    }
    println!(
        "  voice: {}   manner: {:?}   lesson: {}   line: {}",
        answer.voice.as_deref().unwrap_or("none"),
        answer.manner,
        answer.lesson.unwrap_or("none"),
        answer.line.map_or("none".to_string(), |line| line.to_string())
    );
    if !answer.related.is_empty() {
        let labels: Vec<&str> = answer.related.iter().map(|(label, _)| label.as_str()).collect();
        println!("  next:  {}", labels.join(" | "));
    }
    if args.iter().any(|word| word == "--why") {
        let (words, fits) = tutor::why(question);
        println!("  words: {}", words.join(" "));
        for (name, score, covers) in fits {
            println!("  {score:5.2} fits, covers {covers:4.2}: {name}");
        }
        for (note, words) in tutor::left_out(question, board) {
            if !words.is_empty() {
                println!("  note {note} never speaks of: {}", words.join(" "));
            }
        }
    }
    Ok(true)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths = Paths::find();
    let result = match args.first().map(String::as_str) {
        Some("doctor") => doctor(&args, &paths),
        Some("setup") => get_ready(&args, &paths),
        Some("routes") => routes(),
        Some("route") => route(&args),
        Some("inventory") => inventory().map(|catalog| {
            println!("{catalog}");
            true
        }),
        Some("boards") => {
            list_boards();
            Ok(true)
        }
        Some("ports") => {
            list_ports();
            Ok(true)
        }
        Some("examples") => check_examples(&args, &paths),
        Some("libraries") => check_libraries(&args, &paths),
        Some("lessons") => check_lessons(&args, &paths),
        Some("program") => lesson_program(&args),
        Some("build") => build_file(&args, &paths),
        Some("upload") => upload_file(&args, &paths),
        Some("listen") => listen(&args, &paths),
        Some("curriculum") => match args.get(1) {
            Some(file) => std::fs::write(file, lessons::as_document())
                .map(|_| true)
                .map_err(|error| format!("{file}: {error}")),
            None => {
                print!("{}", lessons::as_document());
                Ok(true)
            }
        },
        // The guide to the Liyab libraries, written from the source of the kit.
        Some("library-guide") => match args.get(1) {
            Some(file) => std::fs::write(file, liyab_core::kit_guide::as_document())
                .map(|_| true)
                .map_err(|error| format!("{file}: {error}")),
            None => {
                print!("{}", liyab_core::kit_guide::as_document());
                Ok(true)
            }
        },
        Some("ask") => ask(&args),
        Some("ask-each") => ask_each(&args),
        Some("sense") => sense(&args),
        Some("study") => study(&args),
        Some("go-on") => go_on(&args),
        Some("numbers") => numbers(&args),
        Some("declared") => declared(&args),
        Some("usual" | "spelled") => usual(&args),
        Some("known") => known(&args),
        Some("taught") => taught(&args),
        Some("steps") => steps(&args),
        // The small pieces of a program and what each prints, for tools/lia_pieces.py.
        Some("pieces") => {
            let rows = liyab_core::tutor::pieces_to_run().into_iter().map(|(name, lines, shows)| serde_json::json!({"name": name, "lines": lines, "shows": shows}));
            println!("{}", serde_json::Value::Array(rows.collect()));
            Ok(true)
        }
        // The effects for a strip of colored lights, for tools/lia_strips.py.
        Some("strips") => {
            let rows = liyab_core::tutor::strips_to_run().into_iter().map(|(name, lines, in_pure)| serde_json::json!({"name": name, "lines": lines, "in_pure": in_pure}));
            println!("{}", serde_json::Value::Array(rows.collect()));
            Ok(true)
        }
        Some("gate") => gate(),
        Some("talk") => talk(),
        Some("check-each") => check_each(&args),
        Some("recipes") => check_recipes(&args, &paths),
        Some("notes") => check_notes(&args, &paths),
        Some("lines") => check_lines(&args, &paths),
        Some("marks") => list_marks(&args),
        Some("trace") => show_trace(&args),
        Some("seed-locks") => seed_locks(&args),
        // Every line she speaks in Ask, for the tool that records her.
        Some("ask-lines") => match args.get(1) {
            Some(file) => std::fs::write(file, liyab_core::tutor::spoken_lines_as_json())
                .map(|_| true)
                .map_err(|error| format!("{file}: {error}")),
            None => {
                print!("{}", liyab_core::tutor::spoken_lines_as_json());
                Ok(true)
            }
        },
        _ => {
            println!("liyab-check doctor | setup [--yes] | inventory | routes | route QUESTION [--task intent|timing|revision] | boards | ports | examples | lessons | libraries | notes | program LESSON [NAME] [--to FILE] | build FILE | upload FILE | listen | curriculum [FILE] | library-guide [FILE] | ask QUESTION [--then QUESTION] [--sketch FILE] [--practice] [--why] | ask-each FILE [--board ID] [--sense N] [--fits] [--by-rule] [--by-half] [--by-request] | sense QUESTION [--top N] | declared FILE | declared --texts | taught FILE | steps FILE | gate | talk | go-on FILE | numbers FILE OUT | check-each FILE [--checker FILE] [--pieces] | ask-lines [FILE] | recipes [--to FILE] | trace FILE [--values] | marks | seed-locks --from HOME [--to DIR]   [--board ID] [--port PORT] [--only NAME] [--loud]");
            Ok(true)
        }
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

/// Merges the lock files of every sketch built in the homes named with `--from` into one
/// lock file for each set of crates: the versions a student's first build begins from
/// (`liyab_core::locks`). Run it on the home of a verification run in which everything built.
fn seed_locks(args: &[String]) -> Result<bool, String> {
    let homes: Vec<std::path::PathBuf> = args
        .windows(2)
        .filter(|pair| pair[0] == "--from")
        .map(|pair| std::path::PathBuf::from(&pair[1]))
        .collect();
    if homes.is_empty() {
        return Err("Name the home of a run in which everything built: seed-locks --from HOME [--from HOME] [--to DIR]".to_string());
    }
    let to = argument(args, "--to").map_or_else(
        || std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("locks"),
        std::path::PathBuf::from,
    );
    let mut texts: std::collections::BTreeMap<&'static str, Vec<String>> = Default::default();
    for home in &homes {
        let build = home.join("build");
        let entries = std::fs::read_dir(&build).map_err(|error| format!("{}: {error}", build.display()))?;
        for board_dir in entries.flatten() {
            let id = board_dir.file_name().to_string_lossy().to_string();
            let Some(board) = boards::find(&id) else {
                println!("  left out {}: no board has that name", board_dir.path().display());
                continue;
            };
            let Some(pack) = project::pack_of(board) else {
                continue;
            };
            let sketches = std::fs::read_dir(board_dir.path())
                .map_err(|error| format!("{}: {error}", board_dir.path().display()))?;
            for sketch in sketches.flatten() {
                if let Ok(text) = std::fs::read_to_string(sketch.path().join("Cargo.lock")) {
                    texts.entry(pack).or_default().push(text);
                }
            }
        }
    }
    let pinned: Vec<(&str, &str)> = project::LIBRARIES
        .iter()
        .map(|library| (library.name, library.version))
        .chain(liyab_core::locks::HELD.iter().copied())
        .collect();
    std::fs::create_dir_all(&to).map_err(|error| format!("{}: {error}", to.display()))?;
    for (pack, list) in &texts {
        let merged = liyab_core::locks::merge(list, &pinned).map_err(|error| format!("{pack}: {error}"))?;
        let file = to.join(format!("{pack}.lock"));
        std::fs::write(&file, &merged.text).map_err(|error| format!("{}: {error}", file.display()))?;
        println!(
            "{pack}: {} lock files, {} crates, {} bytes: {}",
            list.len(),
            merged.packages,
            merged.text.len(),
            file.display()
        );
        for (name, others, kept) in &merged.left_out {
            println!("    {name} {kept}, not {}", others.join(", "));
        }
    }
    Ok(true)
}

/// What Get ready would do for the board, and with `--yes`, doing it: the same plan and
/// the same work as the button in Tools, line by line.
fn get_ready(args: &[String], paths: &Paths) -> Result<bool, String> {
    let board = board_named(args)?;
    let found = toolchain::look(paths);
    let plan = liyab_core::setup::plan(board, &found, paths);
    println!("Get ready for the {} ({}), in {}:", board.name, board.chip, paths.home.display());
    for sentence in &plan.cannot {
        println!("  cannot: {sentence}");
    }
    for (index, step) in plan.steps.iter().enumerate() {
        println!(
            "  {}. {} (about {} to fetch, {} on disk)\n     {}",
            index + 1,
            step.title,
            liyab_core::setup::megabytes(step.download_mb),
            liyab_core::setup::megabytes(step.disk_mb),
            step.detail
        );
    }
    if plan.steps.is_empty() {
        if plan.cannot.is_empty() {
            println!("  Nothing to do: everything this board needs is here.");
        }
        return Ok(plan.cannot.is_empty());
    }
    println!("  {}", plan.summary());
    if !args.iter().any(|word| word == "--yes") {
        println!("Nothing was installed. Add --yes to install it.");
        return Ok(true);
    }
    let job = liyab_core::setup::start(&plan, paths, board);
    let mut ok = false;
    while let Some(event) = job.next() {
        match event {
            liyab_core::setup::Event::Started(index) => {
                println!("[{:>4.0} s] step {}: {}", job.seconds(), index + 1, plan.steps[index].title);
            }
            liyab_core::setup::Event::Line(line) => {
                // Progress bars redraw themselves many times a second. The window shows
                // the last of them; a terminal is better without them.
                if !liyab_core::setup::is_progress(&line) {
                    println!("        {line}");
                }
            }
            liyab_core::setup::Event::Done(index) => {
                println!("[{:>4.0} s] done: {}", job.seconds(), plan.steps[index].title);
            }
            liyab_core::setup::Event::Failed(index, why) => {
                println!("[{:>4.0} s] FAILED: {}: {why}", job.seconds(), plan.steps[index].title);
            }
            liyab_core::setup::Event::Finished(all) => {
                ok = all;
                println!("[{:>4.0} s] {}", job.seconds(), if all { "Ready." } else { "Not ready." });
                break;
            }
        }
    }
    Ok(ok)
}

#[cfg(test)]
mod verification_tests {
    use super::*;
    use liyab_core::elsewhere::Known;
    use std::collections::BTreeSet;

    #[test]
    fn an_empty_or_partial_batch_is_never_green() {
        let args = ["--only".to_string(), "one,two".to_string()];
        let wanted = wanted_names(&args).unwrap();
        let mut selected = BTreeSet::new();
        assert!(require_selection(&wanted, &selected).is_err());
        selected.insert("one".to_string());
        assert!(require_selection(&wanted, &selected).is_err());
        selected.insert("two".to_string());
        assert!(require_selection(&wanted, &selected).is_ok());
        assert!(wanted_names(&args[..1]).is_err());
        assert!(wanted_names(&["--only".to_string(), "one,one".to_string()]).is_err());
    }

    #[test]
    fn the_wrong_failure_is_not_a_pass() {
        let program = "words-that-are-offered/slip";
        assert!(matches_lesson_error(program, Some("E0599"), 12));
        assert!(!matches_lesson_error(program, Some("E0599"), 11));
        assert!(!matches_lesson_error(program, Some("E0596"), 12));
        assert!(!matches_lesson_error(program, None, 12));
        assert!(!matches_lesson_error("unreviewed/broken", Some("E0599"), 12));
    }

    #[test]
    fn the_timer_exercise_requires_the_warning_and_only_that_warning() {
        let mut message = serde_json::json!({
            "reason": "compiler-message",
            "message": {
                "message": "unused `embassy_time::Timer` that must be used",
                "level": "warning", "code": {"code": "unused_must_use"},
                "children": [{"message": FUTURE_NOTE}, {
                    "message": "ignore this value",
                    "spans": [{"suggestion_applicability": "MaybeIncorrect",
                               "file_name": "src/main.rs", "suggested_replacement": "let _ = "}]
                }],
                "rendered": format!("warning: timer\nnote: {FUTURE_NOTE}"),
                "spans": [{"file_name": "src\\main.rs", "is_primary": true,
                           "line_start": 45, "line_end": 45, "column_start": 9, "column_end": 45}]
            }
        });
        let read = |m: &serde_json::Value| match runner::read_message(&m.to_string(), &Known::default()) {
            runner::Message::Diagnostic(d) => d,
            _ => panic!("expected a diagnostic"),
        };
        let d = read(&message);
        assert!(timer_warning(std::slice::from_ref(&d)));
        assert!(d.fix.is_none());
        assert!(d.help.iter().any(|s| s.contains("let _ =")));
        assert!(!timer_warning(&[]));
        assert!(!timer_warning(&[d.clone(), d.clone()]));
        assert!(!timer_warning(&[runner::Diagnostic { line: 44, ..d.clone() }]));
        assert!(!timer_warning(&[runner::Diagnostic { code: None, ..d.clone() }]));
        assert!(!timer_warning(&[runner::Diagnostic { help: vec![], ..d.clone() }]));
        assert!(!timer_warning(&[runner::Diagnostic { rendered: String::new(), ..d.clone() }]));
        assert!(!timer_warning(&[runner::Diagnostic { level: Level::Error, ..d }]));
        message["message"]["spans"][0]["file_name"] = "src/lib.rs".into();
        assert!(!timer_warning(&[read(&message)]));
        message["message"]["spans"][0]["file_name"] = "src/main.rs".into();
        message["message"]["spans"][0]["is_primary"] = false.into();
        assert!(!timer_warning(&[read(&message)]));
    }

    #[test]
    fn the_companion_program_changes_only_await() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let lesson = lessons::find(FUTURE_LESSON).unwrap();
        let slip = lesson.code_for("forgot", board).unwrap();
        let fixed = lesson.code_for("main", board).unwrap();
        assert!(timer_pair(&slip, &fixed));
        assert!(!timer_pair(&slip, &slip));
        assert!(!timer_pair(&slip, &fixed.replace(".await;", ";")));
        assert!(!timer_pair(&slip, &format!("{fixed}// unrelated")));
        assert!(!timer_pair(&format!("\n{slip}"), &format!("\n{fixed}")));
    }

    #[test]
    fn every_deliberate_error_has_one_reviewed_location() {
        let mut programs = BTreeSet::new();
        for lesson in lessons::all() {
            for name in lesson.meant_to_fail() {
                programs.insert(format!("{}/{name}", lesson.id));
            }
        }
        let table: BTreeSet<_> = EXPECTED_ERRORS.iter().map(|row| row.0.to_string()).collect();
        assert_eq!(table.len(), EXPECTED_ERRORS.len());
        assert_eq!(table, programs);
    }

    #[test]
    fn every_supported_profile_has_real_test_inputs() {
        let cases = inventory().unwrap();
        let profiles = cases["profiles"].as_object().unwrap();
        assert!(profiles.len() >= 10);
        assert_eq!(profiles.len(), boards::all().iter().filter(|b| b.can_build()).count());
        for profile in profiles.values() {
            assert!(!profile["examples"].as_array().unwrap().is_empty());
            let programs = profile["programs"].as_object().unwrap();
            assert!(programs.values().any(|bad| bad.as_bool() == Some(true)));
            assert!(programs.values().any(|bad| bad.as_bool() == Some(false)));
        }
    }
}
