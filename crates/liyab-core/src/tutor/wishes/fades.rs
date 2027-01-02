//! A light that comes and goes slowly: "fade the red led in and out", "fade the light out", "pulse the lamp like a breath".
//!
//! Round 24, 27 December 2026. When something sets it off ("fade the light when it gets dark"), it is a deed like the others in
//! `wishes.rs`. Here it stands alone. The plain "fade the led" has a note that explains it, and where she is sure of that note it goes
//! first (`is_of_the_note`).

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    In,
    Out,
    Both,
    /// Like a candle: another brightness each time, and for another while.
    Flicker,
}

pub(super) struct Fade {
    is_own: bool,
    pin: Option<u8>,
    way: Way,
    /// How long it takes from dark to bright.
    lasts: Option<u32>,
}

/// "Pulse slowly", "breathe": nobody means a flash by that.
const BREATHES: &str = "breath breathe breathes breathing breaths";
const PULSES: &str = "pulse pulses pulsing glow glows glowing";
/// "Flicker the leds like a candle". A light that only flickers does it against somebody's will.
const FLICKERS: &str = "flicker flickers flickering candle candles flame flames fire campfire fireplace";
const AROUND: &str = "in out up down on off slowly slow gently smoothly softly gradually away using pwm output all effect brightness bright light like a from to percent and very bit by it cycle between \
    dark full over forever continuously go goes zero nothing";

/// "From zero to bright": a light that rises, and no light that goes on when it is bright.
pub(super) fn rises(words: &[String]) -> bool {
    words.windows(2).any(|pair| pair[0] == "from" && is_in(&pair[1], "zero 0 dark off nothing")) && has("bright full max maximum 100", words)
}

pub(super) fn fade_in(question: &str) -> Option<Fade> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(question);
    let is_no_order = has(REFUSED, &words) || has("when while every each startup", &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my the it"));
    if words.len() > 20 || is_no_order {
        return None;
    }
    let times = take_times(&mut words)?;
    let (words, pin) = pinned::apart(&words)?;
    let of_a_candle = has("candle candles flame flames fire campfire fireplace", &words);
    let first = words.iter().find(|word| !is_in(word, ASK));
    if has(FLICKERS, &words) && (of_a_candle || first.is_some_and(|first| first == "flicker")) {
        let is_known = words.iter().all(|word| [ASK, FLICKERS, LIGHT, COLOR, A_LIGHT, IN_A_HOUSE, AROUND, "random randomly"].iter().any(|list| is_in(word, list)));
        let is_own = has(COLOR, &words) || has("external own", &words) || has(IN_A_HOUSE, &words) || pin.is_some();
        // "Make the candle go out": somebody wants it dark, and no flame.
        let goes_out = has("out down off away", &words) && !has("flicker flickers flickering like effect", &words);
        let is_a_wish = is_known && !goes_out && has(&format!("{LIGHT} candle"), &words) && times == Times::default();
        return is_a_wish.then_some(Fade { is_own, pin, way: Way::Flicker, lasts: None });
    }
    // "Pulse the light" is one that breathes, and "glow" alone is only a light that is on.
    let pulses = has("pulse pulses pulsing", &words) && !has("blink blinks blinking flash flashes flashing", &words) && !has(QUICK, &words);
    let breathes = has(BREATHES, &words) || pulses || (has(PULSES, &words) && has(SLOW, &words));
    // "Make the light go from zero to bright", "from off to full".
    let rises = rises(&words);
    let is_a_fade = has(FADES, &words) || breathes || rises;
    // "From 0 to 100 percent" is the whole way, and another number is not taken.
    let is_a_number = |word: &String| number(word).is_some_and(|value| value == 0.0 || value == 100.0 || value == 1.0);
    let is_known = words.iter().all(|word| {
        [ASK, FADES, BREATHES, PULSES, LIGHT, COLOR, A_LIGHT, IN_A_HOUSE, AROUND].iter().any(|list| is_in(word, list)) || is_a_number(word)
    });
    let is_a_lamp_of_the_house = has(IN_A_HOUSE, &words) && !has("led leds", &words);
    if !is_a_fade || !has(LIGHT, &words) || !is_known || is_a_lamp_of_the_house || times.every.is_some() || times.count.is_some() {
        return None;
    }
    let (goes_in, goes_out) = (has("in up", &words), has("out down off away", &words));
    let way = match (goes_in, goes_out) {
        _ if breathes && !has(FADES, &words) => Way::Both,
        _ if rises && !has(FADES, &words) => Way::In,
        (true, false) if !has("cycle", &words) => Way::In,
        (false, true) => Way::Out,
        _ if words.windows(2).any(|pair| pair[0] == "from") && has("percent", &words) && !goes_out => Way::In,
        _ => Way::Both,
    };
    let is_own = has(COLOR, &words) || has("external own", &words) || has(IN_A_HOUSE, &words) || pin.is_some();
    let lasts = times.lasts.or(times.after);
    Some(Fade { is_own, pin, way, lasts })
}

pub(super) fn fade_made(fade: &Fade, draft: &mut Draft) -> Made {
    let light = if fade.is_own {
        draft.take_at("let mut lamp = Light::at({1});", "LED", "LED", false, &[], fade.pin);
        "lamp"
    } else {
        draft.say("The light is the one on the board.");
        "board.led"
    };
    // A hundred steps from dark to bright.
    let step = fade.lasts.map_or(15, |lasts| (lasts / 100).max(1));
    let steps = |range: &str| format!("for bright in {range} {{\n    {light}.brightness(bright);\n    wait_ms({step});\n}}");
    let name = if fade.is_own { "The LED" } else { "The light" };
    let length = fade.lasts.map(|lasts| format!(" in {}", as_said(lasts))).unwrap_or_default();
    let (title, body) = match fade.way {
        Way::In => (format!("{name} fades in{length}"), steps("0..=100")),
        Way::Out => (format!("{name} fades out{length}"), steps("(0..=100).rev()")),
        Way::Flicker => {
            let flicker = format!("{light}.brightness(20 + random(80));  // from 20 to 99\nwait_ms(40 + random(100));");
            (format!("{name} flickers like a candle"), format!("loop {{\n{}}}", moved_in(&flicker, 1)))
        }
        Way::Both => (format!("{name} fades in and out"), format!("loop {{\n{}}}", moved_in(&steps("(0..=100).chain((0..100).rev())"), 1))),
    };
    draft.say(&if fade.way == Way::Flicker {
        "The function random gives another number each time: here for how bright it is, and for how long.".to_string()
    } else {
        format!("The brightness goes from 0 to 100, and each step takes {step} ms: a larger number there is slower.")
    });
    let mut code = draft.setup.clone();
    code.push(body);
    Made { title, voice: "wish-time", code: code.join("\n"), lesson: "fading-an-led" }
}

/// One program of each kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let kinds = [("in", Way::In, true), ("out", Way::Out, false), ("in and out", Way::Both, true), ("like a candle", Way::Flicker, false)];
    let made = |(name, way, is_own): (&str, Way, bool)| {
        let fade = Fade { is_own, pin: None, way, lasts: None };
        (format!("fade {name}"), fade_made(&fade, &mut Draft::on(on)).code)
    };
    kinds.into_iter().map(made).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn a_light_comes_and_goes_slowly() {
        for (question, title, pieces) in [
            ("fade the red led using pwm", "The LED fades in and out", &["Light::at(PIN_A)", "for bright in (0..=100).chain((0..100).rev()) {", "lamp.brightness(bright);"][..]),
            ("fade the external light slowly", "The LED fades in and out", &["lamp.brightness(bright);"][..]),
            ("please fade the red led off", "The LED fades out", &["for bright in (0..=100).rev() {"][..]),
            ("fade the light out", "The light fades out", &["board.led.brightness(bright);"][..]),
            ("fade in the led over 3 seconds", "The light fades in in 3 seconds", &["wait_ms(30);"][..]),
            ("make the orange led pulse slowly", "The LED fades in and out", &["loop {"][..]),
            ("how do i make the light go from zero to bright", "The light fades in", &["for bright in 0..=100"][..]),
            ("pulse the green light slowly like breathing", "The LED fades in and out", &["lamp.brightness(bright);"][..]),
            ("fade the led on pin 5", "The LED fades in and out", &["Light::at(5)"][..]),
            ("fade the white led brightness from 0 to 100 percent", "The LED fades in", &["for bright in 0..=100 {"][..]),
            ("fade the led", "The light fades in and out", &["board.led.brightness(bright);"][..]),
            ("fade the light using pwm output", "The light fades in and out", &["loop {"][..]),
            ("flicker the leds like a candle flame", "The light flickers like a candle", &["board.led.brightness(20 + random(80));"][..]),
            ("fade the light when it gets dark", "When it is dark, the light fades in", &["if bright < 300 && !was_so {\n        for step in 0..=100 {", "} else if bright > 400 && was_so {\n        for step in (0..=100).rev() {"][..]),
            ("fade the led when i press the button", "When the button is pressed, the light fades in or out", &["let mut is_on = false;", "is_on = !is_on;"][..]),
            ("fade the light out when the door opens", "When the door is open, the light fades out", &["let is_so = door.is_high();"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        // These complain, or want something else.
        for question in ["why does my led fade", "my led flickers", "why is the light flickering", "make candle go out", "fade the garden lights when it is dark", "fade the text on the screen"] {
            assert!(on(question).is_none(), "{question}: {}", on(question).unwrap().title);
        }
    }
}
