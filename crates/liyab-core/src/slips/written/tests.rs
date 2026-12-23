//! Lines as people write them, and what they shall become. No compiler is asked here: the place the
//! parser stops at stands for its mark.

use super::*;

/// A sketch with this in its loop, set in by two steps.
fn in_the_loop(code: &str) -> String {
    let code: String = code.lines().map(|line| format!("        {line}\n")).collect();
    format!(
        "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n#[entry]\nfn main() -> ! {{\n    let mut board = \
         Board::start();\n    let mut button = Button::at(board.pin(PIN_A));\n    let mut lamp = \
         Light::at(board.pin(PIN_B));\n    let mut count = 6;\n    let list = [1, 2, 3];\n    loop {{\n{code}    \
         }}\n}}\n"
    )
}

/// A sketch with this above its `main`.
fn above_the_main(code: &str) -> String {
    let (head, main) = (
        "#![no_std]\n#![no_main]\n\nuse liyab::prelude::*;\n\n",
        "#[entry]\nfn main() -> ! {\n",
    );
    format!(
        "{head}{code}\n\n{main}    let mut board = Board::start();\n    loop {{\n        board.led.on();\n    }}\n}}\n"
    )
}

/// An error on a line, as far as the rules look at it.
fn slip<'a>(known: &'a Known, line: usize, code: &'a str, message: &'a str) -> Slip<'a> {
    let source = known.line(line).unwrap_or("");
    let column = source.len() - source.trim_start().len() + 1;
    Slip {
        code,
        message,
        names: in_backticks(message),
        label: "",
        advice: &[],
        fix: None,
        rendered: "",
        line,
        column,
        end_line: line,
        end_column: source.chars().count() + 1,
        source,
        marks: &[],
        sheet: Sheet::of(known),
    }
}

/// The sketch after the press. Nothing when none is offered.
fn after(sketch: &str, found: Option<Found>) -> Option<String> {
    match found?.mend {
        Mend::Own(fix) => fix.applied(sketch).map(|(text, _)| text),
        _ => None,
    }
}

/// What does not become what it shall, with what came of it.
fn wrong(cases: &[(&str, &str)], frame: fn(&str) -> String, mend: fn(&str) -> Option<String>) -> Vec<String> {
    let differs = |(before, wanted): &(&str, &str)| {
        let sketch = frame(before);
        let wanted = frame(wanted);
        let made = mend(&sketch);
        if made.as_deref() == Some(wanted.as_str()) {
            return None;
        }
        let made = made.unwrap_or_else(|| "nothing".to_string());
        let old: Vec<&str> = sketch.lines().collect();
        let new: Vec<&str> = made
            .lines()
            .filter(|line| !old.contains(line))
            .map(str::trim_end)
            .collect();
        Some(format!("{before}\n    became {}", new.join("\n           ")))
    };
    cases.iter().filter_map(differs).collect()
}

fn by_the_parser(sketch: &str) -> Option<String> {
    let known = Known::of(sketch);
    let stop = stops_at(sketch)?;
    let slip = slip(
        &known,
        stop.line,
        "",
        "expected one of `!`, `.`, `;`, `?`, or `}`, found something else",
    );
    after(sketch, found(&slip))
}

#[test]
fn a_block_held_by_its_margin_gets_its_braces() {
    let cases = [
        (
            "if count > 5:\n    board.led.on()\nelif count > 3:\n    board.led.off()\nelse:\n    count = 0",
            "if count > 5 {\n    board.led.on();\n} else if count > 3 {\n    board.led.off();\n} else {\n    count = 0;\n}",
        ),
        ("while count > 5:\n    count -= 1", "while count > 5 {\n    count -= 1;\n}"),
        ("while True:\n    count += 1;", "loop {\n    count += 1;\n}"),
        ("for i in range(5):\n    println!(\"{i}\");", "for i in 0..5 {\n    println!(\"{i}\");\n}"),
        ("if count > 5: board.led.on()", "if count > 5 { board.led.on(); }"),
        ("if count > 5 then\n    board.led.on();\nend", "if count > 5 {\n    board.led.on();\n}"),
        ("if (count > 5) then board.led.on();", "if count > 5 { board.led.on(); }"),
        ("if count > 5\n    board.led.on();", "if count > 5 {\n    board.led.on();\n}"),
        (
            "if count > 5\n{\n    board.led.on();\n}\nelse if count > 3 then\n{\n    board.led.off();\n}",
            "if count > 5\n{\n    board.led.on();\n}\nelse if count > 3\n{\n    board.led.off();\n}",
        ),
    ];
    let wrong = wrong(&cases, in_the_loop, by_the_parser);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_question_is_written_with_signs() {
    let cases = [
        ("if button.is pressed() {\n}", "if button.is_pressed() {\n}"),
        ("if button is pressed {\n}", "if button.is_pressed() {\n}"),
        ("if button is not pressed {\n}", "if !button.is_pressed() {\n}"),
        ("if count > 5 & count < 9 {\n}", "if count > 5 && count < 9 {\n}"),
        ("if count > 5 and count < 9 {\n}", "if count > 5 && count < 9 {\n}"),
        ("if not button.is_pressed() {\n}", "if !button.is_pressed() {\n}"),
        ("if count < 5 || > 9 {\n}", "if count < 5 || count > 9 {\n}"),
        ("if count is > 5 {\n}", "if count > 5 {\n}"),
        ("if count greater then 5 {\n}", "if count > 5 {\n}"),
        ("if count is greater than 5 {\n}", "if count > 5 {\n}"),
        ("if count is 5 {\n}", "if count == 5 {\n}"),
        ("if count is not 5 {\n}", "if count != 5 {\n}"),
        ("if count => 5 {\n}", "if count >= 5 {\n}"),
        ("if count = > 5 {\n}", "if count >= 5 {\n}"),
        ("while count = < 5 {\n}", "while count <= 5 {\n}"),
        ("if count <> 5 {\n}", "if count != 5 {\n}"),
        ("if count between 5 and 9 {\n}", "if count >= 5 && count <= 9 {\n}"),
        ("unless count > 5 {\n}", "if count <= 5 {\n}"),
        (
            "until count > 5 {\n    count += 1;\n}",
            "while count <= 5 {\n    count += 1;\n}",
        ),
        (
            "if count > 5 {\n} elseIf count > 3 {\n}",
            "if count > 5 {\n} else if count > 3 {\n}",
        ),
        (
            "if count > 5 {\n} elif count > 3 {\n}",
            "if count > 5 {\n} else if count > 3 {\n}",
        ),
        (
            "if count > 5 {\n} else count > 3 {\n}",
            "if count > 5 {\n} else if count > 3 {\n}",
        ),
        ("If count > 5 {\n}", "if count > 5 {\n}"),
    ];
    let wrong = wrong(&cases, in_the_loop, by_the_parser);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn what_goes_round_is_written_as_rust_does() {
    let cases = [
        ("for i from 1 to 5 {\n}", "for i in 1..=5 {\n}"),
        ("for i = 1 to 5 {\n}", "for i in 1..=5 {\n}"),
        ("for i in 1 to 5 {\n}", "for i in 1..=5 {\n}"),
        ("for i from 5 downto 0 {\n}", "for i in (0..=5).rev() {\n}"),
        ("for i in 0, 10, 2 {\n}", "for i in [0, 10, 2] {\n}"),
        ("for 0..5 {\n}", "for i in 0..5 {\n}"),
        ("for value of list {\n}", "for value in list {\n}"),
        (
            "for i, value in list {\n}",
            "for (i, value) in list.iter().enumerate() {\n}",
        ),
        ("repeat 3 times {\n}", "for _ in 0..3 {\n}"),
        ("loop 3 {\n}", "for _ in 0..3 {\n}"),
    ];
    let wrong = wrong(&cases, in_the_loop, by_the_parser);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_name_gets_its_value() {
    let cases = [
        ("let far := 5;", "let far = 5;"),
        ("let far is 5;", "let far = 5;"),
        ("let far 5;", "let far = 5;"),
        ("set count to 5;", "count = 5;"),
        ("count := 5;", "count = 5;"),
        ("let int far = 5;", "let far: i32 = 5;"),
        ("let far i32 = 5;", "let far: i32 = 5;"),
        ("i32 far = 5;", "let far = 5;"),
        ("far: i32 = 5;", "let far: i32 = 5;"),
        ("mut far = 5;", "let mut far = 5;"),
        ("mut let far = 5;", "let mut far = 5;"),
        ("let let far = 5;", "let far = 5;"),
        ("let far: i32[3] = [1, 2, 3];", "let far: [i32; 3] = [1, 2, 3];"),
        ("let far[3] = [1, 2, 3];", "let far = [1, 2, 3];"),
        ("let far = {1, 2, 3};", "let far = [1, 2, 3];"),
        ("let servo = new Servo(5);", "let mut servo = Servo::new(board.pin(5));"),
        ("let share = 50%;", "let share = 50;"),
    ];
    let wrong = wrong(&cases, in_the_loop, by_the_parser);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn what_is_handed_over_stands_in_brackets_with_commas() {
    let cases = [
        ("wait ms(500);", "wait_ms(500);"),
        ("lamp.color(255 0 0);", "lamp.color(255, 0, 0);"),
        (
            "println!(\"{} {}\", count count);",
            "println!(\"{} {}\", count, count);",
        ),
        ("println!(\"Count: \" count);", "println!(\"Count: {}\", count);"),
        ("println!(\"Count: {}\" count);", "println!(\"Count: {}\", count);"),
        ("println!(\"Count: {}\" % count);", "println!(\"Count: {}\", count);"),
        ("println!(\"Count: %d\" % count);", "println!(\"Count: {}\", count);"),
        ("println!(\"{}\".format(count));", "println!(\"{}\", count);"),
        ("wait_ms(500;)", "wait_ms(500);"),
        ("wait_ms 500;", "wait_ms(500);"),
        ("board,led.on();", "board.led.on();"),
        ("let far = [1 2 3];", "let far = [1, 2, 3];"),
        (
            "let far = [\n    1,\n    2\n    3,\n];",
            "let far = [\n    1,\n    2,\n    3,\n];",
        ),
        ("board.led.on():", "board.led.on();"),
        ("count = count × 2;", "count = count * 2;"),
        ("if count ≥ 5 {\n}", "if count >= 5 {\n}"),
    ];
    let wrong = wrong(&cases, in_the_loop, by_the_parser);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_line_of_a_function_is_written_as_rust_does() {
    let cases = [
        (
            "fn add(int a, int b) -> i32 {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "fn add(a i32, b i32) -> i32 {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "fn add(a: i32 b: i32) -> i32 {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "fn add(a: i32; b: i32) -> i32 {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "fn add(a: i32, b: i32): i32 {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "fn add(a: i32, b: i32) i32 {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "fn int add(int a, int b) {\n    a + b\n}",
            "fn add(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        ("function blink() {\n}", "fn blink() {\n}"),
        ("def blink():\n    wait_ms(500)", "fn blink() {\n    wait_ms(500);\n}"),
        ("fn blink {\n}", "fn blink() {\n}"),
        ("fn blink(Light &lamp) {\n}", "fn blink(lamp: &mut Light) {\n}"),
        (
            "struct Spot {\n    i32 x,\n    i32 y,\n}",
            "struct Spot {\n    x: i32,\n    y: i32,\n}",
        ),
        (
            "struct Spot {\n    x: i32\n    y: i32\n}",
            "struct Spot {\n    x: i32,\n    y: i32\n}",
        ),
        (
            "struct Spot {\n    x: i32;\n    y: i32;\n}",
            "struct Spot {\n    x: i32,\n    y: i32,\n}",
        ),
        (
            "enum Mode {\n    Slow\n    Fast\n}",
            "enum Mode {\n    Slow,\n    Fast\n}",
        ),
    ];
    let wrong = wrong(&cases, above_the_main, by_the_parser);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The parser reads these as something else, and the compiler finds fault with what they say.
#[test]
fn a_line_that_can_be_read_is_known_by_its_error() {
    let cases = [
        (
            "E0425",
            "cannot find value `wait` in this scope",
            "wait-ms(500);",
            "wait_ms(500);",
        ),
        ("E0425", "cannot find value `Break` in this scope", "Break;", "break;"),
        (
            "E0425",
            "cannot find value `led` in this scope",
            "board..led.on();",
            "board.led.on();",
        ),
        ("E0308", "mismatched types", "if count =! 5 {\n}", "if count != 5 {\n}"),
        (
            "E0308",
            "mismatched types",
            "if count == 1 || 2 {\n}",
            "if count == 1 || count == 2 {\n}",
        ),
        (
            "E0070",
            "invalid left-hand side of assignment",
            "wait_ms = 500;",
            "wait_ms(500);",
        ),
        (
            "E0608",
            "cannot index into a value of type `fn(u32) {wait_ms}`",
            "wait_ms[500];",
            "wait_ms(500);",
        ),
        (
            "",
            "invalid suffix `ms` for number literal",
            "wait_ms(500ms);",
            "wait_ms(500);",
        ),
        (
            "",
            "unknown start of token: \\u{a0}",
            "wait_ms(\u{a0}500);",
            "wait_ms( 500);",
        ),
        ("", "free function without a body", "fn blink();", "blink();"),
    ];
    let with_a_function = |code: &str| format!("{}\nfn blink() {{}}\n", in_the_loop(code));
    let mut wrong = Vec::new();
    for (code, message, before, wanted) in cases {
        let sketch = with_a_function(before);
        let known = Known::of(&sketch);
        let slip = slip(&known, 14, code, message);
        let found = if code.is_empty() {
            found(&slip)
        } else {
            with_a_number(&slip)
        };
        let made = after(&sketch, found);
        if made.as_deref() != Some(with_a_function(wanted).as_str()) {
            let made = made.map(|made| made.lines().nth(13).unwrap_or_default().trim().to_string());
            wrong.push(format!(
                "{before}\n    became {}",
                made.unwrap_or_else(|| "nothing".to_string())
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// What nobody can tell from the line alone gets no line: a wrong one that goes in with one press is
/// worse than none.
#[test]
fn no_line_is_made_up() {
    for code in [
        "if {\n}",
        "let = 5;",
        "count = ;",
        "if count > {\n}",
        "wait_ms(500",
        "& & &;",
    ] {
        let made = by_the_parser(&in_the_loop(code));
        assert_eq!(made, None, "{code}");
    }
}

/// The parser only says that a line can be read. A rule that takes out what somebody meant would
/// pass it, so what is written is counted here.
#[test]
fn no_value_is_lost() {
    for (code, value, times) in [
        ("println!(\"{} {}\", count count);", "count", 2),
        ("lamp.color(count count count);", "count", 3),
        ("let far = [count count];", "count", 2),
    ] {
        let made = by_the_parser(&in_the_loop(code)).expect(code);
        let line = made.lines().nth(13).unwrap_or_default();
        assert_eq!(line.matches(value).count(), times, "{line}");
    }
}

#[test]
fn a_very_long_sketch_is_not_read_over_and_over() {
    let sketch = in_the_loop(&format!("let far := 5;\n{}", "count += 1;\n".repeat(LONGEST / 12)));
    assert_eq!(by_the_parser(&sketch), None);
}
