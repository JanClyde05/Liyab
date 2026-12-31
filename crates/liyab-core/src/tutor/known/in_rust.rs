//! What is told of C or of Arduino, and how the same is done in Rust.
//!
//! Round 29, 31 December 2026. Twelve hundred of the stored answers hold in C or with a library of Arduino only, for that is what people type
//! into a search box, and who learns Rust read of `malloc` and of header files as if they belonged into the program. Each of these answers
//! begins with where it holds now ("In C:", "With Arduino:"). Below it stand rows that lead to the same in Rust, which she has a note, a card
//! or a lesson for: whoever comes from C knows the word, and is one press away from its line.

use super::*;

/// What an answer begins with that holds in one language, or in one world.
const HOLDS_IN: [&str; 3] = ["In C: ", "In C++: ", "With Arduino: "];

/// The words that name them.
const THEIR_NAMES: [&str; 4] = ["c", "c++", "cpp", "arduino"];

/// A word of C or of Arduino, what stands for it on the row, and what the row asks. A word in small letters is found however it is written,
/// and a name as it is.
const WORDS: [(&str, &str, &str); 93] = [
    // The words of the Arduino language.
    ("digitalWrite", "digitalWrite", "digitalWrite"),
    ("digitalRead", "digitalRead", "digitalRead"),
    ("pinMode", "pinMode", "pinMode"),
    ("analogWrite", "analogWrite", "analogWrite"),
    ("ledcWrite", "analogWrite", "analogWrite"),
    ("ledcAttach", "analogWrite", "analogWrite"),
    ("analogRead", "analogRead", "analogRead"),
    ("attachInterrupt", "attachInterrupt", "attachInterrupt"),
    ("pulseIn", "pulseIn", "pulseIn"),
    ("shiftOut", "shiftOut", "shiftOut"),
    ("millis", "millis", "millis"),
    ("micros", "micros", "micros"),
    ("delay(", "delay", "delay"),
    ("tone(", "tone", "tone"),
    ("Serial.begin", "Serial.begin", "Serial.begin"),
    ("Serial.print", "Serial.print", "serial print"),
    ("Serial.println", "Serial.print", "serial print"),
    // Its libraries.
    ("PubSubClient", "MQTT", "mqtt in rust"),
    ("DallasTemperature", "DS18B20", "ds18b20 code"),
    ("OneWire", "DS18B20", "ds18b20 code"),
    ("ArduinoJson", "JSON", "json in rust"),
    ("WebServer", "Web server", "web server code"),
    ("ESP32Servo", "Servo", "servo code"),
    ("Servo", "Servo", "servo code"),
    ("AccelStepper", "Stepper motor", "stepper motor code"),
    ("Stepper", "Stepper motor", "stepper motor code"),
    ("LiquidCrystal", "LCD", "lcd 16x2 code"),
    ("LiquidCrystal_I2C", "LCD", "lcd 16x2 code"),
    ("FastLED", "Light strip", "led strip code"),
    ("NeoPixel", "Light strip", "led strip code"),
    ("Preferences", "Keeping a value", "how do i keep a value without power"),
    ("EEPROM", "Keeping a value", "how do i keep a value without power"),
    ("ArduinoOTA", "Updating over the air", "ota update in rust"),
    ("HX711", "HX711", "load cell code"),
    ("DHT", "DHT22", "dht22 code"),
    ("DHT11", "DHT11", "dht11 code"),
    ("DHT22", "DHT22", "dht22 code"),
    ("IRremote", "IR receiver", "ir remote code"),
    ("SoftwareSerial", "Second serial port", "how do i use a second serial port"),
    ("WiFiManager", "Page for the Wi-Fi password", "wifimanager in rust"),
    ("WiFi.begin", "Wi-Fi", "connect to wifi"),
    ("BluetoothSerial", "Bluetooth", "bluetooth serial in rust"),
    ("Keypad", "Keypad", "keypad code"),
    ("MFRC522", "RFID", "rfid code"),
    ("SSD1306", "OLED display", "oled code"),
    ("NTPClient", "Time of day", "ntp time in rust"),
    ("TinyGPS", "GPS", "gps code"),
    ("HTTPClient", "Getting a web page", "how do i get data from a website"),
    ("UniversalTelegramBot", "Message to the phone", "how do i send a telegram message"),
    ("BLEDevice", "Bluetooth Low Energy", "bluetooth low energy in rust"),
    ("TFT_eSPI", "TFT display", "tft display code"),
    ("Wire", "I2C", "i2c in rust"),
    // The operating system below it.
    ("xTaskCreate", "Two tasks at once", "two tasks at once in rust"),
    ("vTaskDelay", "Waiting", "vtaskdelay in rust"),
    ("xQueue", "Queue", "how do tasks send each other data?"),
    ("esp_restart", "Restarting", "esp_restart in rust"),
    ("esp_deep_sleep_start", "Deep sleep", "deep sleep code"),
    // The language C, and what C++ adds.
    ("printf", "printf", "printf in rust"),
    ("sprintf", "sprintf", "sprintf in rust"),
    ("snprintf", "sprintf", "sprintf in rust"),
    ("scanf", "scanf", "scanf in rust"),
    ("cout", "cout", "cout in rust"),
    ("malloc", "malloc", "malloc in rust"),
    ("calloc", "malloc", "malloc in rust"),
    ("header", "Header files", "header file in rust"),
    ("#include", "#include", "header file in rust"),
    ("switch", "switch", "switch case in rust"),
    ("static", "static", "static variable in rust"),
    ("global", "Global variables", "global variable in rust"),
    ("#define", "#define", "#define in rust"),
    ("macro", "#define", "#define in rust"),
    ("typedef", "typedef", "typedef in rust"),
    ("sizeof", "sizeof", "sizeof in rust"),
    ("strcmp", "strcmp", "strcmp in rust"),
    ("strlen", "strlen", "strlen in rust"),
    ("memcpy", "memcpy", "memcpy in rust"),
    ("atoi", "atoi", "atoi in rust"),
    ("ternary", "The ternary operator", "ternary operator in rust"),
    ("do while", "do while", "do while in rust"),
    ("goto", "goto", "goto in rust"),
    ("++", "++", "increment in rust"),
    ("volatile", "volatile", "volatile in rust"),
    ("function pointer", "Function pointers", "how do i pass a function to a function"),
    ("pointer", "Pointers", "pointer in rust"),
    ("null", "Null", "null in rust"),
    ("union", "union", "union in rust"),
    ("constructor", "Constructors", "constructor in rust"),
    ("destructor", "Destructors", "destructor in rust"),
    ("inheritance", "Inheritance", "inheritance in rust"),
    ("class", "Classes", "class in rust"),
    ("exception", "Exceptions", "try catch in rust"),
    ("template", "Templates", "generics in rust"),
    ("vector", "vector", "vec and box on a chip"),
];

/// Whether a stored answer holds in another language, or with a library of Arduino, and the question asks for neither: "esp32 http request"
/// is asked in a program for Rust.
pub(super) fn is_of_another_world(entry: &Entry, question: &str) -> bool {
    let begins = entry.says.split_once(": ").map_or("", |(begins, _)| begins);
    let holds_elsewhere = matches!(begins, "In C" | "In C++" | "With Arduino" | "In MicroPython" | "In Python" | "In Java" | "In JavaScript" | "In C#");
    let small = question.to_lowercase();
    let asks_for_it = |word: &str| THEIR_NAMES.contains(&word) || matches!(word, "python" | "micropython" | "java" | "javascript" | "js" | "c#" | "sketch" | "ino");
    holds_elsewhere && !small.split(|letter: char| !letter.is_ascii_alphanumeric() && !matches!(letter, '+' | '#')).any(asks_for_it)
}

/// Whether a word stands in a text as a word of its own, or as more than one of it.
fn stands(text: &str, word: &str) -> bool {
    let is_part = |letter: char| letter.is_ascii_alphanumeric() || letter == '_';
    text.match_indices(word).any(|(at, _)| {
        let behind = &text[at + word.len()..];
        let behind = behind.strip_prefix('s').filter(|_| word.ends_with(is_part)).unwrap_or(behind);
        let begins = !word.starts_with(is_part) || !text[..at].ends_with(is_part);
        begins && (!word.ends_with(is_part) || !behind.starts_with(is_part))
    })
}

/// The rows below a stored answer that lead to the same in Rust: first for what was asked, then for what the answer names.
pub(super) fn rows(entry: &Entry) -> Vec<(String, String)> {
    let asked = book().forms[entry.forms.clone()].join(" ");
    let (small, says) = (entry.says.to_lowercase(), entry.says);
    let is_named = |text: &str| text.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '+').any(|word| THEIR_NAMES.contains(&word));
    if !HOLDS_IN.iter().any(|begins| says.starts_with(begins)) && !is_named(&asked) && !is_named(&small) {
        return Vec::new();
    }
    let is_found = |text: &str, small: &str, word: &str| stands(if word.chars().any(|letter| letter.is_ascii_uppercase()) { text } else { small }, word);
    let named_first = WORDS.iter().filter(|(word, ..)| stands(&asked, &word.to_lowercase()));
    let then = WORDS.iter().filter(|(word, ..)| is_found(says, &small, word));
    let mut out: Vec<(String, String)> = Vec::new();
    for (_, name, asks) in named_first.chain(then) {
        if out.len() < 2 && !out.iter().any(|(_, other)| other == asks) {
            out.push((format!("{name} in Rust"), (*asks).to_string()));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_found_as_a_word() {
        assert!(stands("use malloc(size) here", "malloc") && stands("two pointers", "pointer") && stands("i++ adds one", "++"));
        assert!(!stands("a classic one", "class") && !stands("the snprintf call", "printf") && !stands("a statically typed one", "static"));
    }

    /// Each of these rows leads to something of her own.
    #[test]
    fn every_row_leads_to_rust() {
        if sense_ready().is_none() {
            return;
        }
        let board = crate::boards::find("esp32-c3-supermini").unwrap();
        for (word, _, asks) in WORDS {
            let answer = ask(asks, Context { board, source: "", help: None, problem: None, lesson: None });
            let voice = answer.voice.as_deref().unwrap_or_default();
            assert!(!asks_or_stops(&answer) && !voice.starts_with("ask/known-"), "{word}: {asks}: {} {voice}", answer.title);
        }
    }

    #[test]
    fn what_holds_in_c_says_so_and_leads_to_rust() {
        let book = book();
        let of = |form: &str| {
            let place = book.forms.iter().position(|other| *other == form).unwrap_or_else(|| panic!("{form} is not stored"));
            let entry = &book.entries[book.entries.partition_point(|entry| entry.forms.end <= place)];
            (entry.says, rows(entry))
        };
        let (says, leads) = of("what is a static variable");
        assert!(says.starts_with("In C: ") && leads.iter().any(|(_, asks)| asks == "static variable in rust"), "{says} {leads:?}");
        let (says, leads) = of("esp32 mqtt library");
        assert!(says.starts_with("With Arduino: ") && leads.iter().any(|(name, _)| name == "MQTT in Rust"), "{says} {leads:?}");
        let marked = book.entries.iter().filter(|entry| HOLDS_IN.iter().any(|begins| entry.says.starts_with(begins))).count();
        let led = book.entries.iter().filter(|entry| !rows(entry).is_empty()).count();
        assert!(marked > 1_000 && led > 1_000, "{marked} say where they hold, {led} lead to Rust");
    }
}
