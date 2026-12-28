//! Wishes that a note answers better than a program put together: to keep a number without power, to sleep, to write on a card.
//!
//! Round 24, 27 December 2026. Of 1,300 wishes without a program, 51 were about keeping a value and 64 about sleeping. The right note
//! came near each time, and in every third she asked whether it was meant. Nobody who says "go into deep sleep for ten minutes" has to
//! be asked that. It is looked at only where no note is sure (`tutor.rs`).

use super::*;

/// How a wish is said, in the form of `ways`, the words that make another thing of it, and the note.
const NOTES: [(&str, &str, &str); 7] = [
    (
        "function functions method fn + blink blinks blinking flash flashes toggle toggles turn turns led light",
        "button sensor interrupt timer closure async every each second seconds motor servo",
        "how-function",
    ),
    (
        "running rolling moving + average mean",
        "plotter filter noise circuit capacitor opamp amplifier discard discarding divergent outlier outliers spike spikes bad",
        "how-average",
    ),
    ("twice double two + press presses pressed click clicks clicked + button switch", "buttons light led relay motor pump beep buzzer", "how-double-click"),
    (
        "keep keeps save saves store stores remember remembers preserve persist persists hold restore resume load read survive survives stay stays continue \
         + count counter counts score scores total number numbers value values setting settings state position variable readings reading last \
         + restart restarts reboot reboots reset resets power unplug unplugged unplugging off shutdown flash eeprom permanently nonvolatile volatile persistent",
        "sleep bin button_state led light lights motor relay fan pump card sd file phone web wifi mqtt battery saving code sketch program firmware time clock timer",
        "how-keep-number",
    ),
    // An AVR sleeps in its own way, and has a note of its own.
    ("sleep sleeps sleeping + attiny attiny85 atmega atmega328 avr", "serial watchdog", "attiny-sleep"),
    (
        "deep + sleep sleeps sleeping|sleep sleeps sleeping + for until after between minutes minute hours hour seconds timer battery power board chip esp32 mode|\
         wake wakes waking + up from|low + power + mode",
        "display screen oled lcd motor servo stepper project alarm clock baby fish thread wakes_me wake_me wake_word retain keep kept ram remember connection wifi watchdog mpu6050 serial interrupt attiny attiny85 atmega328",
        "sleep",
    ),
    (
        "log logs save saves write writes store stores keep append record + sd microsd|log logs save saves write writes store stores keep append record + memory + card|\
         log logs save saves write writes store + card",
        "rfid nfc rc522 reader tag door unlock scan",
        "sd-card",
    ),
];

/// The note that such a wish is about.
pub(crate) fn note_for(question: &str) -> Option<&'static Note> {
    const ASKS: &str = "not dont doesnt wont cant cannot didnt isnt why what whats which where who does did wrong error errors problem broken fails fail instead long much current";
    if question.len() > 140 || question.contains(['`', '{', '=', ';']) {
        return None;
    }
    let words = wires::plain(question);
    let asks = has(ASKS, &words) || words.first().is_some_and(|first| is_in(first, "is are was will has my the it should"));
    if asks || words.len() > 18 {
        return None;
    }
    // "Convert the integer to a string" goes one way, and "the string to an integer" is a piece of its own.
    let place = |list: &str| words.iter().position(|word| is_in(word, list));
    let number_at = place("integer number int float u8 u16 u32 i16 i32 f32 value");
    let text_at = place("string text str");
    if has("convert converts change turn make format cast", &words) && number_at.zip(text_at).is_some_and(|(number, text)| number < text) && words.len() <= 10 {
        return answers::find("number-to-text");
    }
    let is_so = |(ways, unless, _): &&(&str, &str, &str)| is_said(ways, &words) && !has(unless, &words);
    NOTES.iter().find(is_so).and_then(|(_, _, id)| answers::find(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_note_answers_better_is_led_to_it() {
        for (question, id) in [
            ("save my high score when i unplug it", Some("how-keep-number")),
            ("keep the counter value after a restart", Some("how-keep-number")),
            ("make sure the number stays in memory even when i unplug the power", Some("how-keep-number")),
            ("save the settings permanently", Some("how-keep-number")),
            ("go into deep sleep for ten minutes", Some("sleep")),
            ("make it sleep until motion trigger", Some("sleep")),
            ("wake up when i press this button", Some("sleep")),
            ("enter low power mode after reading", Some("sleep")),
            ("log every temperature value to the sd card", Some("sd-card")),
            ("write a function to blink the light", Some("how-function")),
            ("make a function that turns on led", Some("how-function")),
            ("compute running average", Some("how-average")),
            ("check if the button was pressed twice", Some("how-double-click")),
            ("convert u16 to string text", Some("number-to-text")),
            ("convert the string to an integer", None),
            ("keep the logs on the memory card", Some("sd-card")),
            ("why does it not wake up from deep sleep", None),
            ("what is deep sleep", None),
            ("save my sketch", None),
            ("keep the light on when the power is back", None),
            ("open the lock with a scan card", None),
            ("go to sleep and keep ram data", None),
            ("how long can it sleep on a battery", None),
        ] {
            assert_eq!(note_for(question).map(|note| note.id.as_str()), id, "{question}");
        }
        for (ways, _, id) in NOTES {
            assert!(answers::find(id).is_some() && !ways.is_empty(), "{id}");
        }
    }
}
