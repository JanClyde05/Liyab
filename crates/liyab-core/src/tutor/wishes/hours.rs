//! At an hour of the day: "turn the relay on at five pm", "water the plants at six every day", "the lamp on from 7 pm to 6 am".
//!
//! Round 24, 27 December 2026. A board alone does not know what time it is, so a clock with a coin cell stands beside it. What is
//! done at an hour is done once, when its first minute begins. What lasts from one hour to another is on in between.

use super::*;

/// A time of day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Hour {
    hour: u8,
    minute: u8,
}

impl Hour {
    fn minutes(self) -> u32 {
        u32::from(self.hour) * 60 + u32::from(self.minute)
    }

    fn said(self) -> String {
        format!("{}:{:02}", self.hour, self.minute)
    }
}

pub(super) struct Daily {
    from: Hour,
    until: Option<Hour>,
    deeds: Vec<Deed>,
    times: Times,
    /// What was taken for granted about the hour.
    told: String,
}

/// The parts of a day that name an hour by themselves.
const PARTS: [(&str, u8); 6] = [("noon", 12), ("midnight", 0), ("morning", 7), ("evening", 19), ("afternoon", 15), ("night", 22)];

/// An hour that begins at this word: "5 pm", "17 30", "noon". Gives the hour, how many words it takes, and whether nothing about it was
/// guessed.
fn hour_at(words: &[String], at: usize) -> Option<(Hour, usize, bool)> {
    let word = words.get(at)?;
    if let Some((_, hour)) = PARTS.iter().take(2).find(|(name, _)| name == word) {
        return Some((Hour { hour: *hour, minute: 0 }, 1, true));
    }
    let whole = |at: usize| words.get(at).and_then(|word| number(word)).filter(|value| value.fract() == 0.0).map(|value| value as u32);
    let hour = whole(at).filter(|hour| *hour <= 24)?;
    let minute = words.get(at + 1).filter(|word| word.len() == 2).and_then(|_| whole(at + 1)).filter(|minute| *minute < 60);
    let mut used = 1 + usize::from(minute.is_some());
    let half = words.get(at + used).map(String::as_str);
    let hour = match half {
        Some("am") => if hour == 12 { 0 } else { hour },
        Some("pm") => if hour < 12 { hour + 12 } else { hour },
        _ => hour,
    };
    used += usize::from(matches!(half, Some("am" | "pm" | "oclock")));
    let is_sure = matches!(half, Some("am" | "pm")) || minute.is_some() || hour > 12;
    Some((Hour { hour: (hour % 24) as u8, minute: minute.unwrap_or(0) as u8 }, used, is_sure))
}

pub(super) fn daily_in(question: &str) -> Option<Daily> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut words = words_in(&question.replace("o'clock", "oclock").replace("a.m.", "am").replace("p.m.", "pm"));
    if words.len() > 24 || has(REFUSED, &words) || has("when while ago", &words) || words.first().is_some_and(|first| is_in(first, "is are will was has my what how")) {
        return None;
    }
    // "Every day", "daily": each hour comes round once a day by itself.
    while let Some(at) = words.windows(3).position(|three| three[0] == "every" && three[1] == "24" && three[2] == "hours") {
        words.drain(at..at + 3);
    }
    // "17:30" is an hour wherever it stands. "12 34" are two numbers.
    let has_a_colon = question.as_bytes().windows(3).any(|three| three[0].is_ascii_digit() && three[1] == b':' && three[2].is_ascii_digit());
    let mut told = String::new();
    // "Every morning at 8": the part of the day says which half is meant.
    let part = words.iter().position(|word| PARTS.iter().skip(2).any(|(name, _)| name == word));
    let of_the_day = part.map(|at| words[at].clone());
    if let Some(at) = part {
        let from = (0..at).rev().take_while(|before| is_in(&words[*before], "every each in the at this")).last().unwrap_or(at);
        words.drain(from..=at);
    }
    let mut found: Vec<Hour> = Vec::new();
    let mut lead = String::new();
    let mut at = 0;
    while at < words.len() {
        // "At exactly noon": the small words go with the hour, and so does what leads to it. "Turn the servo to 10" names none.
        let fillers = words[..at].iter().rev().take_while(|word| is_in(word, "exactly sharp around about precisely just only")).count();
        let before = (at - fillers).checked_sub(1).map_or("", |at| words[at].as_str()).to_string();
        let leads = is_in(&before, if found.is_empty() { "at from between after by past every each" } else { "and to until at" });
        let Some((mut hour, used, is_sure)) = hour_at(&words, at) else {
            at += 1;
            continue;
        };
        let is_sure = is_sure && (hour.minute == 0 || has_a_colon || is_in(&words[at + used - 1], "am pm oclock") || leads);
        // "Stop after 5" may be five of anything.
        let leads = leads && (is_sure || is_in(&before, "at from between and to until"));
        // "For 10 minutes", "3 times", "20 seconds" are no hours, and "at 30 degrees" is none.
        let behind = words.get(at + used).map_or("", String::as_str);
        let is_a_measure = unit_of_time(behind, true).is_some() || is_in(behind, "times time x degrees degree percent cm hz volts v");
        let is_an_hour = !is_a_measure && (is_sure || leads);
        if !is_an_hour {
            at += 1;
            continue;
        }
        if !is_sure && hour.hour < 12 {
            match of_the_day.as_deref() {
                Some("evening" | "afternoon" | "night") => hour.hour += 12,
                Some(_) => {}
                None => told = format!("{} is taken for the morning here. For the evening write {}.", hour.said(), hour.hour + 12),
            }
        }
        // "At noon and midnight" are two hours, and nothing lasts from the one to the other.
        if found.len() == 1 && before == "and" && !is_in(&lead, "between from") {
            return None;
        }
        if found.is_empty() {
            lead.clone_from(&before);
        } else if hour.hour > 12 {
            // "From 7 to 19" leaves nothing open.
            told.clear();
        }
        found.push(hour);
        let from = at - fillers - usize::from(leads);
        words.drain(from..at + used);
        at = from;
    }
    if found.is_empty() {
        let (name, hour) = PARTS.iter().find(|(name, _)| of_the_day.as_deref() == Some(name))?;
        // "At night" is said for the dark as well, and there the light sensor is asked.
        if *name == "night" {
            return None;
        }
        told = format!("Which hour the {name} is you did not say: {hour} stands here.");
        found.push(Hour { hour: *hour, minute: 0 });
    }
    let until = match (found.len(), lead.as_str()) {
        (2, _) => Some(found[1]),
        // "After ten pm" goes on until somebody says when it ends.
        (1, "after" | "past" | "from") => {
            told = "Until when you did not say: 6 in the morning stands here.".into();
            Some(Hour { hour: 6, minute: 0 })
        }
        (1, _) => None,
        _ => return None,
    };
    let times = take_times(&mut words)?;
    let deeds = deeds_in(&words, false)?;
    if deeds.iter().any(|deed| matches!(deed.act, Act::Both | Act::Toggle)) {
        return None;
    }
    let lasts_all_the_time = until.is_some();
    let takes_time = deeds.iter().any(|deed| matches!(deed.thing, Thing::Shown { .. }));
    let acts_only = deeds.iter().all(|deed| deed.act == Act::Once);
    let has_other_times = times.every.is_some() || times.after.is_some() || (lasts_all_the_time && times != Times::default());
    if has_other_times || takes_time || (lasts_all_the_time && acts_only) || until == Some(found[0]) || (times.count.is_some() && !acts_only) {
        return None;
    }
    Some(Daily { from: found[0], until, deeds, times, told })
}

pub(super) fn daily_made(daily: &Daily, draft: &mut Draft) -> Option<Made> {
    let Daily { from, until, deeds, times, told } = daily;
    let clock = pieces().reading.iter().find(|reading| reading.name == "the time")?;
    draft.take(&clock.setup, &clock.part, &clock.short, clock.bus);
    draft.say(&clock.told);
    draft.say(told);
    let acts_only = deeds.iter().all(|deed| deed.act == Act::Once);
    let is_off = deeds.iter().any(|deed| deed.act == Act::Off);
    let restarts = deeds.iter().any(|deed| deed.thing == Thing::Restart);
    let lines: Vec<Lines> = deeds.iter().map(|deed| lines_of(deed, times, "it is time", draft)).collect();
    let on = joined(&lines.iter().map(|line| line.on.clone()).collect::<Vec<_>>());
    let off = joined(&lines.iter().map(|line| line.off.clone()).collect::<Vec<_>>());
    let does = lines.iter().map(|line| line.said.as_str()).collect::<Vec<_>>().join(", and ");
    let (so, else_so) = if is_off { (off.clone(), on.clone()) } else { (on.clone(), off.clone()) };
    let is_slow = lines.iter().any(|line| line.is_slow);
    let mut before = Vec::new();
    let (test, body, title) = if let Some(until) = until {
        let (first, last) = (from.minutes(), until.minutes());
        let is_whole = from.minute == 0 && until.minute == 0;
        let (value, first, last) = if is_whole { ("now.hour", u32::from(from.hour), u32::from(until.hour)) } else { ("minutes", first, last) };
        let test = if first < last { format!("({first}..{last}).contains(&{value})") } else { format!("{value} >= {first} || {value} < {last}  // over midnight") };
        let minutes = if is_whole { String::new() } else { "let minutes = u32::from(now.hour) * 60 + u32::from(now.minute);".into() };
        let title = format!("From {} to {}, {does}", from.said(), until.said());
        let body = if is_slow {
            before.push("let mut was_time = false;".to_string());
            if is_off {
                before.insert(0, on.clone());
            }
            format!("if is_time && !was_time {{\n{}}} else if !is_time && was_time {{\n{}}}\nwas_time = is_time;", moved_in(&so, 1), moved_in(&else_so, 1))
        } else {
            format!("if is_time {{\n{}}} else {{\n{}}}", moved_in(&so, 1), moved_in(&else_so, 1))
        };
        (joined(&[minutes, let_be(&test)]), body, title)
    } else {
        // What is switched off at an hour was on before it.
        if is_off {
            before.push(on.clone());
        } else if !acts_only && times.lasts.is_none() {
            draft.say("It stays on after that. To end it, say until when, such as: from 17 to 22.");
        }
        before.push("let mut was_time = false;".to_string());
        let done = match times.lasts {
            _ if restarts => joined(&["wait_ms(60_000);  // the minute has to be over, or it would begin again at once".into(), so]),
            Some(lasts) if !acts_only => joined(&[so, wait(lasts), else_so]),
            _ => so,
        };
        let length = times.lasts.map(|lasts| format!(" for {}", as_said(lasts))).unwrap_or_default();
        let counted = times.count.filter(|_| acts_only).map(|count| format!(" {count} times").replace(" 1 times", " once")).unwrap_or_default();
        let body = format!("if is_time && !was_time {{  // the minute has just begun\n{}}}\nwas_time = is_time;", moved_in(&done, 1));
        let test = format!("now.hour == {} && now.minute == {}", from.hour, from.minute);
        (let_be(&test), body, format!("At {}, {does}{length}{counted}", from.said()))
    };
    let mut code = draft.setup.clone();
    code.extend(before.into_iter().filter(|line| !line.is_empty()));
    let round = joined(&[format!("if let Some(now) = clock.time() {{\n{}}}", moved_in(&joined(&[test, body]), 1)), wait(1000)]);
    code.push(format!("loop {{\n{}}}", moved_in(&round, 1)));
    Some(Made { title, voice: "wish-hour", code: code.join("\n"), lesson: &clock.lesson })
}

/// "let is_time = this;", with a word that stands behind it at the end of the line.
fn let_be(test: &str) -> String {
    match test.split_once("  // ") {
        Some((test, word)) => format!("let is_time = {test};  // {word}"),
        None => format!("let is_time = {test};"),
    }
}

/// One program of each kind, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    [
        "turn on the relay at five pm",
        "run the pump at 6 am for 10 seconds",
        "beep three times at noon",
        "switch the pump off at midnight",
        "restart the board at midnight",
        "turn on the red led from 7 pm to 6 am",
        "turn on the fan from 9 30 to 17 15",
        "fade the light from 8 pm to 10 pm",
    ]
    .into_iter()
    .filter_map(|wish| Some((wish.to_string(), daily_made(&daily_in(wish)?, &mut Draft::on(on))?.code)))
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clock_says_when() {
        let on = |question: &str| answer(question, boards::find("esp32-c3-supermini").unwrap());
        for (question, title, pieces) in [
            ("turn relay on at five pm", "At 17:00, the relay goes on", &["Ds3231::new(&bus)", "let is_time = now.hour == 17 && now.minute == 0;", "if is_time && !was_time {", "relay.high();"][..]),
            ("water the plants at six every day", "At 6:00, the pump runs", &["now.hour == 6 && now.minute == 0"][..]),
            ("start the coffee maker each morning", "At 7:00, the machine runs", &["let mut machine = board.output(PIN_A);"][..]),
            ("run the motor for five seconds every morning", "At 7:00, the motor runs for 5 seconds", &["motor.high();\n            wait_ms(5000);\n            motor.low();"][..]),
            ("water the plant every morning at eight", "At 8:00, the pump runs", &["now.hour == 8"][..]),
            ("turn on the relay at 7:30 pm", "At 19:30, the relay goes on", &["now.hour == 19 && now.minute == 30"][..]),
            ("beep once at exactly noon today", "At 12:00, it beeps once", &["buzzer.beep();"][..]),
            ("switch the pump off at midnight", "At 0:00, the pump stops", &["pump.high();\nlet mut was_time = false;", "pump.low();"][..]),
            ("please make esp32 reboot every midnight", "At 0:00, the board restarts", &["wait_ms(60_000);", "restart();"][..]),
            ("turn on the hallway lights after ten pm", "From 22:00 to 6:00, the lamp goes on", &["now.hour >= 22 || now.hour < 6;"][..]),
            ("turn the lamp on from 7 to 19", "From 7:00 to 19:00, the light goes on", &["let is_time = (7..19).contains(&now.hour);", "} else {\n            board.led.off();"][..]),
            ("turn on the fan between 9:30 and 17:15", "From 9:30 to 17:15, the fan runs", &["let minutes = u32::from(now.hour) * 60 + u32::from(now.minute);", "(570..1035).contains(&minutes)"][..]),
        ] {
            let told = on(question).unwrap_or_else(|| panic!("{question}: nothing"));
            assert_eq!(told.title, title, "{question}");
            for piece in pieces {
                assert!(told.more.contains(piece), "{question}: {piece}\n{}", told.more);
            }
        }
        for question in ["turn on the light at 80 percent", "turn on the fan at 30 degrees", "what time is it at noon", "turn the servo at 90", "run the pump for 5 minutes at 3 volts", "the relay turns on at five pm but not off"] {
            let title = on(question).map(|told| told.title).unwrap_or_default();
            assert!(!title.contains(':'), "{question}: {title}");
        }
        // At night means the dark, and a light sensor knows that.
        assert_eq!(on("turn on the light at night").unwrap().title, "When it is dark, the light goes on");
    }
}
