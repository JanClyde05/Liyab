//! What has the words of a wish in it and is none: "do i need to hold the button to flash it", "how do i read a speed sensor", "power
//! supply for the motor".
//!
//! Round 24, 27 December 2026. Of 803 collected questions that had become wishes in this round, one in ten was misread, and every word of
//! them was known. What they had in common stands here, so that a note answers them, or she asks.

use super::*;

/// Words in a row that make a question, a complaint or another thing of it.
const PHRASES: [&str; 69] = [
    // Round 30: out of titles that people wrote. Something goes wrong, and nothing is wished for.
    "stops working",
    "stop working",
    "stopped working",
    "seems to",
    "just oscillates",
    "just vibrates",
    "just beeps",
    "takes time to",
    "breaks oled",
    "affecting lcd",
    "affecting oled",
    "vibration motor",
    "vibration motors",
    "sd card file",
    "sharp memory",
    "similar to",
    // Whether something is needed is no order.
    "do i need",
    "do i have to",
    "do we need",
    "do you need",
    "does it need",
    "will i need",
    "is this",
    "should the",
    "can rust do",
    // What feeds a part.
    "power supply",
    "power supplies",
    "external power",
    "power for",
    "radio power",
    // Things with a name of their own, and a note or a card.
    "speed sensor",
    "speed sensors",
    "color sensor",
    "color sensors",
    "motor sensor",
    "motor sensors",
    "log serial data",
    "serial data from",
    // The other direction.
    "from the plotter",
    "from plotter",
    "out of the plotter",
    "out of plotter",
    // A file on the board is not the one that the Serial tab writes on the computer.
    "file on the board",
    "file on board",
    "file on my board",
    "file on the pico",
    "file on the esp32",
    "file on the esp",
    "file on the chip",
    "file on the device",
    // Tests of a program.
    "unit test",
    "unit tests",
    "write test",
    "write tests",
    // Something that is there already, and is not right.
    "is always on",
    "always on help",
    "off always",
    "only one way",
    "only one direction",
    "only in one direction",
    "noise help",
    "switch noise",
    // A radio by its name. Both of its words are known as something else.
    "esp now",
    // What is saved here is the sketch itself.
    "save my code",
    "save the code",
    "save my program",
    "save the program",
    "save my sketch",
    "save the sketch",
];

/// Words that mean something else together, in the form of `ways`: one word of each group, in whatever order. Behind them stand those
/// that make a wish of it all the same.
const TOGETHER: [(&str, &str); 21] = [
    ("read reads reading + file files", "save saves write writes log logs store put export make create into to print"),
    ("save saves + screen", ""),
    ("fade fades fading + over + minute minutes hour hours", ""),
    ("voltage voltages volt volts + level levels", "read reads measure measures show print display plot battery log screen oled lcd serial"),
    ("i2c + sensor sensors", "temperature temp humidity pressure distance light current motion tilt time weight gesture color oled lcd display screen"),
    ("voltage + from + value values", ""),
    ("resistor resistors", ""),
    ("send sends + far", ""),
    ("remote + send sends", ""),
    ("add + sound sounds beep + blink blinking", ""),
    ("open + sketch sketches", ""),
    ("check test + my our + code sketch program", ""),
    ("check + button + time", ""),
    ("check + clock + pin pins", ""),
    ("click clicks + moves", ""),
    ("over + time", "plot plots plotter plotting graph chart draw curve every"),
    ("blink blinks blinking flash + read reads + sensor sensors", "when if while"),
    ("show + me + pin pins", "value values state high low voltage read reads reading"),
    ("set + alarm + rust", "am pm oclock at for morning noon midnight when if minute minutes hour hours"),
    ("alarm alarms siren + always", ""),
    // "How do I stop the servo from shaking" is a complaint, and no wish for something that is shaken.
    (
        "stop stops prevent prevents avoid keep keeps + from + shaking vibrating moving turning falling jumping blinking flickering beeping heating \
         overheating burning spinning running restarting resetting twitching buzzing humming",
        "when if",
    ),
];

/// "The light is very bright then fades", "red light on board blinking": somebody tells what there is.
fn tells(words: &[String]) -> bool {
    const THINGS: &str = "light lights led leds lamp lamps buzzer motor servo fan pump relay screen display sensor output board red green blue yellow orange";
    const WANTS: &str = "make makes let want wanna need turn switch should please can could how when if while until every";
    let begins = words.iter().take_while(|word| is_in(word, "the my a this that our")).count();
    let rest = &words[begins..];
    if words.is_empty() || has(WANTS, words) || !rest.first().is_some_and(|first| is_in(first, THINGS)) {
        return false;
    }
    let is_said_to_be = rest.iter().take(4).any(|word| is_in(word, "is are was were"));
    let is_of_a_color = is_in(&rest[0], "red green blue yellow orange") && has("board keep keeps", words);
    let is_of_the_board = is_in(&rest[0], "board") && has("red orange", words);
    is_said_to_be || is_of_a_color || is_of_the_board
}

pub(super) fn is_none(question: &str) -> bool {
    // As it was written: a wish leaves "on the board" away, and here it says which file is meant.
    let said = wires::plain(question);
    let line = format!(" {} ", said.join(" "));
    let is_a_phrase = PHRASES.iter().any(|phrase| line.contains(&format!(" {phrase} ")));
    let words: Vec<String> = said.iter().cloned().chain(words_in(question)).collect();
    // "Read serial data" may be what is typed or what is sent. "From the serial monitor" says which.
    const OF_WHAT: &str = "sensor sensors send sends show shows print prints plot temp temperature";
    let is_any_serial = is_said("read reads reading receive receives get gets + serial + data", &words) && !has(OF_WHAT, &words) && !comes_from_the_computer(&said);
    is_a_phrase || is_any_serial || TOGETHER.iter().any(|(ways, unless)| is_said(ways, &words) && !has(unless, &words)) || tells(&said)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_only_looks_like_a_wish_is_none() {
        let board = boards::find("esp32-c3-supermini").unwrap();
        let mut misread = Vec::new();
        for question in [
            // A key slipped, but "wont" is no slip of "want".
            "help my led wont blink",
            "pump wont turn on",
            "oled wont turn on",
            "Help my screen wont show value",
            "coffee machine wont turn on",
            "buzzer wont beep",
            // A question, a complaint, or what is there already.
            "do i need to hold the button to flash it",
            "Do I have to use an RTC to build a clock?",
            "do i need to press a button to start the serial",
            "Wait is this pin input only",
            "should the pins show voltage",
            "led is very bright then fades",
            "sensor output is just noise",
            "help the buzzer is always on",
            "alarm go off always",
            "the motor spin only one way please help",
            "motor spins only in one direction",
            "Red light on board blinking",
            "this board red light blink",
            "the red light keep flashing fast",
            // Another thing with the same words.
            "how do i read a speed sensor",
            "how to get speed from the sensor",
            "how do i change the speed of my sensor readings",
            "How do I change the frequency of my sensor reading?",
            "how to read color sensor",
            "How do I read my motor sensors with this",
            "power supply for esp32 and motor",
            "need external power for the led",
            "analog output pwm",
            "need pwm for sensor",
            "light is to dim for sensors",
            "how to get esp32 to send data very far",
            "ESP8266 send gps data via esp now",
            "send temperature over esp now",
            "help switch noise",
            "show the pin over time",
            "help me open my alarm sketch",
            "please check my alarm code",
            "make me a doorbell please",
            "rust code for doorbell",
            "write unit test for soil sensor",
            "pico pin gp15 connect led resistor",
            "connect i2c sensor",
            "show me the sensor pin",
            "Show me the pins for pressure",
            "can you show me how to connect the sensor",
            "can i blink and read sensor",
            "add sound to the blink",
            "how do i stop the servo from shaking",
            "keep the motor from overheating",
            "stop the led from flickering",
            // The other direction, or another place.
            "how do i save data to a file on the board",
            "write sensor data to csv file on board",
            "i need to write the sensor data to a file on the pico",
            "how do i read the data files from my code?",
            "please help with file reading",
            "read temp file",
            "how get value from plotter",
            "how do i send a value from the plotter to the board",
            "how to read serial data from pico",
            "how do i get the remote to send a signal",
            // Numbers that are no hours, and hours that are two.
            "i need it to stop after 5 beep",
            "Serial print 12 34",
            "code for light at noon and midnight",
            "how to fade the light over five minutes",
            // A thing by its name alone.
            "warning",
            "noise",
            "speaker",
            "clicking",
            "i need alarm",
            "can i send stuff to my board to turn on a led?",
        ] {
            if let Some(told) = answer(question, board) {
                misread.push(format!("{question}: {}", told.title));
            }
        }
        assert!(misread.is_empty(), "\n{}", misread.join("\n"));
    }

    #[test]
    fn and_the_wishes_beside_them_stay() {
        let on = |question: &str| answer(question, boards::find("esp32-c3-supermini").unwrap()).map(|told| told.title);
        for (question, title) in [
            ("how do i save the sensor data to a file", "The sensor into a file"),
            ("Need simple code for read temp and save to file", "The temperature into a file"),
            ("how to dim lights with sensor", "The sensor sets how bright the light is"),
            ("control motor speed with a sensor", "The sensor sets how fast the motor turns"),
            ("control speed with potentiometer", "The knob sets how fast the motor turns"),
            ("make alarm sound", "At the start, it beeps"),
            ("i want the bell to ring", "At the start, it beeps"),
            ("set alarm for 8 am", "At 8:00, it beeps"),
            ("print a number on the oled", "A count on the OLED"),
            ("i want the light to pulse", "The light fades in and out"),
            ("make the led go fast like strobe", "The light blinks fast"),
            ("flash the green led like a strobe", "The LED blinks fast"),
            ("connect the pump to pin 4", "Every 5 seconds, the pump runs or stops"),
            ("blink the light on the board", "Every second, the light blinks"),
            ("read input from the serial monitor", "When a line comes from the computer, the board says it back"),
            ("make the lamp blink red", "Every second, the LED blinks"),
            ("i want the distance to show on a small screen", "The distance on the OLED"),
            ("get the text from the serial port", "When a line comes from the computer, the board says it back"),
            ("read temperature from the i2c sensor", "The weather in the Serial tab"),
            ("log voltage level to the screen", "The voltage on the OLED"),
            ("log soil data to serial", "The soil moisture in the Serial tab"),
            ("how to plot voltage over time", "The voltage in the plotter"),
            ("show me the voltage on the pin", "The voltage in the Serial tab"),
            ("Can you show me how to read the analog pin for the light sensor?", "The light in the Serial tab"),
            ("how do i read data from the serial monitor", "When a line comes from the computer, the board says it back"),
            ("make the blue led pulse fast", "The LED blinks fast"),
            ("make the motor spin one way", "The motor at 70 percent"),
        ] {
            assert_eq!(on(question).as_deref(), Some(title), "{question}");
        }
    }
}
