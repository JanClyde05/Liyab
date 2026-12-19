# Teacher questions rewritten before training

Written 2026-12-19 21:01 (UTC+8), before any model was trained. `teacher_check.py`
compared the 1,746 teacher questions with the 782 field titles of Rounds 9 to 14: 25 were within cosine 0.85 or
shared most of their words. Read one by one, the 15 below copied a title the developer had seen (several were
development failures, such as UART against USART, a timer interrupt, a closure in a struct); they are rewritten
from the note's own subject. The other 10 are a note's own way of being asked put as a question, and are kept.

| note | side | before | after | title it was near |
|---|---|---|---|---|
| uart | no | what is the difference between uart and usart | what is hardware flow control with rts and cts | round13: UART & USART - What's the difference |
| millis-pattern | no | how do I handle millis rollover | how do I pause and resume a timing pattern | round9: How can I handle the millis() rollover? |
| char | no | how do I iterate over the characters of a string | how do I compare two chars ignoring case | round14-concepts-dev: How do you iterate over a string by character |
| how-beep | no | what is the difference between an active and a passive buzzer | how do I play two notes at the same time | round13: Active vs Passive Buzzer |
| async | yes | what is async await in rust | how can tasks take turns with async | round14-concepts-dev: What is the purpose of async/await in Rust? |
| how-own-led | yes | which resistor for my own led | what resistor goes between my led and the pin | round13: Which resistor should I use with my LED? |
| led | yes | what resistor do I need for an led | how many ohms in series with an led on 3.3 volts | round13: Which resistor should I use with my LED? |
| closures | no | how do I return a closure from a function | how do I make a closure that can be called many times with FnMut | round14-concepts-dev: Is there any way to return from a function from inside a closure? |
| interrupts | no | how do I use a timer interrupt | how do I disable interrupts for a short time | round12: How do I create a timer interrupt with Arduino? |
| how-print-value | no | how do I print a float with two decimals | how do I print values in a table with aligned columns | round10: Only 2 decimal places in printed float |
| loop | no | how do I run two loops at the same time | how do I measure how many times my loop runs per second | round10: How can I run two loops simultaneously on an Arduino Uno? |
| floats | no | how do I round a float to two decimal places | how do I compare two floats for equality | round10: Setting float to two decimal places |
| pull-up | yes | what value pull-up resistor should I use | is 10 kilohms a good pull-up for a button | round11: How do I calculate the required value for a pull-up resistor? |
| closures | no | how do I store a closure in a struct | how do I pass a closure to an interrupt handler | round14-concepts-dev: How do I store a closure in a struct in Rust? |
| negative-voltage | no | how do I measure ac current with a ct sensor | how do I measure mains voltage safely | round10: AC current sensor |

## The second set (`teacher2`, questions as people post them), 20 December 2026, about 01:20

550 questions for the 110 notes that development questions land on most (220 the note answers, 330 it does not).
Four were replaced while writing because the developer knew them to come from a development title (looping over
analog pins, an async main, the crate `test`, a moving average's first values). `teacher_check.py teacher2` then
flagged 7 of 550; the 5 below copied a title and are rewritten, the other 2 are kept (one shares only the name of a
sensor with its title, one is a note's own way of being asked).

| note | side | before | after | title it was near |
|---|---|---|---|---|
| how-read-knob | no | Loop through all analog inputs A0 to A5 in a for loop | Read a slide potentiometer with a logarithmic taper | (known to the developer from a development title) |
| async | no | async main is not allowed, how to start an executor on a PC | Run a long calculation from an async task without stalling the others | (known to the developer from a development title) |
| no-std | no | Why does my no_std crate fail with can't find crate for test | Use the format! macro in a no_std program | (known to the developer from a development title) |
| how-average | no | Moving average with a circular buffer of the last 10 samples gives wrong first values | Running average over the last 100 samples without storing them all | (known to the developer from a development title) |
| regulator | no | Brownout detector triggered on ESP32 when Wi-Fi starts | Choosing a capacitor to stop voltage dips when a GSM module transmits | round14-dev: ESP32 - `Brownout detector was triggered ` upon Wifi begin |
| no-std | no | Use the format! macro in a no_std program | Print floating point numbers without the standard library | round10: How can I use the format! macro in a no_std environment? |
| mqtt | no | Connect to an MQTT broker with TLS and a client certificate | Bridge two MQTT brokers on different networks | round12: How to connect to MQTT broker with TLS? |
| how-blink-times | no | Flash an LED in sync with music | Blink faster as a measured distance gets smaller | round9: Flash an LED to music |
| flyback | yes | Which diode is suitable as a flyback diode for a small 5 V relay | Is a 1N4007 fine across the coil of a small relay | round11: How to choose a flyback diode for a relay? |
