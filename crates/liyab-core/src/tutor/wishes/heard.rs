//! A wish in everyday words: "press the button and the relay turns on for 2 seconds and then shuts off", "activate a relay from a reed
//! switch for a few seconds and then deactivate", "how to turn on an LED on a certain distance". What sets it off, what is done and for
//! how long are found by their words, wherever they stand, and are put into one plain sentence that `wishes.rs` knows: "turn on the relay
//! for 2 seconds when the button is pressed".
//!
//! Round 30, 1 January 2027. In `wishes.rs` each word of a sentence has to be known, and of 240 titles that people wrote in forums 27 got
//! through. Here a few words may be strange to her: people say what it is for ("a doggy door", "the horn"). She says which ones she left
//! out, and what she understood stands in the title.

use super::*;

/// Another world has a part in it: a phone, a web page, a program on a computer. A program for the board alone is no answer there.
const ELSEWHERE: &str = "wifi wlan bluetooth ble hc05 hc06 hm10 web webpage website webserver server browser html http https ethernet internet iot cloud mqtt blynk firebase thingspeak phone smartphone android \
    iphone ios app apps sms gsm sim800 sim900 sim800l gprs call calls telegram whatsapp twitter alexa google siri homebridge homekit tasmota esphome assistant python pyserial pyfirmata firmata java javascript js node nodejs johnny matlab \
    simulink labview processing csharp c# vb net visual excel unity game games database sql json qt gui linux mac windows raspberry rpi lora nrf nrf24 nrf24l01 xbee zigbee rf 433mhz 433 radio espnow \
    wireless wirelessly camera midi usb";
/// And here something is asked about, or is wrong, or wants more than the lines of a sketch.
const NO_ORDER: &str = "interrupt interrupts isr attachinterrupt rtos freertos pid fuzzy kalman noise noisy jitter jitters jittering jerky torque supply volts volt amps amp watt watts power powered powering current schematic datasheet buy price cost cheap \
    cheapest difference versus vs better best safe safely possible error errors problem problems issue issues wrong fail fails failed failing stuck strange weird unexpected suddenly erratic erratically broken burn \
    burnt damage trouble explain explanation mean means meaning recommend recommended alternative alternatives equivalent pinout library libraries compile compiling upload uploading keeps randomly flicker flickers flickering \
    buzzing humming shaking twitching twitches jitters unstable simulate simulation proteus tinkercad multiplexing \
    seems seem seemed interfere interferes interfering interference affecting affects breaks similar timeout";

/// A part with a say of its own. Where one is named and the program would not have it, half of the wish is lost.
const PARTS: &str = "rfid rc522 mfrc522 nfc keypad keyboard gps joystick encoder mpu6050 gyro accelerometer lcd oled tm1637 max7219 matrix segment neopixel neopixels ws2812 ws2812b strip rtc ds3231 sd hx711 camera \
    fingerprint potentiometer pot knob dht11 dht22 dht ds18b20 ultrasonic sonar pir ldr remote servo servos stepper steppers relay relays buzzer speaker microphone fan pump heater valve solenoid led leds light lights epaper tft \
    thermistor moisture flame gas rain touch max30100 max30102 nextion esc";

/// Whether a word is the name of such a part, or of more than one of them: "encoders".
pub(super) fn is_a_part(word: &str) -> bool {
    is_in(word, PARTS) || word.strip_suffix('s').is_some_and(|one| is_in(one, PARTS))
}

/// Words that ask about a thing, buy it, mend it or wire it. Of 134,000 collected questions some hundreds had the words of a wish with one of these.
const ABOUT_A_THING: &str = "fix fixing fixed repair repaired reset resets resetting troubleshooting troubleshoot diagnose install installing installed mount mounting wire wired wiring circuit circuits components component parts list ideas \
    difficulty difficult accurate accuracy sensitivity precision rating ratings hazard suppliers supplier workshop safety danger dangerous logic improve improving manage calculate calculating calculation stays remains remain longer examples \
    connect connecting connected connection connections life bad highest lowest lifespan trust disrupt sleep battery batteries homemade existing model brand compatible suitable popsicle diagram leviton outdoor maintenance advantages disadvantages types kinds history definition";

/// "Can LED lights cause a fire", "how accurate is a night lamp", "do sensor lights work at night": something is asked, and nothing is wanted.
fn asks_about_it(words: &[String]) -> bool {
    let (first, second) = (words.first().map_or("", String::as_str), words.get(1).map_or("", String::as_str));
    let asks_whether = is_in(first, "can could may") && !is_in(second, "you i we lia") || (is_in(first, "can could") && is_in(second, "i we") && is_in(words.get(2).map_or("", String::as_str), "use trust run install put mix replace"));
    let asks_how_much = first == "how" && is_in(second, "far long many much accurate is are big fast often does strong loud good hot");
    // "How steppers work", "how do alarms work". "How do I make it work" wants it done.
    let asks_how_it_works = first == "how" && has("work works", words) && !has("make i get", words);
    // "How servo moves", "how morse code sounds": behind the how stands a thing, and no deed.
    const DEEDS: &str = "to do can could would should might may must will i we you lia about make control turn use get run blink move switch start stop read show print display connect program code build create set add write light toggle fade dim send slow slowly";
    let asks_how_it_does = first == "how" && !second.is_empty() && !is_in(second, DEEDS);
    // "Peristaltic pump flow range", "relay module manual".
    let ends_with = words.last().map_or("", String::as_str);
    let before = words.len().checked_sub(2).map_or("", |at| words[at].as_str());
    let wants_papers = is_in(ends_with, "range ranges manual manuals specs specification specifications review reviews datasheet price") && !is_in(before, "in within of");
    asks_whether || asks_how_much || asks_how_it_works || asks_how_it_does || wants_papers || is_in(first, "do does did is are define should")
}

/// Whether a sentence is none that wants a program for the board alone.
pub(super) fn is_no_order(words: &[String]) -> bool {
    if asks_about_it(words) || has(ABOUT_A_THING, words) {
        return true;
    }
    // "And again to remove it", "where the light blinks faster", "keep it on": in the middle of a wish they ask nothing.
    let is_refused = |word: &String| is_in(word, REFUSED) && !is_in(word, "remove removes where keep");
    // "The servo is slower now" tells of a fault, and "one button faster, the other slower" is a wish.
    let is_slower = has("slower", words) && !has("faster button buttons key keys knob potentiometer remote", words);
    is_slower || has(ELSEWHERE, words) || has(NO_ORDER, words) || words.iter().any(is_refused) || words.first().is_some_and(|first| is_in(first, "is are will was has does did my which who where"))
}

/// What is said in several words, or in a word that the builder does not know, and the plain word for it.
const PLAINLY: [(&str, &str); 88] = [
    ("piezzo", "piezo"),
    ("hcsr 04", "hcsr04"),
    ("hc sr 04", "hcsr04"),
    ("hc sr04", "hcsr04"),
    ("push button", "button"),
    ("push buttons", "buttons"),
    ("pushbutton", "button"),
    ("pushbuttons", "buttons"),
    ("momentary switch", "button"),
    ("momentary button", "button"),
    ("tactile switch", "button"),
    ("tactile button", "button"),
    ("tact switch", "button"),
    ("press of a switch", "press of a button"),
    ("toggle switch", "switch"),
    ("slide switch", "switch"),
    ("rocker switch", "switch"),
    ("magnetic switch", "reed switch"),
    ("magnetic sensor", "reed switch"),
    ("door sensor", "reed switch"),
    ("micro switch", "limit switch"),
    ("end stop", "limit switch"),
    ("endstop", "limit switch"),
    ("photo sensor", "ldr"),
    ("photo resistor", "ldr"),
    ("photocell", "ldr"),
    ("photo cell", "ldr"),
    ("light dependent resistor", "ldr"),
    ("shuts off", "turn off"),
    ("shut off", "turn off"),
    ("shuts down", "turn off"),
    ("cut out", "turn off"),
    ("cuts out", "turn off"),
    ("cut off", "turn off"),
    ("cuts off", "turn off"),
    ("switch off", "turn off"),
    ("switches off", "turn off"),
    ("switched off", "turn off"),
    ("switching off", "turn off"),
    ("turns off", "turn off"),
    ("turned off", "turn off"),
    ("turning off", "turn off"),
    ("turn itself off", "turn off"),
    ("goes off", "turn off"),
    ("go off", "turn off"),
    ("deactivate", "turn off"),
    ("deactivates", "turn off"),
    ("deactivated", "turn off"),
    ("disable", "turn off"),
    ("switch on", "turn on"),
    ("switches on", "turn on"),
    ("switched on", "turn on"),
    ("switching on", "turn on"),
    ("turns on", "turn on"),
    ("turned on", "turn on"),
    ("turning on", "turn on"),
    ("goes on", "turn on"),
    ("go on", "turn on"),
    ("comes on", "turn on"),
    ("come on", "turn on"),
    ("lights up", "turn on"),
    ("light up", "turn on"),
    ("activate", "turn on"),
    ("activates", "turn on"),
    ("activated", "turn on"),
    ("activating", "turn on"),
    ("activation", "turn on"),
    ("energize", "turn on"),
    ("energizes", "turn on"),
    ("trigger", "turn on"),
    ("triggers", "turn on"),
    ("triggered", "turn on"),
    ("triggering", "turn on"),
    ("stays on", "turn on"),
    ("stay on", "turn on"),
    ("half an hour", "30 minutes"),
    ("half hour", "30 minutes"),
    ("an hour", "1 hour"),
    ("a minute", "1 minute"),
    ("once a day", "every 24 hours"),
    ("once daily", "every 24 hours"),
    ("every day", "every 24 hours"),
    ("each day", "every 24 hours"),
    ("hold down", "hold"),
    ("holding down", "hold"),
    ("held down", "hold"),
    ("keep pressed", "hold"),
    ("kept pressed", "hold"),
];
/// A time that nobody has said: five seconds stand for it, and she says so.
const SOME_TIME: [&str; 33] = [
    "for a given time period", "for a certain time period", "for a certain period of time", "for a given period of time", "for a specific period of time",
    "for a few seconds", "for few seconds", "for some seconds", "for several seconds", "for x seconds", "for n seconds", "for t seconds", "for a couple of seconds", "for a fixed amount of time",
    "for a specified amount of time", "for a set amount of time", "for a certain amount of time", "for a given amount of time", "for an amount of time", "for amount of time", "for some amount of time", "for a set time",
    "for a certain time", "for a given time", "for a specific time", "for a fixed time", "for set time", "for given time", "for some time", "for a short time", "for a while", "for a period of time", "for a short period",
];

/// The same for a wait, and for an hour of the day.
const AFTER_SOME_TIME: [&str; 20] = [
    "after a certain period of time", "after a period of time", "after a given period of time", "after a specific period of time", "after a specific amount of time", "after a set period of time",
    "after a few seconds", "after few seconds", "after some seconds", "after x seconds", "after n seconds", "after a given time", "after some time", "after a certain time", "after a set time", "after a specified time",
    "after a certain amount of time", "after a while", "after a delay", "after a short delay",
];
const AT_SOME_HOUR: [&str; 11] = [
    "at a specific time", "at specific times", "at a certain time", "at certain times", "at a given time", "at a set time", "at set times", "at a particular time", "at a fixed time", "at a scheduled time", "on a schedule",
];
/// What sets it off, where nobody has said what it is.
const SOME_INPUT: [&str; 14] = [
    " based on input ", " based on an input ", " based on inputs ", " when something happens ", " based on a sensor ", " based on sensor ", " based on sensor input ", " from any sensor ", " from a sensor ", " from sensor ",
    " with any sensor ", " depending on input ", " depending on an input ", " by a sensor ",
];

/// What can be switched, by the word that stands for it in the plain sentence.
const THINGS: [(&str, &str); 11] = [
    ("stepper steppers", "stepper"),
    ("relay relays", "relay"),
    ("servo servos", "servo"),
    ("pump pumps", "pump"),
    ("fan fans", "fan"),
    ("heater heaters", "heater"),
    ("valve valves solenoid solenoids", "valve"),
    ("lock locks latch", "lock"),
    ("motor motors", "motor"),
    ("buzzer buzzers speaker alarm siren beeper piezo", "buzzer"),
    ("led leds light lights lamp lamps bulb lightbulb", "led"),
];
/// What sets it off: its words, those it has to stand with, and the plain words for it. A number in them is its limit.
const SETS_IT_OFF: [(&str, &str); 20] = [
    ("button buttons", "the button is pressed"),
    ("reed", "the reed switch is closed"),
    ("fsr force", "the force sensor is pressed"),
    ("pir motion movement", "somebody moves"),
    ("ultrasonic sonar sr04 hcsr04 hcsr distance proximity tof near nearer close closer", "something is nearer than # cm"),
    ("ldr photoresistor dark darkness night", "it is dark"),
    ("daylight sunlight sunny", "it is bright"),
    ("temperature temp dht dht11 dht22 ds18b20 lm35 tmp36 thermistor sht30 sht31 thermometer hot warm", "it is hotter than # degrees"),
    ("humidity humid", "the humidity is above # percent"),
    ("moisture soil", "the soil is dry"),
    ("touch touched", "it is touched"),
    ("remote ir infrared", "i press the remote"),
    ("clap claps clapping sound noise microphone mic", "it hears a clap"),
    ("knock knocking knocks vibration shake shaken", "it is shaken"),
    ("flame fire", "there is a flame"),
    ("gas smoke mq2", "there is gas"),
    ("rain raining", "it rains"),
    ("tilt tilted", "it is tilted"),
    ("hall magnet magnets magnetic", "there is a magnet"),
    ("switch switches", "the switch is closed"),
];
/// Words that are part of saying such a thing, whatever it is about.
const SAID_OF_IT: &str = "turn on off when then and or with by using via from after before of the a an to it its is are be my your his her this that which who i you we he she they will should would can could press presses pressed pressing push pushed \
    pushes click clicked hold holds holding release released again start starts run runs running works work set sets keep keeps stay stays make makes do does let want wants need needs have has get gets code program project system simple basic \
    sketch control controls controlled controlling controller sensor sensors module value values reading readings based upon depending response certain specific given set level levels detects detect detected detecting senses sense sensed \
    dc ac function functions functioning limit anti clockwise counterclockwise anticlockwise counter wise ways way mini small big hobby toy water air cooling state changes change changing normally shield driver supply 12v 5v 24v newbie \
    question need needed please hello hi thanks project sketch specified fixed amount depending certain trying tried \
    sensing sees see something someone somebody anyone person people object obstacle hand passes pass comes come gets reaches reach goes go above below over under than greater less more higher lower nearer closer close near away within at \
    in out up down degrees degree celsius c cm centimeter centimeters percent s seconds second sec minutes minute min hours hour ms milliseconds millis delay delayed time timer times once every each while during until long only just \
    one single own external board built onboard esp32 arduino how blink blinks blinking flash flashes flashing toggle toggles toggling position angle there here back open opens close closes closed shut rotate rotates rotating move moves \
    moving beep beeps beeping ring rings sound sounds strobe strobes strobing flip flipped combine combined activity automatic automatically auto trying try some any same new first second";

/// The plain sentence, and what there is to say of it.
pub(super) struct Heard {
    pub(super) said: String,
    /// The words that are not in it.
    pub(super) strange: Vec<String>,
    /// How much was said: what sets it off, how long, a number, a second thing. Of one of them a note may tell more.
    pub(super) details: usize,
    pub(super) has_no_time: bool,
    /// What stands in for something that nobody has said.
    pub(super) told: &'static str,
}

impl Heard {
    fn of_a_kind(said: String, told: &'static str) -> Self {
        Self { said, strange: Vec::new(), details: 2, has_no_time: false, told }
    }
}

/// The things that are switched, each once. A relay has something behind it ("the relay of the pump"), and a servo is a motor as well.
fn things_in(words: &[String]) -> Vec<&'static str> {
    let mut found: Vec<&'static str> = THINGS.iter().filter(|(ways, _)| has(ways, words)).map(|(_, thing)| *thing).collect();
    if found.contains(&"relay") && !a_relay_and_another(words) {
        return vec!["relay"];
    }
    if found.iter().any(|thing| matches!(*thing, "servo" | "pump" | "fan" | "stepper")) {
        found.retain(|thing| *thing != "motor");
    }
    found
}

pub(super) fn plainly(question: &str) -> Option<Heard> {
    if question.len() > 200 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let mut said = format!(" {} ", words_in(question).join(" "));
    let mut has_no_time = false;
    for some in SOME_TIME {
        let some = format!(" {some} ");
        if said.contains(&some) {
            said = said.replace(&some, " for 5 seconds ");
            has_no_time = true;
        }
    }
    for some in AFTER_SOME_TIME {
        let some = format!(" {some} ");
        if said.contains(&some) {
            said = said.replace(&some, " after 5 seconds ");
            has_no_time = true;
        }
    }
    // A pressure sensor that somebody presses is no barometer.
    let of_the_air = has("air barometer barometric weather altitude height hpa pump", &words_in(question));
    if has("press presses pressed push pushed step steps stepped sit sits led light servo buzzer", &words_in(question)) && !of_the_air {
        said = said.replace(" pressure sensor ", " force sensor ").replace(" pressure pad ", " force sensor ");
    }
    for (long, short) in PLAINLY {
        said = said.replace(&format!(" {long} "), &format!(" {short} "));
    }
    let mut words: Vec<String> = said.split_whitespace().map(String::from).collect();
    // "Turn on the led connected to the arduino after": where it hangs is no question about wires. The name of the board is gone by now.
    if let Some(at) = words.iter().position(|word| is_in(word, "connected attached")).filter(|at| *at > 0) {
        let has_a_joint = words.get(at + 1).is_some_and(|next| is_in(next, "to on at with"));
        let behind = at + 1 + usize::from(has_a_joint);
        if words.get(behind).is_none_or(|next| is_in(next, "after when for every and if while using by then")) {
            words.drain(at..behind);
        }
    }
    // A display, a stepper and a strip have their own files, and there is more to say of them.
    const HAS_ITS_OWN: &str = "traffic crossing morse lcd oled display screen ssd1306 tm1637 segment matrix neopixel neopixels strip ws2812 ws2812b rgb keypad rfid rc522 joystick encoder potentiometer pot knob fade fading fades dim \
        dimming dimmer brightness color colors";
    if words.len() > 34 || is_no_order(&words) {
        return None;
    }
    let alone = || lights_alone(&words).or_else(|| servo_alone(&words)).or_else(|| fades_when(&words)).or_else(|| with_something_unsaid(&words));
    if let Some(heard) = one_sets_the_other(&words).or_else(|| on_a_display(&words)).or_else(alone) {
        return Some(heard);
    }
    if has(HAS_ITS_OWN, &words) {
        return None;
    }
    // "Wait 5 seconds" behind a press is a time after it. At the end of a sentence it is a rest: "beep 3 times and wait 10 seconds".
    for at in 1..words.len().saturating_sub(1) {
        if words[at] == "wait" && number(&words[at + 1]).is_some() && at + 3 < words.len() {
            words[at] = "after".into();
        }
    }
    // What is counted, and what has an order, is more than one thing that goes on and off.
    if has("count counts counter counting order sequence sequences pattern patterns effect effects mode modes cycle override each faster slower speed tone tones tune melody song different", &words) {
        return None;
    }
    // "On for 1 hour, then off for 30 minutes."
    if let Some(cycle) = on_and_off(&words) {
        return Some(Heard { has_no_time, ..Heard::of_a_kind(cycle, "") });
    }
    // Round 30: "when it is loud for 20 seconds, turn on the light": the time stands behind the cause, and before anything is done.
    const BEGINS: &str = "turn start starts stop stops blink blinks beep beeps move rotate run runs print show play toggle ring";
    let is_of_its_cause = words.first().is_some_and(|first| first == "when") && {
        let (length, deed) = (words.iter().position(|word| word == "for"), words.iter().position(|word| is_in(word, BEGINS)));
        matches!((length, deed), (Some(length), Some(deed)) if length < deed)
    };
    let mut times = take_times(&mut words)?;
    times.at_least |= is_of_its_cause && times.lasts.is_some();
    // "Press it once, and the LED is on for 6 seconds": one press is what sets it off.
    if times.count == Some(1) {
        times.count = None;
    }
    if times.every.is_some() && times.after.is_some() {
        return None;
    }
    // "Delay a relay using millis": how long nobody has said.
    let is_delayed = has("delay delays delayed delaying", &words) && !has("without no debounce blink blinks blinking function", &words);
    let waits_for_it = !has("servo stepper", &words) || has("button buttons press pressed", &words);
    if is_delayed && waits_for_it && times == Times::default() {
        times.after = Some(5000);
        has_no_time = true;
    }
    let times = times;
    let things = things_in(&words);
    // Behind a driver a stepper takes other lines, and `steppers.rs` has them.
    let is_by_pulses = things.contains(&"stepper") && has("nema nema17 nema23 a4988 drv8825 tmc2208 tb6560 tb6600", &words);
    if things.is_empty() || things.len() > 3 || is_by_pulses {
        return None;
    }
    // "Relay 1, relay 2 and relay 3": one of them would be a third of the wish.
    if THINGS.iter().any(|(ways, _)| by_hand::numbered(&words, ways) > 1) {
        return None;
    }
    let numbers: Vec<usize> = (0..words.len()).filter(|at| number(&words[*at]).is_some()).collect();
    let unit_behind = |at: &usize, ways: &str| words.get(at + 1).is_some_and(|word| is_in(word, ways));
    // The word "switch" in front of its thing is what is done, and after "a" or "limit" it is a switch.
    let is_a_switch = words.windows(2).any(|pair| is_in(&pair[1], "switch switches") && is_in(&pair[0], "a the limit my one wall 2 two dip with using by")) || words.windows(2).any(|pair| pair[0] == "switch" && is_in(&pair[1], "is closes closed opens press pressed flip flipped controlled operated"))
        || words.windows(3).any(|three| three[0] == "based" && three[1] == "on" && three[2] == "switch");
    let named = |ways: &str| has(ways, &words);
    let mut causes: Vec<&(&str, &str)> = SETS_IT_OFF.iter().filter(|(ways, _)| named(ways) && (*ways != "switch switches" || is_a_switch)).collect();
    // "Simple servo movement" is what the servo does, and nobody moves in front of a sensor.
    if !things.iter().all(|thing| matches!(*thing, "led" | "buzzer" | "relay")) && !has("pir", &words) {
        const MOVED: &str = "servo motor stepper shaft arm";
        let is_its_own = words.windows(2).any(|pair| is_in(&pair[1], "motion movement") && is_in(&pair[0], MOVED)) || words.windows(3).any(|three| is_in(&three[0], "motion movement") && three[1] == "of" && is_in(&three[2], MOVED));
        // "Smooth motion with a servo", "a motor with sinusoidal motion": nobody is seen there, and the motion is that of the thing itself.
        const SEEN: &str = "detect detects detected detecting detection detector sensor sensors sensed sense senses pir someone somebody person people human when if while activated activates triggered triggers controlled";
        let is_its_own = is_its_own || !has(SEEN, &words_in(question));
        causes.retain(|(ways, _)| !is_its_own || !ways.starts_with("pir"));
    }
    // "The distance sensor sees something near" is one sensor, and a reed switch is no switch beside it.
    if causes.iter().any(|(ways, _)| ways.starts_with("reed")) {
        causes.retain(|(ways, _)| *ways != "switch switches" && !ways.starts_with("hall"));
    }
    // "Close the servo" is done with a hand of its own, and "gets close" is near.
    let is_near = has("ultrasonic sonar sr04 hcsr04 hcsr distance proximity tof near nearer closer", &words) || words.windows(2).any(|pair| pair[1] == "close" && is_in(&pair[0], "gets get comes come getting coming too is very something someone object"));
    // A magnet that comes near is seen by a Hall sensor.
    if !is_near || has("magnet magnets hall", &words) {
        causes.retain(|(ways, _)| !ways.starts_with("ultrasonic"));
    }
    // An LED that sends infrared light is no receiver of it.
    let is_sent = words.windows(2).any(|pair| is_in(&pair[0], "ir infrared") && is_in(&pair[1], "led leds light")) && !has("remote receiver", &words);
    if is_sent || has("emitter transmitter transmit send sending sends blaster", &words) {
        causes.retain(|(ways, _)| !ways.starts_with("remote"));
    }
    // What a buzzer or a motor does is a sound, and nothing that is heard. A sound that sets something off has a sensor, or a word for hearing.
    let is_heard = has("clap claps clapping microphone mic", &words) || (has("sound noise", &words) && has("sensor detect detects detected when hear hears level loud activated reactive", &words));
    if !is_heard || (things.contains(&"buzzer") && !has("clap claps clapping noise microphone mic", &words)) {
        causes.retain(|(ways, _)| !ways.starts_with("clap"));
    }
    // "Motor vibration" is what a motor does, and not what sets it off.
    if has("vibration", &words) && has("motor motors", &words) && !has("when sensor", &words) {
        return None;
    }
    // "How to control motion sensor lights": these are lights that one buys.
    let names_a_lamp = words.windows(2).any(|pair| pair[0] == "sensor" && is_in(&pair[1], "light lights lamp lamps"));
    if names_a_lamp && !has("when with by using turn press for after every", &words) {
        return None;
    }
    // "Night light" and "motion sensor light" name a thing. To be a wish it needs a deed, and a word that joins it to what sets it off, or a time.
    let is_done = has("turn start starts run runs running stop activate blink blinks blinking flash flashes flashing beep beeps move moves moving rotate rotates rotating open opens close closes control controls controlling toggle toggles \
        switch sound sounds ring drive drives driving keep make making build building work works function feed feeds follow follows change", &words)
        || format!(" {} ", words.join(" ")).contains(" on ");
    // "SHT30 activating fan control": the one sets off the other.
    let sets_it_off = has("activating activates activated triggering triggers triggered controlled operated", &words_in(question));
    let is_joined = sets_it_off || has("when while until with and by using use via from based depending follow follows to at after", &words);
    let has_a_hand = has("press presses pressed pressing push pushed hold holds holding click", &words);
    let has_a_time = times.lasts.is_some() || times.every.is_some() || times.after.is_some();
    // "A doggy door with a PIR and a servo": the two are named to be joined.
    let is_with = has("with", &words) && !causes.is_empty();
    let is_a_delay = is_delayed && has_no_time && (is_done || words.first().is_some_and(|first| is_in(first, "delay delays delayed delaying")));
    let is_an_order = is_with || is_a_delay || ((is_done || has_a_hand) && (has_a_time || has_a_hand || (is_joined && !causes.is_empty())));
    if !is_an_order {
        return None;
    }
    let warmth = "temperature temp dht dht11 dht22 ds18b20 lm35 tmp36 thermistor sht30 sht31 thermometer hot warm";
    let mut used: Vec<usize> = Vec::new();
    let cause = match causes.as_slice() {
        [] => None,
        [(ways, plain)] => {
            let unit = if plain.contains("cm") { "cm centimeter centimeters" } else { "degrees degree c celsius percent" };
            let has_a_servo = things.contains(&"servo");
            // Of a servo and a temperature both have degrees: the limit stands behind "above" or "below".
            let behind_a_way = |at: &usize| at.checked_sub(1).is_some_and(|before| is_in(&words[before], ABOVE) || is_in(&words[before], BELOW) || is_in(&words[before], "than is at reaches"));
            let limit = numbers.iter().copied().find(|at| plain.contains('#') && behind_a_way(at)).or_else(|| numbers.iter().copied().find(|at| plain.contains('#') && !has_a_servo && unit_behind(at, unit)));
            let is_below = limit.is_some_and(|at| words[..at].iter().rev().take(3).any(|word| is_in(word, BELOW))) && *ways == warmth;
            used.extend(limit);
            let usual = if plain.contains("cm") { "20" } else if plain.contains("percent") { "70" } else { "30" };
            let limit = limit.map_or(usual.to_string(), |at| words[at].clone());
            let plain = if is_below { "it is colder than # degrees" } else { plain };
            let plain = if *ways == "button buttons" && has("hold holds holding while release released follow follows following", &words) { "i hold the button" } else { plain };
            Some(plain.replace('#', &limit))
        }
        _ => return None,
    };
    // Round 30: "when the gate is lifted for more than a minute": what sets it off is not understood, and a program without it would be
    // another one. It is the only thing that may never be left out.
    let has_its_time = times.after.is_some() || times.every.is_some();
    if cause.is_none() && (times.at_least || (has("when while until", &words) && !has_its_time)) {
        return None;
    }
    // A count: "blink it 5 times".
    let is_a_count = |at: &usize| unit_behind(at, "times time");
    let angle = numbers.iter().copied().find(|at| !used.contains(at) && things.contains(&"servo") && !is_a_count(at) && is_an_angle(&words, *at));
    used.extend(angle);
    // "Relay 1": a number that is part of a name. Another one that nobody has used is a part of the wish that would be lost.
    let is_a_place = |at: &usize| unit_behind(at, "position positions place places side sides way ways");
    let is_a_name = |at: &usize| is_a_place(at) || at.checked_sub(1).is_some_and(|before| THINGS.iter().any(|(ways, _)| is_in(&words[before], ways)) || is_in(&words[before], "button sensor switch pin"));
    if numbers.iter().any(|at| !used.contains(at) && !is_a_name(at)) {
        return None;
    }
    let joined_words = format!(" {} ", words.join(" "));
    let is_on = joined_words.contains(" on ");
    // "Use a limit switch to stop the motor": it runs until then. A servo and a stepper that stop have their own files.
    // "Stop the LED from lighting up above 20 cm" is the other way round.
    let stops = has("stop stops stopping halt halts", &words) && !is_on && !has("start starts run runs then from", &words);
    if stops && things.iter().any(|thing| matches!(*thing, "servo" | "stepper")) {
        return None;
    }
    let is_off = stops || (joined_words.contains(" off ") && !is_on);
    let toggles = has("toggle toggles toggling", &words) || (joined_words.contains(" again ") && cause.as_deref() == Some("the button is pressed"));
    let blinks = has("blink blinks blinking flash flashes flashing strobe strobes strobing", &words);
    // "Push again to go back": a servo has two places for that.
    if toggles && things == ["servo"] && times == Times::default() {
        let angle = angle.map_or("90".to_string(), |at| words[at].clone());
        let said = format!("turn the servo to {angle} when i press the button and back when i press again");
        return (cause.as_deref() == Some("the button is pressed")).then(|| Heard::of_a_kind(said, ""));
    }
    let does = |thing: &str| match thing {
        "servo" => format!("turn the servo to {} degrees", angle.map_or("90".to_string(), |at| words[at].clone())),
        "stepper" => "turn the stepper 360 degrees".to_string(),
        "led" if blinks => "blink the led".to_string(),
        "buzzer" if is_off => "turn off the buzzer".to_string(),
        "buzzer" => "sound the buzzer".to_string(),
        thing if toggles => format!("toggle the {thing}"),
        thing if is_off => format!("turn off the {thing}"),
        thing => format!("turn on the {thing}"),
    };
    let mut plain = match things.as_slice() {
        [one] => does(one),
        [one, other] => format!("{} and {}", does(one), does(other)),
        [one, other, third] => format!("{} and {} and {}", does(one), does(other), does(third)),
        _ => return None,
    };
    if let Some(count) = times.count {
        plain.push_str(&format!(" {count} times"));
    }
    match (&cause, times.every, times.lasts, times.after) {
        // "Water for more than 2 minutes": so long it has to be so.
        (Some(cause), None, Some(lasts), None) if times.at_least => plain.push_str(&format!(" when {cause} for more than {}", in_words(lasts))),
        (Some(cause), None, lasts, after) => {
            if let Some(lasts) = lasts {
                plain.push_str(&format!(" for {}", in_words(lasts)));
            }
            match after {
                Some(after) if lasts.is_none() => plain.push_str(&format!(" {} after {cause}", in_words(after))),
                Some(_) => return None,
                None => plain.push_str(&format!(" when {cause}")),
            }
        }
        (None, Some(every), lasts, None) => {
            if let Some(lasts) = lasts {
                plain.push_str(&format!(" for {}", in_words(lasts)));
            }
            plain.push_str(&format!(" every {}", in_words(every)));
        }
        (None, None, Some(lasts), None) => plain.push_str(&format!(" for {}", in_words(lasts))),
        (None, None, None, Some(after)) => plain.push_str(&format!(" after {}", in_words(after))),
        _ => return None,
    }
    let knows = |word: &String| {
        number(word).is_some() || is_in(word, SAID_OF_IT) || is_in(word, ASK) || is_in(word, SMALL) || THINGS.iter().any(|(ways, _)| is_in(word, ways)) || SETS_IT_OFF.iter().any(|(ways, _)| is_in(word, ways))
    };
    let mut strange: Vec<String> = words.iter().filter(|word| !knows(word)).cloned().collect();
    strange.dedup();
    // A part that is named and is not in the program would be half of the wish.
    if strange.len() > 3 || strange.iter().any(|word| is_a_part(word)) {
        return None;
    }
    let details = [cause.is_some(), times.lasts.is_some() || times.every.is_some() || times.after.is_some(), !used.is_empty(), things.len() > 1, toggles || blinks].into_iter().filter(|is_so| *is_so).count();
    // The program reads a sensor that it knows, and she says which.
    let is_another = cause.is_some() && has("ds18b20 lm35 tmp36 thermistor sht30 sht31", &words);
    Some(Heard { said: plain, strange, details, has_no_time, told: if is_another { "A DHT22 is read here. For a sensor of another kind change the two lines that read it." } else { "" } })
}

/// Whether a number is an angle of a servo: "90 degrees", "to 45". "One position" counts places, and "6 sensors" are six.
fn is_an_angle(words: &[String], at: usize) -> bool {
    let has_its_unit = words.get(at + 1).is_some_and(|next| is_in(next, "degrees degree deg"));
    let goes_there = at.checked_sub(1).is_some_and(|before| is_in(&words[before], "to at by"));
    let names_a_thing = words.get(at + 1).is_some_and(|next| !is_in(next, "and then when after for with by using back again on if"));
    number(&words[at]).is_some_and(|angle| (0.0..=180.0).contains(&angle) && angle.fract() == 0.0) && (has_its_unit || (goes_there && !names_a_thing))
}

const A_KNOB_STANDS_IN: &str = "With what you did not say: a knob stands in for it.";

/// "The LED blinks faster when something comes closer", "another tone for each distance", "PC fan speed control", "fade an LED in response
/// to a sensor": a number sets how fast, how high or how bright.
fn one_sets_the_other(words: &[String]) -> Option<Heard> {
    const SETS: &str = "control controls controlling controller controlled regulate regulates regulating regulator change changing adjust adjusts adjusting vary varies varying set sets";
    const KNOBS: &str = "knob potentiometer potentiometers pot dial slider";
    let names_an_input = SETS_IT_OFF.iter().any(|(ways, _)| has(ways, words)) || has("joystick encoder keypad serial remote buttons knob knobs pot pots potentiometer potentiometers rfid esc brushless bldc servo stepper relay relays", words);
    // The mains are another world, and a knob at the board does nothing there.
    let is_of_the_mains = has("ac mains 110v 220v 230v 240v universal ceiling", words);
    // A small pump is a motor too, and how fast it runs is how much it gives.
    if !is_of_the_mains && has("pump", words) && has("speed flow pwm", words) && !names_an_input && !has("sensor when", words) {
        return Some(Heard::of_a_kind("the knob sets how fast the motor turns".into(), "The pump hangs on the motor driver here, as the motor it is. With what it is set you did not say: a knob stands in for it."));
    }
    let turns = if is_of_the_mains {
        None
    } else if has("motor motors l298n l298 l293d", words) { Some("motor") } else if has("fan fans", words) { Some("fan") } else { None };
    // "Set the speed to 50 percent when somebody moves" has a number and a cause, and no knob.
    let says_how_much = has("when while until percent", words) || words.iter().any(|word| number(word).is_some_and(|number| number > 4.0));
    if let Some(thing) = turns.filter(|_| has("speed", words) && has(SETS, words) && !names_an_input && !says_how_much) {
        let strange = words.iter().filter(|word| !is_in(word, SETS) && !is_in(word, ASK) && !is_in(word, SAID_OF_IT) && !is_in(word, "speed motor motors fan fans dc pc pwm l298n l298 l293d driver shield small cooling")).count();
        return (strange <= 2).then(|| Heard::of_a_kind(format!("the knob sets how fast the {thing} turns"), A_KNOB_STANDS_IN));
    }
    let by_the_distance = has("ultrasonic sonar sr04 hcsr04 distance", words) && has("servo servos", words) && !has("button serial when if gate door lid bin near nearer closer radar sweep scan scanning two 2 6 multiple", words);
    if by_the_distance && (has(KNOBS, words) || has("angle position depending proportional map", words) || words.windows(2).any(|pair| pair[0] == "based" && pair[1] == "on")) {
        return Some(Heard::of_a_kind("the distance sets the angle of the servo".into(), ""));
    }
    let of_a_strip = has("neopixel neopixels ws2812 ws2812b strip", words);
    if of_a_strip && has(KNOBS, words) && has("number many count amount", words) {
        return Some(Heard::of_a_kind("the knob sets how many leds of the strip light up".into(), ""));
    }
    let dims = has("fade fades fading dim dims dimming dimmer dimmed brightness", words) && has("led leds light lamp", words) && !of_a_strip && !has("button buttons remote serial when rgb", words);
    let by = if has("ldr photoresistor", words) {
        Some("light sensor")
    } else if has(KNOBS, words) {
        Some("knob")
    } else if has("ultrasonic sonar sr04 hcsr04 distance", words) {
        Some("distance")
    } else if has("sensor", words) && !names_an_input {
        Some("sensor")
    } else {
        None
    };
    if let Some(input) = by.filter(|_| dims) {
        return Some(Heard::of_a_kind(format!("set the brightness of the led with the {input}"), ""));
    }
    let said = by_distance(words)?;
    Some(Heard::of_a_kind(said, ""))
}

/// "LED fading effect using a push button", "fading out a led with a reed switch", "get a LED to fade out".
fn fades_when(words: &[String]) -> Option<Heard> {
    const ELSE: &str = "strip neopixel neopixels rgb matrix remote serial knob potentiometer pot dial color colors servo motor relay leds lights sensor buzzer millis pwm";
    if !has("fade fades fading", words) || !has("led light lamp", words) || has(ELSE, words) || words.len() > 18 {
        return None;
    }
    let said = format!(" {} ", words.join(" "));
    let goes_out = has("out off", words);
    let comes_in = [" fade in ", " fades in ", " fading in ", " in and out ", " led in ", " light in "].iter().any(|way| said.contains(way));
    let how = match (comes_in, goes_out) {
        (true, false) => "in",
        (false, true) => "out",
        _ => "in and out",
    };
    let cause = if has("button buttons press", words) { "the button is pressed" } else if has("reed", words) { "the reed switch is closed" } else if has("pir motion", words) { "somebody moves" } else if has("touch", words) { "it is touched" } else {
        // Fading in and out again has its note, and only out is a program of its own.
        return (how == "out" && !has("when while if on", words)).then(|| Heard::of_a_kind("fade the light out slowly".into(), ""));
    };
    Some(Heard::of_a_kind(format!("fade the light {how} when {cause}"), ""))
}

/// "Move a servo based on input", "set the servo when something happens", "motor control at a specific time", "time the start and stop of a motor":
/// a piece of the wish is open, and something stands in for it.
fn with_something_unsaid(words: &[String]) -> Option<Heard> {
    let said = format!(" {} ", words.join(" "));
    let things = things_in(words);
    let [thing] = things.as_slice() else { return None };
    let names_another = words.iter().any(|word| is_a_part(word) && !is_in(word, "rtc ds3231") && !THINGS.iter().any(|(ways, name)| name == thing && is_in(word, ways)));
    if names_another || words.iter().any(|word| number(word).is_some_and(|number| number > 4.0)) {
        return None;
    }
    if SOME_INPUT.iter().any(|some| said.contains(some)) || said.contains(" on input ") {
        let is_slow = has("slow slowly smoothly", words);
        let plain = match *thing {
            "servo" if is_slow => "move the servo slowly to 90 degrees when i press the button and back when i press again".to_string(),
            "servo" => "turn the servo to 90 when i press the button and back when i press again".to_string(),
            "stepper" => "turn the stepper 360 degrees when i press the button".to_string(),
            thing => format!("toggle the {thing} when the button is pressed"),
        };
        return Some(Heard::of_a_kind(plain, "What sets it off you did not say: a button stands in for it."));
    }
    if SETS_IT_OFF.iter().any(|(ways, _)| has(ways, words)) {
        return None;
    }
    let all_are_known = |more: &str| words.iter().all(|word| is_in(word, more) || is_in(word, SAID_OF_IT) || is_in(word, ASK) || is_in(word, SMALL) || THINGS.iter().any(|(ways, _)| is_in(word, ways)));
    // "Relay with an RTC": a clock says when, and the hour is open.
    if has("rtc ds3231 ds1307", words) && words.len() <= 12 && all_are_known("rtc ds3231 ds1307 clock module") {
        let does = match *thing {
            "servo" => "turn the servo to 90 degrees".to_string(),
            "stepper" => return None,
            "buzzer" => "beep".to_string(),
            thing => format!("turn on the {thing}"),
        };
        return Some(Heard::of_a_kind(format!("{does} at 8:00 every day"), "At what time you did not say: 8:00 stands here."));
    }
    // "Servo with a timer": how often is open.
    let has_a_timer = has("timer timers", words) && words.len() <= 12 && !has("555 ic interrupt interrupts register hardware library countdown module buy auto plug outlet", words) && all_are_known("timer timers");
    let by_the_clock = match *thing {
        "servo" => "turn the servo to 90 degrees for 5 seconds every 10 seconds",
        "stepper" => "turn the stepper 360 degrees every 10 seconds",
        "buzzer" => "beep every 10 seconds",
        _ => "",
    };
    if has_a_timer && !by_the_clock.is_empty() {
        return Some(Heard::of_a_kind(by_the_clock.into(), "How often you did not say: every 10 seconds stands here."));
    }
    if matches!(*thing, "servo" | "stepper" | "buzzer") {
        return None;
    }
    if AT_SOME_HOUR.iter().any(|some| said.contains(&format!(" {some} "))) {
        return Some(Heard::of_a_kind(format!("turn on the {thing} at 8:00 every day"), "At what time you did not say: 8:00 stands here."));
    }
    // "Water pump with a timer": for how long, and how long not, nobody has said.
    if has_a_timer {
        return Some(Heard::of_a_kind(format!("turn on the {thing} for 5 seconds then turn it off for 5 seconds"), "How long you did not say: 5 seconds stand here for each."));
    }
    let by_time = has("start", words) && has("stop", words) && has("time timer timing millis delay", words) && words.len() <= 16;
    by_time.then(|| Heard::of_a_kind(format!("turn on the {thing} for 5 seconds then turn it off for 5 seconds"), "How long you did not say: 5 seconds stand here for each."))
}

fn by_distance(words: &[String]) -> Option<String> {
    let is_by_distance = has("ultrasonic sonar sr04 hcsr04 distance", words) && has("faster quicker fast speed rate closer nearer tone tones pitch", words);
    if !is_by_distance || has("servo servos motor motors relay pump fan", words) {
        return None;
    }
    if has("tone tones pitch", words) && has("buzzer speaker piezo", words) {
        return Some("change the pitch of the buzzer with the distance".into());
    }
    let is_faster = has("faster quicker fast speed rate", words);
    if is_faster && has("blink blinks blinking flash flashes flashing", words) {
        return Some("the distance sets how fast the light blinks".into());
    }
    (is_faster && has("beep beeps beeping buzzer", words)).then(|| "the distance sets how fast it beeps".into())
}

/// "Print output on a 16x2 LCD and the serial monitor", "a value that takes up the whole OLED", "the voltage as a small bar on the OLED": what
/// is shown nobody has said, and a knob stands for it.
fn on_a_display(words: &[String]) -> Option<Heard> {
    let said = format!(" {} ", words.join(" "));
    // "Display an entire incoming string from the serial monitor": it is said back.
    let comes_from_there = said.contains(" from the serial monitor ") || said.contains(" from serial monitor ") || said.contains(" from serial ");
    if comes_from_there && has("string text message", words) && has("display show print read get receive", words) && !words.iter().any(|word| is_a_part(word)) {
        return Some(Heard::of_a_kind("read the text i type in console".into(), ""));
    }
    let has_digits = has("tm1637 segment segments 7segment 7segments", words) && !has("backpack ledbackpack ht16k33 max7219 matrix 74hc595 595", words);
    let there = if has("oled ssd1306", words) { "oled" } else if has("lcd 1602 16x2", words) { "lcd" } else if has_digits { "tm1637" } else { return counted_on_a_display(words) };
    if let Some(heard) = counted_on_a_display(words).or_else(|| shown_there(words, there)) {
        return Some(heard);
    }
    if there == "tm1637" {
        return None;
    }
    let names_a_reading = has("temperature humidity temp dht dht11 dht22 ds18b20 distance ultrasonic time clock date button keypad rfid count counter text message hello word name ip moisture light speed gps string", words);
    // "Print text at any Y-value" asks where a text stands, and shows no number.
    let is_a_place = has("x y coordinate coordinates", words);
    if names_a_reading || is_a_place || !has("print printing show showing shown display displaying output outputs value values number voltage", words) {
        return None;
    }
    let what = if said.contains(" serial monitor ") {
        format!("show the knob on the {there} and the serial monitor")
    } else if has("bar bargraph gauge", words) && !has("progress loading battery", words) {
        format!("show the knob as a bar on the {there}")
    } else if there == "oled" && has("whole entire full big large huge", words) && has("value values number", words) {
        "show the knob on the oled in big letters".to_string()
    } else {
        return None;
    };
    Some(Heard::of_a_kind(what, "What number it is you did not say: a knob stands in for it."))
}

/// "LCD digital input counter", "FSR presses to increase a variable on a display".
fn counted_on_a_display(words: &[String]) -> Option<Heard> {
    let said = format!(" {} ", words.join(" "));
    let by_presses = has("button buttons press presses pressed pushed", words) || said.contains(" input counter ");
    let counts = has("count counts counter counting", words) || (has("increase increases increment increments", words) && has("number variable value count", words));
    if !by_presses || !counts || has("down decrease decrement countdown timer seconds time minutes reset two 2 servo motor relay led keypad", words) {
        return None;
    }
    let (there, told) = if has("oled ssd1306", words) {
        ("oled", "")
    } else if has("lcd 1602 16x2", words) {
        ("lcd", "")
    } else if has("tm1637 segment segments", words) {
        ("tm1637", "")
    } else if has("display screen", words) && !has("matrix serial tft", words) {
        ("oled", "Which display you did not say: an OLED stands here.")
    } else {
        return None;
    };
    let strange = words.iter().filter(|word| is_in(word, "fsr force sensor")).cloned().collect();
    Some(Heard { strange, ..Heard::of_a_kind(format!("count the presses on the {there}"), told) })
}

/// What stands on a display, where a few words say it: a text that runs, a text, a place, a temperature, a knob, a sensor.
fn shown_there(words: &[String], there: &str) -> Option<Heard> {
    const NUMBERS: &str = "integer int number numbers variable variables value values";
    const SHOWS: &str = "show shows showing display displays displaying print prints printing output outputs write writing get getting count read update updates updating";
    let has_digits = there == "tm1637";
    let plain = |said: String, told: &'static str| Some(Heard::of_a_kind(said, told));
    if has("menu encoder keypad keyboard rfid servo motor relay pump fan remote rtc ds3231 date alarm game password button buttons press", words) && !has("scroll scrolling scrolls", words) {
        return None;
    }
    if has("scroll scrolls scrolling", words) && !has_digits && !has("menu encoder knob buttons matrix", words) {
        let strange = words.iter().filter(|word| is_in(word, "button press listening")).cloned().collect();
        return Some(Heard { strange, ..Heard::of_a_kind(format!("scroll the text on the {there}"), "") });
    }
    if has_digits && has("time clock hours", words) && !has("timer countdown stopwatch set millis ntp", words) {
        return plain("show the time on the tm1637".into(), "");
    }
    // "More than 40 characters in one line": they have to run.
    if said_more_than(words) && !has_digits {
        return plain(format!("scroll the text on the {there}"), "");
    }
    if has("gps", words) && !has_digits && !has("speed time", words) {
        return plain(format!("show the gps on the {there}"), "");
    }
    if has_digits && has("temperature temp thermometer", words) && !has("distance", words) {
        let sensor = if has("ds18b20", words) { "ds18b20 temperature" } else if has("humidity", words) { "temperature and the humidity" } else { "temperature" };
        return plain(format!("show the {sensor} on the tm1637"), "");
    }
    if has("potentiometer pot knob", words) && has(SHOWS, words) && !has("bar when while until", words) && !has(NO_BIG, words) {
        return plain(format!("show the knob on the {there}"), "");
    }
    let names_a_reading = has("temperature humidity temp dht dht11 dht22 ds18b20 distance ultrasonic time moisture light speed gas pressure weight current voltage", words);
    // One of two sensors would be half of the wish.
    let are_several = by_hand::many_of(words, "sensor sensors") > 1 || said_twice(words, "sensor");
    // "Show a message when the touch sensor is touched" has a cause, and no number that could be shown.
    let has_a_cause = has("when while whenever touch touched", words);
    if has("sensor sensors", words) && !are_several && !has_a_cause && !names_a_reading && !has_digits && has("data value values reading readings show display displaying updating output", words) {
        return plain(format!("show the sensor on the {there}"), "Which sensor you did not say: one that gives a voltage stands here.");
    }
    // "Display the variable on the seven segments": which one, nobody has said.
    let is_any_number = has_digits && has(NUMBERS, words) && has(SHOWS, words) && !names_a_reading && !has("count counter counting random digit digits multiple two several sensor sensors negative decimal float letters serial", words);
    if is_any_number {
        return plain(format!("show the knob on the {there}"), "What number it is you did not say: a knob stands in for it.");
    }
    let says_a_text = has("text string strings word words sentence", words) && has(SHOWS, words) && !has("bold big large serial characters line lines bar sensor scroll center centre middle clear remove align", words);
    if !says_a_text || has_digits || names_a_reading {
        return None;
    }
    if has("x y coordinate coordinates", words) {
        return None;
    }
    if has(NUMBERS, words) { plain(format!("show the knob on the {there}"), "What number it is you did not say: a knob stands in for it.") } else { plain(format!("show hello on the {there}"), "") }
}

/// "Sensor 1 and sensor 2".
fn said_twice(words: &[String], name: &str) -> bool {
    words.iter().filter(|word| *word == name).count() > 1
}

/// "More than 40 characters", "a text longer than the line".
fn said_more_than(words: &[String]) -> bool {
    has("more longer", words) && has("than", words) && has("characters letters text line", words)
}

/// A value over the whole screen has its own way.
const NO_BIG: &str = "whole entire full big large huge";

/// "Turn on each of the LEDs in order", "blink two LEDs one at a time", "the LED and the buzzer at the same time", "an LED less bright".
fn lights_alone(words: &[String]) -> Option<Heard> {
    one_after_another(words).map(|said| Heard::of_a_kind(said, ""))
}

fn one_after_another(words: &[String]) -> Option<String> {
    let said = format!(" {} ", words.join(" "));
    let says = |ways: &[&str]| ways.iter().any(|way| said.contains(way));
    let has_a_cause = SETS_IT_OFF.iter().any(|(ways, _)| has(ways, words));
    if has_a_cause || has("servo motor relay pump fan random", words) {
        return None;
    }
    if says(&[" running light ", " chaser ", " knight rider ", " chasing "]) && has("trail tail tails comet fading", words) {
        return Some("a running light with a tail on the strip".into());
    }
    let in_turn = says(&[" in order ", " in sequence ", " sequentially ", " one by one ", " one after another ", " one after the other ", " running light ", " chaser ", " knight rider "]);
    if in_turn && has("leds lights lamps", words) {
        let mut rest = words.to_vec();
        let times = take_times(&mut rest)?;
        let every = times.every.or(times.lasts).or(times.after).unwrap_or(200);
        return Some(format!("light the leds one after another every {}", in_words(every)));
    }
    // "Toggle an LED every 500 milliseconds using millis()", "blink a led and run another code at the same time".
    let blinks = has("blink blinks blinking toggle toggles toggling flash flashes flashing", words) && has("led light", words);
    let on_the_side = has("millis", words) || says(&[" another code ", " other code ", " something else ", " other things ", " do other ", " run other ", " rest of the code ", " multitask ", " multitasking "]);
    if blinks && on_the_side && !has("button buttons strip rgb once start different times serial", words) {
        let mut rest = words.to_vec();
        let times = take_times(&mut rest)?;
        let every = times.every.or(times.lasts).unwrap_or(500);
        return times.count.is_none().then(|| format!("blink the led every {} without delay", in_words(every)));
    }
    let by_turns = says(&[" one at a time ", " alternately ", " alternating ", " in turn ", " by turns ", " alternate "]) || (has("when", words) && says(&[" other led ", " another led "]) && says(&[" turn off "]));
    if by_turns && has("led leds lights lamps", words) && !has("strip neopixel neopixels", words) {
        let mut rest = words.to_vec();
        let times = take_times(&mut rest)?;
        let every = times.every.or(times.lasts).or(times.after).unwrap_or(1000);
        return Some(format!("blink two leds in turn every {}", in_words(every)));
    }
    let is_one_light = has("led light", words) && !has("strip neopixel neopixels lcd oled panel matrix sensor", words) && words.len() <= 14;
    if is_one_light && says(&[" less bright ", " not so bright "]) && !has("night", words) {
        return Some("set the light to 30 percent".into());
    }
    if is_one_light && says(&[" gradually ", " over time ", " slowly "]) && !has("fade fades fading", words) {
        let goes = if has("dim dims dimming off out", words) { "out" } else { "in" };
        return has("dim dims dimming turn brighten bright", words).then(|| format!("fade the light {goes} slowly"));
    }
    let at_once = says(&[" same time ", " at once ", " simultaneously ", " together "]);
    (at_once && has("led light", words) && has("buzzer", words) && words.len() <= 16).then(|| "blink the led and sound the buzzer every second".into())
}

/// "How to run a servo 180 degrees and stop", "to a specific angle", "to a place and then back": nothing sets it off.
fn servo_alone(words: &[String]) -> Option<Heard> {
    const SERVO: &str = "servo servos sg90 mg90s mg995 mg996r";
    // "Make the servo increase and decrease its degrees": with what nobody has said.
    let goes_up_and_down = has("increase increases increasing", words) && has("decrease decreases decreasing", words);
    if has("servo", words) && goes_up_and_down && has("angle angles degree degrees position", words) && !SETS_IT_OFF.iter().any(|(ways, _)| has(ways, words)) && !has("speed knob potentiometer serial", words) {
        return Some(Heard::of_a_kind("one button turns the servo left and the other right".into(), "With what you did not say: two buttons stand in for it."));
    }
    const SAID: &str = "motor motors turn turns turning move moves moving rotate rotates rotating go goes run running set put position positions angle angles degrees degree deg location place point to at by on from then and stop stops again \
        specific certain particular exact exactly given desired back return returns over it a an the using with arduino esp32 code program only once make control clockwise anticlockwise counterclockwise half turn";
    if !has(SERVO, words) || SETS_IT_OFF.iter().any(|(ways, _)| has(ways, words)) {
        return None;
    }
    let angles: Vec<&String> = words.iter().enumerate().filter(|(at, _)| is_an_angle(words, *at)).map(|(_, word)| word).collect();
    let numbers = words.iter().filter(|word| number(word).is_some()).count();
    let is_known = words.iter().all(|word| number(word).is_some() || is_in(word, SERVO) || is_in(word, SAID) || is_in(word, ASK));
    if !is_known || angles.len() != numbers || angles.len() > 1 {
        return None;
    }
    let angle = angles.first().map_or("90", |angle| angle.as_str());
    if has("back return returns", words) || words.windows(2).any(|pair| pair[0] == "turn" && pair[1] == "over") {
        return Some(Heard::of_a_kind(format!("turn the servo to {angle} degrees then wait 1 second then go back to 0"), ""));
    }
    // "Rotating a servo motor using Arduino": nothing more is said, and a sweep shows that it turns.
    if angles.is_empty() && has("rotate rotates rotating turn turns turning move moves moving", words) && !has("stop stops specific certain particular exact exactly given desired position positions angle angles degree degrees place point half", words) {
        return Some(Heard::of_a_kind("sweep the servo".into(), ""));
    }
    let is_one_place = has("stop stops", words) && !angles.is_empty() || has("specific certain particular exact exactly given desired", words);
    is_one_place.then(|| Heard::of_a_kind(format!("turn the servo to {angle} degrees"), if angles.is_empty() { "The angle you did not say: 90 degrees stand here." } else { "" }))
}

/// A time in the words that `wishes.rs` reads.
fn in_words(milliseconds: u32) -> String {
    as_said(milliseconds).replace(" ms", " milliseconds")
}

/// "The relay on for 1 hour and then off for 30 minutes", again and again.
fn on_and_off(words: &[String]) -> Option<String> {
    let said = format!(" {} ", words.join(" "));
    if has("when while button switch sensor", words) {
        return None;
    }
    let on = said.find(" on for ")?;
    let off = said.find(" off for ").filter(|off| *off > on)?;
    let time_at = |from: usize| -> Option<String> {
        let mut words = said[from..].split_whitespace();
        let (many, unit) = (words.next()?, words.next()?);
        number(many)?;
        unit_of_time(unit, true)?;
        Some(format!("{many} {unit}"))
    };
    let (lit, dark) = (time_at(on + 8)?, time_at(off + 9)?);
    let things = things_in(words);
    let [thing] = things.as_slice() else { return None };
    (*thing != "servo").then(|| format!("turn on the {thing} for {lit} then turn it off for {dark}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_everyday_sentence_becomes_a_plain_one() {
        for (asked, plain) in [
            ("press the button and the relay turns on for 2 seconds and then shuts off", "turn on the relay for 2 seconds when the button is pressed"),
            ("activate a relay from a reed switch for a few seconds and then deactivate", "turn on the relay for 5 seconds when the reed switch is closed"),
            ("turn on a relay when a limit switch is activated, for 10 seconds, then cut out", "turn on the relay for 10 seconds when the switch is closed"),
            ("How to turn on an LED on a certain distance with an Arduino", "turn on the led when something is nearer than 20 cm"),
            ("fan goes on while the PIR senses activity and runs for 5 mins", "turn on the fan for 5 minutes when somebody moves"),
            ("relay 1 on for 1 hour then off for half an hour", "turn on the relay for 1 hour then turn it off for 30 minutes"),
            ("the horn relay follows the push button", "turn on the relay when i hold the button"),
            ("feed the fish once a day for 3 seconds with a servo", "turn the servo to 90 degrees for 3 seconds every 24 hours"),
            ("if the temperature is higher than 26 degrees the servo rotates by 45 degrees", "turn the servo to 45 degrees when it is hotter than 26 degrees"),
            ("How to run servo 180 degrees and stop?", "turn the servo to 180 degrees"),
            ("with a single pushbutton the servo goes to one position, push again to go back", "turn the servo to 90 when i press the button and back when i press again"),
            ("Press on pressure sensor, then wait 5 seconds, turn on LED", "turn on the led 5 seconds after the force sensor is pressed"),
            ("how to function the dc motor for every 5 minutes", "turn on the motor every 5 minutes"),
            ("I have to make an LED with an ultrasonic distance sensor, where the LED blinks faster when getting closer", "the distance sets how fast the light blinks"),
            ("Turn on each of the LEDs in order, by setting the cycle delay to 100 milliseconds", "light the leds one after another every 100 milliseconds"),
            ("I want to make my relay work for 7 hours", "turn on the relay for 7 hours"),
            ("PC Fan Speed Control", "the knob sets how fast the fan turns"),
            ("How to display an entire incoming string from the serial monitor in arduino ide?", "read the text i type in console"),
            ("Using a potentiometer to control number of lit pixels on an NeoPixel strip", "the knob sets how many leds of the strip light up"),
            ("How to fade an LED in response to a sensor?", "set the brightness of the led with the sensor"),
            ("Print output on 16x2 LCD and Serial Monitor", "show the knob on the lcd and the serial monitor"),
            ("display a value from 0 to 100 that takes up the whole oled screen", "show the knob on the oled in big letters"),
            ("Blink 2 LEDs one at a time every x seconds", "blink two leds in turn every 1 second"),
            ("Turn on a LED when an other LED turn off", "blink two leds in turn every 1 second"),
            ("Make an LED less bright", "set the light to 30 percent"),
            ("Dim LED over time in a even flow using Arduino", "fade the light out slowly"),
            ("Servo motor activation with pressure sensor", "turn the servo to 90 degrees when the force sensor is pressed"),
            ("Control a servo with an IR remote", "turn the servo to 90 degrees when i press the remote"),
            ("PIR motion sensor doggy door with servo", "turn the servo to 90 degrees when somebody moves"),
            ("Moving a motor with an arduino and a photo-sensor", "turn on the motor when it is dark"),
            ("Making a 7-hour timer-based relay", "turn on the relay for 7 hours"),
            ("Stepper motor with HCSR-04 sensor", "turn the stepper 360 degrees when something is nearer than 20 cm"),
            // 2 January 2027, out of the half that was read after the program was frozen.
            ("Move a servo slowly between 2 positions based on input", "move the servo slowly to 90 degrees when i press the button and back when i press again"),
            ("Making Servo Motor Automatically Move Based on Input", "turn the servo to 90 when i press the button and back when i press again"),
            ("Servo control using DIP switch", "turn the servo to 90 degrees when the switch is closed"),
            ("Delaying Movement of Servo after button press - Arduino", "turn the servo to 90 degrees 5 seconds after the button is pressed"),
            ("SHT30 activating Fan control", "turn on the fan when it is hotter than 30 degrees"),
            ("turn on led connected on arduino after a given time", "turn on the led after 5 seconds"),
            ("Delay relay using millis", "turn on the relay after 5 seconds"),
            ("How to control a water pump with a timer?", "turn on the pump for 5 seconds then turn it off for 5 seconds"),
            ("Controlling servo using a timer", "turn the servo to 90 degrees for 5 seconds every 10 seconds"),
            ("relay with RTC", "turn on the relay at 8:00 every day"),
            ("switch controlled relay", "turn on the relay when the switch is closed"),
            ("Press on pressure sensor once, turn on LED for 6 seconds", "turn on the led for 6 seconds when the force sensor is pressed"),
            ("How to stop LED from lighting up above distance with arduino?", "turn on the led when something is nearer than 20 cm"),
            ("use a limit switch to stop the motor", "turn off the motor when the switch is closed"),
            ("Arduino Motor Control at a Specific Time", "turn on the motor at 8:00 every day"),
            ("Using millis() to time the start / stop of a DC motor", "turn on the motor for 5 seconds then turn it off for 5 seconds"),
            ("Digital flame sensor with servo, LED, and buzzer", "turn the servo to 90 degrees and sound the buzzer and turn on the led when there is a flame"),
            ("How can I combine an LED and a piezzo with a push button on arduino?", "sound the buzzer and turn on the led when the button is pressed"),
            ("LED Strobe based on switch press through Arduino", "blink the led when the switch is closed"),
            ("LED fading effect using a push button", "fade the light in and out when the button is pressed"),
            ("Get a LED to fade out", "fade the light out slowly"),
            ("Continous running light with fading trail", "a running light with a tail on the strip"),
            ("Using millis() to toggle an LED every 500 milliseconds", "blink the led every 500 milliseconds without delay"),
            ("How to blink led and run another code at same time?", "blink the led every 500 milliseconds without delay"),
            ("Using an ultrasonic sensor to act as a potentiometer for a Servo?", "the distance sets the angle of the servo"),
            ("Rotating Servo Motor using Arduino", "sweep the servo"),
            ("make servo motor to increase/decrease degree", "one button turns the servo left and the other right"),
            ("Arduino LCD Digital Input Counter", "count the presses on the lcd"),
            ("Scroll arduino LCD 20x4", "scroll the text on the lcd"),
            ("how to display more than 40 characters in one line of LCD?", "scroll the text on the lcd"),
            ("GPS altitude print to LCD", "show the gps on the lcd"),
            ("displaying a 3 digit clock time on a 4 digit 7 segment display", "show the time on the tm1637"),
            ("Getting text to show up on an I2C LCD", "show hello on the lcd"),
        ] {
            assert_eq!(plainly(asked).map(|heard| heard.said).as_deref(), Some(plain), "{asked}");
        }
    }

    #[test]
    fn what_is_not_for_the_board_alone_is_left() {
        for asked in [
            "turn on a relay from my phone when somebody moves",
            "why does my relay not turn off after 5 seconds",
            "my servo is shaking when the motor turns on",
            "turn on the led using interrupts when the button is pressed",
            "control led with arduino through webpage",
            // More than one thing sets it off, and one of them would be lost.
            "PIR relay with a manual override switch",
            // An order, a count, a tune: more than on and off.
            "make the motors start when pressing a button and go through a cycle in a specific order",
            "led blinking count with ldr sensor",
            "what is a relay",
            "relay delay time",
            "how servo moves",
            "tm1637 temperature range",
            "diaphragm pump flow range",
            "delay relay module xy wj01 manual",
            "GPS tracker with a servo",
            "add a button for people to the traffic light",
            "How might I add a delay, close the servo and go to the start again?",
            "Send IR values using infrared emitter led on Arduino",
            "Buzzer interfere with thermistor reading",
            "Arduino servo seems to time out after code runs for some amount of time",
            "Can Arduino relay module change the speed of fan?",
            "simple, energy efficient circuit to make single IR LED blink",
            "Stepper Motor high frequency sound",
            "Stopping / starting DC motor with Limit Switches and on/off button",
            // Out of 134,000 collected questions: they have the words of a wish, and ask about a thing.
            "can led lights cause a fire",
            "how to fix motion sensor light that stays on",
            "night light parts",
            "how accurate is an ldr night lamp",
            "do sensor lights only work at night",
            "fire alarm system components list",
            "how to reduce motor vibration",
            "control ac motor speed",
            "can dc motor speed be controlled",
            "long distance relay wiring",
            "motion sensor light",
            "dc motor 24 hours",
            "555 timer led dimmer",
            "how to control motion sensor lights",
            "tasmota led flashing 1 second",
            "how to connect dc motor to speed controller",
            "6 ultrasonic sensors rotating 2 servo motors by 200 and 300",
        ] {
            assert!(plainly(asked).is_none(), "{asked}: {:?}", plainly(asked).map(|heard| heard.said));
        }
    }
}
