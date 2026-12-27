//! A wish in other words: "keep the temperature below 30 degrees" is a fan that runs when it is warmer, and "check the soil and
//! alert me" is a message when it is dry. Such a line is put into the words that `wishes.rs` knows, and goes its way from there.
//! What was understood stands in the title, so whoever meant something else sees it.
//!
//! Round 24, 27 December 2026.

use super::*;

/// The same wish in words that are known, where it is one of these.
pub(super) fn in_known_words(question: &str) -> Option<String> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';', '?']) {
        return None;
    }
    let short = without_its_tail(question);
    let question = short.as_deref().unwrap_or(question);
    // What is typed in shorthand gets its small words first, and then it is looked at like the rest.
    let plain = terse(question);
    let question = plain.as_deref().unwrap_or(question);
    to_tell_that(question).or_else(|| kept(question)).or_else(|| looked_and_told(question)).or_else(|| faded(question)).or_else(|| plain.clone()).or(short)
}

/// The question without what stands at its end and changes nothing: "for safety", "to save power", "tonight".
fn without_its_tail(question: &str) -> Option<String> {
    const TAILS: [&str; 31] = [
        " with debounce", " with debouncing", " debounced", " send serial text", " as serial text", " using a timer", " with a timer", " using hardware timer",
        " for safety", " for fun", " for now", " for status", " for testing", " for a test", " for practice", " for my project", " for my class", " for school", " for my thesis",
        " tonight", " real quick", " really quick", " one time only", " to save power", " to save energy", " to save battery", " to save the battery", " to save electricity",
        " to save some power", " as a test", " for a while now",
    ];
    let said = question.trim_end_matches(['.', '!', ' ']);
    let small = said.to_ascii_lowercase();
    let tail = TAILS.iter().find(|tail| small.ends_with(*tail)).map(|tail| small.len() - tail.len());
    // "To show the system is active."
    let shows = small.rfind(" to show ").filter(|at| {
        const THAT_IT_RUNS: &str = "that the my it its system board power program device robot is on active alive running working ready online powered still";
        small[at + 9..].split_ascii_whitespace().all(|word| is_in(word, THAT_IT_RUNS))
    });
    let end = tail.or(shows)?;
    (small[..end].split_ascii_whitespace().count() >= 3).then(|| said[..end].to_string())
}

/// "Blink the led to tell me when the door is open": what it tells is what sets it off.
fn to_tell_that(question: &str) -> Option<String> {
    const TELLS: [&str; 8] = [" to tell me when ", " to tell me if ", " to show me when ", " to show when ", " to show if ", " to let me know when ", " to let me know if ", " to warn me when "];
    let small = question.to_ascii_lowercase();
    let (at, long) = TELLS.iter().find_map(|tells| small.find(tells).map(|at| (at, tells.len())))?;
    (small[..at].split_ascii_whitespace().count() >= 2).then(|| format!("{} when {}", &question[..at], &question[at + long..]))
}

/// "Keep the temperature below 30 degrees", "keep the room cool", "keep the soil wet": a machine is switched on when it is not so.
fn kept(question: &str) -> Option<String> {
    let words = words_in(question);
    let from = words.iter().position(|word| !is_in(word, ASK))?;
    if !is_in(&words[from], "keep maintain hold") {
        return None;
    }
    let rest = &words[from + 1..];
    let limits: Vec<f64> = rest.iter().filter_map(|word| number(word)).collect();
    let knows = |lists: &[&str]| {
        const BESIDE: &str = "degrees degree c celsius percent level value inside fan heater when dry";
        rest.iter().all(|word| number(word).is_some() || [ASK, BESIDE, BELOW, ABOVE].iter().chain(lists).any(|list| is_in(word, list)))
    };
    const PLACES: &str = "room house home box bedroom kitchen office greenhouse terrarium incubator aquarium tank water air cage coop computer case server";
    let (is_below, is_above) = (has(BELOW, rest), has(ABOVE, rest));
    let is_warmth = has("temperature temp heat", rest) && knows(&["temperature temp heat", PLACES]);
    let is_damp = has("humidity hum", rest) && knows(&["humidity hum", PLACES]);
    if let [limit] = limits.as_slice() {
        return match (is_warmth, is_damp, is_below, is_above) {
            (true, false, true, false) => Some(format!("turn on the fan when the temperature is above {limit} degrees")),
            (true, false, false, true) => Some(format!("turn on the heater when the temperature is below {limit} degrees")),
            (false, true, true, false) => Some(format!("turn on the fan when the humidity is above {limit} percent")),
            (false, true, false, true) => Some(format!("turn on the humidifier when the humidity is below {limit} percent")),
            _ => None,
        };
    }
    if !limits.is_empty() {
        return None;
    }
    const WET: &str = "wet moist damp watered";
    if has("soil plant plants garden", rest) && has(WET, rest) && knows(&[WET, "soil plant plants garden flower flowers"]) {
        return Some("turn on the pump when the soil is dry".into());
    }
    if !knows(&[PLACES, "cool cold warm hot"]) || !has(PLACES, rest) {
        return None;
    }
    if has("cool cold", rest) {
        Some("turn on the fan when it is hot".into())
    } else if has("warm hot", rest) {
        Some("turn on the heater when it is cold".into())
    } else {
        None
    }
}

/// "Button press toggle relay output", "drive buzzer short beep on motion", "log temperature as csv over serial": as somebody types who
/// has written many programs. The same with its small words is a wish that is known.
fn terse(question: &str) -> Option<String> {
    const SAID: [(&str, &str); 14] = [
        (" on button press ", " when the button is pressed "),
        (" on motion ", " when somebody moves "),
        (" on movement ", " when somebody moves "),
        (" on touch ", " when it is touched "),
        (" on input ", " when the pin is high "),
        (" drive led blink ", " blink the led "),
        (" drive buzzer ", " "),
        (" drive relay ", " turn on the relay "),
        (" as csv over serial ", " to a csv file "),
        (" as csv ", " to a csv file "),
        (" led pwm fade ", " fade the led "),
        (" relay output ", " relay "),
        (" pir motion ", " motion "),
        (" using gpio ", " "),
    ];
    const PRESSES: [&str; 5] = [" button press ", " on press ", " button pressed ", " button push ", " button click "];
    const DOES: &str = "toggle toggles turn switch start stop beep play blink flash open close run send print light ring";
    let small = format!(" {} ", question.trim_end_matches(['.', '!', ' ']).to_ascii_lowercase());
    let mut said = SAID.iter().fold(small.clone(), |said, (short, long)| said.replace(short, long));
    // "Button press toggle relay": what sets it off stands in front, and a verb right behind it.
    if let Some(press) = PRESSES.iter().find(|press| said.starts_with(*press)) {
        let rest = said[press.len()..].trim_start_matches("to ").trim_start_matches("then ");
        if rest.split_ascii_whitespace().next().is_some_and(|first| is_in(first, DOES)) {
            said = format!(" when the button is pressed {rest}");
        }
    }
    (said != small).then(|| said.trim().to_string())
}

/// "Brighten the white led bit by bit": it fades in.
fn faded(question: &str) -> Option<String> {
    const SLOWLY: [&str; 5] = [" bit by bit", " little by little", " step by step", " gradually", " slowly"];
    const TURNS: [(&str, &str); 3] = [("brighten ", "fade in "), ("light up ", "fade in "), ("dim ", "fade out ")];
    let small = question.to_ascii_lowercase();
    let slowly = SLOWLY.iter().find(|slowly| small.contains(*slowly))?;
    let rest = small.replace(slowly, "");
    let (turns, fades) = TURNS.iter().find(|(turns, _)| rest.starts_with(turns) || rest.contains(&format!("please {turns}")))?;
    Some(format!("{} slowly", rest.replacen(turns, fades, 1)))
}

/// "Check the soil and alert me", "detect motion on the sensor pin and print an alert": what is looked for stands in front of the
/// "and", and behind it what is done when it is found.
fn looked_and_told(question: &str) -> Option<String> {
    let words = words_in(question);
    let from = words.iter().position(|word| !is_in(word, ASK) || is_in(word, "check checking"))?;
    if !is_in(&words[from], "check checking monitor watch detect sense track read poll") || has(REFUSED, &words) || has("when while every until", &words) {
        return None;
    }
    let cut = words.iter().position(|word| is_in(word, "and then")).filter(|at| *at > from + 1)?;
    let looks = &words[from + 1..cut];
    let does: Vec<String> = words[cut + 1..].iter().skip_while(|word| *word == "then").cloned().collect();
    // What is found, and what it is when somebody wants to hear of it. "The door" keeps its name.
    const FOUND: [(&str, &str); 9] = [
        ("rain raindrop raindrops", "it rains"),
        ("motion movement pir", "somebody moves"),
        ("gas smoke", "there is gas"),
        ("leak leaks flood", "there is a leak"),
        ("flame fire", "there is fire"),
        ("soil", "the soil is dry"),
        ("temperature temp heat", "it is hot"),
        ("vibration", "it is shaken"),
        ("clap", "it hears a clap"),
    ];
    let opened = looks.iter().find(|word| is_in(word, "door window gate fridge drawer"));
    let (names, cause) = match opened {
        Some(thing) => (thing.as_str(), format!("the {thing} is open")),
        None => FOUND.iter().find(|(names, _)| has(names, looks)).map(|(names, cause)| (*names, cause.to_string()))?,
    };
    let is_known = |word: &String| is_in(word, ASK) || is_in(word, names) || is_in(word, "sensor sensors detector module pin on level input moisture value reading status");
    const WARNS: &str = "alert alerts warning warn warns notify notification signal alarm message text";
    let is_told = has(WARNS, &does) && does.iter().all(|word| is_in(word, ASK) || is_in(word, WARNS) || is_in(word, "send print trigger sound show"));
    // "Check the temperature and show it" is no such wish: a number is shown, whatever it is.
    let names_a_deed = is_told || has("turn switch blink beep open close start stop run sound light flash", &does);
    if !looks.iter().all(is_known) || does.is_empty() || has("and", &does) || !names_a_deed {
        return None;
    }
    let deed = if is_told && !has("alarm sound", &does) { "send me an alert".to_string() } else { does.join(" ") };
    Some(format!("{deed} when {cause}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<String> {
        answer(question, boards::find("esp32-c3-supermini").unwrap()).map(|told| told.title)
    }

    #[test]
    fn a_wish_in_other_words_gets_the_same_program() {
        for (question, title) in [
            ("keep the temperature below 30 degrees", "When it is hotter than 30 degrees, the fan runs"),
            ("keep the temperature above 20 degrees", "When it is colder than 20 degrees, the heater goes on"),
            ("keep the humidity below fifty percent", "When the humidity is above 50 %, the fan runs"),
            ("keep the room cool", "When it is hotter than 30 degrees, the fan runs"),
            ("keep the soil moist", "When the soil is dry, the pump runs"),
            ("check the soil and alert me", "When the soil is dry, it tells the computer"),
            ("monitor rain sensor and send alert", "When it rains, it tells the computer"),
            ("detect motion on the sensor pin and print alert", "When somebody moves, it tells the computer"),
            ("blink the led to tell me when the door is open", "When the door is open, the light blinks"),
            ("reboot once every hour for safety", "Every hour, the board restarts"),
            ("strobe the red led very fast tonight", "The LED blinks fast"),
            ("brighten the white led bit by bit", "The LED fades in"),
            ("button press toggle relay output", "When the button is pressed, the relay goes on or off"),
            ("drive buzzer short beep on motion", "When somebody moves, it beeps"),
            ("read pir motion then drive led blink", "When somebody moves, the light blinks"),
            ("log temperature as csv over serial", "The temperature into a file"),
            ("read temp sensor send serial text", "The temperature in the Serial tab"),
            ("sample temp from ds18b20 every sec", "The temperature in the Serial tab, every second"),
            ("toggle the led on button press with debounce", "When the button is pressed, the light goes on or off"),
            ("make the buzzer beep for second", "It beeps for 1 second"),
            ("set an alarm for ten minutes", "After 10 minutes, it beeps"),
            ("please make the alarm sound for five seconds", "It beeps for 5 seconds"),
            ("spin the motor to the left for two seconds", "The motor at 70 percent backwards for 2 seconds"),
            ("make the screen print the heat", "The temperature on the OLED"),
            ("check if the value is over ten", "When the reading is above 10, it tells the computer"),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told, title, "{question}");
        }
        for question in [
            "keep the temperature between 20 and 30 degrees",
            "check the temperature and show it",
            "keep track of the temperature",
            "keep the count in memory",
        ] {
            let told = on(question);
            assert!(!told.as_ref().is_some_and(|title| title.starts_with("When")), "{question}: {told:?}");
        }
    }
}
