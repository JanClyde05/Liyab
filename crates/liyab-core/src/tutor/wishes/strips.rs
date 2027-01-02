//! What a strip of colored lights shall show: "a rainbow on the neopixels", "a running light in blue on 30 leds".
//!
//! Round 28, 30 December 2026. Of forty things a student would ask of a WS2812 strip twelve got help, because the libraries had no
//! word for one. Now there is `Strip`, and the effects stand once each in `answers/strips.toml`. Here the wish is read: which of
//! them it is, how many lights there are, in which color and on which pin. As with every wish, a program is given only where each
//! word is known. "When it gets dark" and "with a knob" are read where they are read for everything else: a strip is one more thing
//! that goes on (`wishes.rs`), and one more that can be set to more and less (`answers/wishes.toml`).

use super::*;

/// What a strip can show, as it stands in the file. The words for each part of it stand at its head.
#[derive(Deserialize)]
struct Effect {
    name: String,
    title: String,
    ways: String,
    #[serde(default)]
    unless: String,
    #[serde(default)]
    beside: String,
    #[serde(default)]
    color: String,
    #[serde(default)]
    other: String,
    /// Two colors have to be said, or it is another effect.
    #[serde(default)]
    wants_two: bool,
    #[serde(default)]
    lights: Option<u32>,
    #[serde(default)]
    pace: u32,
    #[serde(default)]
    alone: String,
    #[serde(default)]
    needs: String,
    #[serde(default)]
    short: String,
    #[serde(default)]
    setup: String,
    #[serde(default)]
    takes_which: bool,
    #[serde(default)]
    takes_time: bool,
    #[serde(default)]
    takes_percent: bool,
    lines: String,
    told: String,
    #[serde(default)]
    see: Vec<String>,
}

#[derive(Deserialize)]
struct Effects {
    effect: Vec<Effect>,
}

/// What a strip will look like while the program runs, for the window: one picture after another, and then from the beginning. Each
/// is seen for so many milliseconds, and has the lights from the first to the last, as red, green and blue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Show {
    pub pictures: Vec<(u32, Vec<[u8; 3]>)>,
}

/// The pictures of every effect. `tools/lia_strips.py` gets them by running each program with the `Strip` of the kit, so what is
/// shown is what the program does. In an effect that takes a color, red is the share of it, and blue that of the second one.
const PICTURES: &[u8] = include_bytes!("../../../answers/strips.bin");

fn effects() -> &'static [Effect] {
    static READ: OnceLock<Effects> = OnceLock::new();
    &READ.get_or_init(|| toml::from_str(include_str!("../../../answers/strips.toml")).expect("answers/strips.toml can be read")).effect
}

/// What such lights are called. "A neopixel" may be the one on the board, and more of them never are.
const STRIP: &str = "strip strips neopixels ws2811 ws2813 ws2815 sk6812 fastled ledstrip ledstrips";
const ONE_OR_MORE: &str = "neopixel ws2812 ws2812b addressable";
/// The lights on it.
const LIGHTS: &str = "led leds light lights pixel pixels lamp lamps";
/// A strip of another kind, where all lights have one color, and what is no strip at all.
const ANOTHER_KIND: &str = "5050 3528 5630 mosfet mosfets relay max7219 onboard built builtin oled lcd tft comic";
/// Words that may stand in every wish for a strip.
const AROUND: &str = "strip strips led leds light lights rgb colored coloured colorful digital individually individual addressable ring string neopixel neopixels ws2812 ws2812b ws2811 ws2813 \
    ws2815 sk6812 adafruit fastled library data pin din meter meters long effect effects animation display show shows with of and to on in at the whole entire full its for from has having number";
/// How the third light is called. In the file {which} is one less.
const PLACES: [(&str, u32); 20] = [
    ("first", 1), ("second", 2), ("third", 3), ("fourth", 4), ("fifth", 5), ("sixth", 6), ("seventh", 7), ("eighth", 8), ("ninth", 9), ("tenth", 10),
    ("1st", 1), ("2nd", 2), ("3rd", 3), ("4th", 4), ("5th", 5), ("6th", 6), ("7th", 7), ("8th", 8), ("9th", 9), ("10th", 10),
];
/// The library has room for so many, as `MOST_LIGHTS` in the kit says.
const MOST: u32 = 300;

/// Which light of the strip is meant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Which {
    /// Counted from 1, as people do.
    At(u32),
    Last,
}

/// A wish for a strip, as it was read.
pub(super) struct Wished {
    effect: &'static Effect,
    lights: Option<u32>,
    /// Places among the colors, in the order in which they are said.
    colors: Vec<usize>,
    which: Option<Which>,
    lasts: Option<u32>,
    every: Option<u32>,
    percent: Option<u32>,
    pace: Pace,
    pin: Option<u8>,
}

/// Whether the words speak of a strip of colored lights. On a board that has such a light itself, one neopixel is that one.
fn is_a_strip(words: &[String], has_its_own: bool) -> bool {
    // "A led ring", "a string of leds". To ring is what a bell does.
    let is_a_shape = |pair: &[String]| is_in(&pair[1], "ring rings") && (is_in(&pair[0], LIGHTS) || is_in(&pair[0], "rgb neopixel ws2812 ws2812b 12 16 24 60"));
    has(STRIP, words) || words.windows(2).any(is_a_shape) || (has(ONE_OR_MORE, words) && (!has_its_own || has("ring matrix panel leds lights pixels", words)))
}

/// The same where something sets it off: one neopixel that turns red at a press is the light of the board.
pub(super) fn is_named_in(words: &[String]) -> bool {
    is_a_strip(words, true) && !has(ANOTHER_KIND, words)
}

/// The colors of a wish with the places they are said at, each as its place among the colors. "Warm white" is one.
fn colors_in(words: &[String]) -> Vec<(usize, usize)> {
    let named = |some: &[String], in_one: bool| {
        pieces().color.iter().position(|color| color.ways.split('|').any(|way| way.contains(" + ") != in_one && is_said(way, some)))
    };
    let mut found = Vec::new();
    let mut at = 0;
    while at < words.len() {
        let pair = words.get(at..at + 2).and_then(|pair| named(pair, false));
        match pair.or_else(|| named(&words[at..at + 1], true)) {
            Some(color) => {
                found.push((at, color));
                at += if pair.is_some() { 2 } else { 1 };
            }
            None => at += 1,
        }
    }
    found
}

/// Takes "30 leds" and "strip of 60" out of the words. Nothing where two such numbers are said.
fn count_in(words: &mut Vec<String>) -> Option<Option<u32>> {
    let mut count = None;
    let mut at = 0;
    while at < words.len() {
        let value = number(&words[at]).filter(|value| value.fract() == 0.0 && (2.0..=1000.0).contains(value));
        let before = at.checked_sub(1).map_or("", |at| words[at].as_str());
        let farther = at.checked_sub(2).map_or("", |at| words[at].as_str());
        let mut behind = words[at + 1..].iter().filter(|word| !is_in(word, "rgb individually addressable colored ws2812 ws2812b"));
        let is_followed = behind.next().is_some_and(|next| is_in(next, LIGHTS) || is_in(next, STRIP) || is_in(next, ONE_OR_MORE) || next == "ring")
            || words.get(at + 1).is_some_and(|next| is_in(next, "ws2812 ws2812b"));
        // "Turn led 5 on" is one of them, and so is "light number 5".
        // And "light 8 ws2812" tells what to do with eight.
        let is_told = at == 1 && before == "light" && is_followed;
        let is_one_of_them = (is_in(before, LIGHTS) && !is_told) || (is_in(before, "number no nr") && is_in(farther, LIGHTS));
        let is_of_the_strip = is_in(before, "of with has") && (is_in(farther, STRIP) || is_in(farther, "ring long"));
        if let Some(value) = value.filter(|_| (is_followed || is_of_the_strip) && !is_one_of_them) {
            if count.replace(value as u32).is_some() {
                return None;
            }
            words.remove(at);
            continue;
        }
        at += 1;
    }
    Some(count)
}

/// The words without "5 volt", which is what such lights live on. Another voltage is that of another kind.
fn without_volts(words: &mut Vec<String>) -> Option<()> {
    let Some(at) = words.iter().position(|word| is_in(word, "v volt volts")) else { return Some(()) };
    let before = at.checked_sub(1).filter(|before| number(&words[*before]) == Some(5.0))?;
    words.drain(before..=at);
    Some(())
}

/// Takes "the third" and "number 5" out of the words. "Every third" is no single one.
fn which_in(words: &mut Vec<String>) -> Option<Which> {
    for at in 0..words.len() {
        let next = words.get(at + 1).map_or("", String::as_str);
        let before = at.checked_sub(1).map_or("", |at| words[at].as_str());
        if is_in(before, "every each") {
            continue;
        }
        let leads_to_one = next.is_empty() || is_in(next, "one led light pixel lamp neopixel of on in ws2812") || !colors_in(&[next.to_string()]).is_empty();
        if let Some((_, place)) = PLACES.iter().find(|(name, _)| *name == words[at]).filter(|_| leads_to_one) {
            words.remove(at);
            return Some(Which::At(*place));
        }
        if words[at] == "last" && leads_to_one {
            words.remove(at);
            return Some(Which::Last);
        }
        let value = number(&words[at]).filter(|value| value.fract() == 0.0 && (1.0..=300.0).contains(value));
        if let Some(value) = value.filter(|_| is_in(before, LIGHTS) || is_in(before, "number no nr")) {
            words.remove(at);
            return Some(Which::At(value as u32));
        }
    }
    None
}

/// Takes "50 percent" and "half" out of the words.
fn percent_in(words: &mut Vec<String>) -> Option<u32> {
    if let Some(at) = words.iter().position(|word| word == "percent") {
        let value = at.checked_sub(1).and_then(|before| number(&words[before])).filter(|value| (0.0..=100.0).contains(value))?;
        words.drain(at - 1..=at);
        return Some(value.round() as u32);
    }
    let is_of_the_brightness = has("brightness bright dim dimmed", words);
    let at = words.iter().position(|word| is_in(word, "half full maximum")).filter(|_| is_of_the_brightness)?;
    let half = words.remove(at) == "half";
    Some(if half { 50 } else { 100 })
}

/// What a strip shall show, where every word of the wish is known.
pub(super) fn strip_in(question: &str, board: &Board) -> Option<Wished> {
    if question.len() > 160 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let (mut words, pin) = pinned::apart(&words_in(question))?;
    without_volts(&mut words)?;
    // "Turn on a LED strip using a switch", "with a timer": something else has a part in it, and it is not to be lost.
    if words.windows(2).any(|pair| is_in(&pair[0], "a an the with using by") && is_in(&pair[1], "switch timer rtc")) {
        return None;
    }
    // "On and off" is one thing, and no strip that is on.
    if let Some(at) = words.windows(3).position(|three| three[0] == "on" && three[1] == "and" && three[2] == "off") {
        words.splice(at..at + 3, ["blinking".to_string()]);
    }
    let first = words.first().map(String::as_str).unwrap_or_default();
    let asks = is_in(first, "is are will was does did which my it only just") || (first == "how" && words.get(1).is_some_and(|second| is_in(second, "is are many much long fast does")));
    // "First WS2812 LED lights up green" tells what it does.
    let tells = words.windows(3).any(|three| (is_in(&three[0], LIGHTS) || is_in(&three[0], ONE_OR_MORE)) && three[1] == "lights" && is_in(&three[2], "up on"));
    if words.is_empty() || words.len() > 24 || asks || tells || has(REFUSED, &words) || has(ANOTHER_KIND, &words) {
        return None;
    }
    let has_its_own = board.led.is_some_and(|led| led.pixel);
    let is_named = is_a_strip(&words, has_its_own);
    let whole = words.clone();
    let lights = count_in(&mut words)?;
    let percent = percent_in(&mut words);
    let which = which_in(&mut words);
    let times = take_times(&mut words)?;
    if times.after.is_some() || times.count.is_some() || words.iter().any(|word| number(word).is_some_and(|value| value != 1.0)) {
        return None;
    }
    let pace = if has(QUICK, &words) { Pace::Quick } else if has(SLOW, &words) { Pace::Slow } else { Pace::Usual };
    let said = colors_in(&words);
    effects().iter().find_map(|effect| {
        let is_meant = is_said(&effect.ways, &whole) || (effect.takes_which && which.is_some()) || (effect.takes_percent && percent.is_some());
        let is_there = is_named || (!effect.alone.is_empty() && is_said(&effect.alone, &whole));
        if !is_meant || !is_there || has(&effect.unless, &whole) {
            return None;
        }
        // The colors that name the effect, as red and blue do for the police, are none that it shall take.
        let mut colors: Vec<usize> = said.iter().filter(|(at, _)| !belongs(&words[*at], &effect.ways, "") || !effect.color.is_empty()).map(|(_, color)| *color).collect();
        colors.dedup();
        let room = usize::from(!effect.color.is_empty()) + usize::from(!effect.other.is_empty());
        let is_a_color = |at: usize| said.iter().any(|(place, color)| *place == at || (*place + 1 == at && is_said(&pieces().color[*color].ways, &words[*place..=at]) && belongs(&words[at], &pieces().color[*color].ways, "")));
        let is_known = |(at, word): (usize, &String)| {
            is_a_color(at) || [ASK, AROUND, QUICK, SLOW].iter().any(|list| is_in(word, list)) || is_in(word, "one") || belongs(word, &effect.ways, &effect.beside)
        };
        let has_what_it_takes = (which.is_none() || effect.takes_which)
            && (percent.is_none() || effect.takes_percent)
            && (times.lasts.is_none() || effect.takes_time)
            && (times.every.is_none() || effect.pace > 0)
            && (!effect.wants_two || colors.len() == 2)
            && colors.len() <= room;
        (has_what_it_takes && words.iter().enumerate().all(is_known)).then(|| Wished { effect, lights, colors, which, lasts: times.lasts, every: times.every, percent, pace, pin })
    })
}

/// A color as it stands in a program: "255, 0, 0".
fn written(color: &follows::Color) -> String {
    format!("{}, {}, {}", color.red, color.green, color.blue)
}

fn color_named(name: &str) -> Option<&'static follows::Color> {
    pieces().color.iter().find(|color| color.name == name)
}

/// The lines that make a strip. An effect that says itself how bright it is needs no line for it.
fn setup_of(lights: u32, says_how_bright: bool) -> String {
    let made = format!("const LIGHTS: usize = {lights};  // how many lights your strip has\nlet mut strip = Strip::new({{1}}, LIGHTS);");
    if says_how_bright { made } else { format!("{made}\nstrip.brightness(20);  // of 100: they are strong lights") }
}

/// Takes the strip into a program: its lines, its wires, and what there is to say of so many lights.
fn take_strip(draft: &mut Draft, lights: Option<u32>, usual: u32, says_how_bright: bool, pin: Option<u8>) {
    let many = lights.unwrap_or(usual).min(MOST);
    let own_supply = ["DIN: PIN_A, through 330 ohms", "5V: to the plus of a supply of 5 volts", "GND: GND, with the minus of that supply"].map(str::to_string);
    let legs: &[String] = if many > 10 { &own_supply } else { &[] };
    draft.take_at(&setup_of(many, says_how_bright), "WS2812 strip", "strip", false, legs, pin);
    if lights.is_none() {
        draft.say(&format!("How many lights there are you did not say: put your number in the place of {many}."));
    }
    if lights.is_some_and(|lights| lights > MOST) {
        draft.say(&format!("One strip of the library has room for {MOST} lights. For more, cut it in two, and make two strips on two pins."));
    }
    if many > 10 {
        // 60 milliamps for each, in tenths of an ampere.
        let tenths = (many * 60).div_ceil(100);
        draft.say(&format!("{many} lights in full white take {}.{} amperes, so they want a supply of 5 volts of their own.", tenths / 10, tenths % 10));
    }
}

pub(super) fn strip_made(wished: &Wished, draft: &mut Draft) -> Made {
    let Wished { effect, lights, colors, which, lasts, every, percent, pace, pin } = wished;
    let which = which.unwrap_or(Which::At(1));
    // "The twentieth light" is on a strip that has as many.
    let least = if let Which::At(place) = which { place } else { 1 };
    let usual = effect.lights.unwrap_or(8).max(least);
    take_strip(draft, *lights, usual, effect.lines.contains("strip.brightness("), *pin);
    if !effect.needs.is_empty() {
        draft.take(&effect.setup, &effect.needs, &effect.short, effect.setup.contains("&bus"));
    }
    draft.say(&effect.told);
    draft.notes.extend(effect.see.iter().map(String::as_str));
    let (color, other) = colors_of(effect, colors);
    let wait = wait_of(effect, *every, *pace);
    draft.on_a_strip = show_of_a_wish(wished);
    let place = match which {
        Which::At(place) => (place - 1).to_string(),
        Which::Last => "LIGHTS - 1".to_string(),
    };
    let name_of = |color: Option<&follows::Color>| color.map_or("", |color| color.name.as_str()).to_string();
    let filled = |text: &str| {
        text.replace("{color}", &color.map(written).unwrap_or_default())
            .replace("{other}", &other.map(written).unwrap_or_default())
            .replace("{name}", &name_of(color))
            .replace("{second}", &name_of(other))
            .replace("{wait}", &counted_out(wait))
            .replace("{which}", &place)
            .replace("{percent}", &percent.unwrap_or(20).to_string())
            .replace("{lasts}", &counted_out(lasts.unwrap_or(60_000)))
    };
    let mut code = draft.setup.clone();
    code.push(filled(effect.lines.trim_end()));
    Made { title: capital(&filled(&effect.title)), voice: "wish-strip", code: code.join("\n"), lesson: "a-strip-of-lights" }
}

/// The pictures of an effect as they were recorded, and whether they stand for the shares of its colors.
fn recorded(name: &str) -> Option<(bool, Show)> {
    let mut left = PICTURES.get(8..)?;
    let mut take = |many: usize| -> Option<&'static [u8]> {
        let (taken, rest) = left.split_at_checked(many)?;
        left = rest;
        Some(taken)
    };
    let two = |bytes: &[u8]| u32::from(u16::from_le_bytes([bytes[0], bytes[1]]));
    for _ in 0..take(1)?[0] {
        let long = usize::from(take(1)?[0]);
        let is_it = take(long)? == name.as_bytes();
        let [is_of_colors, lights] = *take(2)? else { return None };
        let many = two(take(2)?) as usize;
        let pictures = take(many * (2 + 3 * usize::from(lights)))?;
        if is_it {
            let one = |bytes: &[u8]| (two(bytes), bytes[2..].chunks_exact(3).map(|light| [light[0], light[1], light[2]]).collect());
            return Some((is_of_colors == 1, Show { pictures: pictures.chunks_exact(2 + 3 * usize::from(lights)).map(one).collect() }));
        }
    }
    None
}

/// The strip as it will shine in one of the effects, in colors of its own or in those that are handed over.
fn shown_as(name: &str, color: Option<&follows::Color>, other: Option<&follows::Color>) -> Option<Show> {
    let (is_of_colors, mut show) = recorded(name)?;
    if is_of_colors {
        let parts = |color: Option<&follows::Color>| color.map_or([0; 3], |color| [color.red, color.green, color.blue]);
        let (one, two) = (parts(color), parts(other));
        let mixed = |share: &[u8; 3]| [0, 1, 2].map(|part| ((u32::from(one[part]) * u32::from(share[0]) + u32::from(two[part]) * u32::from(share[2])) / 255).min(255) as u8);
        for (_, lights) in &mut show.pictures {
            lights.iter_mut().for_each(|light| *light = mixed(light));
        }
    }
    Some(show)
}

/// The same for whoever has no wish read: the card of the strip shows a rainbow.
pub(crate) fn show_of(name: &str) -> Option<Show> {
    let effect = effects().iter().find(|effect| effect.name == name)?;
    shown_as(name, color_named(&effect.color), color_named(&effect.other))
}

/// What the strip of a wish will look like, in its colors and at its pace.
fn show_of_a_wish(wished: &Wished) -> Option<Show> {
    let Wished { effect, colors, which, every, percent, pace, .. } = wished;
    let (color, other) = colors_of(effect, colors);
    let mut show = shown_as(&effect.name, color, other)?;
    if let Some(which) = which {
        // The one that was asked for, or the last where more stand on the strip than are drawn.
        for (_, lights) in &mut show.pictures {
            let last = lights.len().saturating_sub(1);
            let place = if let Which::At(place) = which { (*place as usize - 1).min(last) } else { last };
            let lit = lights.iter().copied().find(|light| *light != [0; 3]).unwrap_or_default();
            lights.iter_mut().enumerate().for_each(|(at, light)| *light = if at == place { lit } else { [0; 3] });
        }
    }
    if let Some(percent) = percent {
        // The eye takes half of the light for almost all of it, and a screen shows it by numbers: so it is dimmed a little less.
        let share = |part: u8| (u32::from(part) * (percent * 3 + 100) / 400) as u8;
        show.pictures.iter_mut().for_each(|(_, lights)| lights.iter_mut().for_each(|light| *light = if *percent == 0 { [0; 3] } else { light.map(share) }));
    }
    let wait = wait_of(effect, *every, *pace);
    if effect.pace > 0 {
        show.pictures.iter_mut().for_each(|(length, _)| *length = (*length * wait / effect.pace).clamp(10, 60_000));
    }
    Some(show)
}

/// The colors of an effect: those of the wish, and for the rest its own.
fn colors_of(effect: &Effect, said: &[usize]) -> (Option<&'static follows::Color>, Option<&'static follows::Color>) {
    let at = |place: usize| said.get(place).map(|color| &pieces().color[*color]);
    let color = at(0).or_else(|| color_named(&effect.color));
    // Two colors that are the same are no two, as in "two halves, one of them blue".
    let other = at(1).or_else(|| color_named(&effect.other));
    (color, other.filter(|other| color.is_none_or(|color| color.name != other.name)).or_else(|| color_named(&effect.color)))
}

/// How long the wait in the lines of an effect is. "Blink every second" is on and off again within it.
fn wait_of(effect: &Effect, every: Option<u32>, pace: Pace) -> u32 {
    match (every, pace) {
        (Some(every), _) => if effect.lines.matches("{wait}").count() > 1 { every / 2 } else { every },
        (None, Pace::Quick) => (effect.pace / 3).max(10),
        (None, Pace::Usual) => effect.pace,
        (None, Pace::Slow) => effect.pace * 3,
    }
}

/// "Turn on the led strip", "light the strip up in red", "blink the neopixels": what a strip is told where something sets it off.
pub(super) fn deed_of(words: &[String]) -> Option<Deed> {
    if !is_named_in(words) {
        return None;
    }
    let said = colors_in(words);
    let is_a_color = |word: &String| said.iter().any(|(_, color)| belongs(word, &pieces().color[*color].ways, ""));
    let knows = |lists: &[&str]| words.iter().all(|word| is_in(word, ASK) || is_a_color(word) || lists.iter().any(|list| is_in(word, list)));
    if said.len() > 1 || words.iter().any(|word| number(word).is_some_and(|value| value != 1.0)) {
        return None;
    }
    let white = pieces().color.iter().position(|color| color.name == "warm white").unwrap_or(0);
    let color = said.first().map_or(white, |(_, color)| *color);
    if has(BLINK, words) {
        let pace = if has(QUICK, words) { Pace::Quick } else if has(SLOW, words) { Pace::Slow } else { Pace::Usual };
        return knows(&[AROUND, BLINK, QUICK, SLOW, "all"]).then(|| Deed::of(Thing::Strip { color, blinks: Some(pace) }, Act::Once));
    }
    const TURNS: &str = "all turn turns up down go goes change changes become becomes shine shines glow glows color colors set every";
    let is_off = has("off dark black clear", words) || has("stop stops disable", words);
    let is_both = has(BOTH, words) && has("toggle toggles control controls controlled controlling", words);
    let is_on = !said.is_empty() || has("on light lights up lit glow glows shine shines start starts activate activates enable enables", words);
    let act = match (is_off, is_both, is_on) {
        (true, false, _) => Act::Off,
        (false, true, _) => Act::Toggle,
        (false, false, true) => Act::On,
        _ => return None,
    };
    knows(&[AROUND, TURNS, ON, OFF, BOTH, "dark black clear"]).then(|| Deed::of(Thing::Strip { color, blinks: None }, act))
}

/// "Change the color of the strip when I press the button": the next one in a row of colors, or any.
pub(super) fn next_color(is_random: bool, pin: Option<u8>, draft: &mut Draft) -> Lines {
    take_strip(draft, None, 8, false, pin);
    let once = |line: &str, said: &str| Lines { on: line.to_string(), off: String::new(), toggle: String::new(), said: said.to_string(), is_slow: false };
    if is_random {
        return once("let (red, green, blue) = rainbow(random(360));  // any place on the circle of colors\nstrip.fill(red, green, blue);\nstrip.show();", "the strip takes any color");
    }
    draft.setup.push(ROW_OF_COLORS.into());
    once("let (red, green, blue) = COLORS[next];\nstrip.fill(red, green, blue);\nstrip.show();\nnext = (next + 1) % COLORS.len();  // behind the last comes the first", "the strip takes the next color")
}

/// The lines for a strip that something sets off.
pub(super) fn lines_of(color: usize, half: Option<u32>, flashes: u32, is_off: bool, pin: Option<u8>, draft: &mut Draft) -> Lines {
    let color = &pieces().color[color];
    take_strip(draft, None, 8, false, pin);
    let (on, off) = (format!("strip.fill({});  // red, green, blue\nstrip.show();", written(color)), "strip.clear();\nstrip.show();".to_string());
    if let Some(half) = half {
        let flash = format!("{on}\nwait_ms({half});\n{off}\nwait_ms({half});");
        let on = if flashes == 1 { flash } else { format!("for _ in 0..{flashes} {{\n{}}}", moved_in(&flash, 1)) };
        return Lines { on, off: String::new(), toggle: String::new(), said: "the strip blinks".into(), is_slow: false };
    }
    let toggle = format!("is_on = !is_on;\nif is_on {{\n    strip.fill({});  // red, green, blue\n}} else {{\n    strip.clear();\n}}\nstrip.show();", written(color));
    let said = if is_off { "the strip goes dark".to_string() } else { format!("the strip goes on in {}", color.name) };
    // It is sent once when something begins and once when it ends, and not in every round.
    Lines { on, off, toggle, said, is_slow: true }
}

fn plain(effect: &'static Effect) -> Wished {
    Wished { effect, lights: None, colors: Vec::new(), which: None, lasts: None, every: None, percent: None, pace: Pace::Usual, pin: None }
}

/// The effects for whoever runs them: the name of each, its lines, and where it takes colors the same in pure red and pure blue. From
/// those one reads how much of each color a light has.
pub(crate) fn to_run() -> Vec<(String, String, Option<String>)> {
    let place = |name: &str| pieces().color.iter().position(|color| color.name == name);
    let pure: Vec<usize> = ["red", "blue"].into_iter().filter_map(place).collect();
    let in_pure = |effect: &'static Effect| {
        let room = usize::from(!effect.color.is_empty()) + usize::from(!effect.other.is_empty());
        (room > 0).then(|| strip_made(&Wished { colors: pure[..room].to_vec(), ..plain(effect) }, &mut Draft::default()).code)
    };
    let mut programs: Vec<(String, String, Option<String>)> =
        effects().iter().map(|effect| (effect.name.clone(), strip_made(&plain(effect), &mut Draft::default()).code, in_pure(effect))).collect();
    // Some of them with all that can be said: sixty lights, the last of them, quickly.
    for effect in effects().iter().filter(|effect| effect.takes_which || effect.name == "back and forth") {
        let wished = Wished { lights: Some(60), colors: vec![0], which: Some(Which::Last), pace: Pace::Quick, ..plain(effect) };
        programs.push((format!("{} with all of it", effect.name), strip_made(&wished, &mut Draft::default()).code, None));
    }
    programs
}

/// Every effect once, for whoever builds them.
pub(super) fn every_kind(on: Option<Board>) -> Vec<(String, String)> {
    if on.is_some() {
        return effects().iter().map(|effect| (format!("strip: {}", effect.name), strip_made(&plain(effect), &mut Draft::on(on)).code)).collect();
    }
    to_run().into_iter().map(|(name, lines, _)| (format!("strip: {name}"), lines)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(board: &str, question: &str) -> Option<Answer> {
        answer(question, boards::find(board).unwrap())
    }

    fn told(question: &str) -> Answer {
        on("esp32-c3-supermini", question).unwrap_or_else(|| panic!("nothing for: {question}"))
    }

    #[test]
    fn a_strip_shows_what_was_asked_for() {
        for (question, title, pieces) in [
            ("rainbow effect on led strip", "A rainbow that runs along the strip", &["Strip::new(PIN_A, LIGHTS)", "rainbow((light * 360 / LIGHTS) as u32)", "strip.turn();"][..]),
            ("how to make a rainbow with neopixels", "A rainbow that runs along the strip", &["LIGHTS: usize = 8;"][..]),
            ("running light on a ws2812 strip with 30 leds", "A light that runs along the strip", &["LIGHTS: usize = 30;", "strip.color(0, 0, 0, 255);"][..]),
            ("running light in green on my led strip", "A light that runs along the strip", &["strip.color(0, 0, 255, 0);"][..]),
            ("knight rider effect with ws2812", "A light that runs back and forth", &[".chain((1..LIGHTS - 1).rev())", "strip.color(place, 255, 0, 0);"][..]),
            ("knight rider in blue on a 16 led strip", "A light that runs back and forth", &["LIGHTS: usize = 16;", "strip.color(place, 0, 0, 255);"][..]),
            ("light 8 ws2812 one by one", "One light after another, until all are on", &["LIGHTS: usize = 8;"][..]),
            ("make a led strip breathe", "The strip breathes", &["strip.fill(255, 150, 60);", "strip.brightness(percent);"][..]),
            ("fade led strip in and out", "The strip breathes", &["(0..=40).chain((0..40).rev())"][..]),
            ("light 8 ws2812 one by one", "One light after another, until all are on", &["LIGHTS: usize = 8;", "wait_ms(100);"][..]),
            ("color wipe", "One light after another, until all are on", &["strip.color(light, 0, 0, 255);"][..]),
            ("theater chase", "Every third light, moving on", &["step_by(3)"][..]),
            ("fire effect on led strip", "A fire on the strip", &["heat / 4"][..]),
            ("police lights on led strip", "Red and blue in turn", &["is_red_first = !is_red_first;"][..]),
            ("christmas lights effect", "Red and green in turn, and moving", &["light % 2 == 0"][..]),
            ("alternate yellow and blue on the led strip", "Yellow and blue in turn, and moving", &["strip.color(light, 255, 180, 0);", "strip.color(light, 0, 0, 255);"][..]),
            ("random colors on led strip", "A color of its own for each light, by chance", &["rainbow(random(360))"][..]),
            ("make the led strip twinkle", "Lights that sparkle", &["random(LIGHTS as u32) as usize"][..]),
            ("change the colors of the led strip slowly", "All lights together, through the colors", &["wait_ms(60);"][..]),
            ("gradient from red to blue on the strip", "From red at one end to blue at the other", &["([255, 0, 0], [0, 0, 255])", "(LIGHTS - 1)"][..]),
            ("fade the strip from green to violet", "The whole strip from green to violet and back", &["([0, 255, 0], [140, 0, 255])"][..]),
            ("set each led of the strip to a different color", "Each light in a color of its own", &["rainbow("][..]),
            ("turn the first led of the strip red", "One light of the strip in red", &["strip.color(0, 255, 0, 0);"][..]),
            ("turn on led number 5 of the strip in white", "One light of the strip in white", &["strip.color(4, 255, 255, 255);"][..]),
            ("make the last led of the strip green", "One light of the strip in green", &["strip.color(LIGHTS - 1, 0, 255, 0);"][..]),
            ("make the 20th led of the strip blue", "", &[][..]),
            ("turn off all leds of the strip", "The whole strip dark", &["strip.clear();", "strip.show();"][..]),
            ("turn the led strip blue", "The whole strip in blue", &["strip.fill(0, 0, 255);"][..]),
            ("turn on all leds of my strip", "The whole strip in blue", &["strip.fill("][..]),
            ("light up the neopixels in warm white", "The whole strip in warm white", &["strip.fill(255, 150, 60);"][..]),
            ("set the led strip to 50% brightness", "The brightness of the strip", &["strip.brightness(50);"][..]),
            ("blink the led strip", "The whole strip blinks", &["wait_ms(500);"][..]),
            ("turn the led strip on and off every second", "The whole strip blinks", &["wait_ms(500);"][..]),
            ("neopixel ring clock", "A clock on a ring of lights", &["LIGHTS: usize = 12;", "Ds3231::new(&bus)", "now.hour % 12"][..]),
            ("30 second countdown on the led strip", "A strip that empties as the time runs out", &["LASTS: u32 = 30_000;"][..]),
            ("first half red second half blue on led strip", "One half red, the other blue", &["light < LIGHTS / 2"][..]),
            ("change the led strip effect with a button", "Another pattern at each press", &["board.button.was_pressed()", "match pattern {"][..]),
            ("rainbow on led strip on pin 5", "A rainbow that runs along the strip", &["Strip::new(5, LIGHTS)"][..]),
        ] {
            if title.is_empty() {
                continue;
            }
            let answer = told(question);
            assert_eq!(answer.title, title, "{question}");
            for piece in pieces {
                assert!(answer.more.contains(piece), "{question}: no {piece} in\n{}", answer.more);
            }
            assert!(!answer.more.contains('{') || !answer.more.contains("{color}") && !answer.more.contains("{wait}"), "{question}: {}", answer.more);
            assert!(answer.put && answer.lesson == Some("a-strip-of-lights"), "{question}");
        }
    }

    #[test]
    fn many_lights_want_a_supply_of_their_own_and_have_an_end() {
        let few = told("rainbow on a strip of 8 leds");
        assert!(few.wires.iter().any(|wire| wire.to == "5V"), "{:?}", few.wires);
        assert!(!few.also.contains("supply of 5 volts") && !few.also.contains("did not say"), "{}", few.also);
        let many = told("rainbow on a strip of 60 leds");
        assert!(many.also.contains("60 lights in full white take 3.6 amperes"), "{}", many.also);
        assert!(!many.wires.iter().any(|wire| wire.to == "5V"), "{:?}", many.wires);
        let a_roll = told("rainbow on a strip of 300 leds");
        assert!(a_roll.more.contains("LIGHTS: usize = 300;") && !a_roll.also.contains("room for"), "{}", a_roll.also);
        let too_many = told("rainbow on a strip of 600 leds");
        assert!(too_many.more.contains("LIGHTS: usize = 300;") && too_many.also.contains("room for 300 lights"), "{}", too_many.also);
        assert!(told("rainbow on my led strip").also.contains("put your number in the place of 8"));
        // The room for them is that of the libraries.
        let parts = crate::project::kit_source("parts.rs").unwrap();
        assert!(parts.contains(&format!("MOST_LIGHTS: usize = {MOST};")));
    }

    #[test]
    fn a_strip_goes_with_what_sets_it_off_and_with_what_it_follows() {
        for (question, title, pieces) in [
            ("each press of the button changes the color of the strip", "When the button is pressed, the strip takes the next color", &["COLORS[next]"][..]),
            ("make a button that changes the color of the led strip", "When the button is pressed, the strip takes the next color", &["COLORS[next]"][..]),
            ("led strip parking sensor", "The distance sets how many lights of the strip are on", &["Ultrasonic::new"][..]),
            ("turn on the led strip when motion is detected", "When somebody moves, the strip goes on in warm white", &["strip.fill(255, 150, 60);", "strip.clear();"][..]),
            ("turn the led strip red when the door opens", "When the door is open, the strip goes on in red", &["strip.fill(255, 0, 0);"][..]),
            ("turn on the led strip when it is dark", "When it is dark, the strip goes on in warm white", &["strip.show();"][..]),
            ("blink the led strip when the button is pressed", "When the button is pressed, the strip blinks", &["wait_ms(200);"][..]),
            ("change the color of the led strip when i press the button", "When the button is pressed, the strip takes the next color", &["COLORS[next]", "strip.fill(red, green, blue);"][..]),
            ("change led strip color with potentiometer", "The knob sets the color of the strip", &["rainbow(240 - amount * 240 / 1000)"][..]),
            ("control the brightness of the led strip with a potentiometer", "The knob sets how bright the strip is", &["strip.brightness(amount / 10);"][..]),
            ("led strip that reacts to sound", "The sound sets how many lights of the strip are on", &["microphone.kilo()", "strip.color(light, red, green, blue);"][..]),
            ("vu meter with led strip", "The sound sets how many lights of the strip are on", &["for light in 0..lit {"][..]),
            ("show the temperature as a color on the led strip", "The temperature sets the color of the strip", &["Dht::dht22"][..]),
            ("show the distance as a bar on the led strip", "The distance sets how many lights of the strip are on", &["Ultrasonic::new"][..]),
        ] {
            let answer = told(question);
            assert_eq!(answer.title, title, "{question}");
            for piece in pieces {
                assert!(answer.more.contains(piece), "{question}: no {piece} in\n{}", answer.more);
            }
        }
    }

    #[test]
    fn what_is_no_wish_for_a_strip_is_left_alone() {
        let c3 = boards::find("esp32-c3-supermini").unwrap();
        for question in [
            "why does my led strip flicker",
            "the led strip does not light up",
            "what is a led strip",
            "how many leds can one strip have",
            "how does a ws2812 work",
            "esp8266 nodemcu first ws2812 led lights up green",
            "rainbow on a 12v led strip with mosfets",
            "strip whitespace from a string",
            "how do i cut a led strip",
            "blink the led",
            "make the light red",
            "rainbow",
            "ring the bell",
            "running light",
            "knight rider",
            "is my led strip ok",
            "turn the led strip into a snake game",
            "led strip on the oled",
        ] {
            assert!(strip_in(question, c3).is_none(), "{question}: {}", strip_in(question, c3).unwrap().effect.name);
        }
        // A board that has such a light itself means that one when it is a single one.
        let zero = boards::find("rp2040-zero").unwrap();
        assert!(strip_in("rainbow effect with a neopixel", zero).is_none());
        assert!(strip_in("rainbow effect with a neopixel", c3).is_some());
        assert!(strip_in("rainbow effect with neopixels", zero).is_some());
    }

    #[test]
    fn every_effect_is_whole() {
        let mut titles = BTreeSet::new();
        for effect in effects() {
            assert!(titles.insert(&effect.title), "{} twice", effect.title);
            assert!((60..=340).contains(&effect.told.len()), "{}: {} letters", effect.name, effect.told.len());
            assert!(effect.told.ends_with('.'), "{}", effect.name);
            for note in &effect.see {
                assert!(answers::find(note).is_some(), "{}: {note}", effect.name);
            }
            for name in [&effect.color, &effect.other].into_iter().filter(|name| !name.is_empty()) {
                assert!(color_named(name).is_some(), "{}: {name}", effect.name);
            }
            assert_eq!(effect.lines.contains("{other}"), !effect.other.is_empty(), "{}", effect.name);
            assert_eq!(effect.lines.contains("{color}"), !effect.color.is_empty(), "{}", effect.name);
            assert_eq!(effect.lines.contains("{wait}"), effect.pace > 0, "{}", effect.name);
            assert!(effect.lines.contains("show();"), "{}", effect.name);
        }
        for (name, code) in every_kind(None) {
            assert!(!code.contains("{color}") && !code.contains("{wait}") && !code.contains("{1}"), "{name}:\n{code}");
        }
    }

    /// FNV-1a over all that is run, as `tools/lia_strips.py` writes it into the file.
    #[test]
    fn the_pictures_are_those_of_the_programs() {
        let mut mark = 0xcbf2_9ce4_8422_2325_u64;
        for (name, lines, in_pure) in to_run() {
            for text in [name, lines, in_pure.unwrap_or_default()] {
                for byte in text.bytes().chain([0]) {
                    mark = (mark ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3);
                }
            }
        }
        let written = u64::from_le_bytes(PICTURES[..8].try_into().unwrap());
        assert_eq!(written, mark, "answers/strips.bin is older than answers/strips.toml: python -B tools/lia_strips.py --checker target/debug/liyab-check.exe --write crates/liyab-core/answers/strips.bin");
        for effect in effects() {
            let show = show_of(&effect.name).unwrap_or_else(|| panic!("{} has no pictures", effect.name));
            assert!(!show.pictures.is_empty() && show.pictures.len() <= 100, "{}: {}", effect.name, show.pictures.len());
            assert!(show.pictures.iter().all(|(length, lights)| *length >= 10 && (8..=12).contains(&lights.len())), "{}", effect.name);
            let is_lit = show.pictures.iter().any(|(_, lights)| lights.iter().any(|light| light.iter().any(|part| *part > 100)));
            assert_eq!(is_lit, effect.name != "dark", "{}", effect.name);
        }
    }

    #[test]
    fn a_strip_is_shown_as_it_will_shine() {
        let green = told("running light in green on my led strip").on_a_strip.expect("a strip to look at");
        for (at, (length, lights)) in green.pictures.iter().enumerate() {
            let lit: Vec<usize> = (0..lights.len()).filter(|light| lights[*light] != [0; 3]).collect();
            assert_eq!((*length, lit.as_slice(), lights[lit[0]]), (80, &[at][..], [0, 255, 0]));
        }
        let quick = told("fast running light on my led strip").on_a_strip.unwrap();
        assert_eq!(quick.pictures[0].0, 26);
        let third = told("turn the third led of the strip red").on_a_strip.unwrap();
        let lights = &third.pictures[0].1;
        assert_eq!((third.pictures.len(), lights[2], lights[0], lights[3]), (1, [255, 0, 0], [0; 3], [0; 3]));
        let two = told("gradient from yellow to blue on the strip").on_a_strip.unwrap();
        let lights = &two.pictures[0].1;
        assert_eq!((lights[0], *lights.last().unwrap()), ([255, 180, 0], [0, 0, 255]));
        // What is no strip has nothing of the kind.
        assert!(told("turn on the light when the button is pressed").on_a_strip.is_none());
    }
}
