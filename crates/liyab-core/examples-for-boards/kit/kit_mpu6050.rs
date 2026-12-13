//! Tilt and turning with an MPU6050 and the Liyab kit.
//!
//! Wiring: VCC on 3V3, GND on GND, SDA on {{SDA}}, SCL on {{SCL}}.

#![no_std]
#![no_main]

use liyab::prelude::*;

#[entry]
fn main() -> ! {
    let mut board = Board::start();
    let bus = board.i2c(SDA, SCL);
    let mut sensor = Mpu6050::new(&bus);
    loop {
        if let Some(motion) = sensor.read() {
            // Lying flat and still, the third number is about 1000: the pull of the Earth.
            println!("pull {:?}  turning {:?}  {} C", motion.pull, motion.turn, motion.temperature);
            // The light is on while the board is tipped onto its side.
            board.led.set(motion.pull[2].abs() < 500);
        }
        wait_ms(200);
    }
}
