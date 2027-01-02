//! One color after another: "rgb led red green blue one second each", "cycle the rgb light through red, green and blue".
//!
//! Round 30, 1 January 2027.

use super::*;

pub(super) struct Row {
    /// Each by its place among the colors.
    colors: Vec<usize>,
    each: u32,
}

pub(super) fn row_in(question: &str) -> Option<Row> {
    const AROUND: &str = "rgb led leds light lamp module color colors cycle cycles cycling through change changes changing switch show shows then next and each every between one after another other the board \
        onboard common cathode anode in order loop repeat forever again go goes from to second seconds turn turns blink blinks a with on for of time at";
    if question.len() > 160 || question.contains(['`', '{', '=']) {
        return None;
    }
    let mut words = words_in(question);
    let asks = words.first().is_some_and(|first| is_in(first, "is are will was has my does what which who where why"));
    if asks || has(REFUSED, &words) || has("when while until button strip strips neopixel neopixels ws2812 traffic", &words) {
        return None;
    }
    // A lamp has one color, and "rgb" or the word for a change says that this one has more.
    if !has("rgb cycle cycles cycling colors", &words) || !has(LIGHT, &words) && !has("rgb", &words) {
        return None;
    }
    let times = take_times(&mut words)?;
    if times.count.is_some() || times.after.is_some() || (times.every.is_some() && times.lasts.is_some()) {
        return None;
    }
    let of_a_word = |word: &String| pieces().color.iter().position(|color| is_said(&color.ways, std::slice::from_ref(word)));
    let colors: Vec<usize> = words.iter().filter_map(of_a_word).collect();
    let is_known = words.iter().all(|word| is_in(word, ASK) || is_in(word, AROUND) || of_a_word(word).is_some());
    let each = times.every.or(times.lasts).unwrap_or(1000);
    (is_known && (2..=7).contains(&colors.len()) && each >= 20).then_some(Row { colors, each })
}

pub(super) fn row_made(row: &Row, draft: &mut Draft) -> Made {
    let colors: Vec<_> = row.colors.iter().map(|at| &pieces().color[*at]).collect();
    let names = in_order::listed(&colors.iter().map(|color| color.name.clone()).collect::<Vec<_>>());
    let has_its_own = draft.board.and_then(|board| board.led).is_some_and(|led| led.pixel);
    let pause = wait(row.each);
    let body = if has_its_own {
        draft.say("The light is the one on the board. The numbers are red, green and blue, each from 0 to 255.");
        let list: Vec<String> = colors.iter().map(|color| format!("({}, {}, {})", color.red, color.green, color.blue)).collect();
        format!("for (red, green, blue) in [{}] {{\n    board.led.color(red, green, blue);\n    {pause}\n}}", list.join(", "))
    } else {
        draft.take("let mut red = board.pwm({1});\nlet mut green = board.pwm({2});\nlet mut blue = board.pwm({3});", "RGB LED", "LED", false);
        draft.say("The numbers say how much of red, green and blue, each from 0 to 100. Is its longest leg the plus, turn them round: 0 is full light then.");
        let share = |part: u8| (u32::from(part) * 100 + 127) / 255;
        let list: Vec<String> = colors.iter().map(|color| format!("[{}, {}, {}]", share(color.red), share(color.green), share(color.blue))).collect();
        format!("for [r, g, b] in [{}] {{\n    red.percent(r);\n    green.percent(g);\n    blue.percent(b);\n    {pause}\n}}", list.join(", "))
    };
    let mut code = draft.setup.clone();
    code.push(format!("loop {{\n{}}}", moved_in(&body, 1)));
    Made { title: format!("The light in {names}, {} each", as_said(row.each)), voice: "wish-time", code: code.join("\n"), lesson: "pwm" }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let row = Row { colors: vec![0, 1, 2], each: 1000 };
    let on_the_board = boards::find("rp2040-zero").map(|board| row_made(&row, &mut Draft::on(Some(*board))).code);
    [("a row of colors", Some(row_made(&row, &mut Draft::on(on)).code)), ("a row of colors on the board", on_the_board)].into_iter().filter_map(|(name, code)| Some((name.to_string(), code?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_color_comes_after_another() {
        for (question, title) in [
            ("rgb led red green blue one second each", "The light in red, green and blue, 1 second each"),
            ("cycle the rgb light through red, green and blue", "The light in red, green and blue, 1 second each"),
            ("change the rgb led from red to blue every 2 seconds", "The light in red and blue, 2 seconds each"),
        ] {
            let row = row_in(question).unwrap_or_else(|| panic!("{question}: nothing"));
            let made = row_made(&row, &mut Draft::default());
            assert_eq!(made.title, title, "{question}");
            assert!(made.code.contains("[100, 0, 0]"), "{}", made.code);
        }
        for question in ["turn the light red", "red, green and blue", "what colors has an rgb led", "traffic light with red yellow green led", "turn on the red led"] {
            assert!(row_in(question).is_none(), "{question}");
        }
    }
}
