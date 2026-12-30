"""What people really type, a fifth time, in bulk: questions for the teacher to answer (Round 28).

Pool four showed that 13,500 questions as people typed them reach further than 65,000 that a language model made up. So this
pool is for learning and not for a test. What stands in a sealed list, in any order of its words, is left out.

    python -B search_box_five.py collect RAW.json
"""

import string
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "round27"))
import search_box_two as two

SUBJECTS = """arduino|arduino uno r3|arduino mega|arduino ide|arduino code for|arduino project|esp32 s3|esp32 cam|esp32 code for|esp32 project
|esp32 wifi|esp8266 nodemcu|wemos d1 mini|raspberry pi pico w|raspberry pi|stm32 nucleo|stm32 blue pill|attiny85|pic microcontroller|embedded systems|iot project|iot
|ultrasonic sensor|pir sensor|dht11|dht22|bme280|mpu6050|ldr|relay module|servo|stepper motor|motor driver|l298n|rgb led|ws2812b|oled display|lcd display arduino|7 segment display|buzzer
|push button|potentiometer|keypad arduino|rfid|hc-05|gps module|gsm module|lora|nrf24l01|sd card module|rtc module|ir sensor|soil moisture sensor|water level sensor|load cell|gas sensor|sound sensor
|rotary encoder|joystick module|npn transistor|mosfet|resistor how|capacitor how|diode|zener diode|voltage regulator|buck converter|boost converter|lipo battery|18650 battery|solar panel arduino|power supply|pcb|soldering
|multimeter|oscilloscope|op amp|555 timer|logic gate|flip flop|transformer|inductor|optocoupler|shift register|adc|pwm|spi|uart|mqtt|wifi module|bluetooth module|h bridge|relay|led|motor|sensor|microcontroller how
|rust|rust vs|rust how to|cargo rust|rust string|rust vec|rust error|rust struct|rust async|embedded rust how|esp-idf|platformio|freertos|micropython|c++ arduino|python raspberry pi|home assistant esp32|esphome
|why is my arduino|why is my esp32|how to connect|how to measure voltage|how to use arduino|can esp32|can arduino|what is esp32|what is arduino|difference between arduino|electronics for beginners|circuit diagram"""


def beginnings():
    for subject in " ".join(SUBJECTS.split("\n")).split("|"):
        subject = " ".join(subject.split())
        for letter in string.ascii_lowercase:
            yield "wide", subject, f"{subject} {letter}"


if __name__ == "__main__":
    two.beginnings = beginnings
    two.collect(sys.argv[2])
