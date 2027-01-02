//! What stands on a display, in detail: "show welcome in the center", "hello on the first line and world on the second", "count down from
//! 10", "draw a circle with radius 20", "invert it", "show ON when the button is pressed and OFF when it is released".
//!
//! Round 30, 1 January 2027. Of 41 such requests she had a fitting program for 12. Most people write no quotes round the text that they
//! want to see, so here it is looked for: what one writes on a sign, what stands in capital letters, and what stands behind "the word".

use super::*;
use std::ops::Range;

const SAYS: &str = "show shows showing display displays displaying print prints printing write writes writing put puts say says saying type";
const NAMED: &str = "text texts word words message messages letters sentence title phrase string greeting";
/// What people write on a sign or a display: a greeting, a state, a warning.
const SIGNS: &str = "hello hi hey welcome bye goodbye good morning afternoon evening night day yes no ok okay on off open opened closed stop go ready start started starting loading wait waiting \
    warning danger alert error full empty occupied vacant available free taken busy love you happy birthday new year merry christmas thank thanks please done test testing liyab rust world fire smoke intruder \
    motion movement detected found too hot cold dry wet near far safe unsafe locked unlocked lock unlock pressed released home sir everyone friend friends class team enter exit out low high normal door car object \
    person people someone somebody alarm gas leak rain parking slot sorry congratulations game over win lose score hot is i m am";
const POSITIONS: &str = "top bottom first second third fourth last center centre centered middle upper lower line lines row rows at of in the one two position centering horizontally vertically";
const RUNS: &str = "scroll scrolls scrolling run runs running moving marquee slide slides sliding across move moves";

/// Where on the display a text stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spot {
    Row(u8),
    Last,
    Middle,
}

/// A figure that is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Shape {
    Circle(u32),
    Ball(u32),
    Line,
    Rectangle,
    Square,
    Triangle,
    Smiley,
    SadFace,
    Heart,
    Star,
    Arrow,
    Logo,
    Bounces,
    /// A box round a text.
    Framed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    Stays,
    Blinks,
    Runs,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Screen {
    Texts { texts: Vec<(String, Option<Spot>)>, is_large: bool, how: How },
    Counts { from: u32, to: Option<u32>, every: u32 },
    CountsDown { from: u32, every: u32 },
    Stopwatch,
    Number(u32),
    Cleared,
    Off { after: Option<u32> },
    Inverted,
    Bright(u32),
    Backlight(bool),
    Drawn(Shape),
    /// "Show ON when the button is pressed and OFF when it is released."
    Held { pressed: String, released: String },
    /// A reading as a bar, by its place among the readings. Without one it fills up by itself.
    Bar(Option<usize>),
    /// "Dice on the OLED when i press the button."
    Rolls { low: u32, high: u32 },
}

fn place_named(name: &str) -> Option<usize> {
    pieces().place.iter().position(|place| place.name == name)
}

/// The display that some words name.
pub(super) fn place_in(words: &[String]) -> Option<usize> {
    if has("lcd lcd1602 1602 16x2 2004 20x4", words) {
        return place_named("on the LCD");
    }
    let is_another = has("tft epaper eink serial computer pc laptop phone console terminal segment 7segment digit digits tm1637 matrix max7219 window ide", words);
    let is_the_display = || words.windows(2).any(|pair| is_in(&pair[0], "the my a an small this") && is_in(&pair[1], "screen display"));
    (has("oled ssd1306", words) || (!is_another && is_the_display())).then(|| place_named("on the OLED")).flatten()
}

fn digits_in(words: &[String]) -> Option<usize> {
    let is_so = has("tm1637 7segment segment", words) || words.windows(2).any(|pair| is_in(&pair[0], "4 four") && is_in(&pair[1], "digit digits"));
    is_so.then(|| place_named("on the four digits")).flatten()
}

fn bare(word: &str) -> String {
    word.trim_matches(|sign: char| !sign.is_ascii_alphanumeric()).to_ascii_lowercase()
}

/// The words of a sentence, each with its place in it.
fn tokens(said: &str) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut from = None;
    for (at, sign) in said.char_indices().chain([(said.len(), ' ')]) {
        if !sign.is_whitespace() {
            from = from.or(Some(at));
        } else if let Some(start) = from.take() {
            found.push((start, &said[start..at]));
        }
    }
    found
}

/// A text that stands in a wish without quotes, and its place in it. Nothing, where it may as well be something that is measured.
fn unquoted_in(said: &str) -> Option<(Range<usize>, String)> {
    const LEADS: &str = "the a an my me us out just only i want wants to please that can you could make let";
    const ENDS: &str = "on in at to for when if while as until whenever once every using with and or from then onto into inside";
    const PARTS: &str = "oled lcd led leds dht dht11 dht22 ir pir wifi ntp gps rtc adc ldr i2c spi uart rfid usb esp32 esp c3 s3 ip mq2 mq pwm gpio ds3231 hc sr04 hcsr04 hc-sr04 bme280 mpu6050 tm1637 sensor temperature humidity distance";
    let words = tokens(said);
    let plain: Vec<String> = words.iter().map(|(_, word)| bare(word)).collect();
    let is_shouted = |at: usize| words[at].1.len() >= 2 && words[at].1.chars().any(|sign| sign.is_ascii_uppercase()) && !words[at].1.chars().any(|sign| sign.is_ascii_lowercase());
    let is_a_display = |at: usize| is_in(&plain[at], "oled lcd ssd1306 screen") || (plain[at] == "display" && at > 0 && is_in(&plain[at - 1], "the my a an this oled lcd ssd1306 small"));
    let verb = (0..plain.len()).find(|at| is_in(&plain[*at], SAYS) && !is_a_display(*at) && !is_shouted(*at));
    let mut from = verb.map_or(0, |at| at + 1);
    while plain.get(from).is_some_and(|word| is_in(word, LEADS)) && !is_shouted(from) {
        from += 1;
    }
    // "My name", "my name Juan", "my name is Juan".
    if plain.get(from).is_some_and(|word| word == "name") {
        let behind = from + 1 + usize::from(plain.get(from + 1).is_some_and(|word| word == "is"));
        let given = (behind..plain.len()).take_while(|at| (!is_in(&plain[*at], ENDS) || is_shouted(*at)) && !is_a_display(*at)).last();
        return Some(match given {
            Some(last) => {
                let (start, end) = (words[behind].0, words[last].0 + words[last].1.len());
                (words[from].0..end, capital(said[start..end].trim_end_matches([',', '.', '?'])))
            }
            None => (words[from].0..words[from].0 + words[from].1.len(), "Your name".to_string()),
        });
    }
    let mut is_named = false;
    if plain.get(from).is_some_and(|word| is_in(word, NAMED)) && from + 1 < plain.len() {
        from += 1;
        is_named = true;
    }
    // "Hello" ends where it says what it does: "make hello flash".
    let ends = |word: &str| is_in(word, ENDS) || is_in(word, BLINK) || is_in(word, "scroll scrolls run runs appear appears stay stays stand stands");
    let mut end = (from..plain.len()).find(|at| (ends(&plain[*at]) && !is_shouted(*at)) || is_a_display(*at)).unwrap_or(plain.len());
    // "A welcome message".
    if end > from + 1 && is_in(&plain[end - 1], NAMED) {
        end -= 1;
    }
    if end <= from || end - from > 5 || (from..end).any(|at| plain[at].is_empty()) {
        return None;
    }
    // Round 30: "Button push turning on an OLED": what ends with a word for switching is no text.
    if is_in(&plain[end - 1], "turn turns turning turned switch switches switching toggle toggles toggling power powers powering") {
        return None;
    }
    let is_a_sign = (from..end).all(|at| is_in(&plain[at], SIGNS));
    let has_capitals = (from..end).any(|at| is_shouted(at) || (at > 0 && words[at].1.starts_with(|sign: char| sign.is_ascii_uppercase())));
    let names_a_part = (from..end).any(|at| is_in(&plain[at], PARTS));
    if !(is_a_sign || ((is_named || has_capitals) && !names_a_part)) {
        return None;
    }
    let (start, stop) = (words[from].0, words[end - 1].0 + words[end - 1].1.len());
    let text = said[start..stop].trim_end_matches([',', '.', ':', ';']);
    let is_plain = text.len() <= 40 && text.chars().all(|sign| sign.is_ascii_alphanumeric() || " .,:!?-+'".contains(sign));
    is_plain.then(|| (start..start + text.len(), capital(text)))
}

/// The text that a wish wants to see, with quotes round it or without.
pub(super) fn text_of(said: &str) -> Option<String> {
    text_in(said).or_else(|| unquoted_in(said).map(|(_, text)| text))
}

/// The same wish with quotes round its text, so that the rest of it is read as it is everywhere.
pub(super) fn with_quotes(question: &str) -> Option<String> {
    if quoted_in(question).is_some() || place_in(&words_in(question)).is_none() {
        return None;
    }
    let (at, text) = unquoted_in(question)?;
    Some(format!("{}\"{text}\"{}", &question[..at.start], &question[at.end..]))
}

fn spot_in(words: &[String]) -> Option<Spot> {
    let numbered = words.windows(2).find_map(|pair| {
        let row = number(&pair[1]).filter(|row| (1.0..=8.0).contains(row) && is_in(&pair[0], "line row"))?;
        Some(Spot::Row(row as u8 - 1))
    });
    let counted = |word: &str| words.windows(2).any(|pair| pair[0] == word && is_in(&pair[1], "line row"));
    numbered.or(if counted("second") {
        Some(Spot::Row(1))
    } else if counted("third") {
        Some(Spot::Row(2))
    } else if counted("fourth") {
        Some(Spot::Row(3))
    } else if has("center centre centered centering middle", words) {
        Some(Spot::Middle)
    } else if has("bottom last lower", words) {
        Some(Spot::Last)
    } else if has("top upper", words) || counted("first") {
        Some(Spot::Row(0))
    } else {
        None
    })
}

/// The texts of a wish, each with its place: "hello at the top and bye at the bottom". Nothing, where a word is left that says more.
fn texts_in(question: &str, place: &Place) -> Option<Vec<(String, Option<Spot>)>> {
    const AROUND: &str = "hello world name letters text word message number in on of and code it is saying says";
    let read = |piece: &str| {
        let quoted = if text_in(piece).is_some() {
            piece.to_string()
        } else {
            let (at, text) = unquoted_in(piece)?;
            format!("{}\"{text}\"{}", &piece[..at.start], &piece[at.end..])
        };
        let text = text_in(&quoted)?;
        let words = words_in(&quoted);
        let is_known = |word: &String| {
            [ASK, SAYS, NAMED, POSITIONS, LARGE, BLINK, RUNS, AROUND].iter().any(|list| is_in(word, list)) || belongs(word, &place.ways, &place.beside) || number(word).is_some()
        };
        words.iter().all(is_known).then(|| (text, spot_in(&words)))
    };
    let small = question.to_ascii_lowercase();
    let halves = small.match_indices(" and ").map(|(at, joint)| (&question[..at], &question[at + joint.len()..])).chain(small.match_indices(", ").map(|(at, joint)| (&question[..at], &question[at + joint.len()..])));
    for (one, other) in halves {
        if let (Some(first), Some(second)) = (read(one), read(other)) {
            if first.1.is_some() && second.1.is_some() && first.1 != second.1 {
                return Some(vec![first, second]);
            }
        }
    }
    read(question).map(|one| vec![one])
}

fn shape_in(words: &[String]) -> Option<Shape> {
    const AROUND: &str = "draw draws drawing draws shape shapes picture pictures image images photo bitmap logo icon emoji face smiley smileys happy sad smile smiling heart star arrow circle ball disc line rectangle box square \
        frame border triangle animation animated animate bouncing bounce bounces moving radius size filled empty around my school company project own of from with at in the center middle png bmp jpg convert \
        show shows display displays put puts print simple small big large text and diagonal horizontal vertical on black white monochrome 16x16 32x32 64x64 dots pixels wide high";
    let says = |list: &str| has(list, words);
    let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).collect();
    let is_drawn = says("draw draws drawing");
    let radius = || match numbers.as_slice() {
        [radius] if (1.0..=64.0).contains(radius) && radius.fract() == 0.0 => Some(*radius as u32),
        [] => Some(20),
        _ => None,
    };
    let place = place_named("on the OLED").map(|at| &pieces().place[at])?;
    if !words.iter().all(|word| is_in(word, ASK) || is_in(word, AROUND) || number(word).is_some() || belongs(word, &place.ways, &place.beside)) {
        return None;
    }
    Some(if says("bouncing bounce bounces animation animated animate") || (says("ball") && says("moving")) {
        Shape::Bounces
    } else if says("sad") {
        Shape::SadFace
    } else if says("smiley smileys emoji smile smiling") || (says("happy") && says("face")) {
        Shape::Smiley
    } else if says("heart") {
        Shape::Heart
    } else if says("star") {
        Shape::Star
    } else if says("arrow") {
        Shape::Arrow
    } else if says("circle") {
        if says("filled") { Shape::Ball(radius()?) } else { Shape::Circle(radius()?) }
    } else if says("ball disc") {
        Shape::Ball(radius()?)
    } else if says("triangle") {
        Shape::Triangle
    } else if (says("box frame border rectangle") && says("text around")) && (is_drawn || says("put")) {
        Shape::Framed
    } else if says("rectangle") || (is_drawn && says("box frame border")) {
        Shape::Rectangle
    } else if is_drawn && says("square") {
        Shape::Square
    } else if is_drawn && says("line") {
        Shape::Line
    } else if says("logo bitmap image images picture pictures photo icon") && !says("text") {
        Shape::Logo
    } else {
        return None;
    })
}

pub(super) fn screen_in(question: &str) -> Option<(usize, Screen)> {
    const FAULTS: &str = "why not dont doesnt wont cant cannot isnt arent didnt error errors wrong problem problems stuck broken fails fail failed nothing still garbled flicker flickers flickering never without difference versus vs or";
    if question.len() > 180 || question.contains(['`', '{', '=']) {
        return None;
    }
    let all = words_in(question);
    let asks = all.first().is_some_and(|first| is_in(first, "is are will was has my does what which who where whats"));
    // "How bright is the oled" asks for a number, and "how do i make it less bright" for a program.
    let asks_more = all.first().is_some_and(|first| first == "how") && (all.get(1).is_some_and(|second| is_in(second, "is are much many long far fast often big does come will")) || all.get(2).is_some_and(|third| is_in(third, "is are")));
    if all.is_empty() || all.len() > 30 || asks || asks_more || has(FAULTS, &all) {
        return None;
    }
    let is_four_digits = digits_in(&all).is_some();
    let at = digits_in(&all).or_else(|| place_in(&all))?;
    let place = &pieces().place[at];
    let is_an_lcd = place.name == "on the LCD";
    let is_an_oled = place.name == "on the OLED";
    let found = |screen: Screen| Some((at, screen));
    let knows = |words: &[String], lists: &[&str]| words.iter().all(|word| number(word).is_some() || word == "on" || is_in(word, ASK) || belongs(word, &place.ways, &place.beside) || lists.iter().any(|list| is_in(word, list)));
    let presses = has("button buttons press presses pressed", &all);
    if has("dice die", &all) || (has("random randomly", &all) && presses) {
        const ROLLS: &str = "dice die digital random randomly number numbers roll rolls press presses pressed button when i each every time between from to and digit digits segment show shows display appear appears";
        let numbers: Vec<u32> = all.windows(2).filter(|pair| !is_in(&pair[1], "digit digits segment")).map(|pair| &pair[0]).chain(all.last()).filter_map(|word| number(word)).map(|value| value as u32).collect();
        let (low, high) = match numbers.as_slice() {
            [] if has("dice die", &all) => (1, 6),
            [] => (1, 100),
            [low, high] if low < high && *high <= 9999 => (*low, *high),
            _ => return None,
        };
        return if knows(&all, &[ROLLS]) { found(Screen::Rolls { low, high }) } else { None };
    }
    if has("when while released release", &all) {
        let (pressed, released) = held_in(question).filter(|_| !is_four_digits)?;
        return found(Screen::Held { pressed, released });
    }
    if has("until startup", &all) {
        return None;
    }
    // "Clear the screen", "make the text on the screen bigger": that may be this window. With its name it is the part.
    let is_named = is_four_digits || has("oled ssd1306 lcd lcd1602 1602 16x2 2004 20x4", &all);
    const CLEARS: &str = "clear clears cleared clearing erase erases erased wipe wipes clean";
    if has(CLEARS, &all) && is_named && !is_four_digits {
        const AROUND: &str = "before after writing write new again old text texts letters content contents everything all what is on from it printing print next show showing then each every time loop update updating first \
            numbers number value values and line whole another";
        return if knows(&all, &[CLEARS, AROUND]) { found(Screen::Cleared) } else { None };
    }
    let mut words = all.clone();
    let times = take_times(&mut words)?;
    let is_off = has("off sleep", &words);
    if is_an_lcd && has("backlight light lights", &words) && (is_off || has("on", &words)) {
        let is_known = times == Times::default() && knows(&words, &["backlight light lights back turn turns switch go goes off on make"]);
        return is_known.then_some((at, Screen::Backlight(!is_off)));
    }
    if is_an_oled && is_named && is_off && text_of(question).is_none() {
        let is_known = times.every.is_none() && times.count.is_none() && knows(&words, &["turn turns switch power off go goes sleep put down shut save battery burn"]);
        return is_known.then_some((at, Screen::Off { after: times.after.or(times.lasts) }));
    }
    if is_an_oled && (has("invert inverts inverted inverse reverse negative", &words) || (has("black", &words) && has("white", &words) && !has("draw image logo bitmap picture", &words))) {
        let is_known = times == Times::default() && knows(&words, &["invert inverts inverted inverse reverse negative color colors black white on background letters text switch turn of"]);
        return is_known.then_some((at, Screen::Inverted));
    }
    const LIGHT_OF_IT: &str = "brightness contrast dim dims dimmer dimmed bright brighter darker";
    if is_an_oled && is_named && has(LIGHT_OF_IT, &words) {
        let numbers: Vec<f64> = words.iter().filter_map(|word| number(word)).collect();
        let percent = match numbers.as_slice() {
            [] if has("brighter full maximum max", &words) => 100,
            [] => 20,
            [percent] if (0.0..=100.0).contains(percent) => *percent as u32,
            _ => return None,
        };
        let is_known = times == Times::default() && knows(&words, &[LIGHT_OF_IT, "less more lower low reduce change adjust control percent level of full maximum max to at increase decrease the"]);
        return is_known.then_some((at, Screen::Bright(percent)));
    }
    if has("bar bars gauge", &words) && !is_four_digits && times == Times::default() {
        const AROUND: &str = "bar bars gauge graph as in form horizontal progress loading percent percentage show shows display draw how is are of value level values smooth on the with moving filling fills";
        // "How full the tank is as a bar": what is left names what is read.
        let left: Vec<&str> = words.iter().filter(|word| !is_in(word, ASK) && !is_in(word, AROUND) && !belongs(word, &place.ways, &place.beside)).map(String::as_str).collect();
        if left.is_empty() {
            let fills = has("progress loading", &words);
            let knob = pieces().reading.iter().position(|reading| reading.name == "the knob").filter(|_| !fills);
            return found(Screen::Bar(knob));
        }
        let reading = reading_in(&format!("show the {} on the oled", left.join(" ")))?.reading;
        let at_it = pieces().reading.iter().position(|one| std::ptr::eq(one, reading)).filter(|_| percent_of(reading).is_some())?;
        return found(Screen::Bar(Some(at_it)));
    }
    if has("stopwatch", &words) || (has("timer", &words) && presses) {
        let is_known = times == Times::default() && !is_four_digits && knows(&words, &["stopwatch timer button buttons press presses pressed start stop starts stops by and that show shows i again reset"]);
        return is_known.then_some((at, Screen::Stopwatch));
    }
    if is_an_oled && times == Times::default() {
        if let Some(shape) = shape_in(&words) {
            return found(Screen::Drawn(shape));
        }
    }
    // "4 digit display" counts nothing, and neither does "by one".
    let mut numbers: Vec<u32> = Vec::new();
    for (place, word) in words.iter().enumerate() {
        let Some(value) = number(word) else { continue };
        let is_beside = words.get(place + 1).is_some_and(|next| is_in(next, "digit digits segment")) || place.checked_sub(1).is_some_and(|before| words[before] == "by");
        if !is_beside {
            if value.fract() != 0.0 || !(0.0..=9999.0).contains(&value) {
                return None;
            }
            numbers.push(value as u32);
        }
    }
    const COUNTS: &str = "count counts counting counter countdown timer increase increases increasing increments goes";
    if has(COUNTS, &words) && !presses && times.count.is_none() && times.after.is_none() {
        const AROUND: &str = "up down from to by one start starts starting at zero begin beginning that it on each number numbers seconds second and show shows display print from with digit digits segment then stop stops";
        let is_known = knows(&words, &[COUNTS, AROUND]);
        let is_down = has("countdown", &words) || has("down", &words);
        let every = times.every.unwrap_or(1000);
        let from = numbers.first().copied().or(times.lasts.map(|length| length / 1000));
        if !is_known || numbers.len() > 2 || !(50..=3_600_000).contains(&every) {
            return None;
        }
        if is_down {
            let is_so = numbers.len() < 2 || numbers[1] == 0;
            return is_so.then_some((at, Screen::CountsDown { from: from.filter(|from| *from > 0).unwrap_or(10), every }));
        }
        let (from, to) = match numbers.as_slice() {
            [] => (0, times.lasts.map(|length| length / 1000)),
            [to] if has("to", &words) && !has("from", &words) => (0, Some(*to)),
            [from] => (*from, None),
            [from, to] if from < to => (*from, Some(*to)),
            _ => return None,
        };
        // What `reading_in` knows has its program already.
        return if to.is_none() && reading_in(question).is_some() { None } else { found(Screen::Counts { from, to, every }) };
    }
    if is_four_digits {
        let is_known = times == Times::default() && has(SAYS, &words) && knows(&words, &[SAYS, "number value figure digit digits segment the on"]);
        return match numbers.as_slice() {
            [value] if is_known => found(Screen::Number(*value)),
            _ => None,
        };
    }
    if times.every.is_some() || times.after.is_some() || times.count.is_some() || times.lasts.is_some() {
        return None;
    }
    let is_large = has(LARGE, &words) && is_an_oled;
    let how = if has("scroll scrolls scrolling running moving marquee slide slides sliding", &words) || (has("across", &words) && has(RUNS, &words)) {
        How::Runs
    } else if has(BLINK, &words) {
        How::Blinks
    } else {
        How::Stays
    };
    if let Some(texts) = texts_in(question, place) {
        // One that runs or blinks stands alone.
        let is_one = texts.len() == 1 || how == How::Stays;
        return is_one.then_some((at, Screen::Texts { texts, is_large, how }));
    }
    // "How to center text", "blink text", "two lines of text": nobody says which, and any will do to begin with.
    let is_any_text = has("text texts word words letters message title", &words) && knows(&words, &[SAYS, NAMED, POSITIONS, LARGE, BLINK, RUNS, "align and two 2 of in"]);
    let spot = spot_in(&words);
    let has_two_lines = words.windows(2).any(|pair| is_in(&pair[0], "two 2 multiple several") && is_in(&pair[1], "lines rows"));
    if !is_named || !is_any_text || (how == How::Stays && !is_large && spot.is_none() && !has_two_lines) {
        return None;
    }
    let texts = if has_two_lines {
        vec![("First line".to_string(), Some(Spot::Row(0))), ("Second line".to_string(), Some(Spot::Row(1)))]
    } else {
        vec![("Hello".to_string(), spot)]
    };
    found(Screen::Texts { texts, is_large, how })
}

/// How full the bar of a reading is, from 0 to 100, in the names that its lines make.
fn percent_of(reading: &Reading) -> Option<&'static str> {
    Some(match reading.name.as_str() {
        "the knob" | "the light in percent" => "percent as i32",
        "the soil moisture" => "percent",
        "the light" => "bright as i32 / 10",
        "the water level" => "level as i32 / 10",
        "the sensor" => "reading as i32 / 10",
        "the humidity" => "climate.humidity.whole()",
        "the temperature" if reading.part == "DHT22" => "climate.temperature.whole() * 2",
        "the battery" => "scale(battery as i32, (3000, 4200), (0, 100))",
        _ => return None,
    })
}

/// "ON when the button is pressed and OFF when it is released": one text for each.
fn held_in(question: &str) -> Option<(String, String)> {
    let small = question.to_ascii_lowercase();
    const LETS_GO: [&str; 7] = ["released", "release", "not pressed", "let go", "otherwise", "else", "not"];
    [" and ", ", ", " otherwise ", " else "].iter().flat_map(|joint| small.match_indices(joint)).find_map(|(at, joint)| {
        let (first, second) = (&question[..at], &question[at + joint.len()..]);
        let presses = ["pressed", "press ", "pushed", "hold", "held", "down"].iter().any(|word| small[..at].contains(word)) && small[..at].contains("button");
        let lets_go = joint.contains("else") || joint.contains("otherwise") || LETS_GO.iter().any(|word| small[at + joint.len()..].contains(word));
        (presses && lets_go).then(|| Some((text_of(first)?, text_of(second)?))).flatten()
    })
}

/// The column and the row where a text begins.
fn corner_of(text: &str, spot: Option<Spot>, is_large: bool, is_an_lcd: bool) -> (usize, usize) {
    let (wide, high): (usize, usize) = if is_an_lcd { (16, 2) } else { (21, 8) };
    let (each, tall) = if is_large { (2, 2) } else { (1, 1) };
    let middle = wide.saturating_sub(text.len() * each) / 2;
    match spot {
        None => (0, 0),
        Some(Spot::Row(row)) => (0, (usize::from(row) * tall).min(high - tall)),
        Some(Spot::Last) => (0, high - tall),
        Some(Spot::Middle) => (middle, if is_an_lcd { 0 } else { 3 }),
    }
}

fn figure_of(shape: Shape) -> (&'static str, String, &'static str) {
    const ITS_ROUND: &str = "its middle, and its radius";
    match shape {
        Shape::Circle(radius) => ("A circle", format!("picture.circle(64, 32, {radius});  // {ITS_ROUND}"), ""),
        Shape::Ball(radius) => ("A filled circle", format!("picture.disc(64, 32, {radius});  // {ITS_ROUND}"), ""),
        Shape::Line => ("A line", "picture.line(0, 0, 127, 63);  // from one dot to another".into(), ""),
        Shape::Rectangle => ("A rectangle", "picture.rectangle(20, 12, 88, 40);  // its upper left corner, its width and its height".into(), "For one that is filled take block in the place of rectangle."),
        Shape::Square => ("A square", "picture.rectangle(44, 12, 40, 40);  // its upper left corner, its width and its height".into(), "For one that is filled take block in the place of rectangle."),
        Shape::Triangle => ("A triangle", "picture.line(64, 8, 24, 56);\npicture.line(24, 56, 104, 56);\npicture.line(104, 56, 64, 8);".into(), ""),
        Shape::Smiley => (
            "A smiley",
            "picture.circle(64, 32, 28);  // the face: its middle, and its radius\npicture.disc(54, 24, 3);  // two eyes\npicture.disc(74, 24, 3);\nfor x in -14..=14 {\n    picture.dot(64 + x, 46 - x * x / 20);  // and a mouth that bends up\n}".into(),
            "",
        ),
        Shape::SadFace => (
            "A sad face",
            "picture.circle(64, 32, 28);  // the face: its middle, and its radius\npicture.disc(54, 24, 3);  // two eyes\npicture.disc(74, 24, 3);\nfor x in -14..=14 {\n    picture.dot(64 + x, 38 + x * x / 20);  // and a mouth that bends down\n}".into(),
            "",
        ),
        Shape::Heart => (
            "A heart",
            "picture.disc(53, 22, 11);\npicture.disc(75, 22, 11);\nfor row in 0..22 {\n    picture.line(43 + row, 27 + row, 85 - row, 27 + row);  // narrower with each row, down to its point\n}".into(),
            "",
        ),
        Shape::Star => (
            "A star",
            "const POINTS: [(i32, i32); 5] = [(64, 4), (81, 56), (37, 24), (91, 24), (47, 56)];\nfor at in 0..5 {\n    let ((x, y), (to_x, to_y)) = (POINTS[at], POINTS[(at + 1) % 5]);\n    picture.line(x, y, to_x, to_y);\n}".into(),
            "",
        ),
        Shape::Arrow => ("An arrow", "picture.block(24, 28, 56, 8);\nfor row in 0..20 {\n    picture.line(80 + row, 12 + row, 80 + row, 52 - row);  // shorter and shorter, up to its point\n}".into(), ""),
        Shape::Logo => (
            "A logo",
            "picture.bitmap(56, 24, 16, &LOGO);  // its upper left corner, its width, and its bytes".into(),
            "A small face stands here as an example. For your own logo open the web page image2cpp, choose a picture in black and white of up to 128 by 64 dots, let it write horizontal bytes, and put those and the width in their places.",
        ),
        Shape::Framed => ("A box round a text", "picture.text(40, 28, \"Hello\");  // the corner of its first letter\npicture.rectangle(34, 22, 41, 19);  // the corner of the box, its width and its height".into(), "A letter takes 6 dots to the side and 8 down, so the box for another text is 6 dots wider for each letter."),
        Shape::Bounces => ("A ball that bounces", String::new(), ""),
    }
}

const LOGO: &str = "// 16 dots wide and 16 high: one bit for each dot, row by row.\nconst LOGO: [u8; 32] = [\n    0x07, 0xE0, 0x18, 0x18, 0x20, 0x04, 0x40, 0x02, 0x4C, 0x32, 0x8C, 0x31, 0x80, 0x01, 0x80, 0x01,\n    0x80, 0x01, 0x88, 0x11, 0x84, 0x21, 0x43, 0xC2, 0x40, 0x02, 0x20, 0x04, 0x18, 0x18, 0x07, 0xE0,\n];";
const BOUNCES: &str = "picture.clear();\npicture.rectangle(0, 0, 128, 64);\npicture.disc(x, y, 5);\nscreen.show(&picture);\nx += right;\ny += down;\nif !(8..120).contains(&x) {\n    right = -right;  // it has met a wall: back the other way\n}\nif !(8..56).contains(&y) {\n    down = -down;\n}\nwait_ms(20);";

pub(super) fn screen_made(at: usize, screen: &Screen, draft: &mut Draft) -> Made {
    let place = &pieces().place[at];
    let is_an_lcd = place.name == "on the LCD";
    let is_four_digits = place.name == "on the four digits";
    let there = place.name.as_str();
    let (wide, rows): (usize, usize) = if is_an_lcd { (16, 2) } else { (21, 8) };
    draft.wants_a_bus = place.bus;
    let needs_write = matches!(screen, Screen::Counts { .. } | Screen::CountsDown { .. } | Screen::Stopwatch) && is_an_lcd;
    if needs_write {
        draft.setup.push("use core::fmt::Write;  // for write!, which puts a number into the text".into());
    }
    if matches!(screen, Screen::Drawn(Shape::Logo)) {
        draft.setup.push(LOGO.into());
    }
    draft.take(&place.setup, &place.part, &place.short, place.bus);
    draft.say(&place.told);
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    let as_a_number = |value: &str| {
        if is_four_digits {
            format!("digits.show_number({value});")
        } else if is_an_lcd {
            format!("screen.go_to(0, 0);\nlet _ = write!(screen, \"{{}}   \", {value});  // the blanks wipe what is left of a longer number")
        } else {
            format!("screen.go_to(0, 2);\nscreen.print_big(format_args!(\"{{}}  \", {value}));  // the blanks wipe what is left of a longer number")
        }
    };
    let every_time = |every: u32| format!(", every {}", as_said(every)).replace("every 1 ", "every ");
    let (title, voice, code) = match screen {
        Screen::Texts { texts, is_large, how } => {
            let print = |text: &str| if *is_large { format!("screen.print_big(\"{text}\");") } else { format!("screen.print(\"{text}\");") };
            let size = if *is_large { " in large letters" } else { "" };
            let corner = |text: &str, spot: Option<Spot>| corner_of(text, spot, *is_large, is_an_lcd);
            let (text, spot) = &texts[0];
            match how {
                How::Stays => {
                    if texts.iter().any(|(_, spot)| spot.is_some()) {
                        draft.say(&format!("go_to takes the column, from 0 to {}, and the row, from 0 to {}.", wide - 1, rows - 1));
                    }
                    let lines: Vec<String> = texts.iter().map(|(text, spot)| {
                        let (column, row) = corner(text, *spot);
                        format!("screen.go_to({column}, {row});\n{}", print(text))
                    }).collect();
                    let title = match (texts.len(), spot) {
                        (1, Some(Spot::Middle)) => format!("A text in the middle{size} {there}"),
                        (1, _) => format!("A text{size} {there}"),
                        _ => format!("Two texts{size} {there}"),
                    };
                    (title, "wish-set", lines.join("\n"))
                }
                How::Blinks => {
                    let (column, row) = corner(text, *spot);
                    let body = format!("screen.go_to({column}, {row});\n{}\nwait_ms(500);\nscreen.clear();\nwait_ms(500);", print(text));
                    (format!("A text{size} that blinks {there}"), "wish-time", looped(&body))
                }
                How::Runs => {
                    let blanks = " ".repeat(wide);
                    let row = corner(text, *spot).1;
                    draft.say("A shorter wait makes it run faster.");
                    let body = format!("for at in 0..=message.len() - {wide} {{\n    screen.go_to(0, {row});\n    screen.print(&message[at..at + {wide}]);  // as much of it as fits on a line\n    wait_ms(120);\n}}");
                    (format!("A text that runs {}", there.replacen("on ", "over ", 1)), "wish-time", format!("let message = \"{blanks}{text}{blanks}\";\n{}", looped(&body)))
                }
            }
        }
        Screen::Counts { from, to, every } => {
            let show = as_a_number("count");
            match to {
                Some(to) => {
                    let code = format!("for count in {from}..={to} {{\n{}}}", moved_in(&joined(&[show, wait(*every)]), 1));
                    (format!("It counts from {from} to {to} {there}{}", every_time(*every)), "wish-time", code)
                }
                None => {
                    let body = joined(&[show, "count += 1;".into(), wait(*every)]);
                    (format!("It counts up {there}{}", every_time(*every)), "wish-time", format!("let mut count = {from};\n{}", looped(&body)))
                }
            }
        }
        Screen::CountsDown { from, every } => {
            let show = as_a_number("left");
            let end = if is_four_digits { String::new() } else { "screen.clear();\nscreen.print(\"Time is up\");".to_string() };
            let code = format!("for left in (0..={from}).rev() {{\n{}}}", moved_in(&joined(&[show, wait(*every)]), 1));
            (format!("It counts down from {from} {there}{}", every_time(*every)), "wish-time", joined(&[code, end]))
        }
        Screen::Stopwatch => {
            draft.say("The button is the one on the board. One press starts it, the next one stops it, and a third one begins at zero again.");
            let show = if is_an_lcd {
                "screen.go_to(0, 0);\nlet _ = write!(screen, \"{}.{} s   \", shown / 10, shown % 10);"
            } else {
                "screen.go_to(0, 2);\nscreen.print_big(format_args!(\"{}.{} s  \", shown / 10, shown % 10));"
            };
            let body = format!("if board.button.was_pressed() {{\n    is_running = !is_running;\n    if is_running {{\n        began = milsec();\n    }}\n}}\nif is_running {{\n    shown = (milsec() - began) / 100;\n}}\n{show}\nwait_ms(20);");
            (format!("A stopwatch {there}"), "wish-moment", format!("let mut is_running = false;\nlet mut began = milsec();\nlet mut shown = 0;  // tenths of a second\n{}", looped(&body)))
        }
        Screen::Number(value) => (format!("The number {value} {there}"), "wish-set", format!("digits.show_number({value});")),
        Screen::Rolls { low, high } => {
            draft.say("The button is the one on the board.");
            // The four digits take numbers below zero as well, and random gives none.
            let kind = if is_four_digits { " as i32" } else { "" };
            let body = format!("if board.button.was_pressed() {{\n    let number = {low} + random({}){kind};  // from {low} to {high}\n{}}}\nwait_ms(10);", high - low + 1, moved_in(&as_a_number("number"), 1));
            (format!("Each press shows a number from {low} to {high} {there}"), "wish-moment", looped(&body))
        }
        Screen::Bar(reading) => {
            let bar = if is_an_lcd {
                "screen.go_to(0, 0);\nfor step in 0..16 {\n    screen.print(if step * 100 / 16 < full { \"#\" } else { \" \" });  // sixteen signs are a full line\n}"
            } else {
                "picture.clear();\npicture.rectangle(12, 24, 104, 16);  // the frame: its corner, its width and its height\npicture.block(14, 26, full, 12);  // one dot for each percent\nscreen.show(&picture);"
            };
            let picture = if is_an_lcd { String::new() } else { "let mut picture = Picture::new();".to_string() };
            match reading.map(|at| &pieces().reading[at]) {
                Some(reading) => {
                    draft.take_at(&reading.setup, &reading.part, &reading.short, reading.bus, &reading.legs, None);
                    draft.say(&reading.told);
                    if reading.name == "the temperature" {
                        draft.say("It is full at 50 degrees: for another range change the 2.");
                    }
                    let full = format!("let full = ({}).clamp(0, 100);", percent_of(reading).unwrap_or("0"));
                    let pause = wait(reading.look.clamp(50, 2000));
                    let waits_first = reading.read.contains("continue");
                    let (first, last) = if waits_first { (pause, String::new()) } else { (String::new(), pause) };
                    let body = joined(&[first, reading.read.clone(), full, bar.to_string(), last]);
                    (format!("{} as a bar {there}", capital(&reading.name)), "wish-reading", joined(&[picture, looped(&body)]))
                }
                None => {
                    draft.say("It fills up by itself: put your own number from 0 to 100 in the place of full.");
                    (format!("A bar that fills up {there}"), "wish-time", joined(&[picture, format!("for full in 0..=100 {{\n{}}}", moved_in(&joined(&[bar.to_string(), wait(50)]), 1))]))
                }
            }
        }
        Screen::Cleared => {
            draft.say("clear wipes all of it and takes time. Where only a number changes, go back with go_to and write over it, with a few blanks behind it.");
            (
                format!("Clearing what stands {there}"),
                "wish-set",
                "screen.print(\"The first text\");\nwait_ms(2000);\nscreen.clear();  // all of it is dark, and the next text begins at the top left\nscreen.print(\"And the next one\");".to_string(),
            )
        }
        Screen::Off { after } => {
            draft.say("It keeps what stands on it: screen.on() shows it again.");
            let first = after.map(|length| format!("screen.print(\"Hello\");\n{}", wait(length))).unwrap_or_else(|| "screen.print(\"Hello\");\nwait_ms(3000);".into());
            let title = after.map_or("Switching the OLED off".to_string(), |length| format!("The OLED goes off after {}", as_said(length)));
            (title, "wish-set", joined(&[first, "screen.off();".into()]))
        }
        Screen::Inverted => {
            ("Dark letters on a lit OLED".to_string(), "wish-set", "screen.print(\"Hello\");\nscreen.invert(true);  // and false for lit letters on a dark screen again".to_string())
        }
        Screen::Bright(percent) => (format!("The OLED at {percent} percent of its light"), "wish-set", format!("screen.print(\"Hello\");\nscreen.brightness({percent});  // from 0 to 100")),
        Screen::Backlight(on) => {
            (format!("The light behind the LCD goes {}", if *on { "on" } else { "off" }), "wish-set", format!("screen.print(\"Hello\");\nwait_ms(3000);\nscreen.backlight({on});"))
        }
        Screen::Drawn(Shape::Bounces) => {
            let setup = "let mut picture = Picture::new();\nlet (mut x, mut y) = (64, 32);  // the middle of the ball\nlet (mut right, mut down) = (3, 2);  // how far it goes each time";
            (format!("A ball that bounces {there}"), "wish-time", format!("{setup}\n{}", looped(BOUNCES)))
        }
        Screen::Drawn(shape) => {
            let (name, lines, told) = figure_of(*shape);
            draft.say("A Picture is 128 dots wide and 64 high, and the dot 0, 0 is the upper left one.");
            draft.say(told);
            (format!("{name} {there}"), "wish-set", format!("let mut picture = Picture::new();\n{lines}\nscreen.show(&picture);"))
        }
        Screen::Held { pressed, released } => {
            // The shorter one gets blanks behind it, or the end of the longer one would stay.
            let long = pressed.len().max(released.len());
            let body = format!("screen.go_to(0, 0);\nscreen.print(if board.button.is_pressed() {{ \"{pressed:long$}\" }} else {{ \"{released:long$}\" }});\nwait_ms(50);");
            draft.say("The button is the one on the board.");
            (format!("One text while the button is pressed, and another one when it is not, {there}"), "wish-state", looped(&body))
        }
    };
    let lesson = match (screen, is_an_lcd, is_four_digits) {
        (Screen::Drawn(_), ..) => "drawing-on-a-display",
        (_, true, _) => "a-character-lcd",
        (_, _, true) => "time-and-printing",
        _ => "an-oled-display",
    };
    let mut lines = draft.setup.clone();
    lines.push(code);
    Made { title, voice, code: lines.join("\n"), lesson }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    [
        "show welcome in the center of the oled",
        "show hello in big letters on the oled",
        "show hello on the first line and world on the second line of the lcd",
        "blink hello on the oled",
        "scroll text on the oled",
        "scroll text on the lcd",
        "count from 0 to 100 on the oled",
        "countdown from 10 on the lcd",
        "countdown from 10 on the 4 digit display",
        "stopwatch on the oled with a button",
        "stopwatch on the lcd",
        "show number 42 on 4 digit display",
        "clear the oled screen",
        "turn off the oled after 10 seconds",
        "invert the oled colors",
        "change the brightness of the oled",
        "turn off the lcd backlight",
        "draw a circle on the oled",
        "draw a filled circle on the oled",
        "draw a line on the oled",
        "draw a rectangle on the oled",
        "draw a triangle on the oled",
        "show a smiley face on the oled",
        "show a sad face on the oled",
        "show a heart on the oled",
        "draw a star on the oled",
        "draw an arrow on the oled",
        "show a bitmap logo on the oled",
        "draw a box around the text on the oled",
        "bouncing ball animation on the oled",
        "show ON when button is pressed and OFF when released on the oled",
        "show potentiometer value as a bar on the oled",
        "show soil moisture as a bar on the lcd",
        "progress bar on the oled",
        "dice on the oled when i press a button",
        "random number on the 4 digit display when the button is pressed",
    ]
    .into_iter()
    .filter_map(|wish| {
        let (at, screen) = screen_in(wish)?;
        Some((format!("display: {wish}"), screen_made(at, &screen, &mut Draft::on(on)).code))
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Made> {
        screen_in(question).map(|(at, screen)| screen_made(at, &screen, &mut Draft::default()))
    }

    #[test]
    fn a_text_is_found_without_its_quotes() {
        for (said, text) in [
            ("show welcome on the oled", "Welcome"),
            ("show my name on the oled", "Your name"),
            ("write my name JUAN on the oled", "JUAN"),
            ("write my name juan dela cruz on the oled", "Juan dela cruz"),
            ("print the text Liyab IDE on the oled", "Liyab IDE"),
            ("display WELCOME in large letters in the middle of the oled", "WELCOME"),
            ("show motion detected on the oled when pir is triggered", "Motion detected"),
            ("welcome message on lcd for 3 seconds", "Welcome"),
            ("write FIRE on the lcd", "FIRE"),
            ("display \"JC\" on the oled", "JC"),
            ("lcd that says starting for 2 seconds", "starting"),
            ("show hello world on the oled", "Hello, world!"),
        ] {
            assert_eq!(text_of(said).as_deref(), Some(text), "{said}");
        }
        for said in ["show the temperature on the oled", "show status on the oled", "display DHT22 on the oled", "show the distance on the oled", "show a progress bar on the oled", "Show the wifi status on oled"] {
            assert_eq!(text_of(said), None, "{said}");
        }
    }

    #[test]
    fn it_stands_where_it_was_wanted() {
        for (question, title, lines) in [
            ("show welcome in the center of the oled", "A text in the middle on the OLED", "screen.go_to(7, 3);\nscreen.print(\"Welcome\");"),
            ("how to center text on the oled", "A text in the middle on the OLED", "screen.go_to(8, 3);\nscreen.print(\"Hello\");"),
            ("show hello in big letters on the oled", "A text in large letters on the OLED", "screen.print_big(\"Hello\");"),
            ("write big text on oled", "A text in large letters on the OLED", "screen.print_big(\"Hello\");"),
            ("display WELCOME in large letters in the middle of the oled", "A text in the middle in large letters on the OLED", "screen.go_to(3, 3);\nscreen.print_big(\"WELCOME\");"),
            (
                "show hello on the first line and world on the second line of the oled",
                "Two texts on the OLED",
                "screen.go_to(0, 0);\nscreen.print(\"Hello\");\nscreen.go_to(0, 1);\nscreen.print(\"World\");",
            ),
            ("i want hello at the top and bye at the bottom of the oled", "Two texts on the OLED", "screen.go_to(0, 7);\nscreen.print(\"Bye\");"),
            ("write hi on row 1 and hello on row 2 of the lcd 16x2", "Two texts on the LCD", "screen.go_to(0, 1);\nscreen.print(\"Hello\");"),
            ("print hello on the first row of the lcd", "A text on the LCD", "screen.go_to(0, 0);\nscreen.print(\"Hello\");"),
            ("oled with two lines of text", "Two texts on the OLED", "screen.print(\"Second line\");"),
            ("blink text on the oled", "A text that blinks on the OLED", "screen.clear();\n    wait_ms(500);"),
            ("make hello flash on the oled", "A text that blinks on the OLED", "screen.print(\"Hello\");"),
            ("scroll text on the lcd", "A text that runs over the LCD", "screen.print(&message[at..at + 16]);"),
            ("display \"JC\" on the oled", "A text on the OLED", "screen.print(\"JC\");"),
        ] {
            let made = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(made.title, title, "{question}");
            assert!(made.code.contains(lines), "{question}:\n{}", made.code);
        }
    }

    #[test]
    fn it_counts_draws_and_goes_dark() {
        for (question, title, lines) in [
            ("count from 0 to 100 on the oled", "It counts from 0 to 100 on the OLED, every second", "for count in 0..=100 {"),
            ("display a counter on the oled that goes up every second", "It counts up on the OLED, every second", "count += 1;"),
            ("number on the oled that increases by one each second", "It counts up on the OLED, every second", "count += 1;"),
            ("countdown from 10 on the oled", "It counts down from 10 on the OLED, every second", "for left in (0..=10).rev() {"),
            ("countdown timer 60 seconds on oled", "It counts down from 60 on the OLED, every second", "for left in (0..=60).rev() {"),
            ("count down from 30 to 0 on the oled display", "It counts down from 30 on the OLED, every second", "screen.print(\"Time is up\");"),
            ("countdown timer on the 4 digit display", "It counts down from 10 on the four digits, every second", "digits.show_number(left);"),
            ("stopwatch on the oled with a button", "A stopwatch on the OLED", "shown = (milsec() - began) / 100;"),
            ("show number 42 on 4 digit display", "The number 42 on the four digits", "digits.show_number(42);"),
            ("show 1234 on the tm1637", "The number 1234 on the four digits", "digits.show_number(1234);"),
            ("clear the oled screen", "Clearing what stands on the OLED", "screen.clear();"),
            ("how to clear the oled before writing new text", "Clearing what stands on the OLED", "screen.clear();"),
            ("turn off the oled", "Switching the OLED off", "screen.off();"),
            ("turn off the oled after 10 seconds", "The OLED goes off after 10 seconds", "wait_ms(10_000);\nscreen.off();"),
            ("invert the oled colors", "Dark letters on a lit OLED", "screen.invert(true);"),
            ("make the oled black on white", "Dark letters on a lit OLED", "screen.invert(true);"),
            ("change the brightness of the oled", "The OLED at 20 percent of its light", "screen.brightness(20);"),
            ("set oled brightness to 60 percent", "The OLED at 60 percent of its light", "screen.brightness(60);"),
            ("turn off the lcd backlight", "The light behind the LCD goes off", "screen.backlight(false);"),
            ("draw a circle on the oled", "A circle on the OLED", "picture.circle(64, 32, 20);"),
            ("oled draw circle with radius 12", "A circle on the OLED", "picture.circle(64, 32, 12);"),
            ("draw a line on oled", "A line on the OLED", "picture.line(0, 0, 127, 63);"),
            ("draw a rectangle on the oled", "A rectangle on the OLED", "picture.rectangle(20, 12, 88, 40);"),
            ("draw a box around the text on the oled", "A box round a text on the OLED", "picture.text(40, 28, \"Hello\");"),
            ("show potentiometer value as a bar on the oled", "The knob as a bar on the OLED", "let full = (percent as i32).clamp(0, 100);"),
            ("show how full the tank is as a bar on the oled", "The water level as a bar on the OLED", "picture.block(14, 26, full, 12);"),
            ("progress bar on the oled", "A bar that fills up on the OLED", "for full in 0..=100 {"),
            ("dice on the oled when i press a button", "Each press shows a number from 1 to 6 on the OLED", "let number = 1 + random(6);"),
            ("show a smiley face on the oled", "A smiley on the OLED", "picture.disc(54, 24, 3);"),
            ("display a happy face on the oled", "A smiley on the OLED", "picture.disc(54, 24, 3);"),
            ("show a bitmap logo on the oled", "A logo on the OLED", "picture.bitmap(56, 24, 16, &LOGO);"),
            ("show an image on the oled", "A logo on the OLED", "const LOGO: [u8; 32]"),
            ("bouncing ball animation on the oled", "A ball that bounces on the OLED", "right = -right;"),
            (
                "show ON when button is pressed and OFF when released on the oled",
                "One text while the button is pressed, and another one when it is not, on the OLED",
                "screen.print(if board.button.is_pressed() { \"ON \" } else { \"OFF\" });",
            ),
        ] {
            let made = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(made.title, title, "{question}");
            assert!(made.code.contains(lines), "{question}:\n{}", made.code);
        }
    }

    #[test]
    fn another_sentence_is_left_alone() {
        for question in [
            "my oled shows nothing",
            "why is my oled blank",
            "what is an oled",
            "show the temperature on the oled",
            "show the distance on the oled using hc-sr04",
            "show the button state on the oled",
            "count the button presses on the lcd",
            "draw a circle on the lcd",
            "how do i clear the serial monitor",
            "oled or lcd",
            "does the oled need a resistor",
            "turn off the led",
            "show the time on the oled",
            "how bright is the oled",
            "show text on the computer",
            "when it is dark show hello on the oled",
            "the oled flickers",
        ] {
            assert!(screen_in(question).is_none(), "{question}: {:?}", screen_in(question));
        }
    }

    /// Every figure stays on the screen.
    #[test]
    fn the_logo_has_its_32_bytes() {
        assert_eq!(LOGO.matches("0x").count(), 32);
    }
}
