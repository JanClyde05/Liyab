//! A display beside everything else: "turn on a fan when it is above 30 and show the temperature on the OLED", "the knob moves the servo
//! and the LCD shows the angle", "burglar alarm with PIR, buzzer and LCD", "the DHT22 and the light sensor on the OLED".
//!
//! Round 30, 1 January 2027. One piece of such a sentence is about the display, and the rest is a wish like any other. So that piece is
//! taken out, the rest is read as it is everywhere, and what the display shows comes into the same loop. And where a sentence only names
//! its parts, each of them has one usual job beside the others, as in `pairs.rs`.

use super::*;
use crate::tutor::pairs;

/// What the display shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum What {
    /// The number that is read, or what is so at this moment.
    Value,
    Text(String),
}

pub(super) enum Plan {
    /// Something sets something off, and the display shows it.
    Wish(Box<Wish>, Option<(usize, What)>),
    /// A knob moves the servo, and the display shows the angle.
    Follows(&'static follows::Input, &'static follows::Output, usize),
    /// "Servo and OLED show the angle."
    ServoShows(usize),
    /// One reading or two on one display, and in the Serial tab as well where that is wanted.
    Readings(Vec<&'static Reading>, usize, bool),
}

/// A sentence with its display taken out.
struct Apart {
    rest: String,
    place: usize,
    what: What,
    /// What stood beside the display and is read: "temperature".
    of: String,
    /// "The servo angle on the OLED."
    names: Option<&'static str>,
    to_the_computer: bool,
}

const VALUES: &str = "it value values reading readings number numbers state states status result results level levels angle position speed percent percentage degrees degree brightness how many much current live real data info \
    information two 2 both sensors sensor screen live output unit units cm while";

/// The pieces of a sentence, each with the joint in front of it.
fn pieces_of(said: &str) -> Vec<(&'static str, String)> {
    const JOINTS: [&str; 10] = [" and then ", " and also ", " and ", ", ", " then ", " with ", " plus ", " when ", " if ", " while "];
    let said = format!(" {} ", said.trim().trim_end_matches(['.', '?', '!']));
    let small = said.to_ascii_lowercase();
    let (mut found, mut from, mut joint) = (Vec::new(), 0, "");
    loop {
        let next = JOINTS.iter().filter_map(|cut| small[from..].find(cut).map(|at| (from + at, *cut))).min_by_key(|(at, cut)| (*at, std::cmp::Reverse(cut.len())));
        found.push((joint, said[from..next.map_or(said.len(), |(at, _)| at)].trim().to_string()));
        let Some((at, cut)) = next else { return found };
        joint = cut;
        from = at + cut.len() - 1;
    }
}

fn apart(question: &str) -> Option<Apart> {
    const SAYS: &str = "show shows showing display displays displaying print prints printing write writes writing put puts say says see view displayed shown";
    const AROUND: &str = "on in to of for at the a an my me and also its is from that lcd lcd1602 1602 16x2 oled ssd1306 display screen inch module i2c small";
    const COMPUTER: &str = "serial monitor computer pc laptop console tab port terminal";
    if !question.is_ascii() || question.len() > 200 {
        return None;
    }
    let all = pieces_of(question);
    let at = all.iter().position(|(_, piece)| screens::place_in(&words_in(piece)).is_some())?;
    let place = screens::place_in(&words_in(&all[at].1))?;
    let is_of_the_computer = |piece: &str| {
        let words = words_in(piece);
        has("serial computer pc laptop console terminal", &words) && words.iter().all(|word| is_in(word, COMPUTER) || is_in(word, AROUND))
    };
    let of_the_computer = all.iter().position(|(_, piece)| is_of_the_computer(piece));
    let left: Vec<String> = words_in(&all[at].1).into_iter().filter(|word| !is_in(word, SAYS) && !is_in(word, AROUND)).collect();
    let (mut of, mut names) = (String::new(), None);
    let what = if let Some(text) = screens::text_of(&all[at].1) {
        What::Text(text)
    } else if left.iter().all(|word| is_in(word, VALUES)) {
        What::Value
    } else {
        names = [("servo servos", "servo"), ("motor motors fan", "motor"), ("led light lamp", "led"), ("stepper", "stepper")]
            .into_iter()
            .find(|(ways, _)| has(ways, &left) && left.iter().all(|word| is_in(word, ways) || is_in(word, VALUES)))
            .map(|(_, name)| name);
        of = left.join(" ");
        if names.is_none() && reading_in(&format!("show the {of} on the oled")).is_none() {
            return None;
        }
        What::Value
    };
    let mut rest = String::new();
    for (place, (joint, piece)) in all.iter().enumerate().filter(|(place, _)| *place != at && Some(*place) != of_the_computer) {
        // The first piece that is left needs no joint, unless that is a word of its own: "when", "while".
        let is_a_word = matches!(*joint, " when " | " if " | " while ");
        if !rest.is_empty() || is_a_word {
            rest.push_str(joint);
        }
        rest.push_str(piece);
        debug_assert!(place < all.len());
    }
    Some(Apart { rest: rest.trim().to_string(), place, what, of, names, to_the_computer: of_the_computer.is_some() })
}

/// "It is above 30" says of what only where the display stood: "show the temperature, and turn on a fan when it is above 30".
fn said_of(rest: &str, of: &str) -> Option<String> {
    let thing = ["temperature", "humidity", "distance", "soil", "light", "gas", "water", "knob", "weight"].into_iter().find(|thing| of.contains(thing));
    let thing = thing.or(["dht", "ds18b20"].iter().any(|name| of.contains(name)).then_some("temperature")).or((of.contains("ldr")).then_some("light")).or(of.contains("potentiometer").then_some("knob"))?;
    let small = rest.to_ascii_lowercase();
    let at = small.find(" it is ").or_else(|| small.find(" it goes ")).or_else(|| small.find(" it gets "))?;
    Some(format!("{} the {thing} is {}", &rest[..at], rest[at..].trim_start().splitn(3, ' ').nth(2).unwrap_or("")))
}

/// What sets it off and what is done, from the names of the parts alone: "pir sensor, buzzer and led alarm".
fn of_the_parts(said: &str) -> Option<Wish> {
    // What a project is called says nothing that its parts do not say.
    const PROJECT: &str = "alarm system project smart automatic automated burglar security intruder home house parking park sensor sensors night light lamp plant plants watering irrigation door lock fire gas smoke leak rain \
        detector detection monitor monitoring controlled control controller trash bin can touchless trashcan dustbin soil water level distance status assistant car garage counter station weather machine module relay pump \
        opener closer gate window room and with using to for the a an of on in based simple code together both reader object that opens open opening unlocks password secret showing shows from";
    let mut words = wires::plain(said);
    if words.len() > 24 || words.iter().any(|word| is_in(word, "when if while what why how which where not without or vs is are does can")) {
        return None;
    }
    // What is measured stands for the sensor that most people have for it: "soil moisture with a pump", "a temperature sensor".
    const STANDS_FOR: [(&str, &str, &str, &str); 3] = [
        ("temperature temp humidity", "sensor", "dht22", "dht dht11 dht22 am2302 ds18b20 bme280 bmp280 aht20 sht31 lm35"),
        ("soil", "moisture sensor", "soil moisture sensor", "-"),
        ("distance", "sensor", "hc sr04", "hc sr04 hcsr04 ultrasonic sonar"),
    ];
    for (measured, behind, sensor, known) in STANDS_FOR {
        if let Some(at) = words.iter().position(|word| is_in(word, measured)).filter(|_| !has(known, &words)) {
            let long = 1 + words[at + 1..].iter().take_while(|word| is_in(word, behind)).count();
            words.splice(at..at + long, sensor.split(' ').map(str::to_string));
        }
    }
    let mut named: Vec<&'static wires::Part> = Vec::new();
    while let Some((part, rest, _)) = wires::parts().named_in(&words) {
        named.push(part);
        words = rest;
        if named.len() > 5 {
            return None;
        }
    }
    if !words.iter().all(|word| is_in(word, ASK) || is_in(word, PROJECT)) {
        return None;
    }
    // A stepper with a switch at the end of its way is no stepper that a switch starts.
    if named.iter().any(|one| named.iter().any(|other| pairs::what_joins(one, other).is_some())) {
        return None;
    }
    // "Door lock with a keypad and a servo": the lock is what it makes, and not a part of it.
    let does = |part: &wires::Part| pairs::deed_of(&part.name);
    let others = named.iter().filter(|part| part.name != "solenoid lock" && does(part).is_some()).count();
    named.retain(|part| part.name != "solenoid lock" || others == 0);
    // A pump hangs on a relay, and is one thing with it.
    let has_a_machine = named.iter().any(|part| matches!(part.name.as_str(), "water pump" | "solenoid lock" | "DC motor"));
    named.retain(|part| part.name != "relay module" || !has_a_machine);
    let tells: Vec<&&wires::Part> = named.iter().filter(|part| pairs::when_of(&part.name).is_some()).collect();
    let [sensor] = tells.as_slice() else { return None };
    let doing: Vec<&str> = named.iter().filter_map(|part| does(part)).collect();
    if named.len() != doing.len() + 1 {
        return None;
    }
    let is_a_lock = sensor.name == "keypad" && named.iter().any(|part| pairs::hangs_on_a_lock(part));
    let when = if is_a_lock { "the right code is typed on the keypad" } else { pairs::when_of(&sensor.name)? };
    // A fan is a small motor in the list of the parts, and who says fan reads fan.
    let all = words_in(said);
    let as_said = if has("fan fans", &all) && !has("motor motors", &all) { "the fan" } else { "the motor" };
    let mut deeds: Vec<Deed> = doing.iter().filter_map(|deed| deed_in(&words_in(&deed.replace("the motor", as_said)), true)).collect();
    if deeds.len() != doing.len() {
        return None;
    }
    // "A night light with an LDR" names no part that shines, and the light of the board will do.
    if deeds.is_empty() && has("light lamp", &words_in(said)) {
        deeds.push(Deed::of(Thing::Light { is_own: false }, Act::On));
    }
    if deeds.is_empty() {
        return None;
    }
    Some(Wish { caused: Some(cause_in(&words_in(when))?), deeds, ..Wish::default() })
}

fn wish_of(said: &str) -> Option<Wish> {
    let is_one = |wish: &Wish| wish.caused.is_some() && wish.times.every.is_none() && wish.times.count.is_none();
    wish_in(said).or_else(|| wish_in(&reworded::in_known_words(said)?)).or_else(|| wish_in(&reworded::in_other_words(said)?)).filter(is_one)
}

/// "Relay on when the temperature is above 35 and off when it is below 30": one limit to begin and another one to end.
fn with_two_limits(question: &str) -> Option<Wish> {
    const ENDS: [&str; 11] = [
        " and off ", " and turn it off ", " and turn off ", " and turns off ", " and switch it off ", " and switch off ", " and stop ", " and stops ", " and stop it ", ", off ", " then off ",
    ];
    const AROUND: &str = "when it is its below above under over less more than at degrees degree c celsius percent cm again the temperature humidity distance light goes gets falls drops rises reaches to back";
    let small = question.to_ascii_lowercase();
    let (at, long) = ENDS.iter().filter_map(|end| small.find(end).map(|at| (at, end.len()))).min()?;
    let behind = words_in(&question[at + long..]);
    let numbers: Vec<f64> = behind.iter().filter_map(|word| number(word)).collect();
    let [back] = numbers.as_slice() else { return None };
    if !behind.iter().all(|word| number(word).is_some() || is_in(word, AROUND)) {
        return None;
    }
    let mut wish = wish_of(&question[..at])?;
    let caused = wish.caused.as_mut()?;
    let (limit, back) = (caused.limit?, back.round() as i32);
    let is_above = caused.cause.gap < 0;
    let fits = caused.cause.kind == Kind::Level && caused.upper.is_none() && if is_above { back < limit } else { back > limit };
    caused.back = Some(back);
    fits.then_some(wish)
}

/// What is wanted of a display and of what stands beside it.
pub(super) fn plan_in(question: &str) -> Option<Plan> {
    if question.contains(['`', '{', '=', ';']) || question.len() > 200 {
        return None;
    }
    let all = words_in(question);
    let asks = all.first().is_some_and(|first| is_in(first, "is are will was has my does what which who where why"));
    if asks || all.len() > 36 || has("not dont doesnt wont cant cannot isnt arent didnt error errors wrong problem problems stuck broken fails nothing why never or vs", &all) {
        return None;
    }
    let Some(apart) = apart(question) else {
        // Three parts and no display: two have their program in `pairs.rs`.
        return with_two_limits(question).or_else(|| of_the_parts(question)).map(|wish| Plan::Wish(Box::new(wish), None));
    };
    let Apart { rest, place, what, of, names, to_the_computer } = apart;
    let shown = || Some((place, what.clone()));
    if let Some(name) = names {
        let words = words_in(&rest);
        if let Some(input) = follows::input_in(&words) {
            let asked = format!("control the {name} with the {}", follows::word_of(input));
            let (input, output) = follows::follows_in(&asked)?;
            return Some(Plan::Follows(input, output, place));
        }
        return (name == "servo" && words.iter().all(|word| is_in(word, ASK) || is_in(word, "servo servos motor move moves turn turns rotate sweep"))).then_some(Plan::ServoShows(place));
    }
    let wishes = said_of(&rest, &of).and_then(|said| wish_of(&said)).or_else(|| wish_of(&rest)).or_else(|| with_two_limits(&rest));
    if let Some(wish) = wishes {
        return Some(Plan::Wish(Box::new(wish), shown()));
    }
    // A knob sets how far a servo turns, and not whether it does.
    if let Some((input, output)) = follows::follows_in(&rest).filter(|_| what == What::Value) {
        return Some(Plan::Follows(input, output, place));
    }
    if let Some(wish) = of_the_parts(&rest) {
        return Some(Plan::Wish(Box::new(wish), shown()));
    }
    if what != What::Value {
        return None;
    }
    let left = words_in(&rest);
    if !left.is_empty() && left.iter().all(|word| is_in(word, ASK) || is_in(word, "servo servos sg90 motor")) && has("servo servos sg90", &left) {
        return Some(Plan::ServoShows(place));
    }
    // "DHT22 and LDR on the LCD", "read the potentiometer and show the value on the OLED and on the computer".
    let mut readings: Vec<&'static Reading> = Vec::new();
    for said in std::iter::once(of).chain(pieces_of(&rest).into_iter().map(|(_, piece)| piece)) {
        const READS: &str = "read reads reading show shows display displays print measure get use make code program that the a an of value values sensor sensors two both on from with \
            row line first second third top bottom upper lower next in at";
        let named = words_in(&said).into_iter().filter(|word| !is_in(word, READS)).collect::<Vec<_>>().join(" ");
        if !named.is_empty() {
            readings.push(reading_in(&format!("show the {named} on the oled"))?.reading);
        }
    }
    let is_another = readings.len() == 1 || (readings.len() == 2 && readings[0].name != readings[1].name);
    let has_numbers = readings.iter().all(|reading| !reading.value.is_empty() && reading.name != "the sensor");
    (is_another && has_numbers).then_some(Plan::Readings(readings, place, to_the_computer))
}

/// The line that writes a number to a display, with a few blanks that wipe what is left of a longer one.
fn written(place: &Place, row: usize, text: &str, value: &str) -> String {
    place.write.replace("go_to(0, 0)", &format!("go_to(0, {row})")).replace("{text}", text).replace("{value}", value)
}

const WRITES: &str = "use core::fmt::Write;  // for write!, which puts a number into the text";

pub(super) fn plan_made(plan: &Plan, draft: &mut Draft) -> Option<Made> {
    let looped = |body: &str| format!("loop {{\n{}}}", moved_in(body, 1));
    match plan {
        Plan::Wish(wish, None) => made(wish, draft),
        Plan::Wish(wish, Some((place, What::Text(text)))) => {
            let mut wish = Wish { deeds: wish.deeds.clone(), caused: wish.caused.clone(), times: wish.times, is_an_alarm: wish.is_an_alarm, ..Wish::default() };
            wish.deeds.push(Deed::of(Thing::Shown { place: *place }, Act::On));
            draft.text = Some(text.clone());
            made(&wish, draft)
        }
        Plan::Wish(wish, Some((place, What::Value))) => {
            let caused = wish.caused.as_ref()?;
            // What is so or not so is said in words, and a number is shown as it is.
            if caused.cause.value.is_empty() {
                // A press is over at once, and what it switches stays: "Light on" says more than "Pressed".
                if caused.cause.kind == Kind::Moment && draft.text.is_none() {
                    draft.text = wish.deeds.first().and_then(|deed| match &deed.thing {
                        Thing::Light { .. } => Some("Light on".to_string()),
                        Thing::Switched(name) if name.len() <= 13 => Some(format!("{} on", capital(name))),
                        _ => None,
                    });
                }
                let mut wish = Wish { deeds: wish.deeds.clone(), caused: Some(caused.clone()), times: wish.times, is_an_alarm: wish.is_an_alarm, ..Wish::default() };
                wish.deeds.push(Deed::of(Thing::Shown { place: *place }, Act::On));
                return made(&wish, draft);
            }
            draft.shows = Some(*place);
            made(wish, draft)
        }
        Plan::Follows(input, output, place) => {
            let place = &pieces().place[*place];
            draft.setup.push(WRITES.into());
            draft.wants_a_bus = true;
            let mut made = follows::follow_made(input, output, draft);
            // The display comes behind the two, and its line into the same round.
            let before = draft.setup.len();
            draft.take(&place.setup, &place.part, &place.short, place.bus);
            let setup = joined(&draft.setup[before..]);
            let (text, value) = if output.name.contains("servo") { ("{} degrees", "amount * 180 / 1000") } else { ("{} %", "amount / 10") };
            let (front, round) = made.code.rsplit_once("loop {\n")?;
            let round = round.strip_suffix('}')?;
            made.code = format!("{front}{setup}\nloop {{\n{round}{}}}", moved_in(&written(place, 0, text, value), 1));
            made.title = format!("{}, and the number stands {}", made.title, place.name);
            Some(made)
        }
        Plan::ServoShows(place) => {
            let place = &pieces().place[*place];
            draft.setup.push(WRITES.into());
            draft.wants_a_bus = true;
            draft.take("let mut servo = Servo::new({1});", "servo", "servo", false);
            draft.take(&place.setup, &place.part, &place.short, place.bus);
            draft.say("The angles are an example: put your own into the row.");
            let body = format!("for angle in [0, 45, 90, 135, 180, 90] {{\n{}}}", moved_in(&joined(&[written(place, 0, "{} degrees", "angle"), "servo.turn_to(angle, 1000);".into()]), 1));
            let mut code = draft.setup.clone();
            code.push(looped(&body));
            Some(Made { title: format!("The servo turns, and its angle stands {}", place.name), voice: "wish-time", code: code.join("\n"), lesson: "a-servo" })
        }
        Plan::Readings(readings, place, to_the_computer) => {
            let place = &pieces().place[*place];
            draft.setup.push(WRITES.into());
            draft.wants_a_bus = true;
            let mut read = String::new();
            for (at, reading) in readings.iter().enumerate() {
                // Two numbers of one sensor: it is set up once, and read once.
                if at > 0 && reading.setup == readings[0].setup && reading.read == readings[0].read {
                    continue;
                }
                let clash = !both::names_made(&draft.setup.join("\n")).is_disjoint(&both::names_made(&reading.setup)) || !both::names_made(&read).is_disjoint(&both::names_made(&reading.read));
                if clash {
                    return None;
                }
                draft.take_at(&reading.setup, &reading.part, &reading.short, reading.bus, &reading.legs, None);
                draft.say(&reading.told);
                read = joined(&[read, reading.read.clone()]);
            }
            draft.take(&place.setup, &place.part, &place.short, place.bus);
            draft.say(&place.told);
            // An LCD has two rows, and on an OLED a row between them is left free.
            let step = if place.name == "on the LCD" { 1 } else { 2 };
            let lines: Vec<String> = readings.iter().enumerate().map(|(at, reading)| written(place, at * step, &reading.text, &reading.value)).collect();
            let told: Vec<String> = readings.iter().filter(|_| *to_the_computer).map(|reading| format!("println!(\"{}\", {});", reading.text, reading.value)).collect();
            let pause = wait(readings.iter().map(|reading| reading.look).max().unwrap_or(500));
            let body = joined(&[if read.contains("continue") { pause.clone() } else { String::new() }, read.clone(), joined(&lines), joined(&told), if read.contains("continue") { String::new() } else { pause }]);
            let mut code = draft.setup.clone();
            code.push(looped(&body));
            // "The temperature and the humidity" are two in one reading.
            let names: Vec<String> = readings.iter().flat_map(|reading| reading.name.split(" and ").map(str::to_string)).collect();
            let also = if *to_the_computer { " and in the Serial tab" } else { "" };
            Some(Made { title: format!("{} {}{also}", capital(&in_order::listed(&names)), place.name), voice: "wish-reading", code: code.join("\n"), lesson: &readings[0].lesson })
        }
    }
}

/// One program for every kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    let mut programs: Vec<(String, String)> = [
        "show temperature on the oled and turn on a fan when it is above 30",
        "turn on led when dark and show status on lcd",
        "buzzer alarm when gas is detected and show warning on oled",
        "turn on the led and show ON in the oled when button is pressed",
        "turn on the relay when something is near and show the distance on the oled",
        "control servo with potentiometer and display the angle on lcd",
        "fan speed based on temperature and show it on the oled",
        "servo and oled show the angle",
        "display two sensors on the oled, dht22 and ldr",
        "read potentiometer and show value on oled and serial monitor",
        "pir sensor, buzzer and led alarm",
        "burglar alarm with pir, buzzer and lcd",
        "door lock with keypad and servo",
    ]
    .into_iter()
    .filter_map(|wish| Some((format!("with a display: {wish}"), plan_made(&plan_in(wish)?, &mut Draft::on(on))?.code)))
    .collect();
    // Every cause that has a number, with that number on a display.
    for cause in pieces().cause.iter().filter(|cause| !cause.value.is_empty()) {
        let caused = Caused { cause, limit: None, back: None, upper: None, thing: "door".into(), held_for: None, pin: None, is_a_moment: false };
        let wish = Wish { caused: Some(caused), deeds: vec![Deed::of(Thing::Light { is_own: false }, Act::On)], ..Wish::default() };
        let plan = Plan::Wish(Box::new(wish), pieces().place.iter().position(|place| place.name == "on the OLED").map(|place| (place, What::Value)));
        programs.extend(plan_made(&plan, &mut Draft::on(on)).map(|made| (format!("{}: its number on a display", cause.name), made.code)));
    }
    programs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(question: &str) -> Option<Answer> {
        answer(question, boards::find("esp32-c3-supermini").unwrap())
    }

    #[test]
    fn a_display_stands_beside_everything_else() {
        for (question, title, pieces) in [
            (
                "show temperature on the oled and turn on a fan when it is above 30",
                "When it is hotter than 30 degrees, the fan runs, with the number on the OLED",
                &["Dht::dht22(", "let _ = write!(screen, \"{} C   \", climate.temperature);", "if degrees > 30 {\n        fan.high();"][..],
            ),
            ("turn on led when dark and show status on oled", "When it is dark, the light goes on, with the number on the OLED", &["write!(screen, \"light {}   \", bright);", "board.led.on();"][..]),
            ("buzzer alarm when gas is detected and show warning on oled", "When there is gas, it beeps, and it says so on the OLED", &["screen.print(\"Warning\");", "buzzer.beep();"][..]),
            (
                "turn on the led and show ON in the oled when button is pressed",
                "When the button is pressed, the light goes on or off, and it says so on the OLED",
                &["board.led.toggle();", "is_on = !is_on;", "screen.print(\"ON\");"][..],
            ),
            ("control servo with potentiometer and display the angle on lcd", "The knob sets where the servo stands, and the number stands on the LCD", &["servo.turn_to(amount * 180 / 1000, 20);", "write!(screen, \"{} degrees   \", amount * 180 / 1000);"][..]),
            ("show the servo angle on the oled while i turn a potentiometer", "The knob sets where the servo stands, and the number stands on the OLED", &["knob.kilo()", "{} degrees"][..]),
            ("potentiometer moves the servo and the oled shows how many degrees", "The knob sets where the servo stands, and the number stands on the OLED", &["{} degrees"][..]),
            ("servo and oled show the angle", "The servo turns, and its angle stands on the OLED", &["for angle in [0, 45, 90, 135, 180, 90] {"][..]),
            ("servo and oled", "The servo turns, and its angle stands on the OLED", &["write!(screen, \"{} degrees   \", angle);"][..]),
            ("ultrasonic sensor with oled showing the cm", "The distance on the OLED", &["let Some(distance) = sonar.distance_cm()"][..]),
            ("show temperature on lcd and humidity on the second row", "The temperature and the humidity on the LCD", &["write!(screen, \"{} C   \", climate.temperature);", "screen.go_to(0, 1);\n    let _ = write!(screen, \"{} %   \", climate.humidity);"][..]),
            ("close the curtain with a servo when it gets bright and show it on the oled", "When it is bright, the curtain shuts, with the number on the OLED", &["servo.turn_to(0, 500);"][..]),
            ("lock that opens with a code from a keypad using a servo", "When the right code is typed on the keypad, the servo turns", &["Keypad::new("][..]),
            ("display two sensors on the oled, dht22 and ldr", "The temperature, the humidity and the light on the OLED", &["Dht::dht22(", "board.analog(ANALOG)", "screen.go_to(0, 2);"][..]),
            ("read potentiometer and show value on oled and serial monitor", "The knob on the OLED and in the Serial tab", &["println!(\"knob {} %\", percent);", "write!(screen, \"knob {} %   \", percent);"][..]),
            ("pir sensor, buzzer and led alarm", "When somebody moves, it beeps, and the LED goes on", &["Buzzer::new(", "Light::at("][..]),
            ("burglar alarm with pir, buzzer and lcd", "When somebody moves, it beeps, and it says so on the LCD", &["Lcd::new(&bus)", "motion.is_high()"][..]),
            ("door lock with keypad and servo", "When the right code is typed on the keypad, the servo turns", &["Keypad::new(", "Servo::new("][..]),
            ("press the button to turn on the relay and show it on the lcd", "When the button is pressed, the relay goes on or off, and it says so on the LCD", &["screen.print(\"Relay on\");"][..]),
            (
                "relay on when temperature is above 35 and off when below 30",
                "When it is hotter than 35 degrees, the relay goes on, and off again below 30",
                &["if degrees > 35 {\n        relay.high();\n    } else if degrees < 30 {\n        relay.low();"][..],
            ),
            ("heater on below 18 degrees and off above 22", "When it is colder than 18 degrees, the heater goes on, and off again above 22", &["if degrees < 18 {", "} else if degrees > 22 {"][..]),
            ("temperature controlled fan with oled display", "When it is hotter than 30 degrees, the fan runs, with the number on the OLED", &["climate.temperature"][..]),
            ("soil moisture with relay pump and lcd", "When the soil is dry, the pump runs, with the number on the LCD", &["write!(screen, \"soil {} %   \", percent);"][..]),
            ("smart parking with servo ir sensor and oled", "When something is in front of the IR sensor, the servo turns, and it says so on the OLED", &["sensor.is_low()", "screen.print(\"Something there\");"][..]),
            ("fan that starts at 30 degrees and the lcd shows the temperature", "When it is hotter than 30 degrees, the fan runs, with the number on the LCD", &["Lcd::new("][..]),
            ("make a program that reads a dht11 and moves a servo when temperature is above 30", "When it is hotter than 30 degrees, the servo turns", &["Dht::dht11("][..]),
            ("read the dht22 and switch on a relay above 28 degrees", "When it is hotter than 28 degrees, the relay goes on", &["degrees > 28"][..]),
            ("ultrasonic distance with buzzer that beeps faster when closer", "The distance sets how fast it beeps", &["buzzer.tone(2000, 40);"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
    }

    #[test]
    fn a_sentence_without_a_display_is_cut_as_it_was() {
        let cut = |said: &str| pieces_of(said).into_iter().map(|(joint, piece)| format!("{joint}[{piece}]")).collect::<String>();
        assert_eq!(cut("turn on the led and show ON in the oled when button is pressed"), "[turn on the led] and [show ON in the oled] when [button is pressed]");
        assert_eq!(cut("pir, buzzer and led"), "[pir], [buzzer] and [led]");
        for question in ["what is the difference between an oled and an lcd", "my oled and the servo do not work", "oled and lcd"] {
            assert!(plan_in(question).is_none(), "{question}");
        }
    }
}
